//! Algebraic, boolean, comparison, and terminating oriented-equality simplifier
//! for the `simp` tactic (`by simp` / `Proof.search "simp"`).
//!
//! Termination is guaranteed by:
//! 1. Strict well-founded term ordering (AST weight, then structural lexicographic)
//!    plus explicit occurs-check on every oriented rewrite rule `from -> to`.
//! 2. Bounded fuel on term simplification, equality inter-reduction, and
//!    propositional subgoal decomposition.
//!
//! Soundness & staleness tracking:
//! Every derived rewrite rule, simplified hypothesis, and contradiction carries
//! the exact set of `Evidence::items` indices it depended on, so stale mutable
//! facts are always reported by `note_ev_used` / `check_ev_uses` and unused
//! facts never pollute a valid proof.

use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet, VecDeque};

use crate::core::LocalId;
use crate::discr_tree::{flatten_iterm, DiscrTree, DiscrTreeBuilder};
use crate::meta_eval::TwoTierInterner;
use crate::types::{ITerm, IdxCmp, IdxOp, IndexEvidence, IntSort, PTerm, PredFn};

const MAX_POLY_TERMS: usize = 32;
const MAX_RULES: usize = 64;
const MAX_COMPLETION_STEPS: usize = 128;
const MAX_SIMP_PASSES: usize = 16;
const MAX_TERM_FUEL: usize = 32;
const MAX_SUBGOAL_DEPTH: usize = 12;

/// Sort constraint on a quantified parameter in a first-order `LemmaRule`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ParamSort {
    Any,
    Nat,
    Int,
    Exact(String),
}

/// A sound, checked rewrite or propositional lemma (from `#[simplify]`/`#[simp] proof ...`,
/// `by simplify [l]`, or `by rw [h]`). Optional `preconditions` are discharged recursively
/// by `simplify` or `omega` against the current context before the rule fires.
#[derive(Clone, Debug)]
pub(crate) enum LemmaRule {
    Eq {
        params: Vec<(String, ParamSort)>,
        preconditions: Vec<PTerm>,
        lhs: ITerm,
        rhs: ITerm,
        deps: Vec<usize>,
    },
    Prop {
        params: Vec<(String, ParamSort)>,
        preconditions: Vec<PTerm>,
        prop: PTerm,
        deps: Vec<usize>,
    },
}

/// Flat `u32` Discrimination Tree index for O(term_depth) lemma bucket lookup as
/// `#[simplify]` / `compiler/RewriteRule` libraries scale to thousands of rules.
#[derive(Clone, Debug, Default)]
struct LemmaIndex {
    eq_tree: DiscrTree,
    interner: RefCell<TwoTierInterner>,
    prop_lemmas: Vec<usize>,
}

impl LemmaIndex {
    fn build(lemmas: &[LemmaRule]) -> Self {
        let mut builder = DiscrTreeBuilder::new();
        let mut interner = TwoTierInterner::new();
        let mut prop_lemmas = Vec::new();
        for (i, l) in lemmas.iter().enumerate() {
            match l {
                LemmaRule::Eq { params, lhs, .. } => {
                    let pvars: HashSet<String> = params.iter().map(|(n, _)| n.clone()).collect();
                    let keys = flatten_iterm(lhs, &pvars, &mut interner);
                    builder.insert(&keys, i as u32);
                }
                LemmaRule::Prop { .. } => prop_lemmas.push(i),
            }
        }
        Self {
            eq_tree: builder.freeze(),
            interner: RefCell::new(interner),
            prop_lemmas,
        }
    }

    fn query_eq(&self, term: &ITerm) -> Vec<usize> {
        let empty = HashSet::new();
        let qkeys = {
            let mut interner = self.interner.borrow_mut();
            flatten_iterm(term, &empty, &mut interner)
        };
        self.eq_tree
            .query(&qkeys)
            .into_iter()
            .map(|id| id as usize)
            .collect()
    }
}

/// Ambient sort environment used to validate `Nat`/`Int` instantiations of
/// parameterized `LemmaRule`s soundly.
#[derive(Clone, Debug, Default)]
pub(crate) struct SimpSorts {
    pub vars: Vec<(String, IntSort)>,
    pub values: Vec<(LocalId, IntSort)>,
    pub nat_fns: Vec<String>,
    pub int_fns: Vec<String>,
    pub exact_values: Vec<(ITerm, String)>,
    pub exact_fns: Vec<(String, usize, String)>,
}

impl SimpSorts {
    fn var_sort(&self, name: &str) -> Option<IntSort> {
        self.vars.iter().rev().find(|(v, _)| v == name).map(|(_, s)| *s)
    }

    fn value_sort(&self, id: LocalId) -> Option<IntSort> {
        self.values.iter().rev().find(|(v, _)| *v == id).map(|(_, s)| *s)
    }

    #[crate::grows_stack]
    pub(crate) fn is_nat_term(&self, t: &ITerm) -> bool {
        match t {
            ITerm::Num(s) => s.as_str().parse::<i128>().is_ok_and(|n| n >= 0),
            ITerm::Var(v) => self.var_sort(v.as_str()) == Some(IntSort::Nat),
            ITerm::LocalValue(id) => self.value_sort(*id) == Some(IntSort::Nat),
            ITerm::Bin(IdxOp::Add | IdxOp::Mul, a, b) => {
                self.is_nat_term(a) && self.is_nat_term(b)
            }
            ITerm::App(f, _) => match f.as_ref() {
                ITerm::Fn(name) => self.nat_fns.iter().any(|n| n == name.as_str()),
                _ => false,
            },
            _ => false,
        }
    }

    #[crate::grows_stack]
    pub(crate) fn is_int_term(&self, t: &ITerm) -> bool {
        match t {
            ITerm::Num(s) => s.as_str().parse::<i128>().is_ok(),
            ITerm::Var(v) => self.var_sort(v.as_str()).is_some(),
            ITerm::LocalValue(id) => self.value_sort(*id).is_some(),
            ITerm::Bin(_, a, b) => self.is_int_term(a) && self.is_int_term(b),
            ITerm::App(f, _) => match f.as_ref() {
                ITerm::Fn(name) => {
                    self.nat_fns.iter().any(|n| n == name.as_str())
                        || self.int_fns.iter().any(|n| n == name.as_str())
                }
                _ => false,
            },
            _ => false,
        }
    }

    fn matches_param_sort(&self, sort: &ParamSort, t: &ITerm) -> bool {
        match sort {
            ParamSort::Any => true,
            ParamSort::Nat => self.is_nat_term(t),
            ParamSort::Int => self.is_int_term(t),
            ParamSort::Exact(expected) => {
                self.exact_values.iter().any(|(value, ty)| value == t && ty == expected)
                    || match t {
                        ITerm::App(f, args) => match f.as_ref() {
                            ITerm::Fn(name) => self.exact_fns.iter().any(|(head, arity, ty)|
                                head == name.as_str() && *arity == args.len() && ty == expected),
                            _ => false,
                        },
                        _ => false,
                    }
            }
        }
    }
}

fn complete_lemma_substitution(params: &[(String, ParamSort)], subst: &[(String, ITerm)]) -> bool {
    params.iter().all(|(name, _)| subst.iter().any(|(bound, _)| bound == name))
}

#[crate::grows_stack]
pub(crate) fn iterm_mentions_var(t: &ITerm, var: &str) -> bool {
    match t {
        ITerm::Var(v) => v.as_str() == var,
        ITerm::Bin(_, a, b) => iterm_mentions_var(a, var) || iterm_mentions_var(b, var),
        ITerm::App(f, args) => {
            iterm_mentions_var(f, var) || args.iter().any(|a| iterm_mentions_var(a, var))
        }
        ITerm::Lam(x, body) => x.as_str() != var && iterm_mentions_var(body, var),
        ITerm::Inst(call) => call.terms().any(|x| iterm_mentions_var(x, var)),
        _ => false,
    }
}

pub(crate) fn is_pattern_var(t: &ITerm, params: &[(String, ParamSort)]) -> bool {
    matches!(t, ITerm::Var(v) if params.iter().any(|(p, _)| p == v.as_str()))
}

pub(crate) fn all_rhs_params_bound(
    lhs: &ITerm,
    rhs: &ITerm,
    params: &[(String, ParamSort)],
) -> bool {
    params
        .iter()
        .all(|(p, _)| !iterm_mentions_var(rhs, p) || iterm_mentions_var(lhs, p))
}

#[crate::grows_stack]
fn match_iterm_pat(
    pat: &ITerm,
    target: &ITerm,
    params: &[(String, ParamSort)],
    sorts: &SimpSorts,
    subst: &mut Vec<(String, ITerm)>,
) -> bool {
    if let ITerm::Var(v) = pat {
        if let Some((_, psort)) = params.iter().find(|(p, _)| p == v.as_str()) {
            if let Some((_, bound)) = subst.iter().find(|(p, _)| p == v.as_str()) {
                return bound == target;
            }
            if !sorts.matches_param_sort(psort, target) {
                return false;
            }
            subst.push((v.to_string(), target.clone()));
            return true;
        }
    }
    match (pat, target) {
        (ITerm::Bin(op1, a1, b1), ITerm::Bin(op2, a2, b2)) => {
            op1 == op2
                && match_iterm_pat(a1, a2, params, sorts, subst)
                && match_iterm_pat(b1, b2, params, sorts, subst)
        }
        (ITerm::App(f1, args1), ITerm::App(f2, args2)) => {
            args1.len() == args2.len()
                && match_iterm_pat(f1, f2, params, sorts, subst)
                && args1
                    .iter()
                    .zip(args2.iter())
                    .all(|(a1, a2)| match_iterm_pat(a1, a2, params, sorts, subst))
        }
        (ITerm::Lam(x1, b1), ITerm::Lam(x2, b2)) => {
            x1 == x2 && match_iterm_pat(b1, b2, params, sorts, subst)
        }
        _ => pat == target,
    }
}

#[crate::grows_stack]
fn match_pterm_pat(
    pat: &PTerm,
    target: &PTerm,
    params: &[(String, ParamSort)],
    sorts: &SimpSorts,
    subst: &mut Vec<(String, ITerm)>,
) -> bool {
    match (pat, target) {
        (PTerm::Lit(a), PTerm::Lit(b)) => a == b,
        (PTerm::Var(a), PTerm::Var(b)) => a == b,
        (PTerm::MVar(a), PTerm::MVar(b)) => a == b,
        (PTerm::Pred(p1, a1), PTerm::Pred(p2, a2)) => {
            p1 == p2 && match_iterm_pat(a1, a2, params, sorts, subst)
        }
        (PTerm::Cmp(o1, a1, b1), PTerm::Cmp(o2, a2, b2)) => {
            o1 == o2
                && match_iterm_pat(a1, a2, params, sorts, subst)
                && match_iterm_pat(b1, b2, params, sorts, subst)
        }
        (PTerm::Eq(a1, b1), PTerm::Eq(a2, b2)) => {
            match_iterm_pat(a1, a2, params, sorts, subst)
                && match_iterm_pat(b1, b2, params, sorts, subst)
        }
        (PTerm::Not(a), PTerm::Not(b)) => match_pterm_pat(a, b, params, sorts, subst),
        (PTerm::And(a1, b1), PTerm::And(a2, b2)) | (PTerm::Or(a1, b1), PTerm::Or(a2, b2)) => {
            match_pterm_pat(a1, a2, params, sorts, subst)
                && match_pterm_pat(b1, b2, params, sorts, subst)
        }
        _ => false,
    }
}

#[crate::grows_stack]
fn subst_iterm_map(term: &ITerm, subst: &[(String, ITerm)]) -> ITerm {
    if subst.is_empty() {
        return term.clone();
    }
    match term {
        ITerm::Var(v) => {
            if let Some((_, val)) = subst.iter().find(|(p, _)| p == v.as_str()) {
                val.clone()
            } else {
                term.clone()
            }
        }
        ITerm::Bin(op, a, b) => ITerm::Bin(
            *op,
            Box::new(subst_iterm_map(a, subst)),
            Box::new(subst_iterm_map(b, subst)),
        ),
        ITerm::App(f, args) => ITerm::App(
            Box::new(subst_iterm_map(f, subst)),
            args.iter().map(|a| subst_iterm_map(a, subst)).collect(),
        ),
        ITerm::Lam(x, body) => {
            let filtered: Vec<(String, ITerm)> = subst
                .iter()
                .filter(|(p, _)| p != x.as_str())
                .cloned()
                .collect();
            ITerm::Lam(x.clone(), Box::new(subst_iterm_map(body, &filtered)))
        }
        other => other.clone(),
    }
}

#[crate::grows_stack]
fn subst_pterm_map(prop: &PTerm, subst: &[(String, ITerm)]) -> PTerm {
    if subst.is_empty() {
        return prop.clone();
    }
    match prop {
        PTerm::Lit(b) => PTerm::Lit(*b),
        PTerm::Var(v) => PTerm::Var(v.clone()),
        PTerm::MVar(m) => PTerm::MVar(*m),
        PTerm::Eq(a, b) => PTerm::Eq(
            Box::new(subst_iterm_map(a, subst)),
            Box::new(subst_iterm_map(b, subst)),
        ),
        PTerm::Bisim(ty, a, b) => PTerm::Bisim(
            ty.clone(),
            Box::new(subst_iterm_map(a, subst)),
            Box::new(subst_iterm_map(b, subst)),
        ),
        PTerm::Cmp(op, a, b) => PTerm::Cmp(
            *op,
            Box::new(subst_iterm_map(a, subst)),
            Box::new(subst_iterm_map(b, subst)),
        ),
        PTerm::Pred(pf, a) => PTerm::Pred(*pf, Box::new(subst_iterm_map(a, subst))),
        PTerm::Not(q) => PTerm::Not(Box::new(subst_pterm_map(q, subst))),
        PTerm::And(a, b) => PTerm::And(
            Box::new(subst_pterm_map(a, subst)),
            Box::new(subst_pterm_map(b, subst)),
        ),
        PTerm::Or(a, b) => PTerm::Or(
            Box::new(subst_pterm_map(a, subst)),
            Box::new(subst_pterm_map(b, subst)),
        ),
        PTerm::Implies(a, b) => PTerm::Implies(
            Box::new(subst_pterm_map(a, subst)),
            Box::new(subst_pterm_map(b, subst)),
        ),
        PTerm::Iff(a, b) => PTerm::Iff(
            Box::new(subst_pterm_map(a, subst)),
            Box::new(subst_pterm_map(b, subst)),
        ),
        PTerm::Forall(x, ty, body) => {
            let filtered: Vec<(String, ITerm)> = subst
                .iter()
                .filter(|(p, _)| p != x.as_str())
                .cloned()
                .collect();
            PTerm::Forall(x.clone(), ty.clone(), Box::new(subst_pterm_map(body, &filtered)))
        }
        PTerm::Exists(x, ty, body) => {
            let filtered: Vec<(String, ITerm)> = subst
                .iter()
                .filter(|(p, _)| p != x.as_str())
                .cloned()
                .collect();
            PTerm::Exists(x.clone(), ty.clone(), Box::new(subst_pterm_map(body, &filtered)))
        }
        PTerm::App(name, args) => PTerm::App(
            name.clone(),
            args.iter().map(|a| subst_iterm_map(a, subst)).collect(),
        ),
    }
}

pub(crate) fn canonicalize_lemma_prop(prop: &PTerm) -> PTerm {
    let empty_sorts = SimpSorts::default();
    let mut dummy = Vec::new();
    simplify_prop_once(prop, &[], None, &[], &empty_sorts, &|t| t.clone(), &mut dummy)
}

#[derive(Clone, Debug)]
struct RewriteRule {
    from: ITerm,
    to: ITerm,
    deps: Vec<usize>,
}

#[derive(crate::StackClone, Debug)]
struct Fact {
    prop: PTerm,
    deps: Vec<usize>,
}

fn merge_deps(a: &[usize], b: &[usize]) -> Vec<usize> {
    let mut out = a.to_vec();
    for &i in b {
        if !out.contains(&i) {
            out.push(i);
        }
    }
    out
}

fn extend_deps(dst: &mut Vec<usize>, src: &[usize]) {
    for &i in src {
        if !dst.contains(&i) {
            dst.push(i);
        }
    }
}

// ---------------------------------------------------------------------------
// Strict total well-founded ordering on ITerm & PTerm
// ---------------------------------------------------------------------------

#[crate::grows_stack]
fn term_weight(t: &ITerm) -> usize {
    match t {
        ITerm::Num(_) => 1,
        ITerm::Var(_)
        | ITerm::LocalValue(_)
        | ITerm::Evidence(_)
        | ITerm::Fn(_)
        | ITerm::MVar(_) => 2,
        ITerm::Inst(call) => {
            2usize.saturating_add(call.terms().map(term_weight).fold(0usize, usize::saturating_add))
        }
        ITerm::TyFamily(_, args) => 2usize.saturating_add(args.len()),
        ITerm::Bin(_, a, b) => 1usize
            .saturating_add(term_weight(a))
            .saturating_add(term_weight(b)),
        ITerm::App(f, args) => 1usize
            .saturating_add(term_weight(f))
            .saturating_add(args.iter().map(term_weight).fold(0usize, usize::saturating_add)),
        ITerm::Lam(_, body) => 2usize.saturating_add(term_weight(body)),
        ITerm::Proj(base, _) => 1usize.saturating_add(term_weight(base)),
        ITerm::Force(inner) | ITerm::Delay(inner) => 1usize.saturating_add(term_weight(inner)),
        ITerm::Codata(_, fields) => 2usize.saturating_add(
            fields.iter().map(|(_, v)| term_weight(v)).fold(0usize, usize::saturating_add),
        ),
    }
}

fn term_tag(t: &ITerm) -> u8 {
    match t {
        ITerm::Num(_) => 0,
        ITerm::Var(_) => 1,
        ITerm::LocalValue(_) => 2,
        ITerm::Evidence(_) => 3,
        ITerm::Fn(_) => 4,
        ITerm::MVar(_) => 5,
        ITerm::Inst(_) => 6,
        ITerm::TyFamily(_, _) => 7,
        ITerm::Bin(_, _, _) => 8,
        ITerm::App(_, _) => 9,
        ITerm::Lam(_, _) => 10,
        ITerm::Proj(_, _) => 11,
        ITerm::Force(_) => 12,
        ITerm::Delay(_) => 13,
        ITerm::Codata(_, _) => 14,
    }
}

fn idx_op_tag(op: IdxOp) -> u8 {
    match op {
        IdxOp::Add => 0,
        IdxOp::Sub => 1,
        IdxOp::Mul => 2,
    }
}

fn cmp_evidence(a: &IndexEvidence, b: &IndexEvidence) -> Ordering {
    match (a, b) {
        (IndexEvidence::Parameter(x), IndexEvidence::Parameter(y)) => x.cmp(y),
        (IndexEvidence::Parameter(_), IndexEvidence::Local(_)) => Ordering::Less,
        (IndexEvidence::Local(_), IndexEvidence::Parameter(_)) => Ordering::Greater,
        (IndexEvidence::Local(x), IndexEvidence::Local(y)) => x.cmp(y),
    }
}

/// Strict total order on index terms: smaller AST weight first, then structural
/// lexicographic order.
pub(crate) fn cmp_iterm(a: &ITerm, b: &ITerm) -> Ordering {
    term_weight(a)
        .cmp(&term_weight(b))
        .then_with(|| cmp_iterm_lex(a, b))
}

#[crate::grows_stack]
fn cmp_iterm_lex(a: &ITerm, b: &ITerm) -> Ordering {
    let ta = term_tag(a);
    let tb = term_tag(b);
    if ta != tb {
        return ta.cmp(&tb);
    }
    match (a, b) {
        (ITerm::Num(x), ITerm::Num(y)) => match (x.parse::<i128>(), y.parse::<i128>()) {
            (Ok(nx), Ok(ny)) => nx.cmp(&ny),
            _ => x.as_str().cmp(y.as_str()),
        },
        (ITerm::Var(x), ITerm::Var(y)) => x.as_str().cmp(y.as_str()),
        (ITerm::LocalValue(x), ITerm::LocalValue(y)) => x.0.cmp(&y.0),
        (ITerm::Evidence(x), ITerm::Evidence(y)) => cmp_evidence(x, y),
        (ITerm::Fn(x), ITerm::Fn(y)) => x.as_str().cmp(y.as_str()),
        (ITerm::MVar(x), ITerm::MVar(y)) => x.cmp(y),
        (ITerm::Inst(x), ITerm::Inst(y)) => {
            if x == y {
                Ordering::Equal
            } else {
                format!("{x:?}").cmp(&format!("{y:?}"))
            }
        }
        (ITerm::TyFamily(fx, ax), ITerm::TyFamily(fy, ay)) => fx
            .as_str()
            .cmp(fy.as_str())
            .then_with(|| ax.len().cmp(&ay.len()))
            .then_with(|| {
                if ax == ay {
                    Ordering::Equal
                } else {
                    format!("{ax:?}").cmp(&format!("{ay:?}"))
                }
            }),
        (ITerm::Bin(ox, ax, bx), ITerm::Bin(oy, ay, by)) => idx_op_tag(*ox)
            .cmp(&idx_op_tag(*oy))
            .then_with(|| cmp_iterm_lex(ax, ay))
            .then_with(|| cmp_iterm_lex(bx, by)),
        (ITerm::App(fx, ax), ITerm::App(fy, ay)) => cmp_iterm_lex(fx, fy)
            .then_with(|| ax.len().cmp(&ay.len()))
            .then_with(|| {
                for (x, y) in ax.iter().zip(ay.iter()) {
                    let c = cmp_iterm_lex(x, y);
                    if c != Ordering::Equal {
                        return c;
                    }
                }
                Ordering::Equal
            }),
        (ITerm::Lam(nx, bx), ITerm::Lam(ny, by)) => {
            nx.as_str().cmp(ny.as_str()).then_with(|| cmp_iterm_lex(bx, by))
        }
        (ITerm::Proj(bx, fx), ITerm::Proj(by, fy)) => {
            fx.as_str().cmp(fy.as_str()).then_with(|| cmp_iterm_lex(bx, by))
        }
        (ITerm::Force(x), ITerm::Force(y)) | (ITerm::Delay(x), ITerm::Delay(y)) => {
            cmp_iterm_lex(x, y)
        }
        (ITerm::Codata(nx, fx), ITerm::Codata(ny, fy)) => nx
            .as_str()
            .cmp(ny.as_str())
            .then_with(|| fx.len().cmp(&fy.len()))
            .then_with(|| {
                for ((kx, vx), (ky, vy)) in fx.iter().zip(fy.iter()) {
                    let c = kx.as_str().cmp(ky.as_str()).then_with(|| cmp_iterm_lex(vx, vy));
                    if c != Ordering::Equal {
                        return c;
                    }
                }
                Ordering::Equal
            }),
        _ => Ordering::Equal,
    }
}

#[crate::grows_stack]
fn contains_iterm(haystack: &ITerm, needle: &ITerm) -> bool {
    if haystack == needle {
        return true;
    }
    match haystack {
        ITerm::Bin(_, a, b) => contains_iterm(a, needle) || contains_iterm(b, needle),
        ITerm::App(f, args) => {
            contains_iterm(f, needle) || args.iter().any(|a| contains_iterm(a, needle))
        }
        ITerm::Lam(_, body) => contains_iterm(body, needle),
        ITerm::Inst(call) => call.terms().any(|t| contains_iterm(t, needle)),
        ITerm::Proj(base, _) | ITerm::Force(base) | ITerm::Delay(base) => {
            contains_iterm(base, needle)
        }
        ITerm::Codata(_, fields) => fields.iter().any(|(_, v)| contains_iterm(v, needle)),
        _ => false,
    }
}

#[crate::grows_stack]
fn may_unfold(t: &ITerm) -> bool {
    match t {
        ITerm::App(_, _) | ITerm::TyFamily(_, _) | ITerm::Inst(_) | ITerm::Proj(_, _) | ITerm::Force(_) => true,
        ITerm::Bin(_, a, b) => may_unfold(a) || may_unfold(b),
        ITerm::Lam(_, body) | ITerm::Delay(body) => may_unfold(body),
        ITerm::Codata(_, fields) => fields.iter().any(|(_, v)| may_unfold(v)),
        _ => false,
    }
}

fn cmp_idx_cmp(a: IdxCmp, b: IdxCmp) -> Ordering {
    let tag = |c: IdxCmp| match c {
        IdxCmp::Eq => 0u8,
        IdxCmp::Ne => 1,
        IdxCmp::Lt => 2,
        IdxCmp::Le => 3,
        IdxCmp::Gt => 4,
        IdxCmp::Ge => 5,
    };
    tag(a).cmp(&tag(b))
}

fn cmp_pred_fn(a: PredFn, b: PredFn) -> Ordering {
    a.name().cmp(b.name())
}

fn prop_tag(p: &PTerm) -> u8 {
    match p {
        PTerm::Lit(_) => 0,
        PTerm::Var(_) => 1,
        PTerm::MVar(_) => 2,
        PTerm::Pred(_, _) => 3,
        PTerm::Cmp(_, _, _) => 4,
        PTerm::Eq(_, _) => 5,
        PTerm::Not(_) => 6,
        PTerm::And(_, _) => 7,
        PTerm::Or(_, _) => 8,
        PTerm::Bisim(_, _, _) => 9,
        PTerm::Implies(_, _) => 10,
        PTerm::Iff(_, _) => 11,
        PTerm::Forall(_, _, _) => 12,
        PTerm::Exists(_, _, _) => 13,
        PTerm::App(_, _) => 14,
    }
}

#[crate::grows_stack]
fn cmp_pterm(a: &PTerm, b: &PTerm) -> Ordering {
    let ta = prop_tag(a);
    let tb = prop_tag(b);
    if ta != tb {
        return ta.cmp(&tb);
    }
    match (a, b) {
        (PTerm::Lit(x), PTerm::Lit(y)) => x.cmp(y),
        (PTerm::Var(x), PTerm::Var(y)) => x.cmp(y),
        (PTerm::MVar(x), PTerm::MVar(y)) => x.cmp(y),
        (PTerm::Pred(fx, ax), PTerm::Pred(fy, ay)) => {
            cmp_pred_fn(*fx, *fy).then_with(|| cmp_iterm(ax, ay))
        }
        (PTerm::Cmp(ox, ax, bx), PTerm::Cmp(oy, ay, by)) => cmp_idx_cmp(*ox, *oy)
            .then_with(|| cmp_iterm(ax, ay))
            .then_with(|| cmp_iterm(bx, by)),
        (PTerm::Eq(ax, bx), PTerm::Eq(ay, by))
        | (PTerm::Bisim(_, ax, bx), PTerm::Bisim(_, ay, by)) => {
            cmp_iterm(ax, ay).then_with(|| cmp_iterm(bx, by))
        }
        (PTerm::Not(x), PTerm::Not(y)) => cmp_pterm(x, y),
        (PTerm::And(ax, bx), PTerm::And(ay, by)) | (PTerm::Or(ax, bx), PTerm::Or(ay, by)) => {
            cmp_pterm(ax, ay).then_with(|| cmp_pterm(bx, by))
        }
        _ => Ordering::Equal,
    }
}

// ---------------------------------------------------------------------------
// Bounded canonical multivariate polynomial over atomic ITerm factors
// ---------------------------------------------------------------------------

type Monomial = Vec<ITerm>;

fn cmp_monomial(a: &Monomial, b: &Monomial) -> Ordering {
    a.len().cmp(&b.len()).then_with(|| {
        for (x, y) in a.iter().zip(b.iter()) {
            let c = cmp_iterm(x, y);
            if c != Ordering::Equal {
                return c;
            }
        }
        Ordering::Equal
    })
}

fn mul_monomial(a: &Monomial, b: &Monomial) -> Monomial {
    let mut out = Vec::with_capacity(a.len() + b.len());
    out.extend(a.iter().cloned());
    out.extend(b.iter().cloned());
    out.sort_by(cmp_iterm);
    out
}

#[derive(Clone, Debug)]
struct Poly {
    constant: i128,
    terms: Vec<(Monomial, i128)>,
}

impl Poly {
    fn from_const(c: i128) -> Self {
        Self { constant: c, terms: Vec::new() }
    }

    fn from_atom(atom: ITerm) -> Self {
        Self { constant: 0, terms: vec![(vec![atom], 1)] }
    }

    fn total_parts(&self) -> usize {
        self.terms.len() + usize::from(self.constant != 0)
    }

    fn add_term(&mut self, mono: Monomial, coeff: i128) -> Option<()> {
        if coeff == 0 {
            return Some(());
        }
        if mono.is_empty() {
            self.constant = self.constant.checked_add(coeff)?;
            return Some(());
        }
        match self.terms.binary_search_by(|(m, _)| cmp_monomial(m, &mono)) {
            Ok(pos) => {
                let next = self.terms[pos].1.checked_add(coeff)?;
                if next == 0 {
                    self.terms.remove(pos);
                } else {
                    self.terms[pos].1 = next;
                }
            }
            Err(pos) => {
                self.terms.insert(pos, (mono, coeff));
            }
        }
        Some(())
    }

    fn add(&self, other: &Self) -> Option<Self> {
        let mut out = self.clone();
        out.constant = out.constant.checked_add(other.constant)?;
        for (m, c) in &other.terms {
            out.add_term(m.clone(), *c)?;
        }
        if out.terms.len() > MAX_POLY_TERMS {
            return None;
        }
        Some(out)
    }

    fn neg(&self) -> Option<Self> {
        let constant = self.constant.checked_neg()?;
        let mut terms = Vec::with_capacity(self.terms.len());
        for (m, c) in &self.terms {
            terms.push((m.clone(), c.checked_neg()?));
        }
        Some(Self { constant, terms })
    }

    fn sub(&self, other: &Self) -> Option<Self> {
        self.add(&other.neg()?)
    }

    fn mul(&self, other: &Self) -> Option<Self> {
        if self.total_parts().saturating_mul(other.total_parts()) > MAX_POLY_TERMS {
            return None;
        }
        let mut out = Poly::from_const(self.constant.checked_mul(other.constant)?);
        if self.constant != 0 {
            for (m, c) in &other.terms {
                out.add_term(m.clone(), self.constant.checked_mul(*c)?)?;
            }
        }
        if other.constant != 0 {
            for (m, c) in &self.terms {
                out.add_term(m.clone(), c.checked_mul(other.constant)?)?;
            }
        }
        for (m1, c1) in &self.terms {
            for (m2, c2) in &other.terms {
                let coeff = c1.checked_mul(*c2)?;
                out.add_term(mul_monomial(m1, m2), coeff)?;
            }
        }
        if out.terms.len() > MAX_POLY_TERMS {
            return None;
        }
        Some(out)
    }

    fn as_const(&self) -> Option<i128> {
        if self.terms.is_empty() {
            Some(self.constant)
        } else {
            None
        }
    }

    fn to_iterm(&self) -> ITerm {
        if self.terms.is_empty() {
            return ITerm::num(self.constant);
        }
        let mut pos: Vec<ITerm> = Vec::new();
        let mut neg: Vec<ITerm> = Vec::new();
        for (mono, coeff) in &self.terms {
            let base = monomial_to_iterm(mono);
            if *coeff == 1 {
                pos.push(base);
            } else if *coeff == -1 {
                neg.push(base);
            } else if *coeff > 0 {
                pos.push(ITerm::Bin(
                    IdxOp::Mul,
                    Box::new(ITerm::num(*coeff)),
                    Box::new(base),
                ));
            } else if let Some(abs_c) = coeff.checked_neg() {
                neg.push(ITerm::Bin(
                    IdxOp::Mul,
                    Box::new(ITerm::num(abs_c)),
                    Box::new(base),
                ));
            } else {
                pos.push(ITerm::Bin(
                    IdxOp::Mul,
                    Box::new(ITerm::num(*coeff)),
                    Box::new(base),
                ));
            }
        }

        let mut acc: Option<ITerm> = None;
        for t in pos {
            acc = Some(match acc {
                None => t,
                Some(prev) => ITerm::Bin(IdxOp::Add, Box::new(prev), Box::new(t)),
            });
        }
        if acc.is_none() {
            if self.constant > 0 {
                acc = Some(ITerm::num(self.constant));
                for t in neg {
                    acc = Some(ITerm::Bin(
                        IdxOp::Sub,
                        Box::new(acc.unwrap()),
                        Box::new(t),
                    ));
                }
                return acc.unwrap();
            } else if self.constant < 0 {
                acc = Some(ITerm::num(self.constant));
                for t in neg {
                    acc = Some(ITerm::Bin(
                        IdxOp::Sub,
                        Box::new(acc.unwrap()),
                        Box::new(t),
                    ));
                }
                return acc.unwrap();
            } else {
                let mut iter = neg.into_iter();
                let first = iter.next().expect("nonempty terms");
                let mut cur = ITerm::Bin(IdxOp::Sub, Box::new(ITerm::num(0)), Box::new(first));
                for t in iter {
                    cur = ITerm::Bin(IdxOp::Sub, Box::new(cur), Box::new(t));
                }
                return cur;
            }
        }

        let mut cur = acc.unwrap();
        for t in neg {
            cur = ITerm::Bin(IdxOp::Sub, Box::new(cur), Box::new(t));
        }
        if self.constant > 0 {
            cur = ITerm::Bin(IdxOp::Add, Box::new(cur), Box::new(ITerm::num(self.constant)));
        } else if self.constant < 0 {
            if let Some(abs_c) = self.constant.checked_neg() {
                cur = ITerm::Bin(IdxOp::Sub, Box::new(cur), Box::new(ITerm::num(abs_c)));
            } else {
                cur = ITerm::Bin(IdxOp::Add, Box::new(cur), Box::new(ITerm::num(self.constant)));
            }
        }
        cur
    }
}

fn monomial_to_iterm(mono: &[ITerm]) -> ITerm {
    let mut iter = mono.iter();
    let first = iter.next().expect("nonempty monomial").clone();
    iter.fold(first, |acc, item| {
        ITerm::Bin(IdxOp::Mul, Box::new(acc), Box::new(item.clone()))
    })
}

#[crate::grows_stack]
fn poly_of(term: &ITerm) -> Option<Poly> {
    match term {
        ITerm::Num(n) => n.as_str().parse::<i128>().ok().map(Poly::from_const),
        ITerm::Bin(IdxOp::Add, a, b) => poly_of(a)?.add(&poly_of(b)?),
        ITerm::Bin(IdxOp::Sub, a, b) => poly_of(a)?.sub(&poly_of(b)?),
        ITerm::Bin(IdxOp::Mul, a, b) => {
            let pa = poly_of(a)?;
            let pb = poly_of(b)?;
            match pa.mul(&pb) {
                Some(prod) => Some(prod),
                None => Some(Poly::from_atom(ITerm::Bin(
                    IdxOp::Mul,
                    Box::new(pa.to_iterm()),
                    Box::new(pb.to_iterm()),
                ))),
            }
        }
        other => Some(Poly::from_atom(other.clone())),
    }
}

fn poly_normalize(term: &ITerm) -> ITerm {
    match term {
        ITerm::Num(_) | ITerm::Bin(_, _, _) => match poly_of(term) {
            Some(p) => p.to_iterm(),
            None => term.normalize(),
        },
        other => other.clone(),
    }
}

/// Cancel identical additive monomials with matching sign on both sides of a
/// comparison, plus non-negative shared constant offsets (`x + 5 < y + 2` -> `x + 3 < y`).
fn cancel_common_additive(lhs: &ITerm, rhs: &ITerm) -> (ITerm, ITerm) {
    let (Some(mut pl), Some(mut pr)) = (poly_of(lhs), poly_of(rhs)) else {
        return (lhs.clone(), rhs.clone());
    };
    let mut common: Vec<(Monomial, i128)> = Vec::new();
    for (ml, cl) in &pl.terms {
        if let Ok(pos) = pr.terms.binary_search_by(|(mr, _)| cmp_monomial(mr, ml)) {
            let cr = pr.terms[pos].1;
            if *cl > 0 && cr > 0 {
                common.push((ml.clone(), (*cl).min(cr)));
            } else if *cl < 0 && cr < 0 {
                common.push((ml.clone(), (*cl).max(cr)));
            }
        }
    }
    let mut changed = false;
    for (m, c) in common {
        if let Some(neg_c) = c.checked_neg() {
            if pl.add_term(m.clone(), neg_c).is_some() && pr.add_term(m, neg_c).is_some() {
                changed = true;
            }
        }
    }
    if pl.constant > 0 && pr.constant > 0 {
        let delta = pl.constant.min(pr.constant);
        pl.constant -= delta;
        pr.constant -= delta;
        changed = true;
    } else if pl.constant < 0 && pr.constant < 0 {
        let delta = pl.constant.max(pr.constant);
        pl.constant -= delta;
        pr.constant -= delta;
        changed = true;
    }
    if changed {
        (pl.to_iterm(), pr.to_iterm())
    } else {
        (lhs.clone(), rhs.clone())
    }
}

// ---------------------------------------------------------------------------
// Term and proposition simplification with oriented rules + helper unfolding
// ---------------------------------------------------------------------------

#[inline]
fn hash_mix_u64(h: u64, x: u64) -> u64 {
    (h ^ x).wrapping_mul(0x517cc1b727220a95)
}

fn hash_bytes_u64(mut h: u64, bs: &[u8]) -> u64 {
    for &b in bs {
        h = (h ^ b as u64).wrapping_mul(1099511628211);
    }
    h
}

#[crate::grows_stack]
fn hash_iterm(t: &ITerm) -> u64 {
    let mut h = 14695981039346656037u64;
    match t {
        ITerm::Num(s) => hash_bytes_u64(hash_mix_u64(h, 0), s.as_str().as_bytes()),
        ITerm::Var(s) => hash_bytes_u64(hash_mix_u64(h, 1), s.as_str().as_bytes()),
        ITerm::LocalValue(x) => hash_mix_u64(hash_mix_u64(h, 2), x.0 as u64),
        ITerm::Evidence(ev) => match ev {
            IndexEvidence::Parameter(s) => hash_bytes_u64(hash_mix_u64(h, 3), s.as_bytes()),
            IndexEvidence::Local(n) => hash_mix_u64(hash_mix_u64(h, 4), *n as u64),
        },
        ITerm::Fn(s) => hash_bytes_u64(hash_mix_u64(h, 5), s.as_str().as_bytes()),
        ITerm::MVar(m) => hash_mix_u64(hash_mix_u64(h, 6), *m as u64),
        ITerm::TyFamily(f, args) => {
            hash_mix_u64(hash_bytes_u64(hash_mix_u64(h, 7), f.as_str().as_bytes()), args.len() as u64)
        }
        ITerm::Bin(op, a, b) => {
            h = hash_mix_u64(hash_mix_u64(h, 8), idx_op_tag(*op) as u64);
            h = hash_mix_u64(h, hash_iterm(a));
            hash_mix_u64(h, hash_iterm(b))
        }
        ITerm::App(f, args) => {
            h = hash_mix_u64(hash_mix_u64(h, 9), hash_iterm(f));
            for a in args {
                h = hash_mix_u64(h, hash_iterm(a));
            }
            h
        }
        ITerm::Lam(x, body) => {
            h = hash_bytes_u64(hash_mix_u64(h, 10), x.as_str().as_bytes());
            hash_mix_u64(h, hash_iterm(body))
        }
        ITerm::Inst(call) => {
            h = hash_mix_u64(h, 11);
            match &call.head {
                crate::types::IndexHead::Function(s) => {
                    h = hash_bytes_u64(hash_mix_u64(h, 1), s.as_bytes());
                }
                crate::types::IndexHead::Dictionary(s) => {
                    h = hash_bytes_u64(hash_mix_u64(h, 2), s.as_bytes());
                }
                crate::types::IndexHead::Marker => h = hash_mix_u64(h, 3),
                crate::types::IndexHead::DeclarationPending(n) => {
                    h = hash_mix_u64(hash_mix_u64(h, 4), *n as u64);
                }
            }
            for d in &call.dictionaries {
                h = hash_mix_u64(h, hash_iterm(d));
            }
            for arg in &call.arguments {
                match arg {
                    crate::types::IndexArgument::Value { value, .. }
                    | crate::types::IndexArgument::Evidence(value) => {
                        h = hash_mix_u64(h, hash_iterm(value));
                    }
                    _ => h = hash_mix_u64(h, 31),
                }
            }
            h
        }
        ITerm::Proj(base, field) => {
            h = hash_bytes_u64(hash_mix_u64(h, 12), field.as_str().as_bytes());
            hash_mix_u64(h, hash_iterm(base))
        }
        ITerm::Force(inner) => hash_mix_u64(hash_mix_u64(h, 13), hash_iterm(inner)),
        ITerm::Delay(inner) => hash_mix_u64(hash_mix_u64(h, 14), hash_iterm(inner)),
        ITerm::Codata(name, fields) => {
            h = hash_bytes_u64(hash_mix_u64(h, 15), name.as_str().as_bytes());
            for (k, v) in fields {
                h = hash_bytes_u64(h, k.as_str().as_bytes());
                h = hash_mix_u64(h, hash_iterm(v));
            }
            h
        }
    }
}

#[crate::grows_stack]
fn hash_pterm(p: &PTerm) -> u64 {
    let h = 14695981039346656037u64;
    match p {
        PTerm::Lit(b) => hash_mix_u64(h, if *b { 1 } else { 2 }),
        PTerm::Var(v) => hash_bytes_u64(hash_mix_u64(h, 3), v.as_bytes()),
        PTerm::MVar(m) => hash_mix_u64(hash_mix_u64(h, 4), *m as u64),
        PTerm::Pred(pf, a) => {
            let h = hash_bytes_u64(hash_mix_u64(h, 5), pf.name().as_bytes());
            hash_mix_u64(h, hash_iterm(a))
        }
        PTerm::Cmp(op, a, b) => {
            let ct = match op {
                IdxCmp::Eq => 10,
                IdxCmp::Ne => 11,
                IdxCmp::Lt => 12,
                IdxCmp::Le => 13,
                IdxCmp::Gt => 14,
                IdxCmp::Ge => 15,
            };
            let h = hash_mix_u64(h, ct);
            let h = hash_mix_u64(h, hash_iterm(a));
            hash_mix_u64(h, hash_iterm(b))
        }
        PTerm::Eq(a, b) => {
            let h = hash_mix_u64(h, 16);
            let h = hash_mix_u64(h, hash_iterm(a));
            hash_mix_u64(h, hash_iterm(b))
        }
        PTerm::Bisim(_, a, b) => {
            let h = hash_mix_u64(h, 20);
            let h = hash_mix_u64(h, hash_iterm(a));
            hash_mix_u64(h, hash_iterm(b))
        }
        PTerm::Not(x) => hash_mix_u64(hash_mix_u64(h, 17), hash_pterm(x)),
        PTerm::And(a, b) => {
            let h = hash_mix_u64(hash_mix_u64(h, 18), hash_pterm(a));
            hash_mix_u64(h, hash_pterm(b))
        }
        PTerm::Or(a, b) => {
            let h = hash_mix_u64(hash_mix_u64(h, 19), hash_pterm(a));
            hash_mix_u64(h, hash_pterm(b))
        }
        PTerm::Implies(a, b) => {
            let h = hash_mix_u64(hash_mix_u64(h, 21), hash_pterm(a));
            hash_mix_u64(h, hash_pterm(b))
        }
        PTerm::Iff(a, b) => {
            let h = hash_mix_u64(hash_mix_u64(h, 22), hash_pterm(a));
            hash_mix_u64(h, hash_pterm(b))
        }
        PTerm::Forall(x, _, body) => {
            let h = hash_bytes_u64(hash_mix_u64(h, 23), x.as_bytes());
            hash_mix_u64(h, hash_pterm(body))
        }
        PTerm::Exists(x, _, body) => {
            let h = hash_bytes_u64(hash_mix_u64(h, 24), x.as_bytes());
            hash_mix_u64(h, hash_pterm(body))
        }
        PTerm::App(name, args) => {
            let mut h = hash_bytes_u64(hash_mix_u64(h, 25), name.as_bytes());
            for a in args {
                h = hash_mix_u64(h, hash_iterm(a));
            }
            h
        }
    }
}

struct RuleIndex {
    tree: DiscrTree,
    interner: RefCell<TwoTierInterner>,
}

impl RuleIndex {
    fn from_rules(rules: &[RewriteRule]) -> Self {
        let mut builder = DiscrTreeBuilder::new();
        let mut interner = TwoTierInterner::new();
        let empty = HashSet::new();
        for (idx, r) in rules.iter().enumerate() {
            let keys = flatten_iterm(&r.from, &empty, &mut interner);
            builder.insert(&keys, idx as u32);
        }
        Self {
            tree: builder.freeze(),
            interner: RefCell::new(interner),
        }
    }

    #[crate::grows_stack]
    fn get(&self, rules: &[RewriteRule], key: &ITerm) -> Option<usize> {
        let empty = HashSet::new();
        let qkeys = {
            let mut interner = self.interner.borrow_mut();
            flatten_iterm(key, &empty, &mut interner)
        };
        for rid in self.tree.query(&qkeys) {
            let idx = rid as usize;
            if rules.get(idx).is_some_and(|r| r.from == *key) {
                return Some(idx);
            }
        }
        None
    }
}

fn find_matching_rule<'a>(
    cur: &ITerm,
    rules: &'a [RewriteRule],
    rule_index: Option<&RuleIndex>,
    bound: &[&str],
) -> Option<&'a RewriteRule> {
    let candidate = if let Some(index) = rule_index {
        let idx = index.get(rules, cur)?;
        &rules[idx]
    } else {
        rules.iter().find(|r| r.from == *cur)?
    };
    if !bound.is_empty()
        && bound
            .iter()
            .any(|&x| candidate.from.mentions(x) || candidate.to.mentions(x))
    {
        return None;
    }
    Some(candidate)
}

const MAX_COND_DEPTH: u8 = 3;

fn try_orient_eq(l: &ITerm, r: &ITerm) -> Option<RewriteRule> {
    let (l, r) = cancel_common_additive(l, r);
    if l == r {
        return None;
    }
    let (from, to) = match cmp_iterm(&l, &r) {
        Ordering::Greater => (l, r),
        Ordering::Less => (r, l),
        Ordering::Equal => return None,
    };
    if contains_iterm(&to, &from) {
        return None;
    }
    Some(RewriteRule { from, to, deps: Vec::new() })
}

fn extend_contextual(
    fact: &PTerm,
    rules: &[RewriteRule],
    ctx_facts: &[(Vec<usize>, PTerm)],
) -> (Vec<RewriteRule>, Vec<(Vec<usize>, PTerm)>) {
    let mut ext_rules = rules.to_vec();
    let mut ext_facts = ctx_facts.to_vec();
    let mut unpacked = Vec::new();
    unpack_fact(fact.clone(), Vec::new(), &mut unpacked);
    for f in unpacked {
        match &f.prop {
            PTerm::Eq(l, r) | PTerm::Cmp(IdxCmp::Eq, l, r) => {
                if let Some(rule) = try_orient_eq(l, r) {
                    if ext_rules.len() < MAX_RULES {
                        ext_rules.push(rule);
                    }
                }
            }
            _ => {}
        }
        ext_facts.push((f.deps, f.prop));
    }
    (ext_rules, ext_facts)
}

fn omega_discharge_side_cond(
    ctx_facts: &[(Vec<usize>, PTerm)],
    sorts: &SimpSorts,
    goal: &PTerm,
) -> Option<Vec<usize>> {
    let raw_hyps: Vec<PTerm> = ctx_facts.iter().map(|(_, p)| p.clone()).collect();
    let mut omega_sorts = crate::types::Sorts::default();
    for (v, s) in &sorts.vars {
        omega_sorts.vars.push((v.clone(), *s));
    }
    for (id, s) in &sorts.values {
        omega_sorts.values.push((*id, *s));
    }
    for f in &sorts.nat_fns {
        for arity in 0..=4 {
            omega_sorts.fns.push((f.clone(), arity, IntSort::Nat));
        }
    }
    for f in &sorts.int_fns {
        for arity in 0..=4 {
            omega_sorts.fns.push((f.clone(), arity, IntSort::Int));
        }
    }
    let proof = crate::omega::omega_entails(&raw_hyps, goal, &omega_sorts)?;
    let mut used = Vec::new();
    for i in proof.hyps_used() {
        if let Some((deps, _)) = ctx_facts.get(i) {
            extend_deps(&mut used, deps);
        }
    }
    Some(used)
}

#[crate::grows_stack]
fn discharge_preconditions<F>(
    preconditions: &[PTerm],
    subst: &[(String, ITerm)],
    rules: &[RewriteRule],
    rule_index: Option<&RuleIndex>,
    lemmas: &[LemmaRule],
    lemma_index: Option<&LemmaIndex>,
    sorts: &SimpSorts,
    reduce_idx: &F,
    ctx_facts: &[(Vec<usize>, PTerm)],
    cond_depth: u8,
) -> Option<Vec<usize>>
where
    F: Fn(&ITerm) -> ITerm,
{
    if preconditions.is_empty() {
        return Some(Vec::new());
    }
    if cond_depth >= MAX_COND_DEPTH {
        return None;
    }
    let mut all_deps = Vec::new();
    for pre in preconditions {
        let inst = subst_pterm_map(pre, subst);
        let mut local_used = Vec::new();
        let sp = simplify_prop_fixpoint_ctx(
            &inst,
            rules,
            rule_index,
            lemmas,
            lemma_index,
            sorts,
            reduce_idx,
            ctx_facts,
            cond_depth + 1,
            &mut local_used,
        );
        if sp == PTerm::Lit(true) {
            extend_deps(&mut all_deps, &local_used);
            continue;
        }
        if let Some((f_deps, _)) = ctx_facts.iter().find(|(_, p)| *p == sp) {
            extend_deps(&mut all_deps, &local_used);
            extend_deps(&mut all_deps, f_deps);
            continue;
        }
        if let Some(o_deps) = omega_discharge_side_cond(ctx_facts, sorts, &sp) {
            extend_deps(&mut all_deps, &local_used);
            extend_deps(&mut all_deps, &o_deps);
            continue;
        }
        return None;
    }
    Some(all_deps)
}

#[crate::grows_stack]
fn match_eq_lemma_ctx<F>(
    term: &ITerm,
    rules: &[RewriteRule],
    rule_index: Option<&RuleIndex>,
    lemmas: &[LemmaRule],
    lemma_index: Option<&LemmaIndex>,
    sorts: &SimpSorts,
    reduce_idx: &F,
    ctx_facts: &[(Vec<usize>, PTerm)],
    cond_depth: u8,
) -> Option<(ITerm, Vec<usize>)>
where
    F: Fn(&ITerm) -> ITerm,
{
    let try_one = |lemma: &LemmaRule| -> Option<(ITerm, Vec<usize>)> {
        let LemmaRule::Eq { params, preconditions, lhs, rhs, deps } = lemma else {
            return None;
        };
        let mut subst = Vec::new();
        if match_iterm_pat(lhs, term, params, sorts, &mut subst)
            && complete_lemma_substitution(params, &subst)
        {
            let next = subst_iterm_map(rhs, &subst);
            if next != *term {
                let pre_deps = discharge_preconditions(
                    preconditions,
                    &subst,
                    rules,
                    rule_index,
                    lemmas,
                    lemma_index,
                    sorts,
                    reduce_idx,
                    ctx_facts,
                    cond_depth,
                )?;
                let mut total = deps.clone();
                extend_deps(&mut total, &pre_deps);
                return Some((next, total));
            }
        }
        None
    };

    if let Some(idx) = lemma_index {
        for i in idx.query_eq(term) {
            if let Some(hit) = try_one(&lemmas[i]) {
                return Some(hit);
            }
        }
        None
    } else {
        for lemma in lemmas {
            if let Some(hit) = try_one(lemma) {
                return Some(hit);
            }
        }
        None
    }
}

#[cfg(test)]
fn match_eq_lemma(
    term: &ITerm,
    lemmas: &[LemmaRule],
    sorts: &SimpSorts,
) -> Option<(ITerm, Vec<usize>)> {
    match_eq_lemma_ctx(term, &[], None, lemmas, None, sorts, &ITerm::clone, &[], 0)
}

#[crate::grows_stack]
fn match_prop_lemma_ctx<F>(
    prop: &PTerm,
    rules: &[RewriteRule],
    rule_index: Option<&RuleIndex>,
    lemmas: &[LemmaRule],
    lemma_index: Option<&LemmaIndex>,
    sorts: &SimpSorts,
    reduce_idx: &F,
    ctx_facts: &[(Vec<usize>, PTerm)],
    cond_depth: u8,
) -> Option<Vec<usize>>
where
    F: Fn(&ITerm) -> ITerm,
{
    let try_one = |lemma: &LemmaRule| -> Option<Vec<usize>> {
        let LemmaRule::Prop { params, preconditions, prop: pat, deps } = lemma else {
            return None;
        };
        let mut subst = Vec::new();
        if match_pterm_pat(pat, prop, params, sorts, &mut subst)
            && complete_lemma_substitution(params, &subst)
        {
            let pre_deps = discharge_preconditions(
                preconditions,
                &subst,
                rules,
                rule_index,
                lemmas,
                lemma_index,
                sorts,
                reduce_idx,
                ctx_facts,
                cond_depth,
            )?;
            let mut total = deps.clone();
            extend_deps(&mut total, &pre_deps);
            return Some(total);
        }
        None
    };

    if let Some(idx) = lemma_index {
        for &i in &idx.prop_lemmas {
            if let Some(hit) = try_one(&lemmas[i]) {
                return Some(hit);
            }
        }
        None
    } else {
        for lemma in lemmas {
            if let Some(hit) = try_one(lemma) {
                return Some(hit);
            }
        }
        None
    }
}

#[cfg(test)]
fn match_prop_lemma(
    prop: &PTerm,
    lemmas: &[LemmaRule],
    sorts: &SimpSorts,
) -> Option<Vec<usize>> {
    match_prop_lemma_ctx(prop, &[], None, lemmas, None, sorts, &ITerm::clone, &[], 0)
}

fn simplify_iterm<F>(
    term: &ITerm,
    rules: &[RewriteRule],
    rule_index: Option<&RuleIndex>,
    bound: &mut Vec<&str>,
    lemmas: &[LemmaRule],
    sorts: &SimpSorts,
    reduce_idx: &F,
    used: &mut Vec<usize>,
    fuel: usize,
) -> ITerm
where
    F: Fn(&ITerm) -> ITerm,
{
    simplify_iterm_ctx(term, rules, rule_index, bound, lemmas, None, sorts, reduce_idx, &[], 0, used, fuel)
}

#[crate::grows_stack]
fn simplify_iterm_ctx<F>(
    term: &ITerm,
    rules: &[RewriteRule],
    rule_index: Option<&RuleIndex>,
    bound: &mut Vec<&str>,
    lemmas: &[LemmaRule],
    lemma_index: Option<&LemmaIndex>,
    sorts: &SimpSorts,
    reduce_idx: &F,
    ctx_facts: &[(Vec<usize>, PTerm)],
    cond_depth: u8,
    used: &mut Vec<usize>,
    fuel: usize,
) -> ITerm
where
    F: Fn(&ITerm) -> ITerm,
{
    if fuel == 0 {
        return term.clone();
    }

    // 1. Simplify children bottom-up.
    let mut cur = match term {
        ITerm::Bin(op, a, b) => ITerm::Bin(
            *op,
            Box::new(simplify_iterm_ctx(a, rules, rule_index, bound, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used, fuel - 1)),
            Box::new(simplify_iterm_ctx(b, rules, rule_index, bound, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used, fuel - 1)),
        ),
        ITerm::App(f, args) => ITerm::App(
            Box::new(simplify_iterm_ctx(f, rules, rule_index, bound, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used, fuel - 1)),
            args.iter()
                .map(|a| simplify_iterm_ctx(a, rules, rule_index, bound, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used, fuel - 1))
                .collect(),
        ),
        ITerm::Lam(x, body) => {
            // Avoid variable capture: only apply rules/lemmas that do not mention `x`.
            let safe_lemmas: Vec<LemmaRule> = lemmas
                .iter()
                .filter(|l| match l {
                    LemmaRule::Eq { params, lhs, rhs, .. } => {
                        let is_bound = params.iter().any(|(p, _)| p == x.as_str());
                        is_bound || (!lhs.mentions(x.as_str()) && !rhs.mentions(x.as_str()))
                    }
                    LemmaRule::Prop { .. } => false,
                })
                .cloned()
                .collect();
            bound.push(x.as_str());
            let next_body = simplify_iterm_ctx(
                body,
                rules,
                rule_index,
                bound,
                &safe_lemmas,
                None,
                sorts,
                reduce_idx,
                ctx_facts,
                cond_depth,
                used,
                fuel - 1,
            );
            bound.pop();
            ITerm::Lam(x.clone(), Box::new(next_body))
        }
        ITerm::Inst(call) => {
            let mut next = (**call).clone();
            for d in &mut next.dictionaries {
                *d = simplify_iterm_ctx(d, rules, rule_index, bound, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used, fuel - 1);
            }
            for arg in &mut next.arguments {
                match arg {
                    crate::types::IndexArgument::Value { value, .. }
                    | crate::types::IndexArgument::Evidence(value) => {
                        *value = simplify_iterm_ctx(
                            value,
                            rules,
                            rule_index,
                            bound,
                            lemmas,
                            lemma_index,
                            sorts,
                            reduce_idx,
                            ctx_facts,
                            cond_depth,
                            used,
                            fuel - 1,
                        );
                    }
                    _ => {}
                }
            }
            ITerm::Inst(Box::new(next))
        }
        ITerm::Proj(base, field) => ITerm::Proj(
            Box::new(simplify_iterm_ctx(base, rules, rule_index, bound, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used, fuel - 1)),
            field.clone(),
        ),
        ITerm::Force(inner) => ITerm::Force(Box::new(simplify_iterm_ctx(
            inner,
            rules,
            rule_index,
            bound,
            lemmas,
            lemma_index,
            sorts,
            reduce_idx,
            ctx_facts,
            cond_depth,
            used,
            fuel - 1,
        ))),
        ITerm::Delay(inner) => ITerm::Delay(Box::new(simplify_iterm_ctx(
            inner,
            rules,
            rule_index,
            bound,
            lemmas,
            lemma_index,
            sorts,
            reduce_idx,
            ctx_facts,
            cond_depth,
            used,
            fuel - 1,
        ))),
        ITerm::Codata(name, fields) => ITerm::Codata(
            name.clone(),
            fields
                .iter()
                .map(|(k, v)| (k.clone(), simplify_iterm_ctx(v, rules, rule_index, bound, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used, fuel - 1)))
                .collect(),
        ),
        other => other.clone(),
    };

    // 2. Apply matching oriented rewrite rule or `#[simplify]`/`#[simp]`/explicit lemma before algebraic expansion.
    if let Some(rule) = find_matching_rule(&cur, rules, rule_index, bound) {
        extend_deps(used, &rule.deps);
        return simplify_iterm_ctx(&rule.to, rules, rule_index, bound, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used, fuel - 1);
    }
    if let Some((next, deps)) = match_eq_lemma_ctx(&cur, rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth) {
        extend_deps(used, &deps);
        return simplify_iterm_ctx(&next, rules, rule_index, bound, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used, fuel - 1);
    }

    // 3. Beta-reduce lambda applications, codata projections, and normalize algebraically via Poly.
    if matches!(
        &cur,
        ITerm::App(f, args) if matches!(**f, ITerm::Lam(_, _)) && !args.is_empty()
    ) || matches!(&cur, ITerm::Proj(b, _) if matches!(**b, ITerm::Codata(_, _)))
        || matches!(&cur, ITerm::Force(i) if matches!(**i, ITerm::Delay(_)))
    {
        let beta = cur.normalize();
        if beta != cur {
            return simplify_iterm_ctx(&beta, rules, rule_index, bound, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used, fuel - 1);
        }
    }
    let poly_norm = poly_normalize(&cur);
    if poly_norm != cur {
        cur = poly_norm;
        // Re-check rules and lemmas after algebraic normalization (e.g. `y + x` -> `x + y`).
        if let Some(rule) = find_matching_rule(&cur, rules, rule_index, bound) {
            extend_deps(used, &rule.deps);
            return simplify_iterm_ctx(&rule.to, rules, rule_index, bound, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used, fuel - 1);
        }
        if let Some((next, deps)) = match_eq_lemma_ctx(&cur, rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth) {
            extend_deps(used, &deps);
            return simplify_iterm_ctx(&next, rules, rule_index, bound, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used, fuel - 1);
        }
    }

    // 4. Interleave bounded pure helper unfolding.
    if may_unfold(&cur) && cur.node_count_bounded(257) <= 256 {
        let unfolded = reduce_idx(&cur);
        if unfolded != cur && unfolded.node_count_bounded(513) <= 512 {
            return simplify_iterm_ctx(&unfolded, rules, rule_index, bound, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used, fuel - 1);
        }
    }

    cur
}

#[crate::grows_stack]
fn negate_prop(p: PTerm) -> PTerm {
    match p {
        PTerm::Lit(b) => PTerm::Lit(!b),
        PTerm::Not(q) => *q,
        PTerm::And(a, b) => PTerm::Or(Box::new(negate_prop(*a)), Box::new(negate_prop(*b))),
        PTerm::Or(a, b) => PTerm::And(Box::new(negate_prop(*a)), Box::new(negate_prop(*b))),
        PTerm::Eq(a, b) => PTerm::Cmp(IdxCmp::Ne, a, b),
        PTerm::Cmp(IdxCmp::Eq, a, b) => PTerm::Cmp(IdxCmp::Ne, a, b),
        PTerm::Cmp(IdxCmp::Ne, a, b) => PTerm::Cmp(IdxCmp::Eq, a, b),
        PTerm::Cmp(IdxCmp::Lt, a, b) => PTerm::Cmp(IdxCmp::Le, b, a),
        PTerm::Cmp(IdxCmp::Le, a, b) => PTerm::Cmp(IdxCmp::Lt, b, a),
        PTerm::Cmp(IdxCmp::Gt, a, b) => PTerm::Cmp(IdxCmp::Le, a, b),
        PTerm::Cmp(IdxCmp::Ge, a, b) => PTerm::Cmp(IdxCmp::Lt, a, b),
        PTerm::Pred(PredFn::NonZero, a) => PTerm::Cmp(IdxCmp::Eq, a, Box::new(ITerm::num(0))),
        other => PTerm::Not(Box::new(other)),
    }
}

#[crate::grows_stack]
fn is_complementary(a: &PTerm, b: &PTerm) -> bool {
    let empty_sorts = SimpSorts::default();
    let na = simplify_prop_once(
        &negate_prop(a.clone()),
        &[],
        None,
        &[],
        &empty_sorts,
        &|t| t.clone(),
        &mut Vec::new(),
    );
    na == *b
}

fn eval_cmp_from_diff(op: IdxCmp, a: &ITerm, b: &ITerm) -> Option<bool> {
    if a == b {
        return Some(matches!(op, IdxCmp::Eq | IdxCmp::Le | IdxCmp::Ge));
    }
    let pa = poly_of(a)?;
    let pb = poly_of(b)?;
    let diff = pa.sub(&pb)?;
    let c = diff.as_const()?;
    Some(match op {
        IdxCmp::Eq => c == 0,
        IdxCmp::Ne => c != 0,
        IdxCmp::Lt => c < 0,
        IdxCmp::Le => c <= 0,
        IdxCmp::Gt => c > 0,
        IdxCmp::Ge => c >= 0,
    })
}

#[crate::grows_stack]
fn is_nonneg_term(t: &ITerm, sorts: &SimpSorts) -> bool {
    if sorts.is_nat_term(t) {
        return true;
    }
    match t {
        ITerm::Bin(IdxOp::Add, a, b) => is_nonneg_term(a, sorts) && is_nonneg_term(b, sorts),
        ITerm::Bin(IdxOp::Mul, a, b) => {
            a.eq(b) || (is_nonneg_term(a, sorts) && is_nonneg_term(b, sorts))
        }
        _ => false,
    }
}

#[crate::grows_stack]
fn is_pos_term(t: &ITerm, sorts: &SimpSorts) -> bool {
    match t {
        ITerm::Num(s) => s.as_str().parse::<i128>().is_ok_and(|n| n > 0),
        ITerm::Bin(IdxOp::Add, a, b) => {
            (is_pos_term(a, sorts) && is_nonneg_term(b, sorts))
                || (is_nonneg_term(a, sorts) && is_pos_term(b, sorts))
        }
        ITerm::Bin(IdxOp::Mul, a, b) => is_pos_term(a, sorts) && is_pos_term(b, sorts),
        _ => false,
    }
}

fn is_zero_iterm(t: &ITerm) -> bool {
    matches!(t, ITerm::Num(s) if s.as_str() == "0")
}

#[crate::grows_stack]
fn simplify_cmp(op: IdxCmp, a: ITerm, b: ITerm, sorts: &SimpSorts) -> PTerm {
    // Canonicalize `>` to `<` and `>=` to `<=`.
    let (op, a, b) = match op {
        IdxCmp::Gt => (IdxCmp::Lt, b, a),
        IdxCmp::Ge => (IdxCmp::Le, b, a),
        other => (other, a, b),
    };
    if let Some(val) = eval_cmp_from_diff(op, &a, &b) {
        return PTerm::Lit(val);
    }
    let (a, b) = cancel_common_additive(&a, &b);
    if let Some(val) = eval_cmp_from_diff(op, &a, &b) {
        return PTerm::Lit(val);
    }
    // Built-in Nat / non-negativity / positivity comparison rules
    // (Lean's `Nat.zero_le`, `Nat.not_lt_zero`, `Nat.le_zero`, `Nat.succ_pos`, `Nat.succ_ne_zero`, `sq_nonneg`).
    match op {
        IdxCmp::Le => {
            if is_zero_iterm(&a) && is_nonneg_term(&b, sorts) {
                return PTerm::Lit(true);
            }
            if is_zero_iterm(&b) && is_pos_term(&a, sorts) {
                return PTerm::Lit(false);
            }
            if is_zero_iterm(&b) && is_nonneg_term(&a, sorts) {
                return simplify_cmp(IdxCmp::Eq, a, ITerm::num(0), sorts);
            }
        }
        IdxCmp::Lt => {
            if is_zero_iterm(&b) && is_nonneg_term(&a, sorts) {
                return PTerm::Lit(false);
            }
            if is_zero_iterm(&a) && is_pos_term(&b, sorts) {
                return PTerm::Lit(true);
            }
        }
        IdxCmp::Eq => {
            if (is_zero_iterm(&a) && is_pos_term(&b, sorts))
                || (is_zero_iterm(&b) && is_pos_term(&a, sorts))
            {
                return PTerm::Lit(false);
            }
        }
        IdxCmp::Ne => {
            if (is_zero_iterm(&a) && is_pos_term(&b, sorts))
                || (is_zero_iterm(&b) && is_pos_term(&a, sorts))
            {
                return PTerm::Lit(true);
            }
        }
        _ => {}
    }
    // Canonicalize symmetric comparison operand order so `a == b` and `b == a`
    // (and `a /= b` and `b /= a`) share one representation.
    let (a, b) = match op {
        IdxCmp::Eq | IdxCmp::Ne => {
            if cmp_iterm(&a, &b) == Ordering::Greater {
                (b, a)
            } else {
                (a, b)
            }
        }
        _ => (a, b),
    };
    PTerm::Cmp(op, Box::new(a), Box::new(b))
}

#[crate::grows_stack]
fn simplify_prop_once<F>(
    prop: &PTerm,
    rules: &[RewriteRule],
    rule_index: Option<&RuleIndex>,
    lemmas: &[LemmaRule],
    sorts: &SimpSorts,
    reduce_idx: &F,
    used: &mut Vec<usize>,
) -> PTerm
where
    F: Fn(&ITerm) -> ITerm,
{
    simplify_prop_once_ctx(prop, rules, rule_index, lemmas, None, sorts, reduce_idx, &[], 0, used)
}

#[crate::grows_stack]
fn simplify_prop_once_ctx<F>(
    prop: &PTerm,
    rules: &[RewriteRule],
    rule_index: Option<&RuleIndex>,
    lemmas: &[LemmaRule],
    lemma_index: Option<&LemmaIndex>,
    sorts: &SimpSorts,
    reduce_idx: &F,
    ctx_facts: &[(Vec<usize>, PTerm)],
    cond_depth: u8,
    used: &mut Vec<usize>,
) -> PTerm
where
    F: Fn(&ITerm) -> ITerm,
{
    let mut bound: Vec<&str> = Vec::new();
    let res = match prop {
        PTerm::Lit(b) => PTerm::Lit(*b),
        PTerm::Var(v) => PTerm::Var(v.clone()),
        PTerm::MVar(m) => PTerm::MVar(*m),
        PTerm::Eq(a, b) => {
            let sa = simplify_iterm_ctx(a, rules, rule_index, &mut bound, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used, MAX_TERM_FUEL);
            let sb = simplify_iterm_ctx(b, rules, rule_index, &mut bound, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used, MAX_TERM_FUEL);
            simplify_cmp(IdxCmp::Eq, sa, sb, sorts)
        }
        PTerm::Bisim(ty, a, b) => {
            let sa = simplify_iterm_ctx(a, rules, rule_index, &mut bound, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used, MAX_TERM_FUEL);
            let sb = simplify_iterm_ctx(b, rules, rule_index, &mut bound, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used, MAX_TERM_FUEL);
            PTerm::Bisim(ty.clone(), Box::new(sa), Box::new(sb))
        }
        PTerm::Cmp(op, a, b) => {
            let sa = simplify_iterm_ctx(a, rules, rule_index, &mut bound, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used, MAX_TERM_FUEL);
            let sb = simplify_iterm_ctx(b, rules, rule_index, &mut bound, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used, MAX_TERM_FUEL);
            simplify_cmp(*op, sa, sb, sorts)
        }
        PTerm::Pred(PredFn::NonZero, a) => {
            let sa = simplify_iterm_ctx(a, rules, rule_index, &mut bound, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used, MAX_TERM_FUEL);
            simplify_cmp(IdxCmp::Ne, sa, ITerm::num(0), sorts)
        }
        PTerm::Pred(pf, a) => {
            let sa = simplify_iterm_ctx(a, rules, rule_index, &mut bound, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used, MAX_TERM_FUEL);
            PTerm::Pred(*pf, Box::new(sa))
        }
        PTerm::Not(inner) => {
            let s = simplify_prop_once_ctx(inner, rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used);
            let neg = negate_prop(s);
            match &neg {
                PTerm::Not(_) | PTerm::Lit(_) => neg,
                _ => simplify_prop_once_ctx(&neg, rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used),
            }
        }
        PTerm::And(a, b) => {
            let sa = simplify_prop_once_ctx(a, rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used);
            if sa == PTerm::Lit(false) {
                return PTerm::Lit(false);
            }
            let sb = if !matches!(sa, PTerm::Lit(_)) {
                let (ext_rules, ext_facts) = extend_contextual(&sa, rules, ctx_facts);
                let s = simplify_prop_once_ctx(b, &ext_rules, None, lemmas, lemma_index, sorts, reduce_idx, &ext_facts, cond_depth, used);
                if ext_facts.iter().any(|(_, p)| *p == s) { PTerm::Lit(true) } else { s }
            } else {
                simplify_prop_once_ctx(b, rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used)
            };
            match (&sa, &sb) {
                (PTerm::Lit(true), _) => sb,
                (_, PTerm::Lit(true)) => sa,
                (_, PTerm::Lit(false)) => PTerm::Lit(false),
                _ if sa == sb => sa,
                _ if is_complementary(&sa, &sb) => PTerm::Lit(false),
                (_, PTerm::Or(x, y)) if **x == sa || **y == sa => sa,
                (PTerm::Or(x, y), _) if **x == sb || **y == sb => sb,
                (_, PTerm::Or(x, y)) if is_complementary(&sa, x) => {
                    let y = (**y).clone();
                    simplify_prop_once_ctx(&PTerm::And(Box::new(sa), Box::new(y)), rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used)
                }
                (_, PTerm::Or(x, y)) if is_complementary(&sa, y) => {
                    let x = (**x).clone();
                    simplify_prop_once_ctx(&PTerm::And(Box::new(sa), Box::new(x)), rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used)
                }
                (PTerm::Or(x, y), _) if is_complementary(&sb, x) => {
                    let y = (**y).clone();
                    simplify_prop_once_ctx(&PTerm::And(Box::new(y), Box::new(sb)), rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used)
                }
                (PTerm::Or(x, y), _) if is_complementary(&sb, y) => {
                    let x = (**x).clone();
                    simplify_prop_once_ctx(&PTerm::And(Box::new(x), Box::new(sb)), rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used)
                }
                _ => {
                    if cmp_pterm(&sa, &sb) == Ordering::Greater {
                        PTerm::And(Box::new(sb), Box::new(sa))
                    } else {
                        PTerm::And(Box::new(sa), Box::new(sb))
                    }
                }
            }
        }
        PTerm::Or(a, b) => {
            let sa = simplify_prop_once_ctx(a, rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used);
            if sa == PTerm::Lit(true) {
                return PTerm::Lit(true);
            }
            let sb = if !matches!(sa, PTerm::Lit(_)) {
                let neg_sa = negate_prop(sa.clone());
                let (ext_rules, ext_facts) = extend_contextual(&neg_sa, rules, ctx_facts);
                let s = simplify_prop_once_ctx(b, &ext_rules, None, lemmas, lemma_index, sorts, reduce_idx, &ext_facts, cond_depth, used);
                if ext_facts.iter().any(|(_, p)| *p == s) { PTerm::Lit(true) } else { s }
            } else {
                simplify_prop_once_ctx(b, rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used)
            };
            match (&sa, &sb) {
                (PTerm::Lit(false), _) => sb,
                (_, PTerm::Lit(false)) => sa,
                (_, PTerm::Lit(true)) => PTerm::Lit(true),
                _ if sa == sb => sa,
                _ if is_complementary(&sa, &sb) => PTerm::Lit(true),
                (_, PTerm::And(x, y)) if **x == sa || **y == sa => sa,
                (PTerm::And(x, y), _) if **x == sb || **y == sb => sb,
                (_, PTerm::And(x, y)) if is_complementary(&sa, x) => {
                    let y = (**y).clone();
                    simplify_prop_once_ctx(&PTerm::Or(Box::new(sa), Box::new(y)), rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used)
                }
                (_, PTerm::And(x, y)) if is_complementary(&sa, y) => {
                    let x = (**x).clone();
                    simplify_prop_once_ctx(&PTerm::Or(Box::new(sa), Box::new(x)), rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used)
                }
                (PTerm::And(x, y), _) if is_complementary(&sb, x) => {
                    let y = (**y).clone();
                    simplify_prop_once_ctx(&PTerm::Or(Box::new(y), Box::new(sb)), rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used)
                }
                (PTerm::And(x, y), _) if is_complementary(&sb, y) => {
                    let x = (**x).clone();
                    simplify_prop_once_ctx(&PTerm::Or(Box::new(x), Box::new(sb)), rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used)
                }
                _ => {
                    if cmp_pterm(&sa, &sb) == Ordering::Greater {
                        PTerm::Or(Box::new(sb), Box::new(sa))
                    } else {
                        PTerm::Or(Box::new(sa), Box::new(sb))
                    }
                }
            }
        }
        PTerm::Implies(a, b) => {
            let sa = simplify_prop_once_ctx(a, rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used);
            if sa == PTerm::Lit(false) {
                return PTerm::Lit(true);
            }
            let sb = if !matches!(sa, PTerm::Lit(_)) {
                let (ext_rules, ext_facts) = extend_contextual(&sa, rules, ctx_facts);
                let s = simplify_prop_once_ctx(b, &ext_rules, None, lemmas, lemma_index, sorts, reduce_idx, &ext_facts, cond_depth, used);
                if ext_facts.iter().any(|(_, p)| *p == s) { PTerm::Lit(true) } else { s }
            } else {
                simplify_prop_once_ctx(b, rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used)
            };
            match (&sa, &sb) {
                (PTerm::Lit(true), _) => sb,
                (_, PTerm::Lit(true)) => PTerm::Lit(true),
                (_, PTerm::Lit(false)) => negate_prop(sa),
                _ if sa == sb => PTerm::Lit(true),
                _ if is_complementary(&sa, &sb) => sb,
                _ => PTerm::Implies(Box::new(sa), Box::new(sb)),
            }
        }
        PTerm::Iff(a, b) => {
            let sa = simplify_prop_once_ctx(a, rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used);
            let sb = simplify_prop_once_ctx(b, rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used);
            match (&sa, &sb) {
                (PTerm::Lit(true), _) => sb,
                (_, PTerm::Lit(true)) => sa,
                (PTerm::Lit(false), _) => negate_prop(sb),
                (_, PTerm::Lit(false)) => negate_prop(sa),
                _ if sa == sb => PTerm::Lit(true),
                _ if is_complementary(&sa, &sb) => PTerm::Lit(false),
                _ => PTerm::Iff(Box::new(sa), Box::new(sb)),
            }
        }
        PTerm::Forall(x, ty, body) => {
            let sb = simplify_prop_once_ctx(body, rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used);
            if sb == PTerm::Lit(true) {
                PTerm::Lit(true)
            } else if sb == PTerm::Lit(false) && matches!(ty.as_ref(), crate::types::Ty::Nat | crate::types::Ty::Int) {
                PTerm::Lit(false)
            } else if let PTerm::Implies(lhs, rhs) = &sb {
                let eq_rhs = match lhs.as_ref() {
                    PTerm::Eq(u, v) | PTerm::Cmp(IdxCmp::Eq, u, v) => {
                        if matches!(u.as_ref(), ITerm::Var(n) if n.as_str() == x.as_str())
                            && !iterm_mentions_var(v, x)
                        {
                            Some(v.as_ref())
                        } else if matches!(v.as_ref(), ITerm::Var(n) if n.as_str() == x.as_str())
                            && !iterm_mentions_var(u, x)
                        {
                            Some(u.as_ref())
                        } else {
                            None
                        }
                    }
                    _ => None,
                };
                if let Some(e) = eq_rhs {
                    let inst = rhs.subst(x, e);
                    simplify_prop_once_ctx(&inst, rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used)
                } else {
                    PTerm::Forall(x.clone(), ty.clone(), Box::new(sb))
                }
            } else {
                PTerm::Forall(x.clone(), ty.clone(), Box::new(sb))
            }
        }
        PTerm::Exists(x, ty, body) => {
            let sb = simplify_prop_once_ctx(body, rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used);
            if sb == PTerm::Lit(false) {
                PTerm::Lit(false)
            } else if sb == PTerm::Lit(true) && matches!(ty.as_ref(), crate::types::Ty::Nat | crate::types::Ty::Int) {
                PTerm::Lit(true)
            } else {
                fn extract_eq<'a>(p: &'a PTerm, x: &str) -> Option<&'a ITerm> {
                    match p {
                        PTerm::Eq(u, v) | PTerm::Cmp(IdxCmp::Eq, u, v) => {
                            if matches!(u.as_ref(), ITerm::Var(n) if n.as_str() == x)
                                && !iterm_mentions_var(v, x)
                            {
                                Some(v.as_ref())
                            } else if matches!(v.as_ref(), ITerm::Var(n) if n.as_str() == x)
                                && !iterm_mentions_var(u, x)
                            {
                                Some(u.as_ref())
                            } else {
                                None
                            }
                        }
                        _ => None,
                    }
                }
                if extract_eq(&sb, x).is_some() {
                    PTerm::Lit(true)
                } else if let PTerm::And(l, r) = &sb {
                    if let Some(e) = extract_eq(l, x) {
                        let inst = r.subst(x, e);
                        simplify_prop_once_ctx(&inst, rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used)
                    } else if let Some(e) = extract_eq(r, x) {
                        let inst = l.subst(x, e);
                        simplify_prop_once_ctx(&inst, rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used)
                    } else {
                        PTerm::Exists(x.clone(), ty.clone(), Box::new(sb))
                    }
                } else {
                    PTerm::Exists(x.clone(), ty.clone(), Box::new(sb))
                }
            }
        }
        PTerm::App(name, args) => {
            let sargs = args
                .iter()
                .map(|a| simplify_iterm_ctx(a, rules, rule_index, &mut bound, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used, MAX_TERM_FUEL))
                .collect();
            PTerm::App(name.clone(), sargs)
        }
    };
    if !matches!(res, PTerm::Lit(_)) {
        if let Some(deps) = match_prop_lemma_ctx(&res, rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth) {
            extend_deps(used, &deps);
            return PTerm::Lit(true);
        }
    }
    res
}

#[crate::grows_stack]
fn simplify_prop_fixpoint_ctx<F>(
    prop: &PTerm,
    rules: &[RewriteRule],
    rule_index: Option<&RuleIndex>,
    lemmas: &[LemmaRule],
    lemma_index: Option<&LemmaIndex>,
    sorts: &SimpSorts,
    reduce_idx: &F,
    ctx_facts: &[(Vec<usize>, PTerm)],
    cond_depth: u8,
    used: &mut Vec<usize>,
) -> PTerm
where
    F: Fn(&ITerm) -> ITerm,
{
    let mut cur = prop.clone();
    for _ in 0..MAX_SIMP_PASSES {
        if !lemmas.is_empty() {
            let rewritten = simplify_prop_once_ctx(&cur, rules, rule_index, lemmas, lemma_index, sorts, &ITerm::clone, ctx_facts, cond_depth, used);
            if rewritten != cur {
                cur = rewritten;
                continue;
            }
        }
        let next = simplify_prop_once_ctx(&cur, rules, rule_index, lemmas, lemma_index, sorts, reduce_idx, ctx_facts, cond_depth, used);
        if next == cur {
            break;
        }
        cur = next;
    }
    cur
}

// ---------------------------------------------------------------------------
// Hypothesis unpacking, equality orientation, and bounded inter-reduction
// ---------------------------------------------------------------------------

#[crate::grows_stack]
fn unpack_fact(prop: PTerm, deps: Vec<usize>, out: &mut Vec<Fact>) {
    match prop {
        PTerm::Lit(true) => {}
        PTerm::And(a, b) => {
            unpack_fact(*a, deps.clone(), out);
            unpack_fact(*b, deps, out);
        }
        other => out.push(Fact { prop: other, deps }),
    }
}

struct SimpContext {
    rules: Vec<RewriteRule>,
    rule_index: RuleIndex,
    unique_facts: Vec<Fact>,
    fact_head: HashMap<u64, usize>,
    fact_next: Vec<Option<usize>>,
    contradiction: Option<Vec<usize>>,
}

impl SimpContext {
    fn find_fact_deps(&self, prop: &PTerm) -> Option<&[usize]> {
        let mut cur = self.fact_head.get(&hash_pterm(prop)).copied();
        while let Some(idx) = cur {
            if self.unique_facts[idx].prop == *prop {
                return Some(&self.unique_facts[idx].deps);
            }
            cur = self.fact_next[idx];
        }
        None
    }
}

fn build_context<F>(
    hyps: &[(Vec<usize>, PTerm)],
    lemmas: &[LemmaRule],
    lemma_index: Option<&LemmaIndex>,
    sorts: &SimpSorts,
    reduce_idx: &F,
) -> SimpContext
where
    F: Fn(&ITerm) -> ITerm,
{
    // 1. Simplify and unpack raw hypotheses (newest-first so fresher bindings
    //    take precedence when multiple rules share a LHS).
    let mut initial_facts: Vec<Fact> = Vec::new();
    let mut contradiction: Option<Vec<usize>> = None;

    for (base_deps, raw_prop) in hyps.iter().rev() {
        let mut deps = base_deps.clone();
        let simplified = simplify_prop_fixpoint_ctx(
            raw_prop,
            &[],
            None,
            lemmas,
            lemma_index,
            sorts,
            reduce_idx,
            &[],
            0,
            &mut deps,
        );
        if simplified == PTerm::Lit(false) && contradiction.is_none() {
            contradiction = Some(deps.clone());
        }
        unpack_fact(simplified, deps, &mut initial_facts);
    }

    // Also harvest antisymmetric `a <= b && b <= a` equalities from initial facts in O(F).
    let mut eq_queue: VecDeque<(ITerm, ITerm, Vec<usize>)> = VecDeque::new();
    for f in &initial_facts {
        if let PTerm::Cmp(IdxCmp::Eq, l, r) | PTerm::Eq(l, r) = &f.prop {
            eq_queue.push_back(((**l).clone(), (**r).clone(), f.deps.clone()));
        }
    }
    let mut le_buckets: HashMap<u64, Vec<usize>> = HashMap::new();
    for (i, f) in initial_facts.iter().enumerate() {
        if let PTerm::Cmp(IdxCmp::Le, a, b) = &f.prop {
            let ha = hash_iterm(a);
            let hb = hash_iterm(b);
            let h_rev = hash_mix_u64(hb, ha);
            if let Some(cands) = le_buckets.get(&h_rev) {
                for &j in cands {
                    if let PTerm::Cmp(IdxCmp::Le, c, d) = &initial_facts[j].prop {
                        if **c == **b && **d == **a {
                            eq_queue.push_back((
                                (**c).clone(),
                                (**d).clone(),
                                merge_deps(&initial_facts[j].deps, &f.deps),
                            ));
                        }
                    }
                }
            }
            let h_fwd = hash_mix_u64(ha, hb);
            le_buckets.entry(h_fwd).or_default().push(i);
        }
    }

    // 2. Build terminating, inter-reduced oriented rewrite system with O(1) index.
    let mut rules: Vec<RewriteRule> = Vec::new();
    let mut rule_index = RuleIndex::from_rules(&rules);
    let mut steps = 0usize;

    while let Some((raw_l, raw_r, mut deps)) = eq_queue.pop_front() {
        if steps >= MAX_COMPLETION_STEPS {
            break;
        }
        steps += 1;

        let mut bound = Vec::new();
        let l = simplify_iterm(&raw_l, &rules, Some(&rule_index), &mut bound, lemmas, sorts, reduce_idx, &mut deps, MAX_TERM_FUEL);
        let r = simplify_iterm(&raw_r, &rules, Some(&rule_index), &mut bound, lemmas, sorts, reduce_idx, &mut deps, MAX_TERM_FUEL);
        let (l, r) = cancel_common_additive(&l, &r);
        if l == r {
            continue;
        }
        if let Some(false) = eval_cmp_from_diff(IdxCmp::Eq, &l, &r) {
            if contradiction.is_none() {
                contradiction = Some(deps);
            }
            continue;
        }

        let (from, to) = match cmp_iterm(&l, &r) {
            Ordering::Greater => (l, r),
            Ordering::Less => (r, l),
            Ordering::Equal => continue,
        };
        if contains_iterm(&to, &from) {
            continue;
        }

        if let Some(idx) = rule_index.get(&rules, &from) {
            let existing = &mut rules[idx];
            let pair_deps = merge_deps(&deps, &existing.deps);
            if existing.to != to {
                eq_queue.push_back((existing.to.clone(), to.clone(), pair_deps));
                if cmp_iterm(&existing.to, &to) == Ordering::Greater {
                    existing.to = to;
                    existing.deps = deps;
                }
            }
            continue;
        }

        if rules.len() >= MAX_RULES {
            continue;
        }

        let new_rule = RewriteRule { from: from.clone(), to: to.clone(), deps: deps.clone() };
        // Inter-reduce existing rules with the newly oriented rule so chains
        // and congruence pairs (`f b == 5` + `b -> a` => `f a -> 5`) close.
        let mut kept: Vec<RewriteRule> = Vec::with_capacity(rules.len() + 1);
        for old in rules.drain(..) {
            if contains_iterm(&old.from, &from) {
                eq_queue.push_back((old.from, old.to, old.deps));
            } else if contains_iterm(&old.to, &from) {
                let mut new_deps = old.deps;
                let mut rb = Vec::new();
                let reduced_to = simplify_iterm(
                    &old.to,
                    std::slice::from_ref(&new_rule),
                    None,
                    &mut rb,
                    lemmas,
                    sorts,
                    reduce_idx,
                    &mut new_deps,
                    MAX_TERM_FUEL,
                );
                if old.from != reduced_to && !contains_iterm(&reduced_to, &old.from) {
                    kept.push(RewriteRule { from: old.from, to: reduced_to, deps: new_deps });
                } else {
                    eq_queue.push_back((old.from, reduced_to, new_deps));
                }
            } else {
                kept.push(old);
            }
        }
        kept.push(new_rule);
        rules = kept;
        rule_index = RuleIndex::from_rules(&rules);
    }

    // 3. Simplify all hypotheses under the completed rewrite rules and index unique facts.
    let mut simplified_facts: Vec<Fact> = Vec::new();
    for f in initial_facts {
        let mut deps = f.deps;
        let sp = simplify_prop_fixpoint_ctx(
            &f.prop,
            &rules,
            Some(&rule_index),
            lemmas,
            lemma_index,
            sorts,
            reduce_idx,
            &[],
            0,
            &mut deps,
        );
        if sp == PTerm::Lit(false) && contradiction.is_none() {
            contradiction = Some(deps.clone());
        }
        unpack_fact(sp, deps, &mut simplified_facts);
    }

    let mut unique_facts: Vec<Fact> = Vec::with_capacity(simplified_facts.len());
    let mut fact_head: HashMap<u64, usize> = HashMap::with_capacity(simplified_facts.len());
    let mut fact_next: Vec<Option<usize>> = Vec::with_capacity(simplified_facts.len());
    for f in simplified_facts {
        let h = hash_pterm(&f.prop);
        let mut cur = fact_head.get(&h).copied();
        let mut matched_idx = None;
        while let Some(idx) = cur {
            if unique_facts[idx].prop == f.prop {
                matched_idx = Some(idx);
                break;
            }
            cur = fact_next[idx];
        }
        if let Some(idx) = matched_idx {
            if f.deps.len() < unique_facts[idx].deps.len() {
                unique_facts[idx].deps = f.deps;
            }
        } else {
            let idx = unique_facts.len();
            unique_facts.push(f);
            fact_next.push(fact_head.insert(h, idx));
        }
    }

    let ctx = SimpContext {
        rules,
        rule_index,
        unique_facts,
        fact_head,
        fact_next,
        contradiction: None,
    };

    // 4. Detect pairwise contradictory hypotheses (`p` and `Not p`, `a == b` and `a /= b`, etc.) in O(F).
    if contradiction.is_none() {
        let empty_sorts = SimpSorts::default();
        for f in &ctx.unique_facts {
            let neg_f = simplify_prop_once(
                &negate_prop(f.prop.clone()),
                &[],
                None,
                &[],
                &empty_sorts,
                &|t| t.clone(),
                &mut Vec::new(),
            );
            if let Some(other_deps) = ctx.find_fact_deps(&neg_f) {
                contradiction = Some(merge_deps(&f.deps, other_deps));
                break;
            }
        }
    }

    SimpContext { contradiction, ..ctx }
}

// ---------------------------------------------------------------------------
// Goal proving & sequential simplification / `rw` rewriting
// ---------------------------------------------------------------------------

#[crate::grows_stack]
fn prove_subgoal<F>(
    ctx: &SimpContext,
    lemmas: &[LemmaRule],
    lemma_index: &LemmaIndex,
    sorts: &SimpSorts,
    goal: &PTerm,
    reduce_idx: &F,
    depth: usize,
) -> Option<Vec<usize>>
where
    F: Fn(&ITerm) -> ITerm,
{
    let ctx_facts: Vec<(Vec<usize>, PTerm)> = ctx
        .unique_facts
        .iter()
        .map(|f| (f.deps.clone(), f.prop.clone()))
        .collect();
    let mut used: Vec<usize> = Vec::new();
    let norm = simplify_prop_fixpoint_ctx(
        goal,
        &ctx.rules,
        Some(&ctx.rule_index),
        lemmas,
        Some(lemma_index),
        sorts,
        reduce_idx,
        &ctx_facts,
        0,
        &mut used,
    );

    if norm == PTerm::Lit(true) {
        return Some(used);
    }

    // O(1) lookup against simplified scoped hypotheses (storing fewest deps).
    if let Some(f_deps) = ctx.find_fact_deps(&norm) {
        return Some(merge_deps(&used, f_deps));
    }

    if depth > 0 {
        match &norm {
            PTerm::And(a, b) => {
                let u1 = prove_subgoal(ctx, lemmas, lemma_index, sorts, a, reduce_idx, depth - 1)?;
                let u2 = prove_subgoal(ctx, lemmas, lemma_index, sorts, b, reduce_idx, depth - 1)?;
                return Some(merge_deps(&used, &merge_deps(&u1, &u2)));
            }
            PTerm::Or(a, b) => {
                if let Some(u1) = prove_subgoal(ctx, lemmas, lemma_index, sorts, a, reduce_idx, depth - 1) {
                    return Some(merge_deps(&used, &u1));
                }
                if let Some(u2) = prove_subgoal(ctx, lemmas, lemma_index, sorts, b, reduce_idx, depth - 1) {
                    return Some(merge_deps(&used, &u2));
                }
            }
            _ => {}
        }
    }

    // Ex falso: only after direct proof attempts fail, so unrelated contradictions
    // never taint a proof that needs zero hypotheses.
    if let Some(contra_deps) = &ctx.contradiction {
        return Some(contra_deps.clone());
    }

    None
}

fn lift_hyps(hyps: &[(Option<usize>, PTerm)]) -> Vec<(Vec<usize>, PTerm)> {
    hyps.iter()
        .map(|(id, p)| ((*id).into_iter().collect(), p.clone()))
        .collect()
}

/// Public entry point for `simp` tactic discharge (without extra lemmas).
pub(crate) fn simp_discharge<F>(
    hyps: &[(Option<usize>, PTerm)],
    goal: &PTerm,
    reduce_idx: &F,
) -> Option<Vec<usize>>
where
    F: Fn(&ITerm) -> ITerm,
{
    let lifted = lift_hyps(hyps);
    simp_discharge_with(&lifted, &[], &SimpSorts::default(), goal, reduce_idx)
}

/// Public entry point for `simp` tactic discharge with `#[simp]` and explicit lemmas.
pub(crate) fn simp_discharge_with<F>(
    hyps: &[(Vec<usize>, PTerm)],
    lemmas: &[LemmaRule],
    sorts: &SimpSorts,
    goal: &PTerm,
    reduce_idx: &F,
) -> Option<Vec<usize>>
where
    F: Fn(&ITerm) -> ITerm,
{
    let lemma_index = LemmaIndex::build(lemmas);
    // Fast path: check if the goal simplifies to True with zero hypotheses
    // (only using lemmas), so we never touch unrelated scoped facts when the
    // goal is self-evident.
    let mut zero_used = Vec::new();
    let self_simplified =
        simplify_prop_fixpoint_ctx(goal, &[], None, lemmas, Some(&lemma_index), sorts, reduce_idx, &[], 0, &mut zero_used);
    if self_simplified == PTerm::Lit(true) {
        return Some(zero_used);
    }

    let ctx = build_context(hyps, lemmas, Some(&lemma_index), sorts, reduce_idx);
    prove_subgoal(&ctx, lemmas, &lemma_index, sorts, goal, reduce_idx, MAX_SUBGOAL_DEPTH)
}

/// Outcome of a sequential `simp` / `simp [...]` step: either directly closed
/// the goal (with used dep indices) or transformed the goal and hypotheses.
pub(crate) enum SimpStepResult {
    Closed(Vec<usize>),
    Transformed {
        goal: PTerm,
        goal_deps: Vec<usize>,
        hyps: Vec<(Vec<usize>, PTerm)>,
    },
}

/// Run one sequential `simp` / `simp [...]` step on `(goal, hyps)`.
pub(crate) fn simp_step_with<F>(
    hyps: &[(Vec<usize>, PTerm)],
    lemmas: &[LemmaRule],
    sorts: &SimpSorts,
    goal: &PTerm,
    reduce_idx: &F,
) -> SimpStepResult
where
    F: Fn(&ITerm) -> ITerm,
{
    let lemma_index = LemmaIndex::build(lemmas);
    let mut zero_used = Vec::new();
    let self_simplified =
        simplify_prop_fixpoint_ctx(goal, &[], None, lemmas, Some(&lemma_index), sorts, reduce_idx, &[], 0, &mut zero_used);
    if self_simplified == PTerm::Lit(true) {
        return SimpStepResult::Closed(zero_used);
    }

    let ctx = build_context(hyps, lemmas, Some(&lemma_index), sorts, reduce_idx);
    if let Some(used) = prove_subgoal(&ctx, lemmas, &lemma_index, sorts, goal, reduce_idx, MAX_SUBGOAL_DEPTH) {
        return SimpStepResult::Closed(used);
    }

    let ctx_facts: Vec<(Vec<usize>, PTerm)> = ctx
        .unique_facts
        .iter()
        .map(|f| (f.deps.clone(), f.prop.clone()))
        .collect();
    let mut goal_deps = Vec::new();
    let new_goal = simplify_prop_fixpoint_ctx(
        goal,
        &ctx.rules,
        Some(&ctx.rule_index),
        lemmas,
        Some(&lemma_index),
        sorts,
        reduce_idx,
        &ctx_facts,
        0,
        &mut goal_deps,
    );
    if new_goal == PTerm::Lit(true) {
        return SimpStepResult::Closed(goal_deps);
    }

    // Preserve both simplified facts and original hypotheses so downstream
    // solvers (`omega`, `grind`) see all simplified forms with exact dep sets.
    let mut new_hyps: Vec<(Vec<usize>, PTerm)> = Vec::with_capacity(ctx.unique_facts.len() + hyps.len());
    for f in ctx.unique_facts {
        new_hyps.push((f.deps, f.prop));
    }
    SimpStepResult::Transformed { goal: new_goal, goal_deps, hyps: new_hyps }
}

#[crate::grows_stack]
fn rw_iterm_single(
    term: &ITerm,
    params: &[(String, ParamSort)],
    lhs: &ITerm,
    rhs: &ITerm,
    sorts: &SimpSorts,
    changed: &mut bool,
) -> ITerm {
    let mut subst = Vec::new();
    if match_iterm_pat(lhs, term, params, sorts, &mut subst)
        && complete_lemma_substitution(params, &subst)
    {
        let next = subst_iterm_map(rhs, &subst);
        *changed = true;
        return next;
    }
    match term {
        ITerm::Bin(op, a, b) => ITerm::Bin(
            *op,
            Box::new(rw_iterm_single(a, params, lhs, rhs, sorts, changed)),
            Box::new(rw_iterm_single(b, params, lhs, rhs, sorts, changed)),
        ),
        ITerm::App(f, args) => ITerm::App(
            Box::new(rw_iterm_single(f, params, lhs, rhs, sorts, changed)),
            args.iter()
                .map(|a| rw_iterm_single(a, params, lhs, rhs, sorts, changed))
                .collect(),
        ),
        ITerm::Lam(x, body) => {
            let bound = params.iter().any(|(p, _)| p == x.as_str());
            if !bound && (lhs.mentions(x.as_str()) || rhs.mentions(x.as_str())) {
                term.clone()
            } else {
                ITerm::Lam(
                    x.clone(),
                    Box::new(rw_iterm_single(body, params, lhs, rhs, sorts, changed)),
                )
            }
        }
        ITerm::Inst(call) => {
            let mut next = (**call).clone();
            for d in &mut next.dictionaries {
                *d = rw_iterm_single(d, params, lhs, rhs, sorts, changed);
            }
            for arg in &mut next.arguments {
                match arg {
                    crate::types::IndexArgument::Value { value, .. }
                    | crate::types::IndexArgument::Evidence(value) => {
                        *value = rw_iterm_single(value, params, lhs, rhs, sorts, changed);
                    }
                    _ => {}
                }
            }
            ITerm::Inst(Box::new(next))
        }
        other => other.clone(),
    }
}

#[crate::grows_stack]
fn rw_pterm_single(
    prop: &PTerm,
    params: &[(String, ParamSort)],
    lhs: &ITerm,
    rhs: &ITerm,
    sorts: &SimpSorts,
    changed: &mut bool,
) -> PTerm {
    match prop {
        PTerm::Lit(b) => PTerm::Lit(*b),
        PTerm::Var(v) => PTerm::Var(v.clone()),
        PTerm::MVar(m) => PTerm::MVar(*m),
        PTerm::Eq(a, b) => PTerm::Eq(
            Box::new(rw_iterm_single(a, params, lhs, rhs, sorts, changed)),
            Box::new(rw_iterm_single(b, params, lhs, rhs, sorts, changed)),
        ),
        PTerm::Bisim(ty, a, b) => PTerm::Bisim(
            ty.clone(),
            Box::new(rw_iterm_single(a, params, lhs, rhs, sorts, changed)),
            Box::new(rw_iterm_single(b, params, lhs, rhs, sorts, changed)),
        ),
        PTerm::Cmp(op, a, b) => PTerm::Cmp(
            *op,
            Box::new(rw_iterm_single(a, params, lhs, rhs, sorts, changed)),
            Box::new(rw_iterm_single(b, params, lhs, rhs, sorts, changed)),
        ),
        PTerm::Pred(pf, a) => {
            PTerm::Pred(*pf, Box::new(rw_iterm_single(a, params, lhs, rhs, sorts, changed)))
        }
        PTerm::Not(inner) => {
            PTerm::Not(Box::new(rw_pterm_single(inner, params, lhs, rhs, sorts, changed)))
        }
        PTerm::And(a, b) => PTerm::And(
            Box::new(rw_pterm_single(a, params, lhs, rhs, sorts, changed)),
            Box::new(rw_pterm_single(b, params, lhs, rhs, sorts, changed)),
        ),
        PTerm::Or(a, b) => PTerm::Or(
            Box::new(rw_pterm_single(a, params, lhs, rhs, sorts, changed)),
            Box::new(rw_pterm_single(b, params, lhs, rhs, sorts, changed)),
        ),
        PTerm::Implies(a, b) => PTerm::Implies(
            Box::new(rw_pterm_single(a, params, lhs, rhs, sorts, changed)),
            Box::new(rw_pterm_single(b, params, lhs, rhs, sorts, changed)),
        ),
        PTerm::Iff(a, b) => PTerm::Iff(
            Box::new(rw_pterm_single(a, params, lhs, rhs, sorts, changed)),
            Box::new(rw_pterm_single(b, params, lhs, rhs, sorts, changed)),
        ),
        PTerm::Forall(x, ty, body) => {
            if params.iter().any(|(p, _)| p == x) {
                prop.clone()
            } else {
                PTerm::Forall(
                    x.clone(),
                    ty.clone(),
                    Box::new(rw_pterm_single(body, params, lhs, rhs, sorts, changed)),
                )
            }
        }
        PTerm::Exists(x, ty, body) => {
            if params.iter().any(|(p, _)| p == x) {
                prop.clone()
            } else {
                PTerm::Exists(
                    x.clone(),
                    ty.clone(),
                    Box::new(rw_pterm_single(body, params, lhs, rhs, sorts, changed)),
                )
            }
        }
        PTerm::App(name, args) => PTerm::App(
            name.clone(),
            args.iter()
                .map(|a| rw_iterm_single(a, params, lhs, rhs, sorts, changed))
                .collect(),
        ),
    }
}

/// Apply one `rw` equality rule across a goal proposition (top-down, non-recursive
/// into the replacement so it always terminates even for `<-` rules).
/// Returns `Some((new_goal, deps))` if at least one subterm matched, else `None`.
pub(crate) fn rw_prop_once(
    prop: &PTerm,
    rule: &LemmaRule,
    sorts: &SimpSorts,
) -> Option<(PTerm, Vec<usize>)> {
    let LemmaRule::Eq { params, lhs, rhs, deps, .. } = rule else {
        return None;
    };
    let mut changed = false;
    let next = rw_pterm_single(prop, params, lhs, rhs, sorts, &mut changed);
    if changed {
        Some((next, deps.clone()))
    } else {
        None
    }
}

/// Run `simp_all` / `simplify all`: two-pass inter-reduction fixpoint across all
/// hypotheses (so conditional rules can fire on hypotheses using other hypotheses)
/// and the goal.
pub(crate) fn simp_all_step_with<F>(
    hyps: &[(Vec<usize>, PTerm)],
    lemmas: &[LemmaRule],
    sorts: &SimpSorts,
    goal: &PTerm,
    reduce_idx: &F,
) -> SimpStepResult
where
    F: Fn(&ITerm) -> ITerm,
{
    let lemma_index = LemmaIndex::build(lemmas);
    let ctx1 = build_context(hyps, lemmas, Some(&lemma_index), sorts, reduce_idx);
    if let Some(used) = prove_subgoal(&ctx1, lemmas, &lemma_index, sorts, goal, reduce_idx, MAX_SUBGOAL_DEPTH) {
        return SimpStepResult::Closed(used);
    }
    let facts1: Vec<(Vec<usize>, PTerm)> = ctx1
        .unique_facts
        .iter()
        .map(|f| (f.deps.clone(), f.prop.clone()))
        .collect();
    // Second pass: simplify each hypothesis with conditional rules seeing all other hypotheses.
    let mut facts2: Vec<(Vec<usize>, PTerm)> = Vec::with_capacity(facts1.len());
    for (deps, prop) in &facts1 {
        let mut d = deps.clone();
        let sp = simplify_prop_fixpoint_ctx(
            prop,
            &ctx1.rules,
            Some(&ctx1.rule_index),
            lemmas,
            Some(&lemma_index),
            sorts,
            reduce_idx,
            &facts1,
            0,
            &mut d,
        );
        if sp == PTerm::Lit(false) {
            return SimpStepResult::Closed(d);
        }
        facts2.push((d, sp));
    }
    simp_step_with(&facts2, lemmas, sorts, goal, reduce_idx)
}

#[cfg(test)]
mod lemma_matching_tests {
    use super::*;

    #[test]
    fn unused_parameters_are_not_implicit_inhabitants() {
        let params = vec![("uninhabited".to_owned(), ParamSort::Exact("Empty".to_owned()))];
        let rules = vec![LemmaRule::Prop {
            params: params.clone(), preconditions: Vec::new(), prop: PTerm::Lit(false), deps: Vec::new(),
        }];
        assert!(match_prop_lemma(&PTerm::Lit(false), &rules, &SimpSorts::default()).is_none());
        let lhs = ITerm::Fn("opaque".into());
        let rhs = ITerm::Num("1".into());
        let rules = vec![LemmaRule::Eq { params, preconditions: Vec::new(), lhs: lhs.clone(), rhs, deps: Vec::new() }];
        assert!(match_eq_lemma(&lhs, &rules, &SimpSorts::default()).is_none());
    }

    #[test]
    fn nominal_parameters_require_the_actual_carrier() {
        let value = ITerm::Var("value".into());
        let sorts = SimpSorts {
            exact_values: vec![(value.clone(), "Unit".to_owned())],
            ..SimpSorts::default()
        };
        assert!(sorts.matches_param_sort(&ParamSort::Exact("Unit".to_owned()), &value));
        assert!(!sorts.matches_param_sort(&ParamSort::Exact("Bool".to_owned()), &value));
        assert!(!sorts.matches_param_sort(&ParamSort::Exact("Unit".to_owned()), &ITerm::Num("0".into())));
    }
}
