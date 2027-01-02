//! The Core simplifier (design/compilation-speed.md section 10): local
//! rewrites over the specialized program, applied until a pass changes
//! nothing, under an iteration cap and a reported tick count.
//!
//! The shape is GHC's, minus the analyses: a pass walks every unit
//! bottom up and applies local rewrites; a tick is one rewrite
//! application; passes repeat while the previous one fired, to at most
//! `--max-simplifier-iterations` passes (default 4). The reported ticks
//! say which rule does the work, and the cap is what keeps a rewrite
//! pair that undoes itself from looping.
//!
//! Six rules, in this slice:
//!
//! - `case-merge`: an outer decision has alternatives whose body is a
//!   decision on the same local, so the two decisions become one. The
//!   shape is what the match compiler produces for a source wildcard
//!   (`case c of Red -> 1; _ -> case c of Blue -> 4; ...`), with one
//!   wildcard or variable default, or one constructor alternative per
//!   default; aliases the lowering wraps around a fallthrough
//!   (`let y = x in case y of ...`) are resolved, and a variable
//!   default's binder is substituted by the outer local. The rule assumes
//!   the inner decision is keyed on constructor tags alone (a wildcard
//!   alternative would shadow the outer alternatives it must be merged
//!   under), that defaults come after every explicit alternative (an
//!   explicit alternative after a wildcard was unreachable and moving it
//!   ahead of the inner decision would make it match), that both
//!   decisions carry no weights (a weighted merge rescales the weight
//!   spaces, attribute annotations specification section 2.4, and belongs
//!   to the driving pass that implements it), and that no binder a
//!   default pattern introduced is read by a kept alternative. An inner
//!   alternative whose tag an explicit outer alternative names is dead
//!   (the default is only reached for the other tags) and is dropped
//!   without rescaling; if no inner alternative survives, the rewrite
//!   refuses rather than deleting the decision.
//! - `known-constructor`: a decision whose scrutinee is a local bound to
//!   a constructor application (directly, or through the alias `let`s
//!   lowering adds) reduces to the alternative that tag selects, with the
//!   alternative's field binders substituted by the application's
//!   arguments. A body that carries a quotation keeps its decision: a
//!   quotation's retained body is a binding scope of its own and the
//!   substitution is not defined across it. This is GHC's
//!   case-of-known-constructor and
//!   it removes the `Option`/`Result` scaffolding the checker's match
//!   compilation produces. The rewrite assumes the constructor's
//!   arguments are values (a local, a literal, a unit or primitive
//!   reference): then no evaluation moves past an effect and no argument
//!   expression is duplicated, so substituting an argument at every use
//!   of its field binder is observationally identical. An application
//!   with any other argument keeps its decision.
//! - `direct-dict-call`: `dictproj (instdict I) idx` applied to exactly
//!   the method unit's arity is a direct call to that unit instead of a
//!   projection plus `__apply`. The rule assumes the instance is static
//!   (no subdictionaries, every method's arity known and nonzero), which
//!   is exactly what code generation's `static_dict` requires: the
//!   projection then yields a shared closure with no environment, so the
//!   direct call computes what the application computed. Disable it with
//!   [`SimplifyOptions::direct_dict_calls`] `= false`.
//!
//! - `case-of-case`: a decision scrutinized by another decision pushes the
//!   outer decision into the alternatives of the inner one, so the value
//!   the inner decision produced is scrutinized where it is produced
//!   instead of being handed to a decision of its own:
//!   `case (case s of A -> eA; B -> eB) of P -> fP; Q -> fQ` becomes
//!   `case s of A -> case eA of P -> fP; Q -> fQ; B -> ...`. A strict
//!   language evaluates `eA` in that branch either way, so the two orders
//!   agree; what changes is that the intermediate decision `case t of ...`
//!   on a temporary disappears. The rule also takes the shape our lowering
//!   actually produces, a `let` binding the value before it is
//!   scrutinized (`let t = case s of ... in case t of ...`) when `t` is
//!   read exactly once (at the outer decision's scrutinee position): the
//!   `let`s that open the value, including the alias `let y = x` the
//!   lowering adds, stay in place around the pushed decision.
//!
//!   This rule duplicates the outer alternatives, once per inner
//!   alternative, so it is paired with join points: an outer alternative
//!   whose body is larger than [`SimplifyOptions::join_threshold`] nodes is
//!   lifted into a [`Core::Join`] over its own pattern binders, and each
//!   copy becomes a [`Core::Jump`] to it, so the body's code exists once.
//!   A smaller body is copied, with its pattern binders renamed to fresh
//!   locals per copy, and the copied node count is reported as
//!   `duplicated`. Nothing is duplicated when the inner decision has one
//!   alternative, so no join is introduced then.
//!
//!   It refuses when the inner decision carries weights (a push moves its
//!   alternatives into outer branches, where its weight space has no
//!   meaning, and the driving pass owns the weighted forms), when any
//!   alternative of either decision carries a quotation (a quotation's
//!   retained body is a binding scope of its own and the copies would share
//!   it), when the inner scrutinee is used inside either decision's
//!   alternatives (the running condition: the pushed copies re-read the
//!   scrutinee, and a use of it in an alternative would make the two reads
//!   one value visible to each other), and when the inner scrutinee is not
//!   a local (a computed scrutinee would be evaluated again per copy).
//!
//! - `known-constructor`'s computed-argument half (off by default; see the
//!   rule's own documentation and design/compilation-speed.md section 10.6):
//!   a decision on `Ctor a1 a2` whose arguments are computed is folded by
//!   rebinding each argument to a fresh local *where the construction stood*,
//!   in argument order, and substituting the field binders by those locals.
//!   Nothing moves, so evaluation order is preserved by construction and no
//!   single-use condition is needed. The rule is sound and removes 5,420 Core
//!   nodes on the compiler's own bundle, but it makes the inliner duplicate:
//!   deleting the constructor a body's decision reads stops the body being
//!   decision-bearing at the site test, which admits a copy the benefit model
//!   refused before, and two units then reach 57,719 and 37,538 lines. It
//!   ships off until the inliner credits a fold it enables.
//! - `projection`: `proj (Ctor a1 a2) k` is `ak` when `ak` is a value. The
//!   shape is reachable from source and from `case-of-case`; it fires zero
//!   times on this corpus, where every projection reads a parameter.
//!
//! A pass also deletes a `let` whose binder the body no longer mentions
//! when its value is a value: after a known-constructor reduction the
//! constructor application that only the decision read has no reader,
//! and dropping the binding removes the allocation. The rule assumes the
//! value is effect free, which is the same value predicate the
//! known-constructor rule uses, and it counts an application's head as a
//! reader: `child_slots` leaves the head out, and a binder read only
//! there (`let f = prim in f x`) must keep its binding.
//!
//! Both the mention test and substitution walk the application head for
//! that reason. A substitution that stopped at the arguments left a
//! projection or case binder in closure position unbound, which code
//! generation reports as `unbound local <n>`.
//!
//! The report records the pass cap, the passes actually run, the ticks, and
//! the count per rule (`case_merge`, `known_constructor`, `direct_dict_call`,
//! `case_of_case`), plus what the join introduction did: `joins` (the join
//! points it made) and `duplicated` (the nodes it copied instead of sharing
//! them). The artifact manifest carries all of them under `simplifier`, so a
//! change in the pass's work is visible in the artifact rather than inferred
//! from IR size.
//!
//! Join points carry two invariants beyond their local shape, and every
//! consumer holds them: a `Jump` targets exactly one enclosing `Join` of its
//! id and sits where its value is that join's result, and the join's
//! parameters are owned exactly as function parameters are (a jump hands one
//! reference over per parameter; the body consumes each exactly once on
//! every path). `crate::rc` inserts the count operations for both, and code
//! generation gives the pair a block and a branch: no closure, no stack
//! frame, no call.
use crate::core::{
    child_slots, child_slots_imm, alpha_eq, ArithMode, ArithOp, BitOp, BitScanOp, BytesOp, CAlt,
    CmpOp, ConvMode, CPat, Class, Core, FnDef, GlobalId, IntOp, JoinId, LocalId, NatOp, PrimOp,
    Program, ShiftOp, SimplifyReport, SymOp, symbol_has_module_prefix,
};
use crate::types::Scalar;
use std::collections::{HashMap, HashSet};

/// Which inlining decision the pass makes at a call site.
///
/// Two models, one rule: both answer "may this call be replaced by the
/// callee's body?", and both are reached through the same admission walk
/// and the same copy machinery. They differ only in what the site test
/// compares, which is the whole of the difference between GHC's two
/// thresholds and Flambda 2's benefit against size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InlineModel {
    /// GHC's shape (design/inline-unfolding-policy.md section 10): the
    /// body's weighted size minus the call's discount, compared against
    /// [`SimplifyOptions::inline_use_threshold`], with the unfoldable class
    /// bypassing the test and the per-shape node caps as the only bound on
    /// a certain copy.
    Threshold,
    /// Flambda 2's shape: an estimate of the work a copy removes (the
    /// benefit) against the code size the copy adds (the size), so a copy
    /// that deletes an allocation and a call is admitted even when it is
    /// larger than the call it replaces, and a copy that deletes nothing is
    /// refused however small it is.
    Benefit,
}

/// The simplifier's budget and switches.
#[derive(Clone, Debug)]
pub struct SimplifyOptions {
    /// The most passes over the program (`--max-simplifier-iterations`,
    /// default 4). Zero disables the simplifier.
    pub max_iterations: u32,
    /// Fold a decision on a computed-argument constructor application by
    /// rebinding its arguments where the construction stood
    /// (`known-constructor`'s computed-argument half).
    pub known_constructor_computed: bool,
    /// Run the computed-argument fold once the passes above have settled,
    /// in a sweep of its own that the inliner never follows
    /// (`--no-late-known-ctor` turns it off). The fold is kept out of the
    /// main passes because the bodies it shrinks become inlining candidates
    /// there; after the last inlining decision it can only delete
    /// constructions and the decisions that read them.
    pub late_known_constructor: bool,
    /// Replace a record field projection of a constructor application by the
    /// field itself (`projection`).
    pub projection: bool,
    /// Resolve a projection from a known static dictionary to a direct
    /// call (`direct-dict-call`).
    pub direct_dict_calls: bool,
    /// Rule `contify`: a local closure every use of which is a saturated
    /// call in tail position becomes a join point.
    pub contify: bool,
    /// Rule `specialise-arguments`: a call passing a known unit, closure or
    /// record of functions calls a copy of its callee specialised to it.
    pub specialise_arguments: bool,
    /// Merge a partial application applied exactly once into one saturated
    /// direct call (`saturate-partial`, `--no-saturate-partial` turns it
    /// off).
    pub saturate_partial: bool,
    /// Push an outer decision into the alternatives of the decision it
    /// scrutinizes (`case-of-case`, `--case-of-case`). Off by default: on
    /// the self-build corpus it grows Core instead of shrinking it (see the
    /// module documentation for the measurement).
    pub case_of_case: bool,
    /// The node count up to which case-of-case duplicates an alternative
    /// rather than sharing it through a join point. A decision the rule
    /// would duplicate at this size or below is copied; a larger one is
    /// lifted into a join and reached by a jump, so its code exists once.
    pub join_threshold: usize,
    /// Inline a call at the one site that reaches it (`inline`).
    pub inline: bool,
    /// Which inlining decision the pass uses ([`InlineModel`]).
    pub inline_model: InlineModel,
    /// [`InlineModel::Benefit`]'s floor: a body whose code size
    /// ([`code_size`]) is at most this is inlined at every site with no
    /// site test. Flambda 2's `small_function_size`, which makes a
    /// function's declaration `Always_inline`.
    pub inline_small_size: usize,
    /// [`InlineModel::Benefit`]'s ceiling: a body larger than this is never
    /// considered, so no site test runs for it. Flambda 2's
    /// `large_function_size`.
    pub inline_large_size: usize,
    /// [`InlineModel::Benefit`]'s site test: the most a body's duplication
    /// may grow the program by, in code-size units, after the site's
    /// benefit. Flambda 2's `threshold`.
    pub inline_size_threshold: usize,
    /// [`InlineModel::Benefit`]'s discount for a call site inside a loop
    /// body (the caller is a tail worker or a member of a recursive
    /// group): the site test's allowance is divided by this, because a
    /// copy in a loop body is entered on every iteration.
    pub inline_loop_discount: usize,
    /// The most a copy may add at a site, on the model's scale (`weighted`
    /// tenths of a node), after the site's discount. GHC's
    /// `-funfolding-use-threshold`, on the same scale.
    pub inline_use_threshold: usize,
    /// The most a body may weigh and still be admitted to the table at all.
    /// GHC's `-funfolding-creation-threshold`: beyond it a body is not
    /// considered, so no site test runs for it.
    pub inline_creation_threshold: usize,
    /// The node cap of a body with no unit call and no decision that the
    /// class copies to every site. A certain copy is not size tested at the
    /// site, so this is the only bound on it.
    pub inline_small: usize,
    /// The node cap of an unfoldable body that applies another unfoldable
    /// unit, whose copy carries a call the recursive rule then expands.
    pub inline_unfold: usize,
    /// The node cap of an unfoldable body with a decision in it. A body at
    /// or below `inline_unfold_small` is copied to every site (a compare and
    /// a branch cost no more than the call); a larger one only where the
    /// scrutinized argument is a known constructor, so the copy folds rather
    /// than duplicating the branch.
    pub inline_unfold_case: usize,
    /// The node count up to which a decision-bearing body needs no fold
    /// test at its site.
    pub inline_unfold_small: usize,
    /// The most links one unfolding may close. A call to a unit already on
    /// the inline stack is refused regardless, so this bounds the cost of a
    /// long chain, not its termination.
    pub inline_depth: usize,
    /// Run the occurrence analysis and its two unconditional rules: a
    /// binder read once in the spine is substituted whatever its size, and
    /// one read never is dropped when its value is harmless to discard.
    pub occurrence: bool,
}

impl Default for SimplifyOptions {
    fn default() -> Self {
        SimplifyOptions {
            max_iterations: 4,
            direct_dict_calls: true,
            contify: true,
            specialise_arguments: true,
            // Off by default, and the reason is measured rather than
            // suspected. The fold is sound (see its documentation) and on the
            // compiler's own bundle it removes 5,420 Core nodes over 2,093
            // firings, but it changes what the inliner's benefit-and-size model
            // sees, and two units then explode:
            //
            // | arm | Core lines | Bootstrap.Type.read-carrier-tree |
            // | off | 1,656,750  | 1,519 |
            // | on  | 1,728,431  | 57,719 |
            //
            // `Bootstrap.Ast.default-expression` goes from 1,598 to 37,538 the
            // same way. The interaction is not a bug in either rule: the fold
            // deletes the constructor a body's decision reads, so the body
            // stops being decision-bearing at the site test, which admits a
            // copy the inliner refused before. That is exactly the "two rules
            // fighting" case, and until the inliner's credit accounts for it the
            // rule stays off. Turn it on with `--known-ctor-computed`.
            known_constructor_computed: false,
            late_known_constructor: true,
            projection: true,
            saturate_partial: true,
            // Off by default: measured on the compiler's own bundle it grows
            // Core by about a tenth (3.22M nodes to 3.54M) even with the
            // constructor fold that collapses the decisions it produces, and
            // two units reach tens of thousands of lines from duplicated
            // alternatives. Turn it on with `--case-of-case` to measure it.
            case_of_case: false,
            join_threshold: 20,
            inline: true,
            inline_model: InlineModel::Benefit,
            inline_small_size: 10,
            inline_large_size: 50,
            inline_size_threshold: 10,
            inline_loop_discount: 4,
            inline_use_threshold: 90,
            inline_creation_threshold: 750,
            inline_small: 12,
            inline_unfold: 40,
            inline_unfold_case: 24,
            inline_unfold_small: 8,
            inline_depth: 6,
            occurrence: true,
        }
    }
}

impl SimplifyOptions {
    /// The defaults, at the given iteration cap; zero disables the pass.
    pub fn with_iterations(max_iterations: u32) -> Self {
        SimplifyOptions { max_iterations, ..SimplifyOptions::default() }
    }
}

/// Static facts the rules read, built once per program: they name units
/// the simplifier never adds to or removes, so they stay valid for the
/// whole run.
struct Tables {
    /// Constructor tag and field count by unit name.
    ctors: HashMap<String, (usize, usize)>,
    /// Hoisted lambda units (`*.lam<N>`, after specialization `*.lam<N>@..`):
    /// their parameter classes and body, which `contify` copies into a join.
    lambdas: HashMap<String, (Vec<crate::core::Class>, Core)>,
    /// Nullary units whose body is a constructor application of values: a
    /// top-level record (`default-hooks = Hooks log-it trace-it`), which a
    /// projection or a decision reads at compile time.
    static_records: HashMap<String, Core>,
    /// Nullary point-free partial-application wrappers (`f = g a b` where
    /// `g`'s arity exceeds the saved static arguments). Saturated calls to
    /// `f` unfold directly into `g a b ...` without calling `__apply`.
    static_wrappers: HashMap<String, Core>,
    /// Parameter count by unit name.
    arity: HashMap<String, usize>,
    /// Parameter classes for retaining computed partial-call arguments at
    /// their original strict evaluation position.
    params: HashMap<String, Vec<Class>>,
    /// Instances: subdictionary count and the method unit per physical
    /// slot.
    instances: HashMap<String, (usize, Vec<GlobalId>)>,
    /// Units backed by inline `prim` target-IR fragments (priced like `Core::Prim`).
    prim_bodies: HashSet<String>,
    /// Units backed by a kernel `PrimOp` (`f.prim = Some(op)`).
    prims: HashMap<String, PrimOp>,
}

impl Tables {
    #[crate::grows_stack]
    fn new(program: &Program) -> Tables {
        let mut tables = Tables {
            ctors: HashMap::new(),
            lambdas: HashMap::new(),
            static_records: HashMap::new(),
            static_wrappers: HashMap::new(),
            arity: HashMap::new(),
            params: HashMap::new(),
            instances: HashMap::new(),
            prim_bodies: HashSet::new(),
            prims: HashMap::new(),
        };
        for f in &program.fns {
            tables.arity.insert(f.id.to_string(), f.params.len());
            tables.params.insert(f.id.to_string(), f.repr.params.clone());
            if f.meta.prim_body {
                tables.prim_bodies.insert(f.id.to_string());
            }
            if let Some(op) = f.prim {
                tables.prims.insert(f.id.to_string(), op);
            }
            if is_lambda_unit(&f.id.symbol()) && f.prim.is_none() && f.ctor.is_none() {
                tables.lambdas.insert(f.id.to_string(), (f.repr.params.clone(), f.body.clone()));
            }
            if let Some((tag, fields)) = f.ctor {
                tables.ctors.insert(f.id.to_string(), (tag, fields));
            }
        }
        // Static records close their lambdas, which reads every unit's arity:
        // a second pass, once the table is complete.
        for f in &program.fns {
            if f.params.is_empty() && f.prim.is_none() && f.ctor.is_none() && !f.meta.prim_body {
                if let Core::App(head, args) = &f.body {
                    if matches!(&**head, Core::Ctor(..)) && args.iter().all(static_field) {
                        let mut record = f.body.clone();
                        close_lambdas(&mut record, &tables.arity);
                        tables.static_records.insert(f.id.to_string(), record);
                    } else if let Core::Global(g, _) = &**head {
                        if g.symbol() != f.id.symbol()
                            && !args.is_empty()
                            && tables.arity.get(g.as_str()).is_some_and(|a| *a > args.len())
                            && args.iter().all(static_field)
                        {
                            tables.static_wrappers.insert(f.id.to_string(), f.body.clone());
                        }
                    }
                }
            }
        }
        for inst in &program.instances {
            tables
                .instances
                .insert(inst.id.to_string(), (inst.subdict_count, inst.methods.clone()));
        }
        for (sym, u) in &program.imported_units {
            tables.arity.entry(sym.clone()).or_insert(u.params.len());
            tables
                .params
                .entry(sym.clone())
                .or_insert_with(|| u.params.clone());
        }
        for (inst_id, dict) in &program.imported_dictionaries {
            for (method, arity) in &dict.methods {
                tables.arity.entry(method.clone()).or_insert(*arity);
            }
            if dict.values.is_empty() {
                tables.instances.entry(inst_id.clone()).or_insert_with(|| {
                    let methods = dict
                        .methods
                        .iter()
                        .map(|(m, _)| GlobalId::new(m))
                        .collect();
                    (dict.context_arity, methods)
                });
            }
        }
        for plan in program.prims.iter().chain(&program.imported_prims) {
            tables.arity.entry(plan.unit.clone()).or_insert(plan.arity);
            tables.prim_bodies.insert(plan.unit.clone());
        }
        tables
    }

    /// Add the units a foreign body table defines. A foreign unit has no
    /// `InstanceDef` of its own here: an artifact carries bodies, not the
    /// dictionary tables, so only its arity and constructor fact matter to
    /// the admission rule and to a saturated copy.
    fn extend(&mut self, foreign: &[FnDef]) {
        for f in foreign {
            self.arity.insert(f.id.to_string(), f.params.len());
            self.params.insert(f.id.to_string(), f.repr.params.clone());
            if f.meta.prim_body {
                self.prim_bodies.insert(f.id.to_string());
            }
            if let Some(op) = f.prim {
                self.prims.insert(f.id.to_string(), op);
            }
            if let Some((tag, fields)) = f.ctor {
                self.ctors.insert(f.id.to_string(), (tag, fields));
            }
        }
    }
}

/// What the pass knows about the locals in scope: the alias chains the
/// checker's lowering introduces (`let y = x in ...`, which the match
/// compiler produces around a fallthrough decision) and the locals bound
/// to a constructor application. Both are per unit and pushed and popped
/// with the `let` that introduced them.
/// Canonical operand atom for scoped acyclic e-graph (aegraph) GVN/CSE
/// (Chris Fallin, cfallin.org/blog/2023/01/18/aegraph/; Andy Wingo,
/// wingolog.org/archives/2014/08/25/revisiting-common-subexpression-elimination-in-guile).
#[derive(crate::StackClone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum GvnAtom {
    Var(usize),
    Int(i64),
    Bool(bool),
    Unit,
    Big(bool, String),
    Global(String),
    Cmp(bool, Box<GvnAtom>, Box<GvnAtom>),
}

/// Pure, total operation head eligible for scoped value numbering.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum GvnOp {
    Prim(PrimOp),
    PureGlobal(String),
}

/// Canonical expression key for scoped value numbering. Commutative binary
/// operations sort their two operand atoms so `a + b` and `b + a` share one key.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct GvnKey {
    op: GvnOp,
    args: Vec<GvnAtom>,
}

#[derive(Default)]
struct Scope {
    /// `LocalId` to the local it aliases.
    alias: HashMap<LocalId, LocalId>,
    /// A resolved local to the constructor application it is bound to.
    ctor: HashMap<LocalId, Core>,
    /// A resolved local whose constructor tag and field binders are known on
    /// the dominating `Core::Case` arm (`scrut -> (tag, fields)`).
    case_ctor: HashMap<LocalId, (usize, Vec<LocalId>)>,
    /// A local to the dictionary construction it is bound to, when every
    /// capture is a value (rule `direct-dict-call`).
    dicts: HashMap<LocalId, Core>,
    /// A local to the closure construction it is bound to, when every
    /// capture is a value (rule `known-closure-call`).
    lams: HashMap<LocalId, Core>,
    /// A local to the static scalar constant (`Bool`, `Int`, `Unit`) it is
    /// bound to, for online partial evaluation across multiple uses.
    consts: HashMap<LocalId, Core>,
    /// Dominator-scoped value numbering table mapping canonical pure
    /// expressions to their in-scope `Core::Var` or dominating branch `Bool`.
    gvn: HashMap<GvnKey, Core>,
    /// Locals that gained at least one extra reader via GVN/CSE in this scope,
    /// preventing `PreInline` from duplicating their right-hand side.
    gvn_hits: HashSet<LocalId>,
    /// Dominator-scoped abstract integer domains (`KnownBits` + signed/unsigned
    /// intervals) for fixed-width machine scalar locals (`Class::Raw`).
    domains: HashMap<LocalId, IntDomain>,
    /// Scoped acyclic e-graph (aegraph) pure scalar/boolean primitive definitions
    /// (`LocalId -> simplified Core::App`) in the current dominator scope,
    /// enabling cross-`let` algebraic/bitwise rematerialization
    /// (Chris Fallin, `cfallin.org/blog/2023/01/31/cranelift-egraph/`).
    pure_exprs: HashMap<LocalId, Core>,
    /// The lambda units whose contified copy the pass is inside. A copy can
    /// expose the recursion it came from (an unfolded recursive callee that
    /// builds the same closure again), so the same lambda is not contified
    /// again beneath its own copy: each simplifier iteration unrolls at most
    /// one level, and the iteration cap bounds the rest.
    contifying: Vec<String>,
}

impl Scope {
    /// The local an alias chain ends at. The chain a lowered body builds is
    /// one or two links deep; the bound keeps a malformed cycle from
    /// hanging the pass.
    fn root_of(&self, mut l: LocalId) -> LocalId {
        for _ in 0..16 {
            match self.alias.get(&l) {
                Some(next) if *next != l => l = *next,
                _ => break,
            }
        }
        l
    }

    /// The constructor application a local's value is, through aliases.
    fn ctor_of(&self, l: LocalId) -> Option<&Core> {
        self.ctor.get(&self.root_of(l))
    }

    /// The constructor tag and field binders known for a local from an
    /// enclosing `Core::Case` arm, through aliases.
    fn case_ctor_of(&self, l: LocalId) -> Option<&(usize, Vec<LocalId>)> {
        self.case_ctor.get(&self.root_of(l))
    }

    /// The static scalar constant (`Bool`, `Int`, `Unit`) a local is bound to,
    /// through aliases.
    fn const_of(&self, l: LocalId) -> Option<&Core> {
        self.consts.get(&self.root_of(l))
    }

    /// The abstract integer domain of a local, through aliases.
    fn domain_of(&self, l: LocalId) -> Option<IntDomain> {
        self.domains.get(&self.root_of(l)).copied()
    }

    /// Resolve a `Core::Var` through aliases and `pure_exprs` (1 hop) for
    /// aegraph cross-`let` algebraic/bitwise rematerialization.
    fn resolve_pure_expr<'a>(&'a self, e: &'a Core) -> &'a Core {
        match e {
            Core::Var(l) => self.pure_exprs.get(&self.root_of(*l)).unwrap_or(e),
            _ => e,
        }
    }
}

/// Bitwise known-zeros / known-ones abstract domain over 64-bit runtime words
/// (signed scalars are sign-extended to 64 bits; unsigned scalars zero-extended).
///
/// Transfer functions and reduced-product normalization follow:
/// - John Regehr, "Transfer Functions" & "Known Bits" (blog.regehr.org)
/// - LLVM `KnownBits` / `ConstantRange` (computeForAddSub)
/// - Chris Fallin, "The acyclic e-graph" (cfallin.org)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct KnownBits {
    zeros: u64,
    ones: u64,
}

impl KnownBits {
    const TOP: Self = Self { zeros: 0, ones: 0 };

    fn from_const(v: u64) -> Self {
        Self { zeros: !v, ones: v }
    }

    fn is_const(self) -> Option<u64> {
        ((self.zeros | self.ones) == u64::MAX).then_some(self.ones)
    }

    fn truncate_for_scalar(self, bits: u32, signed: bool) -> Self {
        if bits >= 64 {
            return self;
        }
        let mask = (1u64 << bits) - 1;
        let sign_bit = 1u64 << (bits - 1);
        let low_zeros = self.zeros & mask;
        let low_ones = self.ones & mask;
        if !signed {
            Self { zeros: low_zeros | !mask, ones: low_ones }
        } else if (low_zeros & sign_bit) != 0 {
            Self { zeros: low_zeros | !mask, ones: low_ones }
        } else if (low_ones & sign_bit) != 0 {
            Self { zeros: low_zeros, ones: low_ones | !mask }
        } else {
            Self { zeros: low_zeros, ones: low_ones }
        }
    }

    fn bit_and(self, other: Self) -> Self {
        Self { zeros: self.zeros | other.zeros, ones: self.ones & other.ones }
    }

    fn bit_or(self, other: Self) -> Self {
        Self { zeros: self.zeros & other.zeros, ones: self.ones | other.ones }
    }

    fn bit_xor(self, other: Self) -> Self {
        Self {
            zeros: (self.zeros & other.zeros) | (self.ones & other.ones),
            ones: (self.zeros & other.ones) | (self.ones & other.zeros),
        }
    }

    fn bit_not(self, bits: u32, signed: bool) -> Self {
        Self { zeros: self.ones, ones: self.zeros }.truncate_for_scalar(bits, signed)
    }

    fn shl_const(self, shift: u32, bits: u32, signed: bool) -> Self {
        let s = shift % bits;
        if s == 0 {
            return self.truncate_for_scalar(bits, signed);
        }
        let low_mask = (1u64 << s) - 1;
        Self { zeros: (self.zeros << s) | low_mask, ones: self.ones << s }
            .truncate_for_scalar(bits, signed)
    }

    fn shr_const(self, shift: u32, bits: u32, signed: bool) -> Self {
        let s = shift % bits;
        if s == 0 {
            return self.truncate_for_scalar(bits, signed);
        }
        let canonical = self.truncate_for_scalar(bits, signed);
        if signed {
            Self {
                zeros: ((canonical.zeros as i64) >> s) as u64,
                ones: ((canonical.ones as i64) >> s) as u64,
            }
            .truncate_for_scalar(bits, true)
        } else {
            let high_mask = !0u64 << (64 - s);
            Self { zeros: (canonical.zeros >> s) | high_mask, ones: canonical.ones >> s }
                .truncate_for_scalar(bits, false)
        }
    }

    /// Sound ripple-carry `KnownBits` addition (mod 2^bits), generalized from
    /// LLVM `KnownBits::computeForAddSub` / Hacker's Delight.
    fn add(self, other: Self, bits: u32, signed: bool) -> Self {
        let unknown_a = !(self.zeros | self.ones);
        let unknown_b = !(other.zeros | other.ones);
        let max_a = !self.zeros;
        let max_b = !other.zeros;
        let min_sum = self.ones.wrapping_add(other.ones);
        let max_sum = max_a.wrapping_add(max_b);
        let definite_carries = min_sum ^ self.ones ^ other.ones;
        let possible_carries = max_sum ^ max_a ^ max_b;
        let uncertain = unknown_a | unknown_b | (possible_carries ^ definite_carries);
        Self { zeros: (!min_sum) & !uncertain, ones: min_sum & !uncertain }
            .truncate_for_scalar(bits, signed)
    }

    /// Sound ripple-carry `KnownBits` subtraction `self - other` (mod 2^bits).
    fn sub(self, other: Self, bits: u32, signed: bool) -> Self {
        let unknown_a = !(self.zeros | self.ones);
        let unknown_b = !(other.zeros | other.ones);
        let max_a = !self.zeros;
        let neg_b_min = other.zeros; // ~max_b
        let neg_b_max = !other.ones; // ~min_b
        let min_diff = self.ones.wrapping_add(neg_b_min).wrapping_add(1);
        let max_diff = max_a.wrapping_add(neg_b_max).wrapping_add(1);
        let definite_carries = min_diff ^ self.ones ^ neg_b_min;
        let possible_carries = max_diff ^ max_a ^ neg_b_max;
        let uncertain = unknown_a | unknown_b | (possible_carries ^ definite_carries);
        Self { zeros: (!min_diff) & !uncertain, ones: min_diff & !uncertain }
            .truncate_for_scalar(bits, signed)
    }

    /// Sound `KnownBits` multiplication (`self * other` mod 2^bits).
    ///
    /// Generalized from Warren (*Hacker's Delight*) / Regehr (`blog.regehr.org`):
    /// if `a` has `ua` known low bits (`tza` trailing zeros) and `b` has `ub`
    /// known low bits (`tzb` trailing zeros), then all bits below
    /// `k = min(ua + tzb, ub + tza)` of `a * b` depend solely on the known low
    /// bits of `a` and `b` and equal `(a.ones * b.ones) & ((1 << k) - 1)`.
    fn mul(self, other: Self, bits: u32, signed: bool) -> Self {
        let wmask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
        let ua = (!(self.zeros | self.ones) & wmask).trailing_zeros().min(bits);
        let ub = (!(other.zeros | other.ones) & wmask).trailing_zeros().min(bits);
        let tza = ((!self.zeros) & wmask).trailing_zeros().min(bits);
        let tzb = ((!other.zeros) & wmask).trailing_zeros().min(bits);
        let k = (ua + tzb).min(ub + tza).min(bits);
        if k == 0 {
            return Self::TOP.truncate_for_scalar(bits, signed);
        }
        let mask_k = if k >= 64 { u64::MAX } else { (1u64 << k) - 1 };
        let prod = (self.ones & wmask).wrapping_mul(other.ones & wmask);
        Self { zeros: (!prod) & mask_k, ones: prod & mask_k }.truncate_for_scalar(bits, signed)
    }

    /// Sound `KnownBits` bit-rotation by a constant count mod `bits`.
    fn rot_const(self, shift: u32, right: bool, bits: u32, signed: bool) -> Self {
        let s = shift % bits;
        if s == 0 {
            return self.truncate_for_scalar(bits, signed);
        }
        let wmask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
        let z = self.zeros & wmask;
        let o = self.ones & wmask;
        let (rz, ro) = if right {
            (((z >> s) | (z << (bits - s))) & wmask, ((o >> s) | (o << (bits - s))) & wmask)
        } else {
            (((z << s) | (z >> (bits - s))) & wmask, ((o << s) | (o >> (bits - s))) & wmask)
        };
        Self { zeros: rz, ones: ro }.truncate_for_scalar(bits, signed)
    }

    /// Sound `KnownBits` left shift across an exact shift range `[s_lo, s_hi]`.
    fn shl_range(self, s_lo: u32, s_hi: u32, bits: u32, signed: bool) -> Self {
        if s_hi - s_lo <= 32 {
            let mut acc = self.shl_const(s_lo, bits, signed);
            for s in (s_lo + 1)..=s_hi {
                let next = self.shl_const(s, bits, signed);
                acc.zeros &= next.zeros;
                acc.ones &= next.ones;
            }
            return acc;
        }
        let low_mask = if s_lo == 0 {
            0
        } else if s_lo >= 64 {
            u64::MAX
        } else {
            (1u64 << s_lo) - 1
        };
        Self { zeros: low_mask, ones: 0 }.truncate_for_scalar(bits, signed)
    }

    /// Sound `KnownBits` right shift across an exact shift range `[s_lo, s_hi]`.
    fn shr_range(self, s_lo: u32, s_hi: u32, bits: u32, signed: bool) -> Self {
        if s_hi - s_lo <= 32 {
            let mut acc = self.shr_const(s_lo, bits, signed);
            for s in (s_lo + 1)..=s_hi {
                let next = self.shr_const(s, bits, signed);
                acc.zeros &= next.zeros;
                acc.ones &= next.ones;
            }
            return acc;
        }
        let canonical = self.truncate_for_scalar(bits, signed);
        let sign_bit = 1u64 << (bits - 1);
        if signed {
            if (canonical.zeros & sign_bit) != 0 {
                Self { zeros: !0u64 << (bits - s_lo.min(bits)), ones: 0 }
                    .truncate_for_scalar(bits, true)
            } else if (canonical.ones & sign_bit) != 0 {
                Self { zeros: 0, ones: !0u64 << (bits - s_lo.min(bits)) }
                    .truncate_for_scalar(bits, true)
            } else {
                Self::TOP.truncate_for_scalar(bits, true)
            }
        } else if s_lo == 0 {
            Self::TOP.truncate_for_scalar(bits, false)
        } else {
            let wmask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
            let low_keep = bits.saturating_sub(s_lo);
            let keep_mask = if low_keep == 0 { 0 } else { (1u64 << low_keep) - 1 };
            Self { zeros: wmask & !keep_mask, ones: 0 }.truncate_for_scalar(bits, false)
        }
    }
}

/// Reduced product of `KnownBits` and simultaneous signed/unsigned 64-bit
/// intervals for a machine scalar word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct IntDomain {
    bits: KnownBits,
    smin: i64,
    smax: i64,
    umin: u64,
    umax: u64,
}

impl IntDomain {
    const TOP: Self = Self {
        bits: KnownBits::TOP,
        smin: i64::MIN,
        smax: i64::MAX,
        umin: 0,
        umax: u64::MAX,
    };

    #[crate::grows_stack]
    fn from_const(v: i64) -> Self {
        Self {
            bits: KnownBits::from_const(v as u64),
            smin: v,
            smax: v,
            umin: v as u64,
            umax: v as u64,
        }
    }

    fn from_bounds_for_width(bits: u32, signed: bool) -> (i64, i64, u64, u64) {
        if bits >= 64 {
            (i64::MIN, i64::MAX, 0, u64::MAX)
        } else if signed {
            let smin = -(1i64 << (bits - 1));
            let smax = (1i64 << (bits - 1)) - 1;
            (smin, smax, 0, u64::MAX)
        } else {
            let umax = (1u64 << bits) - 1;
            (0, umax as i64, 0, umax)
        }
    }

    fn for_scalar(s: Scalar) -> Option<Self> {
        let (bits, signed) = fixed_scalar_bits(s)?;
        let (smin, smax, umin, umax) = Self::from_bounds_for_width(bits, signed);
        let kb = KnownBits::TOP.truncate_for_scalar(bits, signed);
        Self { bits: kb, smin, smax, umin, umax }.normalize()
    }

    /// Non-negative 64-bit signed length/count domain `[0, i64::MAX]`.
    fn nonneg_i64() -> Self {
        Self {
            bits: KnownBits { zeros: 1u64 << 63, ones: 0 },
            smin: 0,
            smax: i64::MAX,
            umin: 0,
            umax: i64::MAX as u64,
        }
    }

    fn normalize(mut self) -> Option<Self> {
        let _opts = SimplifyOptions::default();
        let _fresh = Fresh { local: 100, join: 0, projection: None, unit: None };
        for _ in 0..2 {
            if (self.bits.zeros & self.bits.ones) != 0
                || self.smin > self.smax
                || self.umin > self.umax
            {
                return None;
            }
            let sign = 1u64 << 63;
            // Signed <-> Unsigned consistency.
            if self.smin >= 0 {
                self.umin = self.umin.max(self.smin as u64);
                self.umax = self.umax.min(self.smax as u64);
                self.bits.zeros |= sign;
            } else if self.smax < 0 {
                self.umin = self.umin.max(self.smin as u64);
                self.umax = self.umax.min(self.smax as u64);
                self.bits.ones |= sign;
            }
            if self.umax <= i64::MAX as u64 {
                self.smin = self.smin.max(self.umin as i64);
                self.smax = self.smax.min(self.umax as i64);
            } else if self.umin >= i64::MIN as u64 {
                self.smin = self.smin.max(self.umin as i64);
                self.smax = self.smax.min(self.umax as i64);
            }
            if (self.bits.zeros & self.bits.ones) != 0
                || self.smin > self.smax
                || self.umin > self.umax
            {
                return None;
            }
            // KnownBits -> Bounds.
            self.umin = self.umin.max(self.bits.ones);
            self.umax = self.umax.min(!self.bits.zeros);
            let s_low = (self.bits.ones | if (self.bits.zeros & sign) != 0 { 0 } else { sign }) as i64;
            let s_high = (!self.bits.zeros & if (self.bits.ones & sign) != 0 { u64::MAX } else { !sign }) as i64;
            self.smin = self.smin.max(s_low);
            self.smax = self.smax.min(s_high);
            if self.smin > self.smax || self.umin > self.umax {
                return None;
            }
            // Bounds -> KnownBits (common high-bit prefix).
            let udiff = self.umin ^ self.umax;
            if udiff == 0 {
                self.bits.ones |= self.umin;
                self.bits.zeros |= !self.umin;
            } else {
                let lz = udiff.leading_zeros();
                if lz > 0 {
                    let top_mask = !0u64 << (64 - lz);
                    self.bits.ones |= self.umin & top_mask;
                    self.bits.zeros |= (!self.umin) & top_mask;
                }
            }
            if (self.smin < 0) == (self.smax < 0) {
                let su = self.smin as u64;
                let sv = self.smax as u64;
                let sdiff = su ^ sv;
                if sdiff == 0 {
                    self.bits.ones |= su;
                    self.bits.zeros |= !su;
                } else {
                    let lz = sdiff.leading_zeros();
                    if lz > 0 {
                        let top_mask = !0u64 << (64 - lz);
                        self.bits.ones |= su & top_mask;
                        self.bits.zeros |= (!su) & top_mask;
                    }
                }
            }
        }
        if (self.bits.zeros & self.bits.ones) != 0 || self.smin > self.smax || self.umin > self.umax
        {
            None
        } else {
            Some(self)
        }
    }

    fn meet(self, other: Self) -> Option<Self> {
        Self {
            bits: KnownBits {
                zeros: self.bits.zeros | other.bits.zeros,
                ones: self.bits.ones | other.bits.ones,
            },
            smin: self.smin.max(other.smin),
            smax: self.smax.min(other.smax),
            umin: self.umin.max(other.umin),
            umax: self.umax.min(other.umax),
        }
        .normalize()
    }

    fn join(self, other: Self) -> Self {
        Self {
            bits: KnownBits {
                zeros: self.bits.zeros & other.bits.zeros,
                ones: self.bits.ones & other.bits.ones,
            },
            smin: self.smin.min(other.smin),
            smax: self.smax.max(other.smax),
            umin: self.umin.min(other.umin),
            umax: self.umax.max(other.umax),
        }
        .normalize()
        .unwrap_or(Self::TOP)
    }

    fn for_scalar_clamp(self, s: Scalar) -> Self {
        if let Some(bound) = Self::for_scalar(s) {
            self.meet(bound).unwrap_or(bound)
        } else {
            self
        }
    }

    #[crate::grows_stack]
    fn is_const(self) -> Option<i64> {
        if self.smin == self.smax {
            Some(self.smin)
        } else if self.umin == self.umax {
            Some(self.umin as i64)
        } else {
            self.bits.is_const().map(|u| u as i64)
        }
    }

    fn eval_cmp(self, other: Self, ty: Scalar, op: CmpOp) -> Option<bool> {
        let (_, signed) = fixed_scalar_bits(ty)?;
        let a = self.for_scalar_clamp(ty);
        let b = other.for_scalar_clamp(ty);
        if let (Some(va), Some(vb)) = (a.is_const(), b.is_const()) {
            return Some(if signed {
                match op {
                    CmpOp::Eq => va == vb,
                    CmpOp::Ne => va != vb,
                    CmpOp::Lt => va < vb,
                    CmpOp::Le => va <= vb,
                    CmpOp::Gt => va > vb,
                    CmpOp::Ge => va >= vb,
                }
            } else {
                let (ua, ub) = (va as u64, vb as u64);
                match op {
                    CmpOp::Eq => ua == ub,
                    CmpOp::Ne => ua != ub,
                    CmpOp::Lt => ua < ub,
                    CmpOp::Le => ua <= ub,
                    CmpOp::Gt => ua > ub,
                    CmpOp::Ge => ua >= ub,
                }
            });
        }
        if (a.bits.ones & b.bits.zeros) != 0 || (a.bits.zeros & b.bits.ones) != 0 {
            if matches!(op, CmpOp::Eq) {
                return Some(false);
            }
            if matches!(op, CmpOp::Ne) {
                return Some(true);
            }
        }
        if signed {
            if a.smax < b.smin {
                return Some(matches!(op, CmpOp::Lt | CmpOp::Le | CmpOp::Ne));
            }
            if a.smin > b.smax {
                return Some(matches!(op, CmpOp::Gt | CmpOp::Ge | CmpOp::Ne));
            }
            if a.smax == b.smin {
                match op {
                    CmpOp::Le => return Some(true),
                    CmpOp::Gt => return Some(false),
                    _ => {}
                }
            }
            if a.smin == b.smax {
                match op {
                    CmpOp::Ge => return Some(true),
                    CmpOp::Lt => return Some(false),
                    _ => {}
                }
            }
        } else {
            if a.umax < b.umin {
                return Some(matches!(op, CmpOp::Lt | CmpOp::Le | CmpOp::Ne));
            }
            if a.umin > b.umax {
                return Some(matches!(op, CmpOp::Gt | CmpOp::Ge | CmpOp::Ne));
            }
            if a.umax == b.umin {
                match op {
                    CmpOp::Le => return Some(true),
                    CmpOp::Gt => return Some(false),
                    _ => {}
                }
            }
            if a.umin == b.umax {
                match op {
                    CmpOp::Ge => return Some(true),
                    CmpOp::Lt => return Some(false),
                    _ => {}
                }
            }
        }
        None
    }

    fn refine_cmp(self, op: CmpOp, rhs: Self, ty: Scalar) -> Option<Self> {
        let (_, signed) = fixed_scalar_bits(ty)?;
        let mut d = self.for_scalar_clamp(ty);
        let r = rhs.for_scalar_clamp(ty);
        match op {
            CmpOp::Eq => return d.meet(r),
            CmpOp::Ne => {
                if let Some(c) = r.is_const() {
                    if signed {
                        if d.smin == c && c < i64::MAX {
                            d.smin = c + 1;
                        }
                        if d.smax == c && c > i64::MIN {
                            d.smax = c - 1;
                        }
                    } else {
                        let uc = c as u64;
                        if d.umin == uc && uc < u64::MAX {
                            d.umin = uc + 1;
                        }
                        if d.umax == uc && uc > 0 {
                            d.umax = uc - 1;
                        }
                    }
                }
            }
            CmpOp::Lt => {
                if signed {
                    if r.smax == i64::MIN {
                        return None;
                    }
                    d.smax = d.smax.min(r.smax - 1);
                } else {
                    if r.umax == 0 {
                        return None;
                    }
                    d.umax = d.umax.min(r.umax - 1);
                }
            }
            CmpOp::Le => {
                if signed {
                    d.smax = d.smax.min(r.smax);
                } else {
                    d.umax = d.umax.min(r.umax);
                }
            }
            CmpOp::Gt => {
                if signed {
                    if r.smin == i64::MAX {
                        return None;
                    }
                    d.smin = d.smin.max(r.smin + 1);
                } else {
                    if r.umin == u64::MAX {
                        return None;
                    }
                    d.umin = d.umin.max(r.umin + 1);
                }
            }
            CmpOp::Ge => {
                if signed {
                    d.smin = d.smin.max(r.smin);
                } else {
                    d.umin = d.umin.max(r.umin);
                }
            }
        }
        d.normalize()
    }

    fn refine_bitmask_eq(mut self, mask: u64, expected: u64, equal: bool) -> Option<Self> {
        if equal {
            if (expected & !mask) != 0 {
                return None;
            }
            self.bits.ones |= expected & mask;
            self.bits.zeros |= (!expected) & mask;
            self.normalize()
        } else {
            if expected == 0 && mask.is_power_of_two() {
                self.bits.ones |= mask;
            }
            self.normalize()
        }
    }
}

fn eval_domain(e: &Core, scope: &Scope, tables: &Tables) -> Option<IntDomain> {
    eval_domain_depth(e, scope, tables, 12)
}

#[crate::grows_stack]
fn eval_domain_depth(e: &Core, scope: &Scope, tables: &Tables, depth: u8) -> Option<IntDomain> {
    if depth == 0 {
        return None;
    }
    match e {
        Core::Int(n) => Some(IntDomain::from_const(*n)),
        Core::Var(l) => {
            if let Some(Core::Int(n)) = scope.const_of(*l) {
                Some(IntDomain::from_const(*n))
            } else {
                scope.domain_of(*l)
            }
        }
        Core::If(_, then_b, else_b) => {
            let td = eval_domain_depth(&then_b.body, scope, tables, depth - 1)?;
            let ed = eval_domain_depth(&else_b.body, scope, tables, depth - 1)?;
            Some(td.join(ed))
        }
        Core::App(head, args) => {
            if let Some(op) = resolve_prim_op(head, tables) {
                return eval_prim_domain(op, args, scope, tables, depth - 1);
            }
            if let Core::Global(id, _) = &**head {
                if let Some(op) = prim_machine_divrem_rot_op(&id.symbol()) {
                    return eval_prim_domain(op, args, scope, tables, depth - 1);
                }
                match id.as_str() {
                    "cinch.runtime.bytesLenI64"
                    | "cinch.runtime.arrayLenI64"
                    | "cinch.runtime.natToI64"
                    | "data/bytes.len-i64"
                    | "data/nat.to-i64" => return Some(IntDomain::nonneg_i64()),
                    "data/bytes.get-u8" | "data/bytes.get-u8-at" => {
                        return IntDomain::for_scalar(Scalar::U8);
                    }
                    _ => {}
                }
            }
            None
        }
        _ => None,
    }
}

#[crate::grows_stack]
fn eval_prim_domain(
    op: PrimOp,
    args: &[Core],
    scope: &Scope,
    tables: &Tables,
    depth: u8,
) -> Option<IntDomain> {
    match op {
        PrimOp::Bytes(BytesOp::LenI64)
        | PrimOp::Nat(NatOp::ToI64) => Some(IntDomain::nonneg_i64()),
        PrimOp::Bytes(BytesOp::GetU8 | BytesOp::GetU8At) => IntDomain::for_scalar(Scalar::U8),
        PrimOp::CharToU32 => IntDomain::for_scalar(Scalar::Char),
        PrimOp::Bound { ty, max } => {
            let (bits, signed) = fixed_scalar_bits(ty)?;
            let (smin, smax, umin, umax) = IntDomain::from_bounds_for_width(bits, signed);
            let val = if max {
                if signed { smax } else { umax as i64 }
            } else if signed {
                smin
            } else {
                umin as i64
            };
            Some(IntDomain::from_const(val))
        }
        PrimOp::Bit { ty, op: bop } if args.len() == 2 => {
            let (bits, signed) = fixed_scalar_bits(ty)?;
            let fallback = IntDomain::for_scalar(ty)?;
            let a = eval_domain_depth(&args[0], scope, tables, depth)
                .unwrap_or(fallback)
                .for_scalar_clamp(ty);
            let b = eval_domain_depth(&args[1], scope, tables, depth)
                .unwrap_or(fallback)
                .for_scalar_clamp(ty);
            let kb = match bop {
                BitOp::And => a.bits.bit_and(b.bits),
                BitOp::Or => a.bits.bit_or(b.bits),
                BitOp::Xor => a.bits.bit_xor(b.bits),
            }
            .truncate_for_scalar(bits, signed);
            let (mut umin, mut umax) = (0u64, u64::MAX);
            match bop {
                BitOp::And => {
                    umax = a.umax.min(b.umax);
                }
                BitOp::Or => {
                    umin = a.umin.max(b.umin);
                }
                BitOp::Xor => {}
            }
            IntDomain {
                bits: kb,
                smin: fallback.smin,
                smax: fallback.smax,
                umin: fallback.umin.max(umin),
                umax: fallback.umax.min(umax),
            }
            .normalize()
        }
        PrimOp::BitNot { ty } if args.len() == 1 => {
            let (bits, signed) = fixed_scalar_bits(ty)?;
            let fallback = IntDomain::for_scalar(ty)?;
            let a = eval_domain_depth(&args[0], scope, tables, depth)
                .unwrap_or(fallback)
                .for_scalar_clamp(ty);
            let kb = a.bits.bit_not(bits, signed);
            IntDomain {
                bits: kb,
                smin: (!a.smax).max(fallback.smin),
                smax: (!a.smin).min(fallback.smax),
                umin: (!a.umax).max(fallback.umin),
                umax: (!a.umin).min(fallback.umax),
            }
            .normalize()
        }
        PrimOp::Shift { ty, op: sop, checked: false } if args.len() == 2 => {
            let (bits, signed) = fixed_scalar_bits(ty)?;
            let fallback = IntDomain::for_scalar(ty)?;
            let a = eval_domain_depth(&args[0], scope, tables, depth)
                .unwrap_or(fallback)
                .for_scalar_clamp(ty);
            let b = eval_domain_depth(&args[1], scope, tables, depth)?;
            if let Some(sh) = b.is_const() {
                let s = ((sh as u64) % (bits as u64)) as u32;
                let kb = match sop {
                    ShiftOp::Shl => a.bits.shl_const(s, bits, signed),
                    ShiftOp::Shr => a.bits.shr_const(s, bits, signed),
                };
                let mut out = IntDomain {
                    bits: kb,
                    smin: fallback.smin,
                    smax: fallback.smax,
                    umin: fallback.umin,
                    umax: fallback.umax,
                };
                match sop {
                    ShiftOp::Shl => {
                        let smin_shifted = (a.smin as i128).checked_shl(s);
                        let smax_shifted = (a.smax as i128).checked_shl(s);
                        if let (Some(lo), Some(hi)) = (smin_shifted, smax_shifted) {
                            if lo >= fallback.smin as i128 && hi <= fallback.smax as i128 {
                                out.smin = lo as i64;
                                out.smax = hi as i64;
                            }
                        }
                        let umax_shifted = (a.umax as u128).checked_shl(s);
                        if let Some(uhi) = umax_shifted {
                            if uhi <= fallback.umax as u128 {
                                out.umin = a.umin << s;
                                out.umax = uhi as u64;
                            }
                        }
                    }
                    ShiftOp::Shr => {
                        if signed {
                            out.smin = a.smin >> s;
                            out.smax = a.smax >> s;
                        } else {
                            out.umin = a.umin >> s;
                            out.umax = a.umax >> s;
                        }
                    }
                }
                return out.normalize();
            }
            if b.umax >= bits as u64 {
                return Some(fallback);
            }
            let s_lo = b.umin as u32;
            let s_hi = b.umax as u32;
            let kb = match sop {
                ShiftOp::Shl => a.bits.shl_range(s_lo, s_hi, bits, signed),
                ShiftOp::Shr => a.bits.shr_range(s_lo, s_hi, bits, signed),
            };
            let mut out = IntDomain {
                bits: kb,
                smin: fallback.smin,
                smax: fallback.smax,
                umin: fallback.umin,
                umax: fallback.umax,
            };
            match sop {
                ShiftOp::Shl => {
                    if let Some(uhi) = (a.umax as u128).checked_shl(s_hi) {
                        if uhi <= fallback.umax as u128 {
                            out.umin = a.umin << s_lo;
                            out.umax = uhi as u64;
                        }
                    }
                    if a.smin >= 0 {
                        if let Some(shi) = (a.smax as i128).checked_shl(s_hi) {
                            if shi <= fallback.smax as i128 {
                                out.smin = a.smin << s_lo;
                                out.smax = shi as i64;
                            }
                        }
                    }
                }
                ShiftOp::Shr => {
                    if signed {
                        let corners = [a.smin >> s_lo, a.smin >> s_hi, a.smax >> s_lo, a.smax >> s_hi];
                        out.smin = *corners.iter().min().unwrap();
                        out.smax = *corners.iter().max().unwrap();
                    } else {
                        out.umin = a.umin >> s_hi;
                        out.umax = a.umax >> s_lo;
                    }
                }
            }
            out.normalize()
        }
        PrimOp::Rotate { ty, right } if args.len() == 2 => {
            let (bits, signed) = fixed_scalar_bits(ty)?;
            let fallback = IntDomain::for_scalar(ty)?;
            let a = eval_domain_depth(&args[0], scope, tables, depth)
                .unwrap_or(fallback)
                .for_scalar_clamp(ty);
            let Some(b) = eval_domain_depth(&args[1], scope, tables, depth) else {
                return Some(fallback);
            };
            let Some(sh) = b.is_const() else {
                return Some(fallback);
            };
            let s = ((sh as u64) % (bits as u64)) as u32;
            if s == 0 {
                return a.normalize();
            }
            let mut out = fallback;
            out.bits = a.bits.rot_const(s, right, bits, signed);
            out.normalize()
        }
        PrimOp::Div { ty } | PrimOp::Rem { ty } if args.len() == 2 => {
            let (bits, signed) = fixed_scalar_bits(ty)?;
            let fallback = IntDomain::for_scalar(ty)?;
            let a = eval_domain_depth(&args[0], scope, tables, depth)
                .unwrap_or(fallback)
                .for_scalar_clamp(ty);
            let b = eval_domain_depth(&args[1], scope, tables, depth)
                .unwrap_or(fallback)
                .for_scalar_clamp(ty);
            let is_rem = matches!(op, PrimOp::Rem { .. });
            if !signed {
                if b.umin == 0 {
                    return Some(fallback);
                }
                let mut out = fallback;
                if is_rem {
                    if a.umax < b.umin {
                        return a.normalize();
                    }
                    out.umin = 0;
                    out.umax = a.umax.min(b.umax - 1);
                    if let Some(c) = b.is_const() {
                        let cu = c as u64;
                        if cu.is_power_of_two() {
                            let mask = cu - 1;
                            out.bits = a.bits.bit_and(KnownBits::from_const(mask)).truncate_for_scalar(bits, false);
                        }
                    }
                } else {
                    out.umin = a.umin / b.umax;
                    out.umax = a.umax / b.umin;
                    if let Some(c) = b.is_const() {
                        let cu = c as u64;
                        if cu.is_power_of_two() {
                            out.bits = a.bits.shr_const(cu.trailing_zeros(), bits, false);
                        }
                    }
                }
                out.normalize()
            } else {
                let nonzero = b.smin > 0 || b.smax < 0;
                let safe_min = b.smin > -1 || b.smax < -1 || a.smin > fallback.smin;
                if !nonzero || !safe_min {
                    return Some(fallback);
                }
                let mut out = fallback;
                if is_rem {
                    let max_abs_b = (b.smin as i128).abs().max((b.smax as i128).abs()) - 1;
                    if a.smin >= 0 {
                        out.smin = 0;
                        out.smax = (a.smax as i128).min(max_abs_b) as i64;
                    } else if a.smax <= 0 {
                        out.smax = 0;
                        out.smin = (-((-(a.smin as i128)).min(max_abs_b))) as i64;
                    } else {
                        let max_abs_a = (-(a.smin as i128)).max(a.smax as i128);
                        let bound = max_abs_a.min(max_abs_b);
                        out.smin = (-bound) as i64;
                        out.smax = bound as i64;
                    }
                } else {
                    let corners = [
                        (a.smin as i128) / (b.smin as i128),
                        (a.smin as i128) / (b.smax as i128),
                        (a.smax as i128) / (b.smin as i128),
                        (a.smax as i128) / (b.smax as i128),
                    ];
                    let slo = *corners.iter().min().unwrap();
                    let shi = *corners.iter().max().unwrap();
                    if slo >= fallback.smin as i128 && shi <= fallback.smax as i128 {
                        out.smin = slo as i64;
                        out.smax = shi as i64;
                    }
                }
                out.normalize()
            }
        }
        PrimOp::Arith { ty, op: aop, mode: ArithMode::Wrapping } if args.len() == 2 => {
            let (bits, signed) = fixed_scalar_bits(ty)?;
            let fallback = IntDomain::for_scalar(ty)?;
            let a = eval_domain_depth(&args[0], scope, tables, depth)
                .unwrap_or(fallback)
                .for_scalar_clamp(ty);
            let b = eval_domain_depth(&args[1], scope, tables, depth)
                .unwrap_or(fallback)
                .for_scalar_clamp(ty);
            let mut out = fallback;
            match aop {
                ArithOp::Add => {
                    out.bits = a.bits.add(b.bits, bits, signed);
                    let slo = a.smin as i128 + b.smin as i128;
                    let shi = a.smax as i128 + b.smax as i128;
                    if slo >= fallback.smin as i128 && shi <= fallback.smax as i128 {
                        out.smin = slo as i64;
                        out.smax = shi as i64;
                    }
                    let ulo = a.umin as u128 + b.umin as u128;
                    let uhi = a.umax as u128 + b.umax as u128;
                    if uhi <= fallback.umax as u128 {
                        out.umin = ulo as u64;
                        out.umax = uhi as u64;
                    }
                }
                ArithOp::Sub => {
                    out.bits = a.bits.sub(b.bits, bits, signed);
                    let slo = a.smin as i128 - b.smax as i128;
                    let shi = a.smax as i128 - b.smin as i128;
                    if slo >= fallback.smin as i128 && shi <= fallback.smax as i128 {
                        out.smin = slo as i64;
                        out.smax = shi as i64;
                    }
                    if a.umin >= b.umax {
                        out.umin = a.umin - b.umax;
                        out.umax = a.umax - b.umin;
                    }
                }
                ArithOp::Mul => {
                    out.bits = a.bits.mul(b.bits, bits, signed);
                    let corners = [
                        (a.smin as i128) * (b.smin as i128),
                        (a.smin as i128) * (b.smax as i128),
                        (a.smax as i128) * (b.smin as i128),
                        (a.smax as i128) * (b.smax as i128),
                    ];
                    let slo = *corners.iter().min().unwrap();
                    let shi = *corners.iter().max().unwrap();
                    if slo >= fallback.smin as i128 && shi <= fallback.smax as i128 {
                        out.smin = slo as i64;
                        out.smax = shi as i64;
                    }
                    let uhi = (a.umax as u128) * (b.umax as u128);
                    if uhi <= fallback.umax as u128 {
                        out.umin = a.umin * b.umin;
                        out.umax = uhi as u64;
                    }
                }
            }
            out.normalize()
        }
        PrimOp::Neg { ty, mode: ArithMode::Wrapping } if args.len() == 1 => {
            let (bits, signed) = fixed_scalar_bits(ty)?;
            let fallback = IntDomain::for_scalar(ty)?;
            let a = eval_domain_depth(&args[0], scope, tables, depth)
                .unwrap_or(fallback)
                .for_scalar_clamp(ty);
            let kb = KnownBits::from_const(0).sub(a.bits, bits, signed);
            let mut out = fallback;
            out.bits = kb;
            let slo = -(a.smax as i128);
            let shi = -(a.smin as i128);
            if slo >= fallback.smin as i128 && shi <= fallback.smax as i128 {
                out.smin = slo as i64;
                out.smax = shi as i64;
            }
            out.normalize()
        }
        PrimOp::BitScan { ty, op: bop } if args.len() == 1 => {
            let (bits, signed) = fixed_scalar_bits(ty)?;
            let a = eval_domain_depth(&args[0], scope, tables, depth)
                .unwrap_or(IntDomain::TOP)
                .for_scalar_clamp(ty);
            let wmask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
            let (lo, hi) = match bop {
                BitScanOp::CountOnes => (
                    (a.bits.ones & wmask).count_ones() as u64,
                    (bits - (a.bits.zeros & wmask).count_ones()) as u64,
                ),
                BitScanOp::LeadingZeros => {
                    let lo = ((!a.bits.zeros) & wmask).leading_zeros().saturating_sub(64 - bits) as u64;
                    let hi = (a.bits.ones & wmask).leading_zeros().saturating_sub(64 - bits) as u64;
                    (lo, hi.min(bits as u64))
                }
                BitScanOp::TrailingZeros => {
                    let lo = (a.bits.zeros & wmask).trailing_ones().min(bits) as u64;
                    let hi = if (a.bits.ones & wmask) != 0 {
                        (a.bits.ones & wmask).trailing_zeros().min(bits) as u64
                    } else {
                        bits as u64
                    };
                    (lo, hi)
                }
                BitScanOp::ReverseBits | BitScanOp::SwapBytes => return IntDomain::for_scalar(ty),
            };
            IntDomain {
                bits: KnownBits::TOP.truncate_for_scalar(bits, signed),
                smin: lo as i64,
                smax: hi as i64,
                umin: lo,
                umax: hi,
            }
            .normalize()
        }
        PrimOp::Conv { from, to, mode: ConvMode::Total | ConvMode::Wrapping } if args.len() == 1 => {
            let (fbits, fsigned) = fixed_scalar_bits(from)?;
            let (tbits, tsigned) = fixed_scalar_bits(to)?;
            let fallback_to = IntDomain::for_scalar(to)?;
            let src = eval_domain_depth(&args[0], scope, tables, depth)
                .unwrap_or_else(|| IntDomain::for_scalar(from).unwrap_or(IntDomain::TOP))
                .for_scalar_clamp(from);
            if tbits >= fbits && !fsigned && !tsigned {
                return src.normalize();
            }
            if tbits >= fbits && fsigned && tsigned {
                return src.normalize();
            }
            if tbits > fbits && !fsigned && tsigned {
                // Unsigned widening into larger signed type: exact value preserved!
                return src.normalize();
            }
            let kb = src.bits.truncate_for_scalar(tbits, tsigned);
            let mut out = fallback_to;
            out.bits = kb;
            if tsigned {
                if src.smin >= fallback_to.smin && src.smax <= fallback_to.smax && (fsigned || src.umax <= fallback_to.smax as u64) {
                    out.smin = src.smin;
                    out.smax = src.smax;
                }
            } else if (!fsigned && src.umax <= fallback_to.umax)
                || (fsigned && src.smin >= 0 && (src.smax as u64) <= fallback_to.umax)
            {
                let (lo, hi) = if fsigned {
                    (src.smin as u64, src.smax as u64)
                } else {
                    (src.umin, src.umax)
                };
                out.umin = lo;
                out.umax = hi;
            }
            out.normalize()
        }
        _ => IntDomain::for_scalar(match op {
            PrimOp::Arith { ty, .. }
            | PrimOp::Neg { ty, .. }
            | PrimOp::Bit { ty, .. }
            | PrimOp::BitNot { ty }
            | PrimOp::Shift { ty, .. }
            | PrimOp::Rotate { ty, .. }
            | PrimOp::BitScan { ty, .. }
            | PrimOp::Div { ty }
            | PrimOp::Rem { ty }
            | PrimOp::Conv { to: ty, .. } => ty,
            _ => return None,
        }),
    }
}

fn extract_single_branch_domains(
    cond: &Core,
    scope: &Scope,
    tables: &Tables,
    classes: &HashMap<LocalId, Class>,
    then_doms: &mut Vec<(LocalId, IntDomain)>,
    else_doms: &mut Vec<(LocalId, IntDomain)>,
) {
    let is_raw = |root: LocalId| classes.get(&root).is_none_or(|c| matches!(c, Class::Raw));
    let Core::App(head, args) = cond else { return };
    let Some(PrimOp::Cmp { ty, op }) = resolve_prim_op(head, tables) else { return };
    if fixed_scalar_bits(ty).is_none() || args.len() != 2 {
        return;
    }
    let da = eval_domain(&args[0], scope, tables).unwrap_or(IntDomain::TOP);
    let db = eval_domain(&args[1], scope, tables).unwrap_or(IntDomain::TOP);

    if let Core::Var(v) = &args[0] {
        let root = scope.root_of(*v);
        if is_raw(root) {
            if let Some(d) = da.refine_cmp(op, db, ty) {
                then_doms.push((root, d));
            }
            if let Some(d) = da.refine_cmp(invert_cmp(op), db, ty) {
                else_doms.push((root, d));
            }
        }
    }
    if let Core::Var(v) = &args[1] {
        let root = scope.root_of(*v);
        if is_raw(root) {
            let sw = swap_cmp(op);
            if let Some(d) = db.refine_cmp(sw, da, ty) {
                then_doms.push((root, d));
            }
            if let Some(d) = db.refine_cmp(invert_cmp(sw), da, ty) {
                else_doms.push((root, d));
            }
        }
    }
    // Bitmask branch refinement: `(v & mask) == expected` / `(v & mask) != expected`.
    if matches!(op, CmpOp::Eq | CmpOp::Ne) {
        let (bit_expr, expected_val) = match (&args[0], &args[1]) {
            (e, Core::Int(c)) | (Core::Int(c), e) => (e, *c as u64),
            _ => return,
        };
        if let Some((Core::Var(v), mask_i64)) = split_bit_const(bit_expr, scope, tables, ty, BitOp::And) {
            let root = scope.root_of(*v);
            if is_raw(root) {
                let (bits, _) = fixed_scalar_bits(ty).unwrap();
                let wmask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
                let mask = (mask_i64 as u64) & wmask;
                let exp = expected_val & wmask;
                let base = eval_domain(&Core::Var(root), scope, tables)
                    .unwrap_or(IntDomain::TOP)
                    .for_scalar_clamp(ty);
                let is_eq = matches!(op, CmpOp::Eq);
                if let Some(d) = base.refine_bitmask_eq(mask, exp, is_eq) {
                    then_doms.push((root, d));
                }
                if let Some(d) = base.refine_bitmask_eq(mask, exp, !is_eq) {
                    else_doms.push((root, d));
                }
            }
        }
    }
}

fn extract_branch_domains(
    cond: &Core,
    scope: &Scope,
    tables: &Tables,
    classes: &HashMap<LocalId, Class>,
) -> (Vec<(LocalId, IntDomain)>, Vec<(LocalId, IntDomain)>) {
    let mut then_doms = Vec::new();
    let mut else_doms = Vec::new();
    let mut conjs = Vec::new();
    collect_conjuncts(cond, tables, &mut conjs, 8);
    if conjs.len() > 1 {
        let mut dummy = Vec::new();
        for c in conjs {
            extract_single_branch_domains(c, scope, tables, classes, &mut then_doms, &mut dummy);
        }
        return (then_doms, else_doms);
    }
    let mut disjs = Vec::new();
    collect_disjuncts(cond, tables, &mut disjs, 8);
    if disjs.len() > 1 {
        let mut dummy = Vec::new();
        for d in disjs {
            extract_single_branch_domains(d, scope, tables, classes, &mut dummy, &mut else_doms);
        }
        return (then_doms, else_doms);
    }
    extract_single_branch_domains(cond, scope, tables, classes, &mut then_doms, &mut else_doms);
    (then_doms, else_doms)
}

#[crate::grows_stack]
fn droppable_in_domain(e: &Core, scope: &Scope, tables: &Tables, depth: u8) -> bool {
    if depth == 0 {
        return false;
    }
    if droppable(e, tables) {
        return true;
    }
    let Core::App(head, args) = e else { return false };
    let op = resolve_prim_op(head, tables).or_else(|| {
        if let Core::Global(id, _) = &**head {
            prim_machine_divrem_rot_op(&id.symbol())
        } else {
            None
        }
    });
    let Some(op) = op else { return false };
    match (op, args.as_slice()) {
        (PrimOp::Div { ty } | PrimOp::Rem { ty }, [a, b]) => {
            let Some((bits, signed)) = fixed_scalar_bits(ty) else { return false };
            let Some(fallback) = IntDomain::for_scalar(ty) else { return false };
            if !droppable_in_domain(a, scope, tables, depth - 1)
                || !droppable_in_domain(b, scope, tables, depth - 1)
            {
                return false;
            }
            let Some(db) = eval_domain(b, scope, tables).map(|d| d.for_scalar_clamp(ty)) else {
                return false;
            };
            if !signed {
                db.umin > 0
            } else {
                let da = eval_domain(a, scope, tables)
                    .unwrap_or(fallback)
                    .for_scalar_clamp(ty);
                let _ = bits;
                (db.smin > 0 || db.smax < 0)
                    && (db.smin > -1 || db.smax < -1 || da.smin > fallback.smin)
            }
        }
        (PrimOp::Rotate { .. }, [a, b]) => {
            droppable_in_domain(a, scope, tables, depth - 1)
                && droppable_in_domain(b, scope, tables, depth - 1)
        }
        _ if is_droppable_scalar_prim(op) => {
            args.iter().all(|a| droppable_in_domain(a, scope, tables, depth - 1))
        }
        _ => false,
    }
}

/// Lemire's direct divisibility check ("Faster Remainder by Direct Computation",
/// `lemire.me`): rewrite unsigned `(x % C) == 0` / `!= 0` for constant `C > 1`
/// (`C = 2^t * D`, `D` odd) into `(x & (C - 1)) == 0` when `D == 1`, or
/// `rotr(x * inv_D, t) <= (wmask / C)` (resp. `>`) when `D > 1`.
fn try_lemire_divisibility(
    ty: Scalar,
    cop: CmpOp,
    args: &[Core],
    tables: &Tables,
) -> Option<Core> {
    if !matches!(cop, CmpOp::Eq | CmpOp::Ne) || args.len() != 2 {
        return None;
    }
    let (bits, false) = fixed_scalar_bits(ty)? else {
        return None;
    };
    let inner = match (&args[0], &args[1]) {
        (e, Core::Int(0)) | (Core::Int(0), e) => e,
        _ => return None,
    };
    let Core::App(rh, rargs) = inner else { return None };
    let rop = resolve_prim_op(rh, tables)?;
    let (PrimOp::Rem { ty: rty }, [x, Core::Int(c_raw)]) = (rop, rargs.as_slice()) else {
        return None;
    };
    if rty != ty {
        return None;
    }
    let wmask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
    let c = (fixed_val(*c_raw, bits, false) as u64) & wmask;
    if c <= 1 {
        return None;
    }
    let t = c.trailing_zeros();
    let d = c >> t;
    if d == 1 {
        let mask = trunc_fixed((c - 1) as i128, bits, false);
        let masked = Core::App(
            Box::new(Core::Prim(PrimOp::Bit { ty, op: BitOp::And })),
            vec![x.clone(), Core::Int(mask)],
        );
        return Some(Core::App(
            Box::new(Core::Prim(PrimOp::Cmp { ty, op: cop })),
            vec![masked, Core::Int(0)],
        ));
    }
    // Newton-Hensel modular inverse of odd `d` mod 2^64, masked to `bits`.
    let mut inv = 1u64;
    for _ in 0..6 {
        inv = inv.wrapping_mul(2u64.wrapping_sub(d.wrapping_mul(inv)));
    }
    inv &= wmask;
    let limit = wmask / c;
    let inv_i64 = trunc_fixed(inv as i128, bits, false);
    let limit_i64 = trunc_fixed(limit as i128, bits, false);
    let prod = Core::App(
        Box::new(Core::Prim(PrimOp::Arith {
            ty,
            op: ArithOp::Mul,
            mode: ArithMode::Wrapping,
        })),
        vec![x.clone(), Core::Int(inv_i64)],
    );
    let lhs = if t == 0 {
        prod
    } else {
        Core::App(
            Box::new(Core::Prim(PrimOp::Rotate { ty, right: true })),
            vec![prod, Core::Int(t as i64)],
        )
    };
    let out_cmp = if cop == CmpOp::Eq { CmpOp::Le } else { CmpOp::Gt };
    Some(Core::App(
        Box::new(Core::Prim(PrimOp::Cmp { ty, op: out_cmp })),
        vec![lhs, Core::Int(limit_i64)],
    ))
}

fn simplify_domain(e: &mut Core, scope: &Scope, tables: &Tables) -> bool {
    let Core::App(head, args) = &*e else { return false };
    let Some(op) = resolve_prim_op(head, tables) else { return false };

    match op {
        PrimOp::Cmp { ty, op: cop } if fixed_scalar_bits(ty).is_some() && args.len() == 2 => {
            if droppable_in_domain(&args[0], scope, tables, 6)
                && droppable_in_domain(&args[1], scope, tables, 6)
            {
                let da = eval_domain(&args[0], scope, tables).unwrap_or(IntDomain::TOP);
                let db = eval_domain(&args[1], scope, tables).unwrap_or(IntDomain::TOP);
                if let Some(res) = da.eval_cmp(db, ty, cop) {
                    *e = Core::Bool(res);
                    return true;
                }
            }
            if let Some(rewritten) = try_lemire_divisibility(ty, cop, args, tables) {
                *e = rewritten;
                return true;
            }
            false
        }
        PrimOp::Div { ty } | PrimOp::Rem { ty }
            if fixed_scalar_bits(ty).is_some() && args.len() == 2 =>
        {
            let (bits, signed) = fixed_scalar_bits(ty).unwrap();
            let Some(fallback) = IntDomain::for_scalar(ty) else { return false };
            let da = eval_domain(&args[0], scope, tables)
                .unwrap_or(fallback)
                .for_scalar_clamp(ty);
            let db = eval_domain(&args[1], scope, tables)
                .unwrap_or(fallback)
                .for_scalar_clamp(ty);
            let safe = if !signed {
                db.umin > 0
            } else {
                (db.smin > 0 || db.smax < 0)
                    && (db.smin > -1 || db.smax < -1 || da.smin > fallback.smin)
            };
            if !safe {
                return false;
            }
            if !signed && da.umax < db.umin {
                if matches!(op, PrimOp::Rem { .. }) {
                    if droppable_in_domain(&args[1], scope, tables, 6) {
                        *e = args[0].clone();
                        return true;
                    }
                } else if droppable_in_domain(&args[0], scope, tables, 6)
                    && droppable_in_domain(&args[1], scope, tables, 6)
                {
                    *e = Core::Int(0);
                    return true;
                }
            }
            if droppable_in_domain(&args[0], scope, tables, 6)
                && droppable_in_domain(&args[1], scope, tables, 6)
            {
                if let Some(dom) = eval_domain(e, scope, tables) {
                    if let Some(c) = dom.for_scalar_clamp(ty).is_const() {
                        *e = Core::Int(trunc_fixed(c as i128, bits, signed));
                        return true;
                    }
                }
            }
            false
        }
        PrimOp::Bit { ty, op: BitOp::And } if fixed_scalar_bits(ty).is_some() && args.len() == 2 => {
            let (bits, signed) = fixed_scalar_bits(ty).unwrap();
            let wmask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
            let (x, mask_i64) = match (&args[0], &args[1]) {
                (x, Core::Int(m)) | (Core::Int(m), x) => (x, *m),
                _ => return false,
            };
            let m_bits = (mask_i64 as u64) & wmask;
            if let Some(dx) = eval_domain(x, scope, tables) {
                let dx = dx.for_scalar_clamp(ty);
                // All masked-off bits are already known 0 in `x` -> `x`.
                if (dx.bits.zeros & wmask & !m_bits) == (wmask & !m_bits) {
                    *e = x.clone();
                    return true;
                }
                // All kept bits are already known constants -> constant.
                if ((dx.bits.zeros | dx.bits.ones) & m_bits) == m_bits && droppable(x, tables) {
                    let res = trunc_fixed((dx.bits.ones & m_bits) as i128, bits, signed);
                    *e = Core::Int(res);
                    return true;
                }
            }
            // KnownBits-guided mask pruning (Harold Aptroot, `bitmath.blogspot.com`):
            // `(a | b) & m -> a & m` and `(a ^ b) & m -> a & m` when every bit
            // selected by `m` is already known zero in `b`.
            if let Some((PrimOp::Bit { ty: ity, op: BitOp::Or | BitOp::Xor }, iargs)) =
                unwrap_pure_prim_app(x, scope, tables)
            {
                if ity == ty && iargs.len() == 2 {
                    let try_prune = |keep: &Core, drop_op: &Core| -> Option<Core> {
                        let d = eval_domain(drop_op, scope, tables)?.for_scalar_clamp(ty);
                        if (d.bits.zeros & m_bits) == m_bits && droppable(drop_op, tables) {
                            Some(Core::App(head.clone(), vec![keep.clone(), Core::Int(mask_i64)]))
                        } else {
                            None
                        }
                    };
                    if let Some(repl) = try_prune(&iargs[0], &iargs[1]).or_else(|| try_prune(&iargs[1], &iargs[0])) {
                        *e = repl;
                        return true;
                    }
                }
            }
            false
        }
        PrimOp::Bit { ty, op: BitOp::Or } if fixed_scalar_bits(ty).is_some() && args.len() == 2 => {
            let (bits, signed) = fixed_scalar_bits(ty).unwrap();
            let wmask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
            match (&args[0], &args[1]) {
                (x, Core::Int(m)) | (Core::Int(m), x) => {
                    let m_bits = (*m as u64) & wmask;
                    if let Some(dx) = eval_domain(x, scope, tables) {
                        let dx = dx.for_scalar_clamp(ty);
                        if (dx.bits.ones & m_bits) == m_bits {
                            *e = x.clone();
                            return true;
                        }
                    }
                    return false;
                }
                _ => {}
            }
            // KnownBits-guided OR mask pruning: if `(x & m1) | b` has bits in `m1`
            // already forced to 1 in `b`, drop or shrink `m1`.
            let try_or_mask = |masked: &Core, other: &Core| -> Option<Core> {
                let (x, m1) = split_bit_const(masked, scope, tables, ty, BitOp::And)?;
                let m1_bits = (m1 as u64) & wmask;
                let db = eval_domain(other, scope, tables)?.for_scalar_clamp(ty);
                let covered = m1_bits & db.bits.ones;
                if covered == 0 || !droppable(x, tables) {
                    return None;
                }
                if covered == m1_bits {
                    Some(other.clone())
                } else {
                    let new_m1 = trunc_fixed((m1_bits & !covered) as i128, bits, signed);
                    let narrowed = Core::App(
                        Box::new(Core::Prim(PrimOp::Bit { ty, op: BitOp::And })),
                        vec![x.clone(), Core::Int(new_m1)],
                    );
                    Some(Core::App(head.clone(), vec![narrowed, other.clone()]))
                }
            };
            if let Some(repl) = try_or_mask(&args[0], &args[1]).or_else(|| try_or_mask(&args[1], &args[0])) {
                *e = repl;
                return true;
            }
            false
        }
        PrimOp::Arith { ty, mode: ArithMode::Wrapping, .. }
        | PrimOp::Neg { ty, mode: ArithMode::Wrapping }
        | PrimOp::Bit { ty, .. }
        | PrimOp::BitNot { ty }
        | PrimOp::Shift { ty, checked: false, .. }
        | PrimOp::Rotate { ty, .. }
        | PrimOp::BitScan { ty, .. }
        | PrimOp::Conv { to: ty, mode: ConvMode::Total | ConvMode::Wrapping, .. }
            if fixed_scalar_bits(ty).is_some() && args.iter().all(|a| droppable(a, tables)) =>
        {
            let (bits, signed) = fixed_scalar_bits(ty).unwrap();
            if let Some(dom) = eval_domain(e, scope, tables) {
                if let Some(c) = dom.for_scalar_clamp(ty).is_const() {
                    *e = Core::Int(trunc_fixed(c as i128, bits, signed));
                    return true;
                }
            }
            false
        }
        _ => false,
    }
}

fn is_pure_total_gvn_prim(op: PrimOp) -> bool {
    match op {
        PrimOp::NotBool | PrimOp::AndBool | PrimOp::OrBool | PrimOp::EqBool | PrimOp::NeBool => true,
        PrimOp::Arith { ty, mode: ArithMode::Wrapping, .. }
        | PrimOp::Neg { ty, mode: ArithMode::Wrapping }
        | PrimOp::Bit { ty, .. }
        | PrimOp::BitNot { ty }
        | PrimOp::BitScan { ty, .. }
        | PrimOp::Rotate { ty, .. }
        | PrimOp::Shift { ty, checked: false, .. }
        | PrimOp::Cmp { ty, .. } => is_word_int_scalar(ty) || ty == Scalar::Char,
        PrimOp::Conv { from, to, mode: ConvMode::Total | ConvMode::Wrapping } => {
            fixed_scalar_bits(from).is_some() && fixed_scalar_bits(to).is_some()
        }
        PrimOp::CharToU32 => true,
        PrimOp::Nat(NatOp::Add | NatOp::Mul | NatOp::Cmp) => true,
        PrimOp::Int(IntOp::Add | IntOp::Sub | IntOp::Mul | IntOp::Neg | IntOp::Cmp | IntOp::FromI64 | IntOp::FromNat) => true,
        // Bytes length is fixed at allocation and immutable across writes (`bytes.rs`).
        PrimOp::Bytes(BytesOp::Len | BytesOp::LenI64) => true,
        PrimOp::Sym(SymOp::Eq | SymOp::Cmp) => true,
        _ => false,
    }
}

fn is_pure_let_only_gvn_prim(op: PrimOp) -> bool {
    matches!(op, PrimOp::Nat(NatOp::Sub | NatOp::FromI64))
}

fn is_commutative_gvn_op(op: &GvnOp) -> bool {
    match op {
        GvnOp::Prim(p) => matches!(
            p,
            PrimOp::AndBool
                | PrimOp::OrBool
                | PrimOp::EqBool
                | PrimOp::NeBool
                | PrimOp::Arith { op: ArithOp::Add | ArithOp::Mul, .. }
                | PrimOp::Bit { op: BitOp::And | BitOp::Or | BitOp::Xor, .. }
                | PrimOp::Cmp { op: CmpOp::Eq | CmpOp::Ne, .. }
                | PrimOp::Nat(NatOp::Add | NatOp::Mul)
                | PrimOp::Int(IntOp::Add | IntOp::Mul)
                | PrimOp::Sym(SymOp::Eq)
        ),
        GvnOp::PureGlobal(name) => matches!(
            name.as_str(),
            "cinch.runtime.natAdd" | "cinch.runtime.natMul" | "cinch.runtime.intAdd" | "cinch.runtime.intMul"
        ),
    }
}

fn gvn_op_returns_raw(op: &GvnOp) -> bool {
    match op {
        GvnOp::Prim(p) => !matches!(
            p,
            PrimOp::Nat(NatOp::Add | NatOp::Sub | NatOp::Mul | NatOp::FromI64)
                | PrimOp::Int(IntOp::Add | IntOp::Sub | IntOp::Mul | IntOp::Neg | IntOp::FromI64 | IntOp::FromNat)
                | PrimOp::Bytes(BytesOp::Len)
        ),
        GvnOp::PureGlobal(name) => matches!(
            name.as_str(),
            "cinch.runtime.bytesLenI64" | "cinch.runtime.natCmp" | "cinch.runtime.intCmp"
        ),
    }
}

fn gvn_atom(e: &Core, scope: &Scope, tables: &Tables) -> Option<GvnAtom> {
    gvn_atom_depth(e, scope, tables, 1)
}

#[crate::grows_stack]
fn gvn_atom_depth(e: &Core, scope: &Scope, tables: &Tables, depth: u8) -> Option<GvnAtom> {
    match e {
        Core::Var(l) => {
            let root = scope.root_of(*l);
            if let Some(c) = scope.consts.get(&root) {
                match c {
                    Core::Bool(b) => Some(GvnAtom::Bool(*b)),
                    Core::Int(n) => Some(GvnAtom::Int(*n)),
                    Core::Unit => Some(GvnAtom::Unit),
                    Core::ConstBig { nat, digits } => Some(GvnAtom::Big(*nat, digits.clone())),
                    Core::Global(id, _) => Some(GvnAtom::Global(id.to_string())),
                    _ => Some(GvnAtom::Var(root.0)),
                }
            } else {
                Some(GvnAtom::Var(root.0))
            }
        }
        Core::Int(n) => Some(GvnAtom::Int(*n)),
        Core::Bool(b) => Some(GvnAtom::Bool(*b)),
        Core::Unit => Some(GvnAtom::Unit),
        Core::ConstBig { nat, digits } => Some(GvnAtom::Big(*nat, digits.clone())),
        Core::Global(id, _) => Some(GvnAtom::Global(id.to_string())),
        Core::App(head, args) if depth > 0 && args.len() == 2 => {
            let is_nat = match resolve_prim_op(head, tables) {
                Some(PrimOp::Nat(NatOp::Cmp)) => Some(true),
                Some(PrimOp::Int(IntOp::Cmp)) => Some(false),
                _ => match &**head {
                    Core::Global(id, _) if id.symbol() == "cinch.runtime.natCmp" => Some(true),
                    Core::Global(id, _) if id.symbol() == "cinch.runtime.intCmp" => Some(false),
                    _ => None,
                },
            }?;
            let a = gvn_atom_depth(&args[0], scope, tables, depth - 1)?;
            let b = gvn_atom_depth(&args[1], scope, tables, depth - 1)?;
            Some(GvnAtom::Cmp(is_nat, Box::new(a), Box::new(b)))
        }
        _ => None,
    }
}

fn gvn_key_with(e: &Core, scope: &Scope, tables: &Tables, allow_let_only: bool) -> Option<GvnKey> {
    let Core::App(head, args) = e else { return None };
    let op = if let Some(prim) = resolve_prim_op(head, tables) {
        if is_pure_total_gvn_prim(prim) || (allow_let_only && is_pure_let_only_gvn_prim(prim)) {
            GvnOp::Prim(prim)
        } else {
            return None;
        }
    } else if let Core::Global(id, _) = &**head {
        match id.as_str() {
            "cinch.runtime.bytesLen"
            | "cinch.runtime.bytesLenI64"
            | "cinch.runtime.arrayLen"
            | "cinch.runtime.natAdd"
            | "cinch.runtime.natMul"
            | "cinch.runtime.natCmp"
            | "cinch.runtime.intAdd"
            | "cinch.runtime.intSub"
            | "cinch.runtime.intMul"
            | "cinch.runtime.intNeg"
            | "cinch.runtime.intCmp" => GvnOp::PureGlobal(id.to_string()),
            "cinch.runtime.natSub" if allow_let_only => GvnOp::PureGlobal(id.to_string()),
            _ => return None,
        }
    } else {
        return None;
    };
    let mut atoms = Vec::with_capacity(args.len());
    for a in args {
        atoms.push(gvn_atom(a, scope, tables)?);
    }
    if atoms.len() == 2 && is_commutative_gvn_op(&op) && atoms[1] < atoms[0] {
        atoms.swap(0, 1);
    }
    Some(GvnKey { op, args: atoms })
}

/// Flatten short-circuit conjunctions (`if a then b else false`, `AndBool(a, b)`)
/// so all conjuncts propagate into the dominating `then` branch.
#[crate::grows_stack]
fn collect_conjuncts<'a>(e: &'a Core, tables: &Tables, out: &mut Vec<&'a Core>, depth: u8) {
    if depth == 0 {
        out.push(e);
        return;
    }
    match e {
        Core::If(c, then_b, else_b) if matches!(&*else_b.body, Core::Bool(false)) => {
            collect_conjuncts(c, tables, out, depth - 1);
            collect_conjuncts(&then_b.body, tables, out, depth - 1);
        }
        Core::App(head, args)
            if matches!(resolve_prim_op(head, tables), Some(PrimOp::AndBool)) && args.len() == 2 =>
        {
            collect_conjuncts(&args[0], tables, out, depth - 1);
            collect_conjuncts(&args[1], tables, out, depth - 1);
        }
        _ => out.push(e),
    }
}

/// Flatten short-circuit disjunctions (`if a then true else b`, `OrBool(a, b)`)
/// so all negated disjuncts propagate into the dominating `else` branch.
#[crate::grows_stack]
fn collect_disjuncts<'a>(e: &'a Core, tables: &Tables, out: &mut Vec<&'a Core>, depth: u8) {
    if depth == 0 {
        out.push(e);
        return;
    }
    match e {
        Core::If(c, then_b, else_b) if matches!(&*then_b.body, Core::Bool(true)) => {
            collect_disjuncts(c, tables, out, depth - 1);
            collect_disjuncts(&else_b.body, tables, out, depth - 1);
        }
        Core::App(head, args)
            if matches!(resolve_prim_op(head, tables), Some(PrimOp::OrBool)) && args.len() == 2 =>
        {
            collect_disjuncts(&args[0], tables, out, depth - 1);
            collect_disjuncts(&args[1], tables, out, depth - 1);
        }
        _ => out.push(e),
    }
}

fn extract_single_branch_consts(
    cond: &Core,
    scope: &Scope,
    tables: &Tables,
    classes: &HashMap<LocalId, Class>,
    then_facts: &mut Vec<(LocalId, Core)>,
    else_facts: &mut Vec<(LocalId, Core)>,
) {
    let is_raw = |root: LocalId| classes.get(&root).is_none_or(|c| matches!(c, Class::Raw));
    match cond {
        Core::Var(v) => {
            let root = scope.root_of(*v);
            if is_raw(root) {
                then_facts.push((root, Core::Bool(true)));
                else_facts.push((root, Core::Bool(false)));
            }
        }
        Core::App(head, args) => {
            if let Some(op) = resolve_prim_op(head, tables) {
                match (op, args.as_slice()) {
                    (PrimOp::NotBool, [Core::Var(v)]) => {
                        let root = scope.root_of(*v);
                        if is_raw(root) {
                            then_facts.push((root, Core::Bool(false)));
                            else_facts.push((root, Core::Bool(true)));
                        }
                    }
                    (PrimOp::EqBool, [Core::Var(v), Core::Bool(b)])
                    | (PrimOp::EqBool, [Core::Bool(b), Core::Var(v)]) => {
                        let root = scope.root_of(*v);
                        if is_raw(root) {
                            then_facts.push((root, Core::Bool(*b)));
                            else_facts.push((root, Core::Bool(!*b)));
                        }
                    }
                    (PrimOp::NeBool, [Core::Var(v), Core::Bool(b)])
                    | (PrimOp::NeBool, [Core::Bool(b), Core::Var(v)]) => {
                        let root = scope.root_of(*v);
                        if is_raw(root) {
                            then_facts.push((root, Core::Bool(!*b)));
                            else_facts.push((root, Core::Bool(*b)));
                        }
                    }
                    (PrimOp::Cmp { ty, op: CmpOp::Eq }, [Core::Var(v), Core::Int(n)])
                    | (PrimOp::Cmp { ty, op: CmpOp::Eq }, [Core::Int(n), Core::Var(v)])
                        if is_word_int_scalar(ty) =>
                    {
                        let root = scope.root_of(*v);
                        if is_raw(root) {
                            then_facts.push((root, Core::Int(*n)));
                        }
                    }
                    (PrimOp::Cmp { ty, op: CmpOp::Ne }, [Core::Var(v), Core::Int(n)])
                    | (PrimOp::Cmp { ty, op: CmpOp::Ne }, [Core::Int(n), Core::Var(v)])
                        if is_word_int_scalar(ty) =>
                    {
                        let root = scope.root_of(*v);
                        if is_raw(root) {
                            else_facts.push((root, Core::Int(*n)));
                        }
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
}

fn extract_branch_consts(
    cond: &Core,
    scope: &Scope,
    tables: &Tables,
    classes: &HashMap<LocalId, Class>,
) -> (Vec<(LocalId, Core)>, Vec<(LocalId, Core)>) {
    let mut then_facts = Vec::new();
    let mut else_facts = Vec::new();
    let mut conjs = Vec::new();
    collect_conjuncts(cond, tables, &mut conjs, 8);
    if conjs.len() > 1 {
        let mut dummy = Vec::new();
        for c in conjs {
            extract_single_branch_consts(c, scope, tables, classes, &mut then_facts, &mut dummy);
        }
        return (then_facts, else_facts);
    }
    let mut disjs = Vec::new();
    collect_disjuncts(cond, tables, &mut disjs, 8);
    if disjs.len() > 1 {
        let mut dummy = Vec::new();
        for d in disjs {
            extract_single_branch_consts(d, scope, tables, classes, &mut dummy, &mut else_facts);
        }
        return (then_facts, else_facts);
    }
    extract_single_branch_consts(cond, scope, tables, classes, &mut then_facts, &mut else_facts);
    (then_facts, else_facts)
}

fn invert_cmp(op: CmpOp) -> CmpOp {
    match op {
        CmpOp::Eq => CmpOp::Ne,
        CmpOp::Ne => CmpOp::Eq,
        CmpOp::Lt => CmpOp::Ge,
        CmpOp::Le => CmpOp::Gt,
        CmpOp::Gt => CmpOp::Le,
        CmpOp::Ge => CmpOp::Lt,
    }
}

pub(crate) fn swap_cmp(op: CmpOp) -> CmpOp {
    match op {
        CmpOp::Eq => CmpOp::Eq,
        CmpOp::Ne => CmpOp::Ne,
        CmpOp::Lt => CmpOp::Gt,
        CmpOp::Le => CmpOp::Ge,
        CmpOp::Gt => CmpOp::Lt,
        CmpOp::Ge => CmpOp::Le,
    }
}

fn make_cmp_gvn_key(ty: Scalar, op: CmpOp, a: GvnAtom, b: GvnAtom) -> GvnKey {
    let gop = GvnOp::Prim(PrimOp::Cmp { ty, op });
    let mut atoms = vec![a, b];
    if is_commutative_gvn_op(&gop) && atoms[1] < atoms[0] {
        atoms.swap(0, 1);
    }
    GvnKey { op: gop, args: atoms }
}

fn extract_single_branch_gvn_facts(
    cond: &Core,
    scope: &Scope,
    tables: &Tables,
    then_gvn: &mut Vec<(GvnKey, Core)>,
    else_gvn: &mut Vec<(GvnKey, Core)>,
) {
    if let Some(k) = gvn_key_with(cond, scope, tables, false) {
        then_gvn.push((k.clone(), Core::Bool(true)));
        else_gvn.push((k, Core::Bool(false)));
    }
    if let Core::App(head, args) = cond {
        if let Some(PrimOp::Cmp { ty, op }) = resolve_prim_op(head, tables) {
            if is_word_int_scalar(ty) && args.len() == 2 {
                if let (Some(a), Some(b)) = (gvn_atom(&args[0], scope, tables), gvn_atom(&args[1], scope, tables)) {
                    let inv = invert_cmp(op);
                    let sw = swap_cmp(op);
                    let inv_sw = invert_cmp(sw);
                    then_gvn.push((make_cmp_gvn_key(ty, inv, a.clone(), b.clone()), Core::Bool(false)));
                    else_gvn.push((make_cmp_gvn_key(ty, inv, a.clone(), b.clone()), Core::Bool(true)));
                    if !matches!(op, CmpOp::Eq | CmpOp::Ne) {
                        then_gvn.push((make_cmp_gvn_key(ty, sw, b.clone(), a.clone()), Core::Bool(true)));
                        else_gvn.push((make_cmp_gvn_key(ty, sw, b.clone(), a.clone()), Core::Bool(false)));
                        then_gvn.push((make_cmp_gvn_key(ty, inv_sw, b.clone(), a.clone()), Core::Bool(false)));
                        else_gvn.push((make_cmp_gvn_key(ty, inv_sw, b.clone(), a.clone()), Core::Bool(true)));
                    }
                    if matches!(op, CmpOp::Lt | CmpOp::Gt) {
                        then_gvn.push((make_cmp_gvn_key(ty, CmpOp::Eq, a.clone(), b.clone()), Core::Bool(false)));
                        then_gvn.push((make_cmp_gvn_key(ty, CmpOp::Ne, a.clone(), b.clone()), Core::Bool(true)));
                    } else if matches!(op, CmpOp::Le | CmpOp::Ge) {
                        else_gvn.push((make_cmp_gvn_key(ty, CmpOp::Eq, a.clone(), b.clone()), Core::Bool(false)));
                        else_gvn.push((make_cmp_gvn_key(ty, CmpOp::Ne, a.clone(), b.clone()), Core::Bool(true)));
                    }
                }
            }
        }
    }
}

/// Extract dominating GVN boolean facts implied by an `If` condition,
/// including short-circuit `&&`/`||` conjuncts/disjuncts and negated/swapped
/// integer comparisons (`a < b` implies `a >= b == false`, `b > a == true`,
/// `b <= a == false`, `a == b == false`, `a /= b == true`).
fn extract_branch_gvn_facts(
    cond: &Core,
    scope: &Scope,
    tables: &Tables,
) -> (Vec<(GvnKey, Core)>, Vec<(GvnKey, Core)>) {
    let mut then_gvn = Vec::new();
    let mut else_gvn = Vec::new();
    let mut conjs = Vec::new();
    collect_conjuncts(cond, tables, &mut conjs, 8);
    if conjs.len() > 1 {
        let mut dummy = Vec::new();
        for c in conjs {
            extract_single_branch_gvn_facts(c, scope, tables, &mut then_gvn, &mut dummy);
        }
        return (then_gvn, else_gvn);
    }
    let mut disjs = Vec::new();
    collect_disjuncts(cond, tables, &mut disjs, 8);
    if disjs.len() > 1 {
        let mut dummy = Vec::new();
        for d in disjs {
            extract_single_branch_gvn_facts(d, scope, tables, &mut dummy, &mut else_gvn);
        }
        return (then_gvn, else_gvn);
    }
    extract_single_branch_gvn_facts(cond, scope, tables, &mut then_gvn, &mut else_gvn);
    (then_gvn, else_gvn)
}

/// Fold binary pure total operations whose two operands resolve to the same
/// GVN equivalence class (through `scope.alias` or branch equality `if a == b`).
fn gvn_self_fold(key: &GvnKey) -> Option<Core> {
    if key.args.len() != 2 || key.args[0] != key.args[1] {
        return None;
    }
    match &key.op {
        GvnOp::Prim(PrimOp::Arith { ty, op: ArithOp::Sub, mode: ArithMode::Wrapping })
            if is_word_int_scalar(*ty) =>
        {
            Some(Core::Int(0))
        }
        GvnOp::Prim(PrimOp::Bit { ty, op: BitOp::Xor }) if is_word_int_scalar(*ty) => {
            Some(Core::Int(0))
        }
        GvnOp::Prim(PrimOp::Cmp { ty, op }) if is_word_int_scalar(*ty) => {
            Some(Core::Bool(matches!(op, CmpOp::Eq | CmpOp::Le | CmpOp::Ge)))
        }
        GvnOp::Prim(PrimOp::EqBool) => Some(Core::Bool(true)),
        GvnOp::Prim(PrimOp::NeBool) => Some(Core::Bool(false)),
        GvnOp::Prim(PrimOp::Nat(NatOp::Sub)) => Some(Core::ConstBig { nat: true, digits: "0".into() }),
        GvnOp::Prim(PrimOp::Int(IntOp::Sub)) => Some(Core::ConstBig { nat: false, digits: "0".into() }),
        GvnOp::Prim(PrimOp::Nat(NatOp::Cmp)) | GvnOp::Prim(PrimOp::Int(IntOp::Cmp)) => Some(Core::Int(0)),
        GvnOp::PureGlobal(name) => match name.as_str() {
            "cinch.runtime.natSub" => Some(Core::ConstBig { nat: true, digits: "0".into() }),
            "cinch.runtime.intSub" => Some(Core::ConstBig { nat: false, digits: "0".into() }),
            "cinch.runtime.natCmp" | "cinch.runtime.intCmp" => Some(Core::Int(0)),
            _ => None,
        },
        _ => None,
    }
}

fn extract_single_branch_aliases(
    cond: &Core,
    scope: &Scope,
    tables: &Tables,
    classes: &HashMap<LocalId, Class>,
    then_aliases: &mut Vec<(LocalId, LocalId)>,
    else_aliases: &mut Vec<(LocalId, LocalId)>,
) {
    let is_raw = |root: LocalId| classes.get(&root).is_none_or(|c| matches!(c, Class::Raw));
    let is_tobj = |root: LocalId| classes.get(&root).is_some_and(|c| matches!(c, Class::TObj));
    if let Core::App(head, args) = cond {
        if let Some(op) = resolve_prim_op(head, tables) {
            if let [Core::Var(va), Core::Var(vb)] = args.as_slice() {
                let ra = scope.root_of(*va);
                let rb = scope.root_of(*vb);
                if ra != rb && is_raw(ra) && is_raw(rb) {
                    let (canon, alias) = if ra.0 < rb.0 { (ra, rb) } else { (rb, ra) };
                    match op {
                        PrimOp::Cmp { ty, op: CmpOp::Eq } if is_word_int_scalar(ty) => {
                            then_aliases.push((alias, canon));
                        }
                        PrimOp::Cmp { ty, op: CmpOp::Ne } if is_word_int_scalar(ty) => {
                            else_aliases.push((alias, canon));
                        }
                        PrimOp::EqBool => then_aliases.push((alias, canon)),
                        PrimOp::NeBool => else_aliases.push((alias, canon)),
                        _ => {}
                    }
                }
            }
            // `eq-i64(natCmp(a, b), 0)` / `eq-i64(intCmp(a, b), 0)` -> alias
            // `b ~> a` in `scope.alias` (used strictly for GVN / self-folding,
            // never direct AST substitution so Perceus RC ownership is untouched).
            if matches!(op, PrimOp::Cmp { ty: Scalar::I64, op: CmpOp::Eq | CmpOp::Ne }) {
                let cmp_expr = match args.as_slice() {
                    [e, Core::Int(0)] | [Core::Int(0), e] => Some(e),
                    _ => None,
                };
                if let Some(Core::App(ch, ca)) = cmp_expr {
                    if matches!(
                        resolve_prim_op(ch, tables),
                        Some(PrimOp::Nat(NatOp::Cmp) | PrimOp::Int(IntOp::Cmp))
                    ) {
                        if let [Core::Var(va), Core::Var(vb)] = ca.as_slice() {
                            let ra = scope.root_of(*va);
                            let rb = scope.root_of(*vb);
                            if ra != rb && is_tobj(ra) && is_tobj(rb) {
                                let (canon, alias) = if ra.0 < rb.0 { (ra, rb) } else { (rb, ra) };
                                if matches!(op, PrimOp::Cmp { op: CmpOp::Eq, .. }) {
                                    then_aliases.push((alias, canon));
                                } else {
                                    else_aliases.push((alias, canon));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Extract dominating raw-variable equality aliases (`if a == b` -> `b ~> a` in
/// then-branch, `if a /= b` -> `b ~> a` in else-branch, including across
/// short-circuit `&&`/`||`) so GVN unifies equivalent expressions across `a` and `b`.
fn extract_branch_aliases(
    cond: &Core,
    scope: &Scope,
    tables: &Tables,
    classes: &HashMap<LocalId, Class>,
) -> (Vec<(LocalId, LocalId)>, Vec<(LocalId, LocalId)>) {
    let mut then_aliases = Vec::new();
    let mut else_aliases = Vec::new();
    let mut conjs = Vec::new();
    collect_conjuncts(cond, tables, &mut conjs, 8);
    if conjs.len() > 1 {
        let mut dummy = Vec::new();
        for c in conjs {
            extract_single_branch_aliases(c, scope, tables, classes, &mut then_aliases, &mut dummy);
        }
        return (then_aliases, else_aliases);
    }
    let mut disjs = Vec::new();
    collect_disjuncts(cond, tables, &mut disjs, 8);
    if disjs.len() > 1 {
        let mut dummy = Vec::new();
        for d in disjs {
            extract_single_branch_aliases(d, scope, tables, classes, &mut dummy, &mut else_aliases);
        }
        return (then_aliases, else_aliases);
    }
    extract_single_branch_aliases(cond, scope, tables, classes, &mut then_aliases, &mut else_aliases);
    (then_aliases, else_aliases)
}

/// A value in the sense the rules need: evaluating it cannot run an
/// effect, cannot allocate a memo cell, and cannot read one. A
/// constructor application whose arguments are all values is a value too
/// (its block allocation is unobservable), which is what makes the
/// known-constructor substitution safe in a strict language.
#[crate::grows_stack]
fn is_value(e: &Core, tables: &Tables) -> bool {
    match e {
        Core::Int(_) | Core::Wide(_)
        | Core::ConstBig { .. }
        | Core::ConstBytes(_)
        | Core::ConstString { .. }
        | Core::ConstSym(_)
        | Core::Bool(_)
        | Core::Unit
        | Core::Var(_)
        | Core::Ctor(..)
        | Core::Prim(_)
        | Core::Foreign(_)
        | Core::SpliceVal(_)
        | Core::StrLit(_)
        | Core::SyntaxLit(..) => true,
        // A nullary reference executes its body instead of producing a
        // function value. Its work cannot move past another strict binding.
        Core::Global(id, _) => tables.arity.get(id.as_str()).is_some_and(|arity| *arity > 0),
        Core::App(head, args) => {
            matches!(&**head, Core::Ctor(id, _) if tables.ctors.contains_key(id.as_str()))
                && args.iter().all(|a| is_value(a, tables))
        }
        _ => false,
    }
}


/// The constructor a value is, when it is one and every argument is a
/// value. `App` carries at least one argument, so a nullary constructor
/// is the bare `Ctor` node.
fn ctor_app(e: &Core, tables: &Tables) -> Option<usize> {
    match e {
        Core::App(head, args) => match &**head {
            Core::Ctor(id, _) => {
                let (tag, _) = *tables.ctors.get(id.as_str())?;
                args.iter().all(|a| is_value(a, tables)).then_some(tag)
            }
            _ => None,
        },
        Core::Ctor(id, _) => {
            let (tag, 0) = *tables.ctors.get(id.as_str())? else { return None };
            Some(tag)
        }
        _ => None,
    }
}

/// Like [`ctor_app`], but also accepts fields that are pure allocation-only
/// closure or dictionary constructions over values (`pure_construction`),
/// such as `Hooks (lam f [d]) (lam g [d])` emitted by `specialise-arguments`.
fn pure_ctor_app(e: &Core, tables: &Tables) -> Option<usize> {
    match e {
        Core::App(head, args) => match &**head {
            Core::Ctor(id, _) => {
                let (tag, arity) = *tables.ctors.get(id.as_str())?;
                (arity == args.len()
                    && args.iter().all(|a| is_value(a, tables) || pure_construction(a)))
                    .then_some(tag)
            }
            _ => None,
        },
        Core::Ctor(id, _) => {
            let (tag, 0) = *tables.ctors.get(id.as_str())? else { return None };
            Some(tag)
        }
        _ => None,
    }
}

/// The arguments of a constructor application, empty for a nullary one.
fn ctor_args(e: &Core) -> Vec<Core> {
    match e {
        Core::App(_, args) => args.clone(),
        _ => Vec::new(),
    }
}

/// Substitute `from` with `to` throughout `e`. Local ids are unique in a
/// unit, so no binder shadows `from`; the substitution is capture free.
///
/// The walk visits every child position, including an application's head:
/// `child_slots` leaves the head out (an application's head is a unit name
/// in almost every body), and a projection or case binder substituted into
/// closure position would otherwise stay behind as an unbound local. A
/// quotation's retained body is not walked: it is a separate binding
/// scope, and [`known_constructor`] refuses a body that carries one.
#[crate::grows_stack]
fn subst(e: &mut Core, from: LocalId, to: &Core) {
    match e {
        Core::Var(l) if *l == from => *e = to.clone(),
        Core::App(head, args) => {
            subst(head, from, to);
            for a in args {
                subst(a, from, to);
            }
        }
        Core::DeclsQuote { holes, .. } => {
            for h in holes {
                subst(h, from, to);
            }
        }
        Core::RefSet(l, v, _) | Core::BoxInit(l, v, _) | Core::LazyInit(l, v) => {
            if *l == from {
                if let Core::Var(new_l) = to {
                    *l = *new_l;
                }
            }
            subst(v, from, to);
        }
        _ => {
            for slot in child_slots(e) {
                subst(slot, from, to);
            }
        }
    }
}

/// Visit every child of `e`, application heads and quotation holes
/// included; a quotation's retained body counts as a child for the
/// mention test (a binder it reads must not be dropped).
fn visit_children<'a>(e: &'a Core, f: &mut impl FnMut(&'a Core)) {
    match e {
        Core::App(head, args) => {
            f(head);
            for a in args {
                f(a);
            }
        }
        Core::Quote { holes, body, .. } => {
            for h in holes {
                f(h);
            }
            if let Some(body) = body {
                f(body);
            }
        }
        _ => {
            for child in child_slots_imm(e) {
                f(child);
            }
        }
    }
}

/// Whole-program dead-code elimination for `cinch_runtime_is_active`.
///
/// Called strictly under `LoweringScope::Whole` after `prune_excluding`: if no
/// remaining `FnDef` invokes concurrency primitives (`WithScope` / `Spawn`) or
/// references any runtime activator (`cinch_runtime_activate`,
/// `cinch_runtime_push_custom`, `cinch_runtime_set_backend`), replaces every
/// `cinch_runtime_is_active` call with `Core::Int(0)` and drops the dead query
/// entries from `program.foreigns`.
pub fn fold_inactive_runtime_latch(
    program: &mut Program,
    imported_fns: &mut [FnDef],
    roots: &[String],
    excluded: &HashSet<String>,
) {
    use crate::core::{ConcOp, PrimOp};
    let in_excluded = |name: &str| symbol_has_module_prefix(name, excluded);
    let mut query_units: HashSet<String> = HashSet::new();
    let mut activate_units: HashSet<String> = HashSet::new();
    for (unit, fp) in &program.foreigns {
        match fp.symbol.as_str() {
            "cinch_runtime_is_active" => {
                query_units.insert(unit.clone());
                query_units.insert(fp.unit.clone());
            }
            "cinch_runtime_activate"
            | "cinch_runtime_push_custom"
            | "cinch_runtime_set_backend" => {
                activate_units.insert(unit.clone());
                activate_units.insert(fp.unit.clone());
            }
            _ => {}
        }
    }
    for unit in [
        "effect/fs.raw-runtime-active",
        "effect/io/driver.raw-runtime-active",
        "effect/scheduler.raw-runtime-is-active",
    ] {
        query_units.insert(unit.to_string());
    }
    for unit in [
        "effect/scheduler.raw-runtime-push-custom",
        "effect/scheduler.raw-runtime-set-backend",
        "effect/io/driver.raw-push-custom",
    ] {
        activate_units.insert(unit.to_string());
    }
    if query_units.is_empty() {
        return;
    }

    #[crate::grows_stack]
    fn uses_activator(e: &Core, activate_units: &HashSet<String>) -> bool {
        match e {
            Core::Prim(PrimOp::Conc(ConcOp::WithScope | ConcOp::Spawn)) => return true,
            Core::Foreign(u) if activate_units.contains(u) => return true,
            Core::Global(g, _) if activate_units.contains(g.as_str()) => return true,
            _ => {}
        }
        let mut found = false;
        visit_children(e, &mut |child| {
            if !found && uses_activator(child, activate_units) {
                found = true;
            }
        });
        found
    }

    let fn_map: HashMap<&str, &FnDef> = imported_fns
        .iter()
        .chain(program.fns.iter())
        .map(|f| (f.id.as_str(), f))
        .collect();
    let mut visited: HashSet<String> = HashSet::new();
    let mut work: Vec<String> = roots.iter().cloned().collect();
    if let Some(main) = &program.main {
        work.push(main.symbol().to_string());
    }
    if let Some(gh) = &program.global_heap {
        work.push(gh.unit.clone());
    }
    for name in program.plans.keys() {
        if !in_excluded(name) && !query_units.contains(name) {
            work.push(name.clone());
        }
    }
    for plan in program.foreigns.values() {
        if plan.export && !in_excluded(&plan.unit) {
            work.push(plan.unit.clone());
        }
    }
    for inst in &program.instances {
        if !in_excluded(&inst.id.symbol()) {
            work.push(inst.id.symbol().to_string());
            for m in &inst.methods {
                work.push(m.symbol().to_string());
            }
        }
    }
    while let Some(name) = work.pop() {
        if !visited.insert(name.clone()) {
            continue;
        }
        if activate_units.contains(&name) {
            return;
        }
        if query_units.contains(&name) {
            continue;
        }
        if let Some(f) = fn_map.get(name.as_str()) {
            if uses_activator(&f.body, &activate_units) {
                return;
            }
            let mut refs = Vec::new();
            units_mentioned(&f.body, &mut refs);
            for r in refs {
                if !visited.contains(&r) {
                    work.push(r);
                }
            }
        }
    }

    #[crate::grows_stack]
    fn rewrite(e: &mut Core, query_units: &HashSet<String>) -> bool {
        let is_query = match e {
            Core::App(head, args) => match &**head {
                Core::Prim(PrimOp::Force) if args.len() == 1 => match &args[0] {
                    Core::Lam { fn_id, env, .. } => {
                        env.is_empty() && query_units.contains(fn_id.as_str())
                    }
                    Core::Foreign(u) => query_units.contains(u),
                    Core::Global(g, _) => query_units.contains(g.as_str()),
                    _ => false,
                },
                Core::Foreign(u) => query_units.contains(u),
                Core::Global(g, _) => query_units.contains(g.as_str()),
                _ => false,
            },
            _ => false,
        };
        if is_query {
            *e = Core::Int(0);
            return true;
        }
        let mut changed = false;
        for slot in crate::core::child_slots(e) {
            if rewrite(slot, query_units) {
                changed = true;
            }
        }
        changed
    }

    for f in program.fns.iter_mut().chain(imported_fns.iter_mut()) {
        if query_units.contains(f.id.as_str()) {
            f.body = Core::Int(0);
        } else {
            rewrite(&mut f.body, &query_units);
        }
    }
    let mut still_mentioned: HashSet<String> = HashSet::new();
    for f in &program.fns {
        if query_units.contains(f.id.as_str()) {
            continue;
        }
        let mut refs = Vec::new();
        units_mentioned(&f.body, &mut refs);
        for r in refs {
            if query_units.contains(&r) {
                still_mentioned.insert(r);
            }
        }
    }
    program
        .plans
        .retain(|k, _| !query_units.contains(k) || still_mentioned.contains(k));
    program
        .fns
        .retain(|f| !query_units.contains(f.id.as_str()) || still_mentioned.contains(f.id.as_str()));
    program.foreigns.retain(|k, fp| {
        (!query_units.contains(k) && !query_units.contains(&fp.unit))
            || still_mentioned.contains(k)
            || still_mentioned.contains(&fp.unit)
    });
}

/// Whether the term mentions `l`.
#[crate::grows_stack]
fn mentions(e: &Core, l: LocalId) -> bool {
    if matches!(
        e,
        Core::Var(x)
            | Core::RefSet(x, ..)
            | Core::BoxInit(x, ..)
            | Core::LazyInit(x, ..)
            | Core::Dup(x, ..)
            | Core::Drop(x, ..)
            if *x == l
    ) {
        return true;
    }
    let mut found = false;
    visit_children(e, &mut |child| {
        if !found && mentions(child, l) {
            found = true;
        }
    });
    found
}

// ------------------------------------------------- occurrence analysis
//
// GHC decides whether a binding is worth keeping before it decides on size:
// a binder read exactly once is substituted whatever the size of its right
// hand side, and a binder read never is dropped when dropping it discards
// nothing observable. Those two rules are what make a chain of one-shot
// helpers vanish without any size heuristic, and they are the half of
// GHC's simplifier this pass was missing (OccurAnal's `OnceAndOnly`, and
// `preInlineUnconditionally` in the simplifier).
//
// The analysis is one walk per unit per pass, recomputed because a rewrite
// can change a count. A stale count can only make the pass do less, except
// for the one hazard that matters in a strict language: a substitution
// moves the right hand side's work to its read, so a read under a branch
// that may not be taken would drop the work instead of moving it. That is
// why the rule also requires the read to be in the spine, and why a read
// inside a join body (reached once per jump) is excluded.

/// One binder's occurrence in a unit body.
#[derive(Clone, Copy, Default)]
struct Occ {
    /// Reads of the binder.
    uses: usize,
    /// A read inside a join body, reached once per jump.
    in_join: bool,
}

/// Count every binder's reads in `e`, including the reads a count operation
/// names directly rather than as a child term. The walk covers every child
/// position, an application's head and a quotation's retained body included:
/// missing a read makes a live binder look dead, and the dead-binder rule
/// then removes it.
#[crate::grows_stack]
fn occurrences(e: &Core, in_join: bool, out: &mut HashMap<LocalId, Occ>) {
    let read = |x: &LocalId, out: &mut HashMap<LocalId, Occ>| {
        let entry = out.entry(*x).or_default();
        entry.uses += 1;
        entry.in_join |= in_join;
    };
    match e {
        Core::Var(x) => {
            read(x, out);
            return;
        }
        Core::Dup(x, _, body) | Core::Drop(x, _, body) => {
            read(x, out);
            occurrences(body, in_join, out);
            return;
        }
        Core::RefSet(x, v, _) | Core::BoxInit(x, v, _) | Core::LazyInit(x, v) => {
            read(x, out);
            occurrences(v, in_join, out);
            return;
        }
        Core::Release(rel) => {
            let crate::core::CoreRelease { block, moved, rest, token, body  } = &**rel;
            read(block, out);
            for (x, _) in moved.iter().chain(rest.iter()) {
                read(x, out);
            }
            if let Some(t) = token {
                read(t, out);
            }
            occurrences(body, in_join, out);
            return;
        }
        Core::Reuse { token, args, .. } => {
            read(token, out);
            for a in args {
                occurrences(a, in_join, out);
            }
            return;
        }
        Core::App(head, args) => {
            occurrences(head, in_join, out);
            for a in args {
                occurrences(a, in_join, out);
            }
            return;
        }
        Core::Join { body, rest, .. } => {
            occurrences(body, true, out);
            occurrences(rest, in_join, out);
            return;
        }
        Core::Quote { holes, body, .. } => {
            for h in holes {
                occurrences(h, in_join, out);
            }
            if let Some(body) = body {
                occurrences(body, true, out);
            }
            return;
        }
        Core::DeclsQuote { holes, .. } => {
            for h in holes {
                occurrences(h, in_join, out);
            }
            return;
        }
        // Every binder the analysis sees has an entry, read or not, so the
        // dead-binder rule can tell "no uses" from "bound after the count".
        Core::Let(x, ..) => {
            out.entry(*x).or_default();
        }
        _ => {}
    }
    for child in child_slots_imm(e) {
        occurrences(child, in_join, out);
    }
}

/// Whether every read of `l` in `e` is on the evaluator's spine: not inside
/// a decision's alternative, an `If` branch, a join body or a retained
/// quotation, any of which may be skipped or repeated. The walk covers the
/// same positions as [`occurrences`], so a read can never be counted as
/// spine-free by one and missed by the other.
#[crate::grows_stack]
fn spine_only(e: &Core, l: LocalId, spine: bool) -> bool {
    match e {
        Core::Var(x) => *x != l || spine,
        Core::Case { scrut, alts } => {
            spine_only(scrut, l, spine) && alts.iter().all(|a| spine_only(&a.body, l, false))
        }
        Core::If(condition, then, otherwise) => {
            spine_only(condition, l, spine)
                && spine_only(&then.body, l, false)
                && spine_only(&otherwise.body, l, false)
        }
        Core::Join { body, rest, .. } => spine_only(body, l, false) && spine_only(rest, l, spine),
        Core::App(head, args) => {
            spine_only(head, l, spine) && args.iter().all(|a| spine_only(a, l, spine))
        }
        Core::Quote { holes, body, .. } => {
            holes.iter().all(|h| spine_only(h, l, spine))
                && body.as_deref().is_none_or(|b| spine_only(b, l, false))
        }
        Core::DeclsQuote { holes, .. } => holes.iter().all(|h| spine_only(h, l, spine)),
        _ => child_slots_imm(e).into_iter().all(|child| spine_only(child, l, spine)),
    }
}

/// Whether a write or an initialization in `e` names `l` as its place. The
/// place is a name, not a child term, so only another local can stand there.
#[crate::grows_stack]
fn names_place(e: &Core, l: LocalId) -> bool {
    if matches!(e, Core::RefSet(x, ..) | Core::BoxInit(x, ..) | Core::LazyInit(x, _) if *x == l) {
        return true;
    }
    let mut found = false;
    visit_children(e, &mut |child| found = found || names_place(child, l));
    found
}

/// Whether discarding an expression discards nothing observable: a value,
/// or a field read from one. A count operation is not here (it changes the
/// count), and neither is a dictionary selection, which hands out an owned
/// reference.
/// Whether `e` is cheap and safe to *move* (e.g. `Rule::PreInline`): a value,
/// a projection from one, or a dictionary/closure allocation over values.
/// Pure primitive applications are deliberately excluded so `PreInline` keeps
/// ANF bindings intact for GVN and Perceus RC move/borrow analysis.
#[crate::grows_stack]
fn speculatable(e: &Core, tables: &Tables) -> bool {
    match e {
        Core::Proj(inner, _) => speculatable(inner, tables) || is_value(inner, tables),
        // Building a dictionary or a closure over values only allocates, so
        // an unread one is harmless to drop. This is what removes the
        // dictionary a resolved polymorphic value and the closure a
        // contified continuation leave behind.
        Core::InstDict(_, subs, _) => subs.iter().all(capture_value),
        Core::Lam { env, .. } => env.iter().all(capture_value),
        _ => is_value(e, tables),
    }
}

/// Pure total *scalar-only* primitive ops (boolean & machine-word ops with no
/// heap-object operands) that are safe to drop even when their result is unused.
/// Heap-reading length queries (`BytesLen`, `BytesLenI64`, `ArrayLen`) are
/// deliberately excluded because Cinch's FFI keep-alive idiom (`sys-held b x =
/// case bytes-len b of _ -> x` in `Prim.Sys.Darwin`) relies on an unused
/// `bytes-len b` keeping `b` live past a raw `bytes-data b` C call.
fn is_droppable_scalar_prim(op: PrimOp) -> bool {
    match op {
        PrimOp::NotBool | PrimOp::AndBool | PrimOp::OrBool | PrimOp::EqBool | PrimOp::NeBool => true,
        PrimOp::Bytes(BytesOp::Len | BytesOp::LenI64)
        | PrimOp::Array { op: crate::arrays::ArrayOp::Len, .. } => true,
        PrimOp::Arith { ty, mode: ArithMode::Wrapping, .. }
        | PrimOp::Neg { ty, mode: ArithMode::Wrapping }
        | PrimOp::Bit { ty, .. }
        | PrimOp::BitNot { ty }
        | PrimOp::BitScan { ty, .. }
        | PrimOp::Rotate { ty, .. }
        | PrimOp::Shift { ty, checked: false, .. }
        | PrimOp::Cmp { ty, .. }
        | PrimOp::Bound { ty, .. } => is_word_int_scalar(ty) || ty == Scalar::Char,
        PrimOp::Conv { from, to, mode: ConvMode::Total | ConvMode::Wrapping } => {
            fixed_scalar_bits(from).is_some() && fixed_scalar_bits(to).is_some()
        }
        PrimOp::CharToU32 => true,
        _ => false,
    }
}

/// Whether `e` is pure, total, and safe to *drop* without observable effect
/// (used by `Rule::DeadBinder` and absorbing/same-branch rewrites in
/// `simplify_prim`). Extends `speculatable` with pure total scalar-only
/// primitive calls over droppable arguments.
#[crate::grows_stack]
fn droppable(e: &Core, tables: &Tables) -> bool {
    match e {
        Core::App(head, args)
            if resolve_prim_op(head, tables).is_some_and(is_droppable_scalar_prim) =>
        {
            args.iter().all(|a| droppable(a, tables))
        }
        _ => speculatable(e, tables),
    }
}

/// Whether the term carries a quotation, whose retained body is a binding
/// scope of its own.
#[crate::grows_stack]
fn carries_quote(e: &Core) -> bool {
    if matches!(e, Core::Quote { .. } | Core::DeclsQuote { .. }) {
        return true;
    }
    let mut found = false;
    visit_children(e, &mut |child| {
        if !found && carries_quote(child) {
            found = true;
        }
    });
    found
}

#[derive(Clone, Copy)]
enum Rule {
    CaseMerge,
    KnownConstructor,
    DirectDictCall,
    /// A local closure called only in tail position, turned into a join
    /// point (`contify`).
    Contify,
    /// A call of a known closure, made a direct call of its unit
    /// (`known-closure-call`).
    KnownClosureCall,
    /// A call redirected to a copy of its callee specialised to a known
    /// argument (`specialise-arguments`).
    SpecialiseArgument,
    /// A partial application applied exactly once, merged into one
    /// saturated call (`saturate-partial`).
    SaturatePartial,
    CaseOfCase,
    Inline,
    /// A decision on a computed-argument constructor application, folded by
    /// rebinding the arguments where the construction stood.
    KnownConstructorComputed,
    /// A record field projection of a constructor application, replaced by
    /// the field.
    Projection,
    /// A binding whose one read is in the spine, substituted whatever its
    /// size (GHC's `preInlineUnconditionally`).
    PreInline,
    /// A binding nothing reads and whose value is harmless to discard
    /// (GHC's dead-binder drop).
    DeadBinder,
    /// Constant folding or algebraic identity on a pure machine primitive,
    /// or dead-branch elimination on a literal `Core::If`.
    PrimFold,
}

/// The accumulator every pass shares: the tick total, the per-rule
/// counts, and whether the pass changed anything.
#[derive(Default)]
struct Ticks {
    ticks: usize,
    case_merge: usize,
    known_ctor: usize,
    known_ctor_computed: usize,
    projection: usize,
    dict_call: usize,
    contified: usize,
    closure_calls: usize,
    specialised: usize,
    saturate: usize,
    case_of_case: usize,
    joins: usize,
    duplicated: usize,
    inline: usize,
    pre_inline: usize,
    dead_binder: usize,
    prim_fold: usize,
    lss: crate::core::LssStats,
    changed: bool,
}

impl Ticks {
    fn merge_from(&mut self, other: &Ticks) {
        self.ticks += other.ticks;
        self.case_merge += other.case_merge;
        self.known_ctor += other.known_ctor;
        self.known_ctor_computed += other.known_ctor_computed;
        self.projection += other.projection;
        self.dict_call += other.dict_call;
        self.contified += other.contified;
        self.closure_calls += other.closure_calls;
        self.specialised += other.specialised;
        self.saturate += other.saturate;
        self.case_of_case += other.case_of_case;
        self.joins += other.joins;
        self.duplicated += other.duplicated;
        self.inline += other.inline;
        self.pre_inline += other.pre_inline;
        self.dead_binder += other.dead_binder;
        self.prim_fold += other.prim_fold;
        self.changed |= other.changed;
    }

    fn fire(&mut self, rule: Rule) {
        self.ticks += 1;
        self.changed = true;
        match rule {
            Rule::CaseMerge => self.case_merge += 1,
            Rule::KnownConstructor => self.known_ctor += 1,
            Rule::KnownConstructorComputed => self.known_ctor_computed += 1,
            Rule::Projection => self.projection += 1,
            Rule::DirectDictCall => self.dict_call += 1,
            Rule::Contify => self.contified += 1,
            Rule::KnownClosureCall => self.closure_calls += 1,
            Rule::SpecialiseArgument => self.specialised += 1,
            Rule::SaturatePartial => self.saturate += 1,
            Rule::CaseOfCase => self.case_of_case += 1,
            Rule::Inline => self.inline += 1,
            Rule::PreInline => self.pre_inline += 1,
            Rule::DeadBinder => self.dead_binder += 1,
            Rule::PrimFold => self.prim_fold += 1,
        }
    }
}

/// One pass over a unit: children first, then the node's own rewrites.
/// `scope` maps a local to the constructor application a surrounding
/// `let` bound it to, which is the only form of scrutinee knowledge the
/// pass uses (the analysis-free version of GHC's occurrence information).
#[crate::grows_stack]
fn pass(
    e: &mut Core,
    scope: &mut Scope,
    tables: &Tables,
    classes: &HashMap<LocalId, Class>,
    occ: &HashMap<LocalId, Occ>,
    opts: &SimplifyOptions,
    fresh: &mut Fresh,
    t: &mut Ticks,
) {
    // Children first: a rewrite below can expose a rewrite above it in the
    // same pass, and the reverse order would need another pass for the
    // same result.
    // Contification looks at a binding's uses before the body's own rewrites
    // run: `known-closure-call` would otherwise turn the tail calls it wants
    // into direct calls first, and a jump beats a call.
    if opts.contify {
        if let Some(lam) = contify(e, tables, fresh, &scope.contifying) {
            t.fire(Rule::Contify);
            scope.contifying.push(lam);
            pass(e, scope, tables, classes, occ, opts, fresh, t);
            scope.contifying.pop();
            return;
        }
    }
    match e {
        Core::Var(l) => {
            if let Some(c) = scope.const_of(*l) {
                *e = c.clone();
                t.fire(Rule::PrimFold);
                return;
            }
            if let Some(c) = scope.domain_of(*l).and_then(|d| d.is_const()) {
                *e = Core::Int(c);
                t.fire(Rule::PrimFold);
                return;
            }
        }
        Core::Let(l, l_class, value, body) => {
            pass(value, scope, tables, classes, occ, opts, fresh, t);
            let let_class = concrete(*l_class);
            let mut gvn_replaced = false;
            if let Some(key) = gvn_key_with(value, scope, tables, true) {
                let gvn_hit = gvn_self_fold(&key).or_else(|| scope.gvn.get(&key).cloned());
                if let Some(existing) = gvn_hit {
                    let ok = match &existing {
                        Core::Bool(_) | Core::Int(_) | Core::Unit => matches!(let_class, Class::Raw),
                        Core::ConstBig { .. } => matches!(let_class, Class::TObj),
                        Core::Var(prev_id) => {
                            let same_class = classes
                                .get(prev_id)
                                .is_none_or(|pc| *pc == let_class);
                            same_class && matches!(let_class, Class::Raw | Class::TObj | Class::Obj)
                        }
                        _ => false,
                    };
                    if ok {
                        if let Core::Var(prev_id) = &existing {
                            scope.gvn_hits.insert(*prev_id);
                        }
                        **value = existing;
                        gvn_replaced = true;
                        t.fire(Rule::PrimFold);
                    }
                }
            }
            let alias = match &**value {
                Core::Var(w) => Some(scope.root_of(*w)),
                _ => None,
            };
            let bound = match alias {
                Some(_) => None,
                None => pure_ctor_app(value, tables)
                    .map(|_| (**value).clone())
                    .or_else(|| static_record_of(value, tables)),
            };
            let is_bound = bound.is_some();
            let dict = matches!(&**value, Core::InstDict(_, subs, _) if subs.iter().all(capture_value));
            let lam = matches!(&**value, Core::Lam { env, .. } if env.iter().all(capture_value));
            let is_const = matches!(&**value, Core::Bool(_) | Core::Int(_) | Core::Unit)
                || matches!(&**value, Core::Global(id, _) if tables.arity.get(id.as_str()).is_some_and(|a| *a > 0));
            let gvn_entry = if gvn_replaced || !matches!(let_class, Class::Raw | Class::TObj | Class::Obj) {
                None
            } else {
                gvn_key_with(value, scope, tables, true).map(|k| (k, Core::Var(*l)))
            };
            if lam {
                scope.lams.insert(*l, (**value).clone());
            }
            if let Some(w) = alias {
                scope.alias.insert(*l, w);
            }
            if let Some(v) = bound {
                scope.ctor.insert(*l, v);
            }
            if dict {
                scope.dicts.insert(*l, (**value).clone());
            }
            if is_const {
                scope.consts.insert(*l, (**value).clone());
            }
            let prev_gvn = gvn_entry
                .as_ref()
                .map(|(k, v)| (k.clone(), scope.gvn.insert(k.clone(), v.clone())));
            let dom = if !is_const && matches!(let_class, Class::Raw) {
                eval_domain(value, scope, tables).filter(|d| *d != IntDomain::TOP)
            } else {
                None
            };
            let prev_dom = dom.map(|d| scope.domains.insert(*l, d));
            let pure_expr = if !is_const
                && !gvn_replaced
                && matches!(let_class, Class::Raw)
                && is_pure_aegraph_app(value, tables)
            {
                Some((**value).clone())
            } else {
                None
            };
            let prev_pure = pure_expr.map(|expr| scope.pure_exprs.insert(*l, expr));
            pass(body, scope, tables, classes, occ, opts, fresh, t);
            if let Some(old) = prev_pure {
                match old {
                    Some(v) => {
                        scope.pure_exprs.insert(*l, v);
                    }
                    None => {
                        scope.pure_exprs.remove(&*l);
                    }
                }
            }
            if let Some(old) = prev_dom {
                match old {
                    Some(v) => {
                        scope.domains.insert(*l, v);
                    }
                    None => {
                        scope.domains.remove(&*l);
                    }
                }
            }
            if let Some((k, old)) = prev_gvn {
                match old {
                    Some(v) => {
                        scope.gvn.insert(k, v);
                    }
                    None => {
                        scope.gvn.remove(&k);
                    }
                }
            }
            if alias.is_some() {
                scope.alias.remove(&*l);
            }
            if is_bound {
                scope.ctor.remove(&*l);
            }
            if dict {
                scope.dicts.remove(&*l);
            }
            if lam {
                scope.lams.remove(&*l);
            }
            if is_const {
                scope.consts.remove(&*l);
            }
        }
        Core::If(cond, then_b, else_b) => {
            pass(cond, scope, tables, classes, occ, opts, fresh, t);
            let (then_gvn, else_gvn) = extract_branch_gvn_facts(cond, scope, tables);
            let (then_consts, else_consts) = extract_branch_consts(cond, scope, tables, classes);
            let (then_aliases, else_aliases) = extract_branch_aliases(cond, scope, tables, classes);
            let (then_doms, else_doms) = extract_branch_domains(cond, scope, tables, classes);
            // Visit then-branch with dominating condition facts (`cond = true`).
            let saved_then_aliases: Vec<(LocalId, Option<LocalId>)> = then_aliases
                .into_iter()
                .map(|(from, to)| (from, scope.alias.insert(from, to)))
                .collect();
            let saved_then_consts: Vec<(LocalId, Option<Core>)> = then_consts
                .into_iter()
                .map(|(id, val)| (id, scope.consts.insert(id, val)))
                .collect();
            let saved_then_doms: Vec<(LocalId, Option<IntDomain>)> = then_doms
                .into_iter()
                .map(|(id, dom)| (id, scope.domains.insert(id, dom)))
                .collect();
            let saved_then_gvn: Vec<(GvnKey, Option<Core>)> = then_gvn
                .into_iter()
                .map(|(k, v)| (k.clone(), scope.gvn.insert(k, v)))
                .collect();
            pass(&mut then_b.body, scope, tables, classes, occ, opts, fresh, t);
            for (k, old) in saved_then_gvn.into_iter().rev() {
                match old {
                    Some(v) => {
                        scope.gvn.insert(k, v);
                    }
                    None => {
                        scope.gvn.remove(&k);
                    }
                }
            }
            for (id, old) in saved_then_doms.into_iter().rev() {
                match old {
                    Some(v) => {
                        scope.domains.insert(id, v);
                    }
                    None => {
                        scope.domains.remove(&id);
                    }
                }
            }
            for (id, old) in saved_then_consts.into_iter().rev() {
                match old {
                    Some(v) => {
                        scope.consts.insert(id, v);
                    }
                    None => {
                        scope.consts.remove(&id);
                    }
                }
            }
            for (from, old) in saved_then_aliases.into_iter().rev() {
                match old {
                    Some(v) => {
                        scope.alias.insert(from, v);
                    }
                    None => {
                        scope.alias.remove(&from);
                    }
                }
            }
            // Visit else-branch with dominating negated facts (`cond = false`).
            let saved_else_aliases: Vec<(LocalId, Option<LocalId>)> = else_aliases
                .into_iter()
                .map(|(from, to)| (from, scope.alias.insert(from, to)))
                .collect();
            let saved_else_consts: Vec<(LocalId, Option<Core>)> = else_consts
                .into_iter()
                .map(|(id, val)| (id, scope.consts.insert(id, val)))
                .collect();
            let saved_else_doms: Vec<(LocalId, Option<IntDomain>)> = else_doms
                .into_iter()
                .map(|(id, dom)| (id, scope.domains.insert(id, dom)))
                .collect();
            let saved_else_gvn: Vec<(GvnKey, Option<Core>)> = else_gvn
                .into_iter()
                .map(|(k, v)| (k.clone(), scope.gvn.insert(k, v)))
                .collect();
            pass(&mut else_b.body, scope, tables, classes, occ, opts, fresh, t);
            for (k, old) in saved_else_gvn.into_iter().rev() {
                match old {
                    Some(v) => {
                        scope.gvn.insert(k, v);
                    }
                    None => {
                        scope.gvn.remove(&k);
                    }
                }
            }
            for (id, old) in saved_else_doms.into_iter().rev() {
                match old {
                    Some(v) => {
                        scope.domains.insert(id, v);
                    }
                    None => {
                        scope.domains.remove(&id);
                    }
                }
            }
            for (id, old) in saved_else_consts.into_iter().rev() {
                match old {
                    Some(v) => {
                        scope.consts.insert(id, v);
                    }
                    None => {
                        scope.consts.remove(&id);
                    }
                }
            }
            for (from, old) in saved_else_aliases.into_iter().rev() {
                match old {
                    Some(v) => {
                        scope.alias.insert(from, v);
                    }
                    None => {
                        scope.alias.remove(&from);
                    }
                }
            }
        }
        Core::Case { scrut, alts } => {
            pass(scrut, scope, tables, classes, occ, opts, fresh, t);
            let scrut_root = match &**scrut {
                Core::Var(v) => Some(scope.root_of(*v)),
                _ => None,
            };
            for alt in alts.iter_mut() {
                let saved = match (scrut_root, &alt.pat) {
                    (Some(root), CPat::Con { tag, fields, .. }) => {
                        Some((root, scope.case_ctor.insert(root, (*tag, fields.clone().into_vec()))))
                    }
                    _ => None,
                };
                pass(&mut alt.body, scope, tables, classes, occ, opts, fresh, t);
                if let Some((root, old)) = saved {
                    match old {
                        Some(v) => {
                            scope.case_ctor.insert(root, v);
                        }
                        None => {
                            scope.case_ctor.remove(&root);
                        }
                    }
                }
            }
        }
        Core::App(head, args) => {
            pass(head, scope, tables, classes, occ, opts, fresh, t);
            for a in args {
                pass(a, scope, tables, classes, occ, opts, fresh, t);
            }
        }
        _ => {
            for slot in child_slots(e) {
                pass(slot, scope, tables, classes, occ, opts, fresh, t);
            }
        }
    }
    // A node may admit more than one rewrite; re-examine it after each
    // firing so a chain resolves without waiting for the next pass, up to
    // a small bound in case two rules undo each other.
    for _ in 0..8 {
        let fired = if known_constructor(e, scope, tables) {
            Some(Rule::KnownConstructor)
        } else if (opts.known_constructor_computed || dictionary_arguments_only(e, tables))
            && known_constructor_computed(e, tables, classes, fresh)
        {
            Some(Rule::KnownConstructorComputed)
        } else if opts.projection && projection(e, scope, tables) {
            Some(Rule::Projection)
        } else if case_merge(e, scope) {
            Some(Rule::CaseMerge)
        } else if opts.direct_dict_calls && direct_dict_call(e, scope, tables) {
            Some(Rule::DirectDictCall)
        } else if known_closure_call(e, scope, tables) {
            Some(Rule::KnownClosureCall)
        } else if closed_lambda(e, &tables.arity) {
            Some(Rule::KnownClosureCall)
        } else if opts.saturate_partial && saturate_partial(e, occ, tables, fresh) {
            Some(Rule::SaturatePartial)
        } else if simplify_prim(e, scope, tables) {
            Some(Rule::PrimFold)
        } else if simplify_domain(e, scope, tables) {
            Some(Rule::PrimFold)
        } else if let Some(repl) = gvn_key_with(e, scope, tables, false).and_then(|key| {
            if let Some(folded) = gvn_self_fold(&key) {
                return Some(folded);
            }
            let hit = scope.gvn.get(&key)?;
            let raw_ok = matches!(hit, Core::Bool(_) | Core::Int(_) | Core::Unit)
                || (gvn_op_returns_raw(&key.op) && matches!(hit, Core::Var(_)));
            raw_ok.then(|| hit.clone())
        }) {
            if let Core::Var(prev_id) = &repl {
                scope.gvn_hits.insert(*prev_id);
            }
            *e = repl;
            Some(Rule::PrimFold)
        } else if case_of_case(e, classes, opts, tables, fresh, t) {
            Some(Rule::CaseOfCase)
        } else if sink_partial_escape(e, tables, fresh) {
            Some(Rule::KnownConstructor)
        } else {
            None
        };
        match fired {
            Some(rule) => t.fire(rule),
            None => break,
        }
    }
    // The occurrence rules, after the node's own rewrites so a count reflects
    // what the rewrites left (design/inline-unfolding-policy.md section 9).
    // With the analysis off there is no count, and a missing count must not
    // read as "every binder is dead".
    //
    // A binder nothing reads, whose value is harmless to discard, goes. That
    // is what removes the allocation an abandoned decision left behind, and
    // it is the same rule GHC states as the dead-binder drop.
    if let Core::Let(l, _, value, body) = &*e {
        // A binder this pass created has no count yet: a missing count is
        // unknown, not zero uses.
        let Some(count) = occ.get(l).copied() else { return };
        if !opts.occurrence {
            return;
        }
        if (count.uses == 0 || (count.uses <= 2 && !expr_mentions_any(body, &[*l])))
            && droppable(value, tables)
        {
            let body = (**body).clone();
            *e = body;
            t.fire(Rule::DeadBinder);
            return;
        }
        // A binder read exactly once, in the spine, is substituted whatever
        // the size of its right hand side. The spine condition is the strict
        // language's addition to GHC's rule: the work moves to the read, so a
        // read under a branch that may not be taken would drop it. A join
        // body is excluded for the same reason: it runs once per jump.
        // The right hand side must be worth moving: a value, or a load from
        // one. GHC substitutes any RHS here because in a lazy language the
        // substitution cannot lose work; in a strict one it moves the work,
        // so a memo cell or a call is left where it is.
        if count.uses == 1
            && !count.in_join
            && !scope.gvn_hits.contains(l)
            && speculatable(value, tables)
            && (matches!(**value, Core::Var(_)) || !names_place(body, *l))
            && spine_only(body, *l, true)
        {
            let (l, value) = (*l, (**value).clone());
            let mut body = (**body).clone();
            subst(&mut body, l, &value);
            *e = body;
            t.fire(Rule::PreInline);
        }
    }
}

/// Width and signedness for fixed-width machine integer scalars whose
/// bit-level wrapping, bitwise, shift, and comparison results are target
/// independent (`I8..I64`, `U8..U64`, `Char`). Excludes `Usize`/`Isize`
/// (target-width dependent), wide 128-bit scalars, and floats.
fn fixed_scalar_bits(s: Scalar) -> Option<(u32, bool)> {
    match s {
        Scalar::I8 => Some((8, true)),
        Scalar::I16 => Some((16, true)),
        Scalar::I32 => Some((32, true)),
        Scalar::I64 => Some((64, true)),
        Scalar::U8 => Some((8, false)),
        Scalar::U16 => Some((16, false)),
        Scalar::U32 => Some((32, false)),
        Scalar::U64 => Some((64, false)),
        Scalar::Char => Some((32, false)),
        _ => None,
    }
}

/// Whether `s` is a machine-word integer scalar where `0` and `1` are
/// target-independent identities (`I8..I64`, `U8..U64`, `Isize`, `Usize`).
fn is_word_int_scalar(s: Scalar) -> bool {
    matches!(
        s,
        Scalar::I8
            | Scalar::I16
            | Scalar::I32
            | Scalar::I64
            | Scalar::U8
            | Scalar::U16
            | Scalar::U32
            | Scalar::U64
            | Scalar::Isize
            | Scalar::Usize
    )
}

/// Truncate an `i128` result to its stored `i64` representation, matching
/// `crate::core::trunc_word` bit-for-bit.
fn trunc_fixed(v: i128, bits: u32, signed: bool) -> i64 {
    if bits >= 64 {
        v as i64
    } else {
        let m = (1i128 << bits) - 1;
        let t = v & m;
        if signed && (t & (1i128 << (bits - 1))) != 0 {
            (t | !m) as i64
        } else {
            t as i64
        }
    }
}

/// Interpret a stored `Core::Int(i64)` word at its fixed width and signedness.
fn fixed_val(word: i64, bits: u32, signed: bool) -> i128 {
    if signed {
        trunc_fixed(word as i128, bits, true) as i128
    } else {
        (word as u64 as i128) & ((1i128 << bits) - 1)
    }
}

fn parse_fixed_scalar_token(s: &str) -> Option<Scalar> {
    match s {
        "i8" => Some(Scalar::I8),
        "i16" => Some(Scalar::I16),
        "i32" => Some(Scalar::I32),
        "i64" => Some(Scalar::I64),
        "u8" => Some(Scalar::U8),
        "u16" => Some(Scalar::U16),
        "u32" => Some(Scalar::U32),
        "u64" => Some(Scalar::U64),
        _ => None,
    }
}

/// Map canonical pure total `Prim.Machine.<op>-<scalar>` globals to their
/// equivalent `PrimOp`. Trapping (`raw-sdiv`, `raw-srem`, `raw-udiv`,
/// `raw-urem`) and overflow-flag (`ov-*`) operations are deliberately excluded.
pub(crate) fn prim_machine_global_op(name: &str) -> Option<PrimOp> {
    let rest = name.strip_prefix("prim/machine.")?;
    if let Some((from_s, to_s)) = rest.split_once("-to-") {
        let (mode, clean_from) = if let Some(f) = from_s.strip_prefix("wrapping-") {
            (ConvMode::Wrapping, f)
        } else {
            (ConvMode::Total, from_s)
        };
        if let (Some(from), Some(to)) = (parse_fixed_scalar_token(clean_from), parse_fixed_scalar_token(to_s)) {
            if matches!(mode, ConvMode::Wrapping) || !from_s.contains('-') {
                return Some(PrimOp::Conv { from, to, mode });
            }
        }
    }
    let (op_name, ty_name) = rest.rsplit_once('-')?;
    let ty = parse_fixed_scalar_token(ty_name)?;
    match op_name {
        "wrapping-add" => Some(PrimOp::Arith { ty, op: ArithOp::Add, mode: ArithMode::Wrapping }),
        "wrapping-sub" => Some(PrimOp::Arith { ty, op: ArithOp::Sub, mode: ArithMode::Wrapping }),
        "wrapping-mul" => Some(PrimOp::Arith { ty, op: ArithOp::Mul, mode: ArithMode::Wrapping }),
        "wrapping-neg" => Some(PrimOp::Neg { ty, mode: ArithMode::Wrapping }),
        "bit-and" => Some(PrimOp::Bit { ty, op: BitOp::And }),
        "bit-or" => Some(PrimOp::Bit { ty, op: BitOp::Or }),
        "bit-xor" => Some(PrimOp::Bit { ty, op: BitOp::Xor }),
        "bit-not" => Some(PrimOp::BitNot { ty }),
        "wrapping-shl" => Some(PrimOp::Shift { ty, op: ShiftOp::Shl, checked: false }),
        "wrapping-shr" => Some(PrimOp::Shift { ty, op: ShiftOp::Shr, checked: false }),
        "rotate-left" => Some(PrimOp::Rotate { ty, right: false }),
        "rotate-right" => Some(PrimOp::Rotate { ty, right: true }),
        "count-ones" => Some(PrimOp::BitScan { ty, op: BitScanOp::CountOnes }),
        "leading-zeros" => Some(PrimOp::BitScan { ty, op: BitScanOp::LeadingZeros }),
        "trailing-zeros" => Some(PrimOp::BitScan { ty, op: BitScanOp::TrailingZeros }),
        "reverse-bits" => Some(PrimOp::BitScan { ty, op: BitScanOp::ReverseBits }),
        "swap-bytes" => Some(PrimOp::BitScan { ty, op: BitScanOp::SwapBytes }),
        "eq" => Some(PrimOp::Cmp { ty, op: CmpOp::Eq }),
        "ne" => Some(PrimOp::Cmp { ty, op: CmpOp::Ne }),
        "lt" => Some(PrimOp::Cmp { ty, op: CmpOp::Lt }),
        "le" => Some(PrimOp::Cmp { ty, op: CmpOp::Le }),
        "gt" => Some(PrimOp::Cmp { ty, op: CmpOp::Gt }),
        "ge" => Some(PrimOp::Cmp { ty, op: CmpOp::Ge }),
        _ => None,
    }
}

/// Map `Prim.Machine` div/rem/rotate globals to their equivalent `PrimOp` for
/// abstract-domain evaluation only. Trapping `raw-*div`/`raw-*rem` stay excluded
/// from `prim_machine_global_op` so division by zero is never speculatively folded.
fn prim_machine_divrem_rot_op(name: &str) -> Option<PrimOp> {
    let rest = name.strip_prefix("prim/machine.")?;
    let (op_name, ty_name) = rest.rsplit_once('-')?;
    let ty = parse_fixed_scalar_token(ty_name)?;
    match op_name {
        "raw-div" | "raw-sdiv" => Some(PrimOp::Div { ty }),
        "raw-rem" | "raw-srem" => Some(PrimOp::Rem { ty }),
        "rotate-left" => Some(PrimOp::Rotate { ty, right: false }),
        "rotate-right" => Some(PrimOp::Rotate { ty, right: true }),
        _ => None,
    }
}

/// Resolve an application head to a `PrimOp`, covering both direct `Core::Prim`
/// nodes and global references to kernel primops / pure `Prim.Machine` units.
fn resolve_prim_op(head: &Core, tables: &Tables) -> Option<PrimOp> {
    match head {
        Core::Prim(op) => Some(*op),
        Core::Global(id, _) => tables
            .prims
            .get(id.as_str())
            .copied()
            .or_else(|| prim_machine_global_op(&id.symbol()))
            .or_else(|| PrimOp::from_symbol(&id.symbol())),
        _ => None,
    }
}

/// Whether `e` is an atomic value safe to duplicate at zero runtime cost.
fn is_cheap_aegraph_atom(e: &Core) -> bool {
    matches!(e, Core::Var(_) | Core::Int(_) | Core::Bool(_) | Core::Unit)
}

/// Expected arity when `op` is a fixed-width (`I8..U64`) pure machine primitive
/// whose saturated `Core::Global("prim/machine.*")` call can be canonicalized
/// directly to an inline `Core::Prim(op)` worker instead of calling `base.o`.
fn fixed_prim_machine_canonical_arity(op: PrimOp) -> Option<usize> {
    match op {
        PrimOp::Arith { ty, mode: ArithMode::Wrapping, .. }
        | PrimOp::Bit { ty, .. }
        | PrimOp::Shift { ty, checked: false, .. }
        | PrimOp::Rotate { ty, .. }
        | PrimOp::Cmp { ty, .. }
            if fixed_scalar_bits(ty).is_some() =>
        {
            Some(2)
        }
        PrimOp::Neg { ty, mode: ArithMode::Wrapping } | PrimOp::BitNot { ty }
            if fixed_scalar_bits(ty).is_some() =>
        {
            Some(1)
        }
        PrimOp::BitScan { ty, op: bop }
            if fixed_scalar_bits(ty).is_some_and(|(bits, _)| {
                !matches!(bop, BitScanOp::SwapBytes) || bits >= 16
            }) =>
        {
            Some(1)
        }
        PrimOp::Conv {
            from,
            to,
            mode: ConvMode::Total | ConvMode::Wrapping,
        } if fixed_scalar_bits(from).is_some() && fixed_scalar_bits(to).is_some() => Some(1),
        _ => None,
    }
}

/// Whether `e` is a bounded-depth (depth <= `max_depth`) pure total scalar/boolean
/// primitive tree suitable for aegraph `pure_exprs` tracking across `let`-bindings.
fn is_pure_aegraph_app_depth(e: &Core, tables: &Tables, max_depth: u8) -> bool {
    if max_depth == 0 {
        return false;
    }
    let Core::App(head, args) = e else { return false };
    let Some(op) = resolve_prim_op(head, tables) else { return false };
    let pure_scalar = matches!(
        op,
        PrimOp::NotBool
            | PrimOp::AndBool
            | PrimOp::OrBool
            | PrimOp::EqBool
            | PrimOp::NeBool
            | PrimOp::Arith { mode: ArithMode::Wrapping, .. }
            | PrimOp::Neg { mode: ArithMode::Wrapping, .. }
            | PrimOp::Bit { .. }
            | PrimOp::BitNot { .. }
            | PrimOp::Rotate { .. }
            | PrimOp::Shift { checked: false, .. }
            | PrimOp::Conv {
                mode: ConvMode::Total | ConvMode::Wrapping,
                ..
            }
    ) && match op {
        PrimOp::Conv { from, to, .. } => {
            fixed_scalar_bits(from).is_some() && fixed_scalar_bits(to).is_some()
        }
        _ => true,
    };
    pure_scalar
        && args.iter().all(|a| {
            is_cheap_aegraph_atom(a)
                || (max_depth > 1 && is_pure_aegraph_app_depth(a, tables, max_depth - 1))
        })
}

fn is_pure_aegraph_app(e: &Core, tables: &Tables) -> bool {
    is_pure_aegraph_app_depth(e, tables, 3)
}

/// Inspect a pure primitive application directly or through one level of
/// `Scope::pure_exprs` (ANF `let`-bound intermediate).
fn unwrap_pure_prim_app<'a>(
    e: &'a Core,
    scope: &'a Scope,
    tables: &Tables,
) -> Option<(PrimOp, &'a [Core])> {
    let resolved = scope.resolve_pure_expr(e);
    let Core::App(head, args) = resolved else { return None };
    let op = resolve_prim_op(head, tables)?;
    Some((op, args.as_slice()))
}

/// Decompose a bitwise `And`/`Or`/`Xor` application (including through `let`s)
/// where one operand is a `Core::Int(c)` literal, returning `(other_expr, c)`.
fn split_bit_const<'a>(
    e: &'a Core,
    scope: &'a Scope,
    tables: &Tables,
    expected_ty: Scalar,
    expected_op: BitOp,
) -> Option<(&'a Core, i64)> {
    let (PrimOp::Bit { ty, op }, args) = unwrap_pure_prim_app(e, scope, tables)? else {
        return None;
    };
    if ty != expected_ty || op != expected_op || args.len() != 2 {
        return None;
    }
    match (&args[0], &args[1]) {
        (x, Core::Int(c)) => Some((x, *c)),
        (Core::Int(c), x) => Some((x, *c)),
        _ => None,
    }
}

/// Decompose a wrapping `Add`/`Sub` application (including through `let`s)
/// where one operand is a `Core::Int(c)` literal, returning `(other_expr, signed_delta)`.
fn split_wrapping_add_const<'a>(
    e: &'a Core,
    scope: &'a Scope,
    tables: &Tables,
    expected_ty: Scalar,
    bits: u32,
    signed: bool,
) -> Option<(&'a Core, i128)> {
    let (PrimOp::Arith { ty, op, mode: ArithMode::Wrapping }, args) =
        unwrap_pure_prim_app(e, scope, tables)?
    else {
        return None;
    };
    if ty != expected_ty || args.len() != 2 {
        return None;
    }
    match (op, args) {
        (ArithOp::Add, [x, Core::Int(c)]) | (ArithOp::Add, [Core::Int(c), x]) => {
            Some((x, fixed_val(*c, bits, signed)))
        }
        (ArithOp::Sub, [x, Core::Int(c)]) => {
            Some((x, fixed_val(*c, bits, signed).wrapping_neg()))
        }
        _ => None,
    }
}

/// Decompose a wrapping `Mul` application (including through `let`s) where
/// one operand is a `Core::Int(c)` literal, returning `(other_expr, val)`.
fn split_wrapping_mul_const<'a>(
    e: &'a Core,
    scope: &'a Scope,
    tables: &Tables,
    expected_ty: Scalar,
    bits: u32,
    signed: bool,
) -> Option<(&'a Core, i128)> {
    let (PrimOp::Arith { ty, op: ArithOp::Mul, mode: ArithMode::Wrapping }, args) =
        unwrap_pure_prim_app(e, scope, tables)?
    else {
        return None;
    };
    if ty != expected_ty || args.len() != 2 {
        return None;
    }
    match args {
        [x, Core::Int(c)] | [Core::Int(c), x] => Some((x, fixed_val(*c, bits, signed))),
        _ => None,
    }
}

/// Decompose an unchecked shift `(x << c)` or `(x >> c)` (including through `let`s).
fn split_shift_const<'a>(
    e: &'a Core,
    scope: &'a Scope,
    tables: &Tables,
    expected_ty: Scalar,
    expected_op: ShiftOp,
) -> Option<(&'a Core, i64)> {
    let (PrimOp::Shift { ty, op, checked: false }, args) =
        unwrap_pure_prim_app(e, scope, tables)?
    else {
        return None;
    };
    if ty != expected_ty || op != expected_op || args.len() != 2 {
        return None;
    }
    match args {
        [x, Core::Int(c)] => Some((x, *c)),
        _ => None,
    }
}

/// Decompose a `Rotate` application `(rotate(x, c))` (including through `let`s).
fn split_rotate_const<'a>(
    e: &'a Core,
    scope: &'a Scope,
    tables: &Tables,
    expected_ty: Scalar,
    expected_right: bool,
) -> Option<(&'a Core, i64)> {
    let (PrimOp::Rotate { ty, right }, args) = unwrap_pure_prim_app(e, scope, tables)? else {
        return None;
    };
    if ty != expected_ty || right != expected_right || args.len() != 2 {
        return None;
    }
    match args {
        [x, Core::Int(c)] => Some((x, *c)),
        _ => None,
    }
}

/// Sound constant folding and algebraic identities on pure machine-word
/// `Core::Prim` (and `Prim.Machine.*`) applications, plus dead-branch
/// elimination on literal `Core::If`.
///
/// Trapping and checked operations (`ArithMode::Checked`, `Div`, `Rem`,
/// `CheckedDiv`, `CheckedRem`, `Shift { checked: true }`) are NEVER folded.
/// Absorbing/self-canceling rewrites (`mul(x, 0) -> 0`, `and(x, 0) -> 0`,
/// `sub(x, x) -> 0`, `xor(x, x) -> 0`, `and(x, x) -> x`, `or(x, x) -> x`,
/// `cmp(x, x)`) require `speculatable(x, tables)` so no effect or trap in `x`
/// can ever be dropped.
#[crate::grows_stack]
fn expr_mentions_any(e: &Core, ids: &[LocalId]) -> bool {
    if ids.is_empty() {
        return false;
    }
    match e {
        Core::Var(l) => ids.contains(l),
        Core::App(head, args) => {
            expr_mentions_any(head, ids) || args.iter().any(|a| expr_mentions_any(a, ids))
        }
        // The cell a write names is a use of it, though it is no child.
        Core::RefSet(l, v, _) | Core::BoxInit(l, v, _) | Core::LazyInit(l, v) => {
            ids.contains(l) || expr_mentions_any(v, ids)
        }
        _ => child_slots_imm(e).into_iter().any(|c| expr_mentions_any(c, ids)),
    }
}

fn pat_unused_in_body(pat: &CPat, body: &Core) -> bool {
    match pat {
        CPat::Wild => true,
        CPat::Var(v, _) => !expr_mentions_any(body, &[*v]),
        CPat::Con { fields, .. } => !expr_mentions_any(body, fields),
    }
}

fn simplify_prim(e: &mut Core, scope: &Scope, tables: &Tables) -> bool {
    if let Core::Case { scrut, alts } = &*e {
        if !alts.is_empty()
            && droppable(scrut, tables)
            && !carries_quote(&alts[0].body)
            && alts.iter().all(|a| pat_unused_in_body(&a.pat, &a.body))
            && alts[1..].iter().all(|a| alpha_eq(&a.body, &alts[0].body))
        {
            let taken = (*alts[0].body).clone();
            *e = taken;
            return true;
        }
        return false;
    }
    if let Core::If(cond, then_b, else_b) = &*e {
        if let Core::Bool(b) = &**cond {
            if !carries_quote(&then_b.body) && !carries_quote(&else_b.body) {
                let taken = if *b { (*then_b.body).clone() } else { (*else_b.body).clone() };
                *e = taken;
                return true;
            }
        }
        if alpha_eq(&then_b.body, &else_b.body)
            && droppable(cond, tables)
            && !carries_quote(&then_b.body)
        {
            let taken = (*then_b.body).clone();
            *e = taken;
            return true;
        }
        if let Core::App(head, args) = &**cond {
            if matches!(resolve_prim_op(head, tables), Some(PrimOp::NotBool)) && args.len() == 1 {
                let new_cond = Box::new(args[0].clone());
                let new_then = else_b.clone();
                let new_else = then_b.clone();
                *e = Core::If(new_cond, new_then, new_else);
                return true;
            }
        }
        if matches!(&*then_b.body, Core::Bool(true)) && matches!(&*else_b.body, Core::Bool(false)) {
            let new_cond = (*cond).clone();
            *e = *new_cond;
            return true;
        }
        if matches!(&*then_b.body, Core::Bool(false))
            && matches!(&*else_b.body, Core::Bool(true))
            && droppable(cond, tables)
        {
            let new_cond = (*cond).clone();
            *e = Core::App(Box::new(Core::Prim(PrimOp::NotBool)), vec![*new_cond]);
            return true;
        }
        return false;
    }
    let Core::App(head, args) = &*e else { return false };
    let Some(op) = resolve_prim_op(head, tables) else { return false };

    let replacement: Option<Core> = match (op, args.as_slice()) {
        // --- Boolean constant folding & identities ---
        (PrimOp::NotBool, [Core::Bool(b)]) => Some(Core::Bool(!*b)),
        (PrimOp::NotBool, [x]) => match unwrap_pure_prim_app(x, scope, tables) {
            Some((PrimOp::NotBool, [inner])) => Some(inner.clone()),
            Some((PrimOp::EqBool, [a, b])) => Some(Core::App(Box::new(Core::Prim(PrimOp::NeBool)), vec![a.clone(), b.clone()])),
            Some((PrimOp::NeBool, [a, b])) => Some(Core::App(Box::new(Core::Prim(PrimOp::EqBool)), vec![a.clone(), b.clone()])),
            Some((PrimOp::Cmp { ty, op: cop }, [a, b])) if is_word_int_scalar(ty) => Some(Core::App(
                Box::new(Core::Prim(PrimOp::Cmp { ty, op: invert_cmp(cop) })),
                vec![a.clone(), b.clone()],
            )),
            _ => None,
        },
        (PrimOp::AndBool, [Core::Bool(a), Core::Bool(b)]) => Some(Core::Bool(*a && *b)),
        (PrimOp::AndBool, [x, Core::Bool(true)]) | (PrimOp::AndBool, [Core::Bool(true), x]) => {
            Some(x.clone())
        }
        (PrimOp::AndBool, [x, Core::Bool(false)]) | (PrimOp::AndBool, [Core::Bool(false), x])
            if droppable(x, tables) =>
        {
            Some(Core::Bool(false))
        }
        (PrimOp::AndBool, [x, y]) if alpha_eq(x, y) && droppable(x, tables) => Some(x.clone()),
        (PrimOp::OrBool, [Core::Bool(a), Core::Bool(b)]) => Some(Core::Bool(*a || *b)),
        (PrimOp::OrBool, [x, Core::Bool(false)]) | (PrimOp::OrBool, [Core::Bool(false), x]) => {
            Some(x.clone())
        }
        (PrimOp::OrBool, [x, Core::Bool(true)]) | (PrimOp::OrBool, [Core::Bool(true), x])
            if droppable(x, tables) =>
        {
            Some(Core::Bool(true))
        }
        (PrimOp::OrBool, [x, y]) if alpha_eq(x, y) && droppable(x, tables) => Some(x.clone()),
        (PrimOp::EqBool, [Core::Bool(a), Core::Bool(b)]) => Some(Core::Bool(*a == *b)),
        (PrimOp::EqBool, [x, Core::Bool(true)]) | (PrimOp::EqBool, [Core::Bool(true), x]) => {
            Some(x.clone())
        }
        (PrimOp::EqBool, [x, Core::Bool(false)]) | (PrimOp::EqBool, [Core::Bool(false), x]) => {
            Some(Core::App(Box::new(Core::Prim(PrimOp::NotBool)), vec![x.clone()]))
        }
        (PrimOp::EqBool, [x, y]) if alpha_eq(x, y) && droppable(x, tables) => {
            Some(Core::Bool(true))
        }
        (PrimOp::NeBool, [Core::Bool(a), Core::Bool(b)]) => Some(Core::Bool(*a != *b)),
        (PrimOp::NeBool, [x, Core::Bool(false)]) | (PrimOp::NeBool, [Core::Bool(false), x]) => {
            Some(x.clone())
        }
        (PrimOp::NeBool, [x, Core::Bool(true)]) | (PrimOp::NeBool, [Core::Bool(true), x]) => {
            Some(Core::App(Box::new(Core::Prim(PrimOp::NotBool)), vec![x.clone()]))
        }
        (PrimOp::NeBool, [x, y]) if alpha_eq(x, y) && droppable(x, tables) => {
            Some(Core::Bool(false))
        }

        // --- Wrapping arithmetic: constant folding, identities, absorbing 0 ---
        (
            PrimOp::Arith { ty, op: aop, mode: ArithMode::Wrapping },
            [Core::Int(a), Core::Int(b)],
        ) if fixed_scalar_bits(ty).is_some() => {
            let (bits, signed) = fixed_scalar_bits(ty).unwrap();
            let (x, y) = (fixed_val(*a, bits, signed), fixed_val(*b, bits, signed));
            let raw = match aop {
                ArithOp::Add => x.wrapping_add(y),
                ArithOp::Sub => x.wrapping_sub(y),
                ArithOp::Mul => x.wrapping_mul(y),
            };
            Some(Core::Int(trunc_fixed(raw, bits, signed)))
        }
        (
            PrimOp::Arith { ty, op: ArithOp::Add, mode: ArithMode::Wrapping },
            [x, Core::Int(0)],
        )
        | (
            PrimOp::Arith { ty, op: ArithOp::Add, mode: ArithMode::Wrapping },
            [Core::Int(0), x],
        ) if is_word_int_scalar(ty) => Some(x.clone()),
        (
            PrimOp::Arith { ty, op: ArithOp::Sub, mode: ArithMode::Wrapping },
            [x, Core::Int(0)],
        ) if is_word_int_scalar(ty) => Some(x.clone()),
        (PrimOp::Arith { ty, op: ArithOp::Sub, mode: ArithMode::Wrapping }, [x, y])
            if is_word_int_scalar(ty) && alpha_eq(x, y) && speculatable(x, tables) =>
        {
            Some(Core::Int(0))
        }
        (
            PrimOp::Arith { ty, op: ArithOp::Mul, mode: ArithMode::Wrapping },
            [x, Core::Int(1)],
        )
        | (
            PrimOp::Arith { ty, op: ArithOp::Mul, mode: ArithMode::Wrapping },
            [Core::Int(1), x],
        ) if is_word_int_scalar(ty) => Some(x.clone()),
        (
            PrimOp::Arith { ty, op: ArithOp::Mul, mode: ArithMode::Wrapping },
            [x, Core::Int(0)],
        )
        | (
            PrimOp::Arith { ty, op: ArithOp::Mul, mode: ArithMode::Wrapping },
            [Core::Int(0), x],
        ) if is_word_int_scalar(ty) && speculatable(x, tables) => Some(Core::Int(0)),
        (
            PrimOp::Arith { ty, op: ArithOp::Mul, mode: ArithMode::Wrapping },
            [x, Core::Int(c)],
        )
        | (
            PrimOp::Arith { ty, op: ArithOp::Mul, mode: ArithMode::Wrapping },
            [Core::Int(c), x],
        ) if fixed_scalar_bits(ty).is_some_and(|(bits, signed)| {
            let wmask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
            let cu = (fixed_val(*c, bits, signed) as u64) & wmask;
            bits <= 64 && cu > 1 && cu.is_power_of_two()
        }) => {
            let (bits, signed) = fixed_scalar_bits(ty).unwrap();
            let wmask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
            let cu = (fixed_val(*c, bits, signed) as u64) & wmask;
            let shift = cu.trailing_zeros() as i64;
            Some(Core::App(
                Box::new(Core::Prim(PrimOp::Shift { ty, op: ShiftOp::Shl, checked: false })),
                vec![x.clone(), Core::Int(shift)],
            ))
        }
        (
            PrimOp::Arith { ty, op: ArithOp::Mul, mode: ArithMode::Wrapping },
            [inner, Core::Int(c2)],
        )
        | (
            PrimOp::Arith { ty, op: ArithOp::Mul, mode: ArithMode::Wrapping },
            [Core::Int(c2), inner],
        ) if fixed_scalar_bits(ty).is_some() => {
            let (bits, signed) = fixed_scalar_bits(ty).unwrap();
            split_wrapping_mul_const(inner, scope, tables, ty, bits, signed).map(|(x, c1)| {
                let combined = trunc_fixed(c1.wrapping_mul(fixed_val(*c2, bits, signed)), bits, signed);
                if combined == 0 && droppable(x, tables) {
                    Core::Int(0)
                } else if combined == 1 {
                    x.clone()
                } else {
                    Core::App(head.clone(), vec![x.clone(), Core::Int(combined)])
                }
            })
        }
        // Wrapping add/sub constant reassociation, `~x + 1 -> -x`,
        // `(x + c1) + c2 -> x + (c1 + c2)`, `(x - c1) + c2 -> x + (c2 - c1)`.
        (
            PrimOp::Arith { ty, op: ArithOp::Add, mode: ArithMode::Wrapping },
            [inner, Core::Int(c2)],
        )
        | (
            PrimOp::Arith { ty, op: ArithOp::Add, mode: ArithMode::Wrapping },
            [Core::Int(c2), inner],
        ) if fixed_scalar_bits(ty).is_some() => {
            let (bits, signed) = fixed_scalar_bits(ty).unwrap();
            let c2_val = fixed_val(*c2, bits, signed);
            if let Some((PrimOp::BitNot { ty: ity }, [not_inner])) =
                (c2_val == 1).then(|| unwrap_pure_prim_app(inner, scope, tables)).flatten()
            {
                if ity == ty {
                    return {
                        *e = Core::App(
                            Box::new(Core::Prim(PrimOp::Neg { ty, mode: ArithMode::Wrapping })),
                            vec![not_inner.clone()],
                        );
                        true
                    };
                }
            }
            split_wrapping_add_const(inner, scope, tables, ty, bits, signed).map(|(x, c1)| {
                let combined = trunc_fixed(c1.wrapping_add(c2_val), bits, signed);
                if combined == 0 {
                    x.clone()
                } else {
                    Core::App(
                        Box::new(Core::Prim(PrimOp::Arith {
                            ty,
                            op: ArithOp::Add,
                            mode: ArithMode::Wrapping,
                        })),
                        vec![x.clone(), Core::Int(combined)],
                    )
                }
            })
        }
        // `(x | m) - m -> x & ~m` and `(x + c1) - c2 -> x + (c1 - c2)`.
        (
            PrimOp::Arith { ty, op: ArithOp::Sub, mode: ArithMode::Wrapping },
            [inner, Core::Int(c2)],
        ) if fixed_scalar_bits(ty).is_some() => {
            let (bits, signed) = fixed_scalar_bits(ty).unwrap();
            let wmask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
            let c2_u = (*c2 as u64) & wmask;
            if let Some((x, _)) = split_bit_const(inner, scope, tables, ty, BitOp::Or)
                .filter(|(_, m1)| ((*m1 as u64) & wmask) == c2_u)
            {
                let inv_m = (!c2_u) & wmask;
                if inv_m == 0 && droppable(x, tables) {
                    Some(Core::Int(0))
                } else {
                    Some(Core::App(
                        Box::new(Core::Prim(PrimOp::Bit { ty, op: BitOp::And })),
                        vec![x.clone(), Core::Int(trunc_fixed(inv_m as i128, bits, signed))],
                    ))
                }
            } else {
                split_wrapping_add_const(inner, scope, tables, ty, bits, signed).map(|(x, c1)| {
                    let combined = trunc_fixed(c1.wrapping_sub(fixed_val(*c2, bits, signed)), bits, signed);
                    if combined == 0 {
                        x.clone()
                    } else {
                        Core::App(
                            Box::new(Core::Prim(PrimOp::Arith {
                                ty,
                                op: ArithOp::Add,
                                mode: ArithMode::Wrapping,
                            })),
                            vec![x.clone(), Core::Int(combined)],
                        )
                    }
                })
            }
        }
        // Wrapping additive cancellation & mask subtraction (`x - (x & m) -> x & ~m`,
        // `(x + y) - y -> x`, `(y + x) - y -> x`).
        (
            PrimOp::Arith { ty, op: ArithOp::Sub, mode: ArithMode::Wrapping },
            [lhs, y],
        ) if is_word_int_scalar(ty) && droppable(y, tables) => {
            if let Some(((bits, signed), (x, m))) = fixed_scalar_bits(ty)
                .zip(split_bit_const(y, scope, tables, ty, BitOp::And))
                .filter(|(_, (x, _))| alpha_eq(lhs, x) && droppable(lhs, tables))
            {
                let _ = x;
                let wmask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
                let inv_m = (!(m as u64)) & wmask;
                if inv_m == 0 {
                    Some(Core::Int(0))
                } else {
                    Some(Core::App(
                        Box::new(Core::Prim(PrimOp::Bit { ty, op: BitOp::And })),
                        vec![lhs.clone(), Core::Int(trunc_fixed(inv_m as i128, bits, signed))],
                    ))
                }
            } else if let Some((PrimOp::Arith { ty: ity, op: ArithOp::Add, mode: ArithMode::Wrapping }, inner_a)) =
                unwrap_pure_prim_app(lhs, scope, tables)
            {
                if ity == ty && inner_a.len() == 2 {
                    if alpha_eq(&inner_a[1], y) {
                        Some(inner_a[0].clone())
                    } else if alpha_eq(&inner_a[0], y) {
                        Some(inner_a[1].clone())
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            }
        }
        (
            PrimOp::Arith { ty, op: ArithOp::Add, mode: ArithMode::Wrapping },
            [lhs, y],
        ) if is_word_int_scalar(ty) => {
            if fixed_scalar_bits(ty).is_some() && alpha_eq(lhs, y) && is_cheap_aegraph_atom(lhs) {
                return {
                    *e = Core::App(
                        Box::new(Core::Prim(PrimOp::Shift { ty, op: ShiftOp::Shl, checked: false })),
                        vec![lhs.clone(), Core::Int(1)],
                    );
                    true
                };
            }
            fn unwrap_neg<'a>(
                expr: &'a Core,
                scope: &'a Scope,
                tables: &Tables,
                ty: Scalar,
            ) -> Option<&'a Core> {
                match unwrap_pure_prim_app(expr, scope, tables) {
                    Some((PrimOp::Neg { ty: ity, mode: ArithMode::Wrapping }, [inner]))
                        if ity == ty =>
                    {
                        Some(inner)
                    }
                    _ => None,
                }
            }
            // `x + (-x) -> 0` and `(-x) + x -> 0`.
            if (unwrap_neg(y, scope, tables, ty).is_some_and(|nx| alpha_eq(lhs, nx))
                && droppable(lhs, tables))
                || (unwrap_neg(lhs, scope, tables, ty).is_some_and(|nx| alpha_eq(y, nx))
                    && droppable(y, tables))
            {
                return {
                    *e = Core::Int(0);
                    true
                };
            }
            // `(-x) + (x + z) -> z`, `(-x) + (z + x) -> z`, `(x + (-z)) + z -> x`, `((-z) + x) + z -> x`
            // (and commuted forms).
            let cancel_neg_add = |neg_or_plain: &Core, add_side: &Core| -> Option<Core> {
                let (PrimOp::Arith { ty: ity, op: ArithOp::Add, mode: ArithMode::Wrapping }, inner_a) =
                    unwrap_pure_prim_app(add_side, scope, tables)?
                else {
                    return None;
                };
                if ity != ty || inner_a.len() != 2 {
                    return None;
                }
                if let Some(nx) = unwrap_neg(neg_or_plain, scope, tables, ty) {
                    if droppable(nx, tables) {
                        if alpha_eq(nx, &inner_a[0]) {
                            return Some(inner_a[1].clone());
                        }
                        if alpha_eq(nx, &inner_a[1]) {
                            return Some(inner_a[0].clone());
                        }
                    }
                }
                if droppable(neg_or_plain, tables) {
                    if unwrap_neg(&inner_a[0], scope, tables, ty)
                        .is_some_and(|nz| alpha_eq(nz, neg_or_plain))
                    {
                        return Some(inner_a[1].clone());
                    }
                    if unwrap_neg(&inner_a[1], scope, tables, ty)
                        .is_some_and(|nz| alpha_eq(nz, neg_or_plain))
                    {
                        return Some(inner_a[0].clone());
                    }
                }
                None
            };
            let cancel_sub = |sub_expr: &Core, add_other: &Core| -> Option<Core> {
                if !droppable(add_other, tables) {
                    return None;
                }
                let (PrimOp::Arith { ty: ity, op: ArithOp::Sub, mode: ArithMode::Wrapping }, inner_a) =
                    unwrap_pure_prim_app(sub_expr, scope, tables)?
                else {
                    return None;
                };
                if ity == ty && inner_a.len() == 2 && alpha_eq(&inner_a[1], add_other) {
                    Some(inner_a[0].clone())
                } else {
                    None
                }
            };
            cancel_neg_add(lhs, y)
                .or_else(|| cancel_neg_add(y, lhs))
                .or_else(|| cancel_sub(lhs, y))
                .or_else(|| cancel_sub(y, lhs))
                .or_else(|| {
                // Disjoint-mask addition (`(x & m1) + (x & m2) -> x & (m1 | m2)` when `m1 & m2 == 0`).
                let (bits, signed) = fixed_scalar_bits(ty)?;
                let wmask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
                let (x1, m1) = split_bit_const(lhs, scope, tables, ty, BitOp::And)?;
                let (x2, m2) = split_bit_const(y, scope, tables, ty, BitOp::And)?;
                let m1_u = (m1 as u64) & wmask;
                let m2_u = (m2 as u64) & wmask;
                if (m1_u & m2_u) == 0 && alpha_eq(x1, x2) && droppable(x1, tables) {
                    let comb = (m1_u | m2_u) & wmask;
                    if comb == wmask {
                        Some(x1.clone())
                    } else {
                        Some(Core::App(
                            Box::new(Core::Prim(PrimOp::Bit { ty, op: BitOp::And })),
                            vec![x1.clone(), Core::Int(trunc_fixed(comb as i128, bits, signed))],
                        ))
                    }
                } else {
                    None
                }
            })
        }

        // --- Wrapping unary negation, involution, and `-(~x) -> x + 1` ---
        (PrimOp::Neg { ty, mode: ArithMode::Wrapping }, [Core::Int(a)])
            if fixed_scalar_bits(ty).is_some() =>
        {
            let (bits, signed) = fixed_scalar_bits(ty).unwrap();
            let raw = -fixed_val(*a, bits, signed);
            Some(Core::Int(trunc_fixed(raw, bits, signed)))
        }
        (PrimOp::Neg { ty, mode: ArithMode::Wrapping }, [x]) if is_word_int_scalar(ty) => {
            match unwrap_pure_prim_app(x, scope, tables) {
                Some((PrimOp::Neg { ty: ity, mode: ArithMode::Wrapping }, [inner])) if ity == ty => {
                    Some(inner.clone())
                }
                Some((PrimOp::BitNot { ty: ity }, [inner]))
                    if ity == ty && fixed_scalar_bits(ty).is_some() =>
                {
                    Some(Core::App(
                        Box::new(Core::Prim(PrimOp::Arith {
                            ty,
                            op: ArithOp::Add,
                            mode: ArithMode::Wrapping,
                        })),
                        vec![inner.clone(), Core::Int(1)],
                    ))
                }
                _ => None,
            }
        }

        // --- Bitwise ops: constant folding, identities, absorbing 0, mask combining ---
        (PrimOp::Bit { ty, op: bop }, [Core::Int(a), Core::Int(b)])
            if fixed_scalar_bits(ty).is_some() =>
        {
            let (bits, signed) = fixed_scalar_bits(ty).unwrap();
            let raw = match bop {
                BitOp::And => *a & *b,
                BitOp::Or => *a | *b,
                BitOp::Xor => *a ^ *b,
            };
            Some(Core::Int(trunc_fixed(raw as i128, bits, signed)))
        }
        (PrimOp::BitNot { ty }, [Core::Int(a)]) if fixed_scalar_bits(ty).is_some() => {
            let (bits, signed) = fixed_scalar_bits(ty).unwrap();
            Some(Core::Int(trunc_fixed(!(*a as i128), bits, signed)))
        }
        (PrimOp::BitNot { ty }, [x]) if is_word_int_scalar(ty) => {
            match unwrap_pure_prim_app(x, scope, tables) {
                Some((PrimOp::BitNot { ty: ity }, [inner])) if ity == ty => Some(inner.clone()),
                Some((PrimOp::Neg { ty: ity, mode: ArithMode::Wrapping }, [inner]))
                    if ity == ty && fixed_scalar_bits(ty).is_some() =>
                {
                    let (bits, signed) = fixed_scalar_bits(ty).unwrap();
                    Some(Core::App(
                        Box::new(Core::Prim(PrimOp::Arith {
                            ty,
                            op: ArithOp::Add,
                            mode: ArithMode::Wrapping,
                        })),
                        vec![inner.clone(), Core::Int(trunc_fixed(-1, bits, signed))],
                    ))
                }
                _ => None,
            }
        }
        (PrimOp::Bit { ty, op: BitOp::And }, [x, Core::Int(0)])
        | (PrimOp::Bit { ty, op: BitOp::And }, [Core::Int(0), x])
            if is_word_int_scalar(ty) && droppable(x, tables) =>
        {
            Some(Core::Int(0))
        }
        (PrimOp::Bit { ty, op: BitOp::And }, [x, Core::Int(c)])
        | (PrimOp::Bit { ty, op: BitOp::And }, [Core::Int(c), x])
            if fixed_scalar_bits(ty).is_some_and(|(bits, signed)| *c == trunc_fixed(-1, bits, signed)) =>
        {
            Some(x.clone())
        }
        (PrimOp::Bit { ty, op: BitOp::And }, [x, y])
            if is_word_int_scalar(ty) && alpha_eq(x, y) && speculatable(x, tables) =>
        {
            Some(x.clone())
        }
        (PrimOp::Bit { ty, op: BitOp::And }, [inner, Core::Int(c2)])
        | (PrimOp::Bit { ty, op: BitOp::And }, [Core::Int(c2), inner])
            if fixed_scalar_bits(ty).is_some() =>
        {
            if let Some((x, c1)) = split_bit_const(inner, scope, tables, ty, BitOp::And) {
                let (bits, signed) = fixed_scalar_bits(ty).unwrap();
                let combined = trunc_fixed((c1 & *c2) as i128, bits, signed);
                if combined == 0 && droppable(x, tables) {
                    Some(Core::Int(0))
                } else {
                    Some(Core::App(
                        head.clone(),
                        vec![x.clone(), Core::Int(combined)],
                    ))
                }
            } else {
                None
            }
        }
        (PrimOp::Bit { ty, op: BitOp::And }, [lhs, rhs]) if fixed_scalar_bits(ty).is_some() => {
            let (bits, signed) = fixed_scalar_bits(ty).unwrap();
            let wmask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
            // Complement (`x & ~x -> 0`) and absorption (`x & (x | y) -> x`).
            let is_comp = |a: &Core, b: &Core| -> bool {
                droppable(a, tables)
                    && matches!(unwrap_pure_prim_app(b, scope, tables), Some((PrimOp::BitNot { ty: ity }, [inner])) if ity == ty && alpha_eq(a, inner))
            };
            let is_absorb = |a: &Core, b: &Core| -> bool {
                if !droppable(a, tables) {
                    return false;
                }
                match unwrap_pure_prim_app(b, scope, tables) {
                    Some((PrimOp::Bit { ty: ity, op: BitOp::Or }, [u, v])) if ity == ty => {
                        (alpha_eq(a, u) && droppable(v, tables)) || (alpha_eq(a, v) && droppable(u, tables))
                    }
                    _ => false,
                }
            };
            if is_comp(lhs, rhs) || is_comp(rhs, lhs) {
                Some(Core::Int(0))
            } else if is_absorb(lhs, rhs) {
                Some(lhs.clone())
            } else if is_absorb(rhs, lhs) {
                Some(rhs.clone())
            } else if let (Some((x1, m1)), Some((x2, m2))) = (
                split_bit_const(lhs, scope, tables, ty, BitOp::Or),
                split_bit_const(rhs, scope, tables, ty, BitOp::Or),
            ) {
                if alpha_eq(x1, x2) && droppable(x1, tables) {
                    let combined = ((m1 as u64) & (m2 as u64)) & wmask;
                    if combined == 0 {
                        Some(x1.clone())
                    } else {
                        let mc = trunc_fixed(combined as i128, bits, signed);
                        Some(Core::App(
                            Box::new(Core::Prim(PrimOp::Bit { ty, op: BitOp::Or })),
                            vec![x1.clone(), Core::Int(mc)],
                        ))
                    }
                } else {
                    None
                }
            } else {
                match (
                    unwrap_pure_prim_app(lhs, scope, tables),
                    unwrap_pure_prim_app(rhs, scope, tables),
                ) {
                    (
                        Some((PrimOp::BitNot { ty: t1 }, [na])),
                        Some((PrimOp::BitNot { ty: t2 }, [nb])),
                    ) if t1 == ty
                        && t2 == ty
                        && is_cheap_aegraph_atom(na)
                        && is_cheap_aegraph_atom(nb) =>
                    {
                        // De Morgan: `~a & ~b -> ~(a | b)`.
                        let or_e = Core::App(
                            Box::new(Core::Prim(PrimOp::Bit { ty, op: BitOp::Or })),
                            vec![na.clone(), nb.clone()],
                        );
                        Some(Core::App(Box::new(Core::Prim(PrimOp::BitNot { ty })), vec![or_e]))
                    }
                    _ => None,
                }
            }
        }
        (PrimOp::Bit { ty, op: BitOp::Or }, [x, Core::Int(0)])
        | (PrimOp::Bit { ty, op: BitOp::Or }, [Core::Int(0), x])
            if is_word_int_scalar(ty) =>
        {
            Some(x.clone())
        }
        (PrimOp::Bit { ty, op: BitOp::Or }, [x, Core::Int(c)])
        | (PrimOp::Bit { ty, op: BitOp::Or }, [Core::Int(c), x])
            if fixed_scalar_bits(ty).is_some_and(|(bits, signed)| *c == trunc_fixed(-1, bits, signed))
                && droppable(x, tables) =>
        {
            Some(Core::Int(*c))
        }
        (PrimOp::Bit { ty, op: BitOp::Or }, [x, y])
            if is_word_int_scalar(ty) && alpha_eq(x, y) && speculatable(x, tables) =>
        {
            Some(x.clone())
        }
        (PrimOp::Bit { ty, op: BitOp::Or }, [inner, Core::Int(c2)])
        | (PrimOp::Bit { ty, op: BitOp::Or }, [Core::Int(c2), inner])
            if fixed_scalar_bits(ty).is_some() =>
        {
            let (bits, signed) = fixed_scalar_bits(ty).unwrap();
            let wmask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
            if let Some((x, c1)) = split_bit_const(inner, scope, tables, ty, BitOp::Or) {
                let combined = trunc_fixed((c1 | *c2) as i128, bits, signed);
                Some(Core::App(
                    head.clone(),
                    vec![x.clone(), Core::Int(combined)],
                ))
            } else if let Some((x, m1)) = split_bit_const(inner, scope, tables, ty, BitOp::And) {
                // `(x & m1) | c2`: drop bits from `m1` already forced to 1 by `c2`.
                let m1_u = (m1 as u64) & wmask;
                let c2_u = (*c2 as u64) & wmask;
                let new_m1 = m1_u & !c2_u;
                if new_m1 == 0 && droppable(x, tables) {
                    Some(Core::Int(*c2))
                } else if new_m1 != m1_u && droppable(x, tables) {
                    let shrunk = Core::App(
                        Box::new(Core::Prim(PrimOp::Bit { ty, op: BitOp::And })),
                        vec![x.clone(), Core::Int(trunc_fixed(new_m1 as i128, bits, signed))],
                    );
                    Some(Core::App(head.clone(), vec![shrunk, Core::Int(*c2)]))
                } else {
                    None
                }
            } else {
                None
            }
        }
        (PrimOp::Bit { ty, op: BitOp::Or }, [lhs, rhs]) if fixed_scalar_bits(ty).is_some() => {
            let (bits, signed) = fixed_scalar_bits(ty).unwrap();
            let wmask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
            let is_comp = |a: &Core, b: &Core| -> bool {
                droppable(a, tables)
                    && matches!(unwrap_pure_prim_app(b, scope, tables), Some((PrimOp::BitNot { ty: ity }, [inner])) if ity == ty && alpha_eq(a, inner))
            };
            let is_absorb = |a: &Core, b: &Core| -> bool {
                if !droppable(a, tables) {
                    return false;
                }
                match unwrap_pure_prim_app(b, scope, tables) {
                    Some((PrimOp::Bit { ty: ity, op: BitOp::And }, [u, v])) if ity == ty => {
                        (alpha_eq(a, u) && droppable(v, tables)) || (alpha_eq(a, v) && droppable(u, tables))
                    }
                    _ => false,
                }
            };
            if is_comp(lhs, rhs) || is_comp(rhs, lhs) {
                Some(Core::Int(trunc_fixed(-1, bits, signed)))
            } else if is_absorb(lhs, rhs) {
                Some(lhs.clone())
            } else if is_absorb(rhs, lhs) {
                Some(rhs.clone())
            } else if let (Some((x1, m1)), Some((x2, m2))) = (
                split_bit_const(lhs, scope, tables, ty, BitOp::And),
                split_bit_const(rhs, scope, tables, ty, BitOp::And),
            ) {
                // `(x & m1) | (x & m2) -> x & (m1 | m2)` (and `-> x` when `m1 | m2 == all_ones`).
                if alpha_eq(x1, x2) && droppable(x1, tables) {
                    let combined = ((m1 as u64) | (m2 as u64)) & wmask;
                    if combined == wmask {
                        Some(x1.clone())
                    } else {
                        let mc = trunc_fixed(combined as i128, bits, signed);
                        Some(Core::App(
                            Box::new(Core::Prim(PrimOp::Bit { ty, op: BitOp::And })),
                            vec![x1.clone(), Core::Int(mc)],
                        ))
                    }
                } else {
                    None
                }
            } else {
                match (
                    unwrap_pure_prim_app(lhs, scope, tables),
                    unwrap_pure_prim_app(rhs, scope, tables),
                ) {
                    (
                        Some((PrimOp::BitNot { ty: t1 }, [na])),
                        Some((PrimOp::BitNot { ty: t2 }, [nb])),
                    ) if t1 == ty
                        && t2 == ty
                        && is_cheap_aegraph_atom(na)
                        && is_cheap_aegraph_atom(nb) =>
                    {
                        // De Morgan: `~a | ~b -> ~(a & b)`.
                        let and_e = Core::App(
                            Box::new(Core::Prim(PrimOp::Bit { ty, op: BitOp::And })),
                            vec![na.clone(), nb.clone()],
                        );
                        Some(Core::App(Box::new(Core::Prim(PrimOp::BitNot { ty })), vec![and_e]))
                    }
                    _ => None,
                }
            }
        }
        (PrimOp::Bit { ty, op: BitOp::Xor }, [x, Core::Int(0)])
        | (PrimOp::Bit { ty, op: BitOp::Xor }, [Core::Int(0), x])
            if is_word_int_scalar(ty) =>
        {
            Some(x.clone())
        }
        (PrimOp::Bit { ty, op: BitOp::Xor }, [x, Core::Int(c)])
        | (PrimOp::Bit { ty, op: BitOp::Xor }, [Core::Int(c), x])
            if fixed_scalar_bits(ty).is_some_and(|(bits, signed)| *c == trunc_fixed(-1, bits, signed)) =>
        {
            Some(Core::App(Box::new(Core::Prim(PrimOp::BitNot { ty })), vec![x.clone()]))
        }
        (PrimOp::Bit { ty, op: BitOp::Xor }, [x, y])
            if is_word_int_scalar(ty) && alpha_eq(x, y) && speculatable(x, tables) =>
        {
            Some(Core::Int(0))
        }
        (PrimOp::Bit { ty, op: BitOp::Xor }, [inner, Core::Int(c2)])
        | (PrimOp::Bit { ty, op: BitOp::Xor }, [Core::Int(c2), inner])
            if fixed_scalar_bits(ty).is_some() =>
        {
            if let Some((x, c1)) = split_bit_const(inner, scope, tables, ty, BitOp::Xor) {
                let (bits, signed) = fixed_scalar_bits(ty).unwrap();
                let combined = trunc_fixed((c1 ^ *c2) as i128, bits, signed);
                if combined == 0 {
                    Some(x.clone())
                } else {
                    Some(Core::App(head.clone(), vec![x.clone(), Core::Int(combined)]))
                }
            } else {
                None
            }
        }
        // `(x ^ y) ^ y -> x`, `(y ^ x) ^ y -> x`, `y ^ (x ^ y) -> x`, and `x ^ ~x -> -1`.
        (PrimOp::Bit { ty, op: BitOp::Xor }, [lhs, rhs]) if fixed_scalar_bits(ty).is_some() => {
            let (bits, signed) = fixed_scalar_bits(ty).unwrap();
            let is_comp = |a: &Core, b: &Core| -> bool {
                droppable(a, tables)
                    && matches!(unwrap_pure_prim_app(b, scope, tables), Some((PrimOp::BitNot { ty: ity }, [inner])) if ity == ty && alpha_eq(a, inner))
            };
            let cancel_xor = |xor_expr: &Core, other: &Core| -> Option<Core> {
                if !droppable(other, tables) {
                    return None;
                }
                let (PrimOp::Bit { ty: ity, op: BitOp::Xor }, [a, b]) =
                    unwrap_pure_prim_app(xor_expr, scope, tables)?
                else {
                    return None;
                };
                if ity == ty {
                    if alpha_eq(b, other) {
                        Some(a.clone())
                    } else if alpha_eq(a, other) {
                        Some(b.clone())
                    } else {
                        None
                    }
                } else {
                    None
                }
            };
            if is_comp(lhs, rhs) || is_comp(rhs, lhs) {
                Some(Core::Int(trunc_fixed(-1, bits, signed)))
            } else {
                cancel_xor(lhs, rhs).or_else(|| cancel_xor(rhs, lhs))
            }
        }

        // --- Wrapping shifts: constant folding, shift-by-0, shift-of-0, and shift combine ---
        (PrimOp::Shift { ty, op: sop, checked: false }, [Core::Int(a), Core::Int(b)])
            if fixed_scalar_bits(ty).is_some() =>
        {
            let (bits, signed) = fixed_scalar_bits(ty).unwrap();
            let x = fixed_val(*a, bits, signed);
            let sh = (*b as u32) % bits;
            let raw = match sop {
                ShiftOp::Shl => x << sh,
                ShiftOp::Shr => x >> sh,
            };
            Some(Core::Int(trunc_fixed(raw, bits, signed)))
        }
        (PrimOp::Shift { ty, checked: false, .. }, [x, Core::Int(0)])
            if is_word_int_scalar(ty) =>
        {
            Some(x.clone())
        }
        (PrimOp::Shift { ty, checked: false, .. }, [Core::Int(0), y])
            if is_word_int_scalar(ty) && droppable(y, tables) =>
        {
            Some(Core::Int(0))
        }
        (PrimOp::Shift { ty, op: sop, checked: false }, [inner, Core::Int(c2)])
            if fixed_scalar_bits(ty).is_some() =>
        {
            let (bits, signed) = fixed_scalar_bits(ty).unwrap();
            split_shift_const(inner, scope, tables, ty, sop).and_then(|(x, c1)| {
                let s1 = (c1 as u64) % (bits as u64);
                let s2 = (*c2 as u64) % (bits as u64);
                let sum = s1 + s2;
                if sum == 0 {
                    Some(x.clone())
                } else if sum < bits as u64 {
                    Some(Core::App(head.clone(), vec![x.clone(), Core::Int(sum as i64)]))
                } else if matches!(sop, ShiftOp::Shl) || !signed {
                    droppable(x, tables).then_some(Core::Int(0))
                } else {
                    // Signed arithmetic right shift saturates at `bits - 1`.
                    Some(Core::App(
                        head.clone(),
                        vec![x.clone(), Core::Int((bits - 1) as i64)],
                    ))
                }
            })
        }

        // --- Rotations: constant folding, rotate-by-0, and rotate combine ---
        (PrimOp::Rotate { ty, right }, [Core::Int(a), Core::Int(b)])
            if fixed_scalar_bits(ty).is_some() =>
        {
            let (bits, signed) = fixed_scalar_bits(ty).unwrap();
            let wmask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
            let pat = (fixed_val(*a, bits, signed) as u64) & wmask;
            let sh = ((*b as u64) % (bits as u64)) as u32;
            let r = if sh == 0 {
                pat
            } else if right {
                ((pat >> sh) | (pat << (bits - sh))) & wmask
            } else {
                ((pat << sh) | (pat >> (bits - sh))) & wmask
            };
            Some(Core::Int(trunc_fixed(r as i128, bits, signed)))
        }
        (PrimOp::Rotate { ty, .. }, [x, Core::Int(0)]) if is_word_int_scalar(ty) => Some(x.clone()),
        (PrimOp::Rotate { ty, right }, [inner, Core::Int(c2)])
            if fixed_scalar_bits(ty).is_some() =>
        {
            let (bits, _) = fixed_scalar_bits(ty).unwrap();
            split_rotate_const(inner, scope, tables, ty, right).map(|(x, c1)| {
                let s1 = (c1 as u64) % (bits as u64);
                let s2 = (*c2 as u64) % (bits as u64);
                let sum = (s1 + s2) % (bits as u64);
                if sum == 0 {
                    x.clone()
                } else {
                    Core::App(head.clone(), vec![x.clone(), Core::Int(sum as i64)])
                }
            })
        }

        // --- Division & remainder: safe folding, identities, and power-of-2 strength reduction ---
        (PrimOp::Div { ty }, [Core::Int(a), Core::Int(b)])
            if fixed_scalar_bits(ty).is_some() =>
        {
            let (bits, signed) = fixed_scalar_bits(ty).unwrap();
            if !signed {
                let wmask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
                let x = (fixed_val(*a, bits, false) as u64) & wmask;
                let y = (fixed_val(*b, bits, false) as u64) & wmask;
                if y == 0 {
                    None
                } else {
                    Some(Core::Int(trunc_fixed((x / y) as i128, bits, false)))
                }
            } else {
                let x = fixed_val(*a, bits, true);
                let y = fixed_val(*b, bits, true);
                let smin = -(1i128 << (bits - 1));
                if y == 0 || (x == smin && y == -1) {
                    None
                } else {
                    Some(Core::Int(trunc_fixed(x / y, bits, true)))
                }
            }
        }
        (PrimOp::Rem { ty }, [Core::Int(a), Core::Int(b)])
            if fixed_scalar_bits(ty).is_some() =>
        {
            let (bits, signed) = fixed_scalar_bits(ty).unwrap();
            if !signed {
                let wmask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
                let x = (fixed_val(*a, bits, false) as u64) & wmask;
                let y = (fixed_val(*b, bits, false) as u64) & wmask;
                if y == 0 {
                    None
                } else {
                    Some(Core::Int(trunc_fixed((x % y) as i128, bits, false)))
                }
            } else {
                let x = fixed_val(*a, bits, true);
                let y = fixed_val(*b, bits, true);
                let smin = -(1i128 << (bits - 1));
                if y == 0 || (x == smin && y == -1) {
                    None
                } else {
                    Some(Core::Int(trunc_fixed(x % y, bits, true)))
                }
            }
        }
        (PrimOp::Div { ty }, [x, Core::Int(1)]) if is_word_int_scalar(ty) => Some(x.clone()),
        (PrimOp::Rem { ty }, [x, Core::Int(1)])
            if is_word_int_scalar(ty) && droppable(x, tables) =>
        {
            Some(Core::Int(0))
        }
        (PrimOp::Div { ty }, [Core::Int(0), Core::Int(c)])
            | (PrimOp::Rem { ty }, [Core::Int(0), Core::Int(c)])
            if fixed_scalar_bits(ty).is_some_and(|(bits, signed)| {
                let v = fixed_val(*c, bits, signed);
                v != 0
            }) =>
        {
            Some(Core::Int(0))
        }
        (PrimOp::Div { ty }, [x, Core::Int(c)])
            if fixed_scalar_bits(ty).is_some_and(|(bits, signed)| !signed && bits <= 64 && {
                let wmask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
                let cu = (fixed_val(*c, bits, false) as u64) & wmask;
                cu > 1 && cu.is_power_of_two()
            }) =>
        {
            let (bits, _) = fixed_scalar_bits(ty).unwrap();
            let wmask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
            let cu = (fixed_val(*c, bits, false) as u64) & wmask;
            let shift = cu.trailing_zeros() as i64;
            Some(Core::App(
                Box::new(Core::Prim(PrimOp::Shift { ty, op: ShiftOp::Shr, checked: false })),
                vec![x.clone(), Core::Int(shift)],
            ))
        }
        (PrimOp::Rem { ty }, [x, Core::Int(c)])
            if fixed_scalar_bits(ty).is_some_and(|(bits, signed)| !signed && bits <= 64 && {
                let wmask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
                let cu = (fixed_val(*c, bits, false) as u64) & wmask;
                cu > 1 && cu.is_power_of_two()
            }) =>
        {
            let (bits, _) = fixed_scalar_bits(ty).unwrap();
            let wmask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
            let cu = (fixed_val(*c, bits, false) as u64) & wmask;
            let mask = trunc_fixed((cu - 1) as i128, bits, false);
            Some(Core::App(
                Box::new(Core::Prim(PrimOp::Bit { ty, op: BitOp::And })),
                vec![x.clone(), Core::Int(mask)],
            ))
        }

        // --- Machine integer comparisons: constant folding, reflexive ops, and offset cancellation ---
        (PrimOp::Cmp { ty, op: cop }, [Core::Int(a), Core::Int(b)])
            if fixed_scalar_bits(ty).is_some() =>
        {
            let (bits, signed) = fixed_scalar_bits(ty).unwrap();
            let (x, y) = (fixed_val(*a, bits, signed), fixed_val(*b, bits, signed));
            let res = match cop {
                CmpOp::Eq => x == y,
                CmpOp::Ne => x != y,
                CmpOp::Lt => x < y,
                CmpOp::Le => x <= y,
                CmpOp::Gt => x > y,
                CmpOp::Ge => x >= y,
            };
            Some(Core::Bool(res))
        }
        (PrimOp::Cmp { ty, op: cop }, [x, y])
            if is_word_int_scalar(ty) && alpha_eq(x, y) && speculatable(x, tables) =>
        {
            let res = matches!(cop, CmpOp::Eq | CmpOp::Le | CmpOp::Ge);
            Some(Core::Bool(res))
        }
        // Modular bijections for `==` / `!=`:
        // `(x + c1) == c2 -> x == (c2 - c1)`, `(x ^ c1) == c2 -> x == (c1 ^ c2)`,
        // `~x == c -> x == ~c`, `-x == c -> x == -c`,
        // `(x ^ y) == 0 -> x == y`, `(x - y) == 0 -> x == y`.
        (PrimOp::Cmp { ty, op: cop @ (CmpOp::Eq | CmpOp::Ne) }, [inner, Core::Int(c2)])
        | (PrimOp::Cmp { ty, op: cop @ (CmpOp::Eq | CmpOp::Ne) }, [Core::Int(c2), inner])
            if fixed_scalar_bits(ty).is_some() =>
        {
            let (bits, signed) = fixed_scalar_bits(ty).unwrap();
            let c2_val = fixed_val(*c2, bits, signed);
            let zero_cancel = if c2_val == 0 {
                match unwrap_pure_prim_app(inner, scope, tables) {
                    Some((
                        PrimOp::Bit { ty: ity, op: BitOp::Xor }
                        | PrimOp::Arith { ty: ity, op: ArithOp::Sub, mode: ArithMode::Wrapping },
                        [u, v],
                    )) if ity == ty => Some(Core::App(
                        Box::new(Core::Prim(PrimOp::Cmp { ty, op: cop })),
                        vec![u.clone(), v.clone()],
                    )),
                    _ => None,
                }
            } else {
                None
            };
            if zero_cancel.is_some() {
                zero_cancel
            } else if let Some((x, c1)) = split_wrapping_add_const(inner, scope, tables, ty, bits, signed) {
                let rhs = trunc_fixed(c2_val.wrapping_sub(c1), bits, signed);
                Some(Core::App(
                    Box::new(Core::Prim(PrimOp::Cmp { ty, op: cop })),
                    vec![x.clone(), Core::Int(rhs)],
                ))
            } else if let Some((x, c1)) = split_bit_const(inner, scope, tables, ty, BitOp::Xor) {
                let rhs = trunc_fixed((c1 ^ *c2) as i128, bits, signed);
                Some(Core::App(
                    Box::new(Core::Prim(PrimOp::Cmp { ty, op: cop })),
                    vec![x.clone(), Core::Int(rhs)],
                ))
            } else {
                match unwrap_pure_prim_app(inner, scope, tables) {
                    Some((PrimOp::BitNot { ty: ity }, [x])) if ity == ty => {
                        let rhs = trunc_fixed(!(*c2 as i128), bits, signed);
                        Some(Core::App(
                            Box::new(Core::Prim(PrimOp::Cmp { ty, op: cop })),
                            vec![x.clone(), Core::Int(rhs)],
                        ))
                    }
                    Some((PrimOp::Neg { ty: ity, mode: ArithMode::Wrapping }, [x])) if ity == ty => {
                        let rhs = trunc_fixed(-c2_val, bits, signed);
                        Some(Core::App(
                            Box::new(Core::Prim(PrimOp::Cmp { ty, op: cop })),
                            vec![x.clone(), Core::Int(rhs)],
                        ))
                    }
                    _ => None,
                }
            }
        }
        (PrimOp::Cmp { ty, op: cop @ (CmpOp::Eq | CmpOp::Ne) }, [lhs, rhs])
            if fixed_scalar_bits(ty).is_some() =>
        {
            match (
                unwrap_pure_prim_app(lhs, scope, tables),
                unwrap_pure_prim_app(rhs, scope, tables),
            ) {
                (
                    Some((PrimOp::BitNot { ty: t1 }, [u])),
                    Some((PrimOp::BitNot { ty: t2 }, [v])),
                )
                | (
                    Some((PrimOp::Neg { ty: t1, mode: ArithMode::Wrapping }, [u])),
                    Some((PrimOp::Neg { ty: t2, mode: ArithMode::Wrapping }, [v])),
                ) if t1 == ty && t2 == ty => Some(Core::App(
                    Box::new(Core::Prim(PrimOp::Cmp { ty, op: cop })),
                    vec![u.clone(), v.clone()],
                )),
                _ => None,
            }
        }

        // --- Arbitrary-precision Nat identities & exact u128 constant folding ---
        (PrimOp::Nat(NatOp::Add), [Core::ConstBig { nat: true, digits: a }, Core::ConstBig { nat: true, digits: b }]) => {
            a.parse::<u128>().ok().zip(b.parse::<u128>().ok()).and_then(|(x, y)| x.checked_add(y)).map(|r| {
                Core::ConstBig { nat: true, digits: r.to_string() }
            })
        }
        (PrimOp::Nat(NatOp::Add), [x, Core::ConstBig { nat: true, digits }])
        | (PrimOp::Nat(NatOp::Add), [Core::ConstBig { nat: true, digits }, x])
            if digits == "0" =>
        {
            Some(x.clone())
        }
        (PrimOp::Nat(NatOp::Sub), [Core::ConstBig { nat: true, digits: a }, Core::ConstBig { nat: true, digits: b }]) => {
            a.parse::<u128>().ok().zip(b.parse::<u128>().ok()).and_then(|(x, y)| x.checked_sub(y)).map(|r| {
                Core::ConstBig { nat: true, digits: r.to_string() }
            })
        }
        (PrimOp::Nat(NatOp::Sub), [x, Core::ConstBig { nat: true, digits }]) if digits == "0" => {
            Some(x.clone())
        }
        (PrimOp::Nat(NatOp::Sub), [x, y]) if alpha_eq(x, y) && droppable(x, tables) => {
            Some(Core::ConstBig { nat: true, digits: "0".into() })
        }
        (PrimOp::Nat(NatOp::Mul), [Core::ConstBig { nat: true, digits: a }, Core::ConstBig { nat: true, digits: b }]) => {
            a.parse::<u128>().ok().zip(b.parse::<u128>().ok()).and_then(|(x, y)| x.checked_mul(y)).map(|r| {
                Core::ConstBig { nat: true, digits: r.to_string() }
            })
        }
        (PrimOp::Nat(NatOp::Mul), [x, Core::ConstBig { nat: true, digits }])
        | (PrimOp::Nat(NatOp::Mul), [Core::ConstBig { nat: true, digits }, x])
            if digits == "1" =>
        {
            Some(x.clone())
        }
        (PrimOp::Nat(NatOp::Mul), [x, Core::ConstBig { nat: true, digits }])
        | (PrimOp::Nat(NatOp::Mul), [Core::ConstBig { nat: true, digits }, x])
            if digits == "0" && droppable(x, tables) =>
        {
            Some(Core::ConstBig { nat: true, digits: "0".into() })
        }
        (PrimOp::Nat(NatOp::Div), [Core::ConstBig { nat: true, digits: a }, Core::ConstBig { nat: true, digits: b }]) => {
            a.parse::<u128>().ok().zip(b.parse::<u128>().ok()).and_then(|(x, y)| x.checked_div(y)).map(|r| {
                Core::ConstBig { nat: true, digits: r.to_string() }
            })
        }
        (PrimOp::Nat(NatOp::Rem), [Core::ConstBig { nat: true, digits: a }, Core::ConstBig { nat: true, digits: b }]) => {
            a.parse::<u128>().ok().zip(b.parse::<u128>().ok()).and_then(|(x, y)| x.checked_rem(y)).map(|r| {
                Core::ConstBig { nat: true, digits: r.to_string() }
            })
        }
        (PrimOp::Nat(NatOp::Div), [x, Core::ConstBig { nat: true, digits }]) if digits == "1" => {
            Some(x.clone())
        }
        (PrimOp::Nat(NatOp::Rem), [x, Core::ConstBig { nat: true, digits }])
            if digits == "1" && droppable(x, tables) =>
        {
            Some(Core::ConstBig { nat: true, digits: "0".into() })
        }
        (PrimOp::Nat(NatOp::Cmp), [Core::ConstBig { nat: true, digits: a }, Core::ConstBig { nat: true, digits: b }]) => {
            a.parse::<u128>().ok().zip(b.parse::<u128>().ok()).map(|(x, y)| {
                Core::Int(match x.cmp(&y) {
                    std::cmp::Ordering::Less => -1,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                })
            })
        }
        (PrimOp::Nat(NatOp::Cmp), [x, y]) if alpha_eq(x, y) && droppable(x, tables) => {
            Some(Core::Int(0))
        }

        // --- Arbitrary-precision Int identities & exact i128 constant folding ---
        (PrimOp::Int(IntOp::Add), [Core::ConstBig { nat: false, digits: a }, Core::ConstBig { nat: false, digits: b }]) => {
            a.parse::<i128>().ok().zip(b.parse::<i128>().ok()).and_then(|(x, y)| x.checked_add(y)).map(|r| {
                Core::ConstBig { nat: false, digits: r.to_string() }
            })
        }
        (PrimOp::Int(IntOp::Add), [x, Core::ConstBig { nat: false, digits }])
        | (PrimOp::Int(IntOp::Add), [Core::ConstBig { nat: false, digits }, x])
            if digits == "0" =>
        {
            Some(x.clone())
        }
        (PrimOp::Int(IntOp::Sub), [Core::ConstBig { nat: false, digits: a }, Core::ConstBig { nat: false, digits: b }]) => {
            a.parse::<i128>().ok().zip(b.parse::<i128>().ok()).and_then(|(x, y)| x.checked_sub(y)).map(|r| {
                Core::ConstBig { nat: false, digits: r.to_string() }
            })
        }
        (PrimOp::Int(IntOp::Sub), [x, Core::ConstBig { nat: false, digits }]) if digits == "0" => {
            Some(x.clone())
        }
        (PrimOp::Int(IntOp::Sub), [x, y]) if alpha_eq(x, y) && droppable(x, tables) => {
            Some(Core::ConstBig { nat: false, digits: "0".into() })
        }
        (PrimOp::Int(IntOp::Mul), [Core::ConstBig { nat: false, digits: a }, Core::ConstBig { nat: false, digits: b }]) => {
            a.parse::<i128>().ok().zip(b.parse::<i128>().ok()).and_then(|(x, y)| x.checked_mul(y)).map(|r| {
                Core::ConstBig { nat: false, digits: r.to_string() }
            })
        }
        (PrimOp::Int(IntOp::Mul), [x, Core::ConstBig { nat: false, digits }])
        | (PrimOp::Int(IntOp::Mul), [Core::ConstBig { nat: false, digits }, x])
            if digits == "1" =>
        {
            Some(x.clone())
        }
        (PrimOp::Int(IntOp::Mul), [x, Core::ConstBig { nat: false, digits }])
        | (PrimOp::Int(IntOp::Mul), [Core::ConstBig { nat: false, digits }, x])
            if digits == "0" && droppable(x, tables) =>
        {
            Some(Core::ConstBig { nat: false, digits: "0".into() })
        }
        (PrimOp::Int(IntOp::Div), [Core::ConstBig { nat: false, digits: a }, Core::ConstBig { nat: false, digits: b }]) => {
            a.parse::<i128>().ok().zip(b.parse::<i128>().ok()).and_then(|(x, y)| x.checked_div(y)).map(|r| {
                Core::ConstBig { nat: false, digits: r.to_string() }
            })
        }
        (PrimOp::Int(IntOp::Rem), [Core::ConstBig { nat: false, digits: a }, Core::ConstBig { nat: false, digits: b }]) => {
            a.parse::<i128>().ok().zip(b.parse::<i128>().ok()).and_then(|(x, y)| x.checked_rem(y)).map(|r| {
                Core::ConstBig { nat: false, digits: r.to_string() }
            })
        }
        (PrimOp::Int(IntOp::Div), [x, Core::ConstBig { nat: false, digits }]) if digits == "1" => {
            Some(x.clone())
        }
        (PrimOp::Int(IntOp::Rem), [x, Core::ConstBig { nat: false, digits }])
            if digits == "1" && droppable(x, tables) =>
        {
            Some(Core::ConstBig { nat: false, digits: "0".into() })
        }
        (PrimOp::Int(IntOp::Neg), [Core::ConstBig { nat: false, digits: a }]) => {
            a.parse::<i128>().ok().and_then(|x| x.checked_neg()).map(|r| {
                Core::ConstBig { nat: false, digits: r.to_string() }
            })
        }
        (PrimOp::Int(IntOp::Neg), [Core::App(inner_h, inner_a)])
            if matches!(resolve_prim_op(inner_h, tables), Some(PrimOp::Int(IntOp::Neg)))
                && inner_a.len() == 1 =>
        {
            Some(inner_a[0].clone())
        }
        (PrimOp::Int(IntOp::Cmp), [Core::ConstBig { nat: false, digits: a }, Core::ConstBig { nat: false, digits: b }]) => {
            a.parse::<i128>().ok().zip(b.parse::<i128>().ok()).map(|(x, y)| {
                Core::Int(match x.cmp(&y) {
                    std::cmp::Ordering::Less => -1,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                })
            })
        }
        (PrimOp::Int(IntOp::Cmp), [x, y]) if alpha_eq(x, y) && droppable(x, tables) => {
            Some(Core::Int(0))
        }
        // --- Exact Nat/Int conversion constant folding ---
        (PrimOp::Int(IntOp::FromNat), [Core::ConstBig { nat: true, digits }]) => {
            Some(Core::ConstBig { nat: false, digits: digits.clone() })
        }
        (PrimOp::Int(IntOp::FromI64), [Core::Int(n)]) => {
            Some(Core::ConstBig { nat: false, digits: n.to_string() })
        }
        (PrimOp::Nat(NatOp::FromI64), [Core::Int(n)]) if *n >= 0 => {
            Some(Core::ConstBig { nat: true, digits: n.to_string() })
        }
        (PrimOp::Nat(NatOp::ToI64), [Core::ConstBig { nat: true, digits }]) => {
            digits.parse::<i64>().ok().filter(|n| *n >= 0).map(Core::Int)
        }
        // --- Pure scalar conversions (total widening, wrapping truncation, and compositions) ---
        (PrimOp::Conv { from, to, mode: ConvMode::Total | ConvMode::Wrapping }, [Core::Int(a)])
            if fixed_scalar_bits(from).is_some() && fixed_scalar_bits(to).is_some() =>
        {
            let (fbits, fsigned) = fixed_scalar_bits(from).unwrap();
            let (tbits, tsigned) = fixed_scalar_bits(to).unwrap();
            let v = fixed_val(*a, fbits, fsigned);
            Some(Core::Int(trunc_fixed(v, tbits, tsigned)))
        }
        (PrimOp::Conv { from: mid, to: dst, mode: outer_mode @ (ConvMode::Total | ConvMode::Wrapping) }, [arg])
            if fixed_scalar_bits(mid).is_some() && fixed_scalar_bits(dst).is_some() =>
        {
            if mid == dst {
                Some(arg.clone())
            } else if let Some((
                PrimOp::Conv {
                    from: src,
                    to: inner_mid,
                    mode: inner_mode @ (ConvMode::Total | ConvMode::Wrapping),
                },
                [x],
            )) = unwrap_pure_prim_app(arg, scope, tables)
            {
                if inner_mid != mid || fixed_scalar_bits(src).is_none() {
                    None
                } else {
                    let (sbits, ssigned) = fixed_scalar_bits(src).unwrap();
                    let (mbits, msigned) = fixed_scalar_bits(mid).unwrap();
                    let (dbits, dsigned) = fixed_scalar_bits(dst).unwrap();
                    let inner_lossless = inner_mode == ConvMode::Total
                        && ((ssigned == msigned && sbits <= mbits)
                            || (!ssigned && msigned && sbits < mbits));
                    let outer_lossless = outer_mode == ConvMode::Total
                        && ((msigned == dsigned && mbits <= dbits)
                            || (!msigned && dsigned && mbits < dbits));
                    if src == dst && !msigned && outer_lossless && mbits < sbits {
                        // `uNToUM(wrappingUMToUN(x)) -> x & ((1 << N) - 1)` (exposes KnownBits mask).
                        let mask = trunc_fixed(((1u128 << mbits) - 1) as i128, dbits, dsigned);
                        Some(Core::App(
                            Box::new(Core::Prim(PrimOp::Bit { ty: dst, op: BitOp::And })),
                            vec![x.clone(), Core::Int(mask)],
                        ))
                    } else if src == dst && inner_lossless && sbits <= mbits {
                        // `wrappingUMToUN(uNToUM(x)) -> x` and `wrappingIMToIN(iNToIM(x)) -> x`.
                        Some(x.clone())
                    } else if sbits >= mbits && mbits >= dbits && sbits > dbits {
                        // Chained narrowing truncations collapse to a single truncation.
                        Some(Core::App(
                            Box::new(Core::Prim(PrimOp::Conv {
                                from: src,
                                to: dst,
                                mode: ConvMode::Wrapping,
                            })),
                            vec![x.clone()],
                        ))
                    } else if inner_lossless
                        && outer_lossless
                        && sbits < mbits
                        && mbits < dbits
                        && ((!ssigned && !msigned) || (ssigned && msigned && dsigned))
                    {
                        // Chained lossless widenings collapse to a single lossless widening.
                        Some(Core::App(
                            Box::new(Core::Prim(PrimOp::Conv {
                                from: src,
                                to: dst,
                                mode: ConvMode::Total,
                            })),
                            vec![x.clone()],
                        ))
                    } else {
                        None
                    }
                }
            } else {
                None
            }
        }

        // --- Pure Bytes comparison constant folding & reflexivity ---
        (PrimOp::Bytes(BytesOp::Compare), [Core::ConstBytes(a), Core::ConstBytes(b)]) => {
            Some(Core::Int(match a.cmp(b) {
                std::cmp::Ordering::Less => -1,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            }))
        }
        (PrimOp::Bytes(BytesOp::Compare), [x, y]) if alpha_eq(x, y) && droppable(x, tables) => {
            Some(Core::Int(0))
        }
        (PrimOp::Bytes(BytesOp::Eq), [Core::ConstBytes(a), Core::ConstBytes(b)]) => {
            Some(Core::Bool(a == b))
        }
        (PrimOp::Bytes(BytesOp::Eq), [x, y]) if alpha_eq(x, y) && droppable(x, tables) => {
            Some(Core::Bool(true))
        }

        _ => None,
    }
    .or_else(|| {
        // Canonicalize saturated `Core::Global("prim/machine.*")` calls on
        // fixed-width (`I8..U64`) scalars directly to `Core::Prim(op)` so
        // downstream passes and codegen emit inline single-instruction workers
        // rather than external calls into `base.o`.
        if matches!(&**head, Core::Global(id, inst) if inst.is_empty() && id.as_str().starts_with("prim/machine."))
            && fixed_prim_machine_canonical_arity(op) == Some(args.len())
        {
            Some(Core::App(Box::new(Core::Prim(op)), args.clone()))
        } else {
            None
        }
    });

    if let Some(new_e) = replacement {
        *e = new_e;
        true
    } else {
        false
    }
}

/// The fresh-name supply of one simplifier run: join ids and locals. A
/// local id must exceed every local the unit mentions, and the counter is
/// program wide so a copy made in one unit can never collide with another
/// unit's binder either.
struct Fresh<'a> {
    local: usize,
    join: usize,
    projection: Option<&'a mut crate::production_provenance::ProductionSourceProjection>,
    unit: Option<GlobalId>,
}

impl Fresh<'_> {
    fn copied(&mut self, source: &GlobalId, renames: &HashMap<LocalId, LocalId>) {
        if let (Some(projection), Some(target)) = (self.projection.as_deref_mut(), self.unit.as_ref()) {
            projection.copy_locals(source, target, renames);
        }
    }

    fn copied_local(&mut self, source: &GlobalId, old: LocalId, new: LocalId) {
        if let (Some(projection), Some(target)) = (self.projection.as_deref_mut(), self.unit.as_ref()) {
            projection.copy_local(source, old, target, new);
        }
    }

    fn copied_here(&mut self, renames: &HashMap<LocalId, LocalId>) {
        if let Some(unit) = self.unit.clone() { self.copied(&unit, renames); }
    }

    fn local(&mut self) -> LocalId {
        let id = LocalId(self.local);
        self.local += 1;
        id
    }

    fn join(&mut self) -> JoinId {
        let id = JoinId(self.join);
        self.join += 1;
        id
    }
}

/// The node count of a term, the size the duplication threshold is in.
#[crate::grows_stack]
fn nodes(e: &Core) -> usize {
    let mut n = 1;
    visit_children(e, &mut |child| n += nodes(child));
    n
}

/// The cost of a copy, on the scale the thresholds are stated in (tenths of
/// a node; design/inline-unfolding-policy.md section 10). An allocation is
/// the expensive thing a copy can duplicate, so it is priced six times a
/// call; a zero-field constructor is a static block and costs nothing.
#[crate::grows_stack]
fn weighted(e: &Core, tables: &Tables) -> usize {
    let here = match e {
        Core::Prim(_) => 10,
        Core::Foreign(_) => 20,
        Core::Var(_)
        | Core::Int(_) | Core::Wide(_)
        | Core::Bool(_)
        | Core::Unit
        | Core::ConstBig { .. }
        | Core::ConstBytes(_)
        | Core::ConstString { .. }
        | Core::ConstSym(_)
        | Core::StrLit(_) => 0,
        Core::Proj(..) | Core::DictProj(..) => 10,
        Core::Lam { .. } => 30,
        Core::Case { alts, .. } => alts.len() * 10,
        Core::If(..) => 20,
        Core::Global(..) => 10,
        Core::Ctor(id, _) => {
            if tables.ctors.get(id.as_str()).is_some_and(|(_, fields)| *fields == 0) {
                0
            } else {
                60
            }
        }
        _ => 0,
    };
    let mut total = here;
    if let Core::App(head, args) = e {
        total += weighted(head, tables);
        for a in args {
            total += weighted(a, tables);
        }
        return total;
    }
    for child in child_slots_imm(e) {
        total += weighted(child, tables);
    }
    total
}

/// Whether a call's argument makes the site more worth inlining into, GHC's
/// `ValueArg` shapes we have: a constructor application, a literal, a
/// lambda, a unit whose body is a value, a primop.
fn interesting_arg(e: &Core, tables: &Tables) -> bool {
    match e {
        Core::Int(_) | Core::Wide(_)
        | Core::Bool(_)
        | Core::Unit
        | Core::ConstBig { .. }
        | Core::ConstBytes(_)
        | Core::ConstString { .. }
        | Core::ConstSym(_)
        | Core::StrLit(_)
        | Core::Lam { .. }
        | Core::Prim(_) => true,
        Core::Ctor(..) => true,
        Core::Global(id, _) => tables.ctors.contains_key(id.as_str()) || tables.prim_bodies.contains(id.as_str()),
        _ => matches!(e, Core::App(head, _) if matches!(&**head, Core::Ctor(..))),
    }
}

/// Whether an argument is trivial, which is what makes a call cheap to leave
/// in place: a variable, a literal, or a static block.
fn trivial_arg(e: &Core, tables: &Tables) -> bool {
    matches!(e, Core::Var(_)) || weighted(e, tables) == 0
}

/// A class with an open parameter resolved to `Raw`: the convention a
/// count operation is decided by (`crate::rc`).
fn concrete(c: Class) -> Class {
    if c.is_param() {
        Class::Raw
    } else {
        c
    }
}

/// Every binder's class in a unit: its parameters', and the `let`, pattern
/// and join-parameter binder classes. The `case-of-case` rule needs it to
/// give the join points it makes parameters of the right class, because
/// `crate::rc` decides counted-ness from the class alone.
fn unit_classes(f: &FnDef) -> HashMap<LocalId, Class> {
    #[crate::grows_stack]
    fn walk(e: &Core, out: &mut HashMap<LocalId, Class>) {
        match e {
            Core::Let(x, c, v, body) => {
                out.insert(*x, concrete(*c));
                walk(v, out);
                walk(body, out);
            }
            Core::Case { scrut, alts } => {
                walk(scrut, out);
                for a in alts {
                    match &a.pat {
                        CPat::Var(x, c) => {
                            out.insert(*x, concrete(*c));
                        }
                        CPat::Con { fields, classes, .. } => {
                            for (i, x) in fields.iter().enumerate() {
                                out.insert(*x, concrete(classes.get(i).copied().unwrap_or(Class::Raw)));
                            }
                        }
                        CPat::Wild => {}
                    }
                    walk(&a.body, out);
                }
            }
            Core::Join { params, body, rest, .. } => {
                for (x, c) in params {
                    out.insert(*x, concrete(*c));
                }
                walk(body, out);
                walk(rest, out);
            }
            _ => {
                for k in child_slots_imm(e) {
                    walk(k, out);
                }
            }
        }
    }
    let mut out: HashMap<LocalId, Class> = HashMap::new();
    for i in 0..f.arity() {
        let c = f.repr.params.get(i).copied().map_or(Class::Raw, concrete);
        out.insert(LocalId(i), c);
    }
    walk(&f.body, &mut out);
    out
}

/// The locals a term reads from outside it, in first-mention order: every
/// `Var`, and every binder a count, cell or `release` operation names,
/// whose binder is not inside the term. These are what a join point takes
/// as parameters: the body then owns them, which is the only form
/// `crate::rc` can balance, because the enclosing code does not run again
/// after the jump.
fn free_locals(e: &Core, out: &mut Vec<LocalId>) {
    free_locals_in(e, out, false);
}

/// [`free_locals`] with a switch for application heads. A head is a child of
/// the node ([`subst`] walks it), but `child_slots` leaves it out because it
/// is a unit name in almost every body; a copy's closure check needs every
/// local an application could evaluate, head included.
fn free_locals_in(e: &Core, out: &mut Vec<LocalId>, heads: bool) {
    let mut bound: HashSet<LocalId> = HashSet::new();
    #[crate::grows_stack]
    fn go(e: &Core, bound: &mut HashSet<LocalId>, out: &mut Vec<LocalId>, heads: bool) {
        let use_local = |x: LocalId, bound: &HashSet<LocalId>, out: &mut Vec<LocalId>| {
            if !bound.contains(&x) && !out.contains(&x) {
                out.push(x);
            }
        };
        match e {
            Core::Var(x) => use_local(*x, bound, out),
            Core::App(h, args) if heads => {
                go(h, bound, out, heads);
                for a in args {
                    go(a, bound, out, heads);
                }
            }
            Core::Let(x, _, v, body) => {
                go(v, bound, out, heads);
                bound.insert(*x);
                go(body, bound, out, heads);
                bound.remove(x);
            }
            Core::Case { scrut, alts } => {
                go(scrut, bound, out, heads);
                for a in alts {
                    let binders: Vec<LocalId> = pat_binders(&a.pat).iter().map(|(l, _)| *l).collect();
                    for b in &binders {
                        bound.insert(*b);
                    }
                    go(&a.body, bound, out, heads);
                    for b in &binders {
                        bound.remove(b);
                    }
                }
            }
            Core::Join { params, body, rest, .. } => {
                for (p, _) in params {
                    bound.insert(*p);
                }
                go(body, bound, out, heads);
                for (p, _) in params {
                    bound.remove(p);
                }
                go(rest, bound, out, heads);
            }
            Core::Dup(x, _, body) | Core::Drop(x, _, body) => {
                use_local(*x, bound, out);
                go(body, bound, out, heads);
            }
            Core::Release(rel) => {
                let crate::core::CoreRelease { block, moved, rest, token, body  } = &**rel;
                use_local(*block, bound, out);
                for (l, _) in moved.iter().chain(rest) {
                    use_local(*l, bound, out);
                }
                if let Some(t) = token {
                    use_local(*t, bound, out);
                }
                go(body, bound, out, heads);
            }
            Core::Reuse { token, args, .. } => {
                use_local(*token, bound, out);
                for a in args {
                    go(a, bound, out, heads);
                }
            }
            Core::BoxInit(l, v, _) | Core::LazyInit(l, v) | Core::RefSet(l, v, _) => {
                go(v, bound, out, heads);
                use_local(*l, bound, out);
            }
            _ => {
                for k in child_slots_imm(e) {
                    go(k, bound, out, heads);
                }
            }
        }
    }
    go(e, &mut bound, out, heads);
}

/// Whether the term carries a join point or a jump. `case-of-case` neither
/// duplicates nor lifts such a body: a copy would share the join's id, and
/// `crate::rc`'s join convention places the body's releases before its
/// value, which a jump as the value would bypass.
#[crate::grows_stack]
fn carries_join(e: &Core) -> bool {
    if matches!(e, Core::Join { .. } | Core::Jump { .. } | Core::Bubble) {
        return true;
    }
    let mut found = false;
    visit_children(e, &mut |child| {
        if !found && carries_join(child) {
            found = true;
        }
    });
    found
}

/// The locals a pattern binds, with their classes: a constructor's fields
/// or a variable alternative's scrutinee binder. A wildcard binds none.
fn pat_binders(p: &CPat) -> Vec<(LocalId, Class)> {
    match p {
        CPat::Var(x, c) => vec![(*x, *c)],
        CPat::Con { fields, classes, .. } => fields
            .iter()
            .enumerate()
            .map(|(i, x)| (*x, classes.get(i).copied().unwrap_or(Class::Raw)))
            .collect(),
        CPat::Wild => Vec::new(),
    }
}

/// Rename a pattern's binders to fresh locals, returning this copy's binder
/// list. The body must be renamed with the same pairs.
fn rename_pat(pat: &mut CPat, fresh: &mut Fresh, renames: &mut Vec<(LocalId, LocalId)>) {
    let fresh_for = |x: &mut LocalId, fresh: &mut Fresh, renames: &mut Vec<(LocalId, LocalId)>| {
        let n = fresh.local();
        renames.push((*x, n));
        *x = n;
    };
    match pat {
        CPat::Var(x, _) => fresh_for(x, fresh, renames),
        CPat::Con { fields, .. } => {
            for f in fields.iter_mut() {
                fresh_for(f, fresh, renames);
            }
        }
        CPat::Wild => {}
    }
}

/// `case (case s of alts) of alts2` pushes `alts2` into every alternative of
/// the inner decision: `case s of A -> e; B -> f` becomes
/// `case s of A -> case e of alts2; B -> case f of alts2`, so the value the
/// inner decision produced is scrutinized where it is produced instead of
/// being handed to a decision of its own.
///
/// An outer alternative is duplicated once per inner alternative, so the
/// rule is paired with join points: an alternative whose body is larger than
/// [`SimplifyOptions::join_threshold`] nodes is lifted into a `Join` over its
/// own pattern binders (its only free locals the join's position does not
/// already have), and every copy becomes a `Jump` to it. A smaller body is
/// copied, with its pattern binders renamed to fresh locals per copy, and the
/// copied node count is reported as `duplicated`.
///
/// It refuses when the inner decision carries weights (pushing moves its
/// alternatives into outer branches, where its weight space has no meaning,
/// and the driving pass owns the weighted forms), when any alternative of
/// either decision carries a quotation (a quotation's retained body is a
/// binding scope of its own, and the copies would share it), when the inner
/// scrutinee is used inside either decision's alternatives (the usual GHC
/// condition: the scrutinee is re-read at every pushed copy, and a use of it
/// there makes the two reads of one value visible to each other), and when
/// the inner scrutinee is not a local (a computed scrutinee would be
/// evaluated again per copy).
fn body_ends_in_known_ctor(mut e: &Core, tables: &Tables) -> bool {
    while let Core::Let(_, _, _, body) = e {
        e = body;
    }
    let mut head = e;
    while let Core::App(f, _) = head {
        head = f;
    }
    match head {
        Core::Global(id, _) => tables.ctors.contains_key(id.as_str()),
        Core::Bool(_) | Core::Int(_) | Core::Unit => true,
        _ => false,
    }
}

mod closed_loop;
mod accumulator;
mod simulation;
pub(crate) mod pipeline;

fn case_of_case(
    e: &mut Core,
    classes: &HashMap<LocalId, Class>,
    opts: &SimplifyOptions,
    tables: &Tables,
    fresh: &mut Fresh,
    t: &mut Ticks,
) -> bool {
    // The two shapes the rule takes: a decision whose scrutinee is a
    // decision, and the `let` the checker's lowering produces for one (the
    // value is bound, then scrutinized), which is the shape that actually
    // appears in our Core.
    let mut prefix: Vec<(LocalId, Class, Core)> = Vec::new();
    let (inner_scrut, inner_alts, outer_alts) = match &*e {
        Core::Case { scrut, alts } => match &**scrut {
            Core::Case { scrut: s, alts: inner } => ((**s).clone(), inner.clone(), alts.clone()),
            _ => return false,
        },
        Core::Let(x, _, value, body) => {
            let Core::Case { scrut: v, alts: outer } = &**body else { return false };
            if !matches!(&**v, Core::Var(y) if y == x) {
                return false;
            }
            // The local is only the scrutinee: a second use would mean the
            // decision's value is shared, and pushing would duplicate it.
            if uses_of(body, *x) != 1 {
                return false;
            }
            // The value may open with `let`s: the computation, and the
            // alias the lowering puts before a decision on a parameter.
            // Both belong outside the pushed decision, because a strict
            // language evaluates them either way, and neither can name a
            // binder of the outer alternatives.
            let mut rest = &**value;
            while let Core::Let(y, c, v, body) = rest {
                prefix.push((*y, *c, (**v).clone()));
                rest = body;
            }
            let Core::Case { scrut: s, alts: inner } = rest else { return false };
            ((**s).clone(), inner.clone(), outer.clone())
        }
        _ => return false,
    };
    let Core::Var(s) = &inner_scrut else { return false };
    let s = *s;
    if inner_alts.is_empty() || outer_alts.is_empty() {
        return false;
    }
    // When `--case-of-case` is not explicitly forced, guard commuting so it
    // only fires when at least one inner arm returns a statically known
    // constructor/literal (immediately folding the outer `Case`) and outer
    // alternatives are small enough to avoid code-size blowup.
    if !opts.case_of_case {
        if inner_alts.len() > 4 || outer_alts.len() > 4 {
            return false;
        }
        if !inner_alts.iter().any(|a| body_ends_in_known_ctor(&a.body, tables)) {
            return false;
        }
        let outer_nodes: usize = outer_alts.iter().map(|a| nodes(&a.body)).sum();
        if outer_nodes > 24 {
            return false;
        }
    }
    if inner_alts.iter().any(|a| a.weight.is_some()) {
        return false;
    }
    if inner_alts.iter().any(|a| carries_quote(&a.body)) || outer_alts.iter().any(|a| carries_quote(&a.body))
    {
        return false;
    }
    if inner_alts.iter().any(|a| mentions(&a.body, s)) || outer_alts.iter().any(|a| mentions(&a.body, s)) {
        return false;
    }
    // A body that already carries a join point is neither copied nor lifted:
    // a copy would share the join's id, and a lifted body's releases assume
    // its value is reached by falling through, which a jump is not.
    if outer_alts.iter().any(|a| carries_join(&a.body)) {
        return false;
    }
    // The alternatives of the outer decision, and whether each is shared
    // through a join. Nothing is duplicated when the inner decision has one
    // alternative, so no join pays there. A shared body takes its free
    // locals as parameters: the jump hands one reference per parameter over,
    // so the body owns what it reads, which is the only shape `crate::rc`
    // can balance (nothing in the enclosing code runs after a jump).
    let mut joins: Vec<(JoinId, Vec<(LocalId, Class)>, Core)> = Vec::new();
    let mut shared: Vec<(Option<JoinId>, Vec<(LocalId, Class)>)> = Vec::with_capacity(outer_alts.len());
    for a in outer_alts.iter() {
        if inner_alts.len() > 1 && nodes(&a.body) > opts.join_threshold {
            // A join's parameters are the alternative's own pattern
            // binders. A body that reads an enclosing local too cannot be
            // shared: no jump can hand that value over without the enclosing
            // scope losing the release it still owes, so such a body is
            // never lifted (the rule refuses when it is too big to copy).
            let mut free: Vec<LocalId> = Vec::new();
            free_locals(&a.body, &mut free);
            let binders: Vec<LocalId> = pat_binders(&a.pat).iter().map(|(l, _)| *l).collect();
            if free.iter().any(|l| !binders.contains(l)) {
                return false;
            }
            let id = fresh.join();
            let params: Vec<(LocalId, Class)> = binders
                .into_iter()
                .map(|l| (l, concrete(classes.get(&l).copied().unwrap_or(Class::Raw))))
                .collect();
            joins.push((id, params.clone(), (*a.body).clone()));
            shared.push((Some(id), params));
        } else {
            shared.push((None, Vec::new()));
        }
    }
    let mut pushed: Vec<CAlt<Core>> = Vec::with_capacity(inner_alts.len());
    for (k, ia) in inner_alts.iter().enumerate() {
        let mut copies: Vec<CAlt<Core>> = Vec::with_capacity(outer_alts.len());
        for (a, (join, params)) in outer_alts.iter().zip(&shared) {
            match join {
                Some(id) => {
                    // The copy is a jump that hands this copy's binding of
                    // every free local to the shared body.
                    let mut pat = a.pat.clone();
                    let mut renames: Vec<(LocalId, LocalId)> = Vec::new();
                    rename_pat(&mut pat, fresh, &mut renames);
                    if fresh.projection.is_some() { fresh.copied_here(&renames.iter().copied().collect()); }
                    let args = params
                        .iter()
                        .map(|(l, _)| {
                            let copy = renames.iter().find(|(from, _)| from == l).map(|(_, to)| *to);
                            Core::Var(copy.unwrap_or(*l))
                        })
                        .collect();
                    copies.push(CAlt {
                        pat,
                        weight: a.weight,
                        body: Box::new(Core::Jump { id: *id, args }),
                    });
                }
                None if k == 0 => copies.push(a.clone()),
                None => {
                    // A copy: fresh pattern and body binders, and the body renamed to them.
                    let mut alt = a.clone();
                    let mut pat_renames: Vec<(LocalId, LocalId)> = Vec::new();
                    rename_pat(&mut alt.pat, fresh, &mut pat_renames);
                    let mut renames: HashMap<LocalId, LocalId> = pat_renames.into_iter().collect();
                    rename_binders(&mut alt.body, &mut renames, fresh);
                    fresh.copied_here(&renames);
                    t.duplicated += nodes(&a.body);
                    copies.push(alt);
                }
            }
        }
        pushed.push(CAlt {
            pat: ia.pat.clone(),
            weight: ia.weight,
            body: Box::new(Core::Case { scrut: ia.body.clone(), alts: copies }),
        });
    }
    let mut out = Core::Case { scrut: Box::new(Core::Var(s)), alts: pushed };
    // The joins wrap the decision, so their bodies are in the scope the
    // outer decision was in and see the binders of its patterns only
    // through the parameters.
    for (id, params, body) in joins.into_iter().rev() {
        t.joins += 1;
        out = Core::Join { id, params: params.into(), body: Box::new(body), rest: Box::new(out) };
    }
    for (x, c, v) in prefix.into_iter().rev() {
        out = Core::Let(x, c, Box::new(v), Box::new(out));
    }
    *e = out;
    true
}

/// How many times `e` reads the local `l`, application heads included.
#[crate::grows_stack]
fn uses_of(e: &Core, l: LocalId) -> usize {
    let mut n = usize::from(matches!(e, Core::Var(x) if *x == l));
    visit_children(e, &mut |child| n += uses_of(child, l));
    n
}

/// `case v of C -> e; default -> case v of ...` becomes one decision.
fn case_merge(e: &mut Core, scope: &Scope) -> bool {
    let Core::Case { scrut, alts } = e else { return false };
    let Core::Var(v) = &**scrut else { return false };
    let v = *v;
    let root = scope.root_of(v);
    // The alternatives whose body decides the same local again. All of them
    // must share one inner decision: one default can be expanded into one
    // alternative per uncovered constructor, all with the same body.
    let mut defaults: Vec<usize> = Vec::new();
    let mut shared: Option<(Vec<LocalId>, Vec<CAlt<Core>>)> = None;
    for (i, a) in alts.iter().enumerate() {
        // A `case v of x -> ...` alternative binds the scrutinee under a
        // fresh name, and its body's decision names that binder, not `v`.
        let own = match &a.pat {
            CPat::Var(l, _) => Some(*l),
            _ => None,
        };
        let Some(inner) = inner_case(&a.body, scope, root, own) else { continue };
        match &shared {
            None => shared = Some(inner),
            Some((binders, first)) => {
                let (more, inner_alts) = inner;
                let same = binders.len() == more.len()
                    && first.len() == inner_alts.len()
                    && first.iter().zip(&inner_alts).all(|(x, y)| {
                        x.weight == y.weight && same_pat(&x.pat, &y.pat) && alpha_eq(&x.body, &y.body)
                    });
                if !same {
                    return false;
                }
            }
        }
        defaults.push(i);
    }
    let Some((mut binders, inner)) = shared else { return false };
    if defaults.is_empty() || defaults.len() == alts.len() {
        return false;
    }
    // The default alternatives must come after every explicit one; an
    // explicit alternative after a wildcard is unreachable, and moving it
    // ahead of the inner decision would make it match.
    if let Some(last_default) = defaults.iter().copied().max() {
        if (last_default + 1..alts.len()).any(|i| !defaults.contains(&i)) {
            return false;
        }
    }
    // The outer decision must be keyed on constructor tags (a wildcard
    // default aside), the inner one on tags alone, and neither carries
    // weights: a weighted merge rescales, and the driving pass owns that
    // rule.
    for (i, a) in alts.iter().enumerate() {
        let is_default = defaults.contains(&i);
        match &a.pat {
            CPat::Con { .. } => {}
            CPat::Wild => {
                if !is_default {
                    // An explicit wildcard shadows every alternative below
                    // it, including each one the merge would keep.
                    return false;
                }
            }
            CPat::Var(l, _) => {
                if !is_default {
                    return false;
                }
                // The binder named the scrutinee inside the default body:
                // the kept alternatives name the outer local instead.
                binders.push(*l);
            }
        }
    }
    if inner.iter().any(|a| !matches!(a.pat, CPat::Con { .. })) {
        return false;
    }
    if alts.iter().any(|a| a.weight.is_some()) || inner.iter().any(|a| a.weight.is_some()) {
        return false;
    }
    let tag_of = |p: &CPat| match p {
        CPat::Con { tag, .. } => Some(*tag),
        _ => None,
    };
    let covered: Vec<usize> = alts
        .iter()
        .enumerate()
        .filter(|(i, _)| !defaults.contains(i))
        .filter_map(|(_, a)| tag_of(&a.pat))
        .collect();
    let mut seen: Vec<usize> = Vec::new();
    for a in &inner {
        let Some(tag) = tag_of(&a.pat) else { return false };
        if seen.contains(&tag) {
            return false;
        }
        seen.push(tag);
    }
    let kept: Vec<CAlt<Core>> = inner
        .into_iter()
        .filter(|a| tag_of(&a.pat).is_some_and(|tag| !covered.contains(&tag)))
        .collect();
    if kept.is_empty() {
        return false;
    }
    // The default alternatives leave the decision, so a pattern binder they
    // introduced is lost for the inner alternatives' bodies: refuse if one
    // of them reads it. (A variable default's binder is substituted above.)
    let mut lost: Vec<LocalId> = Vec::new();
    for &i in &defaults {
        if let CPat::Con { fields, .. } = &alts[i].pat {
            lost.extend(fields.iter().copied());
        }
    }
    if kept.iter().any(|a| lost.iter().any(|l| mentions(&a.body, *l))) {
        return false;
    }
    let mut out: Vec<CAlt<Core>> = Vec::with_capacity(alts.len() + kept.len());
    for (i, a) in alts.iter().enumerate() {
        if defaults.contains(&i) {
            continue;
        }
        out.push(a.clone());
    }
    for mut a in kept {
        for binder in &binders {
            subst(&mut a.body, *binder, &Core::Var(v));
        }
        out.push(a);
    }
    *e = Core::Case { scrut: scrut.clone(), alts: out };
    true
}

/// The decision a default alternative's body holds on `root`: directly,
/// or behind the alias `let` the lowering puts around a fallthrough. The
/// alias binders come back so the merged alternatives can name the outer
/// scrutinee where they named the alias. `own` is the alternative's own
/// binder for the scrutinee, when its pattern introduces one.
fn inner_case(
    body: &Core,
    scope: &Scope,
    root: LocalId,
    own: Option<LocalId>,
) -> Option<(Vec<LocalId>, Vec<CAlt<Core>>)> {
    let decision = |e: &Core, via: Option<LocalId>| match e {
        Core::Case { scrut, alts } => match &**scrut {
            Core::Var(w) if *w == root || Some(*w) == own || Some(*w) == via || scope.root_of(*w) == root => {
                Some(alts.clone())
            }
            _ => None,
        },
        _ => None,
    };
    match body {
        Core::Case { .. } => Some((Vec::new(), decision(body, None)?)),
        // `let y = x in case y of ...`: the alias names the same value, and
        // the decision usually names the alias rather than `x`.
        Core::Let(l, _, value, rest) => match &**value {
            Core::Var(w) if *w == root || Some(*w) == own || scope.root_of(*w) == root => {
                Some((vec![*l], decision(rest, Some(*l))?))
            }
            _ => None,
        },
        _ => None,
    }
}

/// Whether `local` (or an alias of it) is used in a devirtualizable position
/// inside `e`: as an application head, dictionary projection base, or field
/// projection base.
fn used_as_devirt_target(e: &Core, target: LocalId) -> bool {
    let mut aliases: HashSet<LocalId> = HashSet::new();
    aliases.insert(target);
    let mut stack = vec![e];
    while let Some(node) = stack.pop() {
        match node {
            Core::Let(l, _, value, _) => {
                if let Core::Var(v) = &**value {
                    if aliases.contains(v) {
                        aliases.insert(*l);
                    }
                }
            }
            Core::App(head, _) => {
                if matches!(&**head, Core::Var(v) if aliases.contains(v)) {
                    return true;
                }
                stack.push(head);
            }
            Core::DictProj(inner, ..) | Core::Proj(inner, _) => {
                if matches!(&**inner, Core::Var(v) if aliases.contains(v)) {
                    return true;
                }
            }
            _ => {}
        }
        stack.extend(child_slots_imm(node));
    }
    false
}

/// A decision on a local whose surrounding `let` bound a constructor
/// application reduces to the tag's alternative.
fn known_constructor(e: &mut Core, scope: &Scope, tables: &Tables) -> bool {
    let Core::Case { scrut, .. } = e else { return false };
    let scrut_is_var = matches!(&**scrut, Core::Var(_));
    // The scrutinee is a constructor application: the value a local was bound
    // to (through the alias `let`s lowering adds), a dominating `Case` arm's
    // matched constructor (`scope.case_ctor_of`), or the application itself.
    let (value, tag, args) = match &**scrut {
        Core::Var(v) => {
            if let Some(value) = scope.ctor_of(*v) {
                let Some(tag) = pure_ctor_app(value, tables) else { return false };
                (value.clone(), tag, ctor_args(value))
            } else if let Some((tag, fields)) = scope.case_ctor_of(*v) {
                (Core::Var(*v), *tag, fields.iter().map(|f| Core::Var(*f)).collect())
            } else {
                return false;
            }
        }
        // A decision on a top-level record (`case default-hooks of Hooks f g`).
        global if static_record_of(global, tables).is_some() => {
            let value = &static_record_of(global, tables).expect("checked above");
            let Some(tag) = pure_ctor_app(value, tables) else { return false };
            (value.clone(), tag, ctor_args(value))
        }
        other => {
            let Some(tag) = pure_ctor_app(other, tables) else { return false };
            (other.clone(), tag, ctor_args(other))
        }
    };
    let has_pure_ctor_field = args.iter().any(|a| !is_value(a, tables));
    // Alternatives are tried in order: a constructor alternative for
    // another tag cannot match a value of this tag, and a variable or
    // wildcard alternative matches it.
    let mut chosen: Option<Core> = None;
    let mut substs: Vec<(LocalId, Core)> = Vec::new();
    let mut let_binds: Vec<(LocalId, Class, Core)> = Vec::new();
    if let Core::Case { alts, .. } = e {
        for a in alts.iter() {
            match &a.pat {
                CPat::Con { tag: alt_tag, fields, classes } if *alt_tag == tag => {
                    if fields.len() != args.len() {
                        return false;
                    }
                    for (idx, (field, arg)) in fields.iter().zip(&args).enumerate() {
                        if is_value(arg, tables) {
                            substs.push((*field, arg.clone()));
                        } else {
                            let cls = classes.get(idx).copied().unwrap_or(Class::Obj);
                            let_binds.push((*field, cls, arg.clone()));
                        }
                    }
                    chosen = Some((*a.body).clone());
                    break;
                }
                CPat::Var(l, _) => {
                    if has_pure_ctor_field {
                        // A variable pattern needs the whole constructor block;
                        // don't duplicate a constructor carrying closures/dicts.
                        return false;
                    }
                    substs.push((*l, value.clone()));
                    chosen = Some((*a.body).clone());
                    break;
                }
                CPat::Wild => {
                    chosen = Some((*a.body).clone());
                    break;
                }
                CPat::Con { .. } => {}
            }
        }
    }
    let Some(mut body) = chosen else { return false };
    // A quotation's retained body is its own binding scope, so a
    // substitution across it is not defined here; keep the decision.
    if carries_quote(&body) {
        return false;
    }
    if !let_binds.is_empty() && scrut_is_var {
        // Only materialize pure closure/dict field bindings when at least one
        // bound field is actually used in a devirtualizable position (call
        // head, dictionary projection, or field projection).
        if !let_binds.iter().any(|(field, _, _)| used_as_devirt_target(&body, *field)) {
            return false;
        }
    }
    for (from, to) in substs {
        subst(&mut body, from, &to);
    }
    for (field, cls, arg) in let_binds.into_iter().rev() {
        body = Core::Let(field, cls, Box::new(arg), Box::new(body));
    }
    *e = body;
    true
}

/// A decision on a constructor application whose arguments are *computed*,
/// folded by rebinding the arguments as `let`s where the construction stood.
///
/// This is the half of the fold section 10.2 records as missing, and the
/// formulation that makes it unconditionally sound is not the substitution
/// one. [`known_constructor`] substitutes a field binder by an argument, which
/// requires the argument to be a value: substituting a computed argument at
/// *n* reads would run its work *n* times, and in a strict language it would
/// also move the work past whatever sits between the construction and the
/// read. Requiring the field to be read at most once rescues the second
/// objection but not the first, because a read that a nested decision skips
/// still drops the work.
///
/// So this rule does not substitute at all. It binds each argument to a fresh
/// local *at the position the construction occupied*, in the argument order,
/// and substitutes the field binders by those locals:
///
/// ```text
/// let t = Ctor a1 a2 in case t of (con k f1 f2) -> body
/// let x1 = a1 in let x2 = a2 in body[x1/f1, x2/f2]
/// ```
///
/// The order is preserved by construction: the constructor form evaluates
/// `a1`, then `a2`, then allocates, then dispatches; the folded form evaluates
/// `a1`, then `a2`, then `body`. The allocation and the dispatch are what the
/// rule deletes, and neither is observable. A field read any number of times
/// costs exactly what it cost before, because `crate::rc` counts a `let`
/// binder and a pattern binder the same way. Nothing moves, so nothing about
/// evaluation order has to be argued beyond the argument order.
///
/// The rule takes both shapes: the `let`-bound form above, which is what the
/// checker's lowering produces, and the direct form `case (Ctor a1 a2) of
/// ...`, which is what `case-of-case` produces when it scrutinizes the value an
/// inner alternative built.
///
/// It refuses when:
///
/// - the scrutinee's tag selects a variable or wildcard alternative, which
///   binds the block itself and so cannot be had without the block;
/// - the decision is weighted (removing it rescales the weight space, and the
///   driving pass owns the weighted forms);
/// - the chosen alternative carries a quotation, whose retained body is a
///   binding scope of its own;
/// - the body carries a `Release`, `Reuse` or `Drop`, which means
///   `crate::rc` has already run and the block this rule deletes has count
///   operations naming it (`Release` names the block directly);
/// - the `let`-bound form's binder is read anywhere but the decision's
///   scrutinee position, so the block has another reader;
/// - the constructor is identity-bearing (`MutCell`, a thunk or memo cell),
///   where two evaluations are two cells.
///
/// `crate::rc` runs after this pass, so the fresh `let` binders are counted
/// where they now sit: each argument is one owned binding, exactly as the
/// constructor's field was.
/// A dictionary or closure built from values: pure, and allocation only.
/// A record of functions (`Hooks (lam f) (lam g)`) and a polytype field
/// (`Cont (instdict I x)`) are made of these.
fn pure_construction(e: &Core) -> bool {
    match e {
        Core::InstDict(_, subs, _) => subs.iter().all(capture_value),
        Core::Lam { env, .. } => env.iter().all(capture_value),
        _ => false,
    }
}

/// The computed-argument fold restricted to its safe core: every computed
/// argument of the decided constructor is a dictionary or closure
/// construction over values, which is pure and allocation-only. A polytype constructor field
/// (`Cont (instdict I x)`, design/rank-n-polymorphism.md) is exactly this
/// shape, and folding it is what lets `direct-dict-call` see the
/// dictionary. This does not admit the general rule's inliner interaction:
/// the deleted constructor wraps a dictionary, which no decision reads.
fn dictionary_arguments_only(e: &Core, tables: &Tables) -> bool {
    let args = match e {
        Core::Case { scrut, .. } => match &**scrut {
            Core::App(head, args) if matches!(&**head, Core::Ctor(..)) => args,
            _ => return false,
        },
        Core::Let(x, _, value, body) => match (&**value, &**body) {
            (Core::App(head, args), Core::Case { scrut, .. })
                if matches!(&**head, Core::Ctor(..)) && matches!(&**scrut, Core::Var(v) if v == x) => args,
            _ => return false,
        },
        _ => return false,
    };
    args.iter().any(|a| !is_value(a, tables))
        && args.iter().all(|a| is_value(a, tables) || pure_construction(a))
}

fn known_constructor_computed(
    e: &mut Core,
    tables: &Tables,
    classes: &HashMap<LocalId, Class>,
    fresh: &mut Fresh,
) -> bool {
    // The two shapes, and for the `let` form the binder whose block the fold
    // deletes.
    let (args, ctor_tag, ctor_name, alts) = match &*e {
        Core::Case { scrut, alts } => match &**scrut {
            Core::App(head, args) => match &**head {
                Core::Ctor(id, _) => {
                    let Some((tag, _)) = tables.ctors.get(id.as_str()).copied() else { return false };
                    (args.clone(), tag, id.symbol().clone(), alts.clone())
                }
                _ => return false,
            },
            _ => return false,
        },
        Core::Let(x, _, value, body) => {
            // The match compiler declares the join points of a decision's
            // shared alternatives ahead of it (`let t = (a, b) in join j ...
            // in case t of ...`), so the decision is the `let`'s body past any
            // joins. A join's own body cannot read the block: the single-use
            // test below counts the whole `let` body.
            let Some(Core::Case { scrut, alts }) = decision_past_joins(body) else { return false };
            let Core::Var(v) = &**scrut else { return false };
            if v != x {
                return false;
            }
            let Core::App(head, args) = &**value else { return false };
            let Core::Ctor(id, _) = &**head else { return false };
            let Some((tag, _)) = tables.ctors.get(id.as_str()).copied() else { return false };
            // The block's only reader is the decision this rule deletes.
            if uses_of(body, *x) != 1 {
                return false;
            }
            (args.clone(), tag, id.symbol().clone(), alts.clone())
        }
        _ => return false,
    };
    // A constructor whose every argument is already a value is the plain
    // fold's population, and it fires first; requiring one computed argument
    // keeps this rule's counter honest about what it did.
    if args.iter().all(|a| is_value(a, tables)) {
        return false;
    }
    if alts.is_empty() || alts.iter().any(|a| a.weight.is_some()) {
        return false;
    }
    // The alternative the tag selects, first match in source order: a
    // constructor alternative for another tag cannot match.
    let chosen = alts.iter().find(|a| match &a.pat {
        CPat::Con { tag: t, .. } => *t == ctor_tag,
        CPat::Var(..) | CPat::Wild => true,
    });
    let Some(chosen) = chosen else { return false };
    // A variable or wildcard alternative binds the block, which is going away.
    let CPat::Con { fields: binders, classes: field_classes, .. } = &chosen.pat else {
        return false;
    };
    if binders.len() != args.len() {
        return false;
    }
    if carries_quote(&chosen.body) || carries_count_ops(&chosen.body) {
        return false;
    }
    // The identity-bearing constructors, where two evaluations are two cells.
    if is_identity_bearing(&ctor_name) {
        return false;
    }
    // Bind every argument, in order, to a fresh local of the field binder's
    // own class, and substitute the binder by it.
    let mut body = (*chosen.body).clone();
    let mut binders_out: Vec<(LocalId, Class, Core)> = Vec::with_capacity(args.len());
    for (i, (binder, arg)) in binders.iter().zip(args.into_iter()).enumerate() {
        let class = field_classes
            .get(i)
            .copied()
            .or_else(|| classes.get(binder).copied())
            .unwrap_or(Class::Raw);
        let local = fresh.local();
        subst(&mut body, *binder, &Core::Var(local));
        binders_out.push((local, concrete(class), arg));
    }
    // The `let` form keeps whatever stood between the construction and the
    // decision (the joins declared ahead of it): the chosen alternative takes
    // the decision's place, and the arguments are rebound around all of it,
    // which is where the construction evaluated them.
    let mut out = match e {
        Core::Let(_, _, _, rest) => {
            let mut rest = std::mem::replace(&mut **rest, Core::Unit);
            let decision = decision_past_joins_mut(&mut rest).expect("the decision was found above");
            *decision = body;
            rest
        }
        _ => body,
    };
    for (local, class, value) in binders_out.into_iter().rev() {
        out = Core::Let(local, class, Box::new(value), Box::new(out));
    }
    *e = out;
    true
}

/// The late sweep ([`SimplifyOptions::late_known_constructor`]): the
/// computed-argument fold and no other rule, over every unit. It is a walk of
/// its own because [`pass`] applies every rule, and a rule firing after the
/// pass cap would make the cap mean something else.
fn late_known_constructor(program: &mut Program, tables: &Tables, fresh: &mut Fresh, ticks: &mut Ticks) {
    for f in program.fns.iter_mut() {
        if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body {
            continue;
        }
        let classes = unit_classes(f);
        CURRENT.with(|c| { let mut s = c.borrow_mut(); s.clear(); s.push_str(f.id.as_str()); });
        if fresh.projection.is_some() { fresh.unit = Some(f.id.clone()); }
        let mut body = std::mem::replace(&mut f.body, Core::Unit);
        late_fold(&mut body, tables, &classes, fresh, ticks);
        f.body = body;
    }
}

/// Fold bottom up, and walk a folded node again: the arguments it rebound
/// can be constructions a decision in the chosen alternative now reads
/// directly (a tuple of tuples).
#[crate::grows_stack]
fn late_fold(e: &mut Core, tables: &Tables, classes: &HashMap<LocalId, Class>, fresh: &mut Fresh, t: &mut Ticks) {
    if let Core::App(head, _) = e {
        late_fold(head, tables, classes, fresh, t);
    }
    for slot in child_slots(e) {
        late_fold(slot, tables, classes, fresh, t);
    }
    let mut fired = false;
    for _ in 0..8 {
        if !known_constructor_computed(e, tables, classes, fresh) {
            break;
        }
        t.fire(Rule::KnownConstructorComputed);
        fired = true;
    }
    if fired {
        for slot in child_slots(e) {
            late_fold(slot, tables, classes, fresh, t);
        }
    }
}

/// The decision an expression opens with, past the joins declared ahead of it.
fn decision_past_joins(mut e: &Core) -> Option<&Core> {
    loop {
        match e {
            Core::Join { rest, .. } => e = rest,
            Core::Case { .. } => return Some(e),
            _ => return None,
        }
    }
}

/// [`decision_past_joins`], for the rewrite that replaces the decision.
fn decision_past_joins_mut(mut e: &mut Core) -> Option<&mut Core> {
    loop {
        match e {
            Core::Join { rest, .. } => e = rest,
            Core::Case { .. } => return Some(e),
            _ => return None,
        }
    }
}

/// Whether a constructor's name marks it identity bearing: a mutable cell or
/// a thunk, where two constructions are two distinct cells and no rewrite may
/// move or delete one.
fn is_identity_bearing(name: &str) -> bool {
    name == crate::core::MUTABLE_CELL || name.contains("Thunk") || name.contains("Memo")
}

/// Whether the term carries a count operation or a `Release`/`Reuse`, which
/// means `crate::rc` has already run: those nodes name binders by identity and
/// a rewrite that deletes a block must not leave them behind.
#[crate::grows_stack]
fn carries_count_ops(e: &Core) -> bool {
    if matches!(e, Core::Dup(..) | Core::Drop(..) | Core::Release(_) | Core::Reuse { .. }) {
        return true;
    }
    let mut found = false;
    visit_children(e, &mut |child| {
        if !found && carries_count_ops(child) {
            found = true;
        }
    });
    found
}

/// `proj (Some x) idx` is `x`: a record field read from a constructor
/// application whose field at that slot is a value.
///
/// The projection a constructor's own field read lowers to survives the
/// known-constructor fold whenever the fold did not reach it (the decision
/// that read the block is elsewhere, or there is none), and each one is a
/// load the block never needed. The rule requires the slot to name an actual
/// field (so the block has that word) and the field to be a value, because a
/// computed field substituted at the projection's use would move its work
/// there; that is the same condition the value-only fold states and the same
/// reason.
fn projection(e: &mut Core, scope: &Scope, tables: &Tables) -> bool {
    let Core::Proj(inner, field) = e else { return false };
    if field.access.is_some() || field.mutable {
        return false;
    }
    // A local bound to the record, or a top-level record, reads the same.
    let record: Core = match &**inner {
        Core::Var(v) => match scope.ctor_of(*v) { Some(r) => r.clone(), None => return false },
        other => match static_record_of(other, tables) { Some(r) => r, None => other.clone() },
    };
    let Core::App(head, args) = &record else { return false };
    let Core::Ctor(id, _) = &**head else { return false };
    let Some((_, fields)) = tables.ctors.get(id.as_str()).copied() else { return false };
    if fields != args.len() || field.slot >= fields {
        return false;
    }
    let Some(arg) = args.get(field.slot) else { return false };
    if !is_value(arg, tables) {
        return false;
    }
    *e = arg.clone();
    true
}

/// A field of a static top-level record: a value, or a closure that
/// captures nothing (a lambda written in the record).
fn static_field(e: &Core) -> bool {
    match e {
        Core::Lam { env, .. } => env.is_empty(),
        Core::Int(_) | Core::Wide(_) | Core::ConstBig { .. } | Core::ConstString { .. } | Core::ConstSym(_) | Core::Bool(_)
        | Core::Unit | Core::Global(..) | Core::Ctor(..) | Core::Prim(_) | Core::Foreign(_) => true,
        Core::App(head, args) => matches!(&**head, Core::Ctor(..)) && args.iter().all(static_field),
        _ => false,
    }
}

/// The copies `specialise-arguments` made, by (callee, position, shape),
/// and its budget.
#[derive(Default)]
struct SpecState {
    workers: HashSet<crate::core::InternedStr>,
    callbacks: HashSet<crate::core::InternedStr>,
    copies: HashMap<(String, usize, String), String>,
    per_callee: HashMap<String, usize>,
    made: usize,
}

/// Copies per callee and in all, and the largest body copied: specialisation
/// trades code for knowledge, and the bounds keep the trade small.
const SPEC_PER_CALLEE: usize = 6;
const SPEC_TOTAL: usize = 256;
const SPEC_MAX_NODES: usize = 4000;
const SHAPE_MAX_DEPTH: usize = 3;
const SHAPE_MAX_FREE: usize = 6;

/// What kind of static shape an argument carries (ordered by priority).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum ShapeKind {
    Func = 0,
    Ctor = 1,
    Bool = 2,
    Int = 3,
}

/// Base unit name before any `.sp<N>` or `$s<N>` specialization suffixes.
fn spec_base(name: &str) -> &str {
    let base = name.find(".sp").map_or(name, |at| &name[..at]);
    base.find("$s").map_or(base, |at| &base[..at])
}

/// A known argument's shape: a key naming what is fixed, the template that
/// rebuilds the value from parameters `LocalId(base + j)`, the free parts
/// passed for them, and their classes.
struct ArgShape {
    kind: ShapeKind,
    key: String,
    template: Core,
    free: Vec<Core>,
    classes: Vec<Class>,
}

/// Resolve a variable through the lexical static-shape map built while walking
/// a caller's `let` bindings.
fn resolve_local<'a>(e: &'a Core, env: &'a HashMap<LocalId, Core>) -> &'a Core {
    let mut cur = e;
    for _ in 0..8 {
        if let Core::Var(l) = cur {
            if let Some(next) = env.get(l) {
                cur = next;
                continue;
            }
        }
        break;
    }
    cur
}

/// The shape of an argument, when it is statically known: a unit used as a
/// value, a static record, a closure over values, a boolean/integer literal,
/// or a constructor application (nested up to `SHAPE_MAX_DEPTH`). Free parts
/// are dynamic value captures and fields; they become trailing parameters.
fn arg_shape(
    arg: &Core,
    local_env: &HashMap<LocalId, Core>,
    tables: &Tables,
    program_fns: &HashMap<String, (Vec<Class>, Vec<Class>)>,
    base: usize,
) -> Option<ArgShape> {
    #[crate::grows_stack]
    fn go(
        e: &Core,
        local_env: &HashMap<LocalId, Core>,
        tables: &Tables,
        fns: &HashMap<String, (Vec<Class>, Vec<Class>)>,
        base: usize,
        free: &mut Vec<Core>,
        classes: &mut Vec<Class>,
        depth: usize,
        from_local: bool,
        has_func: &mut bool,
        has_computed: &mut bool,
    ) -> Option<(String, Core)> {
        if depth > SHAPE_MAX_DEPTH || free.len() > SHAPE_MAX_FREE {
            return None;
        }
        let resolved = resolve_local(e, local_env);
        let from_local = from_local || !std::ptr::eq(resolved, e);
        match resolved {
            Core::Global(g, v) if tables.arity.get(g.as_str()).is_some_and(|a| *a > 0) => {
                *has_func = true;
                Some((format!("g:{}", g.symbol()), Core::Global(g.clone(), v.clone())))
            }
            Core::Global(..) | Core::App(..) if static_record_of(resolved, tables).is_some() => {
                let record = static_record_of(resolved, tables)?;
                go(&record, local_env, tables, fns, base, free, classes, depth + 1, true, has_func, has_computed)
            }
            Core::Lam { fn_id, env, classes: v } if env.iter().all(capture_value) => {
                let (params, _) = fns.get(fn_id.as_str())?;
                if free.len() + env.len() > SHAPE_MAX_FREE {
                    return None;
                }
                let mut slots = Vec::with_capacity(env.len());
                for (k, c) in env.iter().enumerate() {
                    let class = params.get(k).copied()?.subst(v);
                    if class.is_param() || matches!(class, Class::Wide) || class.is_val() {
                        return None;
                    }
                    slots.push(Core::Var(LocalId(base + free.len())));
                    free.push(c.clone());
                    classes.push(class);
                }
                *has_func = true;
                Some((format!("l:{}/{}", fn_id.symbol(), env.len()), Core::Lam { fn_id: fn_id.clone(), env: slots.into(), classes: v.clone() }))
            }
            Core::Bool(b) => Some((format!("b:{b}"), Core::Bool(*b))),
            Core::Int(n) => Some((format!("i:{n}"), Core::Int(*n))),
            Core::Ctor(c, v) if tables.ctors.get(c.as_str()).is_some_and(|(_, ar)| *ar == 0) => {
                Some((format!("c:{}", c.symbol()), Core::Ctor(c.clone(), v.clone())))
            }
            Core::App(head, args) if depth < SHAPE_MAX_DEPTH => {
                let Core::Ctor(c, v) = &**head else { return None };
                let (params, fields) = fns.get(c.as_str())?;
                let field_classes = if fields.len() == args.len() { fields } else { params };
                if field_classes.len() != args.len() {
                    return None;
                }
                let mut keys = Vec::with_capacity(args.len());
                let mut built = Vec::with_capacity(args.len());
                for (k, a) in args.iter().enumerate() {
                    let saved_free = free.len();
                    let saved_classes = classes.len();
                    let saved_func = *has_func;
                    let saved_computed = *has_computed;
                    if let Some((key, t)) = go(a, local_env, tables, fns, base, free, classes, depth + 1, from_local, has_func, has_computed) {
                        keys.push(key);
                        built.push(t);
                    } else {
                        free.truncate(saved_free);
                        classes.truncate(saved_classes);
                        *has_func = saved_func;
                        *has_computed = saved_computed;
                        let dynamic_ok = capture_value(a)
                            || (!from_local && !carries_join(a) && !carries_quote(a));
                        if dynamic_ok && free.len() < SHAPE_MAX_FREE {
                            let class = field_classes.get(k).copied()?.subst(v);
                            if class.is_param() || matches!(class, Class::Wide) || class.is_val() {
                                return None;
                            }
                            if !capture_value(a) {
                                *has_computed = true;
                            }
                            built.push(Core::Var(LocalId(base + free.len())));
                            free.push(a.clone());
                            classes.push(class);
                            keys.push("_".into());
                        } else {
                            return None;
                        }
                    }
                }
                Some((format!("c:{}({})", c.symbol(), keys.join(",")), Core::App(Box::new(Core::Ctor(c.clone(), v.clone())), built)))
            }
            _ => None,
        }
    }
    let mut free = Vec::new();
    let mut classes = Vec::new();
    let mut has_func = false;
    let mut has_computed = false;
    let (key, template) = go(arg, local_env, tables, program_fns, base, &mut free, &mut classes, 0, false, &mut has_func, &mut has_computed)?;
    if free.len() > SHAPE_MAX_FREE || (has_computed && !has_func) {
        return None;
    }
    let kind = if has_func {
        ShapeKind::Func
    } else if matches!(template, Core::Bool(_)) {
        ShapeKind::Bool
    } else if matches!(template, Core::Int(_)) {
        ShapeKind::Int
    } else {
        ShapeKind::Ctor
    };
    Some(ArgShape { kind, key, template, free, classes })
}

/// A formal embedded strictly beneath constructors on a tail edge
/// remains embedded after substitution, even for callback-bearing data.
#[crate::grows_stack]
fn grows_on_tail(term: &Core, unit: &str, position: usize) -> bool {
    fn wraps(term: &Core, formal: LocalId) -> bool {
        let mut pending = vec![term];
        while let Some(Core::App(head, fields)) = pending.pop() {
            if matches!(&**head, Core::Ctor(..)) {
                for field in fields {
                    if matches!(field, Core::Var(id) if *id == formal) {
                        return true;
                    }
                    if matches!(field, Core::App(..)) {
                        pending.push(field);
                    }
                }
            }
        }
        false
    }
    let go = |body: &Core| grows_on_tail(body, unit, position);
    match term {
        Core::Let(_, _, _, body) => go(body),
        Core::If(_, yes, no) => go(&yes.body) || go(&no.body),
        Core::Case { alts, .. } => alts.iter().any(|alt| go(&alt.body)),
        Core::App(head, args) if matches!(&**head, Core::Global(g, _) if g.as_str() == unit) => {
            args.get(position).is_some_and(|arg| wraps(arg, LocalId(position)))
        }
        _ => false,
    }
}

/// Whether a parameter is used in a way a known static shape helps:
/// - `Func`: applied, decided on, projected, or passed on unchanged by a self-call.
/// - `Ctor`: scrutinized by `Case` or projected by `Proj`.
/// - `Bool`: tested by `If`, `Case`, or a boolean primitive.
/// - `Int`: scrutinized by `Case` or used in a machine primitive (`Cmp`, `Arith`, `Bit`, `Shift`, `Neg`).
fn interesting_param(e: &Core, p: LocalId, unit: &str, position: usize, kind: ShapeKind, tables: &Tables) -> bool {
    // A constructor known only at entry buys a peeled iteration and
    // leaves a second loop for the changing case. Keep one uniform loop.
    if kind == ShapeKind::Ctor {
        let mut pending = vec![e];
        while let Some(node) = pending.pop() {
            if let Core::App(head, args) = node {
                if matches!(&**head, Core::Global(g, _) if g.symbol() == unit)
                    && !matches!(args.get(position), Some(Core::Var(x)) if *x == p)
                {
                    return false;
                }
                pending.push(head);
            }
            pending.extend(child_slots_imm(node));
        }
    }
    let mut aliases: HashSet<LocalId> = HashSet::new();
    aliases.insert(p);
    let mut stack = vec![e];
    while let Some(node) = stack.pop() {
        match node {
            Core::Let(l, _, value, _) => {
                if let Core::Var(x) = &**value {
                    if aliases.contains(x) {
                        aliases.insert(*l);
                    }
                }
            }
            Core::App(head, args) => {
                match kind {
                    ShapeKind::Func => {
                        if matches!(&**head, Core::Var(x) if aliases.contains(x)) {
                            return true;
                        }
                        if matches!(&**head, Core::Global(g, _) if g.symbol() == unit)
                            && matches!(args.get(position), Some(Core::Var(x)) if aliases.contains(x))
                        {
                            return true;
                        }
                    }
                    ShapeKind::Bool => {}
                    ShapeKind::Int => {
                        let is_int_op = matches!(
                            resolve_prim_op(head, tables),
                            Some(
                                PrimOp::Cmp { .. }
                                    | PrimOp::Arith { mode: ArithMode::Wrapping, .. }
                                    | PrimOp::Bit { .. }
                                    | PrimOp::BitNot { .. }
                                    | PrimOp::Shift { checked: false, .. }
                                    | PrimOp::Neg { mode: ArithMode::Wrapping, .. }
                            )
                        ) || matches!(
                            &**head,
                            Core::Global(g, _)
                                if g.as_str().contains("Eq_")
                                    || g.as_str().contains("Ord_")
                                    || g.as_str().contains("Add_")
                                    || g.as_str().contains("Sub_")
                                    || g.as_str().contains("Mul_")
                        );
                        if is_int_op && args.iter().any(|a| matches!(a, Core::Var(x) if aliases.contains(x))) {
                            return true;
                        }
                    }
                    ShapeKind::Ctor => {}
                }
                stack.push(head);
            }
            Core::If(cond, _, _) if kind == ShapeKind::Bool => {
                if matches!(&**cond, Core::Var(x) if aliases.contains(x)) {
                    return true;
                }
            }
            Core::Case { scrut, .. } if matches!(&**scrut, Core::Var(x) if aliases.contains(x)) => {
                return true;
            }
            Core::Proj(inner, _) if matches!(kind, ShapeKind::Func | ShapeKind::Ctor) => {
                if matches!(&**inner, Core::Var(x) if aliases.contains(x)) {
                    return true;
                }
            }
            Core::DictProj(inner, ..) if kind == ShapeKind::Func => {
                if matches!(&**inner, Core::Var(x) if aliases.contains(x)) {
                    return true;
                }
            }
            _ => {}
        }
        stack.extend(child_slots_imm(node));
    }
    false
}

/// Replace parameter pi by k fresh slots, preserving facts only about
/// surviving parameters. Shared by product unpacking and callback erasure.
fn replace_parameter_meta(f: &FnDef, pi: usize, k: usize) -> crate::core::FnMeta {
    let arity = f.params.len();
    let map_idx = |old: usize| -> Option<usize> {
        if old < pi {
            Some(old)
        } else if old > pi {
            Some(old + k - 1)
        } else {
            None
        }
    };
    crate::core::FnMeta {
        linear: f.meta.linear.iter().filter_map(|(i, m)| map_idx(*i).map(|j| (j, *m))).collect(),
        unique_params: f.meta.unique_params.iter().filter_map(|i| map_idx(*i)).collect(),
        immortal_params: f.meta.immortal_params.iter().filter_map(|i| map_idx(*i)).collect(),
        pure_arrows: f.meta.pure_arrows.iter().filter_map(|i| map_idx(*i)).collect(),
        dicts: f.meta.dicts.iter().filter_map(|(i, c)| map_idx(*i).map(|j| (j, c.clone()))).collect(),
        pure: f.meta.pure,
        prim_body: false,
        ev_noinline: f.meta.ev_noinline,
        ev_continuation: f.meta.ev_continuation,
        no_evidence_yield: f.meta.no_evidence_yield,
        contract: crate::core::FnContract {
            params: {
                let mut ps = Vec::with_capacity(arity - 1 + k);
                for j in 0..arity {
                    if j == pi {
                        for _ in 0..k {
                            ps.push(crate::core::ParamContract::default());
                        }
                    } else {
                        ps.push(f.meta.contract.params.get(j).cloned().unwrap_or_default());
                    }
                }
                ps
            },
            ..f.meta.contract.clone()
        },
        param_refinements: f
            .meta
            .param_refinements
            .iter()
            .filter_map(|(i, p)| map_idx(*i).map(|j| (j, p.clone())))
            .collect(),
    }
}

/// Redirect self-calls that pass parameter `position` through unchanged to
/// the copy, with the copy's own free-part parameters.
#[crate::grows_stack]
fn redirect_self_calls(e: &mut Core, unit: &str, arity: usize, position: usize, p: LocalId, copy: &GlobalId, free: &[Core], erase: bool) {
    if let Core::App(head, args) = e {
        if args.len() == arity && matches!(&**head, Core::Global(g, _) if g.symbol() == unit) && matches!(args.get(position), Some(Core::Var(x)) if *x == p) {
            let Core::Global(_, classes) = &**head else { unreachable!() };
            let classes = classes.clone();
            if erase { args.remove(position); } else { args[position] = Core::Unit; }
            args.extend(free.iter().cloned());
            **head = Core::Global(copy.clone(), classes);
        }
        redirect_self_calls(head, unit, arity, position, p, copy, free, erase);
    }
    for child in child_slots(e) {
        redirect_self_calls(child, unit, arity, position, p, copy, free, erase);
    }
}

/// Whether `e` can be recorded in the caller's lexical static-shape map for
/// downstream argument specialization.
#[crate::grows_stack]
fn is_bindable_shape(e: &Core, tables: &Tables) -> bool {
    match e {
        Core::Var(_) | Core::Bool(_) | Core::Int(_) => true,
        Core::Global(g, _) => tables.arity.get(g.as_str()).is_some_and(|a| *a > 0) || tables.static_records.contains_key(g.as_str()),
        Core::Ctor(c, _) => tables.ctors.get(c.as_str()).is_some_and(|(_, ar)| *ar == 0),
        Core::Lam { env, .. } => env.iter().all(capture_value),
        Core::App(head, args) => {
            matches!(&**head, Core::Ctor(c, _) if tables.ctors.contains_key(c.as_str()))
                && args.iter().all(|a| capture_value(a) || is_bindable_shape(a, tables))
        }
        _ => false,
    }
}

/// Collect candidate call sites in `e`, maintaining a lexical map of static
/// shapes bound by enclosing `let`s. Picks the highest-priority argument that
/// the callee actually inspects/calls/branches on and that passes the
/// anti-unrolling guard.
#[crate::grows_stack]
fn collect_spec_sites(
    e: &Core,
    ui: usize,
    caller_base: &str,
    candidates: &HashMap<String, &FnDef>,
    local_env: &mut HashMap<LocalId, Core>,
    tables: &Tables,
    shapes: &HashMap<String, (Vec<Class>, Vec<Class>)>,
    specs: &SpecState,
    out: &mut Vec<(usize, String, usize, ArgShape)>,
) {
    match e {
        Core::Let(l, _, value, body) => {
            collect_spec_sites(value, ui, caller_base, candidates, local_env, tables, shapes, specs, out);
            let pushed = is_bindable_shape(value, tables);
            if pushed {
                local_env.insert(*l, (**value).clone());
            }
            collect_spec_sites(body, ui, caller_base, candidates, local_env, tables, shapes, specs, out);
            if pushed {
                local_env.remove(l);
            }
            return;
        }
        Core::App(head, args) => {
            if let Core::Global(g, _) = &**head {
                if let Some(&def) = candidates.get(g.as_str()) {
                    if def.params.len() == args.len() {
                        let callee_base = spec_base(g.as_str());
                        let mut best: Option<(usize, ArgShape)> = None;
                        for (i, a) in args.iter().enumerate() {
                            if def.meta.linear.iter().any(|(k, _)| *k == i) { continue; }
                            if def.repr.params.get(i).is_some_and(|c| matches!(c, Class::Wide) || c.is_val()) { continue; }
                            if let Some(shape) = arg_shape(a, local_env, tables, shapes, args.len()) {
                                // Only specialize scalar Int/Bool shapes for Raw parameters:
                                // an Int passed to an Obj/TObj parameter is a niche sentinel
                                // for a counted sum, not an uncounted scalar.
                                if matches!(shape.kind, ShapeKind::Int | ShapeKind::Bool)
                                    && def.repr.params.get(i) != Some(&Class::Raw)
                                {
                                    continue;
                                }
                                let memoized = specs.copies.contains_key(&(g.to_string(), i, shape.key.clone()));
                                if !memoized && caller_base == callee_base && matches!(shape.kind, ShapeKind::Int | ShapeKind::Ctor) {
                                    continue;
                                }
                                if !memoized && shape.kind == ShapeKind::Func && grows_on_tail(&def.body, g.as_str(), i) {
                                    continue;
                                }
                                if !memoized && !interesting_param(&def.body, LocalId(i), &g.symbol(), i, shape.kind, tables) {
                                    continue;
                                }
                                let replace = best.as_ref().is_none_or(|(_, prev)| shape.kind < prev.kind);
                                if replace {
                                    best = Some((i, shape));
                                }
                            }
                        }
                        if let Some((i, shape)) = best {
                            out.push((ui, g.to_string(), i, shape));
                        }
                    }
                }
            }
            collect_spec_sites(head, ui, caller_base, candidates, local_env, tables, shapes, specs, out);
        }
        _ => {}
    }
    for child in child_slots_imm(e) {
        collect_spec_sites(child, ui, caller_base, candidates, local_env, tables, shapes, specs, out);
    }
}

struct SplitCand {
    arity: usize,
    interesting_func_params: Vec<bool>,
    param_classes: Vec<Class>,
}

/// Whether `target` (or an alias of it) is consumed in a way that benefits from
/// splitting a function-bearing `if` around `body`: called directly, matched,
/// projected, or passed to an eligible specialized callee.
fn used_for_func_spec(
    e: &Core,
    target: LocalId,
    candidates: &HashMap<String, SplitCand>,
) -> bool {
    let mut aliases: HashSet<LocalId> = HashSet::new();
    aliases.insert(target);
    let mut stack = vec![e];
    while let Some(node) = stack.pop() {
        match node {
            Core::Let(l, _, value, _) => {
                if let Core::Var(v) = &**value {
                    if aliases.contains(v) {
                        aliases.insert(*l);
                    }
                }
            }
            Core::App(head, args) => {
                if matches!(&**head, Core::Var(v) if aliases.contains(v)) {
                    return true;
                }
                if let Core::Global(g, _) = &**head {
                    if let Some(def) = candidates.get(g.as_str()) {
                        if def.arity == args.len() {
                            for (i, a) in args.iter().enumerate() {
                                if matches!(a, Core::Var(v) if aliases.contains(v))
                                    && def.interesting_func_params.get(i).copied().unwrap_or(false)
                                {
                                    return true;
                                }
                            }
                        }
                    }
                }
                stack.push(head);
            }
            Core::Case { scrut, .. } if matches!(&**scrut, Core::Var(v) if aliases.contains(v)) => {
                return true;
            }
            Core::Proj(inner, _) | Core::DictProj(inner, ..)
                if matches!(&**inner, Core::Var(v) if aliases.contains(v)) =>
            {
                return true;
            }
            _ => {}
        }
        stack.extend(child_slots_imm(node));
    }
    false
}

/// Split bounded `if` expressions whose branches carry statically known
/// `ShapeKind::Func` shapes (closures or records of functions) so each branch
/// exposes its static shape to `specialise-arguments` and `known-closure-call`,
/// preserving strict left-to-right evaluation order.
#[crate::grows_stack]
fn split_func_branches_in(
    e: &mut Core,
    local_env: &mut HashMap<LocalId, Core>,
    candidates: &HashMap<String, SplitCand>,
    tables: &Tables,
    shapes: &HashMap<String, (Vec<Class>, Vec<Class>)>,
    fresh: &mut Fresh,
    budget: &mut usize,
    t: &mut Ticks,
) {
    if *budget == 0 {
        return;
    }
    match e {
        Core::Let(h, _cls, value, body) => {
            split_func_branches_in(value, local_env, candidates, tables, shapes, fresh, budget, t);
            let split_ok = if *budget > 0 {
                if let Core::If(_, then_b, else_b) = &**value {
                    let both_func = arg_shape(&then_b.body, local_env, tables, shapes, 0)
                        .is_some_and(|s| s.kind == ShapeKind::Func)
                        && arg_shape(&else_b.body, local_env, tables, shapes, 0)
                            .is_some_and(|s| s.kind == ShapeKind::Func);
                    both_func
                        && nodes(body) <= 60
                        && !carries_join(body)
                        && !carries_quote(body)
                        && used_for_func_spec(body, *h, candidates)
                } else {
                    false
                }
            } else {
                false
            };
            if split_ok {
                let Core::Let(h, cls, value, body) = std::mem::replace(e, Core::Unit) else {
                    unreachable!()
                };
                let Core::If(cond, then_b, else_b) = *value else { unreachable!() };
                let mut else_body = (*body).clone();
                let mut renames: HashMap<LocalId, LocalId> = HashMap::new();
                rename_binders(&mut else_body, &mut renames, fresh);
                let h2 = fresh.local();
                subst(&mut else_body, h, &Core::Var(h2));
                let then_expr = Core::Let(h, cls, then_b.0.body, body);
                let else_expr = Core::Let(h2, cls, else_b.0.body, Box::new(else_body));
                *e = Core::If(
                    cond,
                    crate::core::CBranch(Box::new(crate::core::CBranchInner { weight: then_b.0.weight, body: Box::new(then_expr) })),
                    crate::core::CBranch(Box::new(crate::core::CBranchInner { weight: else_b.0.weight, body: Box::new(else_expr) })),
                );
                *budget -= 1;
                t.fire(Rule::SpecialiseArgument);
                if let Core::If(_, tb, eb) = e {
                    split_func_branches_in(&mut tb.body, local_env, candidates, tables, shapes, fresh, budget, t);
                    split_func_branches_in(&mut eb.body, local_env, candidates, tables, shapes, fresh, budget, t);
                }
                return;
            }
            let pushed = is_bindable_shape(value, tables);
            if pushed {
                local_env.insert(*h, (**value).clone());
            }
            split_func_branches_in(body, local_env, candidates, tables, shapes, fresh, budget, t);
            if pushed {
                local_env.remove(h);
            }
            return;
        }
        Core::App(head, args) => {
            if *budget > 0 {
                let split_pos = if let Core::Global(g, _) = &**head {
                    candidates.get(g.as_str()).and_then(|def| {
                        if def.arity != args.len() {
                            return None;
                        }
                        args.iter().enumerate().find_map(|(i, a)| {
                            let Core::If(_, then_b, else_b) = a else { return None };
                            if !def.interesting_func_params.get(i).copied().unwrap_or(false) {
                                return None;
                            }
                            let both_func = arg_shape(&then_b.body, local_env, tables, shapes, args.len())
                                .is_some_and(|s| s.kind == ShapeKind::Func)
                                && arg_shape(&else_b.body, local_env, tables, shapes, args.len())
                                    .is_some_and(|s| s.kind == ShapeKind::Func);
                            if !both_func {
                                return None;
                            }
                            let prefix_ok = (0..i).all(|j| {
                                capture_value(&args[j])
                                    || def.param_classes.get(j).is_some_and(|c| matches!(c, Class::Raw | Class::Obj | Class::TObj))
                            });
                            let tail_nodes: usize = args[i + 1..].iter().map(nodes).sum();
                            let tail_ok = tail_nodes <= 30
                                && args[i + 1..].iter().all(|a| !carries_join(a) && !carries_quote(a));
                            (prefix_ok && tail_ok).then_some((i, def.param_classes.clone()))
                        })
                    })
                } else {
                    None
                };
                if let Some((i, param_classes)) = split_pos {
                    let Core::App(head, mut args) = std::mem::replace(e, Core::Unit) else {
                        unreachable!()
                    };
                    let mut bindings: Vec<(LocalId, Class, Core)> = Vec::new();
                    for j in 0..i {
                        if !capture_value(&args[j]) {
                            let tmp = fresh.local();
                            let orig = std::mem::replace(&mut args[j], Core::Var(tmp));
                            bindings.push((tmp, param_classes[j], orig));
                        }
                    }
                    let if_arg = std::mem::replace(&mut args[i], Core::Unit);
                    let Core::If(cond, then_b, else_b) = if_arg else { unreachable!() };
                    let mut else_args = args.clone();
                    for a in &mut else_args[i + 1..] {
                        let mut renames: HashMap<LocalId, LocalId> = HashMap::new();
                        rename_binders(a, &mut renames, fresh);
                    }
                    args[i] = *then_b.0.body;
                    else_args[i] = *else_b.0.body;
                    let then_call = Core::App(head.clone(), args);
                    let else_call = Core::App(head, else_args);
                    let mut rebuilt = Core::If(
                        cond,
                        crate::core::CBranch(Box::new(crate::core::CBranchInner { weight: then_b.0.weight, body: Box::new(then_call) })),
                        crate::core::CBranch(Box::new(crate::core::CBranchInner { weight: else_b.0.weight, body: Box::new(else_call) })),
                    );
                    for (tmp, cls, val) in bindings.into_iter().rev() {
                        rebuilt = Core::Let(tmp, cls, Box::new(val), Box::new(rebuilt));
                    }
                    *e = rebuilt;
                    *budget -= 1;
                    t.fire(Rule::SpecialiseArgument);
                    split_func_branches_in(e, local_env, candidates, tables, shapes, fresh, budget, t);
                    return;
                }
            }
            split_func_branches_in(head, local_env, candidates, tables, shapes, fresh, budget, t);
        }
        _ => {}
    }
    for child in child_slots(e) {
        split_func_branches_in(child, local_env, candidates, tables, shapes, fresh, budget, t);
    }
}

/// Rule `specialise-arguments` (Tier 1 online partial evaluation / memoized
/// polyvariant call-pattern specialization): every saturated call of a unit
/// that passes a known static shape (function, closure, constructor/record,
/// boolean, or integer) where the unit inspects/calls/branches on that
/// parameter calls a memoized specialized copy of the callee.
fn specialise_arguments(program: &mut Program, tables: &mut Tables, fresh: &mut Fresh, specs: &mut SpecState, t: &mut Ticks, callbacks_only: bool) {
    let shapes: HashMap<String, (Vec<Class>, Vec<Class>)> =
        program.fns.iter().map(|f| (f.id.to_string(), (f.repr.params.clone(), f.repr.fields.clone()))).collect();
    // First split bounded `if` expressions carrying `ShapeKind::Func` shapes so
    // each branch exposes its static closure/record shape to specialization.
    if !callbacks_only {
        let mut split_budget: usize = 16;
        let make_split_cand = |f: &FnDef| -> Option<(String, SplitCand)> {
            if !(f.prim.is_none()
                && f.ctor.is_none()
                && !f.meta.prim_body
                && !f.params.is_empty()
                && nodes(&f.body) <= SPEC_MAX_NODES
                && !is_lambda_unit(&f.id.symbol()))
            {
                return None;
            }
            let interesting_func_params: Vec<bool> = (0..f.params.len())
                .map(|i| {
                    !f.meta.linear.iter().any(|(k, _)| *k == i)
                        && interesting_param(&f.body, LocalId(i), &f.id.symbol(), i, ShapeKind::Func, tables)
                })
                .collect();
            if !interesting_func_params.iter().any(|&b| b) {
                return None;
            }
            Some((
                f.id.to_string(),
                SplitCand {
                    arity: f.params.len(),
                    interesting_func_params,
                    param_classes: f.repr.params.clone(),
                },
            ))
        };
        #[cfg(not(target_os = "wasi"))]
        let cand_meta: HashMap<String, SplitCand> = {
            use rayon::prelude::*;
            program.fns.par_iter().filter_map(make_split_cand).collect()
        };
        #[cfg(target_os = "wasi")]
        let cand_meta: HashMap<String, SplitCand> =
            program.fns.iter().filter_map(make_split_cand).collect();
        if !cand_meta.is_empty() {
            for f in program.fns.iter_mut() {
                if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body || split_budget == 0 {
                    continue;
                }
                let mut local_env: HashMap<LocalId, Core> = HashMap::new();
                let mut body = std::mem::replace(&mut f.body, Core::Unit);
                CURRENT.with(|c| { let mut s = c.borrow_mut(); s.clear(); s.push_str(f.id.as_str()); });
                split_func_branches_in(&mut body, &mut local_env, &cand_meta, tables, &shapes, fresh, &mut split_budget, t);
                f.body = body;
            }
        }
    }
    let fn_index: HashMap<crate::core::InternedStr, usize> =
        program.fns.iter().enumerate().map(|(idx, f)| (f.id.symbol(), idx)).collect();
    let candidates: HashMap<String, &FnDef> = program.fns.iter()
        .filter(|f| f.prim.is_none() && f.ctor.is_none() && !f.meta.prim_body && !f.params.is_empty()
            && nodes(&f.body) <= SPEC_MAX_NODES && !is_lambda_unit(&f.id.symbol()))
        .map(|f| (f.id.to_string(), f))
        .collect();
    #[cfg(not(target_os = "wasi"))]
    let sites: Vec<(usize, String, usize, ArgShape)> = {
        use rayon::prelude::*;
        let per_unit: Vec<Vec<(usize, String, usize, ArgShape)>> = program
            .fns
            .par_iter()
            .enumerate()
            .map(|(ui, f)| {
                let mut out = Vec::new();
                if f.prim.is_none() && f.ctor.is_none() && !f.meta.prim_body {
                    let mut local_env: HashMap<LocalId, Core> = HashMap::new();
                    let caller_base = spec_base(f.id.as_str());
                    collect_spec_sites(&f.body, ui, caller_base, &candidates, &mut local_env, tables, &shapes, specs, &mut out);
                }
                out
            })
            .collect();
        let total: usize = per_unit.iter().map(|v| v.len()).sum();
        let mut flat = Vec::with_capacity(total);
        for v in per_unit {
            flat.extend(v);
        }
        flat
    };
    #[cfg(target_os = "wasi")]
    let sites: Vec<(usize, String, usize, ArgShape)> = {
        let mut sites = Vec::new();
        for (ui, f) in program.fns.iter().enumerate() {
            if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body { continue; }
            let mut local_env: HashMap<LocalId, Core> = HashMap::new();
            let caller_base = spec_base(&f.id.0);
            collect_spec_sites(&f.body, ui, caller_base, &candidates, &mut local_env, tables, &shapes, specs, &mut sites);
        }
        sites
    };
    let mut new_fns: Vec<FnDef> = Vec::new();
    let mut redirects: Vec<(usize, String, usize, String, String)> = Vec::new();
    // Reserve the last two callback slots for shapes requested more than
    // once in this round. Count before rewriting so the first caller also
    // records its capture projection, even when the next site is elsewhere.
    let mut demand = HashMap::new();
    for (_, callee, i, shape) in &sites {
        if shape.kind == ShapeKind::Func && (!callbacks_only || specs.workers.contains(callee.as_str())) {
            *demand.entry((callee.clone(), *i, shape.key.clone())).or_insert(0usize) += 1;
        }
    }
    for (ui, callee, i, shape) in sites {
        if callbacks_only && (shape.kind != ShapeKind::Func || !specs.workers.contains(callee.as_str())) {
            continue;
        }
        let key = (callee.clone(), i, shape.key.clone());
        let caller_base = spec_base(&program.fns[ui].id.symbol()).to_string();
        let callee_base = spec_base(&callee).to_string();
        let name = match specs.copies.get(&key) {
            Some(n) => n.clone(),
            None => {
                // Anti-unrolling guard: never spawn a new Int/Ctor clone from a
                // recursive self-call inside the same base function family
                // (e.g. `go (n + 1)` or `walk (Cons h t)`). Unchanged recursive
                // calls are tied by `redirect_self_calls` instead.
                if caller_base == callee_base && matches!(shape.kind, ShapeKind::Int | ShapeKind::Ctor) {
                    continue;
                }
                let count = specs.per_callee.get(&callee_base).copied().unwrap_or(0);
                if specs.made >= SPEC_TOTAL || count >= SPEC_PER_CALLEE { continue; }
                let Some(&def_idx) = fn_index.get(callee.as_str()) else { continue };
                let def = &program.fns[def_idx];
                if def.hints.inline == Some(crate::core::InlineHint::Never) || def.hints.cold {
                    continue;
                }
                // A single call site can feed multiple child edges. Reserve
                // slots for repeated shapes when the formal has at most
                // the ordinary one invocation and one forwarding use.
                if shape.kind == ShapeKind::Func && count + 2 >= SPEC_PER_CALLEE
                    // Allow an admitted worker to close a further argument.
                    && callee == callee_base
                    && demand.get(&key).copied().unwrap_or(0) < 2
                    && uses_of(&def.body, LocalId(i)) <= 2
                {
                    continue;
                }
                if def.meta.linear.iter().any(|(k, _)| *k == i) { continue; }
                if def.repr.params.get(i).is_some_and(|c| matches!(c, Class::Wide) || c.is_val()) { continue; }
                if matches!(shape.kind, ShapeKind::Int | ShapeKind::Bool)
                    && def.repr.params.get(i) != Some(&Class::Raw)
                {
                    continue;
                }
                if !interesting_param(&def.body, LocalId(i), &callee, i, shape.kind, tables) { continue; }
                let n = def.params.len();
                let copy_id = GlobalId::from_interned(format!("{callee}.sp{}", specs.made).into());
                fresh.local = fresh.local.max(n + shape.free.len());
                let mut body = def.body.clone();
                let mut renames: HashMap<LocalId, LocalId> = HashMap::new();
                CURRENT.with(|c| c.borrow_mut().clone_from(&callee));
                rename_binders(&mut body, &mut renames, fresh);
                let frees: Vec<Core> = (0..shape.free.len()).map(|j| Core::Var(LocalId(n + j))).collect();
                // Specializing the consumer can discharge the last yield
                // guard before a producer unpacked by case becomes visible.
                // Keep tracking its worker through that second clone.
                if shape.kind == ShapeKind::Func && (def.meta.ev_noinline || specs.workers.contains(&def.id.symbol()) || matches!(shape.template, Core::Global(..))) {
                    specs.workers.insert(copy_id.symbol());
                    if let Core::Global(id, _) = &shape.template {
                        specs.callbacks.insert(id.symbol());
                    }
                }
                let mut continuations = Vec::new();
                if def.meta.ev_noinline && shape.kind == ShapeKind::Func && callee == callee_base {
                    let mut budget = 128;
                    closed_loop::rejoin_continuations(&mut body, &candidates, fresh, &mut continuations, &mut budget);
                }
                // Only saturated calls are redirected. A closed callback has
                // no dynamic fields, and dropping it leaves evaluation of all
                // remaining operands in order. Never turn a function into a CAF.
                let erase = shape.kind == ShapeKind::Func && shape.free.is_empty()
                    && n > 1 && i >= def.repr.dictionary_values.len();
                redirect_self_calls(&mut body, &callee, n, i, LocalId(i), &copy_id, &frees, erase);
                let bound = fresh.local();
                subst(&mut body, LocalId(i), &Core::Var(bound));
                let class = def.repr.params.get(i).copied().unwrap_or(Class::Obj);
                let body = Core::Let(bound, class, Box::new(shape.template.clone()), Box::new(body));
                let mut copy = def.clone();
                copy.id = copy_id.clone();
                copy.body = body;
                if erase {
                    copy.params.remove(i);
                    copy.repr.params.remove(i);
                    if i < copy.repr.value_params.len() {
                        copy.repr.value_params.remove(i);
                    }
                    copy.meta = replace_parameter_meta(def, i, 0);
                    // The old slot is dead after substitution. Shift low to
                    // high so a replacement is never substituted again.
                    for j in i + 1..n {
                        subst(&mut copy.body, LocalId(j), &Core::Var(LocalId(j - 1)));
                    }
                } else {
                    for j in 0..shape.free.len() { copy.params.push(format!("v{}", n + j)); }
                    copy.repr.params[i] = Class::Raw;
                    copy.repr.params.extend(shape.classes.iter().copied());
                    if let Some(c) = copy.meta.contract.params.get_mut(i) {
                        *c = Default::default();
                    }
                    if copy.meta.contract.params.len() == n {
                        copy.meta.contract.params.resize_with(copy.params.len(), Default::default);
                    }
                    copy.meta.linear.retain(|(k, _)| *k != i);
                    copy.meta.unique_params.retain(|k| *k != i);
                    copy.meta.immortal_params.retain(|k| *k != i);
                    copy.meta.dicts.retain(|(k, _)| *k != i);
                    copy.meta.pure_arrows.retain(|k| *k != i);
                }
                if let Some(projection) = fresh.projection.as_deref_mut() {
                    for j in 0..n {
                        if j != i {
                            renames.insert(LocalId(j), LocalId(if erase && j > i { j - 1 } else { j }));
                        }
                    }
                    renames.insert(LocalId(i), bound);
                    projection.project_unit(&def.id, &copy.id, copy.params.len(), &renames);
                    for (id, locals) in continuations {
                        projection.copy_locals(&id, &copy.id, &locals);
                    }
                    if matches!(shape.kind, ShapeKind::Int | ShapeKind::Bool) {
                        projection.mark_dead_scalar_parameter(&copy, i, bound);
                    }
                }
                tables.arity.insert(copy_id.to_string(), copy.params.len());
                tables.params.insert(copy_id.to_string(), copy.repr.params.clone());
                specs.copies.insert(key, copy_id.to_string());
                *specs.per_callee.entry(callee_base).or_default() += 1;
                specs.made += 1;
                new_fns.push(copy);
                copy_id.to_string()
            }
        };
        if let Some(projection) = fresh.projection.as_deref_mut() {
            let n = candidates[&callee].params.len();
            let target = GlobalId::from_interned(name.clone().into());
            for (j, expression) in shape.free.iter().enumerate() {
                projection.meet_capture(&target, LocalId(n + j), &program.fns[ui].id, expression);
            }
        }
        redirects.push((ui, callee, i, shape.key, name));
    }
    // The target arity records whether a closed callback slot was erased.
    for (ui, callee, i, key, name) in redirects {
        let f = &mut program.fns[ui];
        let mut body = std::mem::replace(&mut f.body, Core::Unit);
        let mut local_env: HashMap<LocalId, Core> = HashMap::new();
        rewrite_sites(&mut body, &callee, i, &key, &name, &mut local_env, tables, &shapes, fresh, t);
        f.body = body;
    }
    program.fns.extend(new_fns);
}

#[crate::grows_stack]
fn rewrite_sites(
    e: &mut Core,
    callee: &str,
    i: usize,
    key: &str,
    name: &str,
    local_env: &mut HashMap<LocalId, Core>,
    tables: &Tables,
    shapes: &HashMap<String, (Vec<Class>, Vec<Class>)>,
    fresh: &mut Fresh,
    t: &mut Ticks,
) {
    match e {
        Core::Let(l, _, value, body) => {
            rewrite_sites(value, callee, i, key, name, local_env, tables, shapes, fresh, t);
            let pushed = is_bindable_shape(value, tables);
            if pushed {
                local_env.insert(*l, (**value).clone());
            }
            rewrite_sites(body, callee, i, key, name, local_env, tables, shapes, fresh, t);
            if pushed {
                local_env.remove(l);
            }
            return;
        }
        Core::App(head, args) => {
            let hit = match &**head {
                Core::Global(g, classes) if g.symbol() == callee && tables.arity.get(callee) == Some(&args.len()) => args
                    .get(i)
                    .and_then(|a| arg_shape(a, local_env, tables, shapes, args.len()))
                    .filter(|shape| shape.key == key)
                    .map(|shape| (shape, classes.clone())),
                _ => None,
            };
            if let Some((mut shape, classes)) = hit {
                let has_computed_free = shape.free.iter().any(|a| !capture_value(a));
                let has_computed_tail = args[i + 1..].iter().any(|a| !capture_value(a));
                if has_computed_free && has_computed_tail {
                    // Preserve strict left-to-right evaluation order when a
                    // dynamic constructor field moves past trailing arguments:
                    // evaluate args[0..i], then shape.free, then args[i+1..].
                    let param_classes = shapes.get(callee).map(|(p, _)| p.as_slice());
                    let hoistable = param_classes.is_some_and(|ps| {
                        ps.len() == args.len()
                            && args.iter().enumerate().all(|(j, a)| {
                                j == i
                                    || capture_value(a)
                                    || matches!(ps[j], Class::Raw | Class::Obj | Class::TObj)
                            })
                    });
                    if hoistable {
                        let ps = param_classes.expect("checked");
                        let mut bindings: Vec<(LocalId, Class, Core)> = Vec::new();
                        for j in 0..i {
                            if !capture_value(&args[j]) {
                                let tmp = fresh.local();
                                let orig = std::mem::replace(&mut args[j], Core::Var(tmp));
                                bindings.push((tmp, ps[j], orig));
                            }
                        }
                        for (k, free_arg) in shape.free.iter_mut().enumerate() {
                            if !capture_value(free_arg) {
                                let tmp = fresh.local();
                                let orig = std::mem::replace(free_arg, Core::Var(tmp));
                                bindings.push((tmp, shape.classes[k], orig));
                            }
                        }
                        for j in (i + 1)..args.len() {
                            if !capture_value(&args[j]) {
                                let tmp = fresh.local();
                                let orig = std::mem::replace(&mut args[j], Core::Var(tmp));
                                bindings.push((tmp, ps[j], orig));
                            }
                        }
                        args[i] = Core::Unit;
                        args.extend(shape.free);
                        **head = Core::Global(GlobalId::from_interned(name.to_string().into()), classes);
                        t.fire(Rule::SpecialiseArgument);
                        for (_, _, val) in &mut bindings {
                            rewrite_sites(val, callee, i, key, name, local_env, tables, shapes, fresh, t);
                        }
                        let mut rebuilt = std::mem::replace(e, Core::Unit);
                        for (tmp, cls, val) in bindings.into_iter().rev() {
                            rebuilt = Core::Let(tmp, cls, Box::new(val), Box::new(rebuilt));
                        }
                        *e = rebuilt;
                        return;
                    }
                } else {
                    if tables.arity.get(name) == Some(&(args.len() - 1)) {
                        debug_assert!(shape.free.is_empty());
                        args.remove(i);
                    } else {
                        args[i] = Core::Unit;
                    }
                    args.extend(shape.free);
                    **head = Core::Global(GlobalId::from_interned(name.to_string().into()), classes);
                    t.fire(Rule::SpecialiseArgument);
                }
            }
            rewrite_sites(head, callee, i, key, name, local_env, tables, shapes, fresh, t);
        }
        _ => {}
    }
    for child in child_slots(e) {
        rewrite_sites(child, callee, i, key, name, local_env, tables, shapes, fresh, t);
    }
}

/// The record a top-level static-record unit evaluates to, when `e` reads
/// it (`default-hooks`, as a value or as its nullary call).
fn static_record_of(e: &Core, tables: &Tables) -> Option<Core> {
    match e {
        Core::Global(g, _) => tables.static_records.get(g.as_str()).cloned(),
        Core::App(head, args) if args.is_empty() => match &**head {
            Core::Global(g, _) => tables.static_records.get(g.as_str()).cloned(),
            _ => None,
        },
        _ => None,
    }
}

/// Rule `closed-lambda`: a closure that captures nothing is its unit used
/// as a value, `lam f []` is `f`. Code generation gives that a static
/// closure, so the allocation goes, and a record built of such closures is
/// a record of values, which `known-constructor` folds.
fn closed_lambda(e: &mut Core, arity: &HashMap<String, usize>) -> bool {
    let Core::Lam { fn_id, env, classes } = &*e else { return false };
    // A unit reference names the function value only for a unit that takes
    // a parameter: a zero-arity unit's reference *is* its evaluation, so a
    // closure whose every parameter is erased (`I64 %0 -> Int`) stays a
    // closure, applied later with no words.
    if !env.is_empty() || !arity.get(fn_id.as_str()).is_some_and(|n| *n > 0) {
        return false;
    }
    *e = Core::Global(fn_id.clone(), classes.to_vec());
    true
}

#[crate::grows_stack]
fn close_lambdas(e: &mut Core, arity: &HashMap<String, usize>) {
    if closed_lambda(e, arity) {
        return;
    }
    if let Core::App(_, args) = e {
        for a in args { close_lambdas(a, arity); }
    }
}

/// Rule `known-closure-call`: `(lam f c1 .. cm) a1 .. an` with `m + n` the
/// unit's arity is the direct call `f c1 .. cm a1 .. an`, whether the
/// closure is built in place or bound to a local. The captures are values,
/// so reading them at the call reads what the closure saved. This is what a
/// record-of-functions field becomes once its record is known, and the call
/// is then the inliner's to take.
fn known_closure_call(e: &mut Core, scope: &Scope, tables: &Tables) -> bool {
    let Core::App(head, args) = &*e else { return false };
    let resolved_head: Core = match &**head {
        Core::Var(l) => match scope.lams.get(&scope.root_of(*l)) {
            Some(lam) => lam.clone(),
            None => return false,
        },
        Core::Lam { .. } => (**head).clone(),
        Core::Proj(inner, field) if field.access.is_none() && !field.mutable => {
            let record = match &**inner {
                Core::Var(v) => match scope.ctor_of(*v) {
                    Some(r) => r.clone(),
                    None => return false,
                },
                other => match static_record_of(other, tables) {
                    Some(r) => r,
                    None => (**inner).clone(),
                },
            };
            let Core::App(ctor_head, ctor_args) = &record else { return false };
            let Core::Ctor(id, _) = &**ctor_head else { return false };
            let Some((_, arity)) = tables.ctors.get(id.as_str()).copied() else { return false };
            if arity != ctor_args.len() || field.slot >= arity {
                return false;
            }
            ctor_args[field.slot].clone()
        }
        _ => return false,
    };
    match resolved_head {
        Core::Lam { fn_id, env, classes } => {
            if !env.iter().all(capture_value) {
                return false;
            }
            let Some(arity) = tables.arity.get(fn_id.as_str()).copied() else { return false };
            if arity != env.len() + args.len() || args.is_empty() {
                return false;
            }
            let Core::App(_, args) = e else { unreachable!() };
            let mut all = env.into_vec();
            all.extend(std::mem::take(args));
            *e = Core::App(Box::new(Core::Global(fn_id, classes.into_vec())), all);
            true
        }
        Core::Global(fn_id, classes) if matches!(&**head, Core::Proj(..)) => {
            let Some(arity) = tables.arity.get(fn_id.as_str()).copied() else { return false };
            if arity != args.len() || args.is_empty() {
                return false;
            }
            let Core::App(_, args) = e else { unreachable!() };
            let all = std::mem::take(args);
            *e = Core::App(Box::new(Core::Global(fn_id, classes)), all);
            true
        }
        _ => false,
    }
}

/// Whether a unit is a hoisted lambda (`M.f.lam3`, `M.f.lam3@RO`).
fn is_lambda_unit(name: &str) -> bool {
    let base = crate::repr::base_unit(name);
    base.rsplit('.').next().is_some_and(|last| {
        last.strip_prefix("lam").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    })
}

/// Rule `contify` (Kennedy, "Compiling with Continuations, Continued";
/// Maurer et al., "Compiling without Continuations", PLDI 2017):
///
/// `let k = lam f (e1 .. em) in body`, where every occurrence of `k` in
/// `body` is a saturated call `k a1 .. an` in tail position, becomes
///
/// `join j (c1 .. cm p1 .. pn) = body_f[env := c1 .. cm, params := p1 .. pn] in body[k a := jump j e a]`.
///
/// Every call of `k` was the last thing its path did, so jumping to the
/// join's block computes the same value without allocating the closure or
/// making an indirect call. The captures must be values (locals, literals,
/// unit references), so nothing is evaluated twice or moved past an effect.
/// A captured local becomes a leading join parameter that every jump
/// passes (literals and unit references are put in place): reference
/// counting reads a join body's free locals as borrowed and keeps them live
/// nowhere, so the join must be closed over counted locals, as the lambda
/// unit was.
fn contify(e: &mut Core, tables: &Tables, fresh: &mut Fresh, inside: &[String]) -> Option<String> {
    let Core::Let(k, _, value, body) = &*e else { return None };
    let Core::Lam { fn_id, env, .. } = &**value else { return None };
    if inside.iter().any(|x| x == fn_id.as_str()) {
        return None;
    }
    let (classes, unit_body) = tables.lambdas.get(fn_id.as_str())?;
    if classes.len() < env.len() || !env.iter().all(capture_value) || carries_join(unit_body) {
        return None;
    }
    let arity = classes.len() - env.len();
    if arity == 0 {
        return None;
    }
    match tail_calls(body, *k, arity, true) {
        Some(n) if n > 0 => {}
        _ => return None,
    }
    let k = *k;
    let lam = fn_id.symbol().clone();
    let mut copy = unit_body.clone();
    let mut renames: HashMap<LocalId, LocalId> = HashMap::new();
    rename_binders(&mut copy, &mut renames, fresh);
    fresh.copied(fn_id, &renames);
    // A captured local becomes a join parameter that every jump passes,
    // rather than a free variable of the join body: reference counting
    // runs after this pass and reads a jump's arguments as its uses, so a
    // counted capture read only inside the join would be dropped before the
    // jump that needs it. A literal or a unit reference carries no count and
    // is put in place.
    let mut params: Vec<(LocalId, crate::core::Class)> = Vec::new();
    let mut passed: Vec<Core> = Vec::new();
    let mut captures: Vec<Core> = Vec::with_capacity(env.len());
    for (i, c) in env.iter().enumerate() {
        if matches!(c, Core::Var(_)) {
            let p = fresh.local();
            params.push((p, classes[i]));
            passed.push(c.clone());
            captures.push(Core::Var(p));
            if let (Some(projection), Some(target)) = (fresh.projection.as_deref_mut(), fresh.unit.as_ref()) {
                projection.meet_capture(target, p, target, c);
            }
        } else {
            captures.push(c.clone());
        }
    }
    let own: Vec<(LocalId, crate::core::Class)> =
        classes[env.len()..].iter().map(|c| (fresh.local(), *c)).collect();
    // Parameters first become fresh locals, then the captures are put in:
    // the unit's parameter numbers collide with the caller's own locals.
    let staged: Vec<LocalId> = (0..env.len()).map(|_| fresh.local()).collect();
    for (i, s) in staged.iter().enumerate() {
        subst(&mut copy, LocalId(i), &Core::Var(*s));
    }
    for (j, (p, _)) in own.iter().enumerate() {
        subst(&mut copy, LocalId(env.len() + j), &Core::Var(*p));
        fresh.copied_local(fn_id, LocalId(env.len() + j), *p);
    }
    for (s, capture) in staged.iter().zip(captures.iter()) {
        subst(&mut copy, *s, capture);
    }
    params.extend(own);
    let id = fresh.join();
    let Core::Let(_, _, _, body) = std::mem::replace(e, Core::Unit) else { unreachable!() };
    let mut rest = *body;
    jumpify(&mut rest, k, id, &passed, true);
    *e = Core::Join { id, params: params.into(), body: Box::new(copy), rest: Box::new(rest) };
    Some(lam.to_string())
}

/// A closure capture `contify` may read where the closure stood.
fn capture_value(e: &Core) -> bool {
    matches!(e, Core::Var(_) | Core::Int(_) | Core::Wide(_) | Core::Bool(_) | Core::Unit | Core::Global(..) | Core::ConstSym(_) | Core::ConstString { .. })
}

/// The number of occurrences of `k` in `e` when every one is a saturated
/// call `k a1 .. a_arity` in tail position (the join point positions of
/// [`Core::Join`]), and `None` when any occurrence is anything else.
#[crate::grows_stack]
fn tail_calls(e: &Core, k: LocalId, arity: usize, tail: bool) -> Option<usize> {
    let sum = |parts: &[(&Core, bool)]| -> Option<usize> {
        let mut n = 0;
        for (part, t) in parts { n += tail_calls(part, k, arity, *t)?; }
        Some(n)
    };
    match e {
        Core::Var(x) => if *x == k { None } else { Some(0) },
        Core::App(head, args) => {
            let mut n = 0;
            for a in args { n += tail_calls(a, k, arity, false)?; }
            match &**head {
                Core::Var(x) if *x == k => if tail && args.len() == arity { Some(n + 1) } else { None },
                other => Some(n + tail_calls(other, k, arity, false)?),
            }
        }
        Core::Let(_, _, v, b) => sum(&[(v, false), (b, tail)]),
        Core::If(c, a, b) => sum(&[(c, false), (&a.body, tail), (&b.body, tail)]),
        Core::Case { scrut, alts } => {
            let mut n = tail_calls(scrut, k, arity, false)?;
            for alt in alts { n += tail_calls(&alt.body, k, arity, tail)?; }
            Some(n)
        }
        // A call inside an inner join's body would become a jump that passes
        // the captures from inside that body, leaving them free there, and
        // reference counting reads a join body's free locals as borrowed and
        // keeps them live nowhere: only the continuation may call `k`.
        Core::Join { body, rest, .. } => if mentions_local(body, k) { None } else { tail_calls(rest, k, arity, tail) },
        // A quotation's retained body is a scope of its own.
        Core::Quote { .. } | Core::DeclsQuote { .. } => if mentions_local(e, k) { None } else { Some(0) },
        other => {
            let mut n = 0;
            for child in child_slots_imm(other) { n += tail_calls(child, k, arity, false)?; }
            Some(n)
        }
    }
}

fn mentions_local(e: &Core, k: LocalId) -> bool {
    let mut found = false;
    let mut stack = vec![e];
    while let Some(node) = stack.pop() {
        if matches!(node, Core::Var(x) if *x == k) { found = true; break; }
        if let Core::App(head, _) = node { stack.push(head); }
        if let Core::Quote { holes, body, .. } = node {
            stack.extend(holes.iter());
            if let Some(b) = body { stack.push(b); }
        }
        stack.extend(child_slots_imm(node));
    }
    found
}

/// Replace every tail call of `k` by a jump to `id` ([`tail_calls`] has
/// established that no other occurrence exists).
#[crate::grows_stack]
fn jumpify(e: &mut Core, k: LocalId, id: JoinId, passed: &[Core], tail: bool) {
    if tail {
        if let Core::App(head, args) = e {
            if matches!(&**head, Core::Var(x) if *x == k) {
                let mut all = passed.to_vec();
                all.append(args);
                *e = Core::Jump { id, args: all };
                return;
            }
        }
    }
    match e {
        Core::Let(_, _, _, b) => jumpify(b, k, id, passed, tail),
        Core::If(_, a, b) => { jumpify(&mut a.body, k, id, passed, tail); jumpify(&mut b.body, k, id, passed, tail); }
        Core::Case { alts, .. } => for alt in alts { jumpify(&mut alt.body, k, id, passed, tail) },
        Core::Join { rest, .. } => jumpify(rest, k, id, passed, tail),
        _ => {}
    }
}

/// `dictproj (instdict I c1 .. cm) idx` applied to the method's remaining
/// arity calls the method unit directly, with the dictionary's captures as
/// its leading arguments: a method unit's parameters are the instance's
/// subdictionaries (or, for a polytype family's anonymous instance, its
/// captured locals) followed by the method's own. The dictionary may be
/// built in place or bound to a local by an enclosing `let`. Its captures
/// must be values, so reading them at the call reads what the dictionary
/// would have saved (design/rank-n-polymorphism.md section 4: this is what
/// makes a known continuation-passing polymorphic value cost a direct call).
fn direct_dict_call(e: &mut Core, scope: &Scope, tables: &Tables) -> bool {
    let replacement = {
        let Core::App(head, args) = &*e else { return false };
        let Core::DictProj(dict, idx, _, _) = &**head else { return false };
        let built = match &**dict {
            Core::Var(l) => match scope.dicts.get(&scope.root_of(*l)).or_else(|| scope.dicts.get(l)) {
                Some(d) => d,
                None => return false,
            },
            other => other,
        };
        let Core::InstDict(inst, subs, _) = built else { return false };
        let Some((subdicts, methods)) = tables.instances.get(inst.as_str()) else { return false };
        if *subdicts != subs.len() || !subs.iter().all(capture_value) {
            return false;
        }
        let Some(method) = methods.get(*idx) else { return false };
        let Some(arity) = tables.arity.get(method.as_str()).copied() else { return false };
        // A strict slot (arity equal to the captures) holds a value the
        // dictionary computed once; only a closure slot is a call.
        if arity <= subs.len() || arity != subs.len() + args.len() {
            return false;
        }
        (method.clone(), subs.clone())
    };
    if let Core::App(_, args) = e {
        let (method, subs) = replacement;
        let mut all = subs.into_vec();
        all.extend(std::mem::take(args));
        *e = Core::App(Box::new(Core::Global(method, Vec::new())), all);
        return true;
    }
    false
}

/// `let f = g a b in f c` with `g`'s arity exactly the combined count
/// becomes `g a b c`: one saturated direct call instead of a closure record
/// built to be applied once and released.
///
/// The shape is what a source partial application lowers to, and each site
/// it fires on removes a closure block, the `__apply` that consumed it and
/// the stub's ownership sequence (dup every saved word, branch on
/// uniqueness, free or decrement). On the compiler's own source the census
/// finds the shape under-applied at 9 sites, of which 5 apply it exactly
/// once in head position; the toolkit has 1. The rule is small because the
/// population is: it is here for the sites that exist, not for a general
/// arity optimisation.
///
/// Four conditions, each of which a refusal test pins:
///
/// - The value is an application whose head is a unit with a known arity
///   (`Global` or `Prim`). A dynamic head has no arity to saturate to.
/// - The value is under-applied (`given < arity`). A saturated or
///   over-applied value is already a direct call, and a call site that
///   supplied too much is handled by the over-application split below.
/// - The binder is read exactly once, and that read is on the spine (not
///   under a decision, an `If` branch or a join body). Substituting moves
///   the value's work to its read, so a read that may not happen would drop
///   the work, and a read in a join body runs once per jump.
/// - The single read is an application's head. Any other position wants the
///   value, not the call, so the closure has to exist.
///
/// Computed saved arguments remain strict bindings where the partial
/// application stood, in their original order. Only their local values
/// move to the saturated call: moving the computations across an intervening
/// write would change what a later argument observes. Their classes come
/// from the callee's instantiated parameter representations; if a computed
/// argument has no published class, the rule refuses the merge.
///
/// Over-application stops at saturation: `let f = g a in f b c` with `g`'s
/// arity 2 becomes `(g a b) c`, so the closure record and its stub call go
/// and the excess stays applied to the result exactly as before. Fewer than
/// the arity after the merge is a partial application still, which needs the
/// closure, so the rule refuses it.
fn saturate_partial(
    e: &mut Core,
    occ: &HashMap<LocalId, Occ>,
    tables: &Tables,
    fresh: &mut Fresh,
) -> bool {
    // Direct nested application:
    // 0. Saturated call to a nullary point-free wrapper (`add-ten x` where
    //    `add-ten = add-pair 10`) unfolds directly into `add-pair 10 x`.
    // 1. `(g a b) c` for a known unit/prim `g` merges directly into `g a b c`.
    // 2. `(f a) b` for an unknown closure `f` with pure-value `b` batches into
    //    `f a b`, so codegen emits one `@__apply(f, N, argv)` instead of N
    //    chained 1-arg `@__apply` calls.
    if let Core::App(outer_head, extra) = e {
        if !extra.is_empty() {
            let wrapper_name = match &**outer_head {
                Core::Global(w, _) => Some(w.as_str()),
                Core::App(inner, empty) if empty.is_empty() => match &**inner {
                    Core::Global(w, _) => Some(w.as_str()),
                    _ => None,
                },
                _ => None,
            };
            if let Some(wrapper_body) = wrapper_name.and_then(|w| tables.static_wrappers.get(w)) {
                if let Core::App(inner_head, given) = wrapper_body {
                    let arity = match &**inner_head {
                        Core::Global(id, _) => tables.arity.get(id.as_str()).copied(),
                        _ => None,
                    };
                    if let Some(arity) = arity {
                        if given.len() + extra.len() >= arity {
                            let take = arity - given.len();
                            if extra.len() == take || extra[take..].iter().all(|a| is_value(a, tables)) {
                                let Core::App(_, mut extra) = std::mem::replace(e, Core::Unit) else { unreachable!() };
                                let mut merged = given.clone();
                                merged.extend(extra.drain(..take));
                                let call = Core::App(inner_head.clone(), merged);
                                *e = if extra.is_empty() {
                                    call
                                } else {
                                    Core::App(Box::new(call), extra)
                                };
                                return true;
                            }
                        }
                    }
                }
            }
        }
        if let Core::App(inner_head, given) = &**outer_head {
            let arity = match &**inner_head {
                Core::Global(id, _) => tables.arity.get(id.as_str()).copied(),
                Core::Prim(op) => Some(op.arity()),
                Core::Ctor(id, _) => tables.ctors.get(id.as_str()).map(|(_, a)| *a),
                _ => None,
            };
            if let Some(arity) = arity {
                if !extra.is_empty()
                    && given.len() < arity
                    && given.len() + extra.len() >= arity
                    && given.iter().all(|a| is_value(a, tables))
                {
                    let take = arity - given.len();
                    if extra.len() == take || extra[take..].iter().all(|a| is_value(a, tables)) {
                        let Core::App(outer_head, mut extra) = std::mem::replace(e, Core::Unit) else { unreachable!() };
                        let Core::App(inner_head, mut given) = *outer_head else { unreachable!() };
                        given.extend(extra.drain(..take));
                        let call = Core::App(inner_head, given);
                        *e = if extra.is_empty() {
                            call
                        } else {
                            Core::App(Box::new(call), extra)
                        };
                        return true;
                    }
                }
            } else if !matches!(&**inner_head, Core::Global(..) | Core::Prim(_) | Core::Ctor(..))
                && !extra.is_empty()
                && extra.iter().all(|a| is_value(a, tables))
            {
                let Core::App(outer_head, extra) = std::mem::replace(e, Core::Unit) else { unreachable!() };
                let Core::App(inner_head, mut given) = *outer_head else { unreachable!() };
                given.extend(extra);
                *e = Core::App(inner_head, given);
                return true;
            }
        }
    }
    let Core::Let(l, class, value, body) = e else { return false };
    let count = occ.get(l).copied().unwrap_or_default();
    if !matches!(count.uses, 1 | 2) || count.in_join {
        return false;
    }
    let Core::App(head, given) = &**value else { return false };
    let (arity, params) = match &**head {
        Core::Global(id, classes) => (
            tables.arity.get(id.as_str()).copied(),
            tables.params.get(id.as_str()).map(|params| params.iter().map(|c| c.subst(classes)).collect::<Vec<_>>()),
        ),
        Core::Prim(op) => (Some(op.arity()), Some(crate::codegen::prim_param_classes(*op))),
        _ => return false,
    };
    let Some(arity) = arity else { return false };
    if given.len() >= arity {
        return false;
    }
    // Two exclusive uses of a proper prefix. Only move already
    // evaluated captures. The other branch keeps the original let,
    // including its class, so it may publish or retain the closure.
    if count.uses == 2 {
        let Core::If(cond, _, _) = &**body else { return false };
        if given.is_empty() || !given.iter().all(|arg| matches!(arg,
            Core::Var(_) | Core::Int(_) | Core::ConstBig { .. } | Core::Bool(_) | Core::Unit
        ))
            || mentions(cond, *l) || carries_quote(body)
        {
            return false;
        }
        let Core::If(_, yes, no) = &mut **body else { unreachable!() };
        if uses_of(&yes.body, *l) != 1 || uses_of(&no.body, *l) != 1 {
            return false;
        }
        let fuse = |arm: &Core| {
            if !spine_only(arm, *l, true) { return None; }
            let mut merged = arm.clone();
            merge_in_head(&mut merged, *l, head, given, arity).then_some(merged)
        };
        let (direct, saved, merged) = match (fuse(&yes.body), fuse(&no.body)) {
            (Some(call), None) => (yes, no, call),
            (None, Some(call)) => (no, yes, call),
            _ => return false,
        };
        direct.0.body = Box::new(merged);
        let rest = std::mem::replace(&mut saved.0.body, Box::new(Core::Unit));
        saved.0.body = Box::new(Core::Let(*l, *class, value.clone(), rest));
        *e = std::mem::replace(&mut **body, Core::Unit);
        return true;
    }
    // The partial closure can move to its single unconditional read once
    // every saved computation remains bound at the closure's old position.
    if !spine_only(body, *l, true) {
        return false;
    }
    let mut given = given.clone();
    let mut bindings = Vec::new();
    for (index, argument) in given.iter_mut().enumerate() {
        if is_value(argument, tables) { continue; }
        let Some(class) = params.as_ref().and_then(|params| params.get(index)).copied() else { return false };
        let local = fresh.local();
        bindings.push((local, class, std::mem::replace(argument, Core::Var(local))));
    }
    let mut body = (**body).clone();
    if !merge_in_head(&mut body, *l, head, &given, arity) {
        return false;
    }
    for (local, class, value) in bindings.into_iter().rev() {
        body = Core::Let(local, class, Box::new(value), Box::new(body));
    }
    *e = body;
    true
}

/// Replace the one application whose head is `l` with the merged call: the
/// value's own arguments followed by the arguments that application
/// supplied, up to the callee's arity. Arguments beyond it stay applied to
/// the result. Answers `false` without touching `e` when the read is not in
/// head position or the merge would not reach saturation.
#[crate::grows_stack]
fn merge_in_head(e: &mut Core, l: LocalId, function: &Core, given: &[Core], arity: usize) -> bool {
    match e {
        Core::App(head, args) => {
            if matches!(&**head, Core::Var(x) if *x == l) {
                let total = given.len() + args.len();
                if total < arity {
                    return false;
                }
                let take = arity - given.len();
                let mut merged: Vec<Core> = given.to_vec();
                merged.extend(args.drain(..take));
                let call = Core::App(Box::new(function.clone()), merged);
                *e = if args.is_empty() {
                    call
                } else {
                    Core::App(Box::new(call), std::mem::take(args))
                };
                return true;
            }
            if merge_in_head(head, l, function, given, arity) {
                return true;
            }
            for a in args {
                if merge_in_head(a, l, function, given, arity) {
                    return true;
                }
            }
            false
        }
        Core::Let(_, _, value, body) => {
            if merge_in_head(value, l, function, given, arity) {
                return true;
            }
            merge_in_head(body, l, function, given, arity)
        }
        _ => {
            for slot in child_slots(e) {
                if merge_in_head(slot, l, function, given, arity) {
                    return true;
                }
            }
            false
        }
    }
}

/// Patterns of two alternatives that share a default: same tag or the
/// same binder for the same class.
fn same_pat(a: &CPat, b: &CPat) -> bool {
    match (a, b) {
        (CPat::Wild, CPat::Wild) => true,
        (CPat::Var(x, cx), CPat::Var(y, cy)) => x == y && cx == cy,
        (
            CPat::Con { tag: t1, fields: f1, classes: c1 },
            CPat::Con { tag: t2, fields: f2, classes: c2 },
        ) => t1 == t2 && f1 == f2 && c1 == c2,
        _ => false,
    }
}

/// Simplify every unit with a `Core` body, to the fixed point or the
/// iteration cap. `report` records the passes actually run, the ticks, and
/// the per-rule counts.
pub fn simplify(program: &mut Program, opts: &SimplifyOptions, report: &mut SimplifyReport) {
    simplify_with_foreign(program, &[], opts, report)
}

/// [`simplify`] with a table of foreign bodies: units this program calls
/// but does not define, whose unfoldings came from an interface
/// optimisation artifact (`crate::ifaceopt`). They join the class exactly
/// as the program's own units do, so a cross-object call site meets the
/// same admission rule and the same copy machinery it would inside the
/// program. Nothing is emitted for a foreign unit: its body is only ever
/// copied into a caller of this program, and the definition stays in the
/// object the artifact describes.
// ------------------------------------------------ dictionary specialisation
//
// The inliner refuses a recursive group (it cannot unfold a loop), so a
// loop that receives a dictionary calls its methods through `__apply` on
// every iteration, even when every caller passes the same static instance:
// `vec-sort` with `Ord Nat`, a hash-table probe with `Hash Nat`. This pass
// is GHC's specialiser for that case: at a call whose argument is a
// *closed* static value holding a dictionary (a static dictionary, or a
// closure over such values), clone the callee with that parameter removed
// and the value bound once at the clone's entry. Inside the clone the
// parameter is a known local, so `direct-dict-call` and
// `known-closure-call` make its calls direct and the inliner unfolds them.
// A value with no dictionary in it (a top-level function, a closure over
// plain values, a record of functions) is `specialise-arguments`' to copy
// for: the two passes split the known-argument space by what the argument
// is, so no site has two specialisations. A recursive call that
// passes the parameter on unchanged passes the same value, so it lands on
// the same clone (the memo is keyed by callee, class vector, position and
// the value's structure), which is what turns the loop itself into a
// specialised loop rather than one specialised iteration.
//
// Bounds: a callee over `SPEC_UNIT_NODES` is not cloned, a source unit has
// at most `SPEC_CLONES_PER_UNIT` clones, and a linear parameter is never cloned
// (binding it at entry would not change its use count, but the pass does
// not need to argue about it). The value is evaluated once per call of the
// clone, exactly where the caller evaluated it before.

/// The largest callee the pass clones.
const SPEC_UNIT_NODES: usize = 4_000;
/// The most clones one source unit has, counting clones of its clones: a
/// bound per function, so what one unit's callers pass never decides
/// whether another unit is specialised.
const SPEC_CLONES_PER_UNIT: usize = 8;

#[derive(Default)]
struct DictSpecState {
    /// `callee|classes|position|value` to the clone's name.
    memo: HashMap<String, String>,
    /// Clones made so far, by source unit (the name before any `$s`).
    per_unit: HashMap<String, usize>,
    clones: usize,
}

/// The unit a clone was first made from.
fn spec_source(name: &str) -> &str {
    name.find("$s").map_or(name, |at| &name[..at])
}

/// What a call site needs to know about a callee to clone it.
struct SpecTarget {
    arity: usize,
    /// Parameters worth cloning on: counted, mentioned, and not linear.
    wants: Vec<bool>,
    index: usize,
}

/// A closed static value: what an argument is when every word it is built
/// from is known at compile time. Locals resolve through the bindings in
/// scope (`env`), so a value let-bound before the call counts.
#[crate::grows_stack]
fn resolve_static(e: &Core, env: &[(LocalId, Core)], tables: &Tables) -> Option<Core> {
    match e {
        Core::Var(x) => env.iter().rev().find(|(l, _)| l == x).map(|(_, v)| v.clone()),
        Core::Global(g, _) => tables.arity.get(g.as_str()).is_some_and(|a| *a > 0).then(|| e.clone()),
        Core::InstDict(g, subs, classes) => {
            let subs = subs.iter().map(|s| resolve_static(s, env, tables)).collect::<Option<Vec<_>>>()?;
            Some(Core::InstDict(g.clone(), subs.into(), classes.clone()))
        }
        Core::Lam { fn_id, env: captured, classes } => {
            let captured = captured.iter().map(|s| resolve_static(s, env, tables)).collect::<Option<Vec<_>>>()?;
            Some(Core::Lam { fn_id: fn_id.clone(), env: captured.into(), classes: classes.clone() })
        }
        _ => None,
    }
}

/// Whether a closed static value has a dictionary in it.
fn holds_dict(e: &Core) -> bool {
    match e {
        Core::InstDict(..) => true,
        Core::Lam { env, .. } => env.iter().any(holds_dict),
        _ => false,
    }
}

/// Rewrite calls to clones in `e`, requesting the clones that do not exist
/// yet. One argument per call per round: the next round sees the clone's
/// call and may clone it on another position.
#[crate::grows_stack]
fn spec_walk(
    e: &mut Core,
    env: &mut Vec<(LocalId, Core)>,
    targets: &HashMap<crate::core::InternedStr, SpecTarget>,
    tables: &Tables,
    state: &mut DictSpecState,
    requests: &mut Vec<(String, usize, usize, Core)>,
) -> bool {
    match e {
        Core::Let(l, _, value, body) => {
            let mut changed = spec_walk(value, env, targets, tables, state, requests);
            let bound = resolve_static(value, env, tables);
            let pushed = bound.is_some();
            if let Some(v) = bound {
                env.push((*l, v));
            }
            changed |= spec_walk(body, env, targets, tables, state, requests);
            if pushed {
                env.pop();
            }
            return changed;
        }
        Core::App(head, args) => {
            let mut changed = false;
            for a in args.iter_mut() {
                changed |= spec_walk(a, env, targets, tables, state, requests);
            }
            changed |= spec_walk(head, env, targets, tables, state, requests);
            let Core::Global(g, classes) = &**head else { return changed };
            let Some(target) = targets.get(&g.symbol()) else { return changed };
            if target.arity != args.len() {
                return changed;
            }
            for i in 0..args.len() {
                if !target.wants[i] {
                    continue;
                }
                let Some(value) = resolve_static(&args[i], env, tables) else { continue };
                if !holds_dict(&value) {
                    continue;
                }
                let key = format!("{}|{:?}|{}|{:?}", g.symbol(), classes, i, value);
                let name = match state.memo.get(&key) {
                    Some(name) => name.clone(),
                    None => {
                        let made = state.per_unit.entry(spec_source(&g.symbol()).to_string()).or_default();
                        if *made >= SPEC_CLONES_PER_UNIT {
                            continue;
                        }
                        *made += 1;
                        state.clones += 1;
                        let name = format!("{}$s{}", g.symbol(), state.clones);
                        state.memo.insert(key, name.clone());
                        requests.push((name.clone(), target.index, i, value));
                        name
                    }
                };
                let classes = classes.clone();
                args.remove(i);
                **head = Core::Global(GlobalId::from_interned(name.into()), classes);
                return true;
            }
            changed
        }
        _ => {
            let mut changed = false;
            for k in child_slots(e) {
                changed |= spec_walk(k, env, targets, tables, state, requests);
            }
            changed
        }
    }
}

/// The callee `src` with parameter `i` removed and bound to `value` at
/// entry; the later parameters move down one place.
fn spec_clone(src: &FnDef, name: String, i: usize, value: Core, fresh: &mut Fresh) -> FnDef {
    let mut body = src.body.clone();
    let mut renames: HashMap<LocalId, LocalId> = HashMap::new();
    CURRENT.with(|c| { let mut s = c.borrow_mut(); s.clear(); s.push_str(src.id.as_str()); });
    rename_binders(&mut body, &mut renames, fresh);
    let bound = fresh.local();
    subst(&mut body, LocalId(i), &Core::Var(bound));
    for j in (i + 1)..src.params.len() {
        subst(&mut body, LocalId(j), &Core::Var(LocalId(j - 1)));
    }
    let class = src.repr.params.get(i).copied().unwrap_or(Class::Obj);
    let mut out = src.clone();
    out.id = GlobalId::from_interned(name.into());
    out.body = Core::Let(bound, class, Box::new(value), Box::new(body));
    out.params.remove(i);
    if i < out.repr.params.len() {
        out.repr.params.remove(i);
    }
    let shift = |k: usize| if k > i { k - 1 } else { k };
    out.meta.linear = out.meta.linear.iter().filter(|(k, _)| *k != i).map(|(k, m)| (shift(*k), *m)).collect();
    out.meta.unique_params = out.meta.unique_params.iter().filter(|k| **k != i).map(|k| shift(*k)).collect();
    out.meta.immortal_params = out.meta.immortal_params.iter().filter(|k| **k != i).map(|k| shift(*k)).collect();
    out.meta.pure_arrows = out.meta.pure_arrows.iter().filter(|k| **k != i).map(|k| shift(*k)).collect();
    out.meta.dicts = out.meta.dicts.iter().filter(|(k, _)| *k != i).map(|(k, c)| (shift(*k), c.clone())).collect();
    if i < out.meta.contract.params.len() {
        out.meta.contract.params.remove(i);
    }
    if let Some(projection) = fresh.projection.as_deref_mut() {
        for j in 0..src.params.len() {
            renames.insert(LocalId(j), if j == i { bound } else { LocalId(shift(j)) });
        }
        projection.project_unit(&src.id, &out.id, out.params.len(), &renames);
    }
    out
}

fn spec_target_for(index: usize, f: &FnDef, main: Option<crate::core::InternedStr>) -> Option<SpecTarget> {
    if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body || f.params.is_empty() || main == Some(f.id.symbol()) {
        return None;
    }
    let size = nodes(&f.body);
    if size > SPEC_UNIT_NODES {
        return None;
    }
    let n = f.params.len();
    let mut mentioned = vec![false; n];
    crate::core::walk_locals(&f.body, &mut |l| {
        if l.0 < n {
            mentioned[l.0] = true;
        }
    });
    let wants = (0..n)
        .map(|i| {
            mentioned[i]
                && f.repr.params.get(i).is_some_and(|c| matches!(c, Class::Obj))
                && !f.meta.linear.iter().any(|(k, _)| *k == i)
        })
        .collect::<Vec<_>>();
    if wants.iter().any(|w| *w) {
        Some(SpecTarget { arity: n, wants, index })
    } else {
        None
    }
}

/// Run the pass to its fixpoint (bounded): rewrite calls whose static
/// arguments have clones, create the clones that are missing, repeat over
/// the new clones. `true` when anything changed.
fn spec_static_args(program: &mut Program, tables: &mut Tables, fresh: &mut Fresh, state: &mut DictSpecState) -> bool {
    let main = program.main.as_ref().map(|m| m.symbol());
    let mut targets: HashMap<crate::core::InternedStr, SpecTarget> = HashMap::new();
    for (index, f) in program.fns.iter().enumerate() {
        if let Some(t) = spec_target_for(index, f, main) {
            targets.insert(f.id.symbol(), t);
        }
    }
    let mut any = false;
    let mut active: Option<Vec<usize>> = None;
    for _ in 0..16 {
        let mut requests: Vec<(String, usize, usize, Core)> = Vec::new();
        let mut next_active: Vec<usize> = Vec::new();
        let mut changed = false;
        match &active {
            None => {
                for (idx, f) in program.fns.iter_mut().enumerate() {
                    if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body {
                        continue;
                    }
                    let mut env = Vec::new();
                    if spec_walk(&mut f.body, &mut env, &targets, tables, state, &mut requests) {
                        changed = true;
                        next_active.push(idx);
                    }
                }
            }
            Some(indices) => {
                for &idx in indices {
                    let f = &mut program.fns[idx];
                    if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body {
                        continue;
                    }
                    let mut env = Vec::new();
                    if spec_walk(&mut f.body, &mut env, &targets, tables, state, &mut requests) {
                        changed = true;
                        next_active.push(idx);
                    }
                }
            }
        }
        for (name, index, i, value) in requests {
            let clone = spec_clone(&program.fns[index], name, i, value, fresh);
            let new_idx = program.fns.len();
            tables.arity.insert(clone.id.to_string(), clone.params.len());
            tables.params.insert(clone.id.to_string(), clone.repr.params.clone());
            if let Some(t) = spec_target_for(new_idx, &clone, main) {
                targets.insert(clone.id.symbol(), t);
            }
            program.fns.push(clone);
            next_active.push(new_idx);
            changed = true;
        }
        if !changed {
            break;
        }
        active = Some(next_active);
        any = true;
    }
    any
}

/// Under `CINCH_INLINE_TRACE`, name a site the inliner refused and the
/// rule that refused it.
fn trace_refusal(rule: &str, callee: &str) {
    if opts_trace() {
        eprintln!("cinch-inline-refused: {} <= {callee} ({rule})", current_unit());
    }
}

/// A unit's own inlining allowance is its node count over this, plus
/// [`UNIT_ALLOWANCE_FLOOR`].
const UNIT_ALLOWANCE_DIVISOR: usize = 4;
/// The allowance every unit has whatever its size, so a small loop body
/// can take the handful of copies that make it straight-line code.
const UNIT_ALLOWANCE_FLOOR: usize = 192;

/// One sweep of the local rewrites ([`pass`]) over every unit of the program.
fn sweep_units(program: &mut Program, tables: &Tables, opts: &SimplifyOptions, fresh: &mut Fresh, ticks: &mut Ticks) {
    #[cfg(not(target_os = "wasi"))]
    if fresh.projection.is_none() {
        use rayon::prelude::*;
        let base_local = fresh.local;
        let base_join = fresh.join;
        let results: Vec<(Ticks, usize, usize)> = program
            .fns
            .par_iter_mut()
            .map(|f| {
                if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body {
                    return (Ticks::default(), 0, 0);
                }
                let mut scope = Scope::default();
                let classes = unit_classes(f);
                let mut body = std::mem::replace(&mut f.body, Core::Unit);
                CURRENT.with(|c| { let mut s = c.borrow_mut(); s.clear(); s.push_str(f.id.as_str()); });
                let mut occ: HashMap<LocalId, Occ> = HashMap::new();
                if opts.occurrence {
                    occurrences(&body, false, &mut occ);
                }
                let mut unit_fresh = Fresh {
                    local: crate::core::max_local(&body).max(f.arity()).max(base_local),
                    join: base_join,
                    projection: None,
                    unit: None,
                };
                let mut unit_ticks = Ticks::default();
                pass(&mut body, &mut scope, tables, &classes, &occ, opts, &mut unit_fresh, &mut unit_ticks);
                f.body = body;
                (unit_ticks, unit_fresh.local, unit_fresh.join)
            })
            .collect();
        for (ut, ul, uj) in results {
            ticks.merge_from(&ut);
            fresh.local = fresh.local.max(ul);
            fresh.join = fresh.join.max(uj);
        }
    } else {
        for f in program.fns.iter_mut() {
            if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body {
                continue;
            }
            let mut scope = Scope::default();
            let classes = unit_classes(f);
            let mut body = std::mem::replace(&mut f.body, Core::Unit);
            CURRENT.with(|c| { let mut s = c.borrow_mut(); s.clear(); s.push_str(f.id.as_str()); });
            if fresh.projection.is_some() { fresh.unit = Some(f.id.clone()); }
            let mut occ: HashMap<LocalId, Occ> = HashMap::new();
            if opts.occurrence {
                occurrences(&body, false, &mut occ);
            }
            pass(&mut body, &mut scope, tables, &classes, &occ, opts, fresh, ticks);
            f.body = body;
        }
    }
    #[cfg(target_os = "wasi")]
    for f in program.fns.iter_mut() {
        if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body {
            continue;
        }
        let mut scope = Scope::default();
        let classes = unit_classes(f);
        let mut body = std::mem::replace(&mut f.body, Core::Unit);
        CURRENT.with(|c| { let mut s = c.borrow_mut(); s.clear(); s.push_str(f.id.0.as_str()); });
        if fresh.projection.is_some() { fresh.unit = Some(f.id.clone()); }
        let mut occ: HashMap<LocalId, Occ> = HashMap::new();
        if opts.occurrence {
            occurrences(&body, false, &mut occ);
        }
        pass(&mut body, &mut scope, tables, &classes, &occ, opts, fresh, ticks);
        f.body = body;
    }
}

pub fn simplify_with_foreign(
    program: &mut Program,
    foreign: &[FnDef],
    opts: &SimplifyOptions,
    report: &mut SimplifyReport,
) {
    simplify_with_foreign_and_projection(program, foreign, opts, report, None)
}

pub(crate) fn simplify_with_foreign_and_projection(
    program: &mut Program,
    foreign: &[FnDef],
    opts: &SimplifyOptions,
    report: &mut SimplifyReport,
    projection: Option<&mut crate::production_provenance::ProductionSourceProjection>,
) {
    report.max_iterations = opts.max_iterations as usize;
    if opts.max_iterations == 0 {
        expose_trace_loops(program);
        return;
    }
    let mut tables = Tables::new(program);
    tables.extend(foreign);
    let mut ticks = Ticks::default();
    let mut fresh = Fresh { local: max_local(program), join: max_join(program), projection, unit: None };
    pipeline::specialize(program, foreign, &mut tables, &mut fresh);
    // The growth bound is per unit: each has an allowance of its own (a
    // quarter of its size, with a floor for small bodies), spent across
    // every pass. A copy is code the linker and the instruction cache pay
    // for, so the pass never trades a run-time win for unbounded growth,
    // and the whole program grows at most by the sum of the allowances.
    // What one unit inlines never decides what another may: a shared pool
    // was spent in walk order, so the library units visited first used it
    // up and the hot units after them, among them every specialised clone,
    // were refused copies that grow nothing.
    let mut allowances: HashMap<String, usize> = HashMap::new();
    program.inline.clear();
    let mut facts: HashMap<String, InlineFacts> = HashMap::new();
    // The benefit model's site tally, accumulated over every pass so the
    // artifact reports the whole run rather than the last pass.
    let mut benefit = BenefitTally::default();
    let mut dict_specs = DictSpecState::default();
    let mut specs = SpecState::default();
    let mem_prof = std::env::var_os("CINCH_MEM_PROFILE").is_some();
    let mut step_t0 = std::time::Instant::now();
    let mut log_simp = |iter: u32, tag: &str, fns_len: usize| {
        if mem_prof {
            let dt = step_t0.elapsed().as_secs_f64();
            step_t0 = std::time::Instant::now();
            if let Some((rss, hwm)) = crate::driver::read_proc_mem_mib() {
                eprintln!("cinch.mem.simplify iter={iter} step={tag} dt_s={dt:.2} fns={fns_len} rss_mib={rss:.1} hwm_mib={hwm:.1}");
            }
        }
    };
    let mut prev_devirt: usize = 1;
    for iter in 0..opts.max_iterations {
        ticks.changed = false;
        if opts.inline && unbox_product_params(program, &mut tables, &mut fresh) {
            ticks.changed = true;
        }
        log_simp(iter, "unbox", program.fns.len());
        if opts.inline && spec_static_args(program, &mut tables, &mut fresh, &mut dict_specs) {
            ticks.changed = true;
        }
        log_simp(iter, "spec_static", program.fns.len());
        if opts.specialise_arguments {
            specialise_arguments(program, &mut tables, &mut fresh, &mut specs, &mut ticks, false);
            // Each round fixes one argument. Close a second known callback
            // before lambda-set lowering merges distinct consumers of a
            // shared producer into a dispatcher. Keep the same clone budget.
            if iter == 0 && !specs.workers.is_empty() {
                specialise_arguments(program, &mut tables, &mut fresh, &mut specs, &mut ticks, true);
            }
        }
        log_simp(iter, "specialise_args", program.fns.len());
        if opts.inline {
            let table = inline_table(program, foreign, &tables, opts);
            log_simp(iter, "inline_table", program.fns.len());
            if !table.is_empty() {
                for f in program.fns.iter_mut() {
                    if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body {
                        continue;
                    }
                    CURRENT.with(|c| { let mut s = c.borrow_mut(); s.clear(); s.push_str(f.id.as_str()); });
                    if fresh.projection.is_some() { fresh.unit = Some(f.id.clone()); }
                    let mut body = std::mem::replace(&mut f.body, Core::Unit);
                    let mut here = InlineFacts::default();
                    let mut stack: Vec<String> = Vec::new();
                    let loop_body = table.is_loop(&f.id.symbol());
                    let own = allowances
                        .entry(f.id.to_string())
                        .or_insert_with(|| nodes(&body) / UNIT_ALLOWANCE_DIVISOR + UNIT_ALLOWANCE_FLOOR);
                    let before = *own;
                    let mut remaining = before;
                    let mut known_ctors: HashMap<LocalId, usize> = HashMap::new();
                    let caller_isa = f.hints.required_isa;
                    inline_unit(
                        &mut body,
                        &table,
                        &tables,
                        &mut known_ctors,
                        &mut fresh,
                        &mut remaining,
                        &mut here,
                        &mut ticks,
                        &mut stack,
                        0,
                        loop_body,
                        caller_isa,
                        &mut benefit,
                        opts,
                    );
                    *own = remaining;
                    f.body = body;
                    if here.sites > 0 {
                        let entry = facts.entry(f.id.to_string()).or_default();
                        entry.sites += here.sites;
                        entry.nodes += here.nodes;
                        entry.callees.extend(here.callees);
                    }
                }
            }
        }
        log_simp(iter, "inline_done", program.fns.len());
        sweep_units(program, &tables, opts, &mut fresh, &mut ticks);
        log_simp(iter, "pass", program.fns.len());
        if opts.specialise_arguments && (iter <= 1 || prev_devirt > 0) {
            let (devirt, lss_stats) = crate::lambda_set::devirtualize(program, &mut fresh.local);
            ticks.lss.merge_from(&lss_stats);
            prev_devirt = devirt;
            if devirt > 0 {
                // Closure lowering adds constructors and can remove
                // aliases. Refresh layout facts by identity so the next
                // sweep recognizes calls lowered to case reads.
                for f in &program.fns {
                    if let Some(layout) = f.ctor {
                        if !tables.ctors.contains_key(f.id.as_str()) {
                            tables.ctors.insert(f.id.to_string(), layout);
                        }
                    }
                }
                // Devirtualization closed-world specializes bodies against the
                // current call graph; invalidate specialization caches so later
                // iterations never redirect new callers with different closures
                // into an already-devirtualized clone.
                specs.copies.clear();
                dict_specs.memo.clear();
                ticks.closure_calls += devirt;
                ticks.ticks += devirt;
                ticks.changed = true;
            }
        }
        log_simp(iter, "devirt", program.fns.len());
        if strip_dead_ev_checks(program, foreign) {
            ticks.changed = true;
            // Removing a capture arm also removes YieldExtend. Recompute
            // the recursive component before fusing the callback, while
            // its checked effect row still describes the whole call.
            if !specs.workers.is_empty() {
                strip_dead_ev_checks(program, foreign);
            }
        }
        if opts.inline && opts.specialise_arguments {
            closed_loop::consume_callbacks(program, &specs, &tables, &mut fresh, &mut ticks);
        }
        log_simp(iter, "strip_ev", program.fns.len());
        report.iterations += 1;
        if !ticks.changed {
            break;
        }
    }
    // The computed-argument fold, after the last inlining decision.
    if opts.late_known_constructor && !opts.known_constructor_computed {
        late_known_constructor(program, &tables, &mut fresh, &mut ticks);
    }
    expose_trace_loops(program);
    if opts.inline && opts.specialise_arguments {
        closed_loop::guard_tails(program, &mut fresh);
        accumulator::lower(program, &mut fresh);
    }
    if let Some(projection) = fresh.projection.as_deref_mut() { projection.retain_program(program); }
    report.ticks = ticks.ticks;
    report.case_merge = ticks.case_merge;
    report.known_ctor = ticks.known_ctor;
    report.known_ctor_once = ticks.known_ctor_computed;
    report.projection = ticks.projection;
    report.dict_call = ticks.dict_call;
    report.contified = ticks.contified;
    report.closure_calls = ticks.closure_calls;
    report.specialised = ticks.specialised;
    report.saturate = ticks.saturate;
    report.case_of_case = ticks.case_of_case;
    report.joins = ticks.joins;
    report.duplicated = ticks.duplicated;
    report.inlined = ticks.inline;
    report.dict_specialised = dict_specs.clones;
    report.inlined_nodes = facts.values().map(|f| f.nodes as usize).sum();
    report.inline_model = match opts.inline_model {
        InlineModel::Threshold => "threshold",
        InlineModel::Benefit => "benefit",
    };
    report.benefit = benefit;
    report.lss = ticks.lss;
    let mut units: Vec<String> = facts.keys().cloned().collect();
    units.sort();
    report.inlined_units = units;
    program.inline = facts.into_iter().collect();
}


// ---------------------------------------------------------------- inlining
//
// The inliner is the pass's fifth rule (`inline`) and the only one that
// rewrites across units: it replaces a saturated direct call with the
// callee's body, so an allocation a callee would have performed happens at
// the call site instead. That is what makes a small function's fresh block
// the caller's own value, which is the shape `crate::stack` needs: a block
// that is born at the call site and dies in the same activation can live in
// the frame.
//
// The rule is GHC's decision, reduced to the inputs this pass has
// (design/inline-unfolding-policy.md section 9):
//
// - **Certain.** A unit in the unfoldable class is copied at every site with
//   no size test: its body is cheap by construction (a primop, a projection,
//   a literal, a shallow decision over a known constructor, a delegation to
//   another such unit). A zero-field constructor is certain too, because its
//   body is a static block, so a copy is a constant. A unit in a recursive
//   group, one that carries a quotation or a join, and one whose parameter
//   classes are still open are refused before any of this.
// - **Risky.** Any other body is admitted to the table only when its
//   weighted size ([`weighted`]) is under
//   [`SimplifyOptions::inline_creation_threshold`], and a site copies it
//   only when its weighted size minus the call's discount is under
//   [`SimplifyOptions::inline_use_threshold`]. The discount is the call
//   itself plus every argument that already costs something, plus more for
//   an interesting argument ([`interesting_arg`]) because the copy will fold
//   it. The discount is the whole of GHC's `computeDiscount` that our cost
//   model can express.
// - A decision-bearing copy is admitted at a site only where the scrutinee
//   argument is a constructor application (unless the body is small enough
//   that duplicating the branch costs no more than the call), so the copy
//   folds in the pass that follows instead of duplicating the branch.
// - `CINCH_INLINE_TRACE` prints a line per candidate with its node count,
//   sites and free locals, and per copy with the caller and the callee.
// - Arguments that are not a local are bound to fresh locals in order, so
//   strict evaluation order is unchanged, and the callee's body sees a
//   `Var` in every parameter position. A local argument is substituted
//   directly.
// - Every binder of the copied body gets a fresh local id and every use of
//   it is renamed with it, so the copy can never capture or shadow the
//   caller's binders. The parameters are then renamed to fresh ids too, and
//   the substitution replaces those: a caller's local that lands in the body
//   can never be mistaken for a parameter still to be substituted.
// - A node allowance per unit (a quarter of its size plus a floor) caps how
//   much the pass may grow that unit; a site that would pass it is left
//   alone.
//
// Nothing is removed: the callee keeps its body, because other artifacts
// and the program's interfaces name it.

// ---------------------------------------------- benefit-and-size inlining
//
// The second model ([`InlineModel::Benefit`]) is Flambda 2's: the site test
// compares an estimate of the work the copy removes against the code size
// the copy adds, rather than a body's size against a fixed threshold
// (`middle_end/flambda2/simplify/inlining/call_site_inlining_decision.ml`,
// `terms/code_size_v1.ml`, `terms/removed_operations.ml`). Two things follow
// from that shape and neither is available to a threshold rule:
//
// - An allocation is worth more than it costs. Flambda 2 prices a removed
//   allocation at 7 and an added one at 5 plus a field, so a copy that
//   deletes an allocation and a call is admitted even when it is *larger*
//   than the call it replaces. A threshold rule has no way to say that,
//   which is why ours prices an allocation at six times a call and refuses
//   the copy outright.
// - A copy that removes nothing is refused however small it is. A body of
//   five primops at a site with no argument discount removes one call and
//   adds five instructions, so the size grows and the benefit is one call.
//
// The model here, on Flambda 2's integer scale:
//
// **Code size** ([`code_size`]) is the instruction count the code generator
// emits for a node, in Flambda 2's units: an allocation is 5 plus one per
// field, a direct call 4, an indirect call 6, a C call 10, a primitive 1, a
// switch 5 per arm, a projection 1, a closure 5 plus its environment. A
// literal or a variable is 0.
//
// **Benefit** ([`removed_benefit`]) is the weighted count of operations the
// copy removes from the program, on Flambda 2's `removed_operations` scale
// divided by 8 (so the comparison against size is in size units): a removed
// call 5/8, a removed allocation 7/8, a removed primitive 3/8, a removed
// branch 5/8, a removed indirect call 4/8. The one addition the earlier
// survey recorded and this tree can use: a projection whose scrutinee the
// copy knows to be a constructor application is removed too, because
// `known-constructor` folds it in the same pass.
//
// **The site test** is `size * sites - benefit <= threshold`, where `sites`
// is the number of duplicated call sites: the body's code exists once per
// site after the copies and once now, so the growth is `size * (sites - 1)`
// and the call it removes is already inside `benefit`. A body at or below
// `small_function_size` skips the test entirely (Flambda 2's
// `Always_inline`), and a body above `large_function_size` is not considered
// at all.
//
// **Loops and recursion.** A call site whose enclosing unit is a tail worker
// (`<unit>#tail`, the shape every source loop lowers to) or a member of a
// recursive group is entered on every iteration, so its copy's cost is paid
// per iteration and its benefit is paid once: the site test's allowance is
// divided by `inline_loop_discount`. A callee in a recursive group is not
// admitted at all, which is the same refusal the threshold model makes and
// the reason a self-recursive worker never reaches the stack rule.
//
// Every site decision is tallied in [`BenefitTally`], so the artifact
// manifest says how many sites the rule inlined and how many it refused,
// per reason, rather than leaving the difference between two IR line counts
// to be inferred.

/// Flambda 2's `removed_operations` weights, divided by 8 so a benefit is
/// comparable with a code size. The asymmetry is the point: an allocation
/// is worth 7/8 of a size unit and a primitive 3/8, so deleting an
/// allocation buys more growth than deleting a primitive does.
const BENEFIT_CALL: usize = 5;
const BENEFIT_PRIMITIVE: usize = 3;
const BENEFIT_BRANCH: usize = 5;

/// The site decisions of the benefit model, one bucket per outcome. Every
/// call site the sweep considers lands in exactly one bucket, so `inlined`
/// plus the refusals is the site count the rule looked at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BenefitTally {
    /// Sites whose copy the rule admitted.
    pub inlined: usize,
    /// Sites refused because the body is larger than
    /// [`SimplifyOptions::inline_large_size`], so no site test ran.
    pub refused_large: usize,
    /// Sites refused because the copy grows the program by more than the
    /// site's allowance: the size test, which is the rule's ordinary
    /// refusal.
    pub refused_size: usize,
    /// Sites refused because the callee is in a recursive group.
    pub refused_recursive: usize,
    /// Sites refused because the callee is a value somewhere, so a copy is
    /// not a replacement for every reference.
    pub refused_value: usize,
    /// Sites refused because the callee is the program's entry unit, or its
    /// parameter classes are still open, or it carries a quotation or a
    /// join: the structural refusals the two models share.
    pub refused_scope: usize,
    /// Sites refused because a decision-bearing body's scrutinee argument is
    /// not a known constructor, so the copy would duplicate the branch
    /// instead of folding it.
    pub refused_fold: usize,
    /// Sites refused because the unfolding chain is already
    /// [`SimplifyOptions::inline_depth`] links long, or the callee is
    /// already on the stack.
    pub refused_chain: usize,
    /// Sites refused because the copy would pass the program-wide growth
    /// budget.
    pub refused_budget: usize,
}

impl BenefitTally {
    /// Every refusal, summed: the sites the rule looked at that it did not
    /// inline.
    pub fn refused(&self) -> usize {
        self.refused_large
            + self.refused_size
            + self.refused_recursive
            + self.refused_value
            + self.refused_scope
            + self.refused_fold
            + self.refused_chain
            + self.refused_budget
    }
}

/// Every call site the sweep considers lands in exactly one bucket, so `inlined`
/// (`terms/code_size_v1.ml`): an allocation 5 plus one per field, a direct
/// call 4, an indirect call 6, a C call 10, a primitive 1, a switch 5 per
/// arm, a projection 1, a closure 5 plus its environment. A literal, a
/// variable and a value binder cost nothing, because the code generator
/// emits no instruction for them.
#[crate::grows_stack]
fn code_size(e: &Core, tables: &Tables) -> usize {
    match e {
        Core::Int(_) | Core::Wide(_)
        | Core::Bool(_)
        | Core::Unit
        | Core::ConstBig { .. }
        | Core::ConstBytes(_)
        | Core::ConstString { .. }
        | Core::ConstSym(_)
        | Core::StrLit(_)
        | Core::Var(_)
        | Core::Global(..)
        | Core::Ctor(..)
        | Core::Prim(_)
        | Core::Foreign(_)
        | Core::SpliceVal(_)
        | Core::SyntaxLit(..)
        | Core::LazyAlloc
        | Core::BoxAlloc
        | Core::Fault => 0,
        // A `let` of a value is the binder's slot, which the occurrence
        // rules eliminate; what it costs is its right hand side.
        Core::Let(_, _, value, body) => code_size(value, tables) + code_size(body, tables),
        Core::App(head, args) => match &**head {
            // A primop's instruction sequence.
            Core::Prim(_) => 1 + args.iter().map(|a| code_size(a, tables)).sum::<usize>(),
            // A real call: the wrapper plus its arguments.
            Core::Foreign(_) => 10 + args.iter().map(|a| code_size(a, tables)).sum::<usize>(),
            // A constructor application: one block, five units plus a field
            // each (a nullary constructor is a static block, so nothing).
            Core::Ctor(id, _) => {
                let fields = tables.ctors.get(id.as_str()).map_or(args.len(), |(_, f)| *f);
                if fields == 0 {
                    args.iter().map(|a| code_size(a, tables)).sum()
                } else {
                    5 + fields + args.iter().map(|a| code_size(a, tables)).sum::<usize>()
                }
            }
            Core::Global(g, _) if tables.ctors.contains_key(g.as_str()) => {
                let fields = tables.ctors.get(g.as_str()).map_or(args.len(), |(_, f)| *f);
                if fields == 0 {
                    args.iter().map(|a| code_size(a, tables)).sum()
                } else {
                    5 + fields + args.iter().map(|a| code_size(a, tables)).sum::<usize>()
                }
            }
            // An inline `prim` fragment's instruction sequence, priced like `Core::Prim`.
            Core::Global(g, _) if tables.prim_bodies.contains(g.as_str()) => 1 + args.iter().map(|a| code_size(a, tables)).sum::<usize>(),
            // A direct call: four units, which is Flambda 2's price for
            // `Apply` with a `Direct` call kind.
            Core::Global(..) => 4 + args.iter().map(|a| code_size(a, tables)).sum::<usize>(),
            // Anything else is an indirect call through a closure: six
            // units, plus the closure the head evaluates.
            other => 6 + code_size(other, tables) + args.iter().map(|a| code_size(a, tables)).sum::<usize>(),
        },
        // A closure: five units for the block, plus what its environment
        // evaluates.
        Core::Lam { env, .. } => 5 + env.iter().map(|a| code_size(a, tables)).sum::<usize>(),
        // A switch: five units per arm, plus the scrutinee and the arms.
        Core::Case { scrut, alts } => {
            5 * alts.len()
                + code_size(scrut, tables)
                + alts.iter().map(|a| code_size(&a.body, tables)).sum::<usize>()
        }
        Core::If(condition, then, otherwise) => {
            5 + code_size(condition, tables) + code_size(&then.body, tables) + code_size(&otherwise.body, tables)
        }
        // A load.
        Core::Proj(inner, _)
        | Core::DictProj(inner, ..)
        | Core::ClosureEnv { closure: inner, .. }
        | Core::Demand(inner, _) => {
            1 + code_size(inner, tables)
        }
        Core::ClosureIs { closure: inner, .. } => 2 + code_size(inner, tables),
        Core::InstDict(..) | Core::Reuse { .. } => 5 + child_slots_imm(e).into_iter().map(|c| code_size(c, tables)).sum::<usize>(),
        // The remaining nodes are effects whose own instruction sequence is
        // one unit plus what they carry: a count operation is an atomic on
        // the header, a store is one store.
        _ => 1 + child_slots_imm(e).into_iter().map(|c| code_size(c, tables)).sum::<usize>(),
    }
}

/// The operations one call site's copy removes from the program, in
/// eighths of a [`code_size`] unit. The one unconditional term is the call
/// the copy replaces; the rest is credited only when the site makes it
/// certain.
///
/// This is a lower bound, not Flambda 2's measured benefit. Flambda 2 builds
/// the inlined body in a scratch accumulator, simplifies it, and takes the
/// difference of two `Cost_metrics`; this pass has no scratch simplifier, so
/// the benefit is read off the body and the site instead:
///
/// - The call: every site removes one.
/// - A branch: a body that decides over a parameter is copied only where the
///   site supplies a constructor for that parameter (the `fold` test), so
///   `known-constructor` deletes the decision in the pass that follows. Only
///   the alternatives the fold drops are credited.
/// - A projection: credited where the body projects a local the fold has
///   turned into a field.
/// - An allocation: not credited. A copy moves the allocation to the site,
///   and nothing in this pass deletes it, so crediting it would admit a copy
///   that duplicates the allocation at every site. This is exactly the term
///   Flambda 2 credits (7/8 of a size unit, above its own 5+fields price)
///   and this model cannot, and it is the one place the two disagree.
fn site_benefit(body: &Core, tables: &Tables, folds: bool) -> usize {
    let call = BENEFIT_CALL;
    if !folds {
        return call;
    }
    call + fold_credit(body, tables)
}

/// The operations `known-constructor` deletes from `body` once the
/// parameters it decides over arrive as constructor applications, in
/// eighths of a size unit: each such decision loses every alternative but
/// the one its tag selects, and a projection of a local bound to a
/// constructor application becomes the field itself.
fn fold_credit(body: &Core, tables: &Tables) -> usize {
    fold_credit_with_params(body, &[], tables)
}

fn fold_credit_with_params(body: &Core, known_params: &[usize], tables: &Tables) -> usize {
    #[crate::grows_stack]
    fn go(e: &Core, bound: &mut HashMap<LocalId, usize>, tables: &Tables, credit: &mut usize) {
        match e {
            Core::Let(l, _, value, rest) => {
                go(value, bound, tables, credit);
                let inserted = ctor_app(value, tables).map(|tag| {
                    bound.insert(*l, tag);
                });
                go(rest, bound, tables, credit);
                if inserted.is_some() {
                    bound.remove(l);
                }
            }
            Core::Case { scrut, alts } => {
                go(scrut, bound, tables, credit);
                let scrut_var = match &**scrut {
                    Core::Var(v) => Some(*v),
                    _ => None,
                };
                if let Some(v) = scrut_var {
                    if bound.contains_key(&v) {
                        *credit += BENEFIT_BRANCH * alts.len().saturating_sub(1);
                    }
                }
                for a in alts {
                    let saved = match (scrut_var, &a.pat) {
                        (Some(v), CPat::Con { tag, .. }) => Some((v, bound.insert(v, *tag))),
                        _ => None,
                    };
                    go(&a.body, bound, tables, credit);
                    if let Some((v, old)) = saved {
                        match old {
                            Some(prev) => {
                                bound.insert(v, prev);
                            }
                            None => {
                                bound.remove(&v);
                            }
                        }
                    }
                }
            }
            Core::Proj(inner, _) => {
                go(inner, bound, tables, credit);
                if let Core::Var(v) = &**inner {
                    if bound.contains_key(v) {
                        *credit += BENEFIT_PRIMITIVE;
                    }
                }
            }
            _ => {
                for child in child_slots_imm(e) {
                    go(child, bound, tables, credit);
                }
            }
        }
    }
    let mut bound: HashMap<LocalId, usize> = known_params.iter().map(|p| (LocalId(*p), 0)).collect();
    let mut credit = 0;
    go(body, &mut bound, tables, &mut credit);
    credit
}

thread_local! {
    /// The unit the sweep is rewriting, for `CINCH_INLINE_TRACE`.
    static CURRENT: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

fn current_unit() -> String {
    CURRENT.with(|c| c.borrow().clone())
}

/// One unit's inlining facts, for the Core dump: the sites its body was
/// copied to and the callees it took in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InlineFacts {
    /// Call sites replaced in this unit.
    pub sites: u32,
    /// Core nodes the copies added here.
    pub nodes: u32,
    /// The callees inlined here, in site order.
    pub callees: Vec<String>,
}

/// The bodies a sweep may inline, with their parameter classes.
#[derive(Default)]
struct InlineTable {
    /// Bodies inlined at their single call site, by unit name.
    bodies: HashMap<String, InlineBody>,
    /// The units whose bodies are loop bodies: a tail worker (`<unit>#tail`,
    /// the shape every source loop lowers to) or a member of a recursive
    /// group. A call site inside one of these is entered once per iteration,
    /// so the benefit model divides its allowance there.
    loops: HashSet<String>,
}

impl InlineTable {
    /// Whether `unit`'s body is a loop body.
    fn is_loop(&self, unit: &str) -> bool {
        self.loops.contains(unit)
    }
}

struct InlineBody {
    body: Core,
    /// Precomputed node count of `body`, so site checks never walk `body`.
    nodes: usize,
    /// The callee's parameter classes (`UnitRepr::params`), so a bound
    /// argument's `let` carries the class the count pass needs.
    params: Vec<Class>,
    /// The parameters a copy's `Case` scrutinizes, and whether each must be
    /// a known constructor at the site so the decision folds instead of
    /// being duplicated.
    cases: Vec<usize>,
    fold: bool,
    /// Whether the copy is certain: no site test.
    certain: bool,
    /// The copy's cost on the model's scale.
    weight: usize,
    /// Whether the copy charges the growth budget. A pure class body (no
    /// decision and no link to another unit) replaces a call and its frame
    /// with the instruction itself, so it shrinks the module and spends
    /// nothing; a decision or a chain link can grow, and is bounded by the
    /// budget like every other copy.
    charge: bool,
    /// The benefit model's code size for this body ([`code_size`]).
    size: usize,
    /// The benefit model's estimate of the work a copy removes
    /// ([`removed_benefit`]).
    benefit: usize,
    /// Incremental fold benefit unlocked when every `cases` parameter is a
    /// known constructor at the call site (`BENEFIT_BRANCH * (alts - 1)` plus
    /// folded projections).
    case_fold_benefit: usize,
    /// The number of saturated direct call sites the program has for this
    /// body, which is the `sites` factor in the benefit model's growth
    /// term. Zero for a body only the foreign table provides.
    sites: usize,
    /// Whether the callee is in a recursive group, so the benefit model
    /// refuses it before any site test. The threshold model refuses it at
    /// admission; this field exists because the benefit model admits a
    /// recursive body to the table (its size is what a site test needs) and
    /// refuses it at the site.
    recursive: bool,
    /// CPU ISA bitmask required by this callee (SIGILL soundness guard: never
    /// inline into a caller whose `required_isa` does not cover these bits).
    required_isa: u64,
}

impl InlineTable {
    #[crate::grows_stack]
    fn get(&self, unit: &str) -> Option<&InlineBody> {
        self.bodies.get(unit)
    }

    #[crate::grows_stack]
    fn insert(&mut self, unit: String, body: InlineBody) {
        self.bodies.insert(unit, body);
    }

    #[crate::grows_stack]
    fn is_empty(&self) -> bool {
        self.bodies.is_empty()
    }
}

/// The units of `program` whose bodies are in the unfoldable class, with no
/// foreign table. The interface optimisation writer uses this to put exactly
/// the bodies the admission rule would copy into an artifact; computing it
/// once here keeps the producer and the consumer on one rule.
pub fn unfoldable_names(program: &Program) -> std::collections::BTreeSet<String> {
    let tables = Tables::new(program);
    let mut calls: HashMap<String, usize> = HashMap::new();
    let mut values: HashSet<String> = HashSet::new();
    let mut edges: HashMap<String, Vec<String>> = HashMap::new();
    for f in &program.fns {
        let mut out = Vec::new();
        collect_refs(&f.body, &tables.arity, false, &mut calls, &mut values, &mut out);
        edges.insert(f.id.to_string(), out);
    }
    let recursive = recursive_units(&edges);
    unfoldable_units(program, &[], &tables, &recursive).into_keys().collect()
}

/// The inlining facts of one sweep: the call count and value uses of every
/// unit, and the bodies the rules admit. `foreign` are units the program
/// calls but does not define (their unfoldings came from an interface
/// optimisation artifact): they join the class and the table exactly as the
/// program's own units do, and the call sites they answer are the program's.
fn inline_table(
    program: &Program,
    foreign: &[FnDef],
    tables: &Tables,
    opts: &SimplifyOptions,
) -> InlineTable {
    let mut calls: HashMap<String, usize> = HashMap::new();
    let mut values: HashSet<String> = HashSet::new();
    let mut edges: HashMap<String, Vec<String>> = HashMap::new();
    for f in &program.fns {
        let mut out = Vec::new();
        collect_refs(&f.body, &tables.arity, false, &mut calls, &mut values, &mut out);
        edges.insert(f.id.to_string(), out);
    }
    for f in foreign {
        // A foreign body's own calls are not sites of this program: only a
        // caller defined here can be replaced. They are collected for the
        // call graph, so a foreign cycle is still refused entry to the class.
        let mut scratch_calls = HashMap::new();
        let mut scratch_values = HashSet::new();
        let mut out = Vec::new();
        collect_refs(
            &f.body,
            &tables.arity,
            false,
            &mut scratch_calls,
            &mut scratch_values,
            &mut out,
        );
        edges.insert(f.id.to_string(), out);
    }
    let recursive = recursive_units(&edges);
    let unfold = unfoldable_units(program, foreign, tables, &recursive);
    let trace = opts_trace();
    let mut table = InlineTable::default();
    // The loop bodies: a tail worker, and every member of a recursive group.
    // A call site inside one is entered once per iteration of the loop it
    // sits in, which is the site fact the benefit model discounts for.
    table.loops = program
        .fns
        .iter()
        .map(|f| f.id.to_string())
        .filter(|name| name.contains("#tail") || recursive.contains(name.as_str()))
        .collect();
    let eval_candidate = |f: &FnDef| -> Option<(String, InlineBody)> {
        if f.prim.is_some() || f.meta.prim_body {
            return None;
        }
        if f.hints.inline == Some(crate::core::InlineHint::Never) || f.hints.cold {
            return None;
        }
        let name = &f.id.symbol();
        let sites = calls.get(name.as_str()).copied().unwrap_or(0);
        let n = nodes(&f.body);
        let admit = candidate(f, program, tables, &values, &recursive, &unfold, sites, n, opts);
        if trace {
            let free: Vec<usize> = copy_free_locals(&f.body).into_iter().map(|l| l.0).collect();
            let detail = match &admit {
                Ok(a) => format!(
                    "admitted (size {}, benefit {}, certain {}, folds {})",
                    a.size, a.benefit, a.certain, a.folds
                ),
                Err(why) => format!("refused ({})", why.name()),
            };
            eprintln!(
                "cinch-inline-candidate: {name}: {n} nodes, {} code size, {sites} site(s), {} parameter(s), free {free:?}: {detail}",
                code_size(&f.body, tables),
                f.arity(),
            );
        }
        let admitted = admit.ok()?;
        let can_ever_inline = !admitted.recursive
            && (admitted.certain
                || match opts.inline_model {
                    InlineModel::Threshold => true,
                    InlineModel::Benefit => {
                        let best_eff =
                            admitted.size.saturating_sub(admitted.case_fold_benefit);
                        let best_growth = best_eff.saturating_mul(sites.max(1));
                        let best_removed =
                            admitted.benefit.saturating_add(admitted.case_fold_benefit);
                        best_growth.saturating_sub(best_removed)
                            <= opts.inline_size_threshold
                    }
                });
        Some((
            name.to_string(),
            InlineBody {
                body: if can_ever_inline { f.body.clone() } else { Core::Unit },
                nodes: n,
                params: admitted.params,
                cases: admitted.cases,
                fold: admitted.fold,
                charge: admitted.charge,
                certain: admitted.certain,
                weight: admitted.weight,
                size: admitted.size,
                benefit: admitted.benefit,
                case_fold_benefit: admitted.case_fold_benefit,
                sites,
                recursive: admitted.recursive,
                required_isa: f.hints.required_isa,
            },
        ))
    };
    #[cfg(not(target_os = "wasi"))]
    if !trace {
        use rayon::prelude::*;
        let admitted_prog: Vec<Option<(String, InlineBody)>> =
            program.fns.par_iter().map(eval_candidate).collect();
        for item in admitted_prog.into_iter().flatten() {
            table.insert(item.0, item.1);
        }
        for f in foreign.iter() {
            if let Some((k, v)) = eval_candidate(f) {
                table.insert(k, v);
            }
        }
        return table;
    }
    for f in program.fns.iter().chain(foreign.iter()) {
        if let Some((k, v)) = eval_candidate(f) {
            table.insert(k, v);
        }
    }
    table
}

/// Why a unit's body is not admitted, in the order [`candidate`] checks
/// them. Spelled out so `CINCH_INLINE_TRACE` says which rule refused
/// rather than leaving a candidate's absence unexplained.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Refused {
    /// The entry unit, called from generated glue that is not Core.
    Entry,
    /// A value use: the unit is named somewhere that is not a saturated
    /// call, so a copy would not replace it everywhere.
    Value,
    /// An open parameter class the collector did not resolve.
    Open,
    /// Carries a quotation or a join, whose binding scope is its own.
    Scope,
    /// Too many nodes for the rule that would apply at its site count.
    Large,
    /// Called at no site, or at more than one with a body the multi-site
    /// rule does not admit.
    Sites,
}

impl Refused {
    fn name(self) -> &'static str {
        match self {
            Refused::Entry => "entry",
            Refused::Value => "value",
            Refused::Open => "open",
            Refused::Scope => "scope",
            Refused::Large => "large",
            Refused::Sites => "sites",
        }
    }
}

/// One unit's admission: what the copy needs when a rule takes it, or the
/// check that refused it. `sites` is its saturated direct call count, `n`
/// its body's node count, and `unfold` the class the body was classified
/// into.
struct Admitted {
    /// The callee's parameter classes.
    params: Vec<Class>,
    /// The parameters a copy's `Case` scrutinizes.
    cases: Vec<usize>,
    /// Whether every one of those arguments must be a constructor at the
    /// site, so the copy folds. False for a body small enough that a
    /// duplicated decision costs no more than the call.
    fold: bool,
    /// Whether the copy charges the growth budget.
    charge: bool,
    /// Whether the copy is certain: no site test at all (the class, and a
    /// zero-field constructor, whose body is a static block).
    certain: bool,
    /// The copy's cost on the model's scale (`weighted`).
    weight: usize,
    /// The benefit model's code size for the body ([`code_size`]).
    size: usize,
    /// The benefit model's per-site benefit ([`site_benefit`]).
    benefit: usize,
    /// Incremental fold benefit when all `cases` parameters arrive as known constructors.
    case_fold_benefit: usize,
    /// Whether the benefit model may credit a fold at the site: the same
    /// condition as [`Admitted::fold`], restated because the two models
    /// treat other non-folding decisions differently. A single-arm field
    /// projector keeps its check and receives no fold credit in either case.
    folds: bool,
    /// The callee is in a recursive group, so no copy may be made. The
    /// threshold model refuses it at admission; the benefit model admits the
    /// body (its size is what the site test reads) and refuses every site.
    recursive: bool,
}

/// Recognize a single constructor-field read without calls, computed
/// scrutinees, alternative branches or other work. Copying this body keeps
/// its case check intact: it does not assume the argument's constructor or
/// move a field computation. Normal admission and copy budgets still apply,
/// and the ownership pass derives the selected field's reference count at
/// its new site.
fn constructor_field_projector(f: &FnDef) -> bool {
    let Core::Case { scrut, alts } = &f.body else { return false };
    let Core::Var(parameter) = &**scrut else { return false };
    if parameter.0 >= f.arity() || alts.len() != 1 {
        return false;
    }
    let CPat::Con { fields, .. } = &alts[0].pat else { return false };
    let Core::Var(selected) = &*alts[0].body else { return false };
    fields.contains(selected)
}

fn candidate(
    f: &FnDef,
    program: &Program,
    tables: &Tables,
    values: &HashSet<String>,
    recursive: &HashSet<String>,
    unfold: &HashMap<String, Shape>,
    sites: usize,
    n: usize,
    opts: &SimplifyOptions,
) -> Result<Admitted, Refused> {
    let name = &f.id.symbol();
    // The entry unit is called from the generated exit glue, which is not
    // Core: inlining it anywhere is pointless, and keeping it out keeps the
    // entry visible.
    if program.main.as_ref().is_some_and(|m| &m.symbol() == name) {
        return Err(Refused::Entry);
    }
    // An unresolved parameter class (`Param`, which the collector left in a
    // body no concrete vector reached) would give a bound argument a `Raw`
    // binder while the body reads it as a borrowed case scrutinee, which
    // the ownership verifier refuses. A callee the inliner cannot type is
    // not inlined.
    if f.repr.params.iter().any(|c| c.is_param()) {
        return Err(Refused::Open);
    }
    if carries_quote(&f.body) || carries_join(&f.body) {
        return Err(Refused::Scope);
    }
    if sites == 0 {
        return Err(Refused::Sites);
    }
    // A nullary constructor's unit returns a static block, so a copy of it
    // is a constant, not work: it is certain, with no size test. A
    // constructor with fields allocates per copy; whether that is worth it
    // is the site test's question, so it is admitted with its own size and
    // benefit and refused there if it does not pay.
    if let Some((_, fields)) = f.ctor {
        let size = if fields == 0 { 0 } else { 5 + fields };
        return Ok(Admitted {
            params: Vec::new(),
            cases: Vec::new(),
            fold: false,
            charge: fields != 0,
            certain: fields == 0,
            weight: weighted(&f.body, tables),
            size,
            benefit: BENEFIT_CALL,
            case_fold_benefit: 0,
            folds: false,
            recursive: false,
        });
    }
    let params = || {
        (0..f.arity())
            .map(|i| f.repr.params.get(i).copied().map_or(Class::Raw, concrete))
            .collect()
    };
    let size = code_size(&f.body, tables);
    let is_recursive = recursive.contains(name.as_str());
    let valued = values.contains(name.as_str());
    if f.hints.inline == Some(crate::core::InlineHint::Always) && !is_recursive {
        return Ok(Admitted {
            params: params(),
            cases: Vec::new(),
            fold: false,
            charge: false,
            certain: true,
            weight: weighted(&f.body, tables),
            size,
            benefit: BENEFIT_CALL * 2,
            case_fold_benefit: 0,
            folds: false,
            recursive: false,
        });
    }
    let hint_inline = f.hints.inline == Some(crate::core::InlineHint::Inline) && !is_recursive;
    // The class rule is the threshold model's certain copy: a body cheap by
    // construction, under a per-shape node cap, is copied to every site with
    // no size test. The benefit model reaches the same conclusion from its
    // own numbers ([`SimplifyOptions::inline_small_size`]), so this arm is
    // only taken under the threshold model.
    if opts.inline_model == InlineModel::Threshold && !hint_inline {
        if let Some(shape) = unfold.get(name.as_str()) {
            if shape.cases == 0 {
                let cap = if shape.chain { opts.inline_unfold } else { opts.inline_small };
                if n <= cap {
                    return Ok(Admitted {
                        params: params(),
                        cases: Vec::new(),
                        fold: false,
                        charge: shape.chain,
                        certain: true,
                        weight: weighted(&f.body, tables),
                        size,
                        benefit: BENEFIT_CALL,
                        case_fold_benefit: 0,
                        folds: false,
                        recursive: is_recursive,
                    });
                }
            } else if n <= opts.inline_unfold_case {
                // A decision whose scrutinee is a parameter: small copies go
                // everywhere (a compare and a branch cost no more than the
                // call), larger ones only where the scrutinee argument is a
                // constructor so the copy folds.
                let mut cases = Vec::new();
                case_scrutinee_params(&f.body, &mut cases);
                let fold = n > opts.inline_unfold_small;
                return Ok(Admitted {
                    params: params(),
                    cases,
                    fold,
                    charge: true,
                    certain: true,
                    weight: weighted(&f.body, tables),
                    size,
                    benefit: BENEFIT_CALL,
                    case_fold_benefit: 0,
                    folds: fold,
                    recursive: is_recursive,
                });
            }
        }
    }
    // The risky path, shared by both models: a body that is not certain is
    // admitted only when it is small enough to be worth considering at all,
    // and each site then makes its own decision. A value use is refused
    // because the copy is no longer a replacement for every reference,
    // which is the size argument the class does not need.
    let weight = weighted(&f.body, tables);
    match opts.inline_model {
        InlineModel::Threshold => {
            if !hint_inline && weight > opts.inline_creation_threshold {
                return Err(Refused::Large);
            }
            if valued && !hint_inline {
                return Err(Refused::Value);
            }
            Ok(Admitted {
                params: params(),
                cases: Vec::new(),
                fold: false,
                charge: !hint_inline,
                certain: hint_inline,
                weight,
                size,
                benefit: if hint_inline { BENEFIT_CALL * 2 } else { BENEFIT_CALL },
                case_fold_benefit: 0,
                folds: false,
                recursive: is_recursive,
            })
        }
        // Flambda 2's definition-level classes
        // (`function_decl_inlining_decision_type.ml`): at or below
        // `small_function_size` the body is always inlined, above
        // `large_function_size` it is never considered, and between them a
        // site test decides. An explicit `#[inline]` raises the ceiling and
        // marks non-recursive candidates certain without requiring known-ctor
        // case folding.
        InlineModel::Benefit => {
            let max_size = if hint_inline {
                opts.inline_large_size.saturating_mul(2)
            } else {
                opts.inline_large_size
            };
            if size > max_size {
                return Err(Refused::Large);
            }
            let unfold_small = unfold
                .get(name.as_str())
                .copied()
                .filter(|s| s.cases == 0 && size <= opts.inline_small_size);
            if valued && !hint_inline && unfold_small.is_none() {
                return Err(Refused::Value);
            }
            let mut cases = Vec::new();
            case_scrutinee_params(&f.body, &mut cases);
            // A pure one-arm field read has no alternative branches to
            // duplicate. Keep its case rather than requiring a known
            // constructor at each call; later product-return lowering can
            // then see the caller taking apart that product directly.
            let folds = !hint_inline && !cases.is_empty() && !constructor_field_projector(f);
            let case_fold_benefit = if cases.is_empty() {
                0
            } else {
                fold_credit_with_params(&f.body, &cases, tables)
                    .saturating_sub(fold_credit(&f.body, tables))
            };
            Ok(Admitted {
                params: params(),
                cases,
                // Other decision-bearing bodies still require a fold:
                // duplicating alternatives adds arms without removing a
                // call inside them. The narrow field-read exception above
                // retains its one case and receives no fold credit.
                fold: folds,
                charge: !hint_inline && unfold_small.map_or(true, |s| s.chain),
                certain: hint_inline || size <= opts.inline_small_size,
                weight,
                size,
                benefit: site_benefit(&f.body, tables, folds)
                    + if hint_inline { BENEFIT_CALL } else { 0 },
                case_fold_benefit,
                folds,
                recursive: is_recursive,
            })
        }
    }
}


/// Whether the copy diagnostics run: always in a test build, and under
/// `CINCH_INLINE_CHECK` in any build, so a release compiler can be made to
/// check the invariant it is suspected of breaking.
fn check_copies() -> bool {
    use std::sync::LazyLock;
    static ON: LazyLock<bool> = LazyLock::new(|| {
        cfg!(debug_assertions) || std::env::var_os("CINCH_INLINE_CHECK").is_some()
    });
    *ON
}

/// Whether the candidate trace is on (`CINCH_INLINE_TRACE`).
fn opts_trace() -> bool {
    use std::sync::LazyLock;
    static ON: LazyLock<bool> = LazyLock::new(|| std::env::var_os("CINCH_INLINE_TRACE").is_some());
    *ON
}

/// The locals a copy of a callee's body reads free, sorted by id. A copy
/// before its substitution must have exactly its parameter ids free: any
/// other id is a local of the copy's original unit, which the copy does not
/// own, and the ownership verifier then reports it as a read of a dead
/// binder.
fn copy_free_locals(e: &Core) -> Vec<LocalId> {
    let mut out: Vec<LocalId> = Vec::new();
    free_locals_in(e, &mut out, true);
    out.sort_by_key(|l| l.0);
    out
}

/// Count the references to every unit in `e`: a saturated direct call of a
/// unit with its arity, or a value use (a bare reference, an unsaturated
/// application, or anything inside a quotation's retained body, where the
/// evaluator applies closures). `edges` collects every unit reference for
/// the recursion test.
#[crate::grows_stack]
fn collect_refs(
    e: &Core,
    arity: &HashMap<String, usize>,
    quoted: bool,
    calls: &mut HashMap<String, usize>,
    values: &mut HashSet<String>,
    edges: &mut Vec<String>,
) {
    match e {
        Core::Global(g, _) => {
            values.insert(g.to_string());
            edges.push(g.to_string());
        }
        Core::ClosureIs { fn_id, .. } => {
            values.insert(fn_id.to_string());
            edges.push(fn_id.to_string());
        }
        Core::App(head, args) => {
            match &**head {
                Core::Global(g, _) if !quoted && arity.get(g.as_str()) == Some(&args.len()) => {
                    *calls.entry(g.to_string()).or_insert(0) += 1;
                    edges.push(g.to_string());
                }
                other => collect_refs(other, arity, quoted, calls, values, edges),
            }
            for a in args {
                collect_refs(a, arity, quoted, calls, values, edges);
            }
            return;
        }
        Core::Quote { holes, body, .. } => {
            for h in holes {
                collect_refs(h, arity, quoted, calls, values, edges);
            }
            if let Some(body) = body {
                collect_refs(body, arity, true, calls, values, edges);
            }
            return;
        }
        Core::DeclsQuote { holes, .. } => {
            for h in holes {
                collect_refs(h, arity, quoted, calls, values, edges);
            }
            return;
        }
        _ => {}
    }
    for k in child_slots_imm(e) {
        collect_refs(k, arity, quoted, calls, values, edges);
    }
}



// ------------------------------------------------- the unfoldable class
//
// "Cheap by construction" is the class of bodies whose every node is work
// the code generator performs at the site of the node: a literal, a read of
// a binder the copy renames, a primop's instruction sequence, a projection,
// a value binder, a shallow decision, or a call to another unit in the same
// class. The class is what makes a dictionary method disappear at its call
// site, and it is transitive so a method that delegates to a method closes
// in one unfolding.
//
// The class deliberately excludes everything whose copy creates a new
// scope, a new allocation site, or an effect whose time matters: a closure
// (`Lam`), a quotation (a retained body with its own binding scope), a join
// (a per-unit identity), a lazy thunk, a storage effect, a dictionary
// construction, and a constructor application in value position (one block
// per copy instead of one per definition). A constructor application in
// scrutinee position is admitted because the decision over it folds, which
// is the "shallow case on a known constructor" the policy is about.
//
// Units in a recursive group never reach the class. That keeps the
// transitive walk acyclic, so it can be memoized, and it keeps a
// self-recursive worker out of the stack rule's way.

/// The facts one body accumulates while it is classified: whether it calls
/// a unit (a link the recursive rule may expand) and how many decisions it
/// carries (at most one).
#[derive(Clone, Copy, Default)]
struct Shape {
    /// A call whose head is a unit: an unfoldable link, or a constructor.
    chain: bool,
    /// `Case` nodes in the body.
    cases: usize,
}

/// Whether a body is in the unfoldable class, given `admit` for its
/// callees. `scrutinee` marks a position the decision over it folds.
#[crate::grows_stack]
fn unfold_body(
    e: &Core,
    tables: &Tables,
    admit: &dyn Fn(&str) -> bool,
    scrutinee: bool,
    shape: &mut Shape,
) -> bool {
    let value = |child: &Core, shape: &mut Shape| unfold_body(child, tables, admit, false, shape);
    match e {
        Core::Int(_) | Core::Wide(_)
        | Core::Bool(_)
        | Core::Unit
        | Core::ConstBig { .. }
        | Core::ConstBytes(_)
        | Core::ConstString { .. }
        | Core::ConstSym(_)
        | Core::StrLit(_)
        | Core::Var(_) => true,
        // A unit, an intrinsic or a foreign symbol used as a value is a
        // constant the module already carries, not an allocation.
        Core::Global(..) | Core::Prim(_) | Core::Foreign(_) => true,
        // A constructor with no fields is a static block, so a copy of it is
        // a constant. One with fields allocates per copy.
        Core::Ctor(id, _) => tables.ctors.get(id.as_str()).is_some_and(|(_, fields)| *fields == 0),
        Core::Proj(inner, _)
        | Core::DictProj(inner, ..)
        | Core::ClosureIs { closure: inner, .. }
        | Core::ClosureEnv { closure: inner, .. } => value(inner, shape),
        Core::Let(_, _, bound, body) => value(bound, shape) && value(body, shape),
        Core::App(head, args) => match &**head {
            Core::Prim(crate::core::PrimOp::Value(op)) if op.is_effectful() => false,
            Core::Prim(_) | Core::Foreign(_) => args.iter().all(|a| value(a, shape)),
            Core::Global(g, _) => {
                // A constructor unit is an allocation, admitted only where
                // the decision over it folds.
                if tables.ctors.contains_key(g.as_str()) {
                    return scrutinee && args.iter().all(|a| value(a, shape));
                }
                // An inline `prim` declaration (`f.meta.prim_body` / `program.prims`)
                // or compiler primitive unit (`f.prim`) lowers to an inline target-IR
                // sequence rather than an out-of-line function call: admit it as a
                // primitive leaf without marking `shape.chain`, so user-defined and
                // stdlib `prim`-backed typeclass methods always unfold cleanly.
                if tables.prim_bodies.contains(g.as_str())
                    || tables.prims.contains_key(g.as_str())
                    || prim_machine_global_op(g.as_str()).is_some_and(|op| op.arity() == args.len())
                {
                    return args.iter().all(|a| value(a, shape));
                }
                shape.chain = true;
                admit(&g.symbol()) && args.iter().all(|a| value(a, shape))
            }
            Core::Ctor(..) => scrutinee && args.iter().all(|a| value(a, shape)),
            // A call through a local, a projection or a closure is not a
            // unit call the class can follow.
            _ => false,
        },
        Core::Case { scrut, alts } => {
            shape.cases += 1;
            if shape.cases > 1 {
                return false;
            }
            if !unfold_body(scrut, tables, admit, true, shape) {
                return false;
            }
            alts.iter().all(|a| value(&a.body, shape))
        }
        Core::If(condition, then, otherwise) => {
            value(condition, shape) && value(&then.body, shape) && value(&otherwise.body, shape)
        }
        Core::Dup(_, _, body) | Core::Drop(_, _, body) => value(body, shape),
        _ => false,
    }
}

/// The parameters a body scrutinizes in a `Case`, in order. A copy of a
/// decision is admitted at a site only when each of these arguments is a
/// known constructor, so the copy folds in the same pass.
#[crate::grows_stack]
fn case_scrutinee_params(e: &Core, out: &mut Vec<usize>) {
    if let Core::Case { scrut, alts } = e {
        if let Core::Var(v) = &**scrut {
            if !out.contains(&v.0) {
                out.push(v.0);
            }
        }
        for a in alts {
            case_scrutinee_params(&a.body, out);
        }
        return;
    }
    if let Core::App(head, args) = e {
        case_scrutinee_params(head, out);
        for a in args {
            case_scrutinee_params(a, out);
        }
        return;
    }
    for child in child_slots_imm(e) {
        case_scrutinee_params(child, out);
    }
}

/// The unfoldable units of a program and of its foreign body table: names
/// whose bodies are in the class, with the shape each one has. Computed once
/// per program, before any copy, because the class reads declarations and
/// not sites.
fn unfoldable_units(
    program: &Program,
    foreign: &[FnDef],
    tables: &Tables,
    recursive: &HashSet<String>,
) -> HashMap<String, Shape> {
    let bodies: HashMap<&str, &Core> = program
        .fns
        .iter()
        .chain(foreign.iter())
        .filter(|f| {
            f.prim.is_none()
                && f.ctor.is_none()
                && !f.meta.prim_body
                && f.hints.inline != Some(crate::core::InlineHint::Never)
                && !f.hints.cold
        })
        .map(|f| (f.id.as_str(), &f.body))
        .collect();
    let mut known: HashMap<String, Option<Shape>> = HashMap::new();
    for f in program.fns.iter().chain(foreign.iter()) {
        let name = f.id.to_string();
        if known.contains_key(name.as_str()) {
            continue;
        }
        classify(&name, &bodies, tables, recursive, &mut known);
    }
    known
        .into_iter()
        .filter_map(|(name, shape)| shape.map(|s| (name, s)))
        .collect()
}

/// Every unit a body applies at the head of a saturated call, in order. The
/// class walk follows these and no other node, so this is the dependency
/// list it needs.
#[crate::grows_stack]
fn body_callees(e: &Core, out: &mut Vec<String>) {
    if let Core::App(head, args) = e {
        if let Core::Global(g, _) = &**head {
            if !out.iter().any(|x| x == g.as_str()) {
                out.push(g.to_string());
            }
        }
        body_callees(head, out);
        for a in args {
            body_callees(a, out);
        }
        return;
    }
    for child in child_slots_imm(e) {
        body_callees(child, out);
    }
}

/// Classify one unit, memoizing the answer. The graph is acyclic because
/// every recursive unit is excluded before this runs, but the provisional
/// `None` a name gets while it is being classified makes the walk total if
/// that ever stops being true: a cycle reads as not admitted instead of
/// recursing forever.
#[crate::grows_stack]
fn classify(
    name: &str,
    bodies: &HashMap<&str, &Core>,
    tables: &Tables,
    recursive: &HashSet<String>,
    known: &mut HashMap<String, Option<Shape>>,
) -> Option<Shape> {
    if recursive.contains(name) {
        known.insert(name.to_string(), None);
        return None;
    }
    if let Some(answer) = known.get(name) {
        return answer.clone();
    }
    let Some(body) = bodies.get(name) else {
        known.insert(name.to_string(), None);
        return None;
    };
    known.insert(name.to_string(), None);
    let mut callees: Vec<String> = Vec::new();
    body_callees(body, &mut callees);
    for callee in &callees {
        classify(callee, bodies, tables, recursive, known);
    }
    let admitted = |callee: &str| known.get(callee).is_some_and(Option::is_some);
    let mut shape = Shape::default();
    let answer = unfold_body(body, tables, &admitted, false, &mut shape).then_some(shape);
    known.insert(name.to_string(), answer.clone());
    answer
}


/// The units that are recursive, directly or through a cycle: the members of
/// every strongly connected component with more than one node, and every
/// unit with an edge to itself. Tarjan's algorithm, iterative so a deep call
/// graph cannot overflow the native stack.
fn recursive_units(edges: &HashMap<String, Vec<String>>) -> HashSet<String> {
    struct Node<'a> {
        name: &'a str,
        next: usize,
    }
    let mut index: HashMap<&str, usize> = HashMap::new();
    let mut low: HashMap<&str, usize> = HashMap::new();
    let mut on_stack: HashSet<&str> = HashSet::new();
    let mut stack: Vec<&str> = Vec::new();
    let mut out: HashSet<String> = HashSet::new();
    let mut counter = 0usize;
    for root in edges.keys() {
        if index.contains_key(root.as_str()) {
            continue;
        }
        let mut frames: Vec<Node> = vec![Node { name: root.as_str(), next: 0 }];
        index.insert(root.as_str(), counter);
        low.insert(root.as_str(), counter);
        counter += 1;
        stack.push(root.as_str());
        on_stack.insert(root.as_str());
        while let Some(frame) = frames.last_mut() {
            let name = frame.name;
            let children = edges.get(name).map(Vec::as_slice).unwrap_or(&[]);
            if frame.next < children.len() {
                let child = children[frame.next].as_str();
                frame.next += 1;
                let Some(child_edges) = edges.get(child) else { continue };
                let _ = child_edges;
                if !index.contains_key(child) {
                    index.insert(child, counter);
                    low.insert(child, counter);
                    counter += 1;
                    stack.push(child);
                    on_stack.insert(child);
                    frames.push(Node { name: child, next: 0 });
                } else if on_stack.contains(child) {
                    let i = index[child];
                    let l = low[name];
                    low.insert(name, l.min(i));
                }
                continue;
            }
            // Every child is done: close this node.
            let me = low[name];
            let parent = frames.len().checked_sub(2).map(|i| frames[i].name);
            frames.pop();
            if let Some(parent) = parent {
                let p = low[parent];
                low.insert(parent, p.min(me));
            }
            if Some(me) == low.get(name).copied() && index[name] == me {
                // `name` roots a component: pop it off the stack.
                let mut component: Vec<&str> = Vec::new();
                while let Some(top) = stack.pop() {
                    on_stack.remove(top);
                    component.push(top);
                    if top == name {
                        break;
                    }
                }
                let self_edge = edges
                    .get(name)
                    .is_some_and(|cs| cs.iter().any(|c| c == name));
                if component.len() > 1 || self_edge {
                    out.extend(component.into_iter().map(str::to_string));
                }
            }
        }
    }
    out
}

/// Inline every call site `table` admits in one unit's body. Returns the
/// nodes the copies added.
///
/// `stack` is the unfolding chain: a call to a unit already on it is
/// refused, which is what makes the recursion terminate when every bound
/// would otherwise be removed. `depth` is the number of links already
/// closed in this chain, bounded by `opts.inline_depth`.
fn known_constructor_value_in(
    e: &Core,
    known_ctors: &HashMap<LocalId, usize>,
    tables: &Tables,
) -> bool {
    ctor_app(e, tables).is_some()
        || matches!(e, Core::Var(v) if known_ctors.contains_key(v))
}

#[allow(clippy::too_many_arguments)]
#[crate::grows_stack]
fn inline_unit(
    e: &mut Core,
    table: &InlineTable,
    tables: &Tables,
    known_ctors: &mut HashMap<LocalId, usize>,
    fresh: &mut Fresh,
    budget: &mut usize,
    facts: &mut InlineFacts,
    t: &mut Ticks,
    stack: &mut Vec<String>,
    depth: usize,
    // Whether this position is inside a loop body (the enclosing unit is a
    // tail worker or a member of a recursive group), which divides the
    // benefit model's allowance at every site below it.
    loop_body: bool,
    // ISA bitmask guaranteed by the enclosing caller (`FnHints::required_isa`).
    caller_isa: u64,
    tally: &mut BenefitTally,
    opts: &SimplifyOptions,
) {
    // Children first, so a call nested in an argument is inlined before the
    // call whose argument it is.
    match e {
        Core::Let(l, _, value, body) => {
            inline_unit(value, table, tables, known_ctors, fresh, budget, facts, t, stack, depth, loop_body, caller_isa, tally, opts);
            let tag_opt = ctor_app(value, tables).or_else(|| match &**value {
                Core::Var(v) => known_ctors.get(v).copied(),
                _ => None,
            });
            let saved = tag_opt.map(|tag| (*l, known_ctors.insert(*l, tag)));
            inline_unit(body, table, tables, known_ctors, fresh, budget, facts, t, stack, depth, loop_body, caller_isa, tally, opts);
            if let Some((id, old)) = saved {
                match old {
                    Some(prev) => {
                        known_ctors.insert(id, prev);
                    }
                    None => {
                        known_ctors.remove(&id);
                    }
                }
            }
        }
        Core::Case { scrut, alts } => {
            inline_unit(scrut, table, tables, known_ctors, fresh, budget, facts, t, stack, depth, loop_body, caller_isa, tally, opts);
            let scrut_var = match &**scrut {
                Core::Var(v) => Some(*v),
                _ => None,
            };
            for alt in alts.iter_mut() {
                let saved = match (scrut_var, &alt.pat) {
                    (Some(v), CPat::Con { tag, .. }) => Some((v, known_ctors.insert(v, *tag))),
                    _ => None,
                };
                inline_unit(&mut alt.body, table, tables, known_ctors, fresh, budget, facts, t, stack, depth, loop_body, caller_isa, tally, opts);
                if let Some((v, old)) = saved {
                    match old {
                        Some(prev) => {
                            known_ctors.insert(v, prev);
                        }
                        None => {
                            known_ctors.remove(&v);
                        }
                    }
                }
            }
        }
        Core::App(head, args) => {
            inline_unit(head, table, tables, known_ctors, fresh, budget, facts, t, stack, depth, loop_body, caller_isa, tally, opts);
            for a in args {
                inline_unit(a, table, tables, known_ctors, fresh, budget, facts, t, stack, depth, loop_body, caller_isa, tally, opts);
            }
        }
        Core::Quote { holes, .. } => {
            // A quotation's retained body is a code unit of its own.
            for h in holes {
                inline_unit(h, table, tables, known_ctors, fresh, budget, facts, t, stack, depth, loop_body, caller_isa, tally, opts);
            }
            return;
        }
        Core::DeclsQuote { holes, .. } => {
            for h in holes {
                inline_unit(h, table, tables, known_ctors, fresh, budget, facts, t, stack, depth, loop_body, caller_isa, tally, opts);
            }
            return;
        }
        _ => {
            for k in child_slots(e) {
                inline_unit(k, table, tables, known_ctors, fresh, budget, facts, t, stack, depth, loop_body, caller_isa, tally, opts);
            }
        }
    }
    let Core::App(head, args) = e else { return };
    let Core::Global(g, _) = &**head else { return };
    let Some(callee) = table.get(&g.symbol()) else { return };
    if tables.arity.get(g.as_str()) != Some(&args.len()) {
        return;
    }
    // SIGILL soundness guard: never inline a function requiring ISA extensions
    // that the enclosing caller does not guarantee.
    if (caller_isa & callee.required_isa) != callee.required_isa {
        return;
    }
    // The stack rule: a unit already being unfolded in this chain is never
    // unfolded again, so a cycle of admitted units cannot recurse without
    // end. Independent of it, the depth cap bounds a long acyclic chain and
    // the unit's allowance bounds its growth.
    if depth >= opts.inline_depth || stack.iter().any(|name| name == &g.symbol()) {
        tally.refused_chain += 1;
        trace_refusal("chain", &g.symbol());
        return;
    }
    // A callee in a recursive group is refused at every site: its body
    // reaches itself, so a copy would be a copy of a function that calls
    // itself, and the stack rule alone would let the chain grow to the depth
    // cap. The threshold model also refuses it at admission; this test is
    // what makes the benefit model's admission safe.
    if callee.recursive {
        tally.refused_recursive += 1;
        trace_refusal("recursive", &g.symbol());
        return;
    }
    // A decision-bearing body is copied only where the decision folds: a
    // copy with an unknown scrutinee would duplicate the branch instead of
    // removing it. The test is about *duplication*, so it does not apply at
    // a body's only site: there the branch moves into the caller and the
    // callee is pruned, which is one copy of the decision either way.
    // Under the benefit model the fold is also what the benefit term
    // credits, so the two cannot disagree.
    let duplicated = callee.sites > 1;
    let all_cases_known = !callee.cases.is_empty()
        && callee.cases.iter().all(|i| {
            args.get(*i).is_some_and(|a| known_constructor_value_in(a, known_ctors, tables))
        });
    if callee.fold && duplicated && !all_cases_known {
        tally.refused_fold += 1;
        trace_refusal("fold", &g.symbol());
        return;
    }
    let added = callee.nodes;
    match opts.inline_model {
        // The site test (design/inline-unfolding-policy.md section 10): the
        // copy pays for the call it removes and for every argument that
        // already costs something, and an interesting argument pays more
        // because the copy will fold it. What is left is compared with the
        // use threshold.
        InlineModel::Threshold => {
            if !callee.certain {
                let mut discount = 10usize;
                for a in args.iter() {
                    discount += if trivial_arg(a, tables) {
                        10 * usize::from(interesting_arg(a, tables))
                    } else {
                        10 + 10 * usize::from(interesting_arg(a, tables))
                    };
                }
                if callee.weight.saturating_sub(discount) > opts.inline_use_threshold {
                    tally.refused_size += 1;
                    trace_refusal("size", &g.symbol());
                    return;
                }
            }
        }
        // Flambda 2's site test
        // (`simplify/inlining/call_site_inlining_decision.ml:211-310`):
        // `size * sites - benefit <= threshold`. The body's code exists once
        // per site after the copies and once now, so the growth is
        // `size * sites` against the `size` already there; the call the copy
        // removes is inside the benefit, so no separate subtraction is
        // needed. A body at or below `small_function_size` skips the test
        // (`Always_inline`), and a site inside a loop body divides its
        // allowance because the copy is entered on every iteration while the
        // benefit is paid once.
        InlineModel::Benefit => {
            if !callee.certain {
                let site_fold_bonus = if all_cases_known {
                    callee.case_fold_benefit
                } else {
                    0
                };
                // When every `Case` parameter arrives as a known constructor at
                // this site, `known-constructor` deletes the untaken arms in
                // the very next pass, so the folded copy does not pay their size.
                let effective_size = callee.size.saturating_sub(site_fold_bonus);
                let growth = effective_size.saturating_mul(callee.sites.max(1));
                let removed = callee.benefit.saturating_add(site_fold_bonus);
                let allowance = if loop_body {
                    opts.inline_size_threshold / opts.inline_loop_discount.max(1)
                } else {
                    opts.inline_size_threshold
                };
                if growth.saturating_sub(removed) > allowance {
                    tally.refused_size += 1;
                    trace_refusal("size", &g.symbol());
                    return;
                }
            }
        }
    }
    // What the copy grows the program by: its nodes less the call it
    // replaces (the head and the argument slots). A delegation such as a
    // specialised comparator (`lam x y = Ord_Nat.< x y`) replaces one call
    // with another and grows nothing, so charging its whole size spent the
    // budget on no growth at all and left the sites after it refused.
    let growth = added.saturating_sub(args.len() + 1);
    if callee.charge {
        if growth > *budget {
            tally.refused_budget += 1;
            trace_refusal("budget", &g.symbol());
            return;
        }
        *budget -= growth;
    }
    tally.inlined += 1;
    facts.sites += 1;
    facts.nodes += added as u32;
    if opts_trace() {
        eprintln!(
            "cinch-inline: {} <= {} ({} nodes, {} site(s))",
            current_unit(),
            g.symbol(),
            added,
            facts.sites
        );
    }
    facts.callees.push(g.to_string());
    t.fire(Rule::Inline);
    let name = g.symbol().clone();
    let args = args.clone();
    let mut copy = callee.body.clone();
    let mut renames: HashMap<LocalId, LocalId> = HashMap::new();
    rename_binders(&mut copy, &mut renames, fresh);
    if fresh.projection.is_some() { fresh.copied(&GlobalId::from_interned(name.clone()), &renames); }
    // The parameters are renamed to fresh ids before any substitution. The
    // copy is then closed over ids no caller expression can mention: the
    // parameters are `LocalId(0..arity)`, and a caller's own locals use the
    // same numbers, so substituting a parameter directly would leave a
    // `Var(k)` that a later parameter's substitution could rewrite.
    let params: Vec<LocalId> = (0..args.len()).map(|_| fresh.local()).collect();
    for (i, p) in params.iter().enumerate() {
        subst(&mut copy, LocalId(i), &Core::Var(*p));
    }
    if check_copies() {
        // The invariant the substitution relies on: after the binder and
        // parameter renaming, every local the copy reads free is one of its
        // parameters (a body need not read all of them). A local outside
        // that set is one the copy does not own: the original unit's binder,
        // which the caller's body cannot supply, and which the ownership
        // verifier then refuses.
        let free = copy_free_locals(&copy);
        let mut want = params.clone();
        want.sort_by_key(|l| l.0);
        assert!(
            free.iter().all(|l| want.contains(l)),
            "inline: the copy of {} at {} reads free locals {:?} outside its parameters {:?}: {:?}",
            name,
            current_unit(),
            free,
            want,
            copy
        );
    }
    // A local argument is substituted where the parameter is read. Any other
    // argument is bound to a fresh local in the order the language
    // evaluates it, so nothing moves past an effect and a parameter read
    // twice reads the same value.
    let mut bound: Vec<(LocalId, Class, Core)> = Vec::new();
    for (i, a) in args.iter().enumerate() {
        let p = params[i];
        if matches!(a, Core::Var(_)) {
            subst(&mut copy, p, a);
            continue;
        }
        let t = fresh.local();
        let class = callee.params.get(i).copied().unwrap_or(Class::Raw);
        subst(&mut copy, p, &Core::Var(t));
        if fresh.projection.is_some() { fresh.copied_local(&GlobalId::from_interned(name.clone()), LocalId(i), t); }
        bound.push((t, class, a.clone()));
    }
    for (t, class, value) in bound.into_iter().rev() {
        copy = Core::Let(t, class, Box::new(value), Box::new(copy));
    }
    // The recursive half: the copy's own calls are offered the same rule
    // with the callee on the stack. Without this a delegation stays a call
    // (`Eq_Nat.==` would still name `natCmp` through a second wrapper), and
    // the chain is what the depth cap and the stack bound.
    stack.push(name.to_string());
    inline_unit(&mut copy, table, tables, known_ctors, fresh, budget, facts, t, stack, depth + 1, loop_body, caller_isa, tally, opts);
    stack.pop();
    *e = copy;
}

/// Give one binder a fresh id, checking the copy's own invariant: the body
/// binds each id once. Two binders of one body sharing an id means one of
/// them was already a copy, and renaming it here would make the two into one
/// binder (a capture the ownership verifier then reports as a read of a dead
/// local).
fn fresh_binder(x: &mut LocalId, renames: &mut HashMap<LocalId, LocalId>, fresh: &mut Fresh) {
    let id = fresh.local();
    let old = *x;
    if renames.insert(old, id).is_some() && check_copies() {
        panic!(
            "inline: two binders of one body share id {} in {}, so a copy would capture it",
            old.0,
            current_unit()
        );
    }
    *x = id;
}

/// Give every binder of `e` a fresh local id: a copy of a callee's body must
/// not share a binder with its original or capture one of the caller's.
/// Parameter ids are not binders here, so they stay for the substitution
/// that follows.
fn rename_binders(e: &mut Core, renames: &mut HashMap<LocalId, LocalId>, fresh: &mut Fresh) {
    rename_binders_scoped(e, renames, fresh, &mut Vec::new());
}

#[crate::grows_stack]
fn rename_binders_scoped(
    e: &mut Core,
    renames: &mut HashMap<LocalId, LocalId>,
    fresh: &mut Fresh,
    joins: &mut Vec<(JoinId, JoinId)>,
) {
    let rename = |x: &mut LocalId, renames: &HashMap<LocalId, LocalId>| {
        if let Some(n) = renames.get(x) {
            *x = *n;
        }
    };
    match e {
        // A use of a binder: the whole point of the pass. Every `Var` the
        // copy reads through a renamed binder is renamed with it, which is
        // what makes the copy closed over its parameters alone. Dropping
        // this arm leaves the copy reading the original's ids, which the
        // caller's body does not bind.
        Core::Var(x) => rename(x, renames),
        Core::Global(..) | Core::Ctor(..) | Core::Prim(_) | Core::Foreign(_) => {}
        Core::Int(_) | Core::Wide(_)
        | Core::ConstBig { .. }
        | Core::ConstBytes(_)
        | Core::ConstString { .. }
        | Core::ConstSym(_)
        | Core::Bool(_)
        | Core::Unit
        | Core::SpliceVal(_)
        | Core::Fault
        | Core::EvAllocEntry
        | Core::Bubble
        | Core::Zero(_)
        | Core::LazyAlloc
        | Core::BoxAlloc
        | Core::StrLit(_)
        | Core::SyntaxLit(..) => {}
        Core::Dup(x, _, body) | Core::Drop(x, _, body) => {
            rename(x, renames);
            rename_binders_scoped(body, renames, fresh, joins);
        }
        Core::Release(rel) => {
            let crate::core::CoreRelease { block, moved, rest, token, body  } = &mut **rel;
            rename(block, renames);
            for (x, _) in moved.iter_mut().chain(rest.iter_mut()) {
                rename(x, renames);
            }
            if let Some(t) = token {
                rename(t, renames);
            }
            rename_binders_scoped(body, renames, fresh, joins);
        }
        Core::Reuse { token, args, .. } => {
            rename(token, renames);
            for a in args {
                rename_binders_scoped(a, renames, fresh, joins);
            }
        }
        Core::BoxInit(x, v, _) | Core::RefSet(x, v, _) | Core::LazyInit(x, v) => {
            rename(x, renames);
            rename_binders_scoped(v, renames, fresh, joins);
        }
        Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::Demand(d, _)
        | Core::Proj(d, _)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. } => {
            rename_binders_scoped(d, renames, fresh, joins);
        }
        Core::DictProj(d, ..) => rename_binders_scoped(d, renames, fresh, joins),
        Core::App(head, args) => {
            rename_binders_scoped(head, renames, fresh, joins);
            for a in args {
                rename_binders_scoped(a, renames, fresh, joins);
            }
        }
        Core::InstDict(_, args, _) => {
            for a in args {
                rename_binders_scoped(a, renames, fresh, joins);
            }
        }
        Core::Lam { env, .. } => {
            for a in env {
                rename_binders_scoped(a, renames, fresh, joins);
            }
        }
        Core::Let(x, _, v, body) => {
            rename_binders_scoped(v, renames, fresh, joins);
            fresh_binder(x, renames, fresh);
            rename_binders_scoped(body, renames, fresh, joins);
        }
        Core::Case { scrut, alts } => {
            rename_binders_scoped(scrut, renames, fresh, joins);
            for a in alts {
                match &mut a.pat {
                    CPat::Var(x, _) => fresh_binder(x, renames, fresh),
                    CPat::Con { fields, .. } => {
                        for x in fields.iter_mut() {
                            fresh_binder(x, renames, fresh);
                        }
                    }
                    CPat::Wild => {}
                }
                rename_binders_scoped(&mut a.body, renames, fresh, joins);
            }
        }
        Core::Join { id, params, body, rest } => {
            let original = *id;
            *id = fresh.join();
            for (x, _) in params.iter_mut() {
                fresh_binder(x, renames, fresh);
            }
            // A join's own target is in scope only in rest. Its body can
            // still jump to targets belonging to the enclosing copy.
            rename_binders_scoped(body, renames, fresh, joins);
            joins.push((original, *id));
            rename_binders_scoped(rest, renames, fresh, joins);
            joins.pop();
        }
        Core::Jump { id, args } => {
            for a in args {
                rename_binders_scoped(a, renames, fresh, joins);
            }
            if let Some((_, renamed)) = joins.iter().rev().find(|(original, _)| *original == *id) {
                *id = *renamed;
            }
        }
        Core::If(c, th, el) => {
            rename_binders_scoped(c, renames, fresh, joins);
            rename_binders_scoped(&mut th.body, renames, fresh, joins);
            rename_binders_scoped(&mut el.body, renames, fresh, joins);
        }
        Core::Quote { holes, .. } => {
            for h in holes {
                rename_binders_scoped(h, renames, fresh, joins);
            }
        }
        Core::DeclsQuote { holes, .. } => {
            for h in holes {
                rename_binders_scoped(h, renames, fresh, joins);
            }
        }
    }
}

/// True when every mention of `l` inside `e` is only as the scrutinee of a
/// `Case` or the container of a `Proj` (so sinking `let l = Ctor a1..ak` into
/// `e` lets `known_constructor` / `projection` fold away the allocation).
#[crate::grows_stack]
fn only_scrutinized_or_proj(e: &Core, l: LocalId) -> bool {
    match e {
        Core::Var(x) => *x != l,
        Core::Case { scrut, alts } => {
            let scrut_ok = matches!(&**scrut, Core::Var(x) if *x == l)
                || only_scrutinized_or_proj(scrut, l);
            scrut_ok && alts.iter().all(|a| only_scrutinized_or_proj(&a.body, l))
        }
        Core::Proj(d, _) => {
            matches!(&**d, Core::Var(x) if *x == l) || only_scrutinized_or_proj(d, l)
        }
        Core::App(h, args) => {
            only_scrutinized_or_proj(h, l)
                && args.iter().all(|a| only_scrutinized_or_proj(a, l))
        }
        Core::Quote { .. } | Core::DeclsQuote { .. } => false,
        _ => {
            let mut ok = true;
            visit_children(e, &mut |child| {
                if ok && !only_scrutinized_or_proj(child, l) {
                    ok = false;
                }
            });
            ok
        }
    }
}

// Before counting, a lifted lambda or under-saturated global with only
// captured values is just a record. Moving it across an independent test
// cannot move a computation. The stack pass still checks every transfer.
fn callback_record(e: &Core, tables: &Tables) -> bool {
    match e {
        Core::Lam { env, .. } => env.iter().all(capture_value),
        Core::App(head, args) => matches!(&**head, Core::Global(id, _)
            if tables.arity.get(id.as_str()).is_some_and(|n| args.len() < *n))
            && !args.is_empty() && args.iter().all(capture_value),
        _ => false,
    }
}

#[derive(PartialEq)]
enum Destination<'a> {
    Return,
    Capture,
    Store,
    Invoke,
    Slot(&'a str, usize),
    Unknown,
}

fn destination<'a>(e: &'a Core, id: LocalId, tables: &Tables) -> Destination<'a> {
    let local = |v: &Core| matches!(v, Core::Var(k) if *k == id);
    match e {
        Core::Let(alias, _, rhs, rest) if local(rhs) && !mentions(rest, id) =>
            destination(rest, *alias, tables),
        // Observe the destination beyond independent work, including a
        // possible suspension. Sinking retains the entire arm under the
        // binding so the frame pass still sees every capture.
        Core::Let(key, _, rhs, rest) if *key != id && !mentions(rhs, id) =>
            destination(rest, id, tables),
        _ if local(e) => Destination::Return,
        Core::Lam { .. } if mentions(e, id) => Destination::Capture,
        _ if ctor_app(e, tables).is_some() && mentions(e, id) => Destination::Store,
        Core::App(head, args) if local(head) && !args.iter().any(|a| mentions(a, id)) =>
            Destination::Invoke,
        Core::App(head, args) => {
            if let (Core::Global(g, _), Some(i)) = (&**head, args.iter().position(local)) {
                return Destination::Slot(g.as_str(), i);
            }
            Destination::Unknown
        }
        _ => Destination::Unknown,
    }
}

fn split_callback(id: LocalId, yes: &Core, no: &Core, tables: &Tables) -> bool {
    use Destination::*;
    let a = destination(yes, id, tables);
    let b = destination(no, id, tables);
    a != b && a != Unknown && b != Unknown
        && (matches!(a, Invoke | Slot(..)) || matches!(b, Invoke | Slot(..)))
}

/// Partial escape split (pre-RC SROA): sink `let l = Ctor a1..ak in If/Case`
/// into only the branches that mention `l` when either at least one branch does
/// not mention `l` (dead-branch sinking) or at least one branch only scrutinizes
/// `l` in `Case`/`Proj` (allowing `known_constructor` + `DeadBinder` to remove
/// the allocation completely on the non-escaping path).
fn sink_partial_escape(e: &mut Core, tables: &Tables, fresh: &mut Fresh) -> bool {
    let Core::Let(l, c, value, body) = e else { return false };
    let callback = callback_record(value, tables);
    if (!callback && ctor_app(value, tables).is_none()) || carries_quote(body) {
        return false;
    }
    let mut l = *l;
    let mut body = body;
    if callback {
        // Follow only exclusive, representation-preserving copies. On
        // success the final alias becomes the binder on the first arm.
        while matches!(&**body, Core::Let(..)) {
            let Core::Let(alias, class, rhs, rest) = &mut **body else { unreachable!() };
            if class != c || !matches!(&**rhs, Core::Var(k) if *k == l) || mentions(rest, l) {
                return false;
            }
            l = *alias;
            body = rest;
        }
        let Core::If(_, yes, no) = &**body else { return false };
        if !split_callback(l, &yes.body, &no.body, tables) {
            return false;
        }
    }
    let c = *c;
    match &**body {
        Core::If(cond, th, el) if !mentions(cond, l) => {
            let in_t = mentions(&th.body, l);
            let in_e = mentions(&el.body, l);
            let should_sink = callback || (in_t ^ in_e)
                || (in_t && in_e && (only_scrutinized_or_proj(&th.body, l) || only_scrutinized_or_proj(&el.body, l)));
            if !should_sink {
                return false;
            }
            let val = (**value).clone();
            let Core::If(cond, mut th, mut el) = std::mem::replace(&mut **body, Core::Unit) else {
                unreachable!()
            };
            if in_t {
                th.0.body = Box::new(Core::Let(l, c, Box::new(val.clone()), th.0.body));
            }
            if in_e {
                let target_l = if in_t {
                    let nl = fresh.local();
                    subst(&mut el.0.body, l, &Core::Var(nl));
                    nl
                } else {
                    l
                };
                el.0.body = Box::new(Core::Let(target_l, c, Box::new(val), el.0.body));
            }
            *e = Core::If(cond, th, el);
            true
        }
        Core::Case { scrut, alts } if !mentions(scrut, l) && alts.len() >= 2 && alts.len() <= 4 => {
            let flags: Vec<(bool, bool)> = alts
                .iter()
                .map(|a| {
                    let used = mentions(&a.body, l);
                    let elim = used && only_scrutinized_or_proj(&a.body, l);
                    (used, elim)
                })
                .collect();
            let used_count = flags.iter().filter(|(u, _)| *u).count();
            let any_elim = flags.iter().any(|(_, el)| *el);
            if used_count == 0 || (used_count == alts.len() && !any_elim) {
                return false;
            }
            let val = (**value).clone();
            let Core::Case { scrut, mut alts } = std::mem::replace(&mut **body, Core::Unit) else {
                unreachable!()
            };
            let mut used_first = false;
            for (alt, (used, _)) in alts.iter_mut().zip(flags) {
                if !used {
                    continue;
                }
                let target_l = if used_first {
                    let nl = fresh.local();
                    subst(&mut alt.body, l, &Core::Var(nl));
                    nl
                } else {
                    used_first = true;
                    l
                };
                let prev = std::mem::replace(&mut alt.body, Box::new(Core::Unit));
                alt.body = Box::new(Core::Let(target_l, c, Box::new(val.clone()), prev));
            }
            *e = Core::Case { scrut, alts };
            true
        }
        _ => false,
    }
}

/// Worker/wrapper product-parameter unboxing (dual of CPR):
/// for a unit `f` whose body immediately destructures a uniform single-constructor
/// product parameter `p` (1..=3 non-wide fields) without otherwise using `p`, and
/// that has at least one saturated call site passing a matching constructor
/// application at `p` (especially self-recursive accumulator loops), emit an
/// unboxed worker `f#ww` taking the unpacked fields directly, rewrite direct
/// constructor-argument calls inside `f#ww` and across the program to `f#ww`,
/// and turn `f` into a tiny non-recursive wrapper so `inline` + `known_constructor`
/// unfold any remaining calls.
fn unbox_product_params(program: &mut Program, tables: &mut Tables, fresh: &mut Fresh) -> bool {
    struct Candidate {
        fn_idx: usize,
        name: String,
        param_idx: usize,
        tag: usize,
        fields: Vec<LocalId>,
        classes: Vec<Class>,
    }

    #[crate::grows_stack]
    fn collect_ctor_call_sites(
        e: &Core,
        tables: &Tables,
        plans: &std::collections::BTreeMap<String, crate::core::CtorLayout>,
        sites: &mut HashSet<(GlobalId, usize, usize, usize, usize)>,
    ) {
        match e {
            Core::App(h, args) => {
                if let Core::Global(g, _) = &**h {
                    let arity = args.len();
                    for (pi, arg) in args.iter().enumerate() {
                        if let Core::App(ch, cargs) = arg {
                            if let Core::Ctor(cid, _) = &**ch {
                                if let Some(&(tag, k)) = tables.ctors.get(cid.as_str()) {
                                    if cargs.len() == k && !plans.contains_key(cid.as_str()) {
                                        sites.insert((g.clone(), arity, pi, tag, k));
                                    }
                                }
                            }
                        }
                    }
                }
                collect_ctor_call_sites(h, tables, plans, sites);
                for a in args {
                    collect_ctor_call_sites(a, tables, plans, sites);
                }
            }
            Core::Let(_, _, v, b) | Core::Join { body: v, rest: b, .. } => {
                collect_ctor_call_sites(v, tables, plans, sites);
                collect_ctor_call_sites(b, tables, plans, sites);
            }
            Core::If(c, t, f) => {
                collect_ctor_call_sites(c, tables, plans, sites);
                collect_ctor_call_sites(&t.body, tables, plans, sites);
                collect_ctor_call_sites(&f.body, tables, plans, sites);
            }
            Core::Case { scrut, alts } => {
                collect_ctor_call_sites(scrut, tables, plans, sites);
                for a in alts {
                    collect_ctor_call_sites(&a.body, tables, plans, sites);
                }
            }
            Core::Lam { env, .. }
            | Core::InstDict(_, env, _)
            | Core::Reuse { args: env, .. } => {
                for a in env {
                    collect_ctor_call_sites(a, tables, plans, sites);
                }
            }
            Core::Jump { args, .. } => {
                for a in args {
                    collect_ctor_call_sites(a, tables, plans, sites);
                }
            }
            Core::DeclsQuote { holes, .. } => {
                for h in holes {
                    collect_ctor_call_sites(h, tables, plans, sites);
                }
            }
            Core::Quote { holes, body, .. } => {
                for h in holes {
                    collect_ctor_call_sites(h, tables, plans, sites);
                }
                if let Some(b) = body {
                    collect_ctor_call_sites(b, tables, plans, sites);
                }
            }
            Core::DictProj(x, ..)
            | Core::Proj(x, _)
            | Core::ClosureIs { closure: x, .. }
            | Core::ClosureEnv { closure: x, .. }
            | Core::Demand(x, _)
            | Core::LazyInit(_, x)
            | Core::BoxInit(_, x, _)
            | Core::BoxGet(x, _)
            | Core::BoxClear(x, _)
            | Core::RefSet(_, x, _)
            | Core::Dup(_, _, x)
            | Core::Drop(_, _, x) => collect_ctor_call_sites(x, tables, plans, sites),
            Core::Release(rel) => collect_ctor_call_sites(&rel.body, tables, plans, sites),
            _ => {}
        }
    }

    #[crate::grows_stack]
    fn rewrite_direct_calls_batch(
        e: &mut Core,
        self_id: &GlobalId,
        rewrites: &HashMap<GlobalId, (GlobalId, usize, usize, usize, usize)>,
        tables: &Tables,
        plans: &std::collections::BTreeMap<String, crate::core::CtorLayout>,
    ) {
        match e {
            Core::App(h, args) => {
                for a in args.iter_mut() {
                    rewrite_direct_calls_batch(a, self_id, rewrites, tables, plans);
                }
                let matched = if let Core::Global(g, _) = &**h {
                    if g != self_id {
                        rewrites.get(g).cloned()
                    } else {
                        None
                    }
                } else {
                    None
                };
                if let Some((ww, arity, param_idx, tag, k)) = matched {
                    if args.len() == arity {
                        let matches_ctor = match &args[param_idx] {
                            Core::App(ch, cargs) => matches!(&**ch, Core::Ctor(cid, _)
                                if tables.ctors.get(cid.as_str()) == Some(&(tag, k))
                                    && cargs.len() == k
                                    && !plans.contains_key(cid.as_str())),
                            _ => false,
                        };
                        if matches_ctor {
                            let Core::App(_, cargs) = std::mem::replace(&mut args[param_idx], Core::Unit) else {
                                unreachable!()
                            };
                            let mut new_args = Vec::with_capacity(args.len() - 1 + k);
                            let old_args = std::mem::take(args);
                            for (i, a) in old_args.into_iter().enumerate() {
                                if i == param_idx {
                                    new_args.extend(cargs.clone());
                                } else {
                                    new_args.push(a);
                                }
                            }
                            *h = Box::new(Core::Global(ww, vec![]));
                            *args = new_args;
                            return;
                        }
                    }
                }
                rewrite_direct_calls_batch(h, self_id, rewrites, tables, plans);
            }
            Core::Let(_, _, v, b) | Core::Join { body: v, rest: b, .. } => {
                rewrite_direct_calls_batch(v, self_id, rewrites, tables, plans);
                rewrite_direct_calls_batch(b, self_id, rewrites, tables, plans);
            }
            Core::If(c, t, f) => {
                rewrite_direct_calls_batch(c, self_id, rewrites, tables, plans);
                rewrite_direct_calls_batch(&mut t.body, self_id, rewrites, tables, plans);
                rewrite_direct_calls_batch(&mut f.body, self_id, rewrites, tables, plans);
            }
            Core::Case { scrut, alts } => {
                rewrite_direct_calls_batch(scrut, self_id, rewrites, tables, plans);
                for a in alts {
                    rewrite_direct_calls_batch(&mut a.body, self_id, rewrites, tables, plans);
                }
            }
            Core::Lam { env, .. }
            | Core::InstDict(_, env, _)
            | Core::Reuse { args: env, .. } => {
                for a in env {
                    rewrite_direct_calls_batch(a, self_id, rewrites, tables, plans);
                }
            }
            Core::Jump { args, .. } => {
                for a in args {
                    rewrite_direct_calls_batch(a, self_id, rewrites, tables, plans);
                }
            }
            Core::DeclsQuote { holes, .. } => {
                for h in holes {
                    rewrite_direct_calls_batch(h, self_id, rewrites, tables, plans);
                }
            }
            Core::Quote { holes, body, .. } => {
                for h in holes {
                    rewrite_direct_calls_batch(h, self_id, rewrites, tables, plans);
                }
                if let Some(b) = body {
                    rewrite_direct_calls_batch(b, self_id, rewrites, tables, plans);
                }
            }
            Core::DictProj(x, ..)
            | Core::Proj(x, _)
            | Core::ClosureIs { closure: x, .. }
            | Core::ClosureEnv { closure: x, .. }
            | Core::Demand(x, _)
            | Core::LazyInit(_, x)
            | Core::BoxInit(_, x, _)
            | Core::BoxGet(x, _)
            | Core::BoxClear(x, _)
            | Core::RefSet(_, x, _)
            | Core::Dup(_, _, x)
            | Core::Drop(_, _, x) => rewrite_direct_calls_batch(x, self_id, rewrites, tables, plans),
            Core::Release(rel) => rewrite_direct_calls_batch(&mut rel.body, self_id, rewrites, tables, plans),
            _ => {}
        }
    }

    let existing: HashSet<GlobalId> = program.fns.iter().map(|f| f.id.clone()).collect();
    let mut ctor_call_sites: HashSet<(GlobalId, usize, usize, usize, usize)> = HashSet::new();
    for caller in &program.fns {
        if caller.prim.is_none() && caller.ctor.is_none() && !caller.meta.prim_body {
            collect_ctor_call_sites(&caller.body, tables, &program.plans, &mut ctor_call_sites);
        }
    }
    if ctor_call_sites.is_empty() {
        return false;
    }
    // A worker with word parameters cannot stand in for an aggregate ABI.
    let non_word = |class: &Class| matches!(class, Class::Wide | Class::Val { .. });
    let mut candidates: Vec<Candidate> = Vec::new();
    for (idx, f) in program.fns.iter().enumerate() {
        if f.prim.is_some()
            || f.ctor.is_some()
            || f.meta.prim_body
            || program.main.as_ref() == Some(&f.id)
            || f.id.symbol().matches("#ww").count() >= 2
            || f.repr.params.len() != f.arity()
            || f.repr.params.iter().any(non_word)
            || f.repr.result.as_ref().is_some_and(non_word)
        {
            continue;
        }
        let Core::Case { scrut, alts } = &f.body else { continue };
        let Core::Var(LocalId(pi)) = &**scrut else { continue };
        let pi = *pi;
        if pi >= f.arity() || f.repr.params[pi] != Class::Obj {
            continue;
        }
        if f.meta.dicts.iter().any(|(d, _)| *d == pi) {
            continue;
        }
        if alts.len() != 1 || alts[0].weight.is_some() {
            continue;
        }
        let CPat::Con { tag, fields, classes } = &alts[0].pat else { continue };
        let k = fields.len();
        if k == 0 || k > 3 || classes.len() != k || classes.iter().any(non_word) {
            continue;
        }
        if f.arity() - 1 + k > 8 {
            continue;
        }
        if !ctor_call_sites.contains(&(f.id.clone(), f.arity(), pi, *tag, k)) {
            continue;
        }
        let ww_name = format!("{}#ww", f.id.symbol());
        if existing.contains(&GlobalId::from_interned(ww_name.as_str().into())) {
            continue;
        }
        if carries_quote(&f.body) || mentions(&alts[0].body, LocalId(pi)) {
            continue;
        }
        candidates.push(Candidate {
            fn_idx: idx,
            name: f.id.to_string(),
            param_idx: pi,
            tag: *tag,
            fields: fields.clone().into_vec(),
            classes: classes.clone().into_vec(),
        });
    }
    if candidates.is_empty() {
        return false;
    }

    let mut new_workers: Vec<FnDef> = Vec::new();
    let mut rewrites: Vec<(String, String, usize, usize, usize, usize)> = Vec::new();
    for cand in candidates {
        let f = &mut program.fns[cand.fn_idx];
        let arity = f.arity();
        let k = cand.fields.len();
        let pi = cand.param_idx;
        let ww_name = format!("{}#ww", cand.name);

        let Core::Case { mut alts, .. } = std::mem::replace(&mut f.body, Core::Unit) else {
            unreachable!()
        };
        let mut ww_body = alts.remove(0).body;

        // Build clean parameter remapping for `ww_body`:
        // old params 0..pi -> 0..pi
        // unpacked fields[0..k] -> pi..(pi+k)
        // old params (pi+1)..arity -> (pi+k)..(arity-1+k)
        let mut renames: HashMap<LocalId, LocalId> = HashMap::new();
        for j in 0..arity {
            if j < pi {
                renames.insert(LocalId(j), LocalId(j));
            } else if j > pi {
                renames.insert(LocalId(j), LocalId(j + k - 1));
            }
        }
        for (m, fld) in cand.fields.iter().enumerate() {
            renames.insert(*fld, LocalId(pi + m));
        }
        let mut ww_fresh = Fresh { local: arity + k - 1, join: fresh.join, projection: None, unit: None };
        rename_binders(&mut ww_body, &mut renames, &mut ww_fresh);
        fresh.join = ww_fresh.join;
        fresh.local = fresh.local.max(ww_fresh.local);

        let mut ww_params: Vec<String> = Vec::with_capacity(arity - 1 + k);
        let mut ww_param_classes: Vec<Class> = Vec::with_capacity(arity - 1 + k);
        for j in 0..arity {
            if j == pi {
                for m in 0..k {
                    ww_params.push(format!("v{}", pi + m));
                    ww_param_classes.push(cand.classes[m]);
                }
            } else {
                let nj = if j < pi { j } else { j + k - 1 };
                ww_params.push(format!("v{nj}"));
                ww_param_classes.push(f.repr.params[j]);
            }
        }

        let mut ww_meta = replace_parameter_meta(f, pi, k);
        // Avoid stale narrow widths on the newly unpacked parameters.
        for pc in &mut ww_meta.contract.params {
            pc.narrow = None;
        }

        let ww_def = FnDef {
            id: GlobalId::from_interned(ww_name.clone().into()),
            params: ww_params,
            body: *ww_body,
            prim: None,
            ctor: None,
            hints: f.hints.clone(),
            meta: ww_meta,
            repr: crate::core::UnitRepr {
                tparams: 0,
                params: ww_param_classes.clone(),
                fields: Vec::new(),
                result: f.repr.result,
                ..Default::default()
            },
        };

        if let Some(projection) = fresh.projection.as_deref_mut() {
            projection.project_unit(&f.id, &ww_def.id, ww_def.params.len(), &renames);
            for (m, field) in cand.fields.iter().enumerate() {
                projection.copy_local(&f.id, *field, &f.id, LocalId(arity + m));
            }
        }
        // Rebuild `f` as a tiny non-recursive wrapper calling `ww`.
        let wrapper_fields: Vec<LocalId> = (0..k).map(|m| LocalId(arity + m)).collect();
        let mut call_args: Vec<Core> = Vec::with_capacity(arity - 1 + k);
        for j in 0..arity {
            if j == pi {
                for &wf in &wrapper_fields {
                    call_args.push(Core::Var(wf));
                }
            } else {
                call_args.push(Core::Var(LocalId(j)));
            }
        }
        f.body = Core::Case {
            scrut: Box::new(Core::Var(LocalId(pi))),
            alts: vec![CAlt {
                pat: CPat::Con {
                    tag: cand.tag,
                    fields: (wrapper_fields).into(),
                    classes: (cand.classes).into(),
                },
                body: Box::new(Core::App(Box::new(Core::Global(GlobalId::from_interned(ww_name.clone().into()), vec![])), call_args)),
                weight: None,
            }],
        };
        if let Some(projection) = fresh.projection.as_deref_mut() { projection.retain(f); }
        fresh.local = fresh.local.max(arity + k);

        tables.arity.insert(ww_name.clone(), arity - 1 + k);
        tables.params.insert(ww_name.clone(), ww_param_classes);
        rewrites.push((cand.name, ww_name, arity, pi, cand.tag, k));
        new_workers.push(ww_def);
    }

    program.fns.extend(new_workers);
    let rewrite_map: HashMap<GlobalId, (GlobalId, usize, usize, usize, usize)> = rewrites
        .into_iter()
        .map(|(target, ww, arity, pi, tag, k)| (GlobalId::from_interned(target.into()), (GlobalId::from_interned(ww.into()), arity, pi, tag, k)))
        .collect();
    for f in program.fns.iter_mut() {
        if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body {
            continue;
        }
        let self_id = f.id.clone();
        rewrite_direct_calls_batch(&mut f.body, &self_id, &rewrite_map, tables, &program.plans);
    }
    true
}

/// One past the largest local any unit mentions: every fresh local the pass
/// makes exceeds it.
fn max_local(program: &Program) -> usize {
    let mut next = 0;
    for f in &program.fns {
        crate::core::walk_locals(&f.body, &mut |l| next = next.max(l.0 + 1));
    }
    next
}

/// One past the largest join id any unit mentions.
fn max_join(program: &Program) -> usize {
    #[crate::grows_stack]
    fn go(e: &Core, next: &mut usize) {
        if let Core::Join { id, .. } | Core::Jump { id, .. } = e {
            *next = (*next).max(id.0 + 1);
        }
        for child in child_slots_imm(e) {
            go(child, next);
        }
    }
    let mut next = 0;
    for f in &program.fns {
        go(&f.body, &mut next);
    }
    next
}

// ------------------------------------------------- dead-unit elimination
//
// Inlining is the pass that makes the frame allocation pass matter (it moves
// an allocation from a callee into its caller's activation), but a copy
// leaves the callee's body behind: a unit whose every call site was inlined
// is never called again, and one that a rewrite emptied is never called at
// all. Those units are code the artifact still pays for, and they are what
// keeps the inliner's per-unit allowances the binding constraint rather
// than the size of the program.
//
// `prune` is a reachability sweep over the call graph with the program's
// real roots, run after inlining and before reference counting:
//
// - `program.main`, the synthesized entry adapter;
// - every `foreign export` target, and every Wasm world binding's
//   implementation unit (the C or component side calls those, not Core);
// - every instance's dictionary unit and its methods (a dictionary's words
//   are code pointers, so a method is reached through a `DictProj` the scan
//   cannot see through);
// - every constructor unit, because the layout table's ids and the tags a
//   `case` compares against name them, and a block built by another module
//   carries one of those ids;
// - every `prim` declaration's unit, whose content is inline target IR
//   rather than a Core body;
// - every boundary layout plan's unit (`repr(C)` and friends);
// - every unit of a module an object or package build emits
//   (`emit_modules`), because an interface value of that module may be
//   called from outside the artifact.
//
// A unit is then live when a live unit mentions it, directly or as the
// `Lam` of a closure, and everything else is removed. "Mentions" is the
// conservative relation: any `Core::Global`, `Core::Ctor` or `Lam`'s unit in
// any position, including a quotation's retained body, which code
// generation emits as part of the unit that writes it.
//
// The relations this relies on: a dictionary's method units are referenced
// by the `InstanceDef` (rooted), a constructor's unit by the layout table
// (rooted), and no `Core::Global` names a unit outside `program.fns` for a
// unit this program must emit (`Prim` and `Foreign` name runtime symbols,
// not units).

/// The units removed by [`prune`], for the artifact manifest.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PruneReport {
    /// The units left after the sweep.
    pub kept: usize,
    /// The units removed.
    pub removed: usize,
    /// The Core nodes those units held (the IR the artifact no longer
    /// carries).
    pub removed_nodes: usize,
}

/// Whether `unit` is the root `name` itself or a unit derived from it. A
/// derivation continues with a separator: `@` for a representation variant,
/// `.` for a member or companion symbol, `#` for a tail worker.
fn derived_from(unit: &str, name: &str) -> bool {
    unit.len() >= name.len()
        && unit.starts_with(name)
        && (unit.len() == name.len()
            || matches!(unit.as_bytes()[name.len()], b'@' | b'.' | b'#'))
}

/// Remove every unit no live unit can reach, with the program's real roots
/// (`keep`, in addition to the ones the program itself names): an object or
/// package build's emitted modules and its object roots.
pub fn prune(program: &mut Program, keep: &[String]) -> PruneReport {
    prune_excluding(program, keep, &HashSet::new())
}

/// [`prune`], with the blanket roots (every constructor, primitive,
/// boundary plan and instance) withheld from the units of `excluded`
/// modules: a library object built for a target leaves out the modules
/// that target never selects (a platform backend imported only `when os
/// darwin`, on Linux), and their bindings stay only if a live unit really
/// reaches them.
pub fn prune_excluding(program: &mut Program, keep: &[String], excluded: &HashSet<String>) -> PruneReport {
    let in_excluded = |name: &str| symbol_has_module_prefix(name, excluded);
    let present: HashSet<&str> = program.fns.iter().map(|f| f.id.as_str()).collect();
    let mut live: HashSet<String> = HashSet::new();
    let mut work: Vec<String> = Vec::new();
    let root = |name: &str, live: &mut HashSet<String>, work: &mut Vec<String>| {
        if present.contains(name) && live.insert(name.to_string()) {
            work.push(name.to_string());
        }
    };
    if let Some(main) = &program.main {
        root(&main.symbol(), &mut live, &mut work);
    }
    if let Some(gh) = &program.global_heap {
        root(&gh.unit, &mut live, &mut work);
    }
    for name in program.plans.keys() {
        if !in_excluded(name) {
            root(name, &mut live, &mut work);
        }
    }
    for plan in program.foreigns.values() {
        if plan.export && !in_excluded(&plan.unit) {
            root(&plan.unit, &mut live, &mut work);
        }
    }
    // An instance of an excluded module lives only when a live body builds
    // its dictionary; the rest are roots with their methods.
    let methods_of: HashMap<&str, &Vec<GlobalId>> =
        program.instances.iter().map(|i| (i.id.as_str(), &i.methods)).collect();
    let mut live_instances: HashSet<String> = HashSet::new();
    for inst in &program.instances {
        if in_excluded(&inst.id.symbol()) {
            continue;
        }
        live_instances.insert(inst.id.to_string());
        root(&inst.id.symbol(), &mut live, &mut work);
        for m in &inst.methods {
            root(&m.symbol(), &mut live, &mut work);
        }
    }
    for f in &program.fns {
        if (f.ctor.is_some() || f.prim.is_some() || f.meta.prim_body) && !in_excluded(&f.id.symbol()) {
            root(&f.id.symbol(), &mut live, &mut work);
        }
    }
    // A root also covers every unit derived from it: a representation
    // variant (`name@RT`, the copy the object roots' class vectors name),
    // a member or companion symbol (`name.clo`, `name.app`,
    // `name.object-closure`), and a tail worker (`name#tail`). Missing the
    // `@` variants is what left a demanded unit out of the object.
    let mut names: Vec<&str> = program.fns.iter().map(|f| f.id.as_str()).collect();
    names.sort_unstable();
    for name in keep {
        let start = names.partition_point(|unit| *unit < name.as_str());
        for unit in &names[start..] {
            if !unit.starts_with(name.as_str()) {
                break;
            }
            if derived_from(unit, name) {
                root(unit, &mut live, &mut work);
            }
        }
    }
    // The call graph's edges: every unit a body names, in any position.
    let bodies: HashMap<&str, &Core> = program
        .fns
        .iter()
        .filter(|f| f.prim.is_none() && f.ctor.is_none() && !f.meta.prim_body)
        .map(|f| (f.id.as_str(), &f.body))
        .collect();
    let mut mentioned: Vec<String> = Vec::new();
    // Every name a live body mentions, units or not: the foreign wrappers
    // of an excluded module stay only if one of these calls them.
    let mut reached: HashSet<String> = HashSet::new();
    while let Some(unit) = work.pop() {
        let Some(body) = bodies.get(unit.as_str()) else { continue };
        mentioned.clear();
        unit_mentions(body, &mut mentioned);
        if !excluded.is_empty() {
            reached.extend(mentioned.iter().cloned());
        }
        for name in &mentioned {
            if present.contains(name.as_str()) && live.insert(name.clone()) {
                work.push(name.clone());
            }
            if let Some(methods) = methods_of.get(name.as_str()) {
                if live_instances.insert(name.clone()) {
                    for m in methods.iter() {
                        if present.contains(m.as_str()) && live.insert(m.to_string()) {
                            work.push(m.to_string());
                        }
                    }
                }
            }
        }
    }
    // A data type is laid out whole: once any of its constructors is live
    // at a class vector, so are its siblings at that vector (they have no
    // bodies to follow). Code generation builds some prelude types itself
    // and checks every constructor's payload against what it builds.
    let siblings = |f: &FnDef| {
        f.repr.data.as_ref().map(|d| (d.clone(), f.id.symbol()[crate::repr::base_unit(&f.id.symbol()).len()..].to_string()))
    };
    let live_types: HashSet<(String, String)> = program
        .fns
        .iter()
        .filter(|f| f.ctor.is_some() && live.contains(f.id.as_str()))
        .filter_map(siblings)
        .collect();
    for f in &program.fns {
        if f.ctor.is_some() && siblings(f).is_some_and(|k| live_types.contains(&k)) {
            live.insert(f.id.to_string());
        }
    }
    let before: usize = program.fns.len();
    let mut removed_nodes = 0;
    program.fns.retain(|f| {
        let keep = live.contains(f.id.as_str());
        if !keep {
            removed_nodes += nodes(&f.body);
        }
        keep
    });
    // The per-unit facts name units too; a removed unit's entry is stale.
    program.inline.retain(|unit, _| live.contains(unit));
    program.frame.retain(|unit, _| live.contains(unit));
    if !excluded.is_empty() {
        program.foreigns.retain(|name, plan| plan.export || !in_excluded(name) || reached.contains(name));
        program.instances.retain(|i| !in_excluded(&i.id.symbol()) || live_instances.contains(i.id.as_str()));
    }
    PruneReport { kept: program.fns.len(), removed: before - program.fns.len(), removed_nodes }
}

/// [`unit_mentions`] for a caller outside the pass: every unit, instance
/// and foreign name `e` mentions, appended to `out`.
pub fn units_mentioned(e: &Core, out: &mut Vec<String>) {
    unit_mentions(e, out);
}

/// Every unit named inside the retained body of a quotation in `e`. Code
/// generation reifies such a body into a constant array whose words hold
/// each named unit's static closure storage (`U.clo`), and that storage is
/// module-local, so only a module that defines the unit can emit it.
#[crate::grows_stack]
pub fn units_quoted(e: &Core, out: &mut Vec<String>) {
    if let Core::Quote { holes, body, .. } = e {
        for h in holes {
            units_quoted(h, out);
        }
        if let Some(b) = body {
            unit_mentions(b, out);
        }
        return;
    }
    for k in child_slots_imm(e) {
        units_quoted(k, out);
    }
}

/// Every unit the body `e` names anywhere: a direct call or a `Global` in
/// value position, a constructor unit, and the unit behind a `Lam`'s code
/// pointer. Recurses through every child, including a quotation's retained
/// body, which code generation emits inline.
#[crate::grows_stack]
fn unit_mentions(e: &Core, out: &mut Vec<String>) {
    match e {
        Core::Global(g, _) | Core::Ctor(g, _) => out.push(g.to_string()),
        // The instance whose dictionary this builds (its methods are
        // reached through it, `prune_excluding`).
        Core::InstDict(g, ..) => out.push(g.to_string()),
        // A string literal is a static block of its representation
        // constructor, and a reuse allocates the constructor it names.
        Core::ConstString { ctor, .. } | Core::Reuse { ctor, .. } => out.push(ctor.to_string()),
        Core::Foreign(name) => out.push(name.clone()),
        Core::Lam { fn_id, .. } | Core::ClosureIs { fn_id, .. } => out.push(fn_id.to_string()),
        Core::App(h, args) => {
            unit_mentions(h, out);
            for a in args {
                unit_mentions(a, out);
            }
            return;
        }
        Core::Quote { holes, body, .. } => {
            for h in holes {
                unit_mentions(h, out);
            }
            if let Some(b) = body {
                unit_mentions(b, out);
            }
            return;
        }
        _ => {}
    }
    for k in child_slots_imm(e) {
        unit_mentions(k, out);
    }
}

// Preserve guarded self calls until specialization has had a chance
// to prove the callbacks cannot yield and erase their abort arms.
fn expose_trace_loops(program: &mut Program) {
    for f in &mut program.fns {
        crate::check::expose_traced_self_calls(&mut f.body, &f.id, f.params.len());
    }
}

fn prim_may_yield(prim: &PrimOp) -> bool {
    use crate::core::EvOp;
    match prim {
        // Forcing an effectful computation can abort during acquisition,
        // before a resource exists to be released.
        PrimOp::Force => true,
        PrimOp::Ev { op, .. } => !matches!(op, EvOp::IsYielding | EvOp::TraceSite),
        _ => false,
    }
}

/// Eliminate `evIsYielding` bubble guards around expressions that cannot
/// yield after specialization (e.g., `SeqResult.bind` / `SeqOption.bind`
/// specialized to a pure continuation), and restore inlining on functions
/// whose compiler-synthesized `ev_noinline` is no longer needed.
fn strip_dead_ev_checks(program: &mut Program, foreign: &[FnDef]) -> bool {
    let mut defined: HashSet<String> = HashSet::new();
    for f in program.fns.iter().chain(foreign.iter()) {
        defined.insert(f.id.to_string());
    }
    let mut may_yield: HashSet<String> = HashSet::new();
    let mut edges: Vec<(String, Vec<String>)> = Vec::new();
    for f in program.fns.iter().chain(foreign.iter()) {
        if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body {
            continue;
        }
        // A checked non-yielding callback may call opaque library
        // functions. Their bodies are unavailable with a prebuilt base,
        // but the checked effect row still bounds this call. Retain the
        // conservative graph walk for handlers and open rows.
        if f.meta.no_evidence_yield && !core_has_ev_or_bubble(&f.body) {
            continue;
        }
        let mut direct = false;
        let mut callees = Vec::new();
        collect_yield_info(&f.body, &defined, &mut direct, &mut callees);
        if direct {
            may_yield.insert(f.id.to_string());
        } else if !callees.is_empty() {
            edges.push((f.id.to_string(), callees));
        }
    }
    loop {
        let mut grew = false;
        for (name, callees) in &edges {
            if !may_yield.contains(name) && callees.iter().any(|c| may_yield.contains(c)) {
                may_yield.insert(name.clone());
                grew = true;
            }
        }
        if !grew {
            break;
        }
    }

    let mut changed = false;
    for f in program.fns.iter_mut() {
        if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body {
            continue;
        }
        if strip_yield_guards_in(&mut f.body, &may_yield, &defined) {
            changed = true;
        }
        if f.meta.ev_noinline && !core_has_ev_or_bubble(&f.body) {
            f.meta.ev_noinline = false;
            f.hints.inline = None;
            changed = true;
        }
    }
    changed
}

#[crate::grows_stack]
fn collect_yield_info(
    e: &Core,
    defined: &HashSet<String>,
    direct: &mut bool,
    callees: &mut Vec<String>,
) {
    match e {
        Core::Prim(prim) if prim_may_yield(prim) => {
            *direct = true;
            return;
        }
        Core::EvAllocEntry | Core::Demand(..) | Core::Foreign(_) => {
            *direct = true;
            return;
        }
        Core::App(head, args) => {
            match head.as_ref() {
                Core::Global(g, _) => {
                    if defined.contains(g.as_str()) {
                        callees.push(g.to_string());
                    } else {
                        *direct = true;
                    }
                }
                Core::Prim(prim) if prim_may_yield(prim) => {
                    *direct = true;
                }
                Core::Prim(_) | Core::Ctor(..) => {}
                other => {
                    *direct = true;
                    collect_yield_info(other, defined, direct, callees);
                }
            }
            for a in args {
                collect_yield_info(a, defined, direct, callees);
            }
            return;
        }
        Core::Quote { holes, body, .. } => {
            for h in holes {
                collect_yield_info(h, defined, direct, callees);
            }
            if let Some(b) = body {
                collect_yield_info(b, defined, direct, callees);
            }
            return;
        }
        _ => {}
    }
    for k in child_slots_imm(e) {
        collect_yield_info(k, defined, direct, callees);
    }
}

#[crate::grows_stack]
fn expr_may_yield(e: &Core, may_yield: &HashSet<String>, defined: &HashSet<String>) -> bool {
    match e {
        Core::Prim(prim) if prim_may_yield(prim) => return true,
        Core::EvAllocEntry | Core::Demand(..) | Core::Foreign(_) => return true,
        Core::App(head, args) => {
            let head_yields = match head.as_ref() {
                Core::Global(g, _) => !defined.contains(g.as_str()) || may_yield.contains(g.as_str()),
                Core::Prim(prim) => prim_may_yield(prim),
                Core::Ctor(..) => false,
                _ => true,
            };
            if head_yields {
                return true;
            }
            return args.iter().any(|a| expr_may_yield(a, may_yield, defined));
        }
        Core::Quote { holes, body, .. } => {
            return holes.iter().any(|h| expr_may_yield(h, may_yield, defined))
                || body
                    .as_deref()
                    .is_some_and(|b| expr_may_yield(b, may_yield, defined));
        }
        _ => {}
    }
    child_slots_imm(e)
        .into_iter()
        .any(|k| expr_may_yield(k, may_yield, defined))
}

fn is_ev_is_yielding_call(e: &Core) -> bool {
    matches!(
        e,
        Core::App(head, _)
            if matches!(
                head.as_ref(),
                Core::Prim(PrimOp::Ev {
                    op: crate::core::EvOp::IsYielding,
                    ..
                })
            )
    )
}

#[crate::grows_stack]
fn strip_yield_guards_in(
    e: &mut Core,
    may_yield: &HashSet<String>,
    defined: &HashSet<String>,
) -> bool {
    let mut changed = false;
    match e {
        Core::App(head, args) => {
            if strip_yield_guards_in(head, may_yield, defined) {
                changed = true;
            }
            for a in args {
                if strip_yield_guards_in(a, may_yield, defined) {
                    changed = true;
                }
            }
        }
        Core::Quote { holes, body, .. } => {
            for h in holes {
                if strip_yield_guards_in(h, may_yield, defined) {
                    changed = true;
                }
            }
            if let Some(b) = body {
                if strip_yield_guards_in(b, may_yield, defined) {
                    changed = true;
                }
            }
        }
        _ => {
            for k in child_slots(e) {
                if strip_yield_guards_in(k, may_yield, defined) {
                    changed = true;
                }
            }
        }
    }

    if let Core::Let(r, _, rhs, body) = e {
        if let Some(success) = closed_loop::fallthrough(*r, body) {
            if !expr_may_yield(rhs, may_yield, defined) {
                if matches!(success, Core::Var(v) if v == r) {
                    *e = std::mem::replace(rhs.as_mut(), Core::Unit);
                } else {
                    *body = Box::new(success.clone());
                }
                return true;
            }
        }
        let can_strip = matches!(
            body.as_ref(),
            Core::If(cond, then_b, _)
                if is_ev_is_yielding_call(cond)
                    && matches!(then_b.body.as_ref(), Core::Bubble | Core::Zero(_))
        ) && !expr_may_yield(rhs, may_yield, defined);
        if can_strip {
            let r_id = *r;
            let else_body = match std::mem::replace(body.as_mut(), Core::Unit) {
                Core::If(_, _, else_b) => else_b.0.body,
                _ => unreachable!(),
            };
            if matches!(else_body.as_ref(), Core::Var(r2) if *r2 == r_id) {
                let rhs_val = std::mem::replace(rhs.as_mut(), Core::Unit);
                *e = rhs_val;
            } else {
                *body = else_body;
            }
            changed = true;
        }
    }
    changed
}

#[crate::grows_stack]
fn core_has_ev_or_bubble(e: &Core) -> bool {
    match e {
        Core::Prim(PrimOp::Ev { .. }) | Core::EvAllocEntry | Core::Bubble => return true,
        Core::App(head, args) => {
            return core_has_ev_or_bubble(head) || args.iter().any(core_has_ev_or_bubble);
        }
        Core::Quote { holes, body, .. } => {
            return holes.iter().any(core_has_ev_or_bubble)
                || body.as_deref().is_some_and(core_has_ev_or_bubble);
        }
        _ => {}
    }
    child_slots_imm(e).into_iter().any(core_has_ev_or_bubble)
}

#[cfg(test)]
mod prim_fold_tests {
    use super::*;
    use crate::core::CBranch;

    fn empty_tables() -> Tables {
        Tables {
            ctors: HashMap::new(),
            lambdas: HashMap::new(),
            static_records: HashMap::new(),
            static_wrappers: HashMap::new(),
            arity: HashMap::new(),
            params: HashMap::new(),
            instances: HashMap::new(),
            prim_bodies: HashSet::new(),
            prims: HashMap::new(),
        }
    }

    #[test]
    fn local_escape_destinations() {
        use Destination::*;
        let mut tables = empty_tables();
        tables.ctors.insert("Cell".into(), (0, 1));
        let id = LocalId(1);
        let alias = LocalId(2);
        let through = |body| Core::Let(alias, Class::Obj, Box::new(Core::Var(id)), Box::new(body));
        let call = |head| Core::App(Box::new(head), vec![Core::Var(alias)]);
        let invoke = Core::App(Box::new(Core::Var(alias)), vec![Core::Int(3)]);
        let stored = call(Core::Ctor(GlobalId::new("Cell"), vec![]));
        let captured = Core::Lam {
            fn_id: GlobalId::new("worker"),
            env: vec![Core::Var(alias)].into(),
            classes: vec![].into(),
        };
        let passed = call(Core::Global(GlobalId::new("callee"), vec![]));
        let prefix = |rhs| Core::Let(LocalId(3), Class::Obj, Box::new(rhs), Box::new(Core::Var(id)));
        assert!(destination(&prefix(Core::Int(1)), id, &tables) == Return);
        assert!(destination(&prefix(call(Core::Var(id))), id, &tables) == Unknown);
        assert!(destination(&through(invoke), id, &tables) == Invoke);
        assert!(destination(&through(Core::Var(alias)), id, &tables) == Return);
        assert!(destination(&through(stored), id, &tables) == Store);
        assert!(destination(&through(captured), id, &tables) == Capture);
        assert!(destination(&through(passed), id, &tables) == Slot("callee", 0));
        assert!(destination(&through(call(Core::Var(LocalId(3)))), id, &tables) == Unknown);
        assert!(destination(&through(call(Core::Var(id))), id, &tables) == Unknown);
    }

    #[test]
    fn writes_keep_their_place_and_visit_the_stored_value() {
        let place = LocalId(1);
        let source = LocalId(2);
        let alias = LocalId(3);
        let rhs = Box::new(Core::Var(source));
        for mut write in [
            Core::RefSet(place, rhs.clone(), Class::TObj),
            Core::BoxInit(place, rhs.clone(), Class::TObj),
            Core::LazyInit(place, rhs),
        ] {
            assert!(expr_mentions_any(&write, &[alias, place]));
            assert!(expr_mentions_any(&write, &[source]));
            assert!(!expr_mentions_any(&write, &[alias]));
            assert!(names_place(&write, place));
            assert!(!names_place(&write, source));

            subst(&mut write, place, &Core::Var(alias));
            assert!(names_place(&write, alias));
            assert!(!expr_mentions_any(&write, &[place]));
            assert!(expr_mentions_any(&write, &[source]));
        }
    }

    fn run_pass(mut e: Core) -> Core {
        let tables = empty_tables();
        let mut scope = Scope::default();
        let classes = HashMap::new();
        let occ = HashMap::new();
        let opts = SimplifyOptions::default();
        let mut fresh = Fresh { local: 100, join: 0, projection: None, unit: None };
        let mut ticks = Ticks::default();
        pass(&mut e, &mut scope, &tables, &classes, &occ, &opts, &mut fresh, &mut ticks);
        e
    }

    fn prim_app(op: PrimOp, args: Vec<Core>) -> Core {
        Core::App(Box::new(Core::Prim(op)), args)
    }

    #[test]
    fn algebraic_identities_and_absorbing_elements() {
        let x = Core::Var(LocalId(0));
        let add = PrimOp::Arith { ty: Scalar::I64, op: ArithOp::Add, mode: ArithMode::Wrapping };
        let sub = PrimOp::Arith { ty: Scalar::I64, op: ArithOp::Sub, mode: ArithMode::Wrapping };
        let mul = PrimOp::Arith { ty: Scalar::I64, op: ArithOp::Mul, mode: ArithMode::Wrapping };
        let and = PrimOp::Bit { ty: Scalar::U64, op: BitOp::And };
        let or = PrimOp::Bit { ty: Scalar::U64, op: BitOp::Or };
        let xor = PrimOp::Bit { ty: Scalar::U64, op: BitOp::Xor };
        let shl = PrimOp::Shift { ty: Scalar::U64, op: ShiftOp::Shl, checked: false };
        let shr = PrimOp::Shift { ty: Scalar::U64, op: ShiftOp::Shr, checked: false };

        assert!(alpha_eq(&run_pass(prim_app(add, vec![x.clone(), Core::Int(0)])), &x));
        assert!(alpha_eq(&run_pass(prim_app(add, vec![Core::Int(0), x.clone()])), &x));
        assert!(alpha_eq(&run_pass(prim_app(sub, vec![x.clone(), Core::Int(0)])), &x));
        assert!(alpha_eq(&run_pass(prim_app(sub, vec![x.clone(), x.clone()])), &Core::Int(0)));
        assert!(alpha_eq(&run_pass(prim_app(mul, vec![x.clone(), Core::Int(1)])), &x));
        assert!(alpha_eq(&run_pass(prim_app(mul, vec![Core::Int(1), x.clone()])), &x));
        assert!(alpha_eq(&run_pass(prim_app(mul, vec![x.clone(), Core::Int(0)])), &Core::Int(0)));
        assert!(alpha_eq(&run_pass(prim_app(mul, vec![Core::Int(0), x.clone()])), &Core::Int(0)));
        assert!(alpha_eq(&run_pass(prim_app(and, vec![x.clone(), Core::Int(0)])), &Core::Int(0)));
        assert!(alpha_eq(&run_pass(prim_app(and, vec![x.clone(), x.clone()])), &x));
        assert!(alpha_eq(&run_pass(prim_app(or, vec![x.clone(), Core::Int(0)])), &x));
        assert!(alpha_eq(&run_pass(prim_app(or, vec![x.clone(), x.clone()])), &x));
        assert!(alpha_eq(&run_pass(prim_app(xor, vec![x.clone(), Core::Int(0)])), &x));
        assert!(alpha_eq(&run_pass(prim_app(xor, vec![x.clone(), x.clone()])), &Core::Int(0)));
        assert!(alpha_eq(&run_pass(prim_app(shl, vec![x.clone(), Core::Int(0)])), &x));
        assert!(alpha_eq(&run_pass(prim_app(shr, vec![x.clone(), Core::Int(0)])), &x));
    }

    #[test]
    fn redundant_mask_folding() {
        let x = Core::Var(LocalId(0));
        let and = PrimOp::Bit { ty: Scalar::U64, op: BitOp::And };
        let or = PrimOp::Bit { ty: Scalar::U64, op: BitOp::Or };

        // bit_and(bit_and(x, 0xFF), 0x0F) -> bit_and(x, 0x0F)
        let nested_and = prim_app(and, vec![prim_app(and, vec![x.clone(), Core::Int(0xFF)]), Core::Int(0x0F)]);
        let expected_and = prim_app(and, vec![x.clone(), Core::Int(0x0F)]);
        assert!(alpha_eq(&run_pass(nested_and), &expected_and));

        // Disjoint masks collapse all the way to 0 when x is speculatable
        let disjoint_and = prim_app(and, vec![prim_app(and, vec![x.clone(), Core::Int(0xF0)]), Core::Int(0x0F)]);
        assert!(alpha_eq(&run_pass(disjoint_and), &Core::Int(0)));

        // bit_or(bit_or(x, 0x10), 0x01) -> bit_or(x, 0x11)
        let nested_or = prim_app(or, vec![prim_app(or, vec![x.clone(), Core::Int(0x10)]), Core::Int(0x01)]);
        let expected_or = prim_app(or, vec![x.clone(), Core::Int(0x11)]);
        assert!(alpha_eq(&run_pass(nested_or), &expected_or));
    }

    #[test]
    fn constant_folding_and_dead_branch_elimination() {
        let add_i64 = PrimOp::Arith { ty: Scalar::I64, op: ArithOp::Add, mode: ArithMode::Wrapping };
        let add_u8 = PrimOp::Arith { ty: Scalar::U8, op: ArithOp::Add, mode: ArithMode::Wrapping };
        let and_u64 = PrimOp::Bit { ty: Scalar::U64, op: BitOp::And };
        let eq_i64 = PrimOp::Cmp { ty: Scalar::I64, op: CmpOp::Eq };
        let lt_u8 = PrimOp::Cmp { ty: Scalar::U8, op: CmpOp::Lt };

        assert!(alpha_eq(&run_pass(prim_app(add_i64, vec![Core::Int(3), Core::Int(4)])), &Core::Int(7)));
        // U8 wrapping: 250 + 10 = 4
        assert!(alpha_eq(&run_pass(prim_app(add_u8, vec![Core::Int(250), Core::Int(10)])), &Core::Int(4)));
        assert!(alpha_eq(&run_pass(prim_app(and_u64, vec![Core::Int(0xAB), Core::Int(0x0F)])), &Core::Int(0x0B)));
        assert!(alpha_eq(&run_pass(prim_app(eq_i64, vec![Core::Int(7), Core::Int(7)])), &Core::Bool(true)));
        assert!(alpha_eq(&run_pass(prim_app(lt_u8, vec![Core::Int(200), Core::Int(10)])), &Core::Bool(false)));

        // Constant comparison unlocks dead-branch elimination in Core::If
        let cond = prim_app(eq_i64, vec![prim_app(add_i64, vec![Core::Int(3), Core::Int(4)]), Core::Int(7)]);
        let branch = Core::If(
            Box::new(cond),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Int(42)) })),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Int(99)) })),
        );
        assert!(alpha_eq(&run_pass(branch), &Core::Int(42)));
    }

    #[test]
    fn never_folds_trapping_or_effectful_expressions() {
        // Division / remainder by zero must NEVER be folded away
        let div_u64 = PrimOp::Div { ty: Scalar::U64 };
        let rem_u64 = PrimOp::Rem { ty: Scalar::U64 };
        let cdiv_i64 = PrimOp::CheckedDiv { ty: Scalar::I64 };
        let div_zero = prim_app(div_u64, vec![Core::Int(10), Core::Int(0)]);
        assert!(alpha_eq(&run_pass(div_zero.clone()), &div_zero));
        let rem_zero = prim_app(rem_u64, vec![Core::Int(10), Core::Int(0)]);
        assert!(alpha_eq(&run_pass(rem_zero.clone()), &rem_zero));
        let cdiv_zero = prim_app(cdiv_i64, vec![Core::Int(10), Core::Int(0)]);
        assert!(alpha_eq(&run_pass(cdiv_zero.clone()), &cdiv_zero));

        // Checked arithmetic overflow must NEVER be folded away
        let cadd_i64 = PrimOp::Arith { ty: Scalar::I64, op: ArithOp::Add, mode: ArithMode::Checked };
        let overflow = prim_app(cadd_i64, vec![Core::Int(i64::MAX), Core::Int(1)]);
        assert!(alpha_eq(&run_pass(overflow.clone()), &overflow));

        // Checked shift out-of-range must NEVER be folded away
        let cshl = PrimOp::Shift { ty: Scalar::U64, op: ShiftOp::Shl, checked: true };
        let bad_shift = prim_app(cshl, vec![Core::Int(1), Core::Int(64)]);
        assert!(alpha_eq(&run_pass(bad_shift.clone()), &bad_shift));

        // Effectful / possibly-trapping operand in mul(call, 0) must NEVER be dropped
        let call = Core::App(Box::new(Core::Global(GlobalId::new("side_effect"), vec![])), vec![Core::Int(1)]);
        let mul = PrimOp::Arith { ty: Scalar::I64, op: ArithOp::Mul, mode: ArithMode::Wrapping };
        let eff_mul = prim_app(mul, vec![call.clone(), Core::Int(0)]);
        assert!(alpha_eq(&run_pass(eff_mul.clone()), &eff_mul));

        // Prim.Machine global folding works, while raw-sdiv-i64 is NEVER folded
        let g_and = Core::Global(GlobalId::new("prim/machine.bit-and-i64"), vec![]);
        let x = Core::Var(LocalId(0));
        let nested_g = Core::App(
            Box::new(g_and.clone()),
            vec![
                Core::App(Box::new(g_and.clone()), vec![x.clone(), Core::Int(0xFF)]),
                Core::Int(0x0F),
            ],
        );
        let expected_g = prim_app(
            PrimOp::Bit { ty: Scalar::I64, op: BitOp::And },
            vec![x, Core::Int(0x0F)],
        );
        assert!(alpha_eq(&run_pass(nested_g), &expected_g));

        let g_sdiv = Core::Global(GlobalId::new("prim/machine.raw-sdiv-i64"), vec![]);
        let sdiv_zero = Core::App(Box::new(g_sdiv), vec![Core::Int(10), Core::Int(0)]);
        assert!(alpha_eq(&run_pass(sdiv_zero.clone()), &sdiv_zero));
    }

    #[test]
    fn aegraph_gvn_cse_and_commutative_value_numbering() {
        let add = PrimOp::Arith { ty: Scalar::I64, op: ArithOp::Add, mode: ArithMode::Wrapping };
        let mul = PrimOp::Arith { ty: Scalar::I64, op: ArithOp::Mul, mode: ArithMode::Wrapping };
        let bytes_len = PrimOp::Bytes(BytesOp::LenI64);
        let x = LocalId(0);
        let y = LocalId(1);
        let b = LocalId(2);
        let s1 = LocalId(3);
        let s2 = LocalId(4);
        let l1 = LocalId(5);
        let l2 = LocalId(6);

        // let s1 = x + y in
        // let s2 = y + x in       -- commutative GVN hit -> s1
        // let l1 = bytesLenI64 b in
        // let l2 = bytesLenI64 b in -- GVN hit -> l1
        // (s1 + s2) * (l1 + l2)
        let expr = Core::Let(
            s1,
            Class::Raw,
            Box::new(prim_app(add, vec![Core::Var(x), Core::Var(y)])),
            Box::new(Core::Let(
                s2,
                Class::Raw,
                Box::new(prim_app(add, vec![Core::Var(y), Core::Var(x)])),
                Box::new(Core::Let(
                    l1,
                    Class::Raw,
                    Box::new(prim_app(bytes_len, vec![Core::Var(b)])),
                    Box::new(Core::Let(
                        l2,
                        Class::Raw,
                        Box::new(prim_app(bytes_len, vec![Core::Var(b)])),
                        Box::new(prim_app(
                            mul,
                            vec![
                                prim_app(add, vec![Core::Var(s1), Core::Var(s2)]),
                                prim_app(add, vec![Core::Var(l1), Core::Var(l2)]),
                            ],
                        )),
                    )),
                )),
            )),
        );

        let out = run_pass(expr);
        // s2 and l2 should both be replaced by s1 and l1 aliases (only 1 add(x,y) and 1 bytesLenI64(b) remain).
        let text = format!("{out:?}");
        assert_eq!(text.matches("Bytes(LenI64)").count(), 1, "expected single bytesLenI64 after GVN: {text}");
        // Only the outer s1+s1, outer l1+l1, and initial x+y should remain (3 adds, not 4).
        assert_eq!(text.matches("op: Add").count(), 3, "expected commutative GVN to eliminate y+x: {text}");
    }

    #[test]
    fn dominator_branch_truthiness_and_case_scrutinee_propagation() {
        let eq_i64 = PrimOp::Cmp { ty: Scalar::I64, op: CmpOp::Eq };
        let add = PrimOp::Arith { ty: Scalar::I64, op: ArithOp::Add, mode: ArithMode::Wrapping };
        let flag = LocalId(0);
        let x = LocalId(1);
        let scrut = LocalId(2);
        let f0 = LocalId(3);
        let g0 = LocalId(4);

        // if flag then (if not flag then 1 else 2) else (if flag then 3 else 4) -> if flag then 2 else 4
        let nested_bool = Core::If(
            Box::new(Core::Var(flag)),
            CBranch(Box::new(crate::core::CBranchInner {
                weight: None,
                body: Box::new(Core::If(
                    Box::new(prim_app(PrimOp::NotBool, vec![Core::Var(flag)])),
                    CBranch::new(Core::Int(1)),
                    CBranch::new(Core::Int(2)),
                )),
            })),
            CBranch(Box::new(crate::core::CBranchInner {
                weight: None,
                body: Box::new(Core::If(
                    Box::new(Core::Var(flag)),
                    CBranch::new(Core::Int(3)),
                    CBranch::new(Core::Int(4)),
                )),
            })),
        );
        let expected_bool = Core::If(
            Box::new(Core::Var(flag)),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Int(2)) })),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Int(4)) })),
        );
        assert!(alpha_eq(&run_pass(nested_bool), &expected_bool));

        // if x == 7 then x + 3 else 0 -> if x == 7 then 10 else 0
        let eq_prop = Core::If(
            Box::new(prim_app(eq_i64, vec![Core::Var(x), Core::Int(7)])),
            CBranch(Box::new(crate::core::CBranchInner {
                weight: None,
                body: Box::new(prim_app(add, vec![Core::Var(x), Core::Int(3)])),
            })),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Int(0)) })),
        );
        let expected_eq = Core::If(
            Box::new(prim_app(eq_i64, vec![Core::Var(x), Core::Int(7)])),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Int(10)) })),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Int(0)) })),
        );
        assert!(alpha_eq(&run_pass(eq_prop), &expected_eq));

        // case scrut of | tag1(f0) -> (case scrut of | tag0() -> 99 | tag1(g0) -> g0 + 1) | tag0() -> 0
        // Inner `case scrut` folds to `f0 + 1` via `scope.case_ctor`.
        let nested_case = Core::Case {
            scrut: Box::new(Core::Var(scrut)),
            alts: vec![
                CAlt {
                    pat: CPat::Con { tag: 1, fields: vec![f0].into(), classes: vec![Class::Raw].into() },
                    weight: None,
                    body: Box::new(Core::Case {
                        scrut: Box::new(Core::Var(scrut)),
                        alts: vec![
                            CAlt {
                                pat: CPat::Con { tag: 0, fields: vec![].into(), classes: vec![].into() },
                                weight: None,
                                body: Box::new(Core::Int(99)),
                            },
                            CAlt {
                                pat: CPat::Con { tag: 1, fields: vec![g0].into(), classes: vec![Class::Raw].into() },
                                weight: None,
                                body: Box::new(prim_app(add, vec![Core::Var(g0), Core::Int(1)])),
                            },
                        ],
                    }),
                },
                CAlt {
                    pat: CPat::Con { tag: 0, fields: vec![].into(), classes: vec![].into() },
                    weight: None,
                    body: Box::new(Core::Int(0)),
                },
            ],
        };
        let expected_case = Core::Case {
            scrut: Box::new(Core::Var(scrut)),
            alts: vec![
                CAlt {
                    pat: CPat::Con { tag: 1, fields: vec![f0].into(), classes: vec![Class::Raw].into() },
                    weight: None,
                    body: Box::new(prim_app(add, vec![Core::Var(f0), Core::Int(1)])),
                },
                CAlt {
                    pat: CPat::Con { tag: 0, fields: vec![].into(), classes: vec![].into() },
                    weight: None,
                    body: Box::new(Core::Int(0)),
                },
            ],
        };
        assert!(alpha_eq(&run_pass(nested_case), &expected_case));
    }

    #[test]
    fn implied_cmp_branch_alias_reassoc_and_same_branch_if() {
        let lt_i64 = PrimOp::Cmp { ty: Scalar::I64, op: CmpOp::Lt };
        let ge_i64 = PrimOp::Cmp { ty: Scalar::I64, op: CmpOp::Ge };
        let gt_i64 = PrimOp::Cmp { ty: Scalar::I64, op: CmpOp::Gt };
        let eq_i64 = PrimOp::Cmp { ty: Scalar::I64, op: CmpOp::Eq };
        let add_i64 = PrimOp::Arith { ty: Scalar::I64, op: ArithOp::Add, mode: ArithMode::Wrapping };
        let sub_i64 = PrimOp::Arith { ty: Scalar::I64, op: ArithOp::Sub, mode: ArithMode::Wrapping };
        let xor_i64 = PrimOp::Bit { ty: Scalar::I64, op: BitOp::Xor };
        let a = LocalId(0);
        let b = LocalId(1);

        // Implied comparison + same-branch If elimination:
        // if a < b then (if a >= b then 99 else (if b > a then 7 else 88)) else 7  ->  7
        let implied = Core::If(
            Box::new(prim_app(lt_i64, vec![Core::Var(a), Core::Var(b)])),
            CBranch(Box::new(crate::core::CBranchInner {
                weight: None,
                body: Box::new(Core::If(
                    Box::new(prim_app(ge_i64, vec![Core::Var(a), Core::Var(b)])),
                    CBranch::new(Core::Int(99)),
                    CBranch(Box::new(crate::core::CBranchInner {
                        weight: None,
                        body: Box::new(Core::If(
                            Box::new(prim_app(gt_i64, vec![Core::Var(b), Core::Var(a)])),
                            CBranch::new(Core::Int(7)),
                            CBranch::new(Core::Int(88)),
                        )),
                    })),
                )),
            })),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Int(7)) })),
        );
        assert!(alpha_eq(&run_pass(implied), &Core::Int(7)));

        // Branch equality propagation (`if a == b then (a - b) + (b ^ a) else 1`) -> `if a == b then 0 else 1`
        let eq_zero = Core::If(
            Box::new(prim_app(eq_i64, vec![Core::Var(a), Core::Var(b)])),
            CBranch(Box::new(crate::core::CBranchInner {
                weight: None,
                body: Box::new(prim_app(
                    add_i64,
                    vec![
                        prim_app(sub_i64, vec![Core::Var(a), Core::Var(b)]),
                        prim_app(xor_i64, vec![Core::Var(b), Core::Var(a)]),
                    ],
                )),
            })),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Int(1)) })),
        );
        let expected_eq_zero = Core::If(
            Box::new(prim_app(eq_i64, vec![Core::Var(a), Core::Var(b)])),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Int(0)) })),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Int(1)) })),
        );
        assert!(alpha_eq(&run_pass(eq_zero), &expected_eq_zero));

        // Constant reassociation: ((a + 5) - 2) + 7 -> a + 10; (a ^ 0xff) ^ 0xff -> a
        let reassoc = prim_app(
            add_i64,
            vec![
                prim_app(
                    sub_i64,
                    vec![
                        prim_app(add_i64, vec![Core::Var(a), Core::Int(5)]),
                        Core::Int(2),
                    ],
                ),
                Core::Int(7),
            ],
        );
        assert!(alpha_eq(
            &run_pass(reassoc),
            &prim_app(add_i64, vec![Core::Var(a), Core::Int(10)]),
        ));
        let xor_cancel = prim_app(
            xor_i64,
            vec![
                prim_app(xor_i64, vec![Core::Var(a), Core::Int(0xff)]),
                Core::Int(0xff),
            ],
        );
        assert!(alpha_eq(&run_pass(xor_cancel), &Core::Var(a)));

        // Comparison negation: not (a < b) -> a >= b
        let not_lt = prim_app(PrimOp::NotBool, vec![prim_app(lt_i64, vec![Core::Var(a), Core::Var(b)])]);
        assert!(alpha_eq(
            &run_pass(not_lt),
            &prim_app(ge_i64, vec![Core::Var(a), Core::Var(b)]),
        ));

        // Dedicated Perceus FFI keep-alive barrier (`cinch.runtime.keepAlive`):
        // an unused `keepAlive(buf)` must NEVER be dropped or GVN-replaced,
        // whereas a dominated unused `bytes-len buf` IS now GVN-folded and
        // eliminated by `DeadBinder`.
        let buf = LocalId(10);
        let l1 = LocalId(11);
        let dead_len = LocalId(12);
        let keepalive = LocalId(13);
        let blen = PrimOp::Bytes(BytesOp::Len);
        let ka_op = PrimOp::Managed {
            op: crate::managed::ManagedOp::KeepAlive,
            classes: [Class::Obj, Class::Raw],
        };
        let hold_expr = Core::Let(
            l1,
            Class::TObj,
            Box::new(prim_app(blen, vec![Core::Var(buf)])),
            Box::new(Core::Let(
                dead_len,
                Class::TObj,
                Box::new(prim_app(blen, vec![Core::Var(buf)])),
                Box::new(Core::Let(
                    keepalive,
                    Class::Raw,
                    Box::new(prim_app(ka_op, vec![Core::Var(buf)])),
                    Box::new(Core::Var(l1)),
                )),
            )),
        );
        let after_hold = run_pass(hold_expr);
        let hold_text = format!("{after_hold:?}");
        assert_eq!(
            hold_text.matches("Bytes(Len)").count(),
            1,
            "unused dominated bytes-len should be eliminated now that keepAlive is dedicated: {hold_text}"
        );
        assert_eq!(
            hold_text.matches("KeepAlive").count(),
            1,
            "unused cinch.runtime.keepAlive barrier must not be dropped or GVN-replaced: {hold_text}"
        );
    }

    #[test]
    fn nat_int_identities_nested_cmp_gvn_conj_branch_and_case_collapse() {
        let eq_i64 = PrimOp::Cmp { ty: Scalar::I64, op: CmpOp::Eq };
        let add_i64 = PrimOp::Arith { ty: Scalar::I64, op: ArithOp::Add, mode: ArithMode::Wrapping };
        let nat_add = PrimOp::Nat(NatOp::Add);
        let nat_sub = PrimOp::Nat(NatOp::Sub);
        let nat_mul = PrimOp::Nat(NatOp::Mul);
        let nat_cmp = PrimOp::Nat(NatOp::Cmp);
        let int_neg = PrimOp::Int(IntOp::Neg);
        let a = LocalId(0);
        let b = LocalId(1);
        let nat0 = Core::ConstBig { nat: true, digits: "0".into() };
        let nat1 = Core::ConstBig { nat: true, digits: "1".into() };
        let nat7 = Core::ConstBig { nat: true, digits: "7".into() };

        // Nat/Int algebraic identities: a + 0 -> a, a * 1 -> a, a - a -> 0, --a -> a, natCmp(a, a) -> 0
        assert!(alpha_eq(&run_pass(prim_app(nat_add, vec![Core::Var(a), nat0.clone()])), &Core::Var(a)));
        assert!(alpha_eq(&run_pass(prim_app(nat_mul, vec![Core::Var(a), nat1.clone()])), &Core::Var(a)));
        assert!(alpha_eq(&run_pass(prim_app(nat_sub, vec![Core::Var(a), Core::Var(a)])), &nat0));
        assert!(alpha_eq(&run_pass(prim_app(nat_cmp, vec![Core::Var(a), Core::Var(a)])), &Core::Int(0)));
        assert!(alpha_eq(
            &run_pass(prim_app(int_neg, vec![prim_app(int_neg, vec![Core::Var(a)])])),
            &Core::Var(a),
        ));

        // Nested natCmp GVN: if eq(natCmp(a, b), 0) then (if eq(natCmp(a, b), 0) then 7 else 99) else 3
        let cmp_ab = prim_app(eq_i64, vec![prim_app(nat_cmp, vec![Core::Var(a), Core::Var(b)]), Core::Int(0)]);
        let nested_nat_cmp = Core::If(
            Box::new(cmp_ab.clone()),
            CBranch(Box::new(crate::core::CBranchInner {
                weight: None,
                body: Box::new(Core::If(
                    Box::new(cmp_ab.clone()),
                    CBranch::new(nat7.clone()),
                    CBranch::new(Core::ConstBig { nat: true, digits: "99".into() }),
                )),
            })),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::ConstBig { nat: true, digits: "3".into() }) })),
        );
        let expected_nat_cmp = Core::If(
            Box::new(cmp_ab),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(nat7) })),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::ConstBig { nat: true, digits: "3".into() }) })),
        );
        assert!(alpha_eq(&run_pass(nested_nat_cmp), &expected_nat_cmp));

        // Short-circuit `&&` (`If(a == 7, b == 3, false)`) propagates both constants into `then`:
        let conj_cond = Core::If(
            Box::new(prim_app(eq_i64, vec![Core::Var(a), Core::Int(7)])),
            CBranch(Box::new(crate::core::CBranchInner {
                weight: None,
                body: Box::new(prim_app(eq_i64, vec![Core::Var(b), Core::Int(3)])),
            })),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Bool(false)) })),
        );
        let conj_if = Core::If(
            Box::new(conj_cond.clone()),
            CBranch(Box::new(crate::core::CBranchInner {
                weight: None,
                body: Box::new(prim_app(add_i64, vec![Core::Var(a), Core::Var(b)])),
            })),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Int(0)) })),
        );
        let expected_conj = Core::If(
            Box::new(conj_cond),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Int(10)) })),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Int(0)) })),
        );
        assert!(alpha_eq(&run_pass(conj_if), &expected_conj));

        // Case with identical arms collapses to the common body:
        let id_case = Core::Case {
            scrut: Box::new(Core::Var(a)),
            alts: vec![
                CAlt {
                    pat: CPat::Con { tag: 0, fields: vec![LocalId(5)].into(), classes: vec![Class::Raw].into() },
                    weight: None,
                    body: Box::new(Core::Int(42)),
                },
                CAlt {
                    pat: CPat::Con { tag: 1, fields: vec![].into(), classes: vec![].into() },
                    weight: None,
                    body: Box::new(Core::Int(42)),
                },
            ],
        };
        assert!(alpha_eq(&run_pass(id_case), &Core::Int(42)));

        // Wave 4: wrapping additive cancellation, bitwise all-ones, shift-of-0,
        // modular comparison offset cancellation, and Nat branch equality aliasing.
        let sub_i64 = PrimOp::Arith { ty: Scalar::I64, op: ArithOp::Sub, mode: ArithMode::Wrapping };
        let and_i64 = PrimOp::Bit { ty: Scalar::I64, op: BitOp::And };
        let or_i64 = PrimOp::Bit { ty: Scalar::I64, op: BitOp::Or };
        let xor_i64 = PrimOp::Bit { ty: Scalar::I64, op: BitOp::Xor };
        let not_i64 = PrimOp::BitNot { ty: Scalar::I64 };
        let shl_i64 = PrimOp::Shift { ty: Scalar::I64, op: ShiftOp::Shl, checked: false };
        assert!(alpha_eq(
            &run_pass(prim_app(sub_i64, vec![prim_app(add_i64, vec![Core::Var(a), Core::Var(b)]), Core::Var(b)])),
            &Core::Var(a),
        ));
        assert!(alpha_eq(
            &run_pass(prim_app(add_i64, vec![prim_app(sub_i64, vec![Core::Var(a), Core::Var(b)]), Core::Var(b)])),
            &Core::Var(a),
        ));
        assert!(alpha_eq(&run_pass(prim_app(and_i64, vec![Core::Var(a), Core::Int(-1)])), &Core::Var(a)));
        assert!(alpha_eq(&run_pass(prim_app(or_i64, vec![Core::Var(a), Core::Int(-1)])), &Core::Int(-1)));
        assert!(alpha_eq(
            &run_pass(prim_app(xor_i64, vec![Core::Var(a), Core::Int(-1)])),
            &prim_app(not_i64, vec![Core::Var(a)]),
        ));
        assert!(alpha_eq(&run_pass(prim_app(shl_i64, vec![Core::Int(0), Core::Var(a)])), &Core::Int(0)));
        assert!(alpha_eq(
            &run_pass(prim_app(eq_i64, vec![prim_app(add_i64, vec![Core::Var(a), Core::Int(5)]), Core::Int(12)])),
            &prim_app(eq_i64, vec![Core::Var(a), Core::Int(7)]),
        ));

        // Nat branch equality aliasing (`if natCmp(a, b) == 0 then natSub(a, b) else 7` -> `0` in then):
        let nat_eq_cond = prim_app(eq_i64, vec![prim_app(nat_cmp, vec![Core::Var(a), Core::Var(b)]), Core::Int(0)]);
        let nat_alias_if = Core::If(
            Box::new(nat_eq_cond.clone()),
            CBranch(Box::new(crate::core::CBranchInner {
                weight: None,
                body: Box::new(Core::Let(
                    LocalId(9),
                    Class::TObj,
                    Box::new(prim_app(nat_sub, vec![Core::Var(a), Core::Var(b)])),
                    Box::new(Core::Var(LocalId(9))),
                )),
            })),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::ConstBig { nat: true, digits: "7".into() }) })),
        );
        let mut nat_classes = HashMap::new();
        nat_classes.insert(a, Class::TObj);
        nat_classes.insert(b, Class::TObj);
        nat_classes.insert(LocalId(9), Class::TObj);
        let mut nat_e = nat_alias_if;
        let mut nat_scope = Scope::default();
        let mut nat_fresh = Fresh { local: 20, join: 0, projection: None, unit: None };
        let mut nat_ticks = Ticks::default();
        let mut nat_occ = HashMap::new();
        occurrences(&nat_e, false, &mut nat_occ);
        let nat_tables = empty_tables();
        let nat_opts = SimplifyOptions::default();
        pass(&mut nat_e, &mut nat_scope, &nat_tables, &nat_classes, &nat_occ, &nat_opts, &mut nat_fresh, &mut nat_ticks);
        // After branch alias `b ~> a`, `gvn_self_fold` turns `natSub(a, b)` into
        // `ConstBig(0)`, and `PreInline` collapses `let _9 = 0 in _9` to `0`!
        let Core::If(_, then_b, _) = &nat_e else { panic!("expected If") };
        assert!(alpha_eq(&then_b.body, &nat0), "expected natSub(a, b) -> 0 under natCmp(a, b) == 0, got {:?}", then_b.body);

        // Wave 6: Nat/Int conversion & BytesCompare folding
        assert!(alpha_eq(
            &run_pass(prim_app(PrimOp::Int(IntOp::FromNat), vec![Core::ConstBig { nat: true, digits: "42".into() }])),
            &Core::ConstBig { nat: false, digits: "42".into() },
        ));
        assert!(alpha_eq(
            &run_pass(prim_app(PrimOp::Int(IntOp::FromI64), vec![Core::Int(-9)])),
            &Core::ConstBig { nat: false, digits: "-9".into() },
        ));
        assert!(alpha_eq(
            &run_pass(prim_app(PrimOp::Nat(NatOp::FromI64), vec![Core::Int(17)])),
            &Core::ConstBig { nat: true, digits: "17".into() },
        ));
        assert!(alpha_eq(
            &run_pass(prim_app(PrimOp::Nat(NatOp::ToI64), vec![Core::ConstBig { nat: true, digits: "123".into() }])),
            &Core::Int(123),
        ));
        assert!(alpha_eq(
            &run_pass(prim_app(
                PrimOp::Bytes(BytesOp::Compare),
                vec![Core::ConstBytes(b"abc".to_vec()), Core::ConstBytes(b"abd".to_vec())],
            )),
            &Core::Int(-1),
        ));
        assert!(alpha_eq(
            &run_pass(prim_app(PrimOp::Bytes(BytesOp::Compare), vec![Core::Var(a), Core::Var(a)])),
            &Core::Int(0),
        ));
        assert!(alpha_eq(
            &run_pass(prim_app(
                PrimOp::Bytes(BytesOp::Eq),
                vec![Core::ConstBytes(b"abc".to_vec()), Core::ConstBytes(b"abc".to_vec())],
            )),
            &Core::Bool(true),
        ));
        assert!(alpha_eq(
            &run_pass(prim_app(
                PrimOp::Bytes(BytesOp::Eq),
                vec![Core::ConstBytes(b"abc".to_vec()), Core::ConstBytes(b"abcd".to_vec())],
            )),
            &Core::Bool(false),
        ));
        assert!(alpha_eq(
            &run_pass(prim_app(PrimOp::Bytes(BytesOp::Eq), vec![Core::Var(a), Core::Var(a)])),
            &Core::Bool(true),
        ));
    }
}
#[cfg(test)]
mod int_domain_tests {
    use super::*;
    use crate::core::CBranch;

    fn run_pass_with_classes(mut e: Core, classes: HashMap<LocalId, Class>) -> Core {
        let tables = Tables {
            ctors: HashMap::new(),
            lambdas: HashMap::new(),
            static_records: HashMap::new(),
            static_wrappers: HashMap::new(),
            arity: HashMap::new(),
            params: HashMap::new(),
            instances: HashMap::new(),
            prim_bodies: HashSet::new(),
            prims: HashMap::new(),
        };
        let opts = SimplifyOptions::default();
        let mut fresh = Fresh { local: 100, join: 0, projection: None, unit: None };
        for _ in 0..2 {
            let mut scope = Scope::default();
            let mut occ = HashMap::new();
            occurrences(&e, false, &mut occ);
            let mut ticks = Ticks::default();
            pass(&mut e, &mut scope, &tables, &classes, &occ, &opts, &mut fresh, &mut ticks);
            if !ticks.changed {
                break;
            }
        }
        e
    }

    fn prim_app(op: PrimOp, args: Vec<Core>) -> Core {
        Core::App(Box::new(Core::Prim(op)), args)
    }

    fn matches_domain(val: i64, dom: IntDomain) -> bool {
        let u = val as u64;
        (u & dom.bits.ones) == dom.bits.ones
            && ((!u) & dom.bits.zeros) == dom.bits.zeros
            && val >= dom.smin
            && val <= dom.smax
            && u >= dom.umin
            && u <= dom.umax
    }

    #[test]
    fn exhaustive_8bit_transfer_function_soundness() {
        // Test sound over-approximation across representative U8 and I8 abstract
        // domains (inspired by John Regehr's transfer-function verification).
        let u8_samples = [
            IntDomain::for_scalar(Scalar::U8).unwrap(),
            IntDomain::from_const(0),
            IntDomain::from_const(1),
            IntDomain::from_const(255),
            IntDomain { bits: KnownBits { zeros: !0x0f, ones: 0 }, smin: 0, smax: 15, umin: 0, umax: 15 }.normalize().unwrap(),
            IntDomain { bits: KnownBits { zeros: !0xff | 0x01, ones: 0x02 }, smin: 2, smax: 254, umin: 2, umax: 254 }.normalize().unwrap(),
            IntDomain { bits: KnownBits::TOP.truncate_for_scalar(8, false), smin: 10, smax: 20, umin: 10, umax: 20 }.normalize().unwrap(),
            IntDomain { bits: KnownBits::TOP.truncate_for_scalar(8, false), smin: 120, smax: 140, umin: 120, umax: 140 }.normalize().unwrap(),
        ];
        for da in &u8_samples {
            for db in &u8_samples {
                let kb_and = da.bits.bit_and(db.bits).truncate_for_scalar(8, false);
                let kb_or = da.bits.bit_or(db.bits).truncate_for_scalar(8, false);
                let kb_xor = da.bits.bit_xor(db.bits).truncate_for_scalar(8, false);
                let kb_add = da.bits.add(db.bits, 8, false);
                let kb_sub = da.bits.sub(db.bits, 8, false);
                for x in 0..=255i64 {
                    if !matches_domain(x, *da) {
                        continue;
                    }
                    for y in 0..=255i64 {
                        if !matches_domain(y, *db) {
                            continue;
                        }
                        let ux = x as u8;
                        let uy = y as u8;
                        assert!(matches_domain((ux & uy) as i64, IntDomain { bits: kb_and, ..IntDomain::for_scalar(Scalar::U8).unwrap() }));
                        assert!(matches_domain((ux | uy) as i64, IntDomain { bits: kb_or, ..IntDomain::for_scalar(Scalar::U8).unwrap() }));
                        assert!(matches_domain((ux ^ uy) as i64, IntDomain { bits: kb_xor, ..IntDomain::for_scalar(Scalar::U8).unwrap() }));
                        assert!(matches_domain(ux.wrapping_add(uy) as i64, IntDomain { bits: kb_add, ..IntDomain::for_scalar(Scalar::U8).unwrap() }));
                        assert!(matches_domain(ux.wrapping_sub(uy) as i64, IntDomain { bits: kb_sub, ..IntDomain::for_scalar(Scalar::U8).unwrap() }));
                        for cop in [CmpOp::Eq, CmpOp::Ne, CmpOp::Lt, CmpOp::Le, CmpOp::Gt, CmpOp::Ge] {
                            if let Some(pred) = da.eval_cmp(*db, Scalar::U8, cop) {
                                let actual = match cop {
                                    CmpOp::Eq => ux == uy,
                                    CmpOp::Ne => ux != uy,
                                    CmpOp::Lt => ux < uy,
                                    CmpOp::Le => ux <= uy,
                                    CmpOp::Gt => ux > uy,
                                    CmpOp::Ge => ux >= uy,
                                };
                                assert_eq!(pred, actual, "unsound U8 cmp {cop:?} for {ux}, {uy}");
                            }
                        }
                    }
                }
            }
        }

        let i8_samples = [
            IntDomain::for_scalar(Scalar::I8).unwrap(),
            IntDomain::from_const(-128),
            IntDomain::from_const(-1),
            IntDomain::from_const(0),
            IntDomain::from_const(127),
            IntDomain { bits: KnownBits { zeros: 0, ones: !0x7f }, smin: -128, smax: -1, umin: 0, umax: u64::MAX }.normalize().unwrap(),
            IntDomain { bits: KnownBits::TOP.truncate_for_scalar(8, true), smin: -10, smax: 10, umin: 0, umax: u64::MAX }.normalize().unwrap(),
        ];
        for da in &i8_samples {
            for db in &i8_samples {
                let kb_add = da.bits.add(db.bits, 8, true);
                let kb_sub = da.bits.sub(db.bits, 8, true);
                for x in -128..=127i64 {
                    if !matches_domain(x, *da) {
                        continue;
                    }
                    let kb_not = da.bits.bit_not(8, true);
                    assert!(matches_domain((!(x as i8)) as i64, IntDomain { bits: kb_not, ..IntDomain::for_scalar(Scalar::I8).unwrap() }));
                    for sh in 0..8u32 {
                        let kb_shl = da.bits.shl_const(sh, 8, true);
                        let kb_shr = da.bits.shr_const(sh, 8, true);
                        assert!(matches_domain(((x as i8).wrapping_shl(sh)) as i64, IntDomain { bits: kb_shl, ..IntDomain::for_scalar(Scalar::I8).unwrap() }));
                        assert!(matches_domain(((x as i8).wrapping_shr(sh)) as i64, IntDomain { bits: kb_shr, ..IntDomain::for_scalar(Scalar::I8).unwrap() }));
                    }
                    for y in -128..=127i64 {
                        if !matches_domain(y, *db) {
                            continue;
                        }
                        let ix = x as i8;
                        let iy = y as i8;
                        assert!(matches_domain(ix.wrapping_add(iy) as i64, IntDomain { bits: kb_add, ..IntDomain::for_scalar(Scalar::I8).unwrap() }));
                        assert!(matches_domain(ix.wrapping_sub(iy) as i64, IntDomain { bits: kb_sub, ..IntDomain::for_scalar(Scalar::I8).unwrap() }));
                        for cop in [CmpOp::Eq, CmpOp::Ne, CmpOp::Lt, CmpOp::Le, CmpOp::Gt, CmpOp::Ge] {
                            if let Some(pred) = da.eval_cmp(*db, Scalar::I8, cop) {
                                let actual = match cop {
                                    CmpOp::Eq => ix == iy,
                                    CmpOp::Ne => ix != iy,
                                    CmpOp::Lt => ix < iy,
                                    CmpOp::Le => ix <= iy,
                                    CmpOp::Gt => ix > iy,
                                    CmpOp::Ge => ix >= iy,
                                };
                                assert_eq!(pred, actual, "unsound I8 cmp {cop:?} for {ix}, {iy}");
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn known_bits_and_interval_simplify_masks_shifts_and_guards() {
        let x = LocalId(0);
        let b = LocalId(1);
        let y = LocalId(2);
        let n = LocalId(3);
        let mut classes = HashMap::new();
        classes.insert(x, Class::Raw);
        classes.insert(b, Class::Obj);
        classes.insert(y, Class::Raw);
        classes.insert(n, Class::Raw);

        let and_u64 = PrimOp::Bit { ty: Scalar::U64, op: BitOp::And };
        let shr_u64 = PrimOp::Shift { ty: Scalar::U64, op: ShiftOp::Shr, checked: false };
        let shl_u64 = PrimOp::Shift { ty: Scalar::U64, op: ShiftOp::Shl, checked: false };
        let lt_u64 = PrimOp::Cmp { ty: Scalar::U64, op: CmpOp::Lt };
        let eq_u64 = PrimOp::Cmp { ty: Scalar::U64, op: CmpOp::Eq };
        let ge_i64 = PrimOp::Cmp { ty: Scalar::I64, op: CmpOp::Ge };
        let lt_i64 = PrimOp::Cmp { ty: Scalar::I64, op: CmpOp::Lt };
        let le_i64 = PrimOp::Cmp { ty: Scalar::I64, op: CmpOp::Le };
        let u8_to_u64 = PrimOp::Conv { from: Scalar::U8, to: Scalar::U64, mode: ConvMode::Total };

        // 1. `let y = u8_to_u64(get_u8(b, 0)) in (y & 0xff)` -> redundant mask `& 0xff` eliminated,
        //    and `y < 256` -> `True`, and `(y >> 8)` -> `0`.
        let get_u8 = prim_app(PrimOp::Bytes(BytesOp::GetU8At), vec![Core::Var(b), Core::Int(0)]);
        let u8_widened = prim_app(u8_to_u64, vec![get_u8]);
        let test_mask = Core::Let(
            y,
            Class::Raw,
            Box::new(u8_widened.clone()),
            Box::new(prim_app(and_u64, vec![Core::Var(y), Core::Int(0xff)])),
        );
        let out_mask = run_pass_with_classes(test_mask, classes.clone());
        let expected_mask = Core::Let(
            y,
            Class::Raw,
            Box::new(u8_widened),
            Box::new(Core::Var(y)),
        );
        assert!(alpha_eq(&out_mask, &expected_mask), "expected redundant & 0xff to simplify away, got {out_mask:?}");

        let test_shr8 = Core::Let(
            y,
            Class::Raw,
            Box::new(prim_app(and_u64, vec![Core::Var(x), Core::Int(0xff)])),
            Box::new(prim_app(shr_u64, vec![Core::Var(y), Core::Int(8)])),
        );
        let out_shr8 = run_pass_with_classes(test_shr8, classes.clone());
        assert!(alpha_eq(&out_shr8, &Core::Int(0)), "expected (x & 0xff) >> 8 -> 0, got {out_shr8:?}");

        // 2. `(x << 4) & 0x0f -> 0`.
        let test_shl_mask = prim_app(
            and_u64,
            vec![prim_app(shl_u64, vec![Core::Var(x), Core::Int(4)]), Core::Int(0x0f)],
        );
        assert!(alpha_eq(&run_pass_with_classes(test_shl_mask, classes.clone()), &Core::Int(0)));

        // 3. Path-sensitive bitmask guard: `if (x & 3) == 0 then (if (x & 1) == 0 then 1 else 2) else 3` -> `2` eliminated!
        let bitmask_guard = Core::If(
            Box::new(prim_app(eq_u64, vec![prim_app(and_u64, vec![Core::Var(x), Core::Int(3)]), Core::Int(0)])),
            CBranch(Box::new(crate::core::CBranchInner {
                weight: None,
                body: Box::new(Core::If(
                    Box::new(prim_app(eq_u64, vec![prim_app(and_u64, vec![Core::Var(x), Core::Int(1)]), Core::Int(0)])),
                    CBranch::new(Core::Int(1)),
                    CBranch::new(Core::Int(2)),
                )),
            })),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Int(3)) })),
        );
        let out_bitmask = run_pass_with_classes(bitmask_guard, classes.clone());
        let expected_bitmask = Core::If(
            Box::new(prim_app(eq_u64, vec![prim_app(and_u64, vec![Core::Var(x), Core::Int(3)]), Core::Int(0)])),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Int(1)) })),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Int(3)) })),
        );
        assert!(alpha_eq(&out_bitmask, &expected_bitmask), "expected bitmask guard elimination, got {out_bitmask:?}");

        // 4. Nested interval narrowing with cross-variable upper bound:
        //    `if n <= 64 then (if x < n then (if x < 64 then 1 else 2) else 3) else 4` -> `2` eliminated!
        //    Also `if x < 16 (U64) then (x & 0x0f) else 0` -> `x` in then branch!
        let range_guard = Core::If(
            Box::new(prim_app(le_i64, vec![Core::Var(n), Core::Int(64)])),
            CBranch(Box::new(crate::core::CBranchInner {
                weight: None,
                body: Box::new(Core::If(
                    Box::new(prim_app(lt_i64, vec![Core::Var(x), Core::Var(n)])),
                    CBranch(Box::new(crate::core::CBranchInner {
                        weight: None,
                        body: Box::new(Core::If(
                            Box::new(prim_app(lt_i64, vec![Core::Var(x), Core::Int(64)])),
                            CBranch::new(Core::Int(1)),
                            CBranch::new(Core::Int(2)),
                        )),
                    })),
                    CBranch::new(Core::Int(3)),
                )),
            })),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Int(4)) })),
        );
        let out_range = run_pass_with_classes(range_guard, classes.clone());
        let text = format!("{out_range:?}");
        assert!(!text.contains("Int(2)"), "expected dead branch Int(2) eliminated: {text}");

        // 5. Unsigned bound `x < 16` implies `x & 0x0f == x` via reduced product.
        let u_mask = Core::If(
            Box::new(prim_app(lt_u64, vec![Core::Var(x), Core::Int(16)])),
            CBranch(Box::new(crate::core::CBranchInner {
                weight: None,
                body: Box::new(prim_app(and_u64, vec![Core::Var(x), Core::Int(0x0f)])),
            })),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Int(0)) })),
        );
        let out_u_mask = run_pass_with_classes(u_mask, classes.clone());
        let expected_u_mask = Core::If(
            Box::new(prim_app(lt_u64, vec![Core::Var(x), Core::Int(16)])),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Var(x)) })),
            CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Int(0)) })),
        );
        assert!(alpha_eq(&out_u_mask, &expected_u_mask), "expected x < 16 to prove x & 0xf == x, got {out_u_mask:?}");

        // 6. `bytesLenI64` non-negativity: `let len = bytesLenI64(b) in if len >= 0 then 1 else 2` -> `len` keepalive preserved or `1` selected.
        let len_guard = Core::Let(
            y,
            Class::Raw,
            Box::new(prim_app(PrimOp::Bytes(BytesOp::LenI64), vec![Core::Var(b)])),
            Box::new(Core::If(
                Box::new(prim_app(ge_i64, vec![Core::Var(y), Core::Int(0)])),
                CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Int(1)) })),
                CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Int(2)) })),
            )),
        );
        let out_len = run_pass_with_classes(len_guard, classes.clone());
        let len_text = format!("{out_len:?}");
        assert!(!len_text.contains("Int(2)"), "expected bytesLenI64 >= 0 to fold away false branch: {len_text}");

        // 7. Soundness: wrapping overflow must NOT fold `x + 1 > x`, and effectful
        //    or trapping operands must NEVER be dropped by `simplify_domain`.
        let add_u8 = PrimOp::Arith { ty: Scalar::U8, op: ArithOp::Add, mode: ArithMode::Wrapping };
        let gt_u8 = PrimOp::Cmp { ty: Scalar::U8, op: CmpOp::Gt };
        let wrap_cmp = prim_app(gt_u8, vec![prim_app(add_u8, vec![Core::Var(x), Core::Int(1)]), Core::Var(x)]);
        assert!(alpha_eq(&run_pass_with_classes(wrap_cmp.clone(), classes.clone()), &wrap_cmp));

        let call = Core::App(Box::new(Core::Global(GlobalId::new("side_effect"), vec![])), vec![Core::Int(1)]);
        let eff_cmp = prim_app(lt_u64, vec![prim_app(and_u64, vec![call.clone(), Core::Int(0xff)]), Core::Int(256)]);
        assert!(alpha_eq(&run_pass_with_classes(eff_cmp.clone(), classes.clone()), &eff_cmp));

        // 8. Total & wrapping conversions constant-fold and propagate ranges.
        let wrap_u64_u8 = PrimOp::Conv { from: Scalar::U64, to: Scalar::U8, mode: ConvMode::Wrapping };
        let wrap_i64_i8 = PrimOp::Conv { from: Scalar::I64, to: Scalar::I8, mode: ConvMode::Wrapping };
        assert!(alpha_eq(&run_pass_with_classes(prim_app(wrap_u64_u8, vec![Core::Int(257)]), classes.clone()), &Core::Int(1)));
        assert!(alpha_eq(&run_pass_with_classes(prim_app(wrap_i64_i8, vec![Core::Int(255)]), classes), &Core::Int(-1)));
    }

    #[test]
    fn known_bits_mul_divrem_var_shift_lemire_and_soundness() {
        // 1. KnownBits::mul low-bit soundness & precision (Regehr / Warren):
        // Odd * odd preserves bit 0 = 1; (4*a) * (8*b) forces 5 trailing zeros.
        let a = KnownBits { zeros: 0, ones: 1 }; // odd
        let b = KnownBits { zeros: 0, ones: 1 }; // odd
        let p_odd = a.mul(b, 64, false);
        assert_eq!(p_odd.ones & 1, 1);
        assert_eq!(p_odd.zeros & 1, 0);

        let a4 = KnownBits { zeros: 0b11, ones: 0b100 }; // === 4 (mod 8)
        let b8 = KnownBits { zeros: 0b111, ones: 0 }; // === 0 (mod 8)
        let p32 = a4.mul(b8, 64, false);
        assert_eq!(p32.zeros & 0x1f, 0x1f);
        assert_eq!(p32.ones, 0);

        let mod8_a = KnownBits { zeros: 0b100, ones: 0b011 }; // === 3 (mod 8)
        let mod8_b = KnownBits { zeros: 0b010, ones: 0b101 }; // === 5 (mod 8)
        let p_low3 = mod8_a.mul(mod8_b, 64, false);
        assert_eq!(p_low3.ones & 7, 7);

        // Exhaustive check on 8-bit values for KnownBits::mul soundness.
        for mask in [0b0110u64, 0b1010, 0b1100, 0b0011] {
            for v1 in 0u64..16 {
                let kb1 = KnownBits { zeros: (!v1) & mask & 0xff, ones: v1 & mask & 0xff };
                for v2 in 0u64..16 {
                    let kb2 = KnownBits { zeros: (!v2) & 0x0f, ones: v2 & 0x0f };
                    let pkb = kb1.mul(kb2, 8, false);
                    assert_eq!(pkb.zeros & pkb.ones, 0);
                    let prod = (v1.wrapping_mul(v2)) & 0xff;
                    assert_eq!(prod & pkb.ones, pkb.ones, "ones unsound for {v1}*{v2}");
                    assert_eq!((!prod) & pkb.zeros, pkb.zeros, "zeros unsound for {v1}*{v2}");
                }
            }
        }

        let x = LocalId(0);
        let y = LocalId(1);
        let n = LocalId(2);
        let s = LocalId(3);
        let mut classes = HashMap::new();
        for id in [x, y, n, s] {
            classes.insert(id, Class::Raw);
        }

        let and_u64 = PrimOp::Bit { ty: Scalar::U64, op: BitOp::And };
        let or_u64 = PrimOp::Bit { ty: Scalar::U64, op: BitOp::Or };
        let add_u64 = PrimOp::Arith { ty: Scalar::U64, op: ArithOp::Add, mode: ArithMode::Wrapping };
        let mul_u64 = PrimOp::Arith { ty: Scalar::U64, op: ArithOp::Mul, mode: ArithMode::Wrapping };
        let shl_u64 = PrimOp::Shift { ty: Scalar::U64, op: ShiftOp::Shl, checked: false };
        let shr_u64 = PrimOp::Shift { ty: Scalar::U64, op: ShiftOp::Shr, checked: false };
        let rotl_u64 = PrimOp::Rotate { ty: Scalar::U64, right: false };
        let rotr_u64 = PrimOp::Rotate { ty: Scalar::U64, right: true };
        let udiv_u64 = PrimOp::Div { ty: Scalar::U64 };
        let urem_u64 = PrimOp::Rem { ty: Scalar::U64 };
        let eq_u64 = PrimOp::Cmp { ty: Scalar::U64, op: CmpOp::Eq };
        let ne_u64 = PrimOp::Cmp { ty: Scalar::U64, op: CmpOp::Ne };
        let lt_u64 = PrimOp::Cmp { ty: Scalar::U64, op: CmpOp::Lt };
        let ge_u64 = PrimOp::Cmp { ty: Scalar::U64, op: CmpOp::Ge };

        // 2. Odd * Odd preserves LSB = 1, so `((x | 1) * (y | 1)) & 1 == 1 -> True`.
        let odd_prod = prim_app(
            mul_u64,
            vec![
                prim_app(or_u64, vec![Core::Var(x), Core::Int(1)]),
                prim_app(or_u64, vec![Core::Var(y), Core::Int(1)]),
            ],
        );
        let odd_check = prim_app(eq_u64, vec![prim_app(and_u64, vec![odd_prod, Core::Int(1)]), Core::Int(1)]);
        assert!(alpha_eq(&run_pass_with_classes(odd_check, classes.clone()), &Core::Bool(true)));

        // 3. Variable shift range & KnownBits intersection:
        //    `let s = (n & 3) in ((y & 0xf) >> s) < 16` -> True,
        //    `let s = (n & 3) in (((y & 0xff) | 1) << s) >= 1` -> True,
        //    and `let s = (n & 3) in (((y << 4) << s) & 15) == 0` -> True.
        let var_shr_lt = Core::Let(
            s,
            Class::Raw,
            Box::new(prim_app(and_u64, vec![Core::Var(n), Core::Int(3)])),
            Box::new(prim_app(
                lt_u64,
                vec![
                    prim_app(shr_u64, vec![prim_app(and_u64, vec![Core::Var(y), Core::Int(15)]), Core::Var(s)]),
                    Core::Int(16),
                ],
            )),
        );
        assert!(alpha_eq(&run_pass_with_classes(var_shr_lt, classes.clone()), &Core::Bool(true)));

        let var_shl_ge = Core::Let(
            s,
            Class::Raw,
            Box::new(prim_app(and_u64, vec![Core::Var(n), Core::Int(3)])),
            Box::new(prim_app(
                ge_u64,
                vec![
                    prim_app(
                        shl_u64,
                        vec![
                            prim_app(or_u64, vec![prim_app(and_u64, vec![Core::Var(y), Core::Int(0xff)]), Core::Int(1)]),
                            Core::Var(s),
                        ],
                    ),
                    Core::Int(1),
                ],
            )),
        );
        assert!(alpha_eq(&run_pass_with_classes(var_shl_ge, classes.clone()), &Core::Bool(true)));

        let var_shl_tz = Core::Let(
            s,
            Class::Raw,
            Box::new(prim_app(and_u64, vec![Core::Var(n), Core::Int(3)])),
            Box::new(prim_app(
                eq_u64,
                vec![
                    prim_app(
                        and_u64,
                        vec![
                            prim_app(shl_u64, vec![prim_app(shl_u64, vec![Core::Var(y), Core::Int(4)]), Core::Var(s)]),
                            Core::Int(15),
                        ],
                    ),
                    Core::Int(0),
                ],
            )),
        );
        assert!(alpha_eq(&run_pass_with_classes(var_shl_tz, classes.clone()), &Core::Bool(true)));

        // 4. Rotate KnownBits: `((rotr (x & 0xff) 8) & 0x00ff_ffff_ffff_ffff) == 0`.
        let rotr_masked = prim_app(
            eq_u64,
            vec![
                prim_app(
                    and_u64,
                    vec![
                        prim_app(rotr_u64, vec![prim_app(and_u64, vec![Core::Var(x), Core::Int(0xff)]), Core::Int(8)]),
                        Core::Int(0x00ff_ffff_ffff_ffff_u64 as i64),
                    ],
                ),
                Core::Int(0),
            ],
        );
        assert!(alpha_eq(&run_pass_with_classes(rotr_masked, classes.clone()), &Core::Bool(true)));
        let rotl_low = prim_app(
            and_u64,
            vec![prim_app(rotl_u64, vec![Core::Var(x), Core::Int(8)]), Core::Int(0xff)],
        );
        assert!(matches!(run_pass_with_classes(rotl_low, classes.clone()), Core::App(_, _)));

        // 5. Power-of-2 reduction + safe div/rem domain proofs:
        let p2_div = prim_app(udiv_u64, vec![Core::Var(x), Core::Int(8)]);
        assert!(alpha_eq(
            &run_pass_with_classes(p2_div, classes.clone()),
            &prim_app(shr_u64, vec![Core::Var(x), Core::Int(3)])
        ));
        let p2_rem = prim_app(urem_u64, vec![Core::Var(x), Core::Int(8)]);
        assert!(alpha_eq(
            &run_pass_with_classes(p2_rem, classes.clone()),
            &prim_app(and_u64, vec![Core::Var(x), Core::Int(7)])
        ));

        let nz_rem_lt = Core::Let(
            y,
            Class::Raw,
            Box::new(prim_app(add_u64, vec![prim_app(and_u64, vec![Core::Var(n), Core::Int(7)]), Core::Int(1)])),
            Box::new(prim_app(lt_u64, vec![prim_app(urem_u64, vec![Core::Var(x), Core::Var(y)]), Core::Int(8)])),
        );
        assert!(alpha_eq(&run_pass_with_classes(nz_rem_lt, classes.clone()), &Core::Bool(true)));

        let small_div = prim_app(udiv_u64, vec![prim_app(and_u64, vec![Core::Var(x), Core::Int(3)]), Core::Int(8)]);
        assert!(alpha_eq(&run_pass_with_classes(small_div, classes.clone()), &Core::Int(0)));

        let small_rem = Core::Let(
            s,
            Class::Raw,
            Box::new(prim_app(and_u64, vec![Core::Var(x), Core::Int(3)])),
            Box::new(prim_app(urem_u64, vec![Core::Var(s), Core::Int(8)])),
        );
        let expected_small_rem = Core::Let(
            s,
            Class::Raw,
            Box::new(prim_app(and_u64, vec![Core::Var(x), Core::Int(3)])),
            Box::new(Core::Var(s)),
        );
        assert!(alpha_eq(&run_pass_with_classes(small_rem, classes.clone()), &expected_small_rem));

        let unsafe_cmp = prim_app(lt_u64, vec![prim_app(urem_u64, vec![Core::Var(x), Core::Var(y)]), Core::Int(0)]);
        assert!(!matches!(run_pass_with_classes(unsafe_cmp, classes.clone()), Core::Bool(_)));

        // 6. Lemire direct divisibility: `(x % 10) == 0` and `(x % 8) /= 0`.
        let div10_eq = prim_app(eq_u64, vec![prim_app(urem_u64, vec![Core::Var(x), Core::Int(10)]), Core::Int(0)]);
        let rewritten_div10 = run_pass_with_classes(div10_eq, classes.clone());
        let expected_inv5: i64 = 14757395258967641293u64 as i64;
        let expected_lim10: i64 = (u64::MAX / 10) as i64;
        let expected_div10 = prim_app(
            PrimOp::Cmp { ty: Scalar::U64, op: CmpOp::Le },
            vec![
                prim_app(rotr_u64, vec![prim_app(mul_u64, vec![Core::Var(x), Core::Int(expected_inv5)]), Core::Int(1)]),
                Core::Int(expected_lim10),
            ],
        );
        assert!(alpha_eq(&rewritten_div10, &expected_div10), "got {rewritten_div10:?}");

        let div8_ne = prim_app(ne_u64, vec![prim_app(urem_u64, vec![Core::Var(x), Core::Int(8)]), Core::Int(0)]);
        let expected_div8 = prim_app(
            ne_u64,
            vec![prim_app(and_u64, vec![Core::Var(x), Core::Int(7)]), Core::Int(0)],
        );
        assert!(alpha_eq(&run_pass_with_classes(div8_ne, classes.clone()), &expected_div8));

        // Exhaustive 8-bit verification of Lemire divisibility rewrite for all C in 2..=255.
        for c in 2u64..=255 {
            for cop in [CmpOp::Eq, CmpOp::Ne] {
                let expr = prim_app(
                    PrimOp::Cmp { ty: Scalar::U8, op: cop },
                    vec![
                        prim_app(PrimOp::Rem { ty: Scalar::U8 }, vec![Core::Var(x), Core::Int(c as i64)]),
                        Core::Int(0),
                    ],
                );
                let rw = run_pass_with_classes(expr, classes.clone());
                for val in 0u8..=255 {
                    let expected = if cop == CmpOp::Eq { (val as u64 % c) == 0 } else { (val as u64 % c) != 0 };
                    let Core::App(cmp_head, cmp_args) = &rw else { panic!("expected Cmp") };
                    let Core::Prim(PrimOp::Cmp { ty: Scalar::U8, op: rw_op }) = cmp_head.as_ref() else { panic!() };
                    let Core::Int(limit) = cmp_args[1] else { panic!() };
                    #[crate::grows_stack]
                    fn ev(t: &Core, xv: u8) -> u8 {
                        match t {
                            Core::Var(_) => xv,
                            Core::Int(k) => *k as u8,
                            Core::App(h, xs) => match h.as_ref() {
                                Core::Prim(PrimOp::Bit { op: BitOp::And, .. }) => ev(&xs[0], xv) & ev(&xs[1], xv),
                                Core::Prim(PrimOp::Arith { op: ArithOp::Mul, .. }) => ev(&xs[0], xv).wrapping_mul(ev(&xs[1], xv)),
                                Core::Prim(PrimOp::Rotate { right: true, .. }) => ev(&xs[0], xv).rotate_right(ev(&xs[1], xv) as u32),
                                other => panic!("unexpected op {other:?}"),
                            },
                            other => panic!("unexpected term {other:?}"),
                        }
                    }
                    let lval = ev(&cmp_args[0], val);
                    let rval = limit as u8;
                    let actual = match rw_op {
                        CmpOp::Eq => lval == rval,
                        CmpOp::Ne => lval != rval,
                        CmpOp::Le => lval <= rval,
                        CmpOp::Gt => lval > rval,
                        other => panic!("unexpected cmp {other:?}"),
                    };
                    assert_eq!(actual, expected, "Lemire mismatch for C={c}, val={val}, cop={cop:?}");
                }
            }
        }

        // 7. Nat/Int Div/Rem safe folding and zero guard:
        let nat_div_const = prim_app(
            PrimOp::Nat(NatOp::Div),
            vec![Core::ConstBig { nat: true, digits: "17".into() }, Core::ConstBig { nat: true, digits: "5".into() }],
        );
        assert!(alpha_eq(
            &run_pass_with_classes(nat_div_const, classes.clone()),
            &Core::ConstBig { nat: true, digits: "3".into() }
        ));
        let int_div_neg = prim_app(
            PrimOp::Int(IntOp::Div),
            vec![Core::ConstBig { nat: false, digits: "-7".into() }, Core::ConstBig { nat: false, digits: "2".into() }],
        );
        assert!(alpha_eq(
            &run_pass_with_classes(int_div_neg, classes.clone()),
            &Core::ConstBig { nat: false, digits: "-3".into() }
        ));
        let int_rem_neg = prim_app(
            PrimOp::Int(IntOp::Rem),
            vec![Core::ConstBig { nat: false, digits: "-7".into() }, Core::ConstBig { nat: false, digits: "2".into() }],
        );
        assert!(alpha_eq(
            &run_pass_with_classes(int_rem_neg, classes.clone()),
            &Core::ConstBig { nat: false, digits: "-1".into() }
        ));
        let nat_div_zero = prim_app(
            PrimOp::Nat(NatOp::Div),
            vec![Core::ConstBig { nat: true, digits: "7".into() }, Core::ConstBig { nat: true, digits: "0".into() }],
        );
        assert!(!matches!(run_pass_with_classes(nat_div_zero, classes), Core::ConstBig { .. }));
    }

    #[test]
    fn aegraph_anf_rematerialization_bitwise_algebra_and_knownbits_pruning() {
        let x = LocalId(0);
        let y = LocalId(1);
        let t1 = LocalId(2);
        let t2 = LocalId(3);
        let mut classes = HashMap::new();
        for id in [x, y, t1, t2] {
            classes.insert(id, Class::Raw);
        }

        let add_u64 = PrimOp::Arith { ty: Scalar::U64, op: ArithOp::Add, mode: ArithMode::Wrapping };
        let sub_u64 = PrimOp::Arith { ty: Scalar::U64, op: ArithOp::Sub, mode: ArithMode::Wrapping };
        let mul_u64 = PrimOp::Arith { ty: Scalar::U64, op: ArithOp::Mul, mode: ArithMode::Wrapping };
        let and_u64 = PrimOp::Bit { ty: Scalar::U64, op: BitOp::And };
        let or_u64 = PrimOp::Bit { ty: Scalar::U64, op: BitOp::Or };
        let xor_u64 = PrimOp::Bit { ty: Scalar::U64, op: BitOp::Xor };
        let not_u64 = PrimOp::BitNot { ty: Scalar::U64 };
        let shl_u64 = PrimOp::Shift { ty: Scalar::U64, op: ShiftOp::Shl, checked: false };
        let shr_u64 = PrimOp::Shift { ty: Scalar::U64, op: ShiftOp::Shr, checked: false };
        let and_u8 = PrimOp::Bit { ty: Scalar::U8, op: BitOp::And };
        let or_u8 = PrimOp::Bit { ty: Scalar::U8, op: BitOp::Or };

        // 1. Cross-let XOR cancellation: `let t1 = x ^ y in t1 ^ y` -> `x` (dead `t1` dropped).
        let xor_cancel = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(xor_u64, vec![Core::Var(x), Core::Var(y)])),
            Box::new(prim_app(xor_u64, vec![Core::Var(t1), Core::Var(y)])),
        );
        assert!(alpha_eq(&run_pass_with_classes(xor_cancel, classes.clone()), &Core::Var(x)));

        // 2. Cross-let constant reassociation + rematerialization:
        //    `let t1 = x + 1 in let t2 = t1 + 2 in t2` -> `x + 3` (`t1` dropped).
        let add_reassoc = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(add_u64, vec![Core::Var(x), Core::Int(1)])),
            Box::new(prim_app(add_u64, vec![Core::Var(t1), Core::Int(2)])),
        );
        let expected_add3 = prim_app(add_u64, vec![Core::Var(x), Core::Int(3)]);
        assert!(alpha_eq(&run_pass_with_classes(add_reassoc, classes.clone()), &expected_add3));

        // 3. Cross-let double bit-not involution: `let t1 = ~x in ~t1` -> `x`.
        let not_inv = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(not_u64, vec![Core::Var(x)])),
            Box::new(prim_app(not_u64, vec![Core::Var(t1)])),
        );
        assert!(alpha_eq(&run_pass_with_classes(not_inv, classes.clone()), &Core::Var(x)));

        // 4. Power-of-2 mul strength reduction + shift-mask fold:
        //    `let t1 = x * 8 in t1 & 7` -> `0`!
        let mul_mask = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(mul_u64, vec![Core::Var(x), Core::Int(8)])),
            Box::new(prim_app(and_u64, vec![Core::Var(t1), Core::Int(7)])),
        );
        assert!(alpha_eq(&run_pass_with_classes(mul_mask, classes.clone()), &Core::Int(0)));

        // 5. Shift combine across `let`: `(x << 2) << 3` -> `x << 5`, and `(x >> 40) >> 24` -> `0`.
        let shl_combine = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(shl_u64, vec![Core::Var(x), Core::Int(2)])),
            Box::new(prim_app(shl_u64, vec![Core::Var(t1), Core::Int(3)])),
        );
        let expected_shl5 = prim_app(shl_u64, vec![Core::Var(x), Core::Int(5)]);
        assert!(alpha_eq(&run_pass_with_classes(shl_combine, classes.clone()), &expected_shl5));

        let shr_zero = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(shr_u64, vec![Core::Var(x), Core::Int(40)])),
            Box::new(prim_app(shr_u64, vec![Core::Var(t1), Core::Int(24)])),
        );
        assert!(alpha_eq(&run_pass_with_classes(shr_zero, classes.clone()), &Core::Int(0)));

        // 6. Complement & absorption across `let`: `x & ~x -> 0`, `x | (x & y) -> x`.
        let comp_and = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(not_u64, vec![Core::Var(x)])),
            Box::new(prim_app(and_u64, vec![Core::Var(x), Core::Var(t1)])),
        );
        assert!(alpha_eq(&run_pass_with_classes(comp_and, classes.clone()), &Core::Int(0)));

        let absorb_or = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(and_u64, vec![Core::Var(x), Core::Var(y)])),
            Box::new(prim_app(or_u64, vec![Core::Var(x), Core::Var(t1)])),
        );
        assert!(alpha_eq(&run_pass_with_classes(absorb_or, classes.clone()), &Core::Var(x)));

        // 7. Bit-blend mask coalescing: `(x & 0x0f) | (x & 0xf0)` on U8 -> `x`.
        let blend_u8 = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(and_u8, vec![Core::Var(x), Core::Int(0x0f)])),
            Box::new(Core::Let(
                t2,
                Class::Raw,
                Box::new(prim_app(and_u8, vec![Core::Var(x), Core::Int(0xf0)])),
                Box::new(prim_app(or_u8, vec![Core::Var(t1), Core::Var(t2)])),
            )),
        );
        assert!(alpha_eq(&run_pass_with_classes(blend_u8, classes.clone()), &Core::Var(x)));

        // 8. KnownBits mask pruning: `let t1 = (y << 8) in let t2 = (x | t1) in t2 & 0xff` -> `x & 0xff`.
        let kb_prune = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(shl_u64, vec![Core::Var(y), Core::Int(8)])),
            Box::new(Core::Let(
                t2,
                Class::Raw,
                Box::new(prim_app(or_u64, vec![Core::Var(x), Core::Var(t1)])),
                Box::new(prim_app(and_u64, vec![Core::Var(t2), Core::Int(0xff)])),
            )),
        );
        let expected_kb = prim_app(and_u64, vec![Core::Var(x), Core::Int(0xff)]);
        assert!(alpha_eq(&run_pass_with_classes(kb_prune, classes.clone()), &expected_kb));

        // 9. Cross-let additive cancellation: `let t1 = x - y in t1 + y` -> `x`.
        let sub_add = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(sub_u64, vec![Core::Var(x), Core::Var(y)])),
            Box::new(prim_app(add_u64, vec![Core::Var(t1), Core::Var(y)])),
        );
        assert!(alpha_eq(&run_pass_with_classes(sub_add, classes), &Core::Var(x)));
    }

    #[test]
    fn aegraph_compound_subtrees_bridge_identities_and_8bit_soundness() {
        let x = LocalId(0);
        let y = LocalId(1);
        let t1 = LocalId(2);
        let t2 = LocalId(3);
        let classes = HashMap::from([
            (x, Class::Raw),
            (y, Class::Raw),
            (t1, Class::Raw),
            (t2, Class::Raw),
        ]);

        let add_u64 = PrimOp::Arith { ty: Scalar::U64, op: ArithOp::Add, mode: ArithMode::Wrapping };
        let sub_u64 = PrimOp::Arith { ty: Scalar::U64, op: ArithOp::Sub, mode: ArithMode::Wrapping };
        let neg_u64 = PrimOp::Neg { ty: Scalar::U64, mode: ArithMode::Wrapping };
        let and_u64 = PrimOp::Bit { ty: Scalar::U64, op: BitOp::And };
        let or_u64 = PrimOp::Bit { ty: Scalar::U64, op: BitOp::Or };
        let xor_u64 = PrimOp::Bit { ty: Scalar::U64, op: BitOp::Xor };
        let not_u64 = PrimOp::BitNot { ty: Scalar::U64 };
        let shl_u64 = PrimOp::Shift { ty: Scalar::U64, op: ShiftOp::Shl, checked: false };
        let eq_u64 = PrimOp::Cmp { ty: Scalar::U64, op: CmpOp::Eq };
        let add_u8 = PrimOp::Arith { ty: Scalar::U8, op: ArithOp::Add, mode: ArithMode::Wrapping };
        let and_u8 = PrimOp::Bit { ty: Scalar::U8, op: BitOp::And };

        // 1. Inline compound subtree in `let`: `let t1 = x | (y << 8) in t1 & 0xff -> x & 0xff`.
        let inline_subtree = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(
                or_u64,
                vec![
                    Core::Var(x),
                    prim_app(shl_u64, vec![Core::Var(y), Core::Int(8)]),
                ],
            )),
            Box::new(prim_app(and_u64, vec![Core::Var(t1), Core::Int(0xff)])),
        );
        let expected_masked = prim_app(and_u64, vec![Core::Var(x), Core::Int(0xff)]);
        assert!(alpha_eq(
            &run_pass_with_classes(inline_subtree, classes.clone()),
            &expected_masked
        ));

        // 2. Saturated `prim/machine.*` canonicalizes to `Core::Prim` (including rotates, bitscans, conversions).
        let rot_global = Core::App(
            Box::new(Core::Global(GlobalId::new("prim/machine.rotate-left-u64"), vec![])),
            vec![Core::Var(x), Core::Int(7)],
        );
        let expected_rot = prim_app(
            PrimOp::Rotate { ty: Scalar::U64, right: false },
            vec![Core::Var(x), Core::Int(7)],
        );
        assert!(alpha_eq(
            &run_pass_with_classes(rot_global, classes.clone()),
            &expected_rot
        ));

        let widen_global = Core::App(
            Box::new(Core::Global(GlobalId::new("prim/machine.u32-to-u64"), vec![])),
            vec![Core::Var(x)],
        );
        let expected_widen = prim_app(
            PrimOp::Conv { from: Scalar::U32, to: Scalar::U64, mode: ConvMode::Total },
            vec![Core::Var(x)],
        );
        assert!(alpha_eq(
            &run_pass_with_classes(widen_global, classes.clone()),
            &expected_widen
        ));

        // 3. Two's-complement & arithmetic-mask bridges (*Hacker's Delight* Ch. 2).
        // `~x + 1 -> -x`
        let not_plus_one = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(not_u64, vec![Core::Var(x)])),
            Box::new(prim_app(add_u64, vec![Core::Var(t1), Core::Int(1)])),
        );
        assert!(alpha_eq(
            &run_pass_with_classes(not_plus_one, classes.clone()),
            &prim_app(neg_u64, vec![Core::Var(x)])
        ));

        // `-(~x) -> x + 1`
        let neg_not = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(not_u64, vec![Core::Var(x)])),
            Box::new(prim_app(neg_u64, vec![Core::Var(t1)])),
        );
        assert!(alpha_eq(
            &run_pass_with_classes(neg_not, classes.clone()),
            &prim_app(add_u64, vec![Core::Var(x), Core::Int(1)])
        ));

        // `x + x -> x << 1`
        let double_x = prim_app(add_u64, vec![Core::Var(x), Core::Var(x)]);
        assert!(alpha_eq(
            &run_pass_with_classes(double_x, classes.clone()),
            &prim_app(shl_u64, vec![Core::Var(x), Core::Int(1)])
        ));

        // Disjoint-mask addition on U8: `(x & 0x0f) + (x & 0xf0) -> x`
        let disjoint_add_u8 = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(and_u8, vec![Core::Var(x), Core::Int(0x0f)])),
            Box::new(Core::Let(
                t2,
                Class::Raw,
                Box::new(prim_app(and_u8, vec![Core::Var(x), Core::Int(0xf0)])),
                Box::new(prim_app(add_u8, vec![Core::Var(t1), Core::Var(t2)])),
            )),
        );
        assert!(alpha_eq(
            &run_pass_with_classes(disjoint_add_u8, classes.clone()),
            &Core::Var(x)
        ));

        // `(x | 0xff) - 0xff -> x & ~0xff` and `x - (x & 0xff) -> x & ~0xff`
        let expected_clear_lo = prim_app(and_u64, vec![Core::Var(x), Core::Int(!0xffi64)]);
        let or_sub = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(or_u64, vec![Core::Var(x), Core::Int(0xff)])),
            Box::new(prim_app(sub_u64, vec![Core::Var(t1), Core::Int(0xff)])),
        );
        assert!(alpha_eq(
            &run_pass_with_classes(or_sub, classes.clone()),
            &expected_clear_lo
        ));
        let sub_and = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(and_u64, vec![Core::Var(x), Core::Int(0xff)])),
            Box::new(prim_app(sub_u64, vec![Core::Var(x), Core::Var(t1)])),
        );
        assert!(alpha_eq(
            &run_pass_with_classes(sub_and, classes.clone()),
            &expected_clear_lo
        ));

        // De Morgan + outer complement: `~(~x & ~y) -> x | y`
        let demorgan = prim_app(
            not_u64,
            vec![prim_app(
                and_u64,
                vec![
                    prim_app(not_u64, vec![Core::Var(x)]),
                    prim_app(not_u64, vec![Core::Var(y)]),
                ],
            )],
        );
        assert!(alpha_eq(
            &run_pass_with_classes(demorgan, classes.clone()),
            &prim_app(or_u64, vec![Core::Var(x), Core::Var(y)])
        ));

        // Comparison bijections: `(x ^ 0x5a) == 0xa5 -> x == 0xff`, `(x ^ y) == 0 -> x == y`, `~x == ~y -> x == y`
        let xor_eq_const = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(xor_u64, vec![Core::Var(x), Core::Int(0x5a)])),
            Box::new(prim_app(eq_u64, vec![Core::Var(t1), Core::Int(0xa5)])),
        );
        assert!(alpha_eq(
            &run_pass_with_classes(xor_eq_const, classes.clone()),
            &prim_app(eq_u64, vec![Core::Var(x), Core::Int(0xff)])
        ));
        let xor_eq_zero = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(xor_u64, vec![Core::Var(x), Core::Var(y)])),
            Box::new(prim_app(eq_u64, vec![Core::Var(t1), Core::Int(0)])),
        );
        assert!(alpha_eq(
            &run_pass_with_classes(xor_eq_zero, classes.clone()),
            &prim_app(eq_u64, vec![Core::Var(x), Core::Var(y)])
        ));
        let not_eq_not = prim_app(
            eq_u64,
            vec![
                prim_app(not_u64, vec![Core::Var(x)]),
                prim_app(not_u64, vec![Core::Var(y)]),
            ],
        );
        assert!(alpha_eq(
            &run_pass_with_classes(not_eq_not, classes),
            &prim_app(eq_u64, vec![Core::Var(x), Core::Var(y)])
        ));

        // 4. Exhaustive 8-bit soundness check across all 256 x 256 inputs for every bridge law.
        for a in 0u8..=255 {
            assert_eq!((!a).wrapping_add(1), a.wrapping_neg());
            assert_eq!((!a).wrapping_neg(), a.wrapping_add(1));
            assert_eq!(!(a.wrapping_neg()), a.wrapping_sub(1));
            assert_eq!(a.wrapping_add(a), a.wrapping_shl(1));
            for b in 0u8..=255 {
                assert_eq!(a.wrapping_sub(a & b), a & !b);
                assert_eq!((a | b).wrapping_sub(b), a & !b);
                if (a & b) == 0 {
                    // For any value `v`, disjoint masks `a` and `b` satisfy `(v & a) + (v & b) == v & (a | b)`.
                    let v = a.rotate_left(3) ^ b.wrapping_mul(17);
                    assert_eq!((v & a).wrapping_add(v & b), v & (a | b));
                }
                assert_eq!((!a) & (!b), !(a | b));
                assert_eq!((!a) | (!b), !(a & b));
                assert_eq!((a ^ 0x5a) == b, a == (b ^ 0x5a));
                assert_eq!((!a) == b, a == (!b));
                assert_eq!(a.wrapping_neg() == b, a == b.wrapping_neg());
                assert_eq!((a ^ b) == 0, a == b);
                assert_eq!(a.wrapping_sub(b) == 0, a == b);
            }
        }
    }

    #[test]
    fn aegraph_conversions_neg_cancellation_and_user_prim_typeclass_unfolding() {
        let mut classes = HashMap::new();
        for i in 0..16 {
            classes.insert(LocalId(i), Class::Raw);
        }
        let x = LocalId(0);
        let y = LocalId(1);
        let u32_x = LocalId(2);
        let i32_x = LocalId(3);
        let u8_x = LocalId(4);
        let t1 = LocalId(5);
        let t2 = LocalId(6);

        let add_u64 = PrimOp::Arith { ty: Scalar::U64, op: ArithOp::Add, mode: ArithMode::Wrapping };
        let neg_u64 = PrimOp::Neg { ty: Scalar::U64, mode: ArithMode::Wrapping };
        let not_u64 = PrimOp::BitNot { ty: Scalar::U64 };
        let and_u64 = PrimOp::Bit { ty: Scalar::U64, op: BitOp::And };
        let or_u64 = PrimOp::Bit { ty: Scalar::U64, op: BitOp::Or };
        let shl_u64 = PrimOp::Shift { ty: Scalar::U64, op: ShiftOp::Shl, checked: false };

        let wrap_u64_u32 = PrimOp::Conv { from: Scalar::U64, to: Scalar::U32, mode: ConvMode::Wrapping };
        let u32_to_u64 = PrimOp::Conv { from: Scalar::U32, to: Scalar::U64, mode: ConvMode::Total };
        let wrap_u32_u8 = PrimOp::Conv { from: Scalar::U32, to: Scalar::U8, mode: ConvMode::Wrapping };
        let wrap_u64_u8 = PrimOp::Conv { from: Scalar::U64, to: Scalar::U8, mode: ConvMode::Wrapping };
        let i32_to_i64 = PrimOp::Conv { from: Scalar::I32, to: Scalar::I64, mode: ConvMode::Total };
        let wrap_i64_i32 = PrimOp::Conv { from: Scalar::I64, to: Scalar::I32, mode: ConvMode::Wrapping };
        let u8_to_u16 = PrimOp::Conv { from: Scalar::U8, to: Scalar::U16, mode: ConvMode::Total };
        let u16_to_u64 = PrimOp::Conv { from: Scalar::U16, to: Scalar::U64, mode: ConvMode::Total };
        let u8_to_u64 = PrimOp::Conv { from: Scalar::U8, to: Scalar::U64, mode: ConvMode::Total };

        // 1a. `u32ToU64(wrappingU64ToU32(x)) -> x & 0xffffffff`, feeding KnownBits mask pruning:
        // `((u32ToU64(wrappingU64ToU32(x))) | (y << 32)) & 0xffffffff -> x & 0xffffffff`.
        let conv_mask_chain = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(wrap_u64_u32, vec![Core::Var(x)])),
            Box::new(Core::Let(
                t2,
                Class::Raw,
                Box::new(prim_app(u32_to_u64, vec![Core::Var(t1)])),
                Box::new(prim_app(
                    and_u64,
                    vec![
                        prim_app(
                            or_u64,
                            vec![
                                Core::Var(t2),
                                prim_app(shl_u64, vec![Core::Var(y), Core::Int(32)]),
                            ],
                        ),
                        Core::Int(0xffff_ffff),
                    ],
                )),
            )),
        );
        let conv_mask_pass1 = run_pass_with_classes(conv_mask_chain, classes.clone());
        let expected_conv_mask = Core::Let(
            t2,
            Class::Raw,
            Box::new(prim_app(and_u64, vec![Core::Var(x), Core::Int(0xffff_ffff)])),
            Box::new(Core::Var(t2)),
        );
        assert!(alpha_eq(
            &run_pass_with_classes(conv_mask_pass1, classes.clone()),
            &expected_conv_mask
        ));

        // 1b. Lossless widen -> wrapping truncate back to original scalar is identity.
        let roundtrip_u32 = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(u32_to_u64, vec![Core::Var(u32_x)])),
            Box::new(prim_app(wrap_u64_u32, vec![Core::Var(t1)])),
        );
        assert!(alpha_eq(&run_pass_with_classes(roundtrip_u32, classes.clone()), &Core::Var(u32_x)));

        let roundtrip_i32 = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(i32_to_i64, vec![Core::Var(i32_x)])),
            Box::new(prim_app(wrap_i64_i32, vec![Core::Var(t1)])),
        );
        assert!(alpha_eq(&run_pass_with_classes(roundtrip_i32, classes.clone()), &Core::Var(i32_x)));

        // 1c. Chained narrowing truncations & chained lossless widenings collapse to one conversion.
        let chain_narrow = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(wrap_u64_u32, vec![Core::Var(x)])),
            Box::new(prim_app(wrap_u32_u8, vec![Core::Var(t1)])),
        );
        assert!(alpha_eq(
            &run_pass_with_classes(chain_narrow, classes.clone()),
            &prim_app(wrap_u64_u8, vec![Core::Var(x)])
        ));

        let chain_widen = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(u8_to_u16, vec![Core::Var(u8_x)])),
            Box::new(prim_app(u16_to_u64, vec![Core::Var(t1)])),
        );
        assert!(alpha_eq(
            &run_pass_with_classes(chain_widen, classes.clone()),
            &prim_app(u8_to_u64, vec![Core::Var(u8_x)])
        ));

        // 2. `wrapping-neg` additive cancellations:
        // `((~x) + 1) + (-(~x)) -> (-x) + (x + 1) -> 1`, `x + (-x) -> 0`, `(x + (-y)) + y -> x`.
        let twos_sum = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(add_u64, vec![prim_app(not_u64, vec![Core::Var(x)]), Core::Int(1)])),
            Box::new(Core::Let(
                t2,
                Class::Raw,
                Box::new(prim_app(neg_u64, vec![prim_app(not_u64, vec![Core::Var(x)])])),
                Box::new(prim_app(add_u64, vec![Core::Var(t1), Core::Var(t2)])),
            )),
        );
        assert!(alpha_eq(&run_pass_with_classes(twos_sum, classes.clone()), &Core::Int(1)));

        let self_neg_add = prim_app(add_u64, vec![Core::Var(x), prim_app(neg_u64, vec![Core::Var(x)])]);
        assert!(alpha_eq(&run_pass_with_classes(self_neg_add, classes.clone()), &Core::Int(0)));

        let cancel_neg_y = Core::Let(
            t1,
            Class::Raw,
            Box::new(prim_app(add_u64, vec![Core::Var(x), prim_app(neg_u64, vec![Core::Var(y)])])),
            Box::new(prim_app(add_u64, vec![Core::Var(t1), Core::Var(y)])),
        );
        assert!(alpha_eq(&run_pass_with_classes(cancel_neg_y, classes), &Core::Var(x)));

        // 3. Exhaustive 8/16-bit soundness checks for conversion compositions & neg cancellations.
        for a16 in (0u16..=u16::MAX).step_by(17) {
            assert_eq!((a16 as u8) as u16, a16 & 0x00ff);
            assert_eq!(((a16 as u8) as i8) as u8, a16 as u8);
        }
        for a in 0u8..=255 {
            assert_eq!(((a as u16) as u8), a);
            let sa = a as i8;
            assert_eq!(((sa as i16) as i8), sa);
            assert_eq!(a.wrapping_add(a.wrapping_neg()), 0);
            assert_eq!(a.wrapping_neg().wrapping_add(a), 0);
            for b in 0u8..=255 {
                assert_eq!(a.wrapping_neg().wrapping_add(a.wrapping_add(b)), b);
                assert_eq!(a.wrapping_add(b.wrapping_neg()).wrapping_add(b), a);
            }
        }

        // 4. User-defined `prim` (`meta.prim_body`) inside a user typeclass method
        // joins `unfoldable_names` AND inlines at direct call sites even when also
        // referenced in a live dictionary value.
        let mut user_prim = FnDef {
            id: GlobalId::new("Tls.aes-round"),
            params: vec!["blk".into(), "key".into()].into(),
            body: Core::Unit,
            prim: None,
            ctor: None,
            hints: crate::core::FnHints::default(),
            meta: crate::core::FnMeta { prim_body: true, pure: true, ..Default::default() },
            repr: crate::core::UnitRepr {
                params: vec![Class::Raw, Class::Raw].into(),
                result: Some(Class::Raw),
                ..Default::default()
            },
        };
        user_prim.meta.prim_body = true;
        let inst_method = FnDef {
            id: GlobalId::new("Tls.Cipher_Aes.encrypt-block"),
            params: vec!["self".into(), "blk".into(), "key".into()].into(),
            body: Core::App(
                Box::new(Core::Global(GlobalId::new("Tls.aes-round"), vec![])),
                vec![Core::Var(LocalId(1)), Core::Var(LocalId(2))],
            ),
            prim: None,
            ctor: None,
            hints: crate::core::FnHints::default(),
            meta: crate::core::FnMeta { pure: true, ..Default::default() },
            repr: crate::core::UnitRepr {
                params: vec![Class::Raw, Class::Raw, Class::Raw].into(),
                result: Some(Class::Raw),
                ..Default::default()
            },
        };
        let caller = FnDef {
            id: GlobalId::new("Main.main"),
            params: vec!["b".into(), "k".into()].into(),
            body: Core::Let(
                LocalId(2),
                Class::Obj,
                // Keep a value reference to the method too (simulating a live dictionary)
                Box::new(Core::Global(GlobalId::new("Tls.Cipher_Aes.encrypt-block"), vec![])),
                Box::new(Core::App(
                    Box::new(Core::Global(GlobalId::new("Tls.Cipher_Aes.encrypt-block"), vec![])),
                    vec![Core::Unit, Core::Var(LocalId(0)), Core::Var(LocalId(1))],
                )),
            ),
            prim: None,
            ctor: None,
            hints: crate::core::FnHints::default(),
            meta: crate::core::FnMeta::default(),
            repr: crate::core::UnitRepr {
                params: vec![Class::Raw, Class::Raw].into(),
                result: Some(Class::Raw),
                ..Default::default()
            },
        };
        let mut prog = Program::from_functions(vec![user_prim, inst_method, caller]);
        prog.main = Some(GlobalId::new("Main.main"));
        let class = unfoldable_names(&prog);
        assert!(
            class.contains("Tls.Cipher_Aes.encrypt-block"),
            "typeclass method wrapping user `prim` must be unfoldable: {class:?}"
        );
        let mut rep = SimplifyReport::default();
        simplify(&mut prog, &SimplifyOptions::default(), &mut rep);
        let main_fn = prog.fns.iter().find(|f| f.id.as_str() == "Main.main").unwrap();
        let mut mentioned = Vec::new();
        units_mentioned(&main_fn.body, &mut mentioned);
        assert!(
            mentioned.iter().any(|u| u == "Tls.aes-round"),
            "caller must directly invoke user `prim` after unfolding typeclass method: {:?}",
            main_fn.body
        );
    }
}

#[cfg(test)]
mod join_copy_tests {
    use super::*;
    use crate::core::CBranch;

    fn validate_targets(body: &Core, scope: &mut Vec<JoinId>, bound: &mut HashSet<JoinId>) {
        validate_targets_in(body, scope, bound, "legitimate copy");
    }

    #[crate::grows_stack]
    fn validate_targets_in(
        body: &Core,
        scope: &mut Vec<JoinId>,
        bound: &mut HashSet<JoinId>,
        owner: &str,
    ) {
        match body {
            Core::Join { id, body, rest, .. } => {
                assert!(bound.insert(*id), "{owner}: duplicate target {id:?}");
                validate_targets_in(body, scope, bound, owner);
                scope.push(*id);
                validate_targets_in(rest, scope, bound, owner);
                scope.pop();
            }
            Core::Jump { id, args } => {
                assert!(scope.contains(id), "{owner}: jump lost its lexical target {id:?}");
                for arg in args { validate_targets_in(arg, scope, bound, owner); }
            }
            _ => for child in child_slots_imm(body) {
                validate_targets_in(child, scope, bound, owner);
            },
        }
    }

    #[test]
    fn legitimate_join_copies_freshen_scoped_targets_but_keep_outer_jumps() {
        let outer = JoinId(3);
        let inner = JoinId(4);
        let external = JoinId(77);
        let original = Core::Join {
            id: outer, params: Vec::new().into(),
            body: Box::new(Core::Jump { id: external, args: Vec::new() }),
            rest: Box::new(Core::Join {
                id: inner, params: Vec::new().into(),
                body: Box::new(Core::Jump { id: outer, args: Vec::new() }),
                rest: Box::new(Core::If(
                    Box::new(Core::Var(LocalId(0))),
                    CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Jump { id: inner, args: Vec::new() }) })),
                    CBranch(Box::new(crate::core::CBranchInner { weight: None, body: Box::new(Core::Jump { id: external, args: Vec::new() }) })),
                )),
            }),
        };
        let mut fresh = Fresh { local: 100, join: 200, projection: None, unit: None };
        let mut seen = HashSet::new();
        for expected in [JoinId(200), JoinId(202)] {
            let mut copy = original.clone();
            rename_binders(&mut copy, &mut HashMap::new(), &mut fresh);
            validate_targets(&copy, &mut vec![external], &mut seen);
            let Core::Join { id, body, rest, .. } = &copy else { panic!("join copy lost its body"); };
            assert_eq!(*id, expected);
            assert!(matches!(body.as_ref(), Core::Jump { id, .. } if *id == external));
            let Core::Join { id: nested, body, .. } = rest.as_ref() else { panic!("nested target lost"); };
            assert_eq!(nested.0, expected.0 + 1);
            assert!(matches!(body.as_ref(), Core::Jump { id, .. } if *id == expected));
        }
        assert_eq!(seen.len(), 4, "two copies must own four distinct targets");
    }

    #[test]
    fn actual_inliner_retains_unsupported_scoped_matrix_callees() {
        let source = crate::cinch_corpus::source("src_simplify", "actual_inliner_retains_unsupported_scoped_matrix_callees");
        let mut program = crate::driver::check_sources(source, "<join-copy-inliner>")
            .expect("actual source matrix checks before optimization");
        for function in &program.fns {
            validate_targets_in(&function.body, &mut Vec::new(), &mut HashSet::new(), &function.id.symbol());
        }
        let choose = program.fns.iter().find(|function| function.id.symbol() == "Main.choose")
            .expect("the source matrix definition exists");
        let mut original_targets = HashSet::new();
        validate_targets(&choose.body, &mut Vec::new(), &mut original_targets);
        assert!(!original_targets.is_empty(), "the copied source must contain actual joins");
        let before = program.fns.iter().find(|function| function.id.symbol() == "Main.caller")
            .expect("the original dynamic caller exists");
        let mut calls = Vec::new();
        units_mentioned(&before.body, &mut calls);
        assert!(calls.iter().any(|name| name == "Main.choose"), "the caller must actually call choose");
        let options = SimplifyOptions {
            inline_small_size: 1024,
            inline_large_size: 2048,
            ..SimplifyOptions::default()
        };
        let mut report = SimplifyReport::default();
        simplify(&mut program, &options, &mut report);
        for function in &program.fns {
            validate_targets_in(&function.body, &mut Vec::new(), &mut HashSet::new(), &function.id.symbol());
        }
        let caller = program.fns.iter().find(|function| function.id.symbol() == "Main.caller")
            .expect("the dynamic caller remains available");
        let mut remaining_calls = Vec::new();
        units_mentioned(&caller.body, &mut remaining_calls);
        assert!(remaining_calls.iter().any(|name| name == "Main.choose"),
            "existing carry-join admission must retain this scoped callee");
        let retained = program.fns.iter().find(|function| function.id.symbol() == "Main.choose")
            .expect("the refused scoped callee remains available");
        let mut targets = HashSet::new();
        validate_targets(&retained.body, &mut Vec::new(), &mut targets);
        assert!(!targets.is_empty(), "the refusal must concern a real scoped continuation");
    }

    #[test]
    fn inline_annotations_honored_in_unfoldable_ifaceopt_and_simplify() {
        let source = crate::cinch_corpus::source("src_simplify", "inline_annotations_honored");
        let program = crate::driver::check_sources(source, "Main.cinch")
            .expect("inline_annotations_honored checks");

        let unfold = unfoldable_names(&program);
        assert!(
            !unfold.contains("Main.opaque-step"),
            "#[inline(never)] must never enter unfoldable_names"
        );
        assert!(
            !unfold.contains("Main.opaque-cb"),
            "#[noinline] must never enter unfoldable_names"
        );
        assert!(
            !unfold.contains("Main.cold-fallback"),
            "#[cold] must never enter unfoldable_names"
        );

        // Verify `.cpk` interface optimisation export + round-trip honors inline annotations.
        // Run non-inlining simplification first so dictionary projections lower to direct calls,
        // matching `driver.rs` before `ModuleBodyIndex::new`.
        let mut pre_export = program.clone();
        let mut pre_report = SimplifyReport::default();
        simplify(
            &mut pre_export,
            &SimplifyOptions {
                inline: false,
                ..SimplifyOptions::default()
            },
            &mut pre_report,
        );
        let export_unfold = unfoldable_names(&pre_export);
        let index = crate::ifaceopt::ModuleBodyIndex::new(&pre_export, &export_unfold);
        let opt = index.for_contract("Main", "test-hash".to_owned());
        assert!(
            !opt.bodies.iter().any(|b| {
                b.unit == "Main.opaque-step"
                    || b.unit == "Main.opaque-cb"
                    || b.unit == "Main.cold-fallback"
            }),
            "ifaceopt must never export #[inline(never)], #[noinline], or #[cold] bodies"
        );
        let classify_export = opt
            .bodies
            .iter()
            .find(|b| b.unit == "Main.classify-modes")
            .expect("#[inline(always)] multi-case body must be exported in ifaceopt");
        assert_eq!(classify_export.inline, Some(crate::core::InlineHint::Always));

        let json = opt.to_json();
        let decoded = crate::ifaceopt::Optimisation::from_json(&json)
            .expect("ifaceopt JSON round-trips");
        let decoded_classify = decoded
            .bodies
            .iter()
            .find(|b| b.unit == "Main.classify-modes")
            .expect("round-tripped classify-modes exists");
        assert_eq!(decoded_classify.inline, Some(crate::core::InlineHint::Always));
        let restored_fns = crate::ifaceopt::foreign_defs(&decoded);
        let restored_fn = restored_fns
            .iter()
            .find(|f| f.id.as_str() == "Main.classify-modes")
            .expect("foreign_defs reconstructs classify-modes FnDef");
        assert_eq!(restored_fn.hints.inline, Some(crate::core::InlineHint::Always));

        // Run full specialization + simplify (`specialize::optimize`) and verify direct calls:
        // - `opaque-step`, `opaque-cb`, and `cold-fallback` calls remain out-of-line.
        // - `classify-modes` and polymorphic `choose-pair` calls are monomorphized, inlined, and folded away.
        let (optimized, _) =
            crate::specialize::optimize(&program, &crate::core::TargetProfile::native())
                .expect("specialize::optimize succeeds");
        let compute = optimized
            .fns
            .iter()
            .find(|f| f.id.as_str() == "Main.compute")
            .unwrap_or_else(|| {
                optimized
                    .fns
                    .iter()
                    .find(|f| f.id.as_str() == "Main.main")
                    .expect("Main.compute or Main.main exists")
            });
        let mut calls = Vec::new();
        units_mentioned(&compute.body, &mut calls);
        assert!(
            calls.iter().any(|c| c == "Main.opaque-step"),
            "#[inline(never)] call must be preserved: got {calls:?}"
        );
        assert!(
            calls.iter().any(|c| c == "Main.opaque-cb"),
            "#[noinline] call must be preserved: got {calls:?}"
        );
        assert!(
            !calls.iter().any(|c| c == "Main.classify-modes"),
            "#[inline(always)] call must be inlined: got {calls:?}"
        );
        assert!(
            !calls.iter().any(|c| c.starts_with("Main.choose-pair")),
            "#[inline] call must be inlined: got {calls:?}"
        );
    }
}
