//! Native Cinch-syntax Datalog & relational pipeline for the Stage 0 Rust seed.
//!
//! Mirrors Stage 3 `compiler/cinch/rel/{types,stratify,plan,engine}.cinch`:
//! - `Table Open a` / `Table Closed a` discovery (`table/open`, `table/open-keyed`,
//!   `table/close`, `table/from-json`, `table/from-list`).
//! - Zero-keyword typed attributes (`meta/attr/attr`, `meta/attr/attr-defaults`)
//!   with module-scoped resolution, `AttrTarget` checking, `(field = val)`
//!   record-update desugaring, and `meta/attr/check-payload` typecheck witnesses.
//! - `meta insert <table-path> <rows>` validation (`E-META-TARGET`,
//!   `data/query/check-insert-types` phantom-mode & `IntoQuery` witnesses).
//! - Polarity-aware Tarjan SCC stratification (`E-META-STRATIFY`, `E-QUERY-STRATIFY`),
//!   cycle-safe demand-driven compile-time `query` & `meta insert` fixpoint
//!   evaluation, and `table/open-keyed` conflict checking (`E-META-CONFLICT`).
//! - Runtime `query` fixed-point lowering (Bancilhon multi-premise semi-naive,
//!   Magic-Set demand memoization, mutual recursion, and monotone semilattice
//!   `min` / `max` / `fold` / `fold-widen`).
//! - `.rodata` `XIDT` (`0x54444958`) open-addressed CSR hash-index slab encoding,
//!   immortal `from-rodata` reification, and qualified `by` probe lowering.

use crate::ast::{
    Alt, AltArm, Attribute, ConPath, DataBody, Decl, DoStmt, Equation, Import,
    LocalDecl, MetaDecl, ModPath, Module, Name, OpticSeg, Pat, PatRecordField, QuoteBody,
    QuoteKind, RecordFieldInit, ResolvedHeapAttr, Span, Term, Type, VarPath,
};
use crate::check::StagingCx;
use crate::parser::FixityTable;
use crate::{Error, Result};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

// The last round must observe no growth. Never publish a prefix as a table.
const META_ROUND_LIMIT: usize = 128;

const CSR_MAGIC_U32: u32 = 0x5444_4958; // "XIDT" little-endian
const FNV64_OFFSET: u64 = 14_695_981_039_346_656_037;
const FNV64_PRIME: u64 = 1_099_511_628_211;

const BUILTIN_COMPILER_ATTRS: &[&str] = &[
    "when",
    "derive",
    "diverges",
    "total",
    "decreases",
    "repr",
    "role",
    "inline",
    "noinline",
    "cold",
    "hot",
    "no_alloc",
    "compile_fail",
    "check_mutations",
    "mutation_law",
    "mutation_target",
    "skip_mutations",
    "native_proof",
    "law",
    "proof",
    "trust_contract",
    "trust-contract",
    "static_mut",
    "thread_local",
    "export_c",
    "import_c",
    "wasm_import",
    "wasm_export",
    "invariant",
    "eventually",
    "always",
    "leads_to",
    "allow",
    "deny",
    "warn",
    "deprecated",
    "test",
    "bench",
    "property",
    "simd",
    "align",
    "packed",
    "unboxed",
    "transparent",
    "opaque",
    "sealed",
    "non_exhaustive",
    "must_use",
    "track_caller",
];

const META_TABLES_EXPORTS: &[&str] = &[
    "modules",
    "types",
    "fields",
    "ctors",
    "functions",
    "instances",
    "source-instances",
    "resolved-instances",
    "calls",
    "derive-requests",
    "diagnostics",
    "type-decls",
    "instance-decls",
    "value-decls",
    "hide-symbols",
    "allow-lints",
    "deny-lints",
    "tests",
    "artifacts",
    "open-variants",
];

fn is_stdlib_rel_mod(mname: &str) -> bool {
    matches!(
        mname,
        "prim/rel" | "data/table" | "data/query" | "meta/attr" | "meta/tables"
    )
}

fn last_seg(s: &str) -> &str {
    let p1 = s.rsplit('/').next().unwrap_or(s);
    p1.rsplit('.').next().unwrap_or(p1)
}

fn var_path_string(vp: &VarPath) -> String {
    if vp.quals.is_empty() {
        vp.name.text.clone()
    } else {
        let mut out = String::new();
        for q in &vp.quals {
            out.push_str(&q.text);
            out.push('/');
        }
        out.push_str(&vp.name.text);
        out
    }
}

fn con_path_string(cp: &ConPath) -> String {
    cp.segments
        .iter()
        .map(|s| s.text.as_str())
        .collect::<Vec<_>>()
        .join("/")
}

fn mk_var(qual: Option<&str>, name: &str, sp: Span) -> Term {
    let quals = match qual {
        Some(q) => q.split('/').map(|seg| Name::new(seg, sp)).collect(),
        None => Vec::new(),
    };
    Term::Var(VarPath {
        quals,
        name: Name::new(name, sp),
    })
}

fn mk_var_from_slash(raw: &str, sp: Span) -> Term {
    let norm = raw.replace('.', "/");
    let parts: Vec<&str> = norm.split('/').filter(|p| !p.is_empty()).collect();
    if parts.len() <= 1 {
        mk_var(None, parts.first().copied().unwrap_or(raw), sp)
    } else {
        let (quals, last) = parts.split_at(parts.len() - 1);
        Term::Var(VarPath {
            quals: quals.iter().map(|q| Name::new(*q, sp)).collect(),
            name: Name::new(last[0], sp),
        })
    }
}

fn mk_con(qual: Option<&str>, name: &str, sp: Span) -> Term {
    let mut segments = Vec::new();
    if let Some(q) = qual {
        for seg in q.split('/') {
            segments.push(Name::new(seg, sp));
        }
    }
    segments.push(Name::new(name, sp));
    Term::Con(ConPath { segments })
}

fn mk_con_path(raw: &str, sp: Span) -> ConPath {
    let norm = raw.replace('.', "/");
    let segments = norm
        .split('/')
        .filter(|s| !s.is_empty())
        .map(|s| Name::new(s, sp))
        .collect();
    ConPath { segments }
}

fn mk_app(fn_term: Term, mut new_args: Vec<Term>, sp: Span) -> Term {
    if new_args.is_empty() {
        return fn_term;
    }
    match fn_term {
        Term::App(head, mut existing, _) => {
            existing.append(&mut new_args);
            Term::App(head, existing, sp)
        }
        other => Term::App(Box::new(other), new_args, sp),
    }
}

fn q_helper(member: &str, sp: Span) -> Term {
    mk_var(Some("__cinch_rel_q"), member, sp)
}

fn p_helper(member: &str, sp: Span) -> Term {
    mk_var(Some("__cinch_rel_prim"), member, sp)
}

fn t_helper(member: &str, sp: Span) -> Term {
    p_helper(member, sp)
}

/// Normalize curried applications and `x |> f` into `(head, args)`.
fn flatten_call(term: &Term) -> (&Term, Vec<&Term>) {
    match term {
        Term::App(head, args, _) => {
            if let Term::Var(vp) = head.as_ref() {
                if vp.quals.is_empty() && vp.name.text == "|>" && args.len() == 2 {
                    let (f_head, mut f_args) = flatten_call(&args[1]);
                    f_args.push(&args[0]);
                    return (f_head, f_args);
                }
                if vp.quals.is_empty() && vp.name.text == "$" && args.len() == 2 {
                    let (f_head, mut f_args) = flatten_call(&args[0]);
                    f_args.push(&args[1]);
                    return (f_head, f_args);
                }
            }
            let (inner_h, mut inner_args) = flatten_call(head);
            inner_args.extend(args.iter());
            (inner_h, inner_args)
        }
        other => (other, Vec::new()),
    }
}

fn head_var_name(term: &Term) -> Option<String> {
    match term {
        Term::Var(vp) => Some(var_path_string(vp)),
        Term::TypeApp(inner, _, _) => head_var_name(inner),
        _ => None,
    }
}

fn is_named_call(want: &str, term: &Term) -> bool {
    head_var_name(term).is_some_and(|n| last_seg(&n) == want)
}

// ---------------------------------------------------------------------------
// Public fast-path predicates
// ---------------------------------------------------------------------------

#[crate::grows_stack]
pub fn term_has_local_query(term: &Term) -> bool {
    match term {
        Term::Var(vp) => vp.quals.is_empty() && vp.name.text == "__cinch_local_query__",
        Term::App(f, args, _) => {
            term_has_local_query(f) || args.iter().any(term_has_local_query)
        }
        Term::Lam(_, b, _)
        | Term::Ann(b, _, _)
        | Term::Neg(b, _)
        | Term::Proj(b, _, _)
        | Term::TypeApp(b, _, _)
        | Term::CpsWrap(b, _)
        | Term::Quote { body: b, .. }
        | Term::Splice { body: b, .. } => term_has_local_query(b),
        Term::Let(ds, b, _) | Term::Letrec(ds, b, _) => {
            ds.iter().any(local_decl_has_query) || term_has_local_query(b)
        }
        Term::If { cond, then, els, .. } => {
            term_has_local_query(cond) || term_has_local_query(then) || term_has_local_query(els)
        }
        Term::Case(scrut, alts, _) => {
            term_has_local_query(scrut)
                || alts
                    .iter()
                    .any(|a| a.as_arm().is_some_and(|arm| term_has_local_query(&arm.body)))
        }
        Term::Tuple(xs, _) | Term::List(xs, _) => xs.iter().any(term_has_local_query),
        Term::Do { stmts, .. } => stmts.iter().any(|s| match s {
            DoStmt::Bind { term, .. } | DoStmt::Using { term, .. } | DoStmt::Expr { term, .. } => {
                term_has_local_query(term)
            }
            DoStmt::Let { decls, .. } => decls.iter().any(local_decl_has_query),
            DoStmt::Splice { body, .. } => term_has_local_query(body),
        }),
        _ => false,
    }
}

fn local_decl_has_query(ld: &LocalDecl) -> bool {
    match ld {
        LocalDecl::Eq { body, .. } | LocalDecl::Bind { body, .. } | LocalDecl::Lazy { body, .. } => {
            term_has_local_query(body)
        }
        LocalDecl::Sig { name, .. } => name.text.starts_with("$query$"),
    }
}

pub fn equation_has_local_query(eq: &Equation) -> bool {
    term_has_local_query(&eq.body) || eq.locals.iter().any(local_decl_has_query)
}

fn is_non_builtin_attr(a: &Attribute) -> bool {
    let nm = a.name();
    !BUILTIN_COMPILER_ATTRS.contains(&nm.as_str())
}

#[crate::grows_stack]
fn term_has_non_builtin_branch_attr(term: &Term) -> bool {
    match term {
        Term::If {
            cond,
            then,
            els,
            cond_attrs,
            then_attrs,
            else_attrs,
            ..
        } => {
            cond_attrs.as_slice().iter().any(is_non_builtin_attr)
                || then_attrs.as_slice().iter().any(is_non_builtin_attr)
                || else_attrs.as_slice().iter().any(is_non_builtin_attr)
                || term_has_non_builtin_branch_attr(cond)
                || term_has_non_builtin_branch_attr(then)
                || term_has_non_builtin_branch_attr(els)
        }
        Term::Case(scrut, alts, _) => {
            term_has_non_builtin_branch_attr(scrut)
                || alts.iter().any(|a| match a {
                    Alt::Arm(arm) => {
                        arm.attrs.iter().any(is_non_builtin_attr)
                            || arm.guard_attrs.iter().any(is_non_builtin_attr)
                            || arm
                                .guard
                                .as_ref()
                                .is_some_and(term_has_non_builtin_branch_attr)
                            || term_has_non_builtin_branch_attr(&arm.body)
                    }
                    Alt::Splice(b, _) => term_has_non_builtin_branch_attr(b),
                })
        }
        Term::App(f, args, _) => {
            term_has_non_builtin_branch_attr(f)
                || args.iter().any(term_has_non_builtin_branch_attr)
        }
        Term::Lam(_, b, _)
        | Term::Ann(b, _, _)
        | Term::Neg(b, _)
        | Term::Proj(b, _, _)
        | Term::TypeApp(b, _, _)
        | Term::CpsWrap(b, _)
        | Term::Quote { body: b, .. }
        | Term::Splice { body: b, .. } => term_has_non_builtin_branch_attr(b),
        Term::Let(ds, b, _) | Term::Letrec(ds, b, _) => {
            ds.iter().any(local_decl_has_non_builtin_branch_attr)
                || term_has_non_builtin_branch_attr(b)
        }
        Term::Tuple(xs, _) | Term::List(xs, _) => {
            xs.iter().any(term_has_non_builtin_branch_attr)
        }
        Term::Record { spread, fields, .. } => {
            spread
                .as_ref()
                .is_some_and(|s| term_has_non_builtin_branch_attr(s))
                || fields.iter().any(|fi| match fi {
                    RecordFieldInit::Field { value: Some(v), .. } => {
                        term_has_non_builtin_branch_attr(v)
                    }
                    _ => false,
                })
        }
        Term::Do { stmts, .. } => stmts.iter().any(|s| match s {
            DoStmt::Bind { term, .. } | DoStmt::Using { term, .. } | DoStmt::Expr { term, .. } => {
                term_has_non_builtin_branch_attr(term)
            }
            DoStmt::Let { decls, .. } => decls.iter().any(local_decl_has_non_builtin_branch_attr),
            DoStmt::Splice { body, .. } => term_has_non_builtin_branch_attr(body),
        }),
        _ => false,
    }
}

fn local_decl_has_non_builtin_branch_attr(ld: &LocalDecl) -> bool {
    match ld {
        LocalDecl::Eq { body, .. } | LocalDecl::Bind { body, .. } | LocalDecl::Lazy { body, .. } => {
            term_has_non_builtin_branch_attr(body)
        }
        LocalDecl::Sig { .. } => false,
    }
}

fn equation_has_non_builtin_branch_attr(eq: &Equation) -> bool {
    eq.attrs.iter().any(is_non_builtin_attr)
        || eq
            .guard
            .as_ref()
            .is_some_and(term_has_non_builtin_branch_attr)
        || term_has_non_builtin_branch_attr(&eq.body)
        || eq.locals.iter().any(local_decl_has_non_builtin_branch_attr)
}

#[crate::grows_stack]
fn decl_needs_rel(d: &Decl) -> bool {
    match d {
        Decl::Meta(MetaDecl::Insert { .. }) => true,
        Decl::ValueSig { modifier: Some(m), .. } if m.text == "query" => true,
        Decl::ValueSig { ty, .. } => parse_table_sig(Some(ty)).is_some(),
        Decl::Equation { modifier, eq } => {
            modifier.as_ref().is_some_and(|m| m.text == "query")
                || equation_has_local_query(eq)
                || term_mentions_rel_do(&eq.body)
                || equation_has_non_builtin_branch_attr(eq)
        }
        Decl::Attributed { attrs, inner } => {
            attrs.iter().any(is_non_builtin_attr) || decl_needs_rel(inner)
        }
        Decl::Data(dd) => match &dd.body {
            DataBody::Ctors(cs) => cs.iter().any(|c| c.attrs.iter().any(is_non_builtin_attr)),
            DataBody::Record { fields, .. } => fields.iter().any(|f| {
                f.as_field()
                    .is_some_and(|fi| fi.attrs.iter().any(is_non_builtin_attr))
            }),
        },
        Decl::Instance(inst) => inst
            .methods
            .iter()
            .any(|eq| equation_has_local_query(eq) || equation_has_non_builtin_branch_attr(eq)),
        Decl::Module(sub) => module_needs_rel_pipeline(sub),
        _ => false,
    }
}

#[crate::grows_stack]
fn term_mentions_rel_do(term: &Term) -> bool {
    match term {
        Term::Do { provider, stmts, .. } => {
            provider
                .as_ref()
                .is_some_and(|cp| matches!(last_seg(&con_path_string(cp)), "Query" | "QuerySequencing"))
                || stmts.iter().any(|s| match s {
                    DoStmt::Expr { term: t, .. } => {
                        let (h, _) = flatten_call(t);
                        is_named_call("guard", h)
                    }
                    DoStmt::Bind { term: t, .. } => {
                        let (h, _) = flatten_call(t);
                        is_named_call("by", h) || is_named_call("each", h) || term_mentions_rel_do(t)
                    }
                    _ => false,
                })
        }
        Term::App(f, args, _) => term_mentions_rel_do(f) || args.iter().any(term_mentions_rel_do),
        Term::Lam(_, b, _) => term_mentions_rel_do(b),
        Term::Let(ds, b, _) | Term::Letrec(ds, b, _) => {
            ds.iter().any(|d| match d {
                LocalDecl::Eq { body, .. }
                | LocalDecl::Bind { body, .. }
                | LocalDecl::Lazy { body, .. } => term_mentions_rel_do(body),
                LocalDecl::Sig { .. } => false,
            }) || term_mentions_rel_do(b)
        }
        _ => false,
    }
}

pub fn module_needs_rel_pipeline(m: &Module) -> bool {
    if is_stdlib_rel_mod(&m.name.text) {
        return false;
    }
    m.inner_attrs.iter().any(is_non_builtin_attr)
        || m.attrs.iter().any(is_non_builtin_attr)
        || m.imports.iter().any(|imp| {
            let p = imp.path.parts().join("/");
            matches!(
                p.as_str(),
                "data/table" | "data/query" | "meta/attr" | "meta/tables" | "mem/heap"
            )
        })
        || m.decls.iter().any(decl_needs_rel)
}

// ---------------------------------------------------------------------------
// Core relational metadata types
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Polarity {
    Pos,
    Neg,
    Unknown,
    Strict,
}

impl Polarity {
    fn compose(self, inner: Self) -> Self {
        use Polarity::*;
        match (self, inner) {
            (_, Unknown) => Unknown,
            (_, Strict) | (Strict, _) => Strict,
            (Unknown, _) => Unknown,
            (Pos, d) => d,
            (Neg, Pos) => Neg,
            (Neg, Neg) => Pos,
        }
    }
}

#[derive(Clone, Debug)]
struct RelEdge {
    formal: Option<usize>,
    from: String,
    to: String,
    pol: Polarity,
    span: Span,
    via: String,
}

#[derive(Clone, Debug)]
struct RelScc {
    nodes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum CsrKeyScalar {
    Str,
    Int,
    Nat,
    Bool,
    Char,
    Symbol,
    I64,
    U64,
    Enum(Vec<String>),
}

impl CsrKeyScalar {
    fn hash_helper(&self) -> &'static str {
        match self {
            CsrKeyScalar::Str => "csr-hash-string",
            CsrKeyScalar::Int => "csr-hash-int",
            CsrKeyScalar::Nat => "csr-hash-nat",
            CsrKeyScalar::Bool => "csr-hash-bool",
            CsrKeyScalar::Char => "csr-hash-char",
            CsrKeyScalar::Symbol => "csr-hash-symbol",
            CsrKeyScalar::I64 => "csr-hash-i64",
            CsrKeyScalar::U64 | CsrKeyScalar::Enum(_) => "csr-hash-u64",
        }
    }
}

#[derive(Clone, Debug)]
enum CsrIndexEntry {
    Single(String, CsrKeyScalar),
    Pair(String, String, CsrKeyScalar, CsrKeyScalar),
}

#[derive(Clone, Debug)]
enum DenseKeyShape {
    Unit,
    Bool,
    Enum(Vec<String>),
    Option(Box<DenseKeyShape>, usize),
    Pair(Box<DenseKeyShape>, Box<DenseKeyShape>, usize),
}

impl DenseKeyShape {
    fn cardinality(&self) -> usize {
        match self {
            DenseKeyShape::Unit => 1,
            DenseKeyShape::Bool => 2,
            DenseKeyShape::Enum(cs) => cs.len(),
            DenseKeyShape::Option(_, c) | DenseKeyShape::Pair(_, _, c) => *c,
        }
    }
}

#[derive(Clone, Debug)]
enum TableKind {
    Open,
    OpenKeyed(Term),
    OpenEquiv,
    EquivFromPairs(Term),
    Close(Term),
    CloseTotal(Term, Term),
    FromJson(String),
    FromList(Term),
    Attr(Vec<String>),
    AttrDefaults(Term, Vec<String>),
}

#[derive(Clone, Debug)]
struct TableDefInfo {
    mod_name: String,
    name: String,
    key: String,
    span: Span,
    sig: Option<Type>,
    orig_rhs: Term,
    is_open: bool,
    key_ty: Option<Type>,
    row_ty: Option<Type>,
    kind: TableKind,
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
struct TypedAttrDef {
    mod_name: String,
    name: String,
    key: String,
    span: Span,
    defaults: Option<Term>,
    targets: Vec<String>,
    payload_ty: Option<Type>,
}

#[derive(Clone, Debug)]
struct MetaInsertInfo {
    mod_name: String,
    span: Span,
    tbl_term: Term,
    tbl_key: Option<String>,
    rows_term: Term,
}

#[derive(Clone, Debug)]
enum QuerySummaryKind {
    Rel,
    Min,
    Max,
    Fold,
    FoldWiden(Term, Term),
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
struct QueryDefInfo {
    mod_name: String,
    name: String,
    key: String,
    span: Span,
    sig: Option<Type>,
    pats: Vec<Pat>,
    locals: Vec<LocalDecl>,
    body: Term,
    summary: QuerySummaryKind,
}

#[derive(Clone, Debug)]
struct IndexedTableSpec {
    tbl_key: String,
    is_total: bool,
    is_equiv: bool,
    dense_key: Option<DenseKeyShape>,
    equiv_scalar: Option<CsrKeyScalar>,
    cols: Vec<CsrIndexEntry>,
}

// ---------------------------------------------------------------------------
// Compile-time pure relational values (`RelVal`)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
enum RelVal {
    Unit,
    Bool(bool),
    Int(i128),
    Nat(u128),
    Char(char),
    Str(String),
    Sym(String),
    ModPath(String),
    SpanVal(u64, u64),
    Option(Option<Box<RelVal>>),
    List(Vec<RelVal>),
    ProvList(String, Vec<RelVal>),
    TotalTbl(Vec<RelVal>, Vec<RelVal>),
    Tuple(Vec<RelVal>),
    Con(String, Vec<RelVal>),
    Record {
        con: Option<String>,
        fields: Vec<(String, RelVal)>,
    },
    FieldGetter(String),
    Closure {
        pats: Vec<Pat>,
        body: Box<Term>,
        env: Vec<(String, RelVal)>,
        mod_name: String,
    },
    Builtin(String, Vec<RelVal>),
    DeclsAst(Vec<Decl>),
}

impl PartialEq for RelVal {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (RelVal::Unit, RelVal::Unit) => true,
            (RelVal::Bool(a), RelVal::Bool(b)) => a == b,
            (RelVal::Int(a), RelVal::Int(b)) => a == b,
            (RelVal::Nat(a), RelVal::Nat(b)) => a == b,
            (RelVal::Int(a), RelVal::Nat(b)) => *a >= 0 && (*a as u128) == *b,
            (RelVal::Nat(a), RelVal::Int(b)) => *b >= 0 && *a == (*b as u128),
            (RelVal::Char(a), RelVal::Char(b)) => a == b,
            (RelVal::Str(a), RelVal::Str(b)) => a == b,
            (RelVal::Sym(a), RelVal::Sym(b)) => a == b,
            (RelVal::ModPath(a), RelVal::ModPath(b)) => a == b,
            (RelVal::SpanVal(l1, c1), RelVal::SpanVal(l2, c2)) => l1 == l2 && c1 == c2,
            (RelVal::Option(a), RelVal::Option(b)) => a == b,
            (
                RelVal::List(a) | RelVal::ProvList(_, a) | RelVal::TotalTbl(_, a),
                RelVal::List(b) | RelVal::ProvList(_, b) | RelVal::TotalTbl(_, b),
            )
            | (RelVal::Tuple(a), RelVal::Tuple(b)) => a == b,
            (RelVal::Con(c1, a1), RelVal::Con(c2, a2)) => last_seg(c1) == last_seg(c2) && a1 == a2,
            (RelVal::Record { fields: f1, .. }, RelVal::Record { fields: f2, .. }) => {
                if f1.len() != f2.len() {
                    return false;
                }
                f1.iter()
                    .all(|(k, v1)| f2.iter().find(|(k2, _)| k2 == k).is_some_and(|(_, v2)| v1 == v2))
            }
            _ => false,
        }
    }
}

impl Eq for RelVal {}

impl std::hash::Hash for RelVal {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        match self {
            RelVal::Unit => 0u8.hash(state),
            RelVal::Bool(b) => {
                1u8.hash(state);
                b.hash(state);
            }
            RelVal::Int(n) => {
                2u8.hash(state);
                if *n >= 0 {
                    (0u8, *n as u128).hash(state);
                } else {
                    (1u8, *n).hash(state);
                }
            }
            RelVal::Nat(n) => {
                2u8.hash(state);
                (0u8, *n).hash(state);
            }
            RelVal::Char(c) => {
                3u8.hash(state);
                c.hash(state);
            }
            RelVal::Str(s) => {
                4u8.hash(state);
                s.hash(state);
            }
            RelVal::Sym(s) => {
                5u8.hash(state);
                s.hash(state);
            }
            RelVal::ModPath(p) => {
                6u8.hash(state);
                p.hash(state);
            }
            RelVal::SpanVal(l, c) => {
                7u8.hash(state);
                l.hash(state);
                c.hash(state);
            }
            RelVal::Option(opt) => {
                8u8.hash(state);
                opt.hash(state);
            }
            RelVal::List(xs) | RelVal::ProvList(_, xs) | RelVal::TotalTbl(_, xs) => {
                9u8.hash(state);
                xs.hash(state);
            }
            RelVal::Tuple(xs) => {
                10u8.hash(state);
                xs.hash(state);
            }
            RelVal::Con(c, args) => {
                11u8.hash(state);
                last_seg(c).hash(state);
                args.hash(state);
            }
            RelVal::Record { fields, .. } => {
                12u8.hash(state);
                canonical_fields(fields).hash(state);
            }
            RelVal::FieldGetter(f) => {
                13u8.hash(state);
                f.hash(state);
            }
            _ => 14u8.hash(state),
        }
    }
}

fn canonical_fields(fields: &[(String, RelVal)]) -> Vec<(&str, &RelVal)> {
    let mut sorted: Vec<_> = fields.iter().map(|(k, v)| (k.as_str(), v)).collect();
    sorted.sort_by_key(|(k, _)| *k);
    sorted
}

fn cmp_rel_val(a: &RelVal, b: &RelVal) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    match (a, b) {
        (RelVal::Int(x), RelVal::Int(y)) => x.cmp(y),
        (RelVal::Nat(x), RelVal::Nat(y)) => x.cmp(y),
        (RelVal::Int(x), RelVal::Nat(y)) => (*x).cmp(&(*y as i128)),
        (RelVal::Nat(x), RelVal::Int(y)) => (*x as i128).cmp(y),
        (RelVal::Str(x), RelVal::Str(y)) | (RelVal::Sym(x), RelVal::Sym(y)) => x.cmp(y),
        (RelVal::Bool(x), RelVal::Bool(y)) => x.cmp(y),
        (RelVal::Char(x), RelVal::Char(y)) => x.cmp(y),
        (
            RelVal::List(xs) | RelVal::ProvList(_, xs) | RelVal::TotalTbl(_, xs),
            RelVal::List(ys) | RelVal::ProvList(_, ys) | RelVal::TotalTbl(_, ys),
        )
        | (RelVal::Tuple(xs), RelVal::Tuple(ys)) => {
            for (x, y) in xs.iter().zip(ys.iter()) {
                let c = cmp_rel_val(x, y);
                if c != Ordering::Equal {
                    return c;
                }
            }
            xs.len().cmp(&ys.len())
        }
        (RelVal::Record { fields: xs, .. }, RelVal::Record { fields: ys, .. }) => {
            for ((kx, x), (ky, y)) in canonical_fields(xs).into_iter().zip(canonical_fields(ys)) {
                let order = kx.cmp(ky).then_with(|| cmp_rel_val(x, y));
                if order != Ordering::Equal {
                    return order;
                }
            }
            xs.len().cmp(&ys.len())
        }
        _ => render_rel_val(a).cmp(&render_rel_val(b)),
    }
}

fn render_rel_val(v: &RelVal) -> String {
    match v {
        RelVal::Unit => "()".into(),
        RelVal::Bool(true) => "True".into(),
        RelVal::Bool(false) => "False".into(),
        RelVal::Int(n) => n.to_string(),
        RelVal::Nat(n) => n.to_string(),
        RelVal::Char(c) => format!("{c:?}"),
        RelVal::Str(s) => format!("{s:?}"),
        RelVal::Sym(s) => format!("'{s}"),
        RelVal::ModPath(p) => format!("ModulePath({p:?})"),
        RelVal::SpanVal(l, c) => format!("Span({l}, {c})"),
        RelVal::Option(None) => "None".into(),
        RelVal::Option(Some(x)) => format!("Some({})", render_rel_val(x)),
        RelVal::List(xs) | RelVal::ProvList(_, xs) | RelVal::TotalTbl(_, xs) => format!(
            "[{}]",
            xs.iter().map(render_rel_val).collect::<Vec<_>>().join(", ")
        ),
        RelVal::Tuple(xs) => format!(
            "({})",
            xs.iter().map(render_rel_val).collect::<Vec<_>>().join(", ")
        ),
        RelVal::Con(c, args) => {
            if args.is_empty() {
                c.clone()
            } else {
                format!(
                    "{c} {}",
                    args.iter().map(render_rel_val).collect::<Vec<_>>().join(" ")
                )
            }
        }
        RelVal::Record { con, fields } => {
            let prefix = con.as_deref().unwrap_or("");
            let fs = fields
                .iter()
                .map(|(k, fv)| format!("{k} = {}", render_rel_val(fv)))
                .collect::<Vec<_>>()
                .join(", ");
            if prefix.is_empty() {
                format!("{{ {fs} }}")
            } else {
                format!("{prefix} {{ {fs} }}")
            }
        }
        _ => "<fn>".into(),
    }
}

fn push_unique_val(vec: &mut Vec<RelVal>, v: RelVal) -> bool {
    if vec.iter().any(|x| x == &v) {
        false
    } else {
        vec.push(v);
        true
    }
}

// ---------------------------------------------------------------------------
// 1. Polarity-aware dependency extraction & Tarjan SCC stratification
// ---------------------------------------------------------------------------

struct HelperBodies<'a> {
    definitions: &'a HashMap<String, Vec<Equation>>,
    scopes: &'a HashMap<String, ValueScope>,
    resolve: &'a dyn Fn(&str, &str) -> Option<String>,
}

type Summaries = BTreeMap<(String, usize), Vec<RelEdge>>;

#[derive(Clone)]
struct EdgeScope<'a> {
    bindings: &'a ValueScope,
    node: &'a dyn Fn(&str) -> Option<String>,
    locals: Vec<Name>,
    helpers: Option<&'a HelperBodies<'a>>,
    summaries: Option<&'a RefCell<Summaries>>,
    arguments: HashMap<String, Vec<RelEdge>>,
}

impl<'a> EdgeScope<'a> {
    fn new(bindings: &'a ValueScope, node: &'a dyn Fn(&str) -> Option<String>) -> Self {
        Self {
            bindings, node, locals: Vec::new(), helpers: None,
            summaries: None, arguments: HashMap::new(),
        }
    }

    fn with_helpers(mut self, helpers: &'a HelperBodies<'a>) -> Self {
        self.helpers = Some(helpers);
        self
    }

    fn bind(&mut self, pat: &Pat) {
        let start = self.locals.len();
        crate::ast::pat_names(pat, &mut self.locals);
        for name in &self.locals[start..] {
            self.arguments.remove(&name.text);
        }
    }

    fn with_params(&self, pats: &[Pat]) -> Self {
        let mut inner = self.clone();
        for pat in pats {
            inner.bind(pat);
        }
        inner
    }

    fn is_local(&self, raw: &str) -> bool {
        self.arguments.contains_key(raw) || self.locals.iter().rev().any(|name| name.text == raw)
    }

    fn referenced_node(&self, raw: &str) -> Option<String> {
        if self.is_local(raw) { None } else { (self.node)(raw) }
    }

    fn barrier(&self, raw: &str, arity: usize) -> Option<&str> {
        if self.is_local(raw) {
            return None;
        }
        let key = self.bindings.get(raw)?;
        if key == "data/table/member" && arity == 2 {
            return Some("member");
        }
        let member = key.strip_prefix("data/query/")?;
        match (member, arity) {
            ("none?" | "count" | "to-list" | "to-set" | "one", 1)
            | ("group-by" | "sort-by", 2) => Some(member),
            _ => None,
        }
    }
}

/// Strict bindings see earlier definitions. Memo bodies and recursive
/// groups see the entire group. Only the continuation inherits the new names.
fn extract_local_edges(
    owner: &str,
    scope: &mut EdgeScope<'_>,
    pol: Polarity,
    via: &str,
    decls: &[LocalDecl],
    recursive: bool,
    out: &mut Vec<RelEdge>,
) {
    let mut all = scope.clone();
    for decl in decls {
        match decl {
            LocalDecl::Eq { name, .. } => all.locals.push(name.clone()),
            LocalDecl::Bind { pat, .. } => all.bind(pat),
            LocalDecl::Lazy { pat, .. } => {
                all.bind(pat);
                scope.bind(pat);
            }
            LocalDecl::Sig { .. } => {}
        }
    }
    for decl in decls {
        let visible = if recursive { &all } else { &*scope };
        let mut reads = Vec::new();
        let mut names = Vec::new();
        match decl {
            LocalDecl::Eq { name, pats, body, .. } => {
                extract_rel_edges(owner, &visible.with_params(pats), Polarity::Pos, &name.text, body, &mut reads);
                names.push(name.clone());
            }
            LocalDecl::Bind { pat, body, .. } | LocalDecl::Lazy { pat, body, .. } => {
                let env = if matches!(decl, LocalDecl::Lazy { .. }) { &all } else { visible };
                crate::ast::pat_names(pat, &mut names);
                extract_rel_edges(owner, env, Polarity::Pos, via, body, &mut reads);
            }
            LocalDecl::Sig { .. } => continue,
        }
        // A strict initializer must still run when no use reaches the result.
        out.extend(reads.iter().map(|edge| edge.used_as(pol.compose(Polarity::Strict), via)));
        for name in names {
            scope.arguments.insert(name.text.clone(), reads.clone());
            scope.locals.push(name);
        }
    }
}

fn extract_query_edges(q: &QueryDefInfo, scope: &EdgeScope<'_>, out: &mut Vec<RelEdge>) {
    let mut inner = scope.with_params(&q.pats);
    if !q.locals.is_empty() {
        extract_local_edges(&q.key, &mut inner, Polarity::Pos, "query", &q.locals, false, out);
    }
    extract_rel_edges(&q.key, &inner, Polarity::Pos, "query", &q.body, out);
}

impl RelEdge {
    fn used_as(&self, pol: Polarity, via: &str) -> Self {
        Self {
            pol: pol.compose(self.pol),
            via: format!("{via} -> {}", self.via),
            ..self.clone()
        }
    }
}

// A call made while scanning a body registers its callee and reads the
// current approximation. Never recursively solve a nested group. Only a
// new definition or a new (formal or capture, direction) pair needs a pass.
fn helper_summary(
    helpers: &HelperBodies<'_>,
    root: (String, usize),
) -> Vec<RelEdge> {
    let summaries = RefCell::new(BTreeMap::from([(root.clone(), Vec::<RelEdge>::new())]));
    loop {
        let keys: Vec<_> = summaries.borrow().keys().cloned().collect();
        let mut changed = false;
        for (key, arity) in &keys {
            let Some((home, _)) = key.rsplit_once('/') else { continue };
            let Some(bindings) = helpers.scopes.get(home) else { continue };
            let resolve = |name: &str| (helpers.resolve)(home, name);
            let mut found = Vec::new();
            for eq in helpers.definitions[key].iter().filter(|eq| eq.pats.len() == *arity) {
                let mut inner = EdgeScope::new(bindings, &resolve).with_helpers(helpers);
                inner.summaries = Some(&summaries);
                for (pos, pat) in eq.pats.iter().enumerate() {
                    let mut names = Vec::new();
                    crate::ast::pat_names(pat, &mut names);
                    for name in names {
                        inner.arguments.insert(name.text.clone(), vec![RelEdge {
                            formal: Some(pos), from: key.clone(), to: String::new(),
                            pol: Polarity::Pos, via: name.text, span: pat.span(),
                        }]);
                    }
                }
                extract_local_edges(key, &mut inner, Polarity::Pos, key, &eq.locals, false, &mut found);
                if let Some(guard) = &eq.guard {
                    extract_rel_edges(key, &inner, Polarity::Pos, key, guard, &mut found);
                }
                extract_rel_edges(key, &inner, Polarity::Pos, key, &eq.body, &mut found);
            }
            let mut all = summaries.borrow_mut();
            let known = all.entry((key.clone(), *arity)).or_default();
            for e in found {
                if !known.iter().any(|k| k.formal == e.formal && k.to == e.to && k.pol == e.pol) {
                    known.push(e);
                    changed = true;
                }
            }
        }
        if !changed && keys.len() == summaries.borrow().len() {
            return summaries.into_inner().remove(&root).unwrap_or_default();
        }
    }
}

fn helper_edges(
    owner: &str,
    scope: &EdgeScope<'_>,
    raw: &str,
    args: &[&Term],
    pol: Polarity,
    via: &str,
    out: &mut Vec<RelEdge>,
) -> Option<()> {
    let helpers = scope.helpers?;
    if scope.is_local(raw) || scope.referenced_node(raw).is_some() {
        return None;
    }
    let key = scope.bindings.get(raw)?;
    let eqs = helpers.definitions.get(key)?;
    let (home, _) = key.rsplit_once('/')?;
    helpers.scopes.get(home)?;
    if !eqs.iter().any(|eq| eq.pats.len() == args.len()) {
        return None;
    }
    let mut operands = Vec::new();
    for arg in args {
        let mut reads = Vec::new();
        extract_rel_edges(owner, scope, Polarity::Pos, raw, arg, &mut reads);
        out.extend(reads.iter().map(|e| e.used_as(Polarity::Strict, via)));
        operands.push(reads);
    }
    let call = (key.clone(), args.len());
    let summary = match scope.summaries {
        Some(all) => all.borrow_mut().entry(call).or_default().clone(),
        None => helper_summary(helpers, call),
    };
    for edge in summary {
        let mut use_site = edge.used_as(pol, via);
        use_site.from = owner.to_owned();
        if let Some(pos) = edge.formal {
            out.extend(operands[pos].iter().map(|e| e.used_as(use_site.pol, &use_site.via)));
        } else {
            out.push(use_site);
        }
    }
    Some(())
}

fn bottom(scope: &EdgeScope<'_>, term: &Term) -> bool {
    match term {
        Term::List(xs, _) => xs.is_empty(),
        Term::Con(path) => matches!(con_path_string(path).as_str(), "False" | "Nil"),
        Term::Var(vp) => {
            let raw = var_path_string(vp);
            !scope.is_local(&raw) && scope.bindings.get(&raw).is_some_and(|k| k == "data/query/empty")
        }
        _ => false,
    }
}

#[crate::grows_stack]
fn extract_rel_edges(
    owner_key: &str,
    scope: &EdgeScope<'_>,
    pol: Polarity,
    via: &str,
    term: &Term,
    out: &mut Vec<RelEdge>,
) {
    let (head, args) = flatten_call(term);
    if let Some(hname) = head_var_name(head) {
        if helper_edges(owner_key, scope, &hname, &args, pol, via, out).is_some() {
            return;
        }
        let not = !scope.is_local(&hname)
            && scope.bindings.get(&hname).map_or(hname == "not", |key| key == "data/bool/not");
        let op = scope.bindings.get(&hname).map(String::as_str);
        let observation = match (op, args.len()) {
            _ if not && args.len() == 1 => Some((Polarity::Neg, "not")),
            (Some("data/query/none?"), 1) if !scope.is_local(&hname) => Some((Polarity::Neg, "none?")),
            (Some("data/query/any?"), 1) if !scope.is_local(&hname) => Some((Polarity::Pos, "any?")),
            _ if matches!(hname.as_str(), "==" | "/=" | "<" | ">" | "<=" | ">=") =>
                Some((Polarity::Unknown, "scalar operation")),
            _ => scope.barrier(&hname, args.len()).map(|name| (Polarity::Unknown, name)),
        };
        if let Some((dir, name)) = observation {
            for a in args {
                extract_rel_edges(owner_key, scope, pol.compose(dir), &format!("{via} -> {name}"), a, out);
            }
            return;
        }
    }
    match term {
        Term::Var(vp) => {
            let raw = var_path_string(vp);
            if let Some(reads) = scope.arguments.get(&raw) {
                out.extend(reads.iter().map(|edge| edge.used_as(pol, &format!("{via} -> {raw}"))));
                return;
            }
            if let Some(dep) = scope.referenced_node(&raw) {
                out.push(RelEdge {
                    formal: None,
                    from: owner_key.to_string(),
                    to: dep,
                    pol,
                    span: vp.span(),
                    via: via.to_string(),
                });
            }
        }
        Term::Con(cp) => {
            let raw = con_path_string(cp);
            if let Some(dep) = scope.referenced_node(&raw) {
                out.push(RelEdge {
                    formal: None,
                    from: owner_key.to_string(),
                    to: dep,
                    pol,
                    span: cp.span(),
                    via: via.to_string(),
                });
            }
        }
        Term::App(f, a, _) => {
            extract_rel_edges(owner_key, scope, pol, via, f, out);
            for x in a {
                extract_rel_edges(owner_key, scope, pol, via, x, out);
            }
        }
        Term::Lam(pats, b, _) => {
            extract_rel_edges(owner_key, &scope.with_params(pats), pol, via, b, out);
        }
        Term::Ann(b, _, _)
        | Term::Neg(b, _)
        | Term::Proj(b, _, _)
        | Term::TypeApp(b, _, _)
        | Term::CpsWrap(b, _) => {
            extract_rel_edges(owner_key, scope, pol, via, b, out);
        }
        Term::Let(ds, b, _) | Term::Letrec(ds, b, _) => {
            let mut inner = scope.clone();
            let recursive = matches!(term, Term::Letrec(..));
            extract_local_edges(owner_key, &mut inner, pol, via, ds, recursive, out);
            extract_rel_edges(owner_key, &inner, pol, via, b, out);
        }
        Term::If { cond, then, els, .. } => {
            let (dir, arm) = if bottom(scope, els) {
                (Polarity::Pos, "then")
            } else if bottom(scope, then) {
                (Polarity::Neg, "else")
            } else {
                (Polarity::Unknown, "both branches may contribute")
            };
            extract_rel_edges(owner_key, scope, pol.compose(dir), &format!("{via} -> {arm}"), cond, out);
            extract_rel_edges(owner_key, scope, pol, via, then, out);
            extract_rel_edges(owner_key, scope, pol, via, els, out);
        }
        Term::Case(scrut, alts, _) => {
            extract_rel_edges(owner_key, scope, pol.compose(Polarity::Unknown), &format!("{via} -> case selection"), scrut, out);
            for alt in alts {
                if let Some(arm) = alt.as_arm() {
                    let mut inner = scope.clone();
                    inner.bind(&arm.pat);
                    if let Some(g) = &arm.guard {
                        extract_rel_edges(owner_key, &inner, pol, via, g, out);
                    }
                    extract_rel_edges(owner_key, &inner, pol, via, &arm.body, out);
                }
            }
        }
        Term::Tuple(xs, _) | Term::List(xs, _) => {
            for x in xs {
                extract_rel_edges(owner_key, scope, pol, via, x, out);
            }
        }
        Term::Record { spread, fields, .. } => {
            if let Some(sp) = spread {
                extract_rel_edges(owner_key, scope, pol, via, sp, out);
            }
            for fi in fields {
                if let RecordFieldInit::Field { value: Some(v), .. } = fi {
                    extract_rel_edges(owner_key, scope, pol, via, v, out);
                }
            }
        }
        Term::Do { stmts, .. } => {
            let mut inner = scope.clone();
            for statement in stmts {
                match statement {
                    DoStmt::Bind { pat, term, .. } | DoStmt::Using { pat, term, .. } => {
                        extract_rel_edges(owner_key, &inner, pol, via, term, out);
                        if let DoStmt::Using { close: Some(close), .. } = statement {
                            extract_rel_edges(owner_key, &inner, pol, via, close, out);
                        }
                        inner.bind(pat);
                    }
                    DoStmt::Let { decls, .. } => {
                        extract_local_edges(owner_key, &mut inner, pol, via, decls, false, out);
                    }
                    DoStmt::Expr { term, .. } | DoStmt::Splice { body: term, .. } => {
                        extract_rel_edges(owner_key, &inner, pol, via, term, out);
                    }
                }
            }
        }
        _ => {}
    }
}

/// Tarjan's strongly connected components algorithm in bottom-up dependency order
/// (dependencies precede dependents).
fn stratify_graph(nodes: &[String], edges: &[RelEdge]) -> Vec<RelScc> {
    let mut all_nodes: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for n in nodes {
        if seen.insert(n.clone()) {
            all_nodes.push(n.clone());
        }
    }
    for e in edges {
        if seen.insert(e.from.clone()) {
            all_nodes.push(e.from.clone());
        }
        if seen.insert(e.to.clone()) {
            all_nodes.push(e.to.clone());
        }
    }

    struct Tarjan<'a> {
        edges: &'a [RelEdge],
        next_idx: usize,
        indices: HashMap<String, usize>,
        lowlink: HashMap<String, usize>,
        on_stack: HashSet<String>,
        stack: Vec<String>,
        sccs: Vec<RelScc>,
    }

    impl<'a> Tarjan<'a> {
        fn strongconnect(&mut self, v: &str) {
            let idx = self.next_idx;
            self.next_idx += 1;
            self.indices.insert(v.to_string(), idx);
            self.lowlink.insert(v.to_string(), idx);
            self.stack.push(v.to_string());
            self.on_stack.insert(v.to_string());

            let deps: Vec<String> = self
                .edges
                .iter()
                .filter(|e| e.from == v)
                .map(|e| e.to.clone())
                .collect();
            for w in deps {
                if !self.indices.contains_key(&w) {
                    self.strongconnect(&w);
                    let lw = self.lowlink[&w];
                    let lv = self.lowlink[v];
                    if lw < lv {
                        self.lowlink.insert(v.to_string(), lw);
                    }
                } else if self.on_stack.contains(&w) {
                    let iw = self.indices[&w];
                    let lv = self.lowlink[v];
                    if iw < lv {
                        self.lowlink.insert(v.to_string(), iw);
                    }
                }
            }

            if self.lowlink[v] == self.indices[v] {
                let mut comp = Vec::new();
                while let Some(top) = self.stack.pop() {
                    self.on_stack.remove(&top);
                    let done = top == v;
                    comp.push(top);
                    if done {
                        break;
                    }
                }
                self.sccs.push(RelScc { nodes: comp });
            }
        }
    }

    let mut st = Tarjan {
        edges,
        next_idx: 0,
        indices: HashMap::new(),
        lowlink: HashMap::new(),
        on_stack: HashSet::new(),
        stack: Vec::new(),
        sccs: Vec::new(),
    };
    for n in &all_nodes {
        if !st.indices.contains_key(n) {
            st.strongconnect(n);
        }
    }
    st.sccs
}

fn check_stratification(code: &str, sccs: &[RelScc], edges: &[RelEdge]) -> Result<()> {
    for scc in sccs {
        let set: HashSet<&str> = scc.nodes.iter().map(String::as_str).collect();
        for e in edges {
            if matches!(e.pol, Polarity::Neg | Polarity::Unknown) && set.contains(e.from.as_str()) && set.contains(e.to.as_str())
            {
                let cycle_names = scc
                    .nodes
                    .iter()
                    .map(|s| last_seg(s))
                    .collect::<Vec<_>>()
                    .join(" -> ");
                return Err(Error::at(
                    e.span,
                    format!(
                        "{code}: unstratified negation or aggregation (`{}`) inside recursive cycle ({cycle_names})",
                        e.via
                    ),
                ));
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// 2. Table & Zero-Keyword Attribute Discovery
// ---------------------------------------------------------------------------

fn flatten_type_app(ty: &Type) -> (&Type, Vec<&Type>) {
    match ty {
        Type::App(f, a, _) => {
            let (h, mut args) = flatten_type_app(f);
            args.push(a);
            (h, args)
        }
        other => (other, Vec::new()),
    }
}

/// Extract `(is_open, key_ty_opt, row_ty)` from `Table Open a`, `Table Equiv a`,
/// `Table Closed a`, or `TotalTable k a`.
fn parse_table_sig(sig: Option<&Type>) -> Option<(bool, Option<Type>, Type)> {
    let ty = sig?;
    let (head, args) = flatten_type_app(ty);
    if let Type::Con(cp, _) = head {
        let cp_str = con_path_string(cp);
        let hname = last_seg(&cp_str);
        if hname == "Table" && args.len() == 2 {
            if let Type::Con(mcp, _) = args[0] {
                let mcp_str = con_path_string(mcp);
                let mode = last_seg(&mcp_str);
                if mode == "Open" || mode == "Closed" || mode == "Equiv" {
                    return Some((mode == "Open" || mode == "Equiv", None, args[1].clone()));
                }
            }
        } else if hname == "TotalTable" && args.len() == 2 {
            return Some((false, Some(args[0].clone()), args[1].clone()));
        }
    }
    None
}

fn extract_target_strs(term: &Term) -> Vec<String> {
    match term {
        Term::List(items, _) => items
            .iter()
            .filter_map(|it| match it {
                Term::Con(cp) => Some(last_seg(&con_path_string(cp)).to_string()),
                Term::Var(vp) => Some(last_seg(&var_path_string(vp)).to_string()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

// Resolve the small set of table builders once per module. Only this stage
// sees import spellings. Discovery consumes a builder identity and arguments.
#[derive(Clone, Copy)]
enum TableBuilder {
    Open,
    OpenKeyed,
    OpenEquiv,
    EquivFromPairs,
    Close,
    CloseTotal,
    FromJson,
    FromList,
    Attr,
    AttrDefaults,
}

fn table_builders(m: &Module) -> HashMap<String, TableBuilder> {
    use TableBuilder::*;
    let mut scope = HashMap::new();
    for imp in &m.imports {
        let path = imp.path.parts().join("/");
        let exports: &[(&str, TableBuilder)] = match path.as_str() {
            "data/table" => &[
                ("open", Open),
                ("open-keyed", OpenKeyed),
                ("open-equiv", OpenEquiv),
                ("equiv-from-pairs", EquivFromPairs),
                ("close", Close),
                ("close-total", CloseTotal),
                ("from-json", FromJson),
                ("from-list", FromList),
            ],
            "meta/attr" => &[("attr", Attr), ("attr-defaults", AttrDefaults)],
            _ => continue,
        };
        let qualifier = imp
            .alias
            .as_ref()
            .map_or_else(|| last_seg(&path), |a| a.text.as_str());
        for &(name, builder) in exports {
            if imp.hidden.iter().any(|n| n.text == name) {
                continue;
            }
            let member = imp.members.iter().find(|mem| mem.name.text == name);
            if !imp.members.is_empty() && member.is_none() {
                continue;
            }
            let visible = member
                .and_then(|mem| mem.as_name.as_ref())
                .map_or(name, |n| n.text.as_str());
            scope.insert(format!("{qualifier}/{visible}"), builder);
            scope.insert(format!("{path}/{visible}"), builder);
            if imp.alias.is_none() || !imp.members.is_empty() {
                scope.insert(visible.to_owned(), builder);
            }
        }
    }
    for mut decl in &m.decls {
        while let Decl::Attributed { inner, .. } = decl {
            decl = inner;
        }
        if let Decl::Equation { eq, .. } = decl {
            scope.remove(&eq.name.text);
        }
    }
    scope
}

fn extract_attached_payload_ty(row_ty: Option<&Type>) -> Option<Type> {
    let ty = row_ty?;
    let (head, args) = flatten_type_app(ty);
    if let Type::Con(cp, _) = head {
        let cp_str = con_path_string(cp);
        if last_seg(&cp_str) == "Attached" && args.len() == 1 {
            return Some(args[0].clone());
        }
    }
    None
}

fn canonical_mem_heap_targets(name: &str) -> Option<Vec<String>> {
    match name {
        "no-alloc" => Some(vec!["OnFunction".into(), "OnModule".into()]),
        "in-place" => Some(vec!["OnFunction".into()]),
        "allow-alloc" => Some(vec!["OnFunction".into(), "OnBranch".into()]),
        "global-heap" => Some(vec!["OnFunction".into()]),
        "heap-promote" => Some(vec!["OnFunction".into(), "OnModule".into()]),
        _ => None,
    }
}

fn canonical_mem_heap_attr_kind(tkey: &str) -> Option<ResolvedHeapAttr> {
    match tkey {
        "mem/heap/no-alloc" => Some(ResolvedHeapAttr::NoAlloc),
        "mem/heap/in-place" => Some(ResolvedHeapAttr::InPlace),
        "mem/heap/allow-alloc" => Some(ResolvedHeapAttr::AllowAlloc),
        "mem/heap/global-heap" => Some(ResolvedHeapAttr::GlobalHeap),
        "mem/heap/heap-promote" => Some(ResolvedHeapAttr::HeapPromoteInvalid),
        _ => None,
    }
}

fn parse_typed_attr_assertion_targets(iface: &crate::interface::Iface, name: &str) -> Option<Vec<String>> {
    for af in &iface.assertions {
        if af.name != name {
            continue;
        }
        for fact in &af.facts {
            if let Some(rest) = fact.strip_prefix("typed-attr:") {
                let (_, csv) = rest.split_once(':').unwrap_or(("", rest));
                let tgts: Vec<String> = csv
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToOwned::to_owned)
                    .collect();
                return Some(tgts);
            }
        }
    }
    None
}

fn parse_iface_attached_attr(
    ve: &crate::interface::ValueExport,
) -> Option<(Type, Type)> {
    let scheme = ve.scheme.trim();
    if scheme.starts_with("forall") || !scheme.contains("Attached") || !scheme.contains("Table") {
        return None;
    }
    // When resolved nominals are available, verify canonical identities so
    // user-defined `Table` / `Attached` types in a `.cpk` never collide.
    if let Some(res) = &ve.resolved {
        let has_table = res.nominals.iter().any(|n| {
            matches!(n.identity.as_str(), "prim/rel.Table" | "data/table.Table")
        });
        let has_closed = res.nominals.iter().any(|n| {
            matches!(n.identity.as_str(), "prim/rel.Closed" | "data/table.Closed")
        });
        let has_attached = res.nominals.iter().any(|n| n.identity == "meta/attr.Attached");
        if !(has_table && has_closed && has_attached) {
            return None;
        }
    }
    let normalized = scheme.replace('.', "/");
    let src = format!("__iface_sig: {normalized}\n");
    let decls = parse_generated_decls(&src, &FixityTable::default()).ok()?;
    let ty = decls.into_iter().find_map(|d| match d {
        Decl::ValueSig { ty, .. } => Some(ty),
        _ => None,
    })?;
    let (is_open, _, row_ty) = parse_table_sig(Some(&ty))?;
    if is_open {
        return None;
    }
    let payload_ty = extract_attached_payload_ty(Some(&row_ty))?;
    Some((row_ty, payload_ty))
}

fn discover_iface_typed_attrs(
    scx: &StagingCx,
    existing_keys: &HashSet<String>,
    tables: &mut Vec<TableDefInfo>,
    attrs: &mut Vec<TypedAttrDef>,
    imported_attr_keys: &mut HashSet<String>,
) {
    let sp = Span::new(1, 1);
    for (mod_name, iface) in &scx.imported {
        if is_stdlib_rel_mod(mod_name) {
            continue;
        }
        for ve in &iface.exports.values {
            let key = format!("{mod_name}/{}", ve.name);
            if existing_keys.contains(&key) {
                continue;
            }
            let Some((row_ty, payload_ty)) = parse_iface_attached_attr(ve) else {
                continue;
            };
            let targets = parse_typed_attr_assertion_targets(iface, &ve.name)
                .or_else(|| {
                    if mod_name == "mem/heap" {
                        canonical_mem_heap_targets(&ve.name)
                    } else {
                        None
                    }
                })
                .unwrap_or_default();
            imported_attr_keys.insert(key.clone());
            attrs.push(TypedAttrDef {
                mod_name: mod_name.clone(),
                name: ve.name.clone(),
                key: key.clone(),
                span: sp,
                defaults: None,
                targets: targets.clone(),
                payload_ty: Some(payload_ty),
            });
            tables.push(TableDefInfo {
                mod_name: mod_name.clone(),
                name: ve.name.clone(),
                key,
                span: sp,
                sig: None,
                orig_rhs: Term::Unit(sp),
                is_open: false,
                key_ty: None,
                row_ty: Some(row_ty),
                kind: TableKind::Attr(targets),
            });
        }
    }
}

fn classify_table_rhs(
    builders: &HashMap<String, TableBuilder>,
    rhs: &Term,
) -> Option<(bool, TableKind)> {
    use TableBuilder::*;
    let (head, args) = flatten_call(rhs);
    let name = head_var_name(head)?.replace('.', "/");
    match (*builders.get(&name)?, args.as_slice()) {
        (Open, []) => Some((true, TableKind::Open)),
        (OpenKeyed, [key]) => Some((true, TableKind::OpenKeyed((*key).clone()))),
        (OpenEquiv, []) => Some((true, TableKind::OpenEquiv)),
        (EquivFromPairs, [pairs]) => Some((false, TableKind::EquivFromPairs((*pairs).clone()))),
        (Close, [src]) => Some((false, TableKind::Close((*src).clone()))),
        (CloseTotal, [proj, src]) => Some((
            false,
            TableKind::CloseTotal((*proj).clone(), (*src).clone()),
        )),
        (FromJson, [Term::Str(path, _)]) => Some((false, TableKind::FromJson(path.clone()))),
        (FromList, [rows]) => Some((false, TableKind::FromList((*rows).clone()))),
        (Attr, [targets]) => Some((false, TableKind::Attr(extract_target_strs(targets)))),
        (AttrDefaults, [def, targets]) => Some((
            false,
            TableKind::AttrDefaults((*def).clone(), extract_target_strs(targets)),
        )),
        _ => None,
    }
}

fn collect_mod_sigs(decls: &[Decl], out: &mut HashMap<String, Type>) {
    for d in decls {
        match d {
            Decl::ValueSig { name, ty, .. } => {
                out.insert(name.text.clone(), ty.clone());
            }
            Decl::Attributed { inner, .. } => collect_mod_sigs(std::slice::from_ref(inner), out),
            _ => {}
        }
    }
}

fn discover_mod_tables(
    mname: &str,
    builders: &HashMap<String, TableBuilder>,
    sigs: &HashMap<String, Type>,
    decls: &[Decl],
    tables: &mut Vec<TableDefInfo>,
    attrs: &mut Vec<TypedAttrDef>,
) {
    for d in decls {
        match d {
            Decl::Equation { eq, .. } if eq.pats.is_empty() && eq.guard.is_none() => {
                let sig = sigs.get(&eq.name.text);
                if let Some((is_open, kind)) = classify_table_rhs(builders, &eq.body) {
                    let parsed_sig = parse_table_sig(sig);
                    let key_ty = parsed_sig.as_ref().and_then(|(_, kt, _)| kt.clone());
                    let row_ty = parsed_sig.map(|(_, _, rty)| rty);
                    let payload_ty = extract_attached_payload_ty(row_ty.as_ref());
                    let key = format!("{mname}/{}", eq.name.text);
                    match &kind {
                        TableKind::Attr(tgts) => {
                            attrs.push(TypedAttrDef {
                                mod_name: mname.to_string(),
                                name: eq.name.text.clone(),
                                key: key.clone(),
                                span: eq.span,
                                defaults: None,
                                targets: tgts.clone(),
                                payload_ty,
                            });
                        }
                        TableKind::AttrDefaults(def_e, tgts) => {
                            attrs.push(TypedAttrDef {
                                mod_name: mname.to_string(),
                                name: eq.name.text.clone(),
                                key: key.clone(),
                                span: eq.span,
                                defaults: Some(def_e.clone()),
                                targets: tgts.clone(),
                                payload_ty,
                            });
                        }
                        _ => {}
                    }
                    tables.push(TableDefInfo {
                        mod_name: mname.to_string(),
                        name: eq.name.text.clone(),
                        key,
                        span: eq.span,
                        sig: sig.cloned(),
                        orig_rhs: eq.body.clone(),
                        is_open,
                        key_ty,
                        row_ty,
                        kind,
                    });
                }
            }
            Decl::Attributed { inner, .. } => {
                discover_mod_tables(mname, builders, sigs, std::slice::from_ref(inner), tables, attrs);
            }
            _ => {}
        }
    }
}

fn canon_meta_table(export_name: &str) -> String {
    format!("meta/tables/{export_name}")
}

type ValueScope = HashMap<String, String>;

/// Build a module's spelling-to-definition map before evaluating anything.
/// The seed runs this pass before the checker has installed module surfaces.
/// Only direct source imports and the intrinsic reflection tables participate.
fn value_scope(m: &Module, members: &HashMap<&str, Vec<&str>>) -> ValueScope {
    let mut scope = ValueScope::new();
    for ex in META_TABLES_EXPORTS {
        scope.insert(canon_meta_table(ex), canon_meta_table(ex));
        scope.insert(format!("tables/{ex}"), canon_meta_table(ex));
    }
    for imp in &m.imports {
        let path = imp.path.parts().join("/");
        let names = if path == "meta/tables" {
            META_TABLES_EXPORTS
        } else if let Some(names) = members.get(path.as_str()) {
            names.as_slice()
        } else {
            continue;
        };
        let qualifier = imp.alias.as_ref().map_or_else(|| last_seg(&path), |a| &a.text);
        for &name in names {
            if imp.hidden.iter().any(|h| h.text == name) {
                continue;
            }
            let local = if imp.members.is_empty() {
                name
            } else if let Some(item) = imp.members.iter().find(|i| i.name.text == name) {
                item.as_name.as_ref().map_or(name, |a| a.text.as_str())
            } else {
                continue;
            };
            let key = format!("{path}/{name}");
            scope.insert(format!("{qualifier}/{local}"), key.clone());
            scope.insert(format!("{path}/{local}"), key.clone());
            if imp.alias.is_none() || !imp.members.is_empty() {
                scope.insert(local.to_owned(), key);
            }
        }
    }
    // Local declarations have precedence over imported names.
    if let Some(names) = members.get(m.name.text.as_str()) {
        for &name in names {
            let key = format!("{}/{name}", m.name.text);
            scope.insert(name.to_owned(), key.clone());
            scope.insert(key.clone(), key);
        }
    }
    scope
}

fn resolve_in_scope(scope: &HashMap<String, String>, raw: &str) -> Option<String> {
    let slashed = raw.replace('.', "/");
    if slashed == "compiler/diagnostics" {
        return Some(canon_meta_table("diagnostics"));
    }
    if let Some(k) = scope.get(&slashed) {
        return Some(k.clone());
    }
    if let Some(k) = scope.get(raw) {
        return Some(k.clone());
    }
    if slashed.starts_with("meta/tables/") {
        return Some(slashed);
    }
    None
}

// ---------------------------------------------------------------------------
// 2b. Union-Find (`Table Equiv`), `Finite` Domains, and Provenance DAG
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
struct RelEquivUf {
    elems: Vec<RelVal>,
    ids: HashMap<RelVal, usize>,
    parent: Vec<usize>,
    rank: Vec<usize>,
    first_seen: Vec<usize>,
}

impl RelEquivUf {
    fn intern(&mut self, val: RelVal) -> (usize, bool) {
        if let Some(&id) = self.ids.get(&val) {
            (id, false)
        } else {
            let id = self.elems.len();
            self.ids.insert(val.clone(), id);
            self.elems.push(val);
            self.parent.push(id);
            self.rank.push(0);
            self.first_seen.push(id);
            (id, true)
        }
    }

    fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            let gp = self.parent[self.parent[x]];
            self.parent[x] = gp;
            x = gp;
        }
        x
    }

    fn union_pair(&mut self, a: RelVal, b: RelVal) -> bool {
        let (ia, new_a) = self.intern(a);
        let (ib, new_b) = self.intern(b);
        let ra = self.find(ia);
        let rb = self.find(ib);
        if ra == rb {
            return new_a || new_b;
        }
        let canon = self.first_seen[ra].min(self.first_seen[rb]);
        if self.rank[ra] < self.rank[rb] {
            self.parent[ra] = rb;
            self.first_seen[rb] = canon;
        } else if self.rank[rb] < self.rank[ra] {
            self.parent[rb] = ra;
            self.first_seen[ra] = canon;
        } else {
            self.parent[rb] = ra;
            self.rank[ra] += 1;
            self.first_seen[ra] = canon;
        }
        true
    }

    fn union_rows(&mut self, rows: &[RelVal]) -> bool {
        let mut changed = false;
        for r in rows {
            if let RelVal::Tuple(xs) = r {
                if xs.len() == 2 && self.union_pair(xs[0].clone(), xs[1].clone()) {
                    changed = true;
                }
            }
        }
        changed
    }

    fn from_rows(rows: &[RelVal]) -> Self {
        let mut uf = Self::default();
        uf.union_rows(rows);
        uf
    }

    fn canonical_pairs(&mut self) -> Vec<RelVal> {
        let n = self.elems.len();
        let mut out = Vec::with_capacity(n);
        for idx in 0..n {
            let root = self.find(idx);
            let rep_idx = self.first_seen[root];
            out.push(RelVal::Tuple(vec![
                self.elems[idx].clone(),
                self.elems[rep_idx].clone(),
            ]));
        }
        out
    }

    fn rep_of(&mut self, x: &RelVal) -> RelVal {
        if let Some(&id) = self.ids.get(x) {
            let root = self.find(id);
            self.elems[self.first_seen[root]].clone()
        } else {
            x.clone()
        }
    }

    fn same_equiv(&mut self, a: &RelVal, b: &RelVal) -> bool {
        if a == b {
            return true;
        }
        match (self.ids.get(a).copied(), self.ids.get(b).copied()) {
            (Some(ia), Some(ib)) => self.find(ia) == self.find(ib),
            _ => false,
        }
    }

    fn classes(&mut self) -> Vec<RelVal> {
        let n = self.elems.len();
        let mut groups: Vec<(usize, Vec<RelVal>)> = Vec::new();
        for idx in 0..n {
            let root = self.find(idx);
            let rep_idx = self.first_seen[root];
            let el = self.elems[idx].clone();
            if let Some((_, members)) = groups.iter_mut().find(|(r, _)| *r == rep_idx) {
                members.push(el);
            } else {
                groups.push((rep_idx, vec![el]));
            }
        }
        groups
            .into_iter()
            .map(|(rep_idx, members)| {
                RelVal::Tuple(vec![self.elems[rep_idx].clone(), RelVal::List(members)])
            })
            .collect()
    }
}

#[derive(Clone, Debug)]
struct FiniteAdtInfo {
    ctors: Vec<(String, Vec<Type>)>,
}

#[derive(Clone, Debug)]
struct FiniteRecordInfo {
    ctor: String,
    fields: Vec<(String, Type)>,
}

#[derive(Clone, Debug, Default)]
struct FiniteDomainEnv {
    datas: HashMap<String, FiniteAdtInfo>,
    records: HashMap<String, FiniteRecordInfo>,
    ctor_owner: HashMap<String, String>,
    custom_enumerate: HashMap<String, (String, Term)>,
}

impl FiniteDomainEnv {
    fn build(modules: &[Module]) -> Self {
        let mut env = Self::default();
        for m in modules {
            let mname = &m.name.text;
            Self::collect_decls(mname, &m.decls, &mut env);
        }
        env
    }

    fn collect_decls(mname: &str, decls: &[Decl], env: &mut Self) {
        for d in decls {
            match d {
                Decl::Attributed { inner, .. } => {
                    Self::collect_decls(mname, std::slice::from_ref(inner), env);
                }
                Decl::Data(dd) => {
                    let qname = format!("{mname}/{}", dd.name.text);
                    match &dd.body {
                        DataBody::Ctors(cs) => {
                            let mut ctors = Vec::with_capacity(cs.len());
                            for c in cs {
                                ctors.push((c.name.text.clone(), ctor_arg_types(&c.ty)));
                                env.ctor_owner.insert(c.name.text.clone(), qname.clone());
                            }
                            let info = FiniteAdtInfo { ctors };
                            env.datas.insert(qname, info.clone());
                            env.datas.entry(dd.name.text.clone()).or_insert(info);
                        }
                        DataBody::Record { ctor, fields } => {
                            let rctor = ctor
                                .as_ref()
                                .map(|c| c.text.clone())
                                .unwrap_or_else(|| dd.name.text.clone());
                            let mut fpairs = Vec::new();
                            for fd in fields {
                                if let Some(fi) = fd.as_field() {
                                    fpairs.push((fi.name.text.clone(), fi.ty.clone()));
                                }
                            }
                            let info = FiniteRecordInfo {
                                ctor: rctor,
                                fields: fpairs,
                            };
                            env.records.insert(qname, info.clone());
                            env.records.entry(dd.name.text.clone()).or_insert(info);
                        }
                    }
                }
                Decl::Instance(inst) => {
                    let (cls_head, cls_args) = flatten_type_app(&inst.target);
                    if let Type::Con(cls_cp, _) = cls_head {
                        let cls_str = con_path_string(cls_cp);
                        if last_seg(&cls_str) == "Finite" {
                            if let Some(target_ty) = cls_args.first() {
                                let (th, _) = flatten_type_app(target_ty);
                                if let Type::Con(tcp, _) = th {
                                    let tcp_str = con_path_string(tcp);
                                    let tshort = last_seg(&tcp_str).to_string();
                                    if let Some(eq) =
                                        inst.methods.iter().find(|e| e.name.text == "enumerate")
                                    {
                                        env.custom_enumerate.insert(
                                            format!("{mname}/{tshort}"),
                                            (mname.to_string(), eq.body.clone()),
                                        );
                                        env.custom_enumerate
                                            .entry(tshort)
                                            .or_insert_with(|| (mname.to_string(), eq.body.clone()));
                                    }
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn nullary_enum_ctors(&self, mname: &str, ty: &Type) -> Option<Vec<String>> {
        let (head, args) = flatten_type_app(ty);
        if !args.is_empty() {
            return None;
        }
        let Type::Con(cp, _) = head else {
            return None;
        };
        let raw = con_path_string(cp);
        let short = last_seg(&raw);
        let info = self
            .datas
            .get(&format!("{mname}/{raw}"))
            .or_else(|| self.datas.get(&raw))
            .or_else(|| self.datas.get(&format!("{mname}/{short}")))
            .or_else(|| self.datas.get(short))?;
        if !info.ctors.is_empty() && info.ctors.iter().all(|(_, fs)| fs.is_empty()) {
            Some(info.ctors.iter().map(|(c, _)| c.clone()).collect())
        } else {
            None
        }
    }

    fn dense_key_shape(&self, mname: &str, ty: &Type) -> Option<DenseKeyShape> {
        match ty {
            Type::Tuple(ts, _) if ts.is_empty() => Some(DenseKeyShape::Unit),
            Type::Tuple(ts, _) if ts.len() == 2 => {
                let s1 = self.dense_key_shape(mname, &ts[0])?;
                let s2 = self.dense_key_shape(mname, &ts[1])?;
                let card = s1.cardinality().checked_mul(s2.cardinality())?;
                Some(DenseKeyShape::Pair(Box::new(s1), Box::new(s2), card))
            }
            _ => {
                let (head, args) = flatten_type_app(ty);
                let Type::Con(cp, _) = head else {
                    return None;
                };
                let cp_str = con_path_string(cp);
                let short = last_seg(&cp_str);
                match (short, args.as_slice()) {
                    ("Unit", []) => Some(DenseKeyShape::Unit),
                    ("Bool", []) => Some(DenseKeyShape::Bool),
                    ("Option", [inner]) => {
                        let si = self.dense_key_shape(mname, inner)?;
                        let card = 1 + si.cardinality();
                        Some(DenseKeyShape::Option(Box::new(si), card))
                    }
                    (_, []) => self
                        .nullary_enum_ctors(mname, ty)
                        .map(DenseKeyShape::Enum),
                    _ => None,
                }
            }
        }
    }

    fn infer_key_ty_from_sample(&self, sp: Span, sample: &RelVal) -> Option<Type> {
        match sample {
            RelVal::Unit => Some(Type::Con(mk_con_path("Unit", sp), sp)),
            RelVal::Bool(_) => Some(Type::Con(mk_con_path("Bool", sp), sp)),
            RelVal::Tuple(xs) => {
                let mut ts = Vec::with_capacity(xs.len());
                for x in xs {
                    ts.push(self.infer_key_ty_from_sample(sp, x)?);
                }
                Some(Type::Tuple(ts, sp))
            }
            RelVal::Con(cname, args) if args.is_empty() => {
                let short = last_seg(cname);
                let owner = self.ctor_owner.get(short)?;
                let ty_short = last_seg(owner);
                Some(Type::Con(mk_con_path(ty_short, sp), sp))
            }
            _ => None,
        }
    }

    #[crate::grows_stack]
    fn enumerate_domain(
        &self,
        mname: &str,
        ty: &Type,
        depth: usize,
        ecx: &mut EvalCtx<'_>,
    ) -> Option<Vec<RelVal>> {
        if depth > 8 {
            return None;
        }
        match ty {
            Type::Tuple(ts, _) if ts.is_empty() => Some(vec![RelVal::Unit]),
            Type::Tuple(ts, _) => {
                let mut acc = vec![Vec::new()];
                for sub_ty in ts {
                    let dom = self.enumerate_domain(mname, sub_ty, depth + 1, ecx)?;
                    let mut next = Vec::with_capacity(acc.len() * dom.len());
                    for prefix in &acc {
                        for d in &dom {
                            let mut row = prefix.clone();
                            row.push(d.clone());
                            next.push(row);
                        }
                    }
                    acc = next;
                }
                Some(acc.into_iter().map(RelVal::Tuple).collect())
            }
            _ => {
                let (head, args) = flatten_type_app(ty);
                let Type::Con(cp, _) = head else {
                    return None;
                };
                let raw = con_path_string(cp);
                let short = last_seg(&raw);
                match (short, args.as_slice()) {
                    ("Unit", []) => Some(vec![RelVal::Unit]),
                    ("Bool", []) => Some(vec![RelVal::Bool(false), RelVal::Bool(true)]),
                    ("Option", [inner]) => {
                        let sub = self.enumerate_domain(mname, inner, depth + 1, ecx)?;
                        let mut out = Vec::with_capacity(1 + sub.len());
                        out.push(RelVal::Option(None));
                        for x in sub {
                            out.push(RelVal::Option(Some(Box::new(x))));
                        }
                        Some(out)
                    }
                    ("Result", [err_ty, ok_ty]) => {
                        let errs = self.enumerate_domain(mname, err_ty, depth + 1, ecx)?;
                        let oks = self.enumerate_domain(mname, ok_ty, depth + 1, ecx)?;
                        let mut out = Vec::with_capacity(errs.len() + oks.len());
                        for e in errs {
                            out.push(RelVal::Con("Err".into(), vec![e]));
                        }
                        for o in oks {
                            out.push(RelVal::Con("Ok".into(), vec![o]));
                        }
                        Some(out)
                    }
                    (_, []) => {
                        if let Some((owner_mod, enum_body)) = self
                            .custom_enumerate
                            .get(&format!("{mname}/{raw}"))
                            .or_else(|| self.custom_enumerate.get(&raw))
                            .or_else(|| self.custom_enumerate.get(&format!("{mname}/{short}")))
                            .or_else(|| self.custom_enumerate.get(short))
                        {
                            let v = ecx.eval(16_000, owner_mod, &[], enum_body);
                            let items = coerce_val_to_rows(v);
                            if !items.is_empty() {
                                return Some(items);
                            }
                        }
                        if let Some(adt) = self
                            .datas
                            .get(&format!("{mname}/{raw}"))
                            .or_else(|| self.datas.get(&raw))
                            .or_else(|| self.datas.get(&format!("{mname}/{short}")) )
                            .or_else(|| self.datas.get(short))
                        {
                            let mut out = Vec::new();
                            for (cname, cfields) in &adt.ctors {
                                let mut acc = vec![Vec::new()];
                                for fty in cfields {
                                    let dom =
                                        self.enumerate_domain(mname, fty, depth + 1, ecx)?;
                                    let mut next = Vec::with_capacity(acc.len() * dom.len());
                                    for prefix in &acc {
                                        for d in &dom {
                                            let mut row = prefix.clone();
                                            row.push(d.clone());
                                            next.push(row);
                                        }
                                    }
                                    acc = next;
                                }
                                for cargs in acc {
                                    out.push(RelVal::Con(cname.clone(), cargs));
                                }
                            }
                            return Some(out);
                        }
                        if let Some(rec) = self
                            .records
                            .get(&format!("{mname}/{raw}"))
                            .or_else(|| self.records.get(&raw))
                            .or_else(|| self.records.get(&format!("{mname}/{short}")))
                            .or_else(|| self.records.get(short))
                        {
                            let mut acc: Vec<Vec<(String, RelVal)>> = vec![Vec::new()];
                            for (fname, fty) in &rec.fields {
                                let dom = self.enumerate_domain(mname, fty, depth + 1, ecx)?;
                                let mut next = Vec::with_capacity(acc.len() * dom.len());
                                for prefix in &acc {
                                    for d in &dom {
                                        let mut row = prefix.clone();
                                        row.push((fname.clone(), d.clone()));
                                        next.push(row);
                                    }
                                }
                                acc = next;
                            }
                            return Some(
                                acc.into_iter()
                                    .map(|fs| RelVal::Record {
                                        con: Some(rec.ctor.clone()),
                                        fields: fs,
                                    })
                                    .collect(),
                            );
                        }
                        None
                    }
                    _ => None,
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
struct RelProvEntry {
    id: usize,
    table: String,
    fact: RelVal,
    rule: String,
    rule_span: Span,
    depth: usize,
    premise_ids: Vec<usize>,
}

#[derive(Clone, Debug, Default)]
struct RelProvenanceStore {
    entries: Vec<RelProvEntry>,
    by_table: HashMap<String, Vec<usize>>,
}

impl RelProvenanceStore {
    fn lookup_fact_id(&self, tkey: &str, fact: &RelVal) -> Option<usize> {
        let ids = self.by_table.get(tkey)?;
        ids.iter()
            .copied()
            .find(|&id| &self.entries[id].fact == fact)
    }

    fn record_fact(
        &mut self,
        tkey: &str,
        fact: RelVal,
        rule: &str,
        rule_span: Span,
        premise_ids: Vec<usize>,
    ) {
        if self.lookup_fact_id(tkey, &fact).is_some() {
            return;
        }
        let mut dedup_pids = Vec::new();
        for pid in premise_ids {
            if pid < self.entries.len() && !dedup_pids.contains(&pid) {
                dedup_pids.push(pid);
            }
        }
        let depth = if dedup_pids.is_empty() {
            0
        } else {
            1 + dedup_pids
                .iter()
                .map(|&pid| self.entries[pid].depth)
                .max()
                .unwrap_or(0)
        };
        let id = self.entries.len();
        self.entries.push(RelProvEntry {
            id,
            table: tkey.to_string(),
            fact,
            rule: rule.to_string(),
            rule_span,
            depth,
            premise_ids: dedup_pids,
        });
        self.by_table.entry(tkey.to_string()).or_default().push(id);
    }

    fn lineage_ids(&self, root_pids: &[usize]) -> Vec<usize> {
        let mut visited = HashSet::new();
        let mut queue: Vec<usize> = root_pids.to_vec();
        let mut idx = 0;
        while idx < queue.len() {
            let fid = queue[idx];
            idx += 1;
            if fid < self.entries.len() && visited.insert(fid) {
                for &p in &self.entries[fid].premise_ids {
                    if !visited.contains(&p) {
                        queue.push(p);
                    }
                }
            }
        }
        let mut ordered: Vec<usize> = visited.into_iter().collect();
        ordered.sort_unstable();
        ordered
    }

    fn entry_to_proof_step_rv(&self, e: &RelProvEntry) -> RelVal {
        let prems: Vec<RelVal> = e
            .premise_ids
            .iter()
            .filter_map(|&pid| self.entries.get(pid).map(|pe| pe.fact.clone()))
            .collect();
        RelVal::Record {
            con: Some("ProofStep".into()),
            fields: vec![
                ("id".into(), RelVal::Nat(e.id as u128)),
                ("fact".into(), e.fact.clone()),
                ("rule".into(), RelVal::Str(e.rule.clone())),
                ("depth".into(), RelVal::Nat(e.depth as u128)),
                (
                    "premise-ids".into(),
                    RelVal::List(e.premise_ids.iter().map(|&p| RelVal::Nat(p as u128)).collect()),
                ),
                ("premises".into(), RelVal::List(prems)),
            ],
        }
    }

    fn trace_table_fact(&self, tkey: &str, goal: &RelVal) -> Vec<RelVal> {
        let Some(fid) = self.lookup_fact_id(tkey, goal) else {
            return Vec::new();
        };
        self.lineage_ids(&[fid])
            .into_iter()
            .map(|id| self.entry_to_proof_step_rv(&self.entries[id]))
            .collect()
    }

    fn explain_table_fact(&self, tkey: &str, goal: &RelVal) -> RelVal {
        let Some(fid) = self.lookup_fact_id(tkey, goal) else {
            return RelVal::Option(None);
        };
        let goal_e = &self.entries[fid];
        let steps: Vec<RelVal> = self
            .lineage_ids(&[fid])
            .into_iter()
            .map(|id| self.entry_to_proof_step_rv(&self.entries[id]))
            .collect();
        RelVal::Option(Some(Box::new(RelVal::Record {
            con: Some("ProofTrace".into()),
            fields: vec![
                ("goal".into(), goal_e.fact.clone()),
                ("rule".into(), RelVal::Str(goal_e.rule.clone())),
                ("depth".into(), RelVal::Nat(goal_e.depth as u128)),
                ("steps".into(), RelVal::List(steps)),
            ],
        })))
    }

    fn attach_witness_to_diag(&self, val: RelVal, pids: &[usize]) -> RelVal {
        if pids.is_empty() {
            return val;
        }
        let lineage = self.lineage_ids(pids);
        let is_derived = lineage
            .iter()
            .any(|&id| self.entries[id].depth > 0 || !self.entries[id].premise_ids.is_empty());
        if !is_derived {
            return val;
        }
        let RelVal::Record { con, mut fields } = val else {
            return val;
        };
        let mut auto_notes = Vec::new();
        let mut seen = HashSet::new();
        let mut step_no = 1usize;
        for id in lineage {
            let e = &self.entries[id];
            let sp_opt = extract_rel_val_span(&e.fact).or_else(|| {
                let ln = e.rule_span.line() as u64;
                let col = e.rule_span.col() as u64;
                if ln > 0 { Some((ln, col)) } else { None }
            });
            let Some((ln, col)) = sp_opt else {
                continue;
            };
            let fact_txt = render_rel_val(&e.fact);
            let dedup = format!("{ln}:{col}:{fact_txt}");
            if !seen.insert(dedup) {
                continue;
            }
            let tbl_short = last_seg(&e.table);
            let msg = format!("derivation step {step_no} (`{tbl_short}`): {fact_txt}");
            auto_notes.push(RelVal::Tuple(vec![RelVal::SpanVal(ln, col), RelVal::Str(msg)]));
            step_no += 1;
        }
        if auto_notes.is_empty() {
            return RelVal::Record { con, fields };
        }
        if let Some((_, RelVal::List(existing))) = fields.iter_mut().find(|(k, _)| k == "notes") {
            existing.extend(auto_notes);
        } else {
            fields.push(("notes".into(), RelVal::List(auto_notes)));
        }
        RelVal::Record { con, fields }
    }
}

fn extract_rel_val_span(v: &RelVal) -> Option<(u64, u64)> {
    match v {
        RelVal::SpanVal(ln, col) if *ln > 0 => Some((*ln, *col)),
        RelVal::Record { fields, .. } => {
            if let Some((_, RelVal::SpanVal(ln, col))) = fields.iter().find(|(k, _)| k == "span") {
                if *ln > 0 {
                    return Some((*ln, *col));
                }
            }
            fields.iter().find_map(|(_, fv)| extract_rel_val_span(fv))
        }
        RelVal::Tuple(xs) | RelVal::Con(_, xs) => xs.iter().find_map(extract_rel_val_span),
        RelVal::Option(Some(inner)) => extract_rel_val_span(inner),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 3. Zero-Keyword Typed Attributes (`meta/attr` & `meta/attr-defaults`)
// ---------------------------------------------------------------------------

fn is_keyed_update_body(body: &str) -> bool {
    let t = body.trim();
    if t.is_empty() {
        return false;
    }
    let bytes = t.as_bytes();
    let mut depth = 0usize;
    let mut in_str = false;
    let mut i = 0usize;
    while i < bytes.len() {
        let c = bytes[i];
        if in_str {
            if c == b'\\' {
                i += 2;
                continue;
            }
            if c == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        match c {
            b'"' => in_str = true,
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth = depth.saturating_sub(1),
            b'!' | b'/' | b'<' | b'>' if depth == 0 => {
                if bytes.get(i + 1) == Some(&b'=') {
                    i += 2;
                    continue;
                }
            }
            b'=' if depth == 0 => {
                let next = bytes.get(i + 1).copied();
                if next != Some(b'=') && next != Some(b'>') {
                    return true;
                }
                i += 2;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    false
}

#[crate::grows_stack]
fn subst_default_placeholder(def_term: &Term, term: &mut Term) {
    match term {
        Term::Var(vp) if vp.quals.is_empty() && vp.name.text == "__cinch_attr_def__" => {
            *term = def_term.clone();
        }
        Term::Record { spread, fields, .. } => {
            if let Some(sp) = spread {
                subst_default_placeholder(def_term, sp);
            }
            for f in fields {
                if let RecordFieldInit::Field { value: Some(v), .. } = f {
                    subst_default_placeholder(def_term, v);
                }
            }
        }
        Term::App(f, args, _) => {
            subst_default_placeholder(def_term, f);
            for a in args {
                subst_default_placeholder(def_term, a);
            }
        }
        Term::Tuple(xs, _) | Term::List(xs, _) => {
            for x in xs {
                subst_default_placeholder(def_term, x);
            }
        }
        _ => {}
    }
}

fn parse_generated_decls(src: &str, fixities: &FixityTable) -> Result<Vec<Decl>> {
    let toks = crate::lexer::lex(src)?;
    let laid_out = crate::layout::layout(toks)?;
    let parsed = crate::parser::parse_module(&laid_out, fixities)?;
    Ok(parsed.module.decls)
}

fn attr_payload_tuple_arity(tad: &TypedAttrDef) -> Option<usize> {
    match tad.payload_ty.as_ref()? {
        Type::Tuple(elems, _) if elems.len() >= 2 => Some(elems.len()),
        _ => None,
    }
}

fn parse_attr_payload_term(
    sp: Span,
    tad: &TypedAttrDef,
    args: Option<&str>,
    fixities: &FixityTable,
) -> Result<Term> {
    let trimmed = args.map(str::trim).unwrap_or("");
    if trimmed.is_empty() {
        return Ok(tad
            .defaults
            .clone()
            .unwrap_or(Term::Unit(sp)));
    }
    let body_txt = trimmed.strip_prefix('=').map(str::trim).unwrap_or(trimmed);
    if let Some(def_e) = &tad.defaults {
        if is_keyed_update_body(body_txt) {
            let src = format!("__attr_val = {{ ..__cinch_attr_def__, {body_txt} }}\n");
            let decls = parse_generated_decls(&src, fixities).map_err(|e| {
                Error::at(
                    sp,
                    format!("invalid record-update attribute payload `{body_txt}`: {}", e.message),
                )
            })?;
            if let Some(Decl::Equation { eq, .. }) = decls.into_iter().next() {
                let mut rhs = eq.body.clone();
                subst_default_placeholder(def_e, &mut rhs);
                return Ok(rhs);
            }
            return Err(Error::at(
                sp,
                format!("invalid record-update attribute payload `{body_txt}`"),
            ));
        }
    }
    let src = format!("__attr_val = ({body_txt})\n");
    let decls = parse_generated_decls(&src, fixities).map_err(|e| {
        Error::at(
            sp,
            format!("invalid attribute payload `{body_txt}`: {}", e.message),
        )
    })?;
    if let Some(Decl::Equation { eq, .. }) = decls.into_iter().next() {
        let parsed = eq.body.clone();
        // Space-applied tuple payloads such as `#[route Get "/users"]` parse as
        // `App(Get, ["/users"])`. When the attribute's payload type is a k-tuple
        // and the outermost application spine has exact arity k, form a k-tuple.
        if let Some(k) = attr_payload_tuple_arity(tad) {
            if let Term::App(head, app_args, asp) = &parsed {
                if 1 + app_args.len() == k {
                    let mut elems = Vec::with_capacity(k);
                    elems.push((**head).clone());
                    elems.extend(app_args.iter().cloned());
                    return Ok(Term::Tuple(elems, *asp));
                }
                let (flat_head, flat_args) = flatten_call(&parsed);
                if 1 + flat_args.len() == k {
                    let mut elems = Vec::with_capacity(k);
                    elems.push(flat_head.clone());
                    elems.extend(flat_args.into_iter().cloned());
                    return Ok(Term::Tuple(elems, *asp));
                }
            }
        }
        return Ok(parsed);
    }
    Err(Error::at(
        sp,
        format!("invalid attribute payload `{body_txt}`"),
    ))
}

struct SiteAttr {
    mod_name: String,
    span: Span,
    raw_name: String,
    args: Option<String>,
    site_kind: &'static str,
    target_sym: String,
    member: Option<String>,
    is_library_mod: bool,
}

fn decl_site_kind_and_name(d: &Decl) -> Option<(&'static str, String)> {
    match d {
        Decl::ValueSig { name, .. } => Some(("OnFunction", name.text.clone())),
        Decl::Equation { eq, .. } => Some(("OnFunction", eq.name.text.clone())),
        Decl::Foreign(f) => Some(("OnFunction", f.name.text.clone())),
        Decl::Prim(p) => Some(("OnFunction", p.name.text.clone())),
        Decl::Data(dd) => Some(("OnType", dd.name.text.clone())),
        Decl::Codata(cd) => Some(("OnType", cd.name.text.clone())),
        Decl::TypeAlias(ta) => Some(("OnType", ta.name.text.clone())),
        Decl::OpaqueType(ot) => Some(("OnType", ot.name.text.clone())),
        Decl::OpenData(od) => Some(("OnType", od.name.text.clone())),
        Decl::TypeFamily(tf) => Some(("OnType", tf.name.text.clone())),
        Decl::Instance(inst) => Some((
            "OnInstance",
            inst.name
                .as_ref()
                .map(|n| n.text.clone())
                .unwrap_or_else(|| "<instance>".to_string()),
        )),
        Decl::Module(sub) => Some(("OnModule", sub.name.text.clone())),
        Decl::Attributed { inner, .. } => decl_site_kind_and_name(inner),
        _ => None,
    }
}

fn drain_matching_attrs(
    mod_name: &str,
    is_library_mod: bool,
    scope: &HashMap<String, String>,
    attr_keys: &HashSet<String>,
    attrs: &mut Vec<Attribute>,
    site_kind: &'static str,
    target_sym: &str,
    member: Option<&str>,
    out: &mut Vec<SiteAttr>,
) {
    let mut kept = Vec::with_capacity(attrs.len());
    for mut a in attrs.drain(..) {
        let raw_name = a.name();
        if let Some(tkey) = resolve_in_scope(scope, &raw_name) {
            if attr_keys.contains(&tkey) {
                out.push(SiteAttr {
                    mod_name: mod_name.to_string(),
                    span: a.span,
                    raw_name,
                    args: a.args.clone(),
                    site_kind,
                    target_sym: target_sym.to_string(),
                    member: member.map(ToOwned::to_owned),
                    is_library_mod,
                });
                if let Some(heap_kind) = canonical_mem_heap_attr_kind(&tkey) {
                    a.resolved_heap = Some(heap_kind);
                    kept.push(a);
                }
                continue;
            }
        }
        kept.push(a);
    }
    *attrs = kept;
}

fn drain_matching_compact_attrs(
    mod_name: &str,
    is_library_mod: bool,
    scope: &HashMap<String, String>,
    attr_keys: &HashSet<String>,
    attrs: &mut crate::core::CompactVec<Attribute>,
    site_kind: &'static str,
    target_sym: &str,
    member: Option<&str>,
    out: &mut Vec<SiteAttr>,
) {
    if attrs.as_slice().is_empty() {
        return;
    }
    let mut vec = std::mem::take(attrs).into_vec();
    drain_matching_attrs(
        mod_name,
        is_library_mod,
        scope,
        attr_keys,
        &mut vec,
        site_kind,
        target_sym,
        member,
        out,
    );
    *attrs = vec.into();
}

#[crate::grows_stack]
fn harvest_local_decl_typed_attrs(
    mname: &str,
    is_library_mod: bool,
    scope: &HashMap<String, String>,
    attr_keys: &HashSet<String>,
    target_sym: &str,
    ld: &mut LocalDecl,
    out: &mut Vec<SiteAttr>,
) {
    match ld {
        LocalDecl::Eq { body, .. } | LocalDecl::Bind { body, .. } | LocalDecl::Lazy { body, .. } => {
            harvest_term_typed_attrs(mname, is_library_mod, scope, attr_keys, target_sym, body, out);
        }
        LocalDecl::Sig { .. } => {}
    }
}

#[crate::grows_stack]
fn harvest_term_typed_attrs(
    mname: &str,
    is_library_mod: bool,
    scope: &HashMap<String, String>,
    attr_keys: &HashSet<String>,
    target_sym: &str,
    term: &mut Term,
    out: &mut Vec<SiteAttr>,
) {
    match term {
        Term::If {
            cond,
            then,
            els,
            cond_attrs,
            then_attrs,
            else_attrs,
            ..
        } => {
            drain_matching_compact_attrs(
                mname,
                is_library_mod,
                scope,
                attr_keys,
                cond_attrs,
                "OnBranch",
                target_sym,
                Some("if-cond"),
                out,
            );
            drain_matching_compact_attrs(
                mname,
                is_library_mod,
                scope,
                attr_keys,
                then_attrs,
                "OnBranch",
                target_sym,
                Some("if-then"),
                out,
            );
            drain_matching_compact_attrs(
                mname,
                is_library_mod,
                scope,
                attr_keys,
                else_attrs,
                "OnBranch",
                target_sym,
                Some("if-else"),
                out,
            );
            harvest_term_typed_attrs(mname, is_library_mod, scope, attr_keys, target_sym, cond, out);
            harvest_term_typed_attrs(mname, is_library_mod, scope, attr_keys, target_sym, then, out);
            harvest_term_typed_attrs(mname, is_library_mod, scope, attr_keys, target_sym, els, out);
        }
        Term::Case(scrut, alts, _) => {
            harvest_term_typed_attrs(mname, is_library_mod, scope, attr_keys, target_sym, scrut, out);
            for alt in alts {
                match alt {
                    Alt::Arm(arm) => {
                        drain_matching_attrs(
                            mname,
                            is_library_mod,
                            scope,
                            attr_keys,
                            &mut arm.guard_attrs,
                            "OnBranch",
                            target_sym,
                            Some("guard"),
                            out,
                        );
                        drain_matching_attrs(
                            mname,
                            is_library_mod,
                            scope,
                            attr_keys,
                            &mut arm.attrs,
                            "OnBranch",
                            target_sym,
                            Some("case-arm"),
                            out,
                        );
                        if let Some(g) = &mut arm.guard {
                            harvest_term_typed_attrs(mname, is_library_mod, scope, attr_keys, target_sym, g, out);
                        }
                        harvest_term_typed_attrs(mname, is_library_mod, scope, attr_keys, target_sym, &mut arm.body, out);
                    }
                    Alt::Splice(b, _) => {
                        harvest_term_typed_attrs(mname, is_library_mod, scope, attr_keys, target_sym, b, out);
                    }
                }
            }
        }
        Term::App(f, args, _) => {
            harvest_term_typed_attrs(mname, is_library_mod, scope, attr_keys, target_sym, f, out);
            for a in args {
                harvest_term_typed_attrs(mname, is_library_mod, scope, attr_keys, target_sym, a, out);
            }
        }
        Term::Lam(_, b, _)
        | Term::Ann(b, _, _)
        | Term::Neg(b, _)
        | Term::Proj(b, _, _)
        | Term::TypeApp(b, _, _)
        | Term::CpsWrap(b, _)
        | Term::Quote { body: b, .. }
        | Term::Splice { body: b, .. } => {
            harvest_term_typed_attrs(mname, is_library_mod, scope, attr_keys, target_sym, b, out);
        }
        Term::Let(ds, b, _) | Term::Letrec(ds, b, _) => {
            for ld in ds {
                harvest_local_decl_typed_attrs(mname, is_library_mod, scope, attr_keys, target_sym, ld, out);
            }
            harvest_term_typed_attrs(mname, is_library_mod, scope, attr_keys, target_sym, b, out);
        }
        Term::Tuple(xs, _) | Term::List(xs, _) => {
            for x in xs {
                harvest_term_typed_attrs(mname, is_library_mod, scope, attr_keys, target_sym, x, out);
            }
        }
        Term::Record { spread, fields, .. } => {
            if let Some(s) = spread {
                harvest_term_typed_attrs(mname, is_library_mod, scope, attr_keys, target_sym, s, out);
            }
            for fi in fields {
                if let RecordFieldInit::Field { value: Some(v), .. } = fi {
                    harvest_term_typed_attrs(mname, is_library_mod, scope, attr_keys, target_sym, v, out);
                }
            }
        }
        Term::Do { stmts, .. } => {
            for s in stmts {
                match s {
                    DoStmt::Bind { term, .. } | DoStmt::Expr { term, .. } => {
                        harvest_term_typed_attrs(mname, is_library_mod, scope, attr_keys, target_sym, term, out);
                    }
                    DoStmt::Using { term, close, .. } => {
                        harvest_term_typed_attrs(mname, is_library_mod, scope, attr_keys, target_sym, term, out);
                        if let Some(c) = close {
                            harvest_term_typed_attrs(mname, is_library_mod, scope, attr_keys, target_sym, c, out);
                        }
                    }
                    DoStmt::Let { decls, .. } => {
                        for ld in decls {
                            harvest_local_decl_typed_attrs(mname, is_library_mod, scope, attr_keys, target_sym, ld, out);
                        }
                    }
                    DoStmt::Splice { body, .. } => {
                        harvest_term_typed_attrs(mname, is_library_mod, scope, attr_keys, target_sym, body, out);
                    }
                }
            }
        }
        _ => {}
    }
}

fn harvest_equation_typed_attrs(
    mname: &str,
    is_library_mod: bool,
    scope: &HashMap<String, String>,
    attr_keys: &HashSet<String>,
    eq: &mut Equation,
    out: &mut Vec<SiteAttr>,
) {
    let sym = format!("{mname}/{}", eq.name.text);
    drain_matching_attrs(
        mname,
        is_library_mod,
        scope,
        attr_keys,
        &mut eq.attrs,
        "OnBranch",
        &sym,
        Some("clause"),
        out,
    );
    if let Some(g) = &mut eq.guard {
        harvest_term_typed_attrs(mname, is_library_mod, scope, attr_keys, &sym, g, out);
    }
    harvest_term_typed_attrs(mname, is_library_mod, scope, attr_keys, &sym, &mut eq.body, out);
    for ld in &mut eq.locals {
        harvest_local_decl_typed_attrs(mname, is_library_mod, scope, attr_keys, &sym, ld, out);
    }
}

#[crate::grows_stack]
fn harvest_decl_typed_attrs(
    mname: &str,
    is_library_mod: bool,
    scope: &HashMap<String, String>,
    attr_keys: &HashSet<String>,
    decl: &mut Decl,
    out: &mut Vec<SiteAttr>,
) {
    match decl {
        Decl::Attributed { attrs, inner } => {
            if let Some((skind, dname)) = decl_site_kind_and_name(inner) {
                let sym = format!("{mname}/{dname}");
                drain_matching_attrs(
                    mname,
                    is_library_mod,
                    scope,
                    attr_keys,
                    attrs,
                    skind,
                    &sym,
                    None,
                    out,
                );
            }
            harvest_decl_typed_attrs(mname, is_library_mod, scope, attr_keys, inner, out);
        }
        Decl::Equation { eq, .. } => {
            let eq_mut = Arc::make_mut(eq);
            harvest_equation_typed_attrs(mname, is_library_mod, scope, attr_keys, eq_mut, out);
        }
        Decl::Instance(inst) => {
            for eq in &mut inst.methods {
                harvest_equation_typed_attrs(mname, is_library_mod, scope, attr_keys, eq, out);
            }
        }
        Decl::Data(dd) => {
            let sym = format!("{mname}/{}", dd.name.text);
            match &mut dd.body {
                DataBody::Ctors(ctors) => {
                    for c in ctors {
                        let cname = c.name.text.clone();
                        drain_matching_attrs(
                            mname,
                            is_library_mod,
                            scope,
                            attr_keys,
                            &mut c.attrs,
                            "OnConstructor",
                            &sym,
                            Some(&cname),
                            out,
                        );
                    }
                }
                DataBody::Record { fields, .. } => {
                    for fd in fields {
                        if let Some(fi) = fd.as_field_mut() {
                            let fname = fi.name.text.clone();
                            drain_matching_attrs(
                                mname,
                                is_library_mod,
                                scope,
                                attr_keys,
                                &mut fi.attrs,
                                "OnField",
                                &sym,
                                Some(&fname),
                                out,
                            );
                        }
                    }
                }
            }
        }
        Decl::OpenData(od) => {
            let sym = format!("{mname}/{}", od.name.text);
            for c in &mut od.ctors {
                let cname = c.name.text.clone();
                drain_matching_attrs(
                    mname,
                    is_library_mod,
                    scope,
                    attr_keys,
                    &mut c.attrs,
                    "OnConstructor",
                    &sym,
                    Some(&cname),
                    out,
                );
            }
        }
        Decl::Extend(ext) => {
            let raw_t = con_path_string(&ext.target);
            let sym = if raw_t.contains('/') {
                raw_t
            } else {
                format!("{mname}/{raw_t}")
            };
            for c in &mut ext.ctors {
                let cname = c.name.text.clone();
                drain_matching_attrs(
                    mname,
                    is_library_mod,
                    scope,
                    attr_keys,
                    &mut c.attrs,
                    "OnConstructor",
                    &sym,
                    Some(&cname),
                    out,
                );
            }
        }
        Decl::Codata(cd) => {
            let sym = format!("{mname}/{}", cd.name.text);
            for fd in &mut cd.fields {
                if let Some(fi) = fd.as_field_mut() {
                    let fname = fi.name.text.clone();
                    drain_matching_attrs(
                        mname,
                        is_library_mod,
                        scope,
                        attr_keys,
                        &mut fi.attrs,
                        "OnField",
                        &sym,
                        Some(&fname),
                        out,
                    );
                }
            }
        }
        _ => {}
    }
}

fn stamp_heap_promote_in_attrs(
    mod_name: &str,
    attrs: &mut [Attribute],
    updates: &HashMap<(String, u32, u32), ResolvedHeapAttr>,
) {
    for a in attrs {
        if a.resolved_heap == Some(ResolvedHeapAttr::HeapPromoteInvalid) {
            if let Some(&resolved) =
                updates.get(&(mod_name.to_string(), a.span.line(), a.span.col()))
            {
                a.resolved_heap = Some(resolved);
            }
        }
    }
}

fn stamp_heap_promote_in_decl(
    mod_name: &str,
    decl: &mut Decl,
    updates: &HashMap<(String, u32, u32), ResolvedHeapAttr>,
) {
    if let Decl::Attributed { attrs, inner } = decl {
        stamp_heap_promote_in_attrs(mod_name, attrs, updates);
        stamp_heap_promote_in_decl(mod_name, inner, updates);
    }
}

fn mk_unit_witness_decls(sp: Span, wname: &str, call_term: Term) -> Vec<Decl> {
    let unit_ty = Type::Con(
        ConPath {
            segments: vec![Name::new("Unit", sp)],
        },
        sp,
    );
    vec![
        Decl::ValueSig {
            name: Name::new(wname, sp),
            modifier: None,
            ty: unit_ty,
            span: sp,
        },
        Decl::Equation {
            modifier: None,
            eq: Arc::new(Equation {
                attrs: Vec::new(),
                name: Name::new(wname, sp),
                pats: Vec::new(),
                guard: None,
                body: call_term,
                locals: Vec::new(),
                span: sp,
            }),
        },
    ]
}

// ---------------------------------------------------------------------------
// 4. Pure Compile-Time Relational & `query` Evaluator
// ---------------------------------------------------------------------------

const EXPRESSION_LIMIT: usize = 24_000;

enum Exhaustion {
    Rounds,
    Expression(Option<Span>, &'static str),
}

fn statement_span(stmt: &DoStmt) -> Span {
    match stmt {
        DoStmt::Bind { span, .. } | DoStmt::Using { span, .. } | DoStmt::Let { span, .. }
        | DoStmt::Expr { span, .. } | DoStmt::Splice { span, .. } => *span,
    }
}

struct EvalCtx<'a> {
    store: &'a BTreeMap<String, Vec<RelVal>>,
    values: &'a HashMap<String, ValueScope>,
    fn_defs: &'a HashMap<String, Vec<Equation>>,
    query_defs: &'a HashMap<String, QueryDefInfo>,
    total_keys: Option<&'a HashMap<String, Vec<RelVal>>>,
    prov: Option<&'a RelProvenanceStore>,
    query_memo: HashMap<(String, Vec<RelVal>), RelVal>,
    query_active: HashSet<(String, Vec<RelVal>)>,
    failure: Option<Exhaustion>,
}

impl<'a> EvalCtx<'a> {
    fn require_convergence(&self, span: Span) -> Result<()> {
        match self.failure {
            Some(Exhaustion::Rounds) => Err(Error::at(
                span,
                format!("E-META-CONVERGENCE: recursive query still growing after {META_ROUND_LIMIT} rounds"),
            )),
            Some(Exhaustion::Expression(site, op)) => Err(Error::at(
                site.unwrap_or(span),
                format!("E-META-FUEL: expression budget exhausted during {op}"),
            )),
            None => Ok(()),
        }
    }

    fn exhausted(&mut self, fuel: usize, site: Option<Span>, op: &'static str) -> bool {
        if fuel == 0 {
            self.failure.get_or_insert(Exhaustion::Expression(site, op));
        }
        self.failure.is_some()
    }

    fn eval(&mut self, fuel: usize, mod_name: &str, env: &[(String, RelVal)], term: &Term) -> RelVal {
        if self.exhausted(fuel, Some(term.span()), "scalar evaluation") {
            return RelVal::Unit;
        }
        let f1 = fuel - 1;
        match term {
            Term::Unit(_) => RelVal::Unit,
            Term::Int(digits, _) => {
                if let Ok(n) = digits.replace('_', "").parse::<i128>() {
                    RelVal::Int(n)
                } else {
                    RelVal::Int(0)
                }
            }
            Term::Str(s, _) => RelVal::Str(s.clone()),
            Term::Char(s, _) => RelVal::Char(s.chars().next().unwrap_or('\0')),
            Term::Sym(s, _) => RelVal::Sym(s.clone()),
            Term::Optic(segs, _) => {
                if let [OpticSeg::Field(n)] = segs.as_slice() {
                    RelVal::FieldGetter(n.text.clone())
                } else {
                    RelVal::Unit
                }
            }
            Term::Neg(inner, _) => match self.eval(f1, mod_name, env, inner) {
                RelVal::Int(n) => RelVal::Int(-n),
                RelVal::Nat(n) => RelVal::Int(-(n as i128)),
                other => other,
            },
            Term::Ann(inner, _, _)
            | Term::TypeApp(inner, _, _)
            | Term::CpsWrap(inner, _) => self.eval(f1, mod_name, env, inner),
            Term::Tuple(xs, _) => RelVal::Tuple(
                xs.iter()
                    .map(|x| self.eval(f1, mod_name, env, x))
                    .collect(),
            ),
            Term::List(xs, _) => RelVal::List(
                xs.iter()
                    .map(|x| self.eval(f1, mod_name, env, x))
                    .collect(),
            ),
            Term::Con(cp) => {
                let cname = con_path_string(cp);
                match last_seg(&cname) {
                    "True" => RelVal::Bool(true),
                    "False" => RelVal::Bool(false),
                    "None" => RelVal::Option(None),
                    "Nil" => RelVal::List(Vec::new()),
                    _ => RelVal::Con(cname, Vec::new()),
                }
            }
            Term::Var(vp) => {
                let raw = var_path_string(vp);
                if vp.quals.is_empty() {
                    if let Some((_, v)) = env.iter().rev().find(|(k, _)| k == &vp.name.text) {
                        return v.clone();
                    }
                }
                if let Some(key) = self.values.get(mod_name).and_then(|sc| sc.get(&raw)) {
                    if key.starts_with("data/query/") || key.starts_with("data/table/") {
                        if matches!(
                            key.as_str(),
                            "data/table/open" | "data/table/open-equiv" | "data/query/empty"
                        ) {
                            return RelVal::List(Vec::new());
                        }
                        return RelVal::Builtin(key.to_owned(), Vec::new());
                    }
                    if let Some(rows) = self.store.get(key) {
                        if let Some(keys) = self.total_keys.and_then(|tk| tk.get(key)) {
                            return RelVal::TotalTbl(keys.clone(), rows.clone());
                        }
                        if self.prov.is_some() {
                            return RelVal::ProvList(key.clone(), rows.clone());
                        }
                        return RelVal::List(rows.clone());
                    }
                    if self.query_defs.contains_key(key) {
                        let qv = self.eval_query_call(f1, key, Vec::new());
                        if self.prov.is_some() {
                            if let RelVal::List(rs) = qv {
                                return RelVal::ProvList(key.clone(), rs);
                            }
                        }
                        return qv;
                    }
                    if let Some(eqs) = self.fn_defs.get(key) {
                        if eqs.len() == 1 && eqs[0].pats.is_empty() {
                            let owner = key.rsplit_once('/').map_or(mod_name, |(m, _)| m);
                            return self.eval_eq_body(f1, owner, &[], &eqs[0]);
                        }
                        return RelVal::Builtin(format!("__userfn:{key}"), Vec::new());
                    }
                }
                if raw == "compiler/diagnostics" {
                    let diag_k = canon_meta_table("diagnostics");
                    if let Some(rows) = self.store.get(&diag_k) {
                        return RelVal::List(rows.clone());
                    }
                }
                RelVal::Builtin(raw, Vec::new())
            }
            Term::Proj(base, field, _) => {
                let bv = self.eval(f1, mod_name, env, base);
                project_field(&bv, &field.text)
            }
            Term::Record { con, spread, fields, .. } => {
                let mut map: Vec<(String, RelVal)> = Vec::new();
                let mut rcon = con.as_ref().map(con_path_string);
                if let Some(sp_e) = spread {
                    if let RelVal::Record { con: sc, fields: sfs } = self.eval(f1, mod_name, env, sp_e) {
                        if rcon.is_none() {
                            rcon = sc;
                        }
                        map = sfs;
                    }
                }
                for fi in fields {
                    if let RecordFieldInit::Field { path, value, .. } = fi {
                        if let [OpticSeg::Field(fname)] = path.as_slice() {
                            let fv = match value {
                                Some(ve) => self.eval(f1, mod_name, env, ve),
                                None => env
                                    .iter()
                                    .rev()
                                    .find(|(k, _)| k == &fname.text)
                                    .map(|(_, v)| v.clone())
                                    .unwrap_or(RelVal::Unit),
                            };
                            if let Some(slot) = map.iter_mut().find(|(k, _)| k == &fname.text) {
                                slot.1 = fv;
                            } else {
                                map.push((fname.text.clone(), fv));
                            }
                        }
                    }
                }
                RelVal::Record { con: rcon, fields: map }
            }
            Term::Lam(pats, body, _) => RelVal::Closure {
                pats: pats.clone(),
                body: body.clone(),
                env: env.to_vec(),
                mod_name: mod_name.to_string(),
            },
            Term::If { cond, then, els, .. } => {
                match self.eval(f1, mod_name, env, cond) {
                    RelVal::Bool(true) => self.eval(f1, mod_name, env, then),
                    _ => self.eval(f1, mod_name, env, els),
                }
            }
            Term::Case(scrut, alts, _) => {
                let sv = self.eval(f1, mod_name, env, scrut);
                for alt in alts {
                    if let Some(arm) = alt.as_arm() {
                        let mut binds = Vec::new();
                        if match_pat(&arm.pat, &sv, &mut binds) {
                            let mut env1 = env.to_vec();
                            env1.extend(binds);
                            if let Some(g) = &arm.guard {
                                if self.eval(f1, mod_name, &env1, g) != RelVal::Bool(true) {
                                    continue;
                                }
                            }
                            return self.eval(f1, mod_name, &env1, &arm.body);
                        }
                    }
                }
                RelVal::Unit
            }
            Term::Let(decls, body, _) | Term::Letrec(decls, body, _) => {
                let env1 = self.bind_local_decls(f1, mod_name, env, decls);
                self.eval(f1, mod_name, &env1, body)
            }
            Term::Do { stmts, .. } => {
                let rows = self.eval_do_stmts(f1, mod_name, env, stmts);
                RelVal::List(rows)
            }
            Term::QuoteBlock { kind, body, span } => match (kind, body) {
                (QuoteKind::Decls, QuoteBody::Decls(ds)) => RelVal::DeclsAst(ds.clone()),
                (QuoteKind::Instance, QuoteBody::Instance(inst)) => {
                    RelVal::DeclsAst(vec![Decl::Instance((**inst).clone())])
                }
                (QuoteKind::Value, QuoteBody::Value(val)) => RelVal::DeclsAst(vec![Decl::Equation {
                    modifier: None,
                    eq: Arc::new(Equation {
                        attrs: Vec::new(),
                        name: Name::new("__quoted_val", *span),
                        pats: Vec::new(),
                        guard: None,
                        body: (**val).clone(),
                        locals: Vec::new(),
                        span: *span,
                    }),
                }]),
                _ => RelVal::DeclsAst(Vec::new()),
            },
            Term::App(_, _, _) => {
                let (head, args) = flatten_call(term);
                if let Some(hname) = head_var_name(head) {
                    if hname == "__cinch_local_query__" && args.len() == 1 {
                        return self.eval(f1, mod_name, env, args[0]);
                    }
                    if !env.iter().any(|(name, _)| name == &hname) {
                        if let Some(key) = self.values.get(mod_name).and_then(|sc| sc.get(&hname))
                            .filter(|key| self.query_defs.contains_key(*key))
                        {
                            let avs = args.iter().map(|a| self.eval(f1, mod_name, env, a)).collect();
                            return self.eval_query_call(f1, key, avs);
                        }
                    }
                }
                let mut cur = self.eval(f1, mod_name, env, head);
                for a in args {
                    let av = self.eval(f1, mod_name, env, a);
                    cur = self.apply_val(f1, mod_name, cur, av);
                }
                cur
            }
            _ => RelVal::Unit,
        }
    }

    fn eval_eq_body(&mut self, fuel: usize, mod_name: &str, env: &[(String, RelVal)], eq: &Equation) -> RelVal {
        let env1 = if eq.locals.is_empty() {
            env.to_vec()
        } else {
            self.bind_local_decls(fuel, mod_name, env, &eq.locals)
        };
        self.eval(fuel, mod_name, &env1, &eq.body)
    }

    fn bind_local_decls(
        &mut self,
        fuel: usize,
        mod_name: &str,
        env: &[(String, RelVal)],
        decls: &[LocalDecl],
    ) -> Vec<(String, RelVal)> {
        let mut env1 = env.to_vec();
        for ld in decls {
            match ld {
                LocalDecl::Eq { name, pats, body, .. } => {
                    let inner_body = match body {
                        Term::App(h, args, _)
                            if head_var_name(h).as_deref() == Some("__cinch_local_query__")
                                && args.len() == 1 =>
                        {
                            &args[0]
                        }
                        other => other,
                    };
                    let val = if pats.is_empty() {
                        self.eval(fuel, mod_name, &env1, inner_body)
                    } else {
                        RelVal::Closure {
                            pats: pats.clone(),
                            body: Box::new(inner_body.clone()),
                            env: env1.clone(),
                            mod_name: mod_name.to_string(),
                        }
                    };
                    env1.push((name.text.clone(), val));
                }
                LocalDecl::Bind { pat, body, .. } | LocalDecl::Lazy { pat, body, .. } => {
                    let v = self.eval(fuel, mod_name, &env1, body);
                    let mut binds = Vec::new();
                    if match_pat(pat, &v, &mut binds) {
                        env1.extend(binds);
                    }
                }
                LocalDecl::Sig { .. } => {}
            }
        }
        env1
    }

    fn eval_do_stmts(
        &mut self,
        fuel: usize,
        mod_name: &str,
        env: &[(String, RelVal)],
        stmts: &[DoStmt],
    ) -> Vec<RelVal> {
        if stmts.is_empty() || self.exhausted(fuel, Some(statement_span(&stmts[0])), "query statement") {
            return Vec::new();
        }
        match &stmts[0] {
            DoStmt::Bind { pat, term, .. } => {
                let sv = self.eval(fuel - 1, mod_name, env, term);
                let items = coerce_val_to_rows(sv);
                let mut out = Vec::new();
                for item in items {
                    let mut binds = Vec::new();
                    if match_pat(pat, &item, &mut binds) {
                        let mut env1 = env.to_vec();
                        env1.extend(binds);
                        for r in self.eval_do_stmts(fuel - 1, mod_name, &env1, &stmts[1..]) {
                            out.push(r);
                        }
                    }
                }
                out
            }
            DoStmt::Let { decls, .. } => {
                let env1 = self.bind_local_decls(fuel - 1, mod_name, env, decls);
                self.eval_do_stmts(fuel - 1, mod_name, &env1, &stmts[1..])
            }
            DoStmt::Expr { term, .. } => {
                let v = self.eval(fuel - 1, mod_name, env, term);
                let rows = coerce_val_to_rows(v);
                if stmts.len() == 1 {
                    rows
                } else if rows.is_empty() {
                    Vec::new()
                } else {
                    let mut out = Vec::new();
                    for _ in rows {
                        out.extend(self.eval_do_stmts(fuel - 1, mod_name, env, &stmts[1..]));
                    }
                    out
                }
            }
            _ => Vec::new(),
        }
    }

    /// Cycle-safe demand-driven tabulated evaluation of a compile-time `query` function.
    fn eval_query_call(&mut self, fuel: usize, qkey: &str, args: Vec<RelVal>) -> RelVal {
        let Some(qdef) = self.query_defs.get(qkey).cloned() else {
            return RelVal::List(Vec::new());
        };
        let cell = (qkey.to_string(), args);
        let init_bottom = match qdef.summary {
            QuerySummaryKind::Rel => RelVal::List(Vec::new()),
            _ => RelVal::Option(None),
        };
        if self.query_active.contains(&cell) {
            return self
                .query_memo
                .get(&cell)
                .cloned()
                .unwrap_or(init_bottom);
        }

        let is_outermost = self.query_active.is_empty();
        if !self.query_memo.contains_key(&cell) {
            self.query_memo.insert(cell.clone(), init_bottom);
        }

        if !is_outermost {
            self.query_active.insert(cell.clone());
            let next = self.eval_one_query_step(fuel, &qdef, &cell.1);
            self.query_active.remove(&cell);
            self.merge_query_memo(&qdef.summary, &cell, next);
            return self.query_memo.get(&cell).cloned().unwrap_or(RelVal::Unit);
        }

        // Outermost demand: iterate all demanded cells in `query_memo` to fixed point!
        for round in 1..=META_ROUND_LIMIT {
            let keys: Vec<(String, Vec<RelVal>)> = self.query_memo.keys().cloned().collect();
            let mut changed = false;
            let before = keys.len();
            for k in keys {
                let Some(qd) = self.query_defs.get(&k.0).cloned() else {
                    continue;
                };
                self.query_active.insert(k.clone());
                let cand = self.eval_one_query_step(fuel, &qd, &k.1);
                self.query_active.remove(&k);
                if self.merge_query_memo(&qd.summary, &k, cand) {
                    changed = true;
                }
            }
            if self.failure.is_some() || (!changed && self.query_memo.len() == before) {
                break;
            }
            if round == META_ROUND_LIMIT {
                self.failure.get_or_insert(Exhaustion::Rounds);
            }
        }
        self.query_memo.get(&cell).cloned().unwrap_or(RelVal::Unit)
    }

    fn eval_one_query_step(&mut self, fuel: usize, qdef: &QueryDefInfo, args: &[RelVal]) -> RelVal {
        let mut env = Vec::new();
        for (p, a) in qdef.pats.iter().zip(args.iter()) {
            let mut binds = Vec::new();
            if match_pat(p, a, &mut binds) {
                env.extend(binds);
            } else {
                return match qdef.summary {
                    QuerySummaryKind::Rel => RelVal::List(Vec::new()),
                    _ => RelVal::Option(None),
                };
            }
        }
        if !qdef.locals.is_empty() {
            env = self.bind_local_decls(fuel, &qdef.mod_name, &env, &qdef.locals);
        }
        self.eval(fuel, &qdef.mod_name, &env, &qdef.body)
    }

    fn merge_query_memo(
        &mut self,
        summary: &QuerySummaryKind,
        cell: &(String, Vec<RelVal>),
        cand: RelVal,
    ) -> bool {
        match summary {
            QuerySummaryKind::Rel => {
                let new_rows = coerce_val_to_rows(cand);
                let entry = self
                    .query_memo
                    .entry(cell.clone())
                    .or_insert_with(|| RelVal::List(Vec::new()));
                if let RelVal::List(cur) = entry {
                    let mut grew = false;
                    for r in new_rows {
                        if push_unique_val(cur, r) {
                            grew = true;
                        }
                    }
                    grew
                } else {
                    false
                }
            }
            QuerySummaryKind::Min => {
                let RelVal::Option(Some(nv)) = cand else {
                    return false;
                };
                match self.query_memo.get(cell) {
                    Some(RelVal::Option(Some(ov)))
                        if cmp_rel_val(&nv, ov) != std::cmp::Ordering::Less =>
                    {
                        false
                    }
                    _ => {
                        self.query_memo
                            .insert(cell.clone(), RelVal::Option(Some(nv)));
                        true
                    }
                }
            }
            QuerySummaryKind::Max => {
                let RelVal::Option(Some(nv)) = cand else {
                    return false;
                };
                match self.query_memo.get(cell) {
                    Some(RelVal::Option(Some(ov)))
                        if cmp_rel_val(&nv, ov) != std::cmp::Ordering::Greater =>
                    {
                        false
                    }
                    _ => {
                        self.query_memo
                            .insert(cell.clone(), RelVal::Option(Some(nv)));
                        true
                    }
                }
            }
            QuerySummaryKind::Fold | QuerySummaryKind::FoldWiden(_, _) => {
                let RelVal::Option(Some(nv)) = cand else {
                    return false;
                };
                match self.query_memo.get(cell) {
                    Some(RelVal::Option(Some(ov))) if *ov == nv => false,
                    _ => {
                        self.query_memo
                            .insert(cell.clone(), RelVal::Option(Some(nv)));
                        true
                    }
                }
            }
        }
    }

    fn apply_val(&mut self, fuel: usize, mod_name: &str, func: RelVal, arg: RelVal) -> RelVal {
        if self.exhausted(fuel, None, "function application") {
            return RelVal::Unit;
        }
        match func {
            RelVal::FieldGetter(col) => project_field(&arg, &col),
            RelVal::Con(cname, mut args) => {
                if last_seg(&cname) == "Some" && args.is_empty() {
                    return RelVal::Option(Some(Box::new(arg)));
                }
                if last_seg(&cname) == "ModulePath" && args.is_empty() {
                    if let RelVal::Str(s) = arg {
                        return RelVal::ModPath(s);
                    }
                }
                if last_seg(&cname) == "Span" && args.len() == 1 {
                    if let (RelVal::Int(l), RelVal::Int(c)) = (&args[0], &arg) {
                        return RelVal::SpanVal((*l).max(0) as u64, (*c).max(0) as u64);
                    }
                }
                args.push(arg);
                RelVal::Con(cname, args)
            }
            RelVal::Closure {
                pats,
                body,
                mut env,
                mod_name: cmod,
            } => {
                if pats.is_empty() {
                    return self.eval(fuel - 1, &cmod, &env, &body);
                }
                let mut binds = Vec::new();
                if !match_pat(&pats[0], &arg, &mut binds) {
                    return RelVal::Unit;
                }
                env.extend(binds);
                if pats.len() == 1 {
                    self.eval(fuel - 1, &cmod, &env, &body)
                } else {
                    RelVal::Closure {
                        pats: pats[1..].to_vec(),
                        body,
                        env,
                        mod_name: cmod,
                    }
                }
            }
            RelVal::Builtin(name, mut args) => {
                args.push(arg);
                self.eval_builtin(fuel - 1, mod_name, &name, args)
            }
            _ => RelVal::Unit,
        }
    }

    fn eval_builtin(
        &mut self,
        fuel: usize,
        mod_name: &str,
        name: &str,
        args: Vec<RelVal>,
    ) -> RelVal {
        if let Some(ufn_key) = name.strip_prefix("__userfn:") {
            if let Some(eqs) = self.fn_defs.get(ufn_key).cloned() {
                let arity = eqs.first().map(|e| e.pats.len()).unwrap_or(0);
                if args.len() < arity {
                    return RelVal::Builtin(name.to_string(), args);
                }
                let owner = ufn_key
                    .rsplit_once('/')
                    .map(|(m, _)| m)
                    .unwrap_or(mod_name);
                for eq in &eqs {
                    let mut binds = Vec::new();
                    let mut ok = true;
                    for (p, a) in eq.pats.iter().zip(args.iter()) {
                        if !match_pat(p, a, &mut binds) {
                            ok = false;
                            break;
                        }
                    }
                    if ok {
                        if let Some(g) = &eq.guard {
                            if self.eval(fuel, owner, &binds, g) != RelVal::Bool(true) {
                                continue;
                            }
                        }
                        let mut res = self.eval_eq_body(fuel, owner, &binds, eq);
                        for extra in &args[arity..] {
                            res = self.apply_val(fuel, mod_name, res, extra.clone());
                        }
                        return res;
                    }
                }
                return RelVal::Unit;
            }
        }

        let short = last_seg(name);
        match (short, args.as_slice()) {
            ("pure" | "singleton", [v]) => RelVal::List(vec![v.clone()]),
            ("empty", _) => RelVal::List(Vec::new()),
            ("guard", [RelVal::Bool(true)]) => RelVal::List(vec![RelVal::Unit]),
            ("guard", [RelVal::Bool(false)]) => RelVal::List(Vec::new()),
            ("into-query" | "each" | "from-list" | "to-list", [src]) => {
                RelVal::List(coerce_val_to_rows(src.clone()))
            }
            ("to-set", [src]) => {
                let mut dedup = Vec::new();
                for r in coerce_val_to_rows(src.clone()) {
                    push_unique_val(&mut dedup, r);
                }
                RelVal::List(dedup)
            }
            ("<>" | "union", [a, b]) => {
                if let (RelVal::Str(s1), RelVal::Str(s2)) = (a, b) {
                    return RelVal::Str(format!("{s1}{s2}"));
                }
                let mut out = coerce_val_to_rows(a.clone());
                out.extend(coerce_val_to_rows(b.clone()));
                RelVal::List(out)
            }
            ("by", [proj, want, src]) => {
                let rows = coerce_val_to_rows(src.clone());
                let mut out = Vec::new();
                for r in rows {
                    let pv = self.apply_val(fuel, mod_name, proj.clone(), r.clone());
                    if &pv == want {
                        out.push(r);
                    }
                }
                RelVal::List(out)
            }
            ("any?", [src]) => RelVal::Bool(!coerce_val_to_rows(src.clone()).is_empty()),
            ("none?", [src]) => RelVal::Bool(coerce_val_to_rows(src.clone()).is_empty()),
            ("member", [want, src]) if name == "data/table/member" => {
                RelVal::Bool(coerce_val_to_rows(src.clone()).contains(want))
            }
            ("count", [src]) => {
                let mut distinct = Vec::new();
                for row in coerce_val_to_rows(src.clone()) {
                    push_unique_val(&mut distinct, row);
                }
                RelVal::Int(distinct.len() as i128)
            }
            ("length" | "length-nat", [src]) => {
                RelVal::Int(coerce_val_to_rows(src.clone()).len() as i128)
            }
            ("one", [src]) => {
                let rows = coerce_val_to_rows(src.clone());
                RelVal::Option(rows.into_iter().next().map(Box::new))
            }
            ("min", [src]) => {
                let rows = coerce_val_to_rows(src.clone());
                let best = rows
                    .into_iter()
                    .min_by(|a, b| cmp_rel_val(a, b));
                RelVal::Option(best.map(Box::new))
            }
            ("max", [src]) => {
                let rows = coerce_val_to_rows(src.clone());
                let best = rows
                    .into_iter()
                    .max_by(|a, b| cmp_rel_val(a, b));
                RelVal::Option(best.map(Box::new))
            }
            ("group-by", [kfn, src]) => {
                let rows = coerce_val_to_rows(src.clone());
                let mut groups: Vec<(RelVal, Vec<RelVal>)> = Vec::new();
                for r in rows {
                    let kv = self.apply_val(fuel, mod_name, kfn.clone(), r.clone());
                    if let Some((_, bucket)) = groups.iter_mut().find(|(gk, _)| gk == &kv) {
                        bucket.push(r);
                    } else {
                        groups.push((kv, vec![r]));
                    }
                }
                groups.sort_by(|(a, _), (b, _)| cmp_rel_val(a, b));
                RelVal::List(
                    groups
                        .into_iter()
                        .map(|(k, vs)| RelVal::Tuple(vec![k, RelVal::List(vs)]))
                        .collect(),
                )
            }
            ("sort-by", [kfn, src]) => {
                let rows = coerce_val_to_rows(src.clone());
                let mut keyed: Vec<(RelVal, RelVal)> = rows
                    .into_iter()
                    .map(|r| {
                        let kv = self.apply_val(fuel, mod_name, kfn.clone(), r.clone());
                        (kv, r)
                    })
                    .collect();
                keyed.sort_by(|(ka, _), (kb, _)| cmp_rel_val(ka, kb));
                RelVal::List(keyed.into_iter().map(|(_, r)| r).collect())
            }
            ("not", [RelVal::Bool(b)]) => RelVal::Bool(!b),
            ("==", [a, b]) => RelVal::Bool(a == b),
            ("/=", [a, b]) => RelVal::Bool(a != b),
            ("<", [a, b]) => RelVal::Bool(cmp_rel_val(a, b) == std::cmp::Ordering::Less),
            ("<=", [a, b]) => RelVal::Bool(cmp_rel_val(a, b) != std::cmp::Ordering::Greater),
            (">", [a, b]) => RelVal::Bool(cmp_rel_val(a, b) == std::cmp::Ordering::Greater),
            (">=", [a, b]) => RelVal::Bool(cmp_rel_val(a, b) != std::cmp::Ordering::Less),
            ("+", [RelVal::Int(a), RelVal::Int(b)]) => RelVal::Int(a + b),
            ("-", [RelVal::Int(a), RelVal::Int(b)]) => RelVal::Int(a - b),
            ("*", [RelVal::Int(a), RelVal::Int(b)]) => RelVal::Int(a * b),
            (":", [x, RelVal::List(xs)]) => {
                let mut v = Vec::with_capacity(xs.len() + 1);
                v.push(x.clone());
                v.extend(xs.iter().cloned());
                RelVal::List(v)
            }
            ("fst", [RelVal::Tuple(xs)]) if xs.len() >= 2 => xs[0].clone(),
            ("snd", [RelVal::Tuple(xs)]) if xs.len() >= 2 => xs[1].clone(),
            ("map", [f, RelVal::List(xs) | RelVal::ProvList(_, xs) | RelVal::TotalTbl(_, xs)]) => {
                let mapped = xs
                    .iter()
                    .map(|x| self.apply_val(fuel, mod_name, f.clone(), x.clone()))
                    .collect();
                RelVal::List(mapped)
            }
            ("filter", [f, RelVal::List(xs) | RelVal::ProvList(_, xs) | RelVal::TotalTbl(_, xs)]) => {
                let mut out = Vec::new();
                for x in xs {
                    if self.apply_val(fuel, mod_name, f.clone(), x.clone()) == RelVal::Bool(true) {
                        out.push(x.clone());
                    }
                }
                RelVal::List(out)
            }
            ("elem", [needle, RelVal::List(xs) | RelVal::ProvList(_, xs) | RelVal::TotalTbl(_, xs)]) => {
                RelVal::Bool(xs.iter().any(|x| x == needle))
            }
            ("reverse", [RelVal::List(xs) | RelVal::ProvList(_, xs) | RelVal::TotalTbl(_, xs)]) => {
                let mut r = xs.clone();
                r.reverse();
                RelVal::List(r)
            }
            ("open-equiv", []) => RelVal::List(Vec::new()),
            ("equiv-from-pairs", [src]) => {
                let mut uf = RelEquivUf::from_rows(&coerce_val_to_rows(src.clone()));
                RelVal::List(uf.canonical_pairs())
            }
            ("equiv-rep", [x, tbl]) => {
                let mut uf = RelEquivUf::from_rows(&coerce_val_to_rows(tbl.clone()));
                uf.rep_of(x)
            }
            ("same-equiv?", [a, b, tbl]) => {
                let mut uf = RelEquivUf::from_rows(&coerce_val_to_rows(tbl.clone()));
                RelVal::Bool(uf.same_equiv(a, b))
            }
            ("equiv-classes", [tbl]) => {
                let mut uf = RelEquivUf::from_rows(&coerce_val_to_rows(tbl.clone()));
                RelVal::List(uf.classes())
            }
            ("close-total", [proj, src]) => {
                let rows = coerce_val_to_rows(src.clone());
                let keys = rows
                    .iter()
                    .map(|r| self.apply_val(fuel, mod_name, proj.clone(), r.clone()))
                    .collect();
                RelVal::TotalTbl(keys, rows)
            }
            ("lookup-total", [k, RelVal::TotalTbl(keys, rows)]) => keys
                .iter()
                .position(|ek| ek == k)
                .and_then(|idx| rows.get(idx).cloned())
                .unwrap_or(RelVal::Unit),
            ("total-to-table" | "total-rows-list", [src]) => {
                RelVal::List(coerce_val_to_rows(src.clone()))
            }
            ("total-size", [src]) => RelVal::Int(coerce_val_to_rows(src.clone()).len() as i128),
            ("labeled", [_, q]) => q.clone(),
            ("explain", [goal, RelVal::ProvList(tk, _)]) => self
                .prov
                .map(|p| p.explain_table_fact(tk, goal))
                .unwrap_or(RelVal::Option(None)),
            ("explain", [_, _]) => RelVal::Option(None),
            ("trace-steps", [goal, RelVal::ProvList(tk, _)]) => RelVal::List(
                self.prov
                    .map(|p| p.trace_table_fact(tk, goal))
                    .unwrap_or_default(),
            ),
            ("trace-steps", [_, _]) => RelVal::List(Vec::new()),
            ("explain-all", [RelVal::ProvList(tk, rows)]) => {
                let traces = match self.prov {
                    Some(p) => rows
                        .iter()
                        .filter_map(|g| match p.explain_table_fact(tk, g) {
                            RelVal::Option(Some(tr)) => Some(*tr),
                            _ => None,
                        })
                        .collect(),
                    None => Vec::new(),
                };
                RelVal::List(traces)
            }
            ("explain-all", [_]) => RelVal::List(Vec::new()),
            ("error", [RelVal::Str(code), sp_val, RelVal::Str(msg)]) => RelVal::Record {
                con: Some("CompilerDiagnostic".into()),
                fields: vec![
                    ("severity".into(), RelVal::Con("Error".into(), Vec::new())),
                    ("code".into(), RelVal::Str(code.clone())),
                    ("span".into(), sp_val.clone()),
                    ("message".into(), RelVal::Str(msg.clone())),
                    ("notes".into(), RelVal::List(Vec::new())),
                    ("code_flow".into(), RelVal::List(Vec::new())),
                ],
            },
            ("warning" | "warn", [RelVal::Str(code), sp_val, RelVal::Str(msg)]) => RelVal::Record {
                con: Some("CompilerDiagnostic".into()),
                fields: vec![
                    ("severity".into(), RelVal::Con("Warning".into(), Vec::new())),
                    ("code".into(), RelVal::Str(code.clone())),
                    ("span".into(), sp_val.clone()),
                    ("message".into(), RelVal::Str(msg.clone())),
                    ("notes".into(), RelVal::List(Vec::new())),
                    ("code_flow".into(), RelVal::List(Vec::new())),
                ],
            },
            ("note", [sp_val, RelVal::Str(nmsg), RelVal::Record { con, fields }]) => {
                let mut fs = fields.clone();
                let item = RelVal::Tuple(vec![sp_val.clone(), RelVal::Str(nmsg.clone())]);
                if let Some((_, RelVal::List(ns))) = fs.iter_mut().find(|(k, _)| k == "notes") {
                    ns.push(item);
                } else {
                    fs.push(("notes".into(), RelVal::List(vec![item])));
                }
                RelVal::Record {
                    con: con.clone(),
                    fields: fs,
                }
            }
            ("notes", [ ns_val, RelVal::Record { con, fields }]) => {
                let mut fs = fields.clone();
                let more = coerce_val_to_rows(ns_val.clone());
                if let Some((_, RelVal::List(ns))) = fs.iter_mut().find(|(k, _)| k == "notes") {
                    ns.extend(more);
                } else {
                    fs.push(("notes".into(), RelVal::List(more)));
                }
                RelVal::Record {
                    con: con.clone(),
                    fields: fs,
                }
            }
            ("path", [ps_val, RelVal::Record { con, fields }]) => {
                let mut fs = fields.clone();
                let more = coerce_val_to_rows(ps_val.clone());
                if let Some((_, RelVal::List(cs))) = fs.iter_mut().find(|(k, _)| k == "code_flow") {
                    cs.extend(more);
                } else {
                    fs.push(("code_flow".into(), RelVal::List(more)));
                }
                RelVal::Record {
                    con: con.clone(),
                    fields: fs,
                }
            }
            (
                "foreign-key" | "check-foreign-key",
                [RelVal::Str(code), span_fn, children, child_fk, parents, parent_pk],
            ) => {
                let child_rows = coerce_val_to_rows(children.clone());
                let parent_rows = coerce_val_to_rows(parents.clone());
                let mut parent_keys = Vec::with_capacity(parent_rows.len());
                for pr in &parent_rows {
                    parent_keys.push(self.apply_val(fuel, mod_name, parent_pk.clone(), pr.clone()));
                }
                let mut out_diags = Vec::new();
                for cr in child_rows {
                    let fk = self.apply_val(fuel, mod_name, child_fk.clone(), cr.clone());
                    if !parent_keys.iter().any(|pk| pk == &fk) {
                        let sp_rv = self.apply_val(fuel, mod_name, span_fn.clone(), cr);
                        out_diags.push(RelVal::Record {
                            con: Some("CompilerDiagnostic".into()),
                            fields: vec![
                                ("severity".into(), RelVal::Con("Error".into(), Vec::new())),
                                ("code".into(), RelVal::Str(code.clone())),
                                ("span".into(), sp_rv),
                                (
                                    "message".into(),
                                    RelVal::Str(format!(
                                        "dangling foreign key reference `{}` ({code})",
                                        render_rel_val(&fk)
                                    )),
                                ),
                                ("notes".into(), RelVal::List(Vec::new())),
                                ("code_flow".into(), RelVal::List(Vec::new())),
                            ],
                        });
                    }
                }
                RelVal::List(out_diags)
            }
            _ => RelVal::Builtin(name.to_string(), args),
        }
    }
}

#[derive(Clone)]
struct TrackedEnv {
    vars: Vec<(String, RelVal)>,
    pids: Vec<usize>,
    label: String,
}

fn is_stdlib_op_in_scope(
    values: &HashMap<String, ValueScope>,
    mod_name: &str,
    vars: &[(String, RelVal)],
    raw: &str,
    expected_key: &str,
) -> bool {
    if !raw.contains('/') && vars.iter().any(|(k, _)| k == raw) {
        return false;
    }
    if let Some(def) = values.get(mod_name).and_then(|sc| sc.get(raw)) {
        return def == expected_key;
    }
    false
}

fn extract_source_rel_key_term(
    values: &HashMap<String, ValueScope>,
    mod_name: &str,
    vars: &[(String, RelVal)],
    resolve_rel: &dyn Fn(&str) -> Option<String>,
    term: &Term,
) -> Option<String> {
    match term {
        Term::Var(vp) => {
            if vp.quals.is_empty() && vars.iter().any(|(k, _)| k == &vp.name.text) {
                None
            } else {
                resolve_rel(&var_path_string(vp))
            }
        }
        _ => {
            let (head, args) = flatten_call(term);
            let hname = head_var_name(head)?;
            match args.as_slice() {
                [_, _, src]
                    if is_stdlib_op_in_scope(values, mod_name, vars, &hname, "data/query/by") =>
                {
                    extract_source_rel_key_term(values, mod_name, vars, resolve_rel, src)
                }
                [src]
                    if is_stdlib_op_in_scope(
                        values,
                        mod_name,
                        vars,
                        &hname,
                        "data/query/into-query",
                    ) || is_stdlib_op_in_scope(
                        values,
                        mod_name,
                        vars,
                        &hname,
                        "data/query/each",
                    ) || is_stdlib_op_in_scope(
                        values,
                        mod_name,
                        vars,
                        &hname,
                        "data/query/to-list",
                    ) || is_stdlib_op_in_scope(
                        values,
                        mod_name,
                        vars,
                        &hname,
                        "data/table/total-to-table",
                    ) =>
                {
                    extract_source_rel_key_term(values, mod_name, vars, resolve_rel, src)
                }
                [_, src]
                    if is_stdlib_op_in_scope(
                        values,
                        mod_name,
                        vars,
                        &hname,
                        "data/query/labeled",
                    ) =>
                {
                    extract_source_rel_key_term(values, mod_name, vars, resolve_rel, src)
                }
                _ => None,
            }
        }
    }
}

#[crate::grows_stack]
fn eval_tracked_rows(
    fuel: usize,
    ecx: &mut EvalCtx<'_>,
    mod_name: &str,
    resolve_rel: &dyn Fn(&str) -> Option<String>,
    prov: &RelProvenanceStore,
    default_lbl: &str,
    tenvs: &[TrackedEnv],
    term: &Term,
) -> Vec<(RelVal, String, Vec<usize>)> {
    if ecx.exhausted(fuel, Some(term.span()), "tracked rows") {
        return Vec::new();
    }
    let f1 = fuel - 1;
    let svars: &[(String, RelVal)] = tenvs.first().map_or(&[], |te| te.vars.as_slice());
    let (head, args) = flatten_call(term);
    if let Some(hname) = head_var_name(head) {
        let is_union = last_seg(&hname) == "<>"
            || is_stdlib_op_in_scope(ecx.values, mod_name, svars, &hname, "data/query/union");
        if is_union && args.len() == 2 {
            let mut left =
                eval_tracked_rows(f1, ecx, mod_name, resolve_rel, prov, default_lbl, tenvs, args[0]);
            left.extend(eval_tracked_rows(
                f1,
                ecx,
                mod_name,
                resolve_rel,
                prov,
                default_lbl,
                tenvs,
                args[1],
            ));
            return left;
        }
        if is_stdlib_op_in_scope(ecx.values, mod_name, svars, &hname, "data/query/labeled")
            && args.len() == 2
        {
            if let Term::Str(lbl, _) = args[0] {
                let tagged: Vec<TrackedEnv> = tenvs
                    .iter()
                    .map(|te| TrackedEnv {
                        vars: te.vars.clone(),
                        pids: te.pids.clone(),
                        label: lbl.clone(),
                    })
                    .collect();
                return eval_tracked_rows(
                    f1,
                    ecx,
                    mod_name,
                    resolve_rel,
                    prov,
                    lbl,
                    &tagged,
                    args[1],
                );
            }
        }
    }
    if let Term::Do { stmts, .. } = term {
        return eval_tracked_do(f1, ecx, mod_name, resolve_rel, prov, default_lbl, tenvs, stmts);
    }

    let mut out = Vec::new();
    for te in tenvs {
        let src_opt = extract_source_rel_key_term(ecx.values, mod_name, &te.vars, resolve_rel, term);
        let rv = ecx.eval(f1, mod_name, &te.vars, term);
        let vals = coerce_val_to_rows(rv);
        let lbl = if !te.label.is_empty() {
            te.label.clone()
        } else {
            default_lbl.to_string()
        };
        for v in vals {
            let mut pids = te.pids.clone();
            if let Some(sk) = &src_opt {
                if let Some(fid) = prov.lookup_fact_id(sk, &v) {
                    if !pids.contains(&fid) {
                        pids.push(fid);
                    }
                }
            }
            out.push((v, lbl.clone(), pids));
        }
    }
    out
}

#[crate::grows_stack]
fn eval_tracked_do(
    fuel: usize,
    ecx: &mut EvalCtx<'_>,
    mod_name: &str,
    resolve_rel: &dyn Fn(&str) -> Option<String>,
    prov: &RelProvenanceStore,
    default_lbl: &str,
    tenvs: &[TrackedEnv],
    stmts: &[DoStmt],
) -> Vec<(RelVal, String, Vec<usize>)> {
    if stmts.is_empty() || ecx.exhausted(fuel, Some(statement_span(&stmts[0])), "tracked statement") {
        return Vec::new();
    }
    if stmts.len() == 1 {
        if let DoStmt::Expr { term: tail_e, .. } = &stmts[0] {
            return eval_tracked_rows(
                fuel - 1,
                ecx,
                mod_name,
                resolve_rel,
                prov,
                default_lbl,
                tenvs,
                tail_e,
            );
        }
        return Vec::new();
    }

    match &stmts[0] {
        DoStmt::Bind { pat, term, .. } => {
            let mut next_tenvs = Vec::new();
            for te in tenvs {
                let src_opt =
                    extract_source_rel_key_term(ecx.values, mod_name, &te.vars, resolve_rel, term);
                let sv = ecx.eval(fuel - 1, mod_name, &te.vars, term);
                for item in coerce_val_to_rows(sv) {
                    let mut binds = Vec::new();
                    if match_pat(pat, &item, &mut binds) {
                        let mut vars1 = te.vars.clone();
                        vars1.extend(binds);
                        let mut pids1 = te.pids.clone();
                        if let Some(sk) = &src_opt {
                            if let Some(fid) = prov.lookup_fact_id(sk, &item) {
                                if !pids1.contains(&fid) {
                                    pids1.push(fid);
                                }
                            }
                        }
                        next_tenvs.push(TrackedEnv {
                            vars: vars1,
                            pids: pids1,
                            label: te.label.clone(),
                        });
                    }
                }
            }
            eval_tracked_do(
                fuel - 1,
                ecx,
                mod_name,
                resolve_rel,
                prov,
                default_lbl,
                &next_tenvs,
                &stmts[1..],
            )
        }
        DoStmt::Let { decls, .. } => {
            let next_tenvs: Vec<TrackedEnv> = tenvs
                .iter()
                .map(|te| TrackedEnv {
                    vars: ecx.bind_local_decls(fuel - 1, mod_name, &te.vars, decls),
                    pids: te.pids.clone(),
                    label: te.label.clone(),
                })
                .collect();
            eval_tracked_do(
                fuel - 1,
                ecx,
                mod_name,
                resolve_rel,
                prov,
                default_lbl,
                &next_tenvs,
                &stmts[1..],
            )
        }
        DoStmt::Expr { term, .. } => {
            let mut next_tenvs = Vec::new();
            for te in tenvs {
                let v = ecx.eval(fuel - 1, mod_name, &te.vars, term);
                let rows = coerce_val_to_rows(v);
                for _ in rows {
                    next_tenvs.push(te.clone());
                }
            }
            if next_tenvs.is_empty() {
                Vec::new()
            } else {
                eval_tracked_do(
                    fuel - 1,
                    ecx,
                    mod_name,
                    resolve_rel,
                    prov,
                    default_lbl,
                    &next_tenvs,
                    &stmts[1..],
                )
            }
        }
        _ => Vec::new(),
    }
}

fn coerce_val_to_rows(v: RelVal) -> Vec<RelVal> {
    match v {
        RelVal::List(xs) | RelVal::ProvList(_, xs) | RelVal::TotalTbl(_, xs) => xs,
        RelVal::Option(Some(x)) => vec![*x],
        RelVal::Option(None) => Vec::new(),
        _ => Vec::new(),
    }
}

fn project_field(v: &RelVal, field: &str) -> RelVal {
    if let RelVal::Record { fields, .. } = v {
        if let Some((_, fv)) = fields.iter().find(|(k, _)| k == field) {
            return fv.clone();
        }
    }
    RelVal::Unit
}

fn match_pat(pat: &Pat, val: &RelVal, binds: &mut Vec<(String, RelVal)>) -> bool {
    match pat {
        Pat::Wild(_) => true,
        Pat::Unit(_) => matches!(val, RelVal::Unit),
        Pat::Var(n, _) => {
            if n.text != "_" {
                binds.push((n.text.clone(), val.clone()));
            }
            true
        }
        Pat::As(n, inner, _) => {
            binds.push((n.text.clone(), val.clone()));
            match_pat(inner, val, binds)
        }
        Pat::Int(d, _) => d
            .replace('_', "")
            .parse::<i128>()
            .is_ok_and(|n| val == &RelVal::Int(n)),
        Pat::Str(s, _) => matches!(val, RelVal::Str(vs) if vs == s),
        Pat::Sym(s, _) => matches!(val, RelVal::Sym(vs) if vs == s),
        Pat::Tuple(ps, _) => match val {
            RelVal::Tuple(vs) if ps.len() == vs.len() => ps
                .iter()
                .zip(vs.iter())
                .all(|(p, v)| match_pat(p, v, binds)),
            _ => false,
        },
        Pat::List(ps, _) => match val {
            RelVal::List(vs) | RelVal::ProvList(_, vs) if ps.len() == vs.len() => ps
                .iter()
                .zip(vs.iter())
                .all(|(p, v)| match_pat(p, v, binds)),
            _ => false,
        },
        Pat::Cons(hp, tp, _) => match val {
            RelVal::List(vs) | RelVal::ProvList(_, vs) if !vs.is_empty() => {
                match_pat(hp, &vs[0], binds)
                    && match_pat(tp, &RelVal::List(vs[1..].to_vec()), binds)
            }
            _ => false,
        },
        Pat::Con(cp, ps, _) => {
            let cp_str = con_path_string(cp);
            let cname = last_seg(&cp_str);
            match (cname, val) {
                ("True", RelVal::Bool(true)) | ("False", RelVal::Bool(false)) => ps.is_empty(),
                ("None", RelVal::Option(None)) => ps.is_empty(),
                ("Some", RelVal::Option(Some(inner))) if ps.len() == 1 => {
                    match_pat(&ps[0], inner, binds)
                }
                ("Nil", RelVal::List(vs) | RelVal::ProvList(_, vs)) => {
                    ps.is_empty() && vs.is_empty()
                }
                (_, RelVal::Con(vc, vargs)) => {
                    last_seg(vc) == cname
                        && ps.len() == vargs.len()
                        && ps
                            .iter()
                            .zip(vargs.iter())
                            .all(|(p, v)| match_pat(p, v, binds))
                }
                _ => false,
            }
        }
        Pat::Record { fields, .. } => match val {
            RelVal::Record { fields: vfs, .. } => fields.iter().all(|pf| match pf {
                PatRecordField::Field(fnm, sub_opt) => {
                    let Some((_, fv)) = vfs.iter().find(|(k, _)| k == &fnm.text) else {
                        return false;
                    };
                    match sub_opt {
                        Some(sp) => match_pat(sp, fv, binds),
                        None => {
                            binds.push((fnm.text.clone(), fv.clone()));
                            true
                        }
                    }
                }
                PatRecordField::Splice(_, _) => false,
            }),
            _ => false,
        },
        Pat::Splice(_, _) => false,
    }
}

// ---------------------------------------------------------------------------
// 5. Reflection Table Population & JSON Table Loading
// ---------------------------------------------------------------------------

fn populate_meta_reflection(modules: &[Module], store: &mut BTreeMap<String, Vec<RelVal>>) {
    for ex in META_TABLES_EXPORTS {
        store.entry(canon_meta_table(ex)).or_default();
    }
    for m in modules {
        if is_stdlib_rel_mod(&m.name.text) {
            continue;
        }
        let mname = &m.name.text;
        let exports = collect_rel_module_exports(&m.decls);
        let mrow = RelVal::Record {
            con: Some("MetaModules".into()),
            fields: vec![
                ("path".into(), RelVal::ModPath(mname.clone())),
                ("exports".into(), RelVal::List(exports)),
                (
                    "span".into(),
                    RelVal::SpanVal(m.span.line() as u64, m.span.col() as u64),
                ),
            ],
        };
        push_unique_val(store.entry(canon_meta_table("modules")).or_default(), mrow);
        populate_decl_reflection(mname, &m.decls, store);
    }
}

fn collect_rel_module_exports(decls: &[Decl]) -> Vec<RelVal> {
    let mut type_members: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut has_export = false;
    fn scan_types(ds: &[Decl], tm: &mut BTreeMap<String, Vec<String>>, has_exp: &mut bool) {
        for d in ds {
            match d {
                Decl::Attributed { inner, .. } => {
                    scan_types(std::slice::from_ref(inner), tm, has_exp);
                }
                Decl::Export(_) => *has_exp = true,
                Decl::Data(dd) => {
                    let ms = match &dd.body {
                        DataBody::Ctors(cs) => cs.iter().map(|c| c.name.text.clone()).collect(),
                        DataBody::Record { fields, .. } => fields
                            .iter()
                            .filter_map(|f| f.as_field().map(|fi| fi.name.text.clone()))
                            .collect(),
                    };
                    tm.insert(dd.name.text.clone(), ms);
                }
                _ => {}
            }
        }
    }
    scan_types(decls, &mut type_members, &mut has_export);
    let mut out: Vec<String> = Vec::new();
    let mut push = |s: String| {
        if !out.contains(&s) {
            out.push(s);
        }
    };
    if has_export {
        fn walk_exp(
            ds: &[Decl],
            tm: &BTreeMap<String, Vec<String>>,
            push: &mut dyn FnMut(String),
        ) {
            for d in ds {
                match d {
                    Decl::Attributed { inner, .. } => {
                        walk_exp(std::slice::from_ref(inner), tm, push);
                    }
                    Decl::Export(items) => {
                        for item in &items.items {
                            match item {
                                crate::ast::ExportItem::Name(n) => push(n.text.clone()),
                                crate::ast::ExportItem::Member(p) => {
                                    if let Some(last) = p.parts().last() {
                                        push((*last).to_string());
                                    }
                                }
                                crate::ast::ExportItem::Full(p) => {
                                    if let Some(last) = p.parts().last() {
                                        let n = (*last).to_string();
                                        push(n.clone());
                                        push(format!("{n}(..)"));
                                        if let Some(ms) = tm.get(&n) {
                                            for m in ms {
                                                push(m.clone());
                                            }
                                        }
                                    }
                                }
                                crate::ast::ExportItem::Module(_) => {}
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        walk_exp(decls, &type_members, &mut push);
    } else {
        fn walk_all(
            ds: &[Decl],
            tm: &BTreeMap<String, Vec<String>>,
            push: &mut dyn FnMut(String),
        ) {
            for d in ds {
                match d {
                    Decl::Attributed { inner, .. } => {
                        walk_all(std::slice::from_ref(inner), tm, push);
                    }
                    Decl::Data(dd) => {
                        let n = dd.name.text.clone();
                        push(n.clone());
                        push(format!("{n}(..)"));
                        if let Some(ms) = tm.get(&n) {
                            for m in ms {
                                push(m.clone());
                            }
                        }
                    }
                    Decl::OpaqueType(o) => push(o.name.text.clone()),
                    Decl::ValueSig { name, .. } => push(name.text.clone()),
                    Decl::Equation { eq, .. } => push(eq.name.text.clone()),
                    _ => {}
                }
            }
        }
        walk_all(decls, &type_members, &mut push);
    }
    out.into_iter().map(RelVal::Sym).collect()
}

fn populate_decl_reflection(
    mname: &str,
    decls: &[Decl],
    store: &mut BTreeMap<String, Vec<RelVal>>,
) {
    for d in decls {
        match d {
            Decl::Attributed { inner, .. } => {
                populate_decl_reflection(mname, std::slice::from_ref(inner), store);
            }
            Decl::Data(dd) => {
                let sym = format!("{mname}/{}", dd.name.text);
                let kind = match &dd.body {
                    DataBody::Record { .. } => "record",
                    DataBody::Ctors(_) => "data",
                };
                let trow = RelVal::Record {
                    con: Some("MetaTypes".into()),
                    fields: vec![
                        ("symbol".into(), RelVal::Sym(sym.clone())),
                        ("module".into(), RelVal::ModPath(mname.to_string())),
                        ("name".into(), RelVal::Str(dd.name.text.clone())),
                        ("kind".into(), RelVal::Str(kind.into())),
                        (
                            "arity".into(),
                            RelVal::Nat(dd.params.len() as u128),
                        ),
                        (
                            "span".into(),
                            RelVal::SpanVal(dd.span.line() as u64, dd.span.col() as u64),
                        ),
                    ],
                };
                push_unique_val(store.entry(canon_meta_table("types")).or_default(), trow);
                match &dd.body {
                    DataBody::Record { fields, .. } => {
                        for (idx, fd) in fields.iter().enumerate() {
                            if let Some(fi) = fd.as_field() {
                                let frow = RelVal::Record {
                                    con: Some("MetaFields".into()),
                                    fields: vec![
                                        ("parent".into(), RelVal::Sym(sym.clone())),
                                        ("name".into(), RelVal::Str(fi.name.text.clone())),
                                        ("index".into(), RelVal::Nat(idx as u128)),
                                        (
                                            "span".into(),
                                            RelVal::SpanVal(
                                                fi.span.line() as u64,
                                                fi.span.col() as u64,
                                            ),
                                        ),
                                    ],
                                };
                                push_unique_val(
                                    store.entry(canon_meta_table("fields")).or_default(),
                                    frow,
                                );
                            }
                        }
                    }
                    DataBody::Ctors(ctors) => {
                        for (idx, c) in ctors.iter().enumerate() {
                            let crow = RelVal::Record {
                                con: Some("MetaCtors".into()),
                                fields: vec![
                                    ("parent".into(), RelVal::Sym(sym.clone())),
                                    (
                                        "symbol".into(),
                                        RelVal::Sym(format!("{mname}/{}", c.name.text)),
                                    ),
                                    ("name".into(), RelVal::Str(c.name.text.clone())),
                                    ("index".into(), RelVal::Nat(idx as u128)),
                                    (
                                        "span".into(),
                                        RelVal::SpanVal(
                                            c.span.line() as u64,
                                            c.span.col() as u64,
                                        ),
                                    ),
                                ],
                            };
                            push_unique_val(
                                store.entry(canon_meta_table("ctors")).or_default(),
                                crow,
                            );
                        }
                    }
                }
            }
            Decl::Equation { eq, .. } => {
                let sym = format!("{mname}/{}", eq.name.text);
                let frow = RelVal::Record {
                    con: Some("MetaFunctions".into()),
                    fields: vec![
                        ("symbol".into(), RelVal::Sym(sym)),
                        ("module".into(), RelVal::ModPath(mname.to_string())),
                        ("name".into(), RelVal::Str(eq.name.text.clone())),
                        (
                            "span".into(),
                            RelVal::SpanVal(eq.span.line() as u64, eq.span.col() as u64),
                        ),
                    ],
                };
                push_unique_val(
                    store.entry(canon_meta_table("functions")).or_default(),
                    frow,
                );
            }
            _ => {}
        }
    }
}

fn json_to_rel_val(j: &serde_json::Value) -> RelVal {
    match j {
        serde_json::Value::Null => RelVal::Option(None),
        serde_json::Value::Bool(b) => RelVal::Bool(*b),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                RelVal::Int(i as i128)
            } else if let Some(u) = n.as_u64() {
                RelVal::Int(u as i128)
            } else {
                RelVal::Int(0)
            }
        }
        serde_json::Value::String(s) => RelVal::Str(s.clone()),
        serde_json::Value::Array(arr) => RelVal::List(arr.iter().map(json_to_rel_val).collect()),
        serde_json::Value::Object(obj) => RelVal::Record {
            con: None,
            fields: obj
                .iter()
                .map(|(k, v)| (k.clone(), json_to_rel_val(v)))
                .collect(),
        },
    }
}

fn load_json_table_rows(
    scx: &StagingCx,
    mod_name: &str,
    rel_path: &str,
    sp: Span,
) -> Result<Vec<RelVal>> {
    let mut candidates = Vec::new();
    if let Some(src_file) = scx.files.get(mod_name) {
        if let Some(parent) = Path::new(src_file).parent() {
            candidates.push(parent.join(rel_path));
        }
    }
    candidates.push(scx.workdir.join(rel_path));
    candidates.push(Path::new(rel_path).to_path_buf());

    for cand in &candidates {
        if let Ok(bytes) = std::fs::read(cand) {
            let parsed: serde_json::Value = serde_json::from_slice(&bytes).map_err(|e| {
                Error::at(
                    sp,
                    format!("table/from-json `{rel_path}`: invalid JSON: {e}"),
                )
            })?;
            let serde_json::Value::Array(items) = parsed else {
                return Err(Error::at(
                    sp,
                    format!("table/from-json `{rel_path}`: top-level JSON value must be an array"),
                ));
            };
            return Ok(items.iter().map(json_to_rel_val).collect());
        }
    }
    Err(Error::at(
        sp,
        format!("table/from-json: cannot read `{rel_path}`"),
    ))
}

// ---------------------------------------------------------------------------
// 6. Explicit index probes and runtime query lowering
// ---------------------------------------------------------------------------

fn extract_bound_proj_term(binder: &str, term: &Term) -> Option<String> {
    match term {
        Term::Proj(base, field, _) => {
            if let Term::Var(vp) = base.as_ref() {
                if vp.quals.is_empty() && vp.name.text == binder {
                    return Some(field.text.clone());
                }
            }
            None
        }
        Term::App(head, args, _) if args.len() == 1 => {
            if let (Term::Optic(segs, _), Term::Var(vp)) = (head.as_ref(), &args[0]) {
                if let [OpticSeg::Field(n)] = segs.as_slice() {
                    if vp.quals.is_empty() && vp.name.text == binder {
                        return Some(n.text.clone());
                    }
                }
            }
            None
        }
        _ => None,
    }
}

fn extract_field_getter(term: &Term) -> Option<String> {
    match term {
        Term::Optic(segs, _) => match segs.as_slice() {
            [OpticSeg::Field(n)] => Some(n.text.clone()),
            _ => None,
        },
        Term::Lam(pats, body, _) if pats.len() == 1 => {
            if let Pat::Var(v, _) = &pats[0] {
                return extract_bound_proj_term(&v.text, body);
            }
            None
        }
        _ => None,
    }
}

fn extract_pair_field_getters(term: &Term) -> Option<(String, String)> {
    if let Term::Lam(pats, body, _) = term {
        if pats.len() == 1 {
            if let (Pat::Var(v, _), Term::Tuple(items, _)) = (&pats[0], body.as_ref()) {
                if items.len() == 2 {
                    let c1 = extract_bound_proj_term(&v.text, &items[0])?;
                    let c2 = extract_bound_proj_term(&v.text, &items[1])?;
                    return Some((c1, c2));
                }
            }
        }
    }
    None
}

fn mk_field_optic(col: &str, sp: Span) -> Term {
    Term::Optic(vec![OpticSeg::Field(Name::new(col, sp))], sp)
}

fn imported_op_names(m: &Module, mod_path: &str, export_name: &str) -> Vec<String> {
    let mut names = HashSet::new();
    for imp in &m.imports {
        if imp.path.parts().join("/") != mod_path {
            continue;
        }
        if imp.hidden.iter().any(|n| n.text == export_name) {
            continue;
        }
        let member = imp.members.iter().find(|mem| mem.name.text == export_name);
        if !imp.members.is_empty() && member.is_none() {
            continue;
        }
        let visible = member
            .and_then(|mem| mem.as_name.as_ref())
            .map_or(export_name, |n| n.text.as_str());
        let binding = match &imp.alias {
            Some(alias) => format!("{}/{visible}", alias.text),
            None => visible.to_owned(),
        };
        names.insert(binding);
    }
    for mut decl in &m.decls {
        while let Decl::Attributed { inner, .. } = decl {
            decl = inner;
        }
        if let Decl::Equation { eq, .. } = decl {
            names.remove(&eq.name.text);
        }
    }
    names.into_iter().collect()
}

// Only a directly qualified data/query import proves `by` here.
// Imported `data/table` lookup operators also respect top-level and parameter shadowing.
struct ProbeScope<'a> {
    tables: &'a HashMap<String, String>,
    by_names: Vec<String>,
    lookup_total_names: Vec<String>,
    equiv_rep_names: Vec<String>,
    same_equiv_names: Vec<String>,
}

enum IndexProbe<'t> {
    Single {
        table_key: String,
        column: String,
        project: &'t Term,
        want: &'t Term,
        source: &'t VarPath,
    },
    Pair {
        table_key: String,
        c1: String,
        c2: String,
        want: &'t Term,
        source: &'t VarPath,
    },
}

impl<'a> ProbeScope<'a> {
    fn new(m: &Module, tables: &'a HashMap<String, String>) -> Self {
        let by_names = m
            .imports
            .iter()
            .filter_map(|imp| {
                let alias = imp.alias.as_ref()?;
                if imp.path.parts().join("/") != "data/query"
                    || imp.hidden.iter().any(|n| n.text == "by")
                {
                    return None;
                }
                let member = imp.members.iter().find(|mem| mem.name.text == "by");
                if !imp.members.is_empty() && member.is_none() {
                    return None;
                }
                let visible = member
                    .and_then(|mem| mem.as_name.as_ref())
                    .map_or("by", |n| n.text.as_str());
                Some(format!("{}/{visible}", alias.text))
            })
            .collect();
        Self {
            tables,
            by_names,
            lookup_total_names: imported_op_names(m, "data/table", "lookup-total"),
            equiv_rep_names: imported_op_names(m, "data/table", "equiv-rep"),
            same_equiv_names: imported_op_names(m, "data/table", "same-equiv?"),
        }
    }

    fn is_safe_param(&self, pat: &Pat) -> bool {
        match pat {
            Pat::Var(n, _) => {
                !self.tables.contains_key(&n.text)
                    && !self.lookup_total_names.contains(&n.text)
                    && !self.equiv_rep_names.contains(&n.text)
                    && !self.same_equiv_names.contains(&n.text)
            }
            _ => false,
        }
    }

    fn probe<'t>(&self, term: &'t Term) -> Option<IndexProbe<'t>> {
        let (head, args) = flatten_call(term);
        let [project, want, table] = args.as_slice() else {
            return None;
        };
        let callee = head_var_name(head)?.replace('.', "/");
        if !self.by_names.contains(&callee) {
            return None;
        }
        let Term::Var(source) = table else {
            return None;
        };
        let key = resolve_in_scope(self.tables, &var_path_string(source))?;
        if let Some(col) = extract_field_getter(project) {
            return Some(IndexProbe::Single {
                table_key: key,
                column: col,
                project,
                want,
                source,
            });
        }
        if let Some((c1, c2)) = extract_pair_field_getters(project) {
            return Some(IndexProbe::Pair {
                table_key: key,
                c1,
                c2,
                want,
                source,
            });
        }
        None
    }
}

#[crate::grows_stack]
fn collect_free_vars(term: &Term, out: &mut Vec<String>) {
    match term {
        Term::Var(vp) => out.push(var_path_string(vp)),
        Term::Proj(b, _, _)
        | Term::Neg(b, _)
        | Term::Ann(b, _, _)
        | Term::TypeApp(b, _, _)
        | Term::CpsWrap(b, _) => collect_free_vars(b, out),
        Term::App(f, args, _) => {
            collect_free_vars(f, out);
            for a in args {
                collect_free_vars(a, out);
            }
        }
        Term::If { cond, then, els, .. } => {
            collect_free_vars(cond, out);
            collect_free_vars(then, out);
            collect_free_vars(els, out);
        }
        Term::Tuple(xs, _) | Term::List(xs, _) => {
            for x in xs {
                collect_free_vars(x, out);
            }
        }
        Term::Record { spread, fields, .. } => {
            if let Some(sp) = spread {
                collect_free_vars(sp, out);
            }
            for fi in fields {
                if let RecordFieldInit::Field { path, value, .. } = fi {
                    match value {
                        Some(v) => collect_free_vars(v, out),
                        None => {
                            if let [OpticSeg::Field(n)] = path.as_slice() {
                                out.push(n.text.clone());
                            }
                        }
                    }
                }
            }
        }
        Term::Lam(pats, body, _) => {
            let mut bound = HashSet::new();
            for p in pats {
                collect_pat_vars(p, &mut bound);
            }
            let mut inner = Vec::new();
            collect_free_vars(body, &mut inner);
            for v in inner {
                if !bound.contains(&v) {
                    out.push(v);
                }
            }
        }
        Term::Let(ds, body, _) | Term::Letrec(ds, body, _) => {
            let mut bound = HashSet::new();
            for ld in ds {
                match ld {
                    LocalDecl::Eq { name, body: lb, .. } => {
                        bound.insert(name.text.clone());
                        collect_free_vars(lb, out);
                    }
                    LocalDecl::Bind { pat, body: lb, .. }
                    | LocalDecl::Lazy { pat, body: lb, .. } => {
                        collect_pat_vars(pat, &mut bound);
                        collect_free_vars(lb, out);
                    }
                    LocalDecl::Sig { .. } => {}
                }
            }
            let mut inner = Vec::new();
            collect_free_vars(body, &mut inner);
            for v in inner {
                if !bound.contains(&v) {
                    out.push(v);
                }
            }
        }
        Term::Case(scrut, alts, _) => {
            collect_free_vars(scrut, out);
            for alt in alts {
                if let Some(arm) = alt.as_arm() {
                    let mut bound = HashSet::new();
                    collect_pat_vars(&arm.pat, &mut bound);
                    let mut inner = Vec::new();
                    if let Some(g) = &arm.guard {
                        collect_free_vars(g, &mut inner);
                    }
                    collect_free_vars(&arm.body, &mut inner);
                    for v in inner {
                        if !bound.contains(&v) {
                            out.push(v);
                        }
                    }
                }
            }
        }
        Term::Do { stmts, .. } => collect_free_vars_do(stmts, out),
        _ => {}
    }
}

fn collect_free_vars_do(stmts: &[DoStmt], out: &mut Vec<String>) {
    let Some((first, rest)) = stmts.split_first() else {
        return;
    };
    match first {
        DoStmt::Bind { pat, term, .. } | DoStmt::Using { pat, term, .. } => {
            collect_free_vars(term, out);
            let mut bound = HashSet::new();
            collect_pat_vars(pat, &mut bound);
            let mut inner = Vec::new();
            collect_free_vars_do(rest, &mut inner);
            for v in inner {
                if !bound.contains(&v) {
                    out.push(v);
                }
            }
        }
        DoStmt::Expr { term, .. } => {
            collect_free_vars(term, out);
            collect_free_vars_do(rest, out);
        }
        DoStmt::Let { decls, .. } => {
            let mut bound = HashSet::new();
            for ld in decls {
                match ld {
                    LocalDecl::Eq { name, body, .. } => {
                        bound.insert(name.text.clone());
                        collect_free_vars(body, out);
                    }
                    LocalDecl::Bind { pat, body, .. } | LocalDecl::Lazy { pat, body, .. } => {
                        collect_pat_vars(pat, &mut bound);
                        collect_free_vars(body, out);
                    }
                    LocalDecl::Sig { .. } => {}
                }
            }
            let mut inner = Vec::new();
            collect_free_vars_do(rest, &mut inner);
            for v in inner {
                if !bound.contains(&v) {
                    out.push(v);
                }
            }
        }
        DoStmt::Splice { body, .. } => {
            collect_free_vars(body, out);
            collect_free_vars_do(rest, out);
        }
    }
}

fn collect_pat_vars(pat: &Pat, out: &mut HashSet<String>) {
    match pat {
        Pat::Var(n, _) => {
            if n.text != "_" {
                out.insert(n.text.clone());
            }
        }
        Pat::As(n, inner, _) => {
            out.insert(n.text.clone());
            collect_pat_vars(inner, out);
        }
        Pat::Tuple(ps, _) | Pat::List(ps, _) | Pat::Con(_, ps, _) => {
            for p in ps {
                collect_pat_vars(p, out);
            }
        }
        Pat::Cons(h, t, _) => {
            collect_pat_vars(h, out);
            collect_pat_vars(t, out);
        }
        Pat::Record { fields, .. } => {
            for pf in fields {
                if let PatRecordField::Field(fnm, sub) = pf {
                    match sub {
                        Some(sp) => collect_pat_vars(sp, out),
                        None => {
                            out.insert(fnm.text.clone());
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

// Preserve do-block order and the source equality constraints. Selecting a
// physical join here would introduce new typeclass requirements before checking.
fn classify_query_summary(bindings: &ValueScope, pats: &[Pat], body: &Term) -> QuerySummaryKind {
    let (head, args) = flatten_call(body);
    let Some(raw) = head_var_name(head) else { return QuerySummaryKind::Rel };
    let mut bound = HashSet::new();
    for pat in pats {
        collect_pat_vars(pat, &mut bound);
    }
    if bound.contains(&raw) {
        return QuerySummaryKind::Rel;
    }
    match (bindings.get(&raw).map(String::as_str), args.as_slice()) {
        (Some("data/query/max"), [_]) => QuerySummaryKind::Max,
        (Some("data/query/min"), [_]) => QuerySummaryKind::Min,
        (Some("data/query/fold"), [_]) => QuerySummaryKind::Fold,
        (Some("data/query/fold-widen"), [thr, wfn, _]) => {
            QuerySummaryKind::FoldWiden((*thr).clone(), (*wfn).clone())
        }
        _ => QuerySummaryKind::Rel,
    }
}

#[crate::grows_stack]
fn subst_var_term(target: &str, replacement: &Term, term: &Term) -> Term {
    match term {
        Term::Var(vp) => {
            if vp.quals.is_empty() && vp.name.text == target {
                replacement.clone()
            } else {
                term.clone()
            }
        }
        Term::App(f, args, sp) => Term::App(
            Box::new(subst_var_term(target, replacement, f)),
            args.iter()
                .map(|a| subst_var_term(target, replacement, a))
                .collect(),
            *sp,
        ),
        Term::Neg(x, sp) => Term::Neg(Box::new(subst_var_term(target, replacement, x)), *sp),
        Term::Proj(b, col, sp) => {
            Term::Proj(Box::new(subst_var_term(target, replacement, b)), col.clone(), *sp)
        }
        Term::Ann(x, ty, sp) => {
            Term::Ann(Box::new(subst_var_term(target, replacement, x)), ty.clone(), *sp)
        }
        Term::TypeApp(x, ta, sp) => {
            Term::TypeApp(Box::new(subst_var_term(target, replacement, x)), ta.clone(), *sp)
        }
        Term::If {
            cond,
            then,
            els,
            cond_attrs,
            then_attrs,
            else_attrs,
            span,
        } => Term::If {
            cond: Box::new(subst_var_term(target, replacement, cond)),
            then: Box::new(subst_var_term(target, replacement, then)),
            els: Box::new(subst_var_term(target, replacement, els)),
            cond_attrs: cond_attrs.clone(),
            then_attrs: then_attrs.clone(),
            else_attrs: else_attrs.clone(),
            span: *span,
        },
        Term::Lam(pats, body, sp) => {
            let mut bound = HashSet::new();
            for p in pats {
                collect_pat_vars(p, &mut bound);
            }
            if bound.contains(target) {
                term.clone()
            } else {
                Term::Lam(
                    pats.clone(),
                    Box::new(subst_var_term(target, replacement, body)),
                    *sp,
                )
            }
        }
        Term::Tuple(xs, sp) => Term::Tuple(
            xs.iter().map(|x| subst_var_term(target, replacement, x)).collect(),
            *sp,
        ),
        Term::List(xs, sp) => Term::List(
            xs.iter().map(|x| subst_var_term(target, replacement, x)).collect(),
            *sp,
        ),
        Term::Record { con, spread, fields, span } => Term::Record {
            con: con.clone(),
            spread: spread
                .as_ref()
                .map(|s| Box::new(subst_var_term(target, replacement, s))),
            fields: fields
                .iter()
                .map(|fi| match fi {
                    RecordFieldInit::Field { path, value: Some(v), span: fsp } => {
                        RecordFieldInit::Field {
                            path: path.clone(),
                            value: Some(subst_var_term(target, replacement, v)),
                            span: *fsp,
                        }
                    }
                    RecordFieldInit::Field { path, value: None, span: fsp } => {
                        if let [OpticSeg::Field(n)] = path.as_slice() {
                            if n.text == target {
                                return RecordFieldInit::Field {
                                    path: path.clone(),
                                    value: Some(replacement.clone()),
                                    span: *fsp,
                                };
                            }
                        }
                        fi.clone()
                    }
                    other => other.clone(),
                })
                .collect(),
            span: *span,
        },
        Term::Case(scrut, alts, sp) => Term::Case(
            Box::new(subst_var_term(target, replacement, scrut)),
            alts.iter()
                .map(|a| match a {
                    Alt::Arm(arm) => {
                        let mut bound = HashSet::new();
                        collect_pat_vars(&arm.pat, &mut bound);
                        if bound.contains(target) {
                            Alt::Arm(arm.clone())
                        } else {
                            Alt::Arm(AltArm {
                                attrs: arm.attrs.clone(),
                                pat: arm.pat.clone(),
                                guard: arm
                                    .guard
                                    .as_ref()
                                    .map(|g| subst_var_term(target, replacement, g)),
                                guard_attrs: arm.guard_attrs.clone(),
                                body: subst_var_term(target, replacement, &arm.body),
                                span: arm.span,
                            })
                        }
                    }
                    other => other.clone(),
                })
                .collect(),
            *sp,
        ),
        Term::Let(ds, body, sp) => {
            let mut shadowed = false;
            let ds1 = ds
                .iter()
                .map(|ld| match ld {
                    LocalDecl::Eq { name, pats, body: lb, span: s } => {
                        if name.text == target {
                            shadowed = true;
                        }
                        let mut pb = HashSet::new();
                        for p in pats {
                            collect_pat_vars(p, &mut pb);
                        }
                        LocalDecl::Eq {
                            name: name.clone(),
                            pats: pats.clone(),
                            body: if pb.contains(target) {
                                lb.clone()
                            } else {
                                subst_var_term(target, replacement, lb)
                            },
                            span: *s,
                        }
                    }
                    LocalDecl::Bind { pat, body: lb, span: s } => {
                        let mut pb = HashSet::new();
                        collect_pat_vars(pat, &mut pb);
                        if pb.contains(target) {
                            shadowed = true;
                        }
                        LocalDecl::Bind {
                            pat: pat.clone(),
                            body: subst_var_term(target, replacement, lb),
                            span: *s,
                        }
                    }
                    other => other.clone(),
                })
                .collect();
            let b1 = if shadowed {
                (**body).clone()
            } else {
                subst_var_term(target, replacement, body)
            };
            Term::Let(ds1, Box::new(b1), *sp)
        }
        Term::Do { provider, stmts, span } => {
            let mut shadowed = false;
            let mut out = Vec::with_capacity(stmts.len());
            for s in stmts {
                if shadowed {
                    out.push(s.clone());
                    continue;
                }
                match s {
                    DoStmt::Bind { pat, term: t, fallible, span: bsp } => {
                        let t1 = subst_var_term(target, replacement, t);
                        let mut pb = HashSet::new();
                        collect_pat_vars(pat, &mut pb);
                        if pb.contains(target) {
                            shadowed = true;
                        }
                        out.push(DoStmt::Bind {
                            pat: pat.clone(),
                            term: t1,
                            fallible: *fallible,
                            span: *bsp,
                        });
                    }
                    DoStmt::Expr { term: t, span: esp } => out.push(DoStmt::Expr {
                        term: subst_var_term(target, replacement, t),
                        span: *esp,
                    }),
                    other => out.push(other.clone()),
                }
            }
            Term::Do {
                provider: provider.clone(),
                stmts: out,
                span: *span,
            }
        }
        _ => term.clone(),
    }
}

fn split_union_branches(term: &Term, out: &mut Vec<Term>) {
    let (head, args) = flatten_call(term);
    if (is_named_call("<>", head) || is_named_call("union", head)) && args.len() == 2 {
        split_union_branches(args[0], out);
        split_union_branches(args[1], out);
    } else {
        out.push(term.clone());
    }
}

fn join_union_branches(sp: Span, branches: &[Term]) -> Term {
    match branches {
        [] => q_helper("empty", sp),
        [single] => single.clone(),
        [first, rest @ ..] => rest.iter().fold(first.clone(), |acc, b| {
            mk_app(q_helper("union", sp), vec![acc, b.clone()], sp)
        }),
    }
}

/// Bancilhon multi-premise semi-naive delta expansion for nullary `query` definitions.
fn try_bancilhon_nullary(sp: Span, qname: &str, body: &Term) -> Option<(Term, Term)> {
    let mut branches = Vec::new();
    split_union_branches(body, &mut branches);
    let mut base_bs = Vec::new();
    let mut rec_bs = Vec::new();
    for b in branches {
        let mut fvs = Vec::new();
        collect_free_vars(&b, &mut fvs);
        if fvs.iter().any(|v| v == qname) {
            rec_bs.push(b);
        } else {
            base_bs.push(b);
        }
    }
    if base_bs.is_empty() || rec_bs.is_empty() {
        return None;
    }

    let mut delta_variants = Vec::new();
    for rb in &rec_bs {
        let Term::Do {
            provider,
            stmts,
            span: dsp,
        } = rb
        else {
            return None;
        };
        let rec_indices: Vec<usize> = stmts
            .iter()
            .enumerate()
            .filter_map(|(i, s)| match s {
                DoStmt::Bind { term: rhs, .. } => {
                    let mut fvs = Vec::new();
                    collect_free_vars(rhs, &mut fvs);
                    fvs.iter().any(|v| v == qname).then_some(i)
                }
                _ => None,
            })
            .collect();
        if rec_indices.is_empty() {
            return None;
        }
        for &delta_stmt_idx in &rec_indices {
            let rewritten: Vec<DoStmt> = stmts
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    let rep_name = if i == delta_stmt_idx {
                        "__rel_delta"
                    } else {
                        "__rel_tot"
                    };
                    match s {
                        DoStmt::Bind {
                            pat,
                            term: rhs,
                            fallible,
                            span: bsp,
                        } => DoStmt::Bind {
                            pat: pat.clone(),
                            term: subst_var_term(qname, &mk_var(None, rep_name, *bsp), rhs),
                            fallible: *fallible,
                            span: *bsp,
                        },
                        DoStmt::Expr { term: t, span: esp } => DoStmt::Expr {
                            term: subst_var_term(qname, &mk_var(None, "__rel_tot", *esp), t),
                            span: *esp,
                        },
                        other => other.clone(),
                    }
                })
                .collect();
            delta_variants.push(Term::Do {
                provider: provider.clone(),
                stmts: rewritten,
                span: *dsp,
            });
        }
    }

    let base_e = join_union_branches(sp, &base_bs);
    let step_body = join_union_branches(sp, &delta_variants);
    let step_lam = Term::Lam(
        vec![
            Pat::Var(Name::new("__rel_tot", sp), sp),
            Pat::Var(Name::new("__rel_delta", sp), sp),
        ],
        Box::new(step_body),
        sp,
    );
    Some((base_e, step_lam))
}

fn pack_query_params(
    sp: Span,
    pats: &[Pat],
) -> (Vec<Pat>, Term, Pat, Vec<(String, Pat)>, Term) {
    let mut fresh_pats = Vec::with_capacity(pats.len());
    let mut pnames = Vec::with_capacity(pats.len());
    let mut non_var_pairs = Vec::new();

    for (i, p) in pats.iter().enumerate() {
        match p {
            Pat::Var(nm, psp) if nm.text != "_" => {
                fresh_pats.push(Pat::Var(nm.clone(), *psp));
                pnames.push(nm.text.clone());
            }
            _ => {
                let fnm = format!("__qp_{i}");
                fresh_pats.push(Pat::Var(Name::new(&fnm, p.span()), p.span()));
                non_var_pairs.push((fnm.clone(), p.clone()));
                pnames.push(fnm);
            }
        }
    }

    if pnames.len() == 1 {
        let single = &pnames[0];
        let seed_e = mk_var(None, single, sp);
        let key_pat = Pat::Var(Name::new(single, sp), sp);
        let curried = mk_var(None, "__rel_ora", sp);
        (fresh_pats, seed_e, key_pat, non_var_pairs, curried)
    } else {
        let tup_expr = Term::Tuple(pnames.iter().map(|n| mk_var(None, n, sp)).collect(), sp);
        let tup_pat = Pat::Tuple(
            pnames
                .iter()
                .map(|n| Pat::Var(Name::new(n, sp), sp))
                .collect(),
            sp,
        );
        let curried = Term::Lam(
            pnames
                .iter()
                .map(|n| Pat::Var(Name::new(n, sp), sp))
                .collect(),
            Box::new(mk_app(mk_var(None, "__rel_ora", sp), vec![tup_expr.clone()], sp)),
            sp,
        );
        (fresh_pats, tup_expr, tup_pat, non_var_pairs, curried)
    }
}

fn wrap_pat_matches(sp: Span, pairs: &[(String, Pat)], mut body: Term) -> Term {
    for (nm, pat) in pairs.iter().rev() {
        body = Term::Case(
            Box::new(mk_var(None, nm, sp)),
            vec![Alt::Arm(AltArm {
                attrs: Vec::new(),
                pat: pat.clone(),
                guard: None,
                guard_attrs: Vec::new(),
                body,
                span: sp,
            })],
            sp,
        );
    }
    body
}

fn max_iters_lit(sp: Span) -> Term {
    Term::Int("65536".into(), sp)
}

fn wrap_locals_into_body(sp: Span, locals: &[LocalDecl], body: Term) -> Term {
    if locals.is_empty() {
        body
    } else {
        Term::Letrec(locals.to_vec(), Box::new(body), sp)
    }
}

fn rewrite_query_bare_pure(sp: Span, pats: &[Pat], body: &Term) -> Term {
    let mut bound = HashSet::new();
    for p in pats {
        collect_pat_vars(p, &mut bound);
    }
    if bound.contains("pure") {
        body.clone()
    } else {
        subst_var_term("pure", &q_helper("singleton", sp), body)
    }
}

fn lower_single_query_def(qd: &QueryDefInfo) -> (Vec<Pat>, Term) {
    let sp = qd.span;
    let body = rewrite_query_bare_pure(
        sp,
        &qd.pats,
        &wrap_locals_into_body(sp, &qd.locals, qd.body.clone()),
    );
    if qd.pats.is_empty() {
        let qn_lit = Term::Str(qd.name.clone(), sp);
        if let Some((base_e, step_lam)) = try_bancilhon_nullary(sp, &qd.name, &body) {
            return (
                Vec::new(),
                mk_app(
                    p_helper("solve-nullary-seminaive-named", sp),
                    vec![qn_lit, max_iters_lit(sp), base_e, step_lam],
                    sp,
                ),
            );
        }
        let step_lam = Term::Lam(
            vec![Pat::Var(Name::new("__rel_ora", sp), sp)],
            Box::new(subst_var_term(&qd.name, &mk_var(None, "__rel_ora", sp), &body)),
            sp,
        );
        return (
            Vec::new(),
            mk_app(
                p_helper("solve-nullary-fixpoint-named", sp),
                vec![qn_lit, max_iters_lit(sp), step_lam],
                sp,
            ),
        );
    }

    let (outer_pats, seed_e, key_pat, non_vars, curried_ora) = pack_query_params(sp, &qd.pats);
    let body1 = subst_var_term(&qd.name, &curried_ora, &body);
    let body2 = wrap_pat_matches(sp, &non_vars, body1);
    let step_lam = Term::Lam(
        vec![Pat::Var(Name::new("__rel_ora", sp), sp), key_pat],
        Box::new(body2),
        sp,
    );
    let solver_call = match &qd.summary {
        QuerySummaryKind::Rel => mk_app(
            p_helper("solve-unary-fixpoint-named", sp),
            vec![
                Term::Str(qd.name.clone(), sp),
                max_iters_lit(sp),
                seed_e,
                step_lam,
            ],
            sp,
        ),
        QuerySummaryKind::Min => mk_app(
            p_helper("solve-unary-min", sp),
            vec![max_iters_lit(sp), seed_e, step_lam],
            sp,
        ),
        QuerySummaryKind::Max => mk_app(
            p_helper("solve-unary-max", sp),
            vec![max_iters_lit(sp), seed_e, step_lam],
            sp,
        ),
        QuerySummaryKind::Fold => mk_app(
            p_helper("solve-unary-fold", sp),
            vec![max_iters_lit(sp), seed_e, step_lam],
            sp,
        ),
        QuerySummaryKind::FoldWiden(thr, wfn) => mk_app(
            p_helper("solve-unary-fold-widen", sp),
            vec![max_iters_lit(sp), thr.clone(), wfn.clone(), seed_e, step_lam],
            sp,
        ),
    };
    (outer_pats, solver_call)
}

fn lower_mutual_pair(
    qa: &QueryDefInfo,
    qb: &QueryDefInfo,
) -> ((Vec<Pat>, Term), (Vec<Pat>, Term)) {
    let spa = qa.span;
    let spb = qb.span;
    let ba0 = rewrite_query_bare_pure(
        spa,
        &qa.pats,
        &wrap_locals_into_body(spa, &qa.locals, qa.body.clone()),
    );
    let bb0 = rewrite_query_bare_pure(
        spb,
        &qb.pats,
        &wrap_locals_into_body(spb, &qb.locals, qb.body.clone()),
    );

    if qa.pats.is_empty() && qb.pats.is_empty() {
        let step_a = Term::Lam(
            vec![
                Pat::Var(Name::new("__ora_a", spa), spa),
                Pat::Var(Name::new("__ora_b", spa), spa),
            ],
            Box::new(subst_var_term(
                &qb.name,
                &mk_var(None, "__ora_b", spa),
                &subst_var_term(&qa.name, &mk_var(None, "__ora_a", spa), &ba0),
            )),
            spa,
        );
        let step_b = Term::Lam(
            vec![
                Pat::Var(Name::new("__ora_a", spb), spb),
                Pat::Var(Name::new("__ora_b", spb), spb),
            ],
            Box::new(subst_var_term(
                &qb.name,
                &mk_var(None, "__ora_b", spb),
                &subst_var_term(&qa.name, &mk_var(None, "__ora_a", spb), &bb0),
            )),
            spb,
        );
        let pair_a = mk_app(
            p_helper("solve-mutual-nullary", spa),
            vec![max_iters_lit(spa), step_a.clone(), step_b.clone()],
            spa,
        );
        let pair_b = mk_app(
            p_helper("solve-mutual-nullary", spb),
            vec![max_iters_lit(spb), step_a, step_b],
            spb,
        );
        let proj_a = Term::Case(
            Box::new(pair_a),
            vec![Alt::Arm(AltArm {
                attrs: Vec::new(),
                pat: Pat::Tuple(
                    vec![Pat::Var(Name::new("__ra", spa), spa), Pat::Wild(spa)],
                    spa,
                ),
                guard: None,
                guard_attrs: Vec::new(),
                body: mk_var(None, "__ra", spa),
                span: spa,
            })],
            spa,
        );
        let proj_b = Term::Case(
            Box::new(pair_b),
            vec![Alt::Arm(AltArm {
                attrs: Vec::new(),
                pat: Pat::Tuple(
                    vec![Pat::Wild(spb), Pat::Var(Name::new("__rb", spb), spb)],
                    spb,
                ),
                guard: None,
                guard_attrs: Vec::new(),
                body: mk_var(None, "__rb", spb),
                span: spb,
            })],
            spb,
        );
        return ((Vec::new(), proj_a), (Vec::new(), proj_b));
    }

    if !qa.pats.is_empty() && !qb.pats.is_empty() {
        let (out_pa, seed_a, kpat_a, nva, cur_a_raw) = pack_query_params(spa, &qa.pats);
        let (out_pb, seed_b, kpat_b, nvb, cur_b_raw) = pack_query_params(spb, &qb.pats);
        let cur_a = subst_var_term("__rel_ora", &mk_var(None, "__ora_a", spa), &cur_a_raw);
        let cur_b = subst_var_term("__rel_ora", &mk_var(None, "__ora_b", spb), &cur_b_raw);
        let ba1 = wrap_pat_matches(
            spa,
            &nva,
            subst_var_term(&qb.name, &cur_b, &subst_var_term(&qa.name, &cur_a, &ba0)),
        );
        let bb1 = wrap_pat_matches(
            spb,
            &nvb,
            subst_var_term(&qb.name, &cur_b, &subst_var_term(&qa.name, &cur_a, &bb0)),
        );
        let step_a = Term::Lam(
            vec![
                Pat::Var(Name::new("__ora_a", spa), spa),
                Pat::Var(Name::new("__ora_b", spa), spa),
                kpat_a,
            ],
            Box::new(ba1),
            spa,
        );
        let step_b = Term::Lam(
            vec![
                Pat::Var(Name::new("__ora_a", spb), spb),
                Pat::Var(Name::new("__ora_b", spb), spb),
                kpat_b,
            ],
            Box::new(bb1),
            spb,
        );
        let call_a = mk_app(
            p_helper("solve-mutual-unary-a", spa),
            vec![max_iters_lit(spa), seed_a, step_a.clone(), step_b.clone()],
            spa,
        );
        let call_b = mk_app(
            p_helper("solve-mutual-unary-b", spb),
            vec![max_iters_lit(spb), seed_b, step_a, step_b],
            spb,
        );
        return ((out_pa, call_a), (out_pb, call_b));
    }

    (lower_single_query_def(qa), lower_single_query_def(qb))
}

#[crate::grows_stack]
fn lower_local_decls(bindings: &ValueScope, decls: &[LocalDecl]) -> Result<Vec<LocalDecl>> {
    let mut sigs: HashMap<String, Type> = HashMap::new();
    let mut q_sig_names: HashSet<String> = HashSet::new();
    for ld in decls {
        if let LocalDecl::Sig { name, ty, .. } = ld {
            let clean = if let Some(rest) = name.text.strip_prefix("$query$") {
                q_sig_names.insert(rest.to_string());
                rest.to_string()
            } else {
                name.text.clone()
            };
            sigs.insert(clean, ty.clone());
        }
    }
    let mut qdefs: Vec<QueryDefInfo> = Vec::new();
    for ld in decls {
        if let LocalDecl::Eq {
            name,
            pats,
            body,
            span,
        } = ld
        {
            let unwrapped = match body {
                Term::App(h, args, _)
                    if head_var_name(h).as_deref() == Some("__cinch_local_query__")
                        && args.len() == 1 =>
                {
                    Some(&args[0])
                }
                other if q_sig_names.contains(&name.text) => Some(other),
                _ => None,
            };
            if let Some(raw_inner) = unwrapped {
                let inner = lower_term_local_queries(bindings, raw_inner)?;
                let sig = sigs.get(&name.text).cloned();
                let summary = classify_query_summary(bindings, pats, &inner);
                qdefs.push(QueryDefInfo {
                    mod_name: "<local>".into(),
                    name: name.text.clone(),
                    key: name.text.clone(),
                    span: *span,
                    sig,
                    pats: pats.clone(),
                    locals: Vec::new(),
                    body: inner,
                    summary,
                });
            }
        }
    }

    let mut lowered_map: HashMap<String, (Vec<Pat>, Term)> = HashMap::new();
    if !qdefs.is_empty() {
        let qkeys: Vec<String> = qdefs.iter().map(|q| q.key.clone()).collect();
        let mut edges = Vec::new();
        for q in &qdefs {
            let resolve_q = |raw: &str| qkeys.iter().find(|k| k.as_str() == raw).cloned();
            extract_query_edges(q, &EdgeScope::new(bindings, &resolve_q), &mut edges);
        }
        let sccs = stratify_graph(&qkeys, &edges);
        check_stratification("E-QUERY-STRATIFY", &sccs, &edges)?;
        for scc in &sccs {
            let members: Vec<&QueryDefInfo> = scc
                .nodes
                .iter()
                .filter_map(|k| qdefs.iter().find(|q| &q.key == k))
                .collect();
            match members.as_slice() {
                [single] => {
                    lowered_map.insert(single.key.clone(), lower_single_query_def(single));
                }
                [qa, qb] => {
                    let (ca, cb) = lower_mutual_pair(qa, qb);
                    lowered_map.insert(qa.key.clone(), ca);
                    lowered_map.insert(qb.key.clone(), cb);
                }
                many => {
                    for q in many {
                        lowered_map.insert(q.key.clone(), lower_single_query_def(q));
                    }
                }
            }
        }
    }

    let mut out = Vec::with_capacity(decls.len());
    for ld in decls {
        match ld {
            LocalDecl::Sig { name, ty, span } => {
                let mut clean_name = name.clone();
                if let Some(rest) = name.text.strip_prefix("$query$") {
                    clean_name.text = rest.to_string();
                }
                out.push(LocalDecl::Sig {
                    name: clean_name,
                    ty: ty.clone(),
                    span: *span,
                });
            }
            LocalDecl::Eq {
                name,
                pats,
                body,
                span,
            } => {
                if let Some((lpats, lbody)) = lowered_map.remove(&name.text) {
                    out.push(LocalDecl::Eq {
                        name: name.clone(),
                        pats: lpats,
                        body: lbody,
                        span: *span,
                    });
                } else {
                    out.push(LocalDecl::Eq {
                        name: name.clone(),
                        pats: pats.clone(),
                        body: lower_term_local_queries(bindings, body)?,
                        span: *span,
                    });
                }
            }
            LocalDecl::Bind { pat, body, span } => out.push(LocalDecl::Bind {
                pat: pat.clone(),
                body: lower_term_local_queries(bindings, body)?,
                span: *span,
            }),
            LocalDecl::Lazy { pat, body, span } => out.push(LocalDecl::Lazy {
                pat: pat.clone(),
                body: lower_term_local_queries(bindings, body)?,
                span: *span,
            }),
        }
    }
    Ok(out)
}

#[crate::grows_stack]
fn lower_term_local_queries(bindings: &ValueScope, term: &Term) -> Result<Term> {
    match term {
        Term::App(f, args, sp) => {
            if head_var_name(f).as_deref() == Some("__cinch_local_query__") && args.len() == 1 {
                return lower_term_local_queries(bindings, &args[0]);
            }
            let f1 = lower_term_local_queries(bindings, f)?;
            let mut a1 = Vec::with_capacity(args.len());
            for a in args {
                a1.push(lower_term_local_queries(bindings, a)?);
            }
            Ok(Term::App(Box::new(f1), a1, *sp))
        }
        Term::Let(ds, b, sp) => Ok(Term::Let(
            lower_local_decls(bindings, ds)?,
            Box::new(lower_term_local_queries(bindings, b)?),
            *sp,
        )),
        Term::Letrec(ds, b, sp) => Ok(Term::Letrec(
            lower_local_decls(bindings, ds)?,
            Box::new(lower_term_local_queries(bindings, b)?),
            *sp,
        )),
        Term::Lam(ps, b, sp) => Ok(Term::Lam(
            ps.clone(),
            Box::new(lower_term_local_queries(bindings, b)?),
            *sp,
        )),
        Term::If {
            cond,
            then,
            els,
            cond_attrs,
            then_attrs,
            else_attrs,
            span,
        } => Ok(Term::If {
            cond: Box::new(lower_term_local_queries(bindings, cond)?),
            then: Box::new(lower_term_local_queries(bindings, then)?),
            els: Box::new(lower_term_local_queries(bindings, els)?),
            cond_attrs: cond_attrs.clone(),
            then_attrs: then_attrs.clone(),
            else_attrs: else_attrs.clone(),
            span: *span,
        }),
        Term::Case(scrut, alts, sp) => {
            let s1 = lower_term_local_queries(bindings, scrut)?;
            let mut alts1 = Vec::with_capacity(alts.len());
            for a in alts {
                match a {
                    Alt::Arm(arm) => alts1.push(Alt::Arm(AltArm {
                        attrs: arm.attrs.clone(),
                        pat: arm.pat.clone(),
                        guard: arm.guard.as_ref().map(|guard| lower_term_local_queries(bindings, guard)).transpose()?,
                        guard_attrs: arm.guard_attrs.clone(),
                        body: lower_term_local_queries(bindings, &arm.body)?,
                        span: arm.span,
                    })),
                    other => alts1.push(other.clone()),
                }
            }
            Ok(Term::Case(Box::new(s1), alts1, *sp))
        }
        Term::Do {
            provider,
            stmts,
            span,
        } => {
            let mut s1 = Vec::with_capacity(stmts.len());
            for s in stmts {
                match s {
                    DoStmt::Bind {
                        pat,
                        term: t,
                        fallible,
                        span: bsp,
                    } => s1.push(DoStmt::Bind {
                        pat: pat.clone(),
                        term: lower_term_local_queries(bindings, t)?,
                        fallible: *fallible,
                        span: *bsp,
                    }),
                    DoStmt::Expr { term: t, span: esp } => s1.push(DoStmt::Expr {
                        term: lower_term_local_queries(bindings, t)?,
                        span: *esp,
                    }),
                    DoStmt::Let { decls, span: lsp } => s1.push(DoStmt::Let {
                        decls: lower_local_decls(bindings, decls)?,
                        span: *lsp,
                    }),
                    other => s1.push(other.clone()),
                }
            }
            Ok(Term::Do {
                provider: provider.clone(),
                stmts: s1,
                span: *span,
            })
        }
        _ => Ok(term.clone()),
    }
}

fn collect_module_query_defs(m: &Module) -> Vec<QueryDefInfo> {
    let mname = &m.name.text;
    let mut sigs = HashMap::new();
    collect_mod_sigs(&m.decls, &mut sigs);

    let mut qnames: HashSet<String> = HashSet::new();
    for d in &m.decls {
        let mut inner = d;
        while let Decl::Attributed { inner: sub, .. } = inner {
            inner = sub;
        }
        match inner {
            Decl::ValueSig {
                name,
                modifier: Some(md),
                ..
            } if md.text == "query" => {
                qnames.insert(name.text.clone());
            }
            Decl::Equation {
                modifier: Some(md),
                eq,
            } if md.text == "query" => {
                qnames.insert(eq.name.text.clone());
            }
            _ => {}
        }
    }

    // Group equations by query name (supporting multi-clause query functions).
    let mut grouped: Vec<(String, Vec<Arc<Equation>>)> = Vec::new();
    for d in &m.decls {
        let mut inner = d;
        while let Decl::Attributed { inner: sub, .. } = inner {
            inner = sub;
        }
        if let Decl::Equation { eq, .. } = inner {
            if qnames.contains(&eq.name.text) {
                if let Some((_, bucket)) = grouped.iter_mut().find(|(n, _)| n == &eq.name.text) {
                    bucket.push(Arc::clone(eq));
                } else {
                    grouped.push((eq.name.text.clone(), vec![Arc::clone(eq)]));
                }
            }
        }
    }

    let mut out = Vec::new();
    for (nm, eqs) in grouped {
        let sp = eqs[0].span;
        let (pats, locals, body) = if eqs.len() == 1 {
            (
                eqs[0].pats.clone(),
                eqs[0].locals.clone(),
                eqs[0].body.clone(),
            )
        } else {
            let arity = eqs[0].pats.len();
            let vars: Vec<String> = (0..arity).map(|i| format!("__qclause_{i}")).collect();
            let scrut = if arity == 1 {
                mk_var(None, &vars[0], sp)
            } else {
                Term::Tuple(vars.iter().map(|v| mk_var(None, v, sp)).collect(), sp)
            };
            let alts = eqs
                .iter()
                .map(|e| {
                    let pat = if arity == 1 {
                        e.pats[0].clone()
                    } else {
                        Pat::Tuple(e.pats.clone(), e.span)
                    };
                    Alt::Arm(AltArm {
                        attrs: Vec::new(),
                        pat,
                        guard: e.guard.clone(),
                        guard_attrs: Vec::new(),
                        body: wrap_locals_into_body(e.span, &e.locals, e.body.clone()),
                        span: e.span,
                    })
                })
                .collect();
            (
                vars.iter()
                    .map(|v| Pat::Var(Name::new(v, sp), sp))
                    .collect(),
                Vec::new(),
                Term::Case(Box::new(scrut), alts, sp),
            )
        };
        let sig = sigs.get(&nm).cloned();
        let summary = QuerySummaryKind::Rel;
        out.push(QueryDefInfo {
            mod_name: mname.clone(),
            name: nm.clone(),
            key: format!("{mname}/{nm}"),
            span: sp,
            sig,
            pats,
            locals,
            body,
            summary,
        });
    }
    out
}

// ---------------------------------------------------------------------------
// 7. `.rodata` `XIDT` CSR Binary Hash-Index Encoder & Reification
// ---------------------------------------------------------------------------

fn fnv64_bytes(bytes: &[u8]) -> u64 {
    let mut h = FNV64_OFFSET;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(FNV64_PRIME);
    }
    if h == 0 { 1 } else { h }
}

fn csr_hash_pair_u64(h1: u64, h2: u64) -> u64 {
    let mut h = if h1 == 0 { 1 } else { h1 };
    let w2 = if h2 == 0 { 1 } else { h2 };
    for &b in &w2.to_le_bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(FNV64_PRIME);
    }
    if h == 0 { 1 } else { h }
}

fn hash_rel_scalar(sc: &CsrKeyScalar, v: &RelVal) -> Option<u64> {
    match (sc, v) {
        (CsrKeyScalar::Str, RelVal::Str(s)) => Some(fnv64_bytes(s.as_bytes())),
        (CsrKeyScalar::Symbol, RelVal::Sym(s) | RelVal::Str(s)) => Some(fnv64_bytes(s.as_bytes())),
        (CsrKeyScalar::Bool, RelVal::Bool(b)) => {
            Some(fnv64_bytes(&((*b as u64).to_le_bytes())))
        }
        (CsrKeyScalar::Char, RelVal::Char(c)) => {
            Some(fnv64_bytes(&((*c as u32 as i64).to_le_bytes())))
        }
        (CsrKeyScalar::Int | CsrKeyScalar::I64, RelVal::Int(n)) => {
            i64::try_from(*n).ok().map(|i| fnv64_bytes(&i.to_le_bytes()))
        }
        (CsrKeyScalar::Int | CsrKeyScalar::I64, RelVal::Nat(n)) => {
            i64::try_from(*n).ok().map(|i| fnv64_bytes(&i.to_le_bytes()))
        }
        (CsrKeyScalar::Nat | CsrKeyScalar::U64, RelVal::Nat(n)) => {
            u64::try_from(*n).ok().map(|u| fnv64_bytes(&u.to_le_bytes()))
        }
        (CsrKeyScalar::Nat | CsrKeyScalar::U64, RelVal::Int(n)) if *n >= 0 => {
            u64::try_from(*n).ok().map(|u| fnv64_bytes(&u.to_le_bytes()))
        }
        (CsrKeyScalar::Enum(ctors), RelVal::Con(cname, args)) if args.is_empty() => {
            let short = last_seg(cname);
            let ord = ctors.iter().position(|c| last_seg(c) == short)? as u64;
            Some(fnv64_bytes(&ord.to_le_bytes()))
        }
        _ => None,
    }
}

// A sample row cannot prove that the declared key supports this hash.
// Use the same evidence for empty and populated tables.
fn declared_key_scalar(
    fenv: &FiniteDomainEnv,
    mname: &str,
    ty: Option<&Type>,
) -> Option<CsrKeyScalar> {
    let ty = ty?;
    let Type::Con(cp, _) = ty else { return None };
    Some(match con_path_string(cp).as_str() {
        "String" => CsrKeyScalar::Str,
        "Int" => CsrKeyScalar::Int,
        "Nat" => CsrKeyScalar::Nat,
        "Bool" => CsrKeyScalar::Bool,
        "Char" => CsrKeyScalar::Char,
        "Symbol" => CsrKeyScalar::Symbol,
        "I64" => CsrKeyScalar::I64,
        "U64" => CsrKeyScalar::U64,
        _ => CsrKeyScalar::Enum(fenv.nullary_enum_ctors(mname, ty)?),
    })
}

// The bucket array itself groups equal hashes. Keep just a slot number per
// row until scatter, with no second hash pass or per-key row allocations.
// The self-hosted encoder in cinch/rel/index uses the same first-visit order.
fn encode_xidt(
    rows: &[RelVal],
    mut hash: impl FnMut(&RelVal) -> Option<u64>,
) -> Option<Vec<u8>> {
    let n = rows.len();
    let capacity = n.checked_mul(2)?.max(4).checked_next_power_of_two()?;
    let count = u32::try_from(capacity).ok()?;
    let mask = count - 1;
    let base = 16usize.checked_add(capacity.checked_mul(16)?)?;
    let mut slab = vec![0u8; base.checked_add(n.checked_mul(4)?)?];
    let mut slots = Vec::with_capacity(n);
    for (word, value) in slab[..16].chunks_exact_mut(4).zip([CSR_MAGIC_U32, mask, count, n as u32]) {
        word.copy_from_slice(&value.to_le_bytes());
    }
    for row in rows {
        let key = hash(row)?;
        if key == 0 { return None; }
        let mut slot = key as u32 & mask;
        // The load factor never exceeds 1/2, so an empty slot exists.
        loop {
            let at = 16 + slot as usize * 16;
            let stored = u64::from_le_bytes(slab[at..at + 8].try_into().unwrap());
            if stored == 0 || stored == key {
                slab[at..at + 8].copy_from_slice(&key.to_le_bytes());
                let start = &mut slab[at + 8..at + 12];
                let size = u32::from_le_bytes(start[..].try_into().unwrap());
                start.copy_from_slice(&(size + 1).to_le_bytes());
                slots.push(slot);
                break;
            }
            slot = (slot + 1) & mask;
        }
    }

    let mut next = 0u32;
    for (id, slot) in slots.into_iter().enumerate() {
        let at = 16 + slot as usize * 16;
        let size_or_start = u32::from_le_bytes(slab[at + 8..at + 12].try_into().unwrap());
        let used = u32::from_le_bytes(slab[at + 12..at + 16].try_into().unwrap());
        let start = if used == 0 {
            let start = next;
            next += size_or_start;
            slab[at + 8..at + 12].copy_from_slice(&start.to_le_bytes());
            start
        } else {
            size_or_start
        };
        slab[at + 12..at + 16].copy_from_slice(&(used + 1).to_le_bytes());
        let pos = base + (start + used) as usize * 4;
        slab[pos..pos + 4].copy_from_slice(&(id as u32).to_le_bytes());
    }
    debug_assert_eq!(next as usize, n);
    Some(slab)
}

fn encode_xidt_slab(col: &str, sc: &CsrKeyScalar, rows: &[RelVal]) -> Option<Vec<u8>> {
    encode_xidt(rows, |row| {
        let RelVal::Record { fields, .. } = row else { return None };
        let (_, value) = fields.iter().find(|(k, _)| k == col)?;
        hash_rel_scalar(sc, value)
    })
}

fn encode_xidt_pair_slab(
    c1: &str,
    c2: &str,
    sc1: &CsrKeyScalar,
    sc2: &CsrKeyScalar,
    rows: &[RelVal],
) -> Option<Vec<u8>> {
    encode_xidt(rows, |row| {
        let RelVal::Record { fields, .. } = row else { return None };
        let (_, a) = fields.iter().find(|(k, _)| k == c1)?;
        let (_, b) = fields.iter().find(|(k, _)| k == c2)?;
        Some(csr_hash_pair_u64(hash_rel_scalar(sc1, a)?, hash_rel_scalar(sc2, b)?))
    })
}

fn encode_xidt_tuple_fst_slab(sc: &CsrKeyScalar, rows: &[RelVal]) -> Option<Vec<u8>> {
    encode_xidt(rows, |row| {
        let RelVal::Tuple(xs) = row else { return None };
        hash_rel_scalar(sc, xs.first()?)
    })
}

#[test]
fn xidt_preserves_first_seen_groups_and_row_order_across_wraparound() {
    // All three keys start at slot 15. Equal hashes must share one row range.
    let keys = [31u64, 15, 31, 47, 15];
    let rows = keys.map(|n| RelVal::Int(n.into()));
    let mut hashes = keys.into_iter();
    let slab = encode_xidt(&rows, |_| hashes.next()).unwrap();
    let mut expected = Vec::new();
    for word in [CSR_MAGIC_U32, 15, 16, 5] {
        expected.extend(word.to_le_bytes());
    }
    for slot in 0..16 {
        let (hash, start, len): (u64, u32, u32) = match slot {
            15 => (31, 0, 2),
            0 => (15, 2, 2),
            1 => (47, 4, 1),
            _ => (0, 0, 0),
        };
        expected.extend(hash.to_le_bytes());
        expected.extend(start.to_le_bytes());
        expected.extend(len.to_le_bytes());
    }
    for id in [0u32, 2, 1, 4, 3] {
        expected.extend(id.to_le_bytes());
    }
    assert_eq!(slab, expected);
    assert_eq!(encode_xidt(&[], |_| None).unwrap().len(), 80);
    assert!(encode_xidt(&rows, |_| None).is_none());
    assert!(encode_xidt(&rows, |_| Some(0)).is_none());
}

fn collect_rec_schemas(modules: &[Module]) -> HashMap<String, Vec<(String, Type)>> {
    let mut schemas = HashMap::new();
    for m in modules {
        for d in &m.decls {
            let mut inner = d;
            while let Decl::Attributed { inner: sub, .. } = inner {
                inner = sub;
            }
            if let Decl::Data(dd) = inner {
                if let DataBody::Record { fields, .. } = &dd.body {
                    let key = format!("{}/{}", m.name.text, dd.name.text);
                    let columns = fields.iter().filter_map(|field| field.as_field())
                        .map(|field| (field.name.text.clone(), field.ty.clone())).collect();
                    schemas.insert(key, columns);
                }
            }
        }
    }
    schemas
}

#[crate::grows_stack]
fn reify_rel_val(
    sp: Span,
    hint_ty: Option<&Type>,
    val: &RelVal,
) -> Option<Term> {
    match val {
        RelVal::Unit => Some(Term::Unit(sp)),
        RelVal::Bool(true) => Some(mk_con(None, "True", sp)),
        RelVal::Bool(false) => Some(mk_con(None, "False", sp)),
        RelVal::Int(n) => {
            if *n >= 0 {
                Some(Term::Int(n.to_string(), sp))
            } else {
                Some(Term::Neg(Box::new(Term::Int((-n).to_string(), sp)), sp))
            }
        }
        RelVal::Nat(n) => Some(Term::Int(n.to_string(), sp)),
        RelVal::Char(c) => Some(Term::Char(c.to_string(), sp)),
        RelVal::Str(s) => Some(Term::Str(s.clone(), sp)),
        RelVal::Sym(s) => Some(Term::Sym(s.clone(), sp)),
        RelVal::ModPath(p) => Some(mk_app(
            mk_con(Some("__cinch_rel_r"), "ModulePath", sp),
            vec![Term::Str(p.clone(), sp)],
            sp,
        )),
        RelVal::SpanVal(l, c) => Some(mk_app(
            mk_con(Some("__cinch_rel_r"), "Span", sp),
            vec![Term::Int(l.to_string(), sp), Term::Int(c.to_string(), sp)],
            sp,
        )),
        RelVal::Option(None) => Some(mk_con(None, "None", sp)),
        RelVal::Option(Some(inner)) => {
            let inner_ty = hint_ty.and_then(|t| match flatten_type_app(t).1.as_slice() {
                [ity] => Some(*ity),
                _ => None,
            });
            let ie = reify_rel_val(sp, inner_ty, inner)?;
            Some(mk_app(mk_con(None, "Some", sp), vec![ie], sp))
        }
        RelVal::List(xs) => {
            let el_ty = hint_ty.and_then(|t| match flatten_type_app(t).1.as_slice() {
                [ety] => Some(*ety),
                _ => None,
            });
            let mut out = Vec::with_capacity(xs.len());
            for x in xs {
                out.push(reify_rel_val(sp, el_ty, x)?);
            }
            Some(Term::List(out, sp))
        }
        RelVal::Tuple(xs) => {
            let tys: Vec<Option<&Type>> = match hint_ty {
                Some(Type::Tuple(ts, _)) => ts.iter().map(Some).collect(),
                _ => Vec::new(),
            };
            let mut out = Vec::with_capacity(xs.len());
            for (i, x) in xs.iter().enumerate() {
                out.push(reify_rel_val(sp, tys.get(i).copied().flatten(), x)?);
            }
            Some(Term::Tuple(out, sp))
        }
        RelVal::Con(cname, args) => {
            let head = Term::Con(mk_con_path(cname, sp));
            if args.is_empty() {
                Some(head)
            } else {
                let mut out = Vec::with_capacity(args.len());
                for a in args {
                    out.push(reify_rel_val(sp, None, a)?);
                }
                Some(mk_app(head, out, sp))
            }
        }
        RelVal::Record { con, fields } => {
            // Preserve hygienic `__cinch_rel_*` constructors (such as
            // `__cinch_rel_a/Attached`) even when `hint_ty` carries an
            // unqualified name from another module's signature.
            let rctor_opt = if let Some(cname) = con.as_deref().filter(|c| c.starts_with("__cinch_rel_")) {
                Some(mk_con_path(cname, sp))
            } else {
                match hint_ty.map(flatten_type_app) {
                    Some((Type::Con(cp, _), _)) => Some(cp.clone()),
                    _ => con.as_deref().map(|name| mk_con_path(name, sp)),
                }
            };
            let mut finits = Vec::with_capacity(fields.len());
            for (k, fv) in fields {
                let ve = reify_rel_val(sp, None, fv)?;
                finits.push(RecordFieldInit::Field {
                    path: vec![OpticSeg::Field(Name::new(k, sp))],
                    value: Some(ve),
                    span: sp,
                });
            }
            Some(Term::Record {
                con: rctor_opt,
                spread: None,
                fields: finits,
                span: sp,
            })
        }
        _ => None,
    }
}

fn pair_label(a: &str, b: &str) -> String {
    format!("{a}+{b}")
}

// Keep the declaration path intact. Only the table ABI needs a text label.
#[derive(PartialEq, Eq)]
enum IndexColumns {
    Single(String),
    Pair(String, String),
}

#[crate::grows_stack]
fn collect_indexed_columns(
    scope: &ProbeScope<'_>,
    term: &Term,
    out: &mut Vec<(String, IndexColumns)>,
) {
    if let Some(probe) = scope.probe(term) {
        let request = match probe {
            IndexProbe::Single { table_key, column, .. } => (table_key, IndexColumns::Single(column)),
            IndexProbe::Pair { table_key, c1, c2, .. } => (table_key, IndexColumns::Pair(c1, c2)),
        };
        if !out.contains(&request) {
            out.push(request);
        }
    }
    match term {
        Term::App(f, args, _) => {
            collect_indexed_columns(scope, f, out);
            for a in args {
                collect_indexed_columns(scope, a, out);
            }
        }
        Term::Lam(_, b, _)
        | Term::Ann(b, _, _)
        | Term::Neg(b, _)
        | Term::Proj(b, _, _)
        | Term::TypeApp(b, _, _) => collect_indexed_columns(scope, b, out),
        Term::Let(ds, b, _) | Term::Letrec(ds, b, _) => {
            for ld in ds {
                if let LocalDecl::Eq { body, .. }
                | LocalDecl::Bind { body, .. }
                | LocalDecl::Lazy { body, .. } = ld
                {
                    collect_indexed_columns(scope, body, out);
                }
            }
            collect_indexed_columns(scope, b, out);
        }
        Term::If { cond, then, els, .. } => {
            collect_indexed_columns(scope, cond, out);
            collect_indexed_columns(scope, then, out);
            collect_indexed_columns(scope, els, out);
        }
        Term::Case(scrut, alts, _) => {
            collect_indexed_columns(scope, scrut, out);
            for a in alts {
                if let Some(arm) = a.as_arm() {
                    collect_indexed_columns(scope, &arm.body, out);
                }
            }
        }
        Term::Tuple(xs, _) | Term::List(xs, _) => {
            for x in xs {
                collect_indexed_columns(scope, x, out);
            }
        }
        Term::Do { stmts, .. } => {
            for s in stmts {
                match s {
                    DoStmt::Bind { term: t, .. }
                    | DoStmt::Using { term: t, .. }
                    | DoStmt::Expr { term: t, .. } => {
                        collect_indexed_columns(scope, t, out);
                    }
                    DoStmt::Let { decls, .. } => {
                        for ld in decls {
                            if let LocalDecl::Eq { body, .. }
                            | LocalDecl::Bind { body, .. }
                            | LocalDecl::Lazy { body, .. } = ld
                            {
                                collect_indexed_columns(scope, body, out);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
}

fn ctor_arg_types(mut ty: &Type) -> Vec<Type> {
    let mut out = Vec::new();
    loop {
        match ty {
            Type::Forall(_, inner, _)
            | Type::Constraint(_, inner, _)
            | Type::SpliceConstraint(_, inner, _)
            | Type::Comp(_, inner, _) => {
                ty = inner;
            }
            Type::Fun { arg, res, .. } | Type::DepFun(_, arg, _, res, _) => {
                out.push((**arg).clone());
                ty = res;
            }
            _ => break,
        }
    }
    out
}

#[crate::grows_stack]
fn synth_dense_tag_term(sp: Span, depth: usize, shape: &DenseKeyShape, key_e: &Term) -> Term {
    match shape {
        DenseKeyShape::Unit => Term::Int("0".into(), sp),
        DenseKeyShape::Bool => Term::If {
            cond: Box::new(key_e.clone()),
            then: Box::new(Term::Int("1".into(), sp)),
            els: Box::new(Term::Int("0".into(), sp)),
            cond_attrs: Default::default(),
            then_attrs: Default::default(),
            else_attrs: Default::default(),
            span: sp,
        },
        DenseKeyShape::Enum(ctors) => {
            let mut alts = Vec::with_capacity(ctors.len().max(1));
            if ctors.is_empty() {
                alts.push(Alt::Arm(AltArm {
                    attrs: Vec::new(),
                    pat: Pat::Wild(sp),
                    guard: None,
                    guard_attrs: Vec::new(),
                    body: Term::Int("0".into(), sp),
                    span: sp,
                }));
            } else {
                for (idx, c) in ctors.iter().enumerate() {
                    alts.push(Alt::Arm(AltArm {
                        attrs: Vec::new(),
                        pat: Pat::Con(mk_con_path(c, sp), Vec::new(), sp),
                        guard: None,
                        guard_attrs: Vec::new(),
                        body: Term::Int(idx.to_string(), sp),
                        span: sp,
                    }));
                }
            }
            Term::Case(Box::new(key_e.clone()), alts, sp)
        }
        DenseKeyShape::Option(inner, _) => {
            let vnm = format!("__dt_opt_{depth}");
            let inner_tag = synth_dense_tag_term(sp, depth + 1, inner, &mk_var(None, &vnm, sp));
            let plus_one = mk_app(
                mk_var(Some("__cinch_rel_m"), "wrapping-add-u64", sp),
                vec![Term::Int("1".into(), sp), inner_tag],
                sp,
            );
            let alts = vec![
                Alt::Arm(AltArm {
                    attrs: Vec::new(),
                    pat: Pat::Con(mk_con_path("None", sp), Vec::new(), sp),
                    guard: None,
                    guard_attrs: Vec::new(),
                    body: Term::Int("0".into(), sp),
                    span: sp,
                }),
                Alt::Arm(AltArm {
                    attrs: Vec::new(),
                    pat: Pat::Con(
                        mk_con_path("Some", sp),
                        vec![Pat::Var(Name::new(&vnm, sp), sp)],
                        sp,
                    ),
                    guard: None,
                    guard_attrs: Vec::new(),
                    body: plus_one,
                    span: sp,
                }),
            ];
            Term::Case(Box::new(key_e.clone()), alts, sp)
        }
        DenseKeyShape::Pair(s1, s2, _) => {
            let card2 = s2.cardinality();
            let va = format!("__dt_fst_{depth}");
            let vb = format!("__dt_snd_{depth}");
            let t1 = synth_dense_tag_term(sp, depth + 1, s1, &mk_var(None, &va, sp));
            let t2 = synth_dense_tag_term(sp, depth + 1, s2, &mk_var(None, &vb, sp));
            let scaled = mk_app(
                mk_var(Some("__cinch_rel_m"), "wrapping-mul-u64", sp),
                vec![t1, Term::Int(card2.to_string(), sp)],
                sp,
            );
            let summed = mk_app(
                mk_var(Some("__cinch_rel_m"), "wrapping-add-u64", sp),
                vec![scaled, t2],
                sp,
            );
            let alts = vec![Alt::Arm(AltArm {
                attrs: Vec::new(),
                pat: Pat::Tuple(
                    vec![
                        Pat::Var(Name::new(&va, sp), sp),
                        Pat::Var(Name::new(&vb, sp), sp),
                    ],
                    sp,
                ),
                guard: None,
                guard_attrs: Vec::new(),
                body: summed,
                span: sp,
            })];
            Term::Case(Box::new(key_e.clone()), alts, sp)
        }
    }
}

fn synth_csr_hash_fn_term(sp: Span, sc: &CsrKeyScalar) -> Term {
    match sc {
        CsrKeyScalar::Enum(ctors) => {
            let arg = mk_var(None, "__ek", sp);
            let tag = synth_dense_tag_term(sp, 0, &DenseKeyShape::Enum(ctors.clone()), &arg);
            Term::Lam(
                vec![Pat::Var(Name::new("__ek", sp), sp)],
                Box::new(mk_app(t_helper("csr-hash-u64", sp), vec![tag], sp)),
                sp,
            )
        }
        _ => t_helper(sc.hash_helper(), sp),
    }
}

fn lookup_table_csr_single<'a>(
    tkey: &str,
    col: &str,
    specs: &'a [IndexedTableSpec],
) -> Option<(&'a IndexedTableSpec, CsrKeyScalar)> {
    let it = specs.iter().find(|s| s.tbl_key == tkey)?;
    for entry in &it.cols {
        if let CsrIndexEntry::Single(c, sc) = entry {
            if c == col {
                return Some((it, sc.clone()));
            }
        }
    }
    None
}

fn lookup_table_csr_pair<'a>(
    tkey: &str,
    c1: &str,
    c2: &str,
    specs: &'a [IndexedTableSpec],
) -> Option<(&'a IndexedTableSpec, CsrKeyScalar, CsrKeyScalar)> {
    let it = specs.iter().find(|s| s.tbl_key == tkey)?;
    for entry in &it.cols {
        if let CsrIndexEntry::Pair(ec1, ec2, sc1, sc2) = entry {
            if ec1 == c1 && ec2 == c2 {
                return Some((it, sc1.clone(), sc2.clone()));
            }
        }
    }
    None
}

fn tbl_as_table_term(sp: Span, tspec: &IndexedTableSpec, tbl_vp: &VarPath) -> Term {
    let base = Term::Var(tbl_vp.clone());
    if tspec.is_total {
        mk_app(t_helper("total-to-table", sp), vec![base], sp)
    } else {
        base
    }
}

fn is_scope_fn_term(allowed: &[String], term: &Term) -> bool {
    head_var_name(term).is_some_and(|raw| {
        let norm = raw.replace('.', "/");
        allowed.contains(&norm)
    })
}

fn match_lookup_total_call(scope: &ProbeScope<'_>, term: &Term) -> Option<(Span, Term, VarPath)> {
    let (head, args) = flatten_call(term);
    if is_scope_fn_term(&scope.lookup_total_names, head) && args.len() == 2 {
        if let Term::Var(vp) = args[1] {
            return Some((term.span(), args[0].clone(), vp.clone()));
        }
    }
    None
}

fn match_equiv_rep_call(scope: &ProbeScope<'_>, term: &Term) -> Option<(Span, Term, VarPath)> {
    let (head, args) = flatten_call(term);
    if is_scope_fn_term(&scope.equiv_rep_names, head) && args.len() == 2 {
        if let Term::Var(vp) = args[1] {
            return Some((term.span(), args[0].clone(), vp.clone()));
        }
    }
    None
}

fn match_same_equiv_call(
    scope: &ProbeScope<'_>,
    term: &Term,
) -> Option<(Span, Term, Term, VarPath)> {
    let (head, args) = flatten_call(term);
    if is_scope_fn_term(&scope.same_equiv_names, head) && args.len() == 3 {
        if let Term::Var(vp) = args[2] {
            return Some((term.span(), args[0].clone(), args[1].clone(), vp.clone()));
        }
    }
    None
}

// Keep the surrounding one, do and pure applications intact. None of those
// bindings is established by recognizing the inner probe.
#[crate::grows_stack]
fn rewrite_csr_probes(
    scope: &ProbeScope<'_>,
    specs: &[IndexedTableSpec],
    term: &Term,
) -> Term {
    match scope.probe(term) {
        Some(IndexProbe::Single {
            table_key,
            column,
            project,
            want,
            source,
        }) => {
            if let Some((tspec, sc)) = lookup_table_csr_single(&table_key, &column, specs) {
                let sp = term.span();
                let hk = synth_csr_hash_fn_term(sp, &sc);
                let want1 = rewrite_csr_probes(scope, specs, want);
                let tbl_arg = tbl_as_table_term(sp, tspec, source);
                return mk_app(
                    p_helper("by-index", sp),
                    vec![Term::Str(column, sp), hk, project.clone(), want1, tbl_arg],
                    sp,
                );
            }
        }
        Some(IndexProbe::Pair {
            table_key,
            c1,
            c2,
            want,
            source,
        }) => {
            if let Some((tspec, sc1, sc2)) = lookup_table_csr_pair(&table_key, &c1, &c2, specs) {
                let sp = term.span();
                let hk1 = synth_csr_hash_fn_term(sp, &sc1);
                let hk2 = synth_csr_hash_fn_term(sp, &sc2);
                let col_lit = Term::Str(pair_label(&c1, &c2), sp);
                let p1 = mk_field_optic(&c1, sp);
                let p2 = mk_field_optic(&c2, sp);
                let want1 = rewrite_csr_probes(scope, specs, want);
                let tbl_arg = tbl_as_table_term(sp, tspec, source);
                if let Term::Tuple(items, _) = &want1 {
                    if items.len() == 2 {
                        return mk_app(
                            p_helper("by-index2", sp),
                            vec![
                                col_lit,
                                hk1,
                                hk2,
                                p1,
                                items[0].clone(),
                                p2,
                                items[1].clone(),
                                tbl_arg,
                            ],
                            sp,
                        );
                    }
                }
                return mk_app(
                    p_helper("by-index2-pair", sp),
                    vec![col_lit, hk1, hk2, p1, p2, want1, tbl_arg],
                    sp,
                );
            }
        }
        None => {}
    }

    if let Some((lsp, key_e, tbl_vp)) = match_lookup_total_call(scope, term) {
        let raw_tbl = var_path_string(&tbl_vp);
        if let Some(tkey) = resolve_in_scope(scope.tables, &raw_tbl) {
            if let Some(tspec) = specs.iter().find(|s| s.tbl_key == tkey && s.is_total) {
                if let Some(dshape) = &tspec.dense_key {
                    let key1 = rewrite_csr_probes(scope, specs, &key_e);
                    let tag_e = synth_dense_tag_term(lsp, 0, dshape, &key1);
                    return mk_app(
                        t_helper("lookup-total-dense", lsp),
                        vec![tag_e, Term::Var(tbl_vp)],
                        lsp,
                    );
                }
            }
        }
    }

    if let Some((esp, x_e, tbl_vp)) = match_equiv_rep_call(scope, term) {
        let raw_tbl = var_path_string(&tbl_vp);
        if let Some(tkey) = resolve_in_scope(scope.tables, &raw_tbl) {
            if let Some(tspec) = specs.iter().find(|s| s.tbl_key == tkey && s.is_equiv) {
                if let Some(sc) = &tspec.equiv_scalar {
                    let x1 = rewrite_csr_probes(scope, specs, &x_e);
                    let hk = synth_csr_hash_fn_term(esp, sc);
                    return mk_app(
                        t_helper("equiv-rep-index", esp),
                        vec![hk, x1, Term::Var(tbl_vp)],
                        esp,
                    );
                }
            }
        }
    }

    if let Some((esp, x_e, y_e, tbl_vp)) = match_same_equiv_call(scope, term) {
        let raw_tbl = var_path_string(&tbl_vp);
        if let Some(tkey) = resolve_in_scope(scope.tables, &raw_tbl) {
            if let Some(tspec) = specs.iter().find(|s| s.tbl_key == tkey && s.is_equiv) {
                if let Some(sc) = &tspec.equiv_scalar {
                    let x1 = rewrite_csr_probes(scope, specs, &x_e);
                    let y1 = rewrite_csr_probes(scope, specs, &y_e);
                    let hk = synth_csr_hash_fn_term(esp, sc);
                    return mk_app(
                        t_helper("same-equiv-index?", esp),
                        vec![hk, x1, y1, Term::Var(tbl_vp)],
                        esp,
                    );
                }
            }
        }
    }

    match term {
        Term::App(f, args, sp) => Term::App(
            Box::new(rewrite_csr_probes(scope, specs, f)),
            args.iter()
                .map(|a| rewrite_csr_probes(scope, specs, a))
                .collect(),
            *sp,
        ),
        Term::Proj(b, f, sp) => Term::Proj(
            Box::new(rewrite_csr_probes(scope, specs, b)),
            f.clone(),
            *sp,
        ),
        Term::Neg(x, sp) => Term::Neg(Box::new(rewrite_csr_probes(scope, specs, x)), *sp),
        Term::Ann(x, ty, sp) => Term::Ann(
            Box::new(rewrite_csr_probes(scope, specs, x)),
            ty.clone(),
            *sp,
        ),
        Term::TypeApp(x, ty, sp) => Term::TypeApp(
            Box::new(rewrite_csr_probes(scope, specs, x)),
            ty.clone(),
            *sp,
        ),
        Term::If {
            cond,
            then,
            els,
            cond_attrs,
            then_attrs,
            else_attrs,
            span,
        } => Term::If {
            cond: Box::new(rewrite_csr_probes(scope, specs, cond)),
            then: Box::new(rewrite_csr_probes(scope, specs, then)),
            els: Box::new(rewrite_csr_probes(scope, specs, els)),
            cond_attrs: cond_attrs.clone(),
            then_attrs: then_attrs.clone(),
            else_attrs: else_attrs.clone(),
            span: *span,
        },
        Term::Tuple(xs, sp) => Term::Tuple(
            xs.iter()
                .map(|x| rewrite_csr_probes(scope, specs, x))
                .collect(),
            *sp,
        ),
        Term::List(xs, sp) => Term::List(
            xs.iter()
                .map(|x| rewrite_csr_probes(scope, specs, x))
                .collect(),
            *sp,
        ),
        Term::Record {
            con,
            spread,
            fields,
            span,
        } => Term::Record {
            con: con.clone(),
            spread: spread
                .as_ref()
                .map(|s| Box::new(rewrite_csr_probes(scope, specs, s))),
            fields: fields
                .iter()
                .map(|fi| match fi {
                    RecordFieldInit::Field {
                        path,
                        value: Some(v),
                        span: fsp,
                    } => RecordFieldInit::Field {
                        path: path.clone(),
                        value: Some(rewrite_csr_probes(scope, specs, v)),
                        span: *fsp,
                    },
                    other => other.clone(),
                })
                .collect(),
            span: *span,
        },
        Term::Do {
            provider,
            stmts,
            span,
        } => Term::Do {
            provider: provider.clone(),
            stmts: stmts
                .iter()
                .enumerate()
                .map(|(i, s)| match s {
                    DoStmt::Bind {
                        pat,
                        term: t,
                        fallible,
                        span: bsp,
                    } if i == 0 => DoStmt::Bind {
                        pat: pat.clone(),
                        term: rewrite_csr_probes(scope, specs, t),
                        fallible: *fallible,
                        span: *bsp,
                    },
                    DoStmt::Expr { term: t, span: esp } if i == 0 => DoStmt::Expr {
                        term: rewrite_csr_probes(scope, specs, t),
                        span: *esp,
                    },
                    other => other.clone(),
                })
                .collect(),
            span: *span,
        },
        _ => term.clone(),
    }
}

#[crate::grows_stack]
fn term_uses_alias(alias: &str, term: &Term) -> bool {
    match term {
        Term::Var(vp) => vp.quals.first().is_some_and(|q| q.text == alias),
        Term::Con(cp) => cp.segments.first().is_some_and(|s| s.text == alias),
        Term::App(f, args, _) => {
            term_uses_alias(alias, f) || args.iter().any(|a| term_uses_alias(alias, a))
        }
        Term::Lam(_, b, _)
        | Term::Ann(b, _, _)
        | Term::Neg(b, _)
        | Term::Proj(b, _, _)
        | Term::TypeApp(b, _, _) => term_uses_alias(alias, b),
        Term::Let(ds, b, _) | Term::Letrec(ds, b, _) => {
            ds.iter().any(|ld| match ld {
                LocalDecl::Eq { body, .. }
                | LocalDecl::Bind { body, .. }
                | LocalDecl::Lazy { body, .. } => term_uses_alias(alias, body),
                LocalDecl::Sig { .. } => false,
            }) || term_uses_alias(alias, b)
        }
        Term::If { cond, then, els, .. } => {
            term_uses_alias(alias, cond)
                || term_uses_alias(alias, then)
                || term_uses_alias(alias, els)
        }
        Term::Case(scrut, alts, _) => {
            term_uses_alias(alias, scrut)
                || alts
                    .iter()
                    .any(|a| a.as_arm().is_some_and(|arm| term_uses_alias(alias, &arm.body)))
        }
        Term::Tuple(xs, _) | Term::List(xs, _) => xs.iter().any(|x| term_uses_alias(alias, x)),
        Term::Record { con, spread, fields, .. } => {
            con.as_ref()
                .is_some_and(|cp| cp.segments.first().is_some_and(|s| s.text == alias))
                || spread.as_ref().is_some_and(|s| term_uses_alias(alias, s))
                || fields.iter().any(|fi| match fi {
                    RecordFieldInit::Field { value: Some(v), .. } => term_uses_alias(alias, v),
                    _ => false,
                })
        }
        Term::Do { stmts, .. } => stmts.iter().any(|s| match s {
            DoStmt::Bind { term: t, .. }
            | DoStmt::Using { term: t, .. }
            | DoStmt::Expr { term: t, .. } => term_uses_alias(alias, t),
            DoStmt::Let { decls, .. } => decls.iter().any(|ld| match ld {
                LocalDecl::Eq { body, .. }
                | LocalDecl::Bind { body, .. }
                | LocalDecl::Lazy { body, .. } => term_uses_alias(alias, body),
                LocalDecl::Sig { .. } => false,
            }),
            _ => false,
        }),
        _ => false,
    }
}

fn type_uses_alias(alias: &str, ty: &Type) -> bool {
    match ty {
        Type::Con(cp, _) => cp.segments.first().is_some_and(|s| s.text == alias),
        Type::App(f, a, _) => type_uses_alias(alias, f) || type_uses_alias(alias, a),
        Type::Tuple(ts, _) => ts.iter().any(|t| type_uses_alias(alias, t)),
        _ => false,
    }
}

fn decl_uses_alias(alias: &str, d: &Decl) -> bool {
    match d {
        Decl::ValueSig { ty, .. } => type_uses_alias(alias, ty),
        Decl::Equation { eq, .. } => {
            term_uses_alias(alias, &eq.body)
                || eq.locals.iter().any(|ld| match ld {
                    LocalDecl::Eq { body, .. }
                    | LocalDecl::Bind { body, .. }
                    | LocalDecl::Lazy { body, .. } => term_uses_alias(alias, body),
                    LocalDecl::Sig { .. } => false,
                })
        }
        Decl::Instance(inst) => inst.methods.iter().any(|eq| term_uses_alias(alias, &eq.body)),
        Decl::Attributed { inner, .. } => decl_uses_alias(alias, inner),
        _ => false,
    }
}

fn ensure_rel_helper_imports(m: &mut Module) {
    let sp = m.span;
    let helpers = [
        ("prim/rel", "__cinch_rel_prim"),
        ("data/query", "__cinch_rel_q"),
        ("data/table", "__cinch_rel_t"),
        ("data/array", "__cinch_rel_arr"),
        ("meta/attr", "__cinch_rel_a"),
        ("data/reflect", "__cinch_rel_r"),
        ("data/machine", "__cinch_rel_m"),
        ("mem/heap", "__cinch_rel_heap"),
    ];
    let mut new_imports = Vec::new();
    for (mod_path, alias) in helpers {
        if m.name.text == mod_path {
            continue;
        }
        let used = m.decls.iter().any(|d| decl_uses_alias(alias, d));
        let already = m
            .imports
            .iter()
            .any(|imp| imp.alias.as_ref().is_some_and(|a| a.text == alias));
        if used && !already {
            let imp = Import {
                path: ModPath {
                    segments: mod_path.split('/').map(|s| Name::new(s, sp)).collect(),
                },
                alias: Some(Name::new(alias, sp)),
                args: Vec::new(),
                members: Vec::new(),
                hidden: Vec::new(),
                span: sp,
            };
            m.imports.push(imp.clone());
            new_imports.push(Decl::Import(imp));
        }
    }
    if !new_imports.is_empty() {
        new_imports.append(&mut m.decls);
        m.decls = new_imports;
    }
}

fn collect_pat_bound_names(pat: &Pat, out: &mut HashSet<String>) {
    match pat {
        Pat::Var(n, _) => {
            if n.text != "_" {
                out.insert(n.text.clone());
            }
        }
        Pat::As(n, inner, _) => {
            if n.text != "_" {
                out.insert(n.text.clone());
            }
            collect_pat_bound_names(inner, out);
        }
        Pat::Con(_, ps, _) | Pat::Tuple(ps, _) | Pat::List(ps, _) => {
            for p in ps {
                collect_pat_bound_names(p, out);
            }
        }
        Pat::Cons(a, b, _) => {
            collect_pat_bound_names(a, out);
            collect_pat_bound_names(b, out);
        }
        Pat::Record { fields, .. } => {
            for f in fields {
                if let PatRecordField::Field(n, opt_p) = f {
                    match opt_p {
                        Some(p) => collect_pat_bound_names(p, out),
                        None => {
                            if n.text != "_" {
                                out.insert(n.text.clone());
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

#[crate::grows_stack]
fn rewrite_ext_attr_refs_in_term(
    sc: &ValueScope,
    ext_map: &HashMap<String, String>,
    bound: &HashSet<String>,
    term: &mut Term,
    used: &mut HashSet<String>,
) {
    match term {
        Term::Var(vp) => {
            if vp.quals.is_empty() && bound.contains(&vp.name.text) {
                return;
            }
            let raw = var_path_string(vp);
            if let Some(tkey) = resolve_in_scope(sc, &raw) {
                if let Some(local_name) = ext_map.get(&tkey) {
                    used.insert(tkey);
                    let sp = vp.span();
                    *vp = VarPath {
                        quals: Vec::new(),
                        name: Name::new(local_name, sp),
                    };
                }
            }
        }
        Term::App(f, args, _) => {
            rewrite_ext_attr_refs_in_term(sc, ext_map, bound, f, used);
            for a in args {
                rewrite_ext_attr_refs_in_term(sc, ext_map, bound, a, used);
            }
        }
        Term::Lam(pats, b, _) => {
            let mut inner = bound.clone();
            for p in pats {
                collect_pat_bound_names(p, &mut inner);
            }
            rewrite_ext_attr_refs_in_term(sc, ext_map, &inner, b, used);
        }
        Term::Ann(b, _, _)
        | Term::Neg(b, _)
        | Term::Proj(b, _, _)
        | Term::TypeApp(b, _, _)
        | Term::CpsWrap(b, _) => {
            rewrite_ext_attr_refs_in_term(sc, ext_map, bound, b, used);
        }
        Term::Let(ds, b, _) | Term::Letrec(ds, b, _) => {
            let mut inner = bound.clone();
            for ld in ds.iter() {
                match ld {
                    LocalDecl::Eq { name, .. } => {
                        inner.insert(name.text.clone());
                    }
                    LocalDecl::Bind { pat, .. } | LocalDecl::Lazy { pat, .. } => {
                        collect_pat_bound_names(pat, &mut inner);
                    }
                    LocalDecl::Sig { .. } => {}
                }
            }
            for ld in ds.iter_mut() {
                match ld {
                    LocalDecl::Eq { pats, body, .. } => {
                        let mut eb = inner.clone();
                        for p in pats {
                            collect_pat_bound_names(p, &mut eb);
                        }
                        rewrite_ext_attr_refs_in_term(sc, ext_map, &eb, body, used);
                    }
                    LocalDecl::Bind { body, .. } | LocalDecl::Lazy { body, .. } => {
                        rewrite_ext_attr_refs_in_term(sc, ext_map, &inner, body, used);
                    }
                    LocalDecl::Sig { .. } => {}
                }
            }
            rewrite_ext_attr_refs_in_term(sc, ext_map, &inner, b, used);
        }
        Term::If { cond, then, els, .. } => {
            rewrite_ext_attr_refs_in_term(sc, ext_map, bound, cond, used);
            rewrite_ext_attr_refs_in_term(sc, ext_map, bound, then, used);
            rewrite_ext_attr_refs_in_term(sc, ext_map, bound, els, used);
        }
        Term::Case(scrut, alts, _) => {
            rewrite_ext_attr_refs_in_term(sc, ext_map, bound, scrut, used);
            for alt in alts {
                if let Alt::Arm(arm) = alt {
                    let mut inner = bound.clone();
                    collect_pat_bound_names(&arm.pat, &mut inner);
                    if let Some(g) = &mut arm.guard {
                        rewrite_ext_attr_refs_in_term(sc, ext_map, &inner, g, used);
                    }
                    rewrite_ext_attr_refs_in_term(sc, ext_map, &inner, &mut arm.body, used);
                }
            }
        }
        Term::Tuple(xs, _) | Term::List(xs, _) => {
            for x in xs {
                rewrite_ext_attr_refs_in_term(sc, ext_map, bound, x, used);
            }
        }
        Term::Record { spread, fields, .. } => {
            if let Some(s) = spread {
                rewrite_ext_attr_refs_in_term(sc, ext_map, bound, s, used);
            }
            for fi in fields {
                if let RecordFieldInit::Field { value: Some(v), .. } = fi {
                    rewrite_ext_attr_refs_in_term(sc, ext_map, bound, v, used);
                }
            }
        }
        Term::Do { stmts, .. } => {
            let mut inner = bound.clone();
            for s in stmts {
                match s {
                    DoStmt::Bind { pat, term, .. } => {
                        rewrite_ext_attr_refs_in_term(sc, ext_map, &inner, term, used);
                        collect_pat_bound_names(pat, &mut inner);
                    }
                    DoStmt::Using { pat, term, close, .. } => {
                        rewrite_ext_attr_refs_in_term(sc, ext_map, &inner, term, used);
                        if let Some(c) = close {
                            rewrite_ext_attr_refs_in_term(sc, ext_map, &inner, c, used);
                        }
                        collect_pat_bound_names(pat, &mut inner);
                    }
                    DoStmt::Let { decls, .. } => {
                        for ld in decls.iter() {
                            match ld {
                                LocalDecl::Eq { name, .. } => {
                                    inner.insert(name.text.clone());
                                }
                                LocalDecl::Bind { pat, .. } | LocalDecl::Lazy { pat, .. } => {
                                    collect_pat_bound_names(pat, &mut inner);
                                }
                                LocalDecl::Sig { .. } => {}
                            }
                        }
                        for ld in decls.iter_mut() {
                            match ld {
                                LocalDecl::Eq { pats, body, .. } => {
                                    let mut eb = inner.clone();
                                    for p in pats {
                                        collect_pat_bound_names(p, &mut eb);
                                    }
                                    rewrite_ext_attr_refs_in_term(sc, ext_map, &eb, body, used);
                                }
                                LocalDecl::Bind { body, .. } | LocalDecl::Lazy { body, .. } => {
                                    rewrite_ext_attr_refs_in_term(sc, ext_map, &inner, body, used);
                                }
                                LocalDecl::Sig { .. } => {}
                            }
                        }
                    }
                    DoStmt::Expr { term, .. } => {
                        rewrite_ext_attr_refs_in_term(sc, ext_map, &inner, term, used);
                    }
                    DoStmt::Splice { body, .. } => {
                        rewrite_ext_attr_refs_in_term(sc, ext_map, &inner, body, used);
                    }
                }
            }
        }
        _ => {}
    }
}

fn rewrite_ext_attr_refs_in_eq(
    sc: &ValueScope,
    ext_map: &HashMap<String, String>,
    eq: &mut Equation,
    used: &mut HashSet<String>,
) {
    let mut bound = HashSet::new();
    for p in &eq.pats {
        collect_pat_bound_names(p, &mut bound);
    }
    for ld in &eq.locals {
        match ld {
            LocalDecl::Eq { name, .. } => {
                bound.insert(name.text.clone());
            }
            LocalDecl::Bind { pat, .. } | LocalDecl::Lazy { pat, .. } => {
                collect_pat_bound_names(pat, &mut bound);
            }
            LocalDecl::Sig { .. } => {}
        }
    }
    if let Some(g) = &mut eq.guard {
        rewrite_ext_attr_refs_in_term(sc, ext_map, &bound, g, used);
    }
    rewrite_ext_attr_refs_in_term(sc, ext_map, &bound, &mut eq.body, used);
    for ld in &mut eq.locals {
        match ld {
            LocalDecl::Eq { pats, body, .. } => {
                let mut eb = bound.clone();
                for p in pats {
                    collect_pat_bound_names(p, &mut eb);
                }
                rewrite_ext_attr_refs_in_term(sc, ext_map, &eb, body, used);
            }
            LocalDecl::Bind { body, .. } | LocalDecl::Lazy { body, .. } => {
                rewrite_ext_attr_refs_in_term(sc, ext_map, &bound, body, used);
            }
            LocalDecl::Sig { .. } => {}
        }
    }
}

// ---------------------------------------------------------------------------
// 8. Public Orchestrator: `transform_modules` / `transform_user_modules`
// ---------------------------------------------------------------------------

#[crate::grows_stack]
pub fn transform_user_modules(modules: &mut [Module], scx: &StagingCx) -> Result<()> {
    transform_modules(&[], modules, 0, scx)
}

#[crate::grows_stack]
pub fn transform_modules(
    prelude: &[Module],
    modules: &mut [Module],
    library_len: usize,
    scx: &StagingCx,
) -> Result<()> {
    // 1. Discover all top-level `Table` bindings, `TypedAttrDef`s, pure functions & `query` defs.
    let mut tables: Vec<TableDefInfo> = Vec::new();
    let mut attr_defs: Vec<TypedAttrDef> = Vec::new();
    let mut fn_defs: HashMap<String, Vec<Equation>> = HashMap::new();
    let mut all_qdefs: Vec<QueryDefInfo> = Vec::new();
    let mut imported_attr_keys: HashSet<String> = HashSet::new();

    for m in prelude.iter() {
        if is_stdlib_rel_mod(&m.name.text) {
            continue;
        }
        let mut sigs = HashMap::new();
        collect_mod_sigs(&m.decls, &mut sigs);
        let builders = table_builders(m);
        let before_attrs = attr_defs.len();
        discover_mod_tables(&m.name.text, &builders, &sigs, &m.decls, &mut tables, &mut attr_defs);
        for tad in &attr_defs[before_attrs..] {
            imported_attr_keys.insert(tad.key.clone());
        }
    }

    for (idx, m) in modules.iter().enumerate() {
        if is_stdlib_rel_mod(&m.name.text) {
            continue;
        }
        let is_lib = idx < library_len;
        let mut sigs = HashMap::new();
        collect_mod_sigs(&m.decls, &mut sigs);
        let builders = table_builders(m);
        let before_attrs = attr_defs.len();
        discover_mod_tables(&m.name.text, &builders, &sigs, &m.decls, &mut tables, &mut attr_defs);
        if is_lib {
            for tad in &attr_defs[before_attrs..] {
                imported_attr_keys.insert(tad.key.clone());
            }
        } else {
            all_qdefs.extend(collect_module_query_defs(m));
            for d in &m.decls {
                let mut inner = d;
                while let Decl::Attributed { inner: sub, .. } = inner {
                    inner = sub;
                }
                if let Decl::Equation { modifier, eq } = inner {
                    if modifier.as_ref().is_none_or(|md| md.text != "query") {
                        let key = format!("{}/{}", m.name.text, eq.name.text);
                        fn_defs.entry(key).or_default().push((**eq).clone());
                    }
                }
            }
        }
    }

    // Discover `Table Closed (Attached a)` attributes exported by imported `.cpk`
    // library interfaces (including `mem/heap.{no-alloc,in-place,allow-alloc,
    // global-heap,heap-promote}` and any library module with typed attributes).
    let existing_attr_keys: HashSet<String> = attr_defs.iter().map(|a| a.key.clone()).collect();
    discover_iface_typed_attrs(
        scx,
        &existing_attr_keys,
        &mut tables,
        &mut attr_defs,
        &mut imported_attr_keys,
    );

    let mut members: HashMap<&str, Vec<&str>> = HashMap::new();
    for key in fn_defs
        .keys()
        .chain(all_qdefs.iter().map(|q| &q.key))
        .chain(tables.iter().map(|t| &t.key))
        .chain(attr_defs.iter().map(|a| &a.key))
    {
        if let Some((owner, name)) = key.rsplit_once('/') {
            let entry = members.entry(owner).or_default();
            if !entry.contains(&name) {
                entry.push(name);
            }
        }
    }
    // The seed stages the user slice before it installs library interfaces.
    // Register the evaluator's query operations with their actual owner so
    // selections and aliases use the same path as application and graph edges.
    members.insert(
        "data/query",
        vec![
            "guard",
            "pure",
            "empty",
            "singleton",
            "from-list",
            "union",
            "each",
            "by",
            "into-query",
            "any?",
            "none?",
            "count",
            "one",
            "to-list",
            "to-set",
            "min",
            "max",
            "group-by",
            "sort-by",
            "fold",
            "fold-widen",
            "labeled",
            "explain",
            "explain-all",
            "trace-steps",
        ],
    );
    members.insert(
        "data/table",
        vec![
            "open",
            "open-keyed",
            "open-equiv",
            "equiv-from-pairs",
            "equiv-rep",
            "same-equiv?",
            "equiv-classes",
            "close",
            "close-total",
            "lookup-total",
            "total-to-table",
            "total-size",
            "from-list",
            "from-json",
            "to-array",
            "to-list",
            "to-set",
            "size",
            "is-empty",
            "member",
        ],
    );
    members.entry("data/bool").or_default().push("not");
    let values: HashMap<_, _> = modules.iter()
        .map(|m| (m.name.text.clone(), value_scope(m, &members)))
        .collect();
    for q in &mut all_qdefs {
        q.summary = classify_query_summary(&values[&q.mod_name], &q.pats, &q.body);
    }
    let qdef_map: HashMap<String, QueryDefInfo> = all_qdefs
        .iter()
        .map(|q| (q.key.clone(), q.clone()))
        .collect();
    // Insert targets, attributes and indexing require a table. Keep the
    // resolved definition, including its owner, when projecting that subset.
    let table_keys: HashSet<_> = tables.iter().map(|td| td.key.as_str()).collect();
    let mod_scopes: HashMap<String, ValueScope> = values.iter().map(|(home, scope)| {
        let tables = scope.iter()
            .filter(|(_, key)| key.starts_with("meta/tables/") || table_keys.contains(key.as_str()))
            .map(|(name, key)| (name.clone(), key.clone()))
            .collect();
        (home.clone(), tables)
    }).collect();

    // 2. Initialize compile-time relational store (`meta/tables/*` + `table/from-json` + `table/from-list`).
    let user_modules = &modules[library_len..];
    let finite_env = FiniteDomainEnv::build(user_modules);
    let mut store: BTreeMap<String, Vec<RelVal>> = BTreeMap::new();
    let mut equiv_ufs: HashMap<String, RelEquivUf> = HashMap::new();
    let mut total_keys_map: HashMap<String, Vec<RelVal>> = HashMap::new();
    let mut prov = RelProvenanceStore::default();
    populate_meta_reflection(user_modules, &mut store);
    for (tk, rows) in &store {
        for r in rows {
            prov.record_fact(tk, r.clone(), "reflection", Span::new(1, 1), Vec::new());
        }
    }

    for td in &tables {
        match &td.kind {
            TableKind::FromJson(rel_path) => {
                let rows = load_json_table_rows(scx, &td.mod_name, rel_path, td.span)?;
                for r in &rows {
                    prov.record_fact(&td.key, r.clone(), "table/from-json", td.span, Vec::new());
                }
                store.insert(td.key.clone(), rows);
            }
            TableKind::OpenEquiv => {
                equiv_ufs.insert(td.key.clone(), RelEquivUf::default());
                store.entry(td.key.clone()).or_default();
            }
            _ => {
                store.entry(td.key.clone()).or_default();
            }
        }
    }

    // 3. Harvest, validate (`AttrTarget`), parse, witness, strip & evaluate typed attributes.
    let attr_keys: HashSet<String> = attr_defs.iter().map(|a| a.key.clone()).collect();
    let mut site_attrs: Vec<SiteAttr> = Vec::new();
    if !attr_keys.is_empty() {
        for (idx, m) in modules.iter_mut().enumerate() {
            if is_stdlib_rel_mod(&m.name.text) {
                continue;
            }
            let is_lib = idx < library_len;
            let mname = m.name.text.clone();
            let empty_scope = HashMap::new();
            let scope = mod_scopes.get(&mname).unwrap_or(&empty_scope);
            drain_matching_attrs(
                &mname,
                is_lib,
                scope,
                &attr_keys,
                &mut m.inner_attrs,
                "OnModule",
                &mname,
                None,
                &mut site_attrs,
            );
            drain_matching_attrs(
                &mname,
                is_lib,
                scope,
                &attr_keys,
                &mut m.attrs,
                "OnModule",
                &mname,
                None,
                &mut site_attrs,
            );
            for d in &mut m.decls {
                harvest_decl_typed_attrs(&mname, is_lib, scope, &attr_keys, d, &mut site_attrs);
            }
        }
    }

    let mut witnesses_by_mod: HashMap<String, Vec<Decl>> = HashMap::new();
    let mut heap_promote_updates: HashMap<(String, u32, u32), ResolvedHeapAttr> = HashMap::new();
    let default_fixities = FixityTable::default();
    for (idx, site) in site_attrs.iter().enumerate() {
        let Some(scope) = mod_scopes.get(&site.mod_name) else {
            continue;
        };
        let Some(tkey) = resolve_in_scope(scope, &site.raw_name) else {
            continue;
        };
        let Some(tad) = attr_defs.iter().find(|a| a.key == tkey) else {
            continue;
        };
        if !tad.targets.is_empty() && !tad.targets.iter().any(|t| t == site.site_kind) {
            return Err(Error::at(
                site.span,
                format!(
                    "attribute `#[{}]` cannot attach to `{}` (allowed targets: {})",
                    site.raw_name,
                    site.site_kind,
                    tad.targets.join(", ")
                ),
            ));
        }
        let fixities = scx.fixities.get(&site.mod_name).unwrap_or(&default_fixities);
        let payload_term =
            parse_attr_payload_term(site.span, tad, site.args.as_deref(), fixities)?;
        let is_unit_heap_attr = matches!(
            tkey.as_str(),
            "mem/heap/no-alloc"
                | "mem/heap/in-place"
                | "mem/heap/allow-alloc"
                | "mem/heap/global-heap"
        );
        if !site.is_library_mod || !(is_unit_heap_attr && site.args.is_none()) {
            let wname = format!("__cinch_attr_chk_{idx}");
            let chk_call = mk_app(
                p_helper("check-attr-payload", site.span),
                vec![
                    mk_var_from_slash(&site.raw_name, site.span),
                    payload_term.clone(),
                ],
                site.span,
            );
            witnesses_by_mod
                .entry(site.mod_name.clone())
                .or_default()
                .extend(mk_unit_witness_decls(site.span, &wname, chk_call));
        }

        let mut ecx = EvalCtx {
            store: &store,
            values: &values,
            fn_defs: &fn_defs,
            query_defs: &qdef_map,
            total_keys: None,
            prov: None,
            query_memo: HashMap::new(),
            query_active: HashSet::new(),
            failure: None,
        };
        let mut val_rv = ecx.eval(16_000, &site.mod_name, &[], &payload_term);
        ecx.require_convergence(payload_term.span())?;

        let mut record_row = !site.is_library_mod;
        if tkey == "mem/heap/heap-promote" {
            let resolved = match &val_rv {
                RelVal::Con(cname, args) if args.is_empty() => match last_seg(cname) {
                    "Allow" => {
                        val_rv = RelVal::Con("__cinch_rel_heap/Allow".into(), Vec::new());
                        ResolvedHeapAttr::HeapPromoteAllow
                    }
                    "Warn" => {
                        val_rv = RelVal::Con("__cinch_rel_heap/Warn".into(), Vec::new());
                        ResolvedHeapAttr::HeapPromoteWarn
                    }
                    "Deny" => {
                        val_rv = RelVal::Con("__cinch_rel_heap/Deny".into(), Vec::new());
                        ResolvedHeapAttr::HeapPromoteDeny
                    }
                    _ => {
                        record_row = false;
                        ResolvedHeapAttr::HeapPromoteInvalid
                    }
                },
                _ => {
                    record_row = false;
                    ResolvedHeapAttr::HeapPromoteInvalid
                }
            };
            heap_promote_updates.insert(
                (site.mod_name.clone(), site.span.line(), site.span.col()),
                resolved,
            );
        } else if is_unit_heap_attr && !matches!(val_rv, RelVal::Unit) {
            // Ill-typed payload for a `Unit` heap attribute; let the emitted
            // `check-attr-payload` witness report the type mismatch cleanly.
            record_row = false;
        }

        if record_row {
            let mem_rv = match &site.member {
                Some(ms) => RelVal::Option(Some(Box::new(RelVal::Str(ms.clone())))),
                None => RelVal::Option(None),
            };
            let row_rv = RelVal::Record {
                con: Some("__cinch_rel_a/Attached".into()),
                fields: vec![
                    ("target".into(), RelVal::Sym(site.target_sym.clone())),
                    ("module".into(), RelVal::ModPath(site.mod_name.clone())),
                    (
                        "span".into(),
                        RelVal::SpanVal(site.span.line() as u64, site.span.col() as u64),
                    ),
                    ("member".into(), mem_rv),
                    ("value".into(), val_rv),
                ],
            };
            prov.record_fact(&tkey, row_rv.clone(), "meta/attr", site.span, Vec::new());
            push_unique_val(store.entry(tkey).or_default(), row_rv);
        }
    }

    if !heap_promote_updates.is_empty() {
        for m in modules.iter_mut() {
            let mname = m.name.text.clone();
            stamp_heap_promote_in_attrs(&mname, &mut m.inner_attrs, &heap_promote_updates);
            stamp_heap_promote_in_attrs(&mname, &mut m.attrs, &heap_promote_updates);
            for d in &mut m.decls {
                stamp_heap_promote_in_decl(&mname, d, &heap_promote_updates);
            }
        }
    }

    // 4. Collect & validate `meta insert` declarations (`E-META-TARGET` + `check-insert-types`).
    let mut inserts: Vec<MetaInsertInfo> = Vec::new();
    for m in modules[library_len..].iter() {
        if is_stdlib_rel_mod(&m.name.text) {
            continue;
        }
        let Some(scope) = mod_scopes.get(&m.name.text) else {
            continue;
        };
        for d in &m.decls {
            let mut inner = d;
            while let Decl::Attributed { inner: sub, .. } = inner {
                inner = sub;
            }
            if let Decl::Meta(MetaDecl::Insert { table, rows, span }) = inner {
                let tkey = match table {
                    Term::Var(vp) => resolve_in_scope(scope, &var_path_string(vp)),
                    Term::Con(cp) => resolve_in_scope(scope, &con_path_string(cp)),
                    _ => None,
                };
                inserts.push(MetaInsertInfo {
                    mod_name: m.name.text.clone(),
                    span: *span,
                    tbl_term: table.clone(),
                    tbl_key: tkey,
                    rows_term: rows.clone(),
                });
            }
        }
    }

    for (idx, mi) in inserts.iter().enumerate() {
        if mi.tbl_key.is_none() {
            return Err(Error::at(
                mi.span,
                "E-META-TARGET: `meta insert` target must name a static top-level `Table Open` binding",
            ));
        }
        let wname = format!("__cinch_ins_chk_{idx}");
        let rows_arg = match &mi.rows_term {
            Term::List(_, _) => mk_app(
                q_helper("from-list", mi.span),
                vec![mi.rows_term.clone()],
                mi.span,
            ),
            Term::Do { .. } => mi.rows_term.clone(),
            _ => mk_app(
                q_helper("into-query", mi.span),
                vec![mi.rows_term.clone()],
                mi.span,
            ),
        };
        let chk_call = mk_app(
            p_helper("check-insert-types", mi.span),
            vec![mi.tbl_term.clone(), rows_arg],
            mi.span,
        );
        witnesses_by_mod
            .entry(mi.mod_name.clone())
            .or_default()
            .extend(mk_unit_witness_decls(mi.span, &wname, chk_call));
    }

    // Also emit typecheck witnesses for original `Table` initializers (so `Checker` verifies
    // phantom mode `Table Open` vs `Table Closed` and `open-keyed` key projections).
    for (idx, td) in tables.iter().enumerate() {
        if imported_attr_keys.contains(&td.key) {
            continue;
        }
        if let Some(sig_ty) = &td.sig {
            let wname = format!("__cinch_tbl_init_chk_{idx}");
            witnesses_by_mod
                .entry(td.mod_name.clone())
                .or_default()
                .extend(vec![
                    Decl::ValueSig {
                        name: Name::new(&wname, td.span),
                        modifier: None,
                        ty: sig_ty.clone(),
                        span: td.span,
                    },
                    Decl::Equation {
                        modifier: None,
                        eq: Arc::new(Equation {
                            attrs: Vec::new(),
                            name: Name::new(&wname, td.span),
                            pats: Vec::new(),
                            guard: None,
                            body: td.orig_rhs.clone(),
                            locals: Vec::new(),
                            span: td.span,
                        }),
                    },
                ]);
        }
    }

    // 5. Build compile-time stratification graph (`E-META-STRATIFY`) & run strata to fixpoint.
    let q_keys: HashSet<String> = all_qdefs.iter().map(|q| q.key.clone()).collect();
    let resolve_meta_node = |mname: &str, raw: &str| -> Option<String> {
        if let Some(sc) = mod_scopes.get(mname) {
            if let Some(tk) = resolve_in_scope(sc, raw) {
                return Some(tk);
            }
        }
        values.get(mname)?.get(raw).filter(|key| q_keys.contains(*key)).cloned()
    };

    let helpers = HelperBodies { definitions: &fn_defs, scopes: &values, resolve: &resolve_meta_node };
    let mut meta_edges: Vec<RelEdge> = Vec::new();
    for mi in &inserts {
        if let Some(tk) = &mi.tbl_key {
            let res = |raw: &str| resolve_meta_node(&mi.mod_name, raw);
            let scope = EdgeScope::new(&values[&mi.mod_name], &res).with_helpers(&helpers);
            extract_rel_edges(tk, &scope, Polarity::Pos, "meta insert", &mi.rows_term, &mut meta_edges);
        }
    }
    for td in &tables {
        match &td.kind {
            TableKind::Close(src_e) | TableKind::FromList(src_e) => {
                let res = |raw: &str| resolve_meta_node(&td.mod_name, raw);
                let scope = EdgeScope::new(&values[&td.mod_name], &res).with_helpers(&helpers);
                let via = if matches!(td.kind, TableKind::Close(_)) { "table/close" } else { "table/from-list" };
                extract_rel_edges(&td.key, &scope, Polarity::Pos, via, src_e, &mut meta_edges);
            }
            TableKind::CloseTotal(proj_e, src_e) => {
                let res = |raw: &str| resolve_meta_node(&td.mod_name, raw);
                let scope = EdgeScope::new(&values[&td.mod_name], &res).with_helpers(&helpers);
                extract_rel_edges(&td.key, &scope, Polarity::Pos, "table/close-total", proj_e, &mut meta_edges);
                extract_rel_edges(&td.key, &scope, Polarity::Pos, "table/close-total", src_e, &mut meta_edges);
            }
            TableKind::EquivFromPairs(pairs_e) => {
                let res = |raw: &str| resolve_meta_node(&td.mod_name, raw);
                let scope = EdgeScope::new(&values[&td.mod_name], &res).with_helpers(&helpers);
                extract_rel_edges(&td.key, &scope, Polarity::Pos, "table/equiv-from-pairs", pairs_e, &mut meta_edges);
            }
            _ => {}
        }
    }
    for qd in &all_qdefs {
        let res = |raw: &str| resolve_meta_node(&qd.mod_name, raw);
        let scope = EdgeScope::new(&values[&qd.mod_name], &res).with_helpers(&helpers);
        extract_query_edges(qd, &scope, &mut meta_edges);
    }

    let mut meta_roots: Vec<String> = tables.iter().map(|t| t.key.clone()).collect();
    meta_roots.extend(inserts.iter().filter_map(|mi| mi.tbl_key.clone()));
    let mut meta_nodes: Vec<String> = meta_roots.clone();
    meta_nodes.extend(all_qdefs.iter().map(|q| q.key.clone()));
    let meta_sccs = stratify_graph(&meta_nodes, &meta_edges);
    let meta_only_sccs: Vec<RelScc> = meta_sccs
        .iter()
        .filter(|scc| scc.nodes.iter().any(|n| !q_keys.contains(n)))
        .cloned()
        .collect();
    check_stratification("E-META-STRATIFY", &meta_only_sccs, &meta_edges)?;

    let mut reachable_meta: HashSet<String> = HashSet::new();
    let mut frontier: Vec<String> = meta_roots;
    while let Some(node) = frontier.pop() {
        if reachable_meta.insert(node.clone()) {
            for edge in &meta_edges {
                if edge.from == node && !reachable_meta.contains(&edge.to) {
                    frontier.push(edge.to.clone());
                }
            }
        }
    }
    let active_meta_sccs: Vec<RelScc> = meta_sccs
        .into_iter()
        .filter(|scc| scc.nodes.iter().any(|n| reachable_meta.contains(n)))
        .collect();

    let is_insertable = |tk: &str| -> bool {
        if let Some(ex) = tk.strip_prefix("meta/tables/") {
            return matches!(
                ex,
                "diagnostics"
                    | "type-decls"
                    | "instance-decls"
                    | "value-decls"
                    | "hide-symbols"
                    | "allow-lints"
                    | "deny-lints"
                    | "tests"
                    | "artifacts"
                    | "open-variants"
            );
        }
        tables
            .iter()
            .find(|td| td.key == tk)
            .is_none_or(|td| td.is_open)
    };

    let diag_key = canon_meta_table("diagnostics");
    let equiv_keys: HashSet<String> = tables
        .iter()
        .filter(|td| matches!(td.kind, TableKind::OpenEquiv | TableKind::EquivFromPairs(_)))
        .map(|td| td.key.clone())
        .collect();

    for scc in &active_meta_sccs {
        let scc_set: HashSet<&str> = scc.nodes.iter().map(String::as_str).collect();
        for round in 1..=META_ROUND_LIMIT {
            let mut growth_site: Option<Span> = None;
            for mi in &inserts {
                let Some(tk) = &mi.tbl_key else { continue };
                if !scc_set.contains(tk.as_str()) || !is_insertable(tk) {
                    continue;
                }
                let triples = {
                    let res = |raw: &str| resolve_meta_node(&mi.mod_name, raw);
                    let mut ecx = EvalCtx {
                        store: &store,
                        values: &values,
                        fn_defs: &fn_defs,
                        query_defs: &qdef_map,
                        total_keys: Some(&total_keys_map),
                        prov: Some(&prov),
                        query_memo: HashMap::new(),
                        query_active: HashSet::new(),
                        failure: None,
                    };
                    let init_env = [TrackedEnv {
                        vars: Vec::new(),
                        pids: Vec::new(),
                        label: String::new(),
                    }];
                    let default_lbl = format!(
                        "meta insert {} ({}:{})",
                        last_seg(tk),
                        mi.span.line(),
                        mi.span.col()
                    );
                    let rows = eval_tracked_rows(
                        EXPRESSION_LIMIT,
                        &mut ecx,
                        &mi.mod_name,
                        &res,
                        &prov,
                        &default_lbl,
                        &init_env,
                        &mi.rows_term,
                    );
                    ecx.require_convergence(mi.span)?;
                    rows
                };

                if equiv_keys.contains(tk) {
                    let uf = equiv_ufs.entry(tk.clone()).or_default();
                    let mut changed = false;
                    for (r, rlbl, pids) in triples {
                        prov.record_fact(tk, r.clone(), &rlbl, mi.span, pids);
                        if uf.union_rows(std::slice::from_ref(&r)) {
                            changed = true;
                        }
                    }
                    if changed {
                        store.insert(tk.clone(), uf.canonical_pairs());
                        growth_site.get_or_insert(mi.span);
                    }
                } else {
                    let is_diag = tk == &diag_key;
                    let bucket = store.entry(tk.clone()).or_default();
                    for (raw_r, rlbl, pids) in triples {
                        let r = if is_diag {
                            prov.attach_witness_to_diag(raw_r, &pids)
                        } else {
                            raw_r
                        };
                        if push_unique_val(bucket, r.clone()) {
                            if !is_diag {
                                prov.record_fact(tk, r, &rlbl, mi.span, pids);
                            }
                            growth_site.get_or_insert(mi.span);
                        }
                    }
                }
            }

            for qd in &all_qdefs {
                if !scc_set.contains(qd.key.as_str()) || !qd.pats.is_empty() {
                    continue;
                }
                let triples = {
                    let res = |raw: &str| resolve_meta_node(&qd.mod_name, raw);
                    let mut temp_store = store.clone();
                    let cur_facts: Vec<RelVal> = prov
                        .by_table
                        .get(&qd.key)
                        .map(|q_ids| {
                            q_ids
                                .iter()
                                .map(|&id| prov.entries[id].fact.clone())
                                .collect()
                        })
                        .unwrap_or_default();
                    temp_store.insert(qd.key.clone(), cur_facts);
                    let mut ecx = EvalCtx {
                        store: &temp_store,
                        values: &values,
                        fn_defs: &fn_defs,
                        query_defs: &qdef_map,
                        total_keys: Some(&total_keys_map),
                        prov: Some(&prov),
                        query_memo: HashMap::new(),
                        query_active: HashSet::new(),
                        failure: None,
                    };
                    let init_env = [TrackedEnv {
                        vars: Vec::new(),
                        pids: Vec::new(),
                        label: String::new(),
                    }];
                    let body = wrap_locals_into_body(qd.span, &qd.locals, qd.body.clone());
                    let rows = eval_tracked_rows(
                        EXPRESSION_LIMIT,
                        &mut ecx,
                        &qd.mod_name,
                        &res,
                        &prov,
                        &qd.name,
                        &init_env,
                        &body,
                    );
                    ecx.require_convergence(qd.span)?;
                    rows
                };
                let prev_len = prov.entries.len();
                for (r, rlbl, pids) in triples {
                    prov.record_fact(&qd.key, r, &rlbl, qd.span, pids);
                }
                if prov.entries.len() > prev_len {
                    growth_site.get_or_insert(qd.span);
                }
            }

            for td in &tables {
                if !scc_set.contains(td.key.as_str()) {
                    continue;
                }
                match &td.kind {
                    TableKind::Close(src_e) | TableKind::FromList(src_e) => {
                        let triples = {
                            let res = |raw: &str| resolve_meta_node(&td.mod_name, raw);
                            let mut ecx = EvalCtx {
                                store: &store,
                                values: &values,
                                fn_defs: &fn_defs,
                                query_defs: &qdef_map,
                                total_keys: Some(&total_keys_map),
                                prov: Some(&prov),
                                query_memo: HashMap::new(),
                                query_active: HashSet::new(),
                                failure: None,
                            };
                            let init_env = [TrackedEnv {
                                vars: Vec::new(),
                                pids: Vec::new(),
                                label: String::new(),
                            }];
                            let rows = eval_tracked_rows(
                                EXPRESSION_LIMIT,
                                &mut ecx,
                                &td.mod_name,
                                &res,
                                &prov,
                                if matches!(td.kind, TableKind::Close(_)) { "table/close" } else { "table/from-list" },
                                &init_env,
                                src_e,
                            );
                            ecx.require_convergence(td.span)?;
                            rows
                        };
                        let bucket = store.entry(td.key.clone()).or_default();
                        for (r, rlbl, pids) in triples {
                            if push_unique_val(bucket, r.clone()) {
                                prov.record_fact(&td.key, r, &rlbl, td.span, pids);
                                growth_site.get_or_insert(td.span);
                            }
                        }
                    }
                    TableKind::EquivFromPairs(pairs_e) => {
                        let rows = {
                            let mut ecx = EvalCtx {
                                store: &store,
                                values: &values,
                                fn_defs: &fn_defs,
                                query_defs: &qdef_map,
                                total_keys: Some(&total_keys_map),
                                prov: Some(&prov),
                                query_memo: HashMap::new(),
                                query_active: HashSet::new(),
                                failure: None,
                            };
                            let rows = coerce_val_to_rows(ecx.eval(EXPRESSION_LIMIT, &td.mod_name, &[], pairs_e));
                            ecx.require_convergence(td.span)?;
                            rows
                        };
                        let uf = equiv_ufs.entry(td.key.clone()).or_default();
                        if uf.union_rows(&rows) {
                            let canon = uf.canonical_pairs();
                            for r in &canon {
                                prov.record_fact(
                                    &td.key,
                                    r.clone(),
                                    "table/equiv-from-pairs",
                                    td.span,
                                    Vec::new(),
                                );
                            }
                            store.insert(td.key.clone(), canon);
                            growth_site.get_or_insert(td.span);
                        }
                    }
                    TableKind::CloseTotal(proj_e, src_e) => {
                        let (keys, rows) = {
                            let mut ecx = EvalCtx {
                                store: &store,
                                values: &values,
                                fn_defs: &fn_defs,
                                query_defs: &qdef_map,
                                total_keys: Some(&total_keys_map),
                                prov: Some(&prov),
                                query_memo: HashMap::new(),
                                query_active: HashSet::new(),
                                failure: None,
                            };
                            let raw_rows =
                                coerce_val_to_rows(ecx.eval(EXPRESSION_LIMIT, &td.mod_name, &[], src_e));
                            let pfn = ecx.eval(16_000, &td.mod_name, &[], proj_e);
                            ecx.require_convergence(td.span)?;
                            let ks: Vec<RelVal> = raw_rows
                                .iter()
                                .map(|r| ecx.apply_val(8_000, &td.mod_name, pfn.clone(), r.clone()))
                                .collect();
                            ecx.require_convergence(td.span)?;
                            (ks, raw_rows)
                        };
                        let bucket = store.entry(td.key.clone()).or_default();
                        let mut changed = false;
                        for r in rows {
                            if push_unique_val(bucket, r.clone()) {
                                prov.record_fact(
                                    &td.key,
                                    r,
                                    "table/close-total",
                                    td.span,
                                    Vec::new(),
                                );
                                changed = true;
                            }
                        }
                        if changed || !total_keys_map.contains_key(&td.key) {
                            total_keys_map.insert(td.key.clone(), keys);
                        }
                        if changed {
                            growth_site.get_or_insert(td.span);
                        }
                    }
                    _ => {}
                }
            }

            let Some(site) = growth_site else { break };
            if round == META_ROUND_LIMIT {
                return Err(Error::at(
                    site,
                    format!(
                        "E-META-CONVERGENCE: {} still growing after {META_ROUND_LIMIT} rounds",
                        scc.nodes.join(", ")
                    ),
                ));
            }
        }

        // Validate and canonically order any `CloseTotal` tables that converged in this SCC
        // so downstream strata observe the exact `Finite` domain order!
        for td in &tables {
            if !scc_set.contains(td.key.as_str()) {
                continue;
            }
            if let TableKind::CloseTotal(proj_e, src_e) = &td.kind {
                let mut ecx = EvalCtx {
                    store: &store,
                    values: &values,
                    fn_defs: &fn_defs,
                    query_defs: &qdef_map,
                    total_keys: Some(&total_keys_map),
                    prov: Some(&prov),
                    query_memo: HashMap::new(),
                    query_active: HashSet::new(),
                    failure: None,
                };
                let src_rows = coerce_val_to_rows(ecx.eval(EXPRESSION_LIMIT, &td.mod_name, &[], src_e));
                let pfn = ecx.eval(16_000, &td.mod_name, &[], proj_e);
                ecx.require_convergence(td.span)?;
                let mut seen: Vec<(RelVal, RelVal)> = Vec::new();
                for r in src_rows {
                    let kv = ecx.apply_val(8_000, &td.mod_name, pfn.clone(), r.clone());
                    ecx.require_convergence(td.span)?;
                    if let Some((_, prev_r)) = seen.iter().find(|(sk, _)| sk == &kv) {
                        if prev_r != &r {
                            return Err(Error::at(
                                td.span,
                                format!(
                                    "E-TABLE-KEY-CONFLICT: conflicting rows for key `{}` in total table `{}`",
                                    render_rel_val(&kv),
                                    td.name
                                ),
                            ));
                        }
                    } else {
                        seen.push((kv, r));
                    }
                }
                let eff_key_ty = td.key_ty.clone().or_else(|| {
                    seen.first()
                        .and_then(|(k0, _)| finite_env.infer_key_ty_from_sample(td.span, k0))
                });
                if let Some(kty) = &eff_key_ty {
                    if let Some(domain) =
                        finite_env.enumerate_domain(&td.mod_name, kty, 0, &mut ecx)
                    {
                        let mut missing = Vec::new();
                        let mut ordered_rows = Vec::with_capacity(domain.len());
                        for d in &domain {
                            if let Some((_, row)) = seen.iter().find(|(sk, _)| sk == d) {
                                ordered_rows.push(row.clone());
                            } else {
                                missing.push(render_rel_val(d));
                            }
                        }
                        if !missing.is_empty() {
                            return Err(Error::at(
                                td.span,
                                format!(
                                    "E-TABLE-INCOMPLETE: total table `{}` is missing row(s) for Finite key variant(s): {}",
                                    td.name,
                                    missing.join(", ")
                                ),
                            ));
                        }
                        store.insert(td.key.clone(), ordered_rows);
                        total_keys_map.insert(td.key.clone(), domain);
                    }
                }
            }
        }
    }

    // 6. Check `table/open-keyed` duplicate-key conflicts (`E-META-CONFLICT`) & `diagnostics`.
    for td in &tables {
        if let TableKind::OpenKeyed(key_e) = &td.kind {
            let rows = store.get(&td.key).cloned().unwrap_or_default();
            let mut ecx = EvalCtx {
                store: &store,
                values: &values,
                fn_defs: &fn_defs,
                query_defs: &qdef_map,
                total_keys: Some(&total_keys_map),
                prov: Some(&prov),
                query_memo: HashMap::new(),
                query_active: HashSet::new(),
                failure: None,
            };
            let kfn = ecx.eval(16_000, &td.mod_name, &[], key_e);
            ecx.require_convergence(td.span)?;
            let mut seen: Vec<(RelVal, RelVal)> = Vec::new();
            for r in rows {
                let kv = ecx.apply_val(8_000, &td.mod_name, kfn.clone(), r.clone());
                ecx.require_convergence(td.span)?;
                if let Some((_, prev_r)) = seen.iter().find(|(sk, _)| sk == &kv) {
                    if prev_r != &r {
                        return Err(Error::at(
                            td.span,
                            format!(
                                "E-META-CONFLICT: conflicting rows for key `{}` in keyed open table `{}`",
                                render_rel_val(&kv),
                                td.name
                            ),
                        ));
                    }
                } else {
                    seen.push((kv, r));
                }
            }
        }
    }

    if let Some(diags) = store.get(&canon_meta_table("diagnostics")) {
        for drow in diags {
            if let RelVal::Record { fields, .. } = drow {
                let is_err = fields
                    .iter()
                    .find(|(k, _)| k == "severity")
                    .is_none_or(|(_, v)| match v {
                        RelVal::Con(c, _) => last_seg(c) == "Error",
                        RelVal::Sym(s) => last_seg(s) == "Error",
                        RelVal::Str(s) => s.eq_ignore_ascii_case("error"),
                        _ => true,
                    });
                if is_err {
                    let code = fields
                        .iter()
                        .find_map(|(k, v)| match (k.as_str(), v) {
                            ("code", RelVal::Str(s)) => Some(s.clone()),
                            _ => None,
                        })
                        .unwrap_or_else(|| "META".into());
                    let msg = fields
                        .iter()
                        .find_map(|(k, v)| match (k.as_str(), v) {
                            ("message", RelVal::Str(s)) => Some(s.clone()),
                            _ => None,
                        })
                        .unwrap_or_else(|| "compile-time diagnostic error".into());
                    let mut full_msg = format!("[{code}] {msg}");
                    for key in ["notes", "code_flow"] {
                        if let Some((_, RelVal::List(items))) =
                            fields.iter().find(|(k, _)| k == key)
                        {
                            for it in items {
                                match it {
                                    RelVal::Tuple(xs) if xs.len() == 2 => match (&xs[0], &xs[1]) {
                                        (RelVal::SpanVal(ln, col), RelVal::Str(nmsg))
                                            if *ln > 0 =>
                                        {
                                            full_msg.push_str(&format!(
                                                "\n  note ({ln}:{col}): {nmsg}"
                                            ));
                                        }
                                        (_, RelVal::Str(nmsg)) => {
                                            full_msg.push_str(&format!("\n  note: {nmsg}"));
                                        }
                                        _ => {}
                                    },
                                    RelVal::Str(nmsg) => {
                                        full_msg.push_str(&format!("\n  note: {nmsg}"));
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                    let sp = fields
                        .iter()
                        .find_map(|(k, v)| match (k.as_str(), v) {
                            ("span", RelVal::SpanVal(l, c)) if *l > 0 => {
                                Some(Span::new(*l as u32, (*c).max(1) as u32))
                            }
                            _ => None,
                        })
                        .unwrap_or_else(|| Span::new(1, 1));
                    return Err(Error::at(sp, full_msg));
                }
            }
        }
    }

    // Splice any declarations emitted into `meta/tables/{type-decls,instance-decls,value-decls}`.
    let mut spliced_by_mod: HashMap<String, Vec<Decl>> = HashMap::new();
    for sink in ["type-decls", "instance-decls", "value-decls"] {
        if let Some(rows) = store.get(&canon_meta_table(sink)) {
            for r in rows {
                if let RelVal::Record { fields, .. } = r {
                    let target_mod = fields.iter().find_map(|(k, v)| match (k.as_str(), v) {
                        ("target-module" | "target_module" | "module", RelVal::ModPath(p) | RelVal::Str(p)) => {
                            Some(p.clone())
                        }
                        _ => None,
                    });
                    let decls_val = fields.iter().find_map(|(k, v)| match (k.as_str(), v) {
                        ("decls" | "decl" | "instance-decl", RelVal::DeclsAst(ds)) => {
                            Some(ds.clone())
                        }
                        _ => None,
                    });
                    if let (Some(tm), Some(ds)) = (target_mod, decls_val) {
                        spliced_by_mod.entry(tm).or_default().extend(ds);
                    }
                }
            }
        }
    }

    // 7. Stratify (`E-QUERY-STRATIFY`) & lower runtime `query` functions (top-level & local).
    let mut q_lowered: HashMap<String, (Vec<Pat>, Term)> = HashMap::new();
    if !all_qdefs.is_empty() {
        let all_qkeys: Vec<String> = all_qdefs.iter().map(|q| q.key.clone()).collect();
        let q_edges: Vec<_> = meta_edges.iter()
            .filter(|e| q_keys.contains(&e.from) && q_keys.contains(&e.to))
            .cloned()
            .collect();
        let q_sccs = stratify_graph(&all_qkeys, &q_edges);
        check_stratification("E-QUERY-STRATIFY", &q_sccs, &q_edges)?;
        for scc in &q_sccs {
            let members: Vec<&QueryDefInfo> = scc
                .nodes
                .iter()
                .filter_map(|k| all_qdefs.iter().find(|q| &q.key == k))
                .collect();
            match members.as_slice() {
                [single] => {
                    q_lowered.insert(single.key.clone(), lower_single_query_def(single));
                }
                [qa, qb] => {
                    let (ca, cb) = lower_mutual_pair(qa, qb);
                    q_lowered.insert(qa.key.clone(), ca);
                    q_lowered.insert(qb.key.clone(), cb);
                }
                many => {
                    for q in many {
                        q_lowered.insert(q.key.clone(), lower_single_query_def(q));
                    }
                }
            }
        }
    }

    for m in modules[library_len..].iter_mut() {
        if is_stdlib_rel_mod(&m.name.text) {
            continue;
        }
        let mname = m.name.text.clone();
        let bindings = &values[&mname];
        let mut emitted_qkeys: HashSet<String> = HashSet::new();
        let mut new_decls = Vec::with_capacity(m.decls.len());
        for d in m.decls.drain(..) {
            match d {
                Decl::Meta(MetaDecl::Insert { .. }) => {
                    // Stripped after compile-time evaluation and witness generation.
                }
                Decl::ValueSig {
                    name,
                    modifier,
                    ty,
                    span,
                } => {
                    let mod1 = modifier.filter(|md| md.text != "query");
                    new_decls.push(Decl::ValueSig {
                        name,
                        modifier: mod1,
                        ty,
                        span,
                    });
                }
                Decl::Equation { modifier, eq } => {
                    let qkey = format!("{mname}/{}", eq.name.text);
                    if let Some((lpats, lbody)) = q_lowered.get(&qkey) {
                        if emitted_qkeys.insert(qkey) {
                            let lbody1 = lower_term_local_queries(bindings, lbody)?;
                            new_decls.push(Decl::Equation {
                                modifier: None,
                                eq: Arc::new(Equation {
                                    attrs: eq.attrs.clone(),
                                    name: eq.name.clone(),
                                    pats: lpats.clone(),
                                    guard: None,
                                    body: lbody1,
                                    locals: Vec::new(),
                                    span: eq.span,
                                }),
                            });
                        }
                    } else {
                        let locals1 = lower_local_decls(bindings, &eq.locals)?;
                        let body1 = lower_term_local_queries(bindings, &eq.body)?;
                        let mod1 = modifier.filter(|md| md.text != "query");
                        new_decls.push(Decl::Equation {
                            modifier: mod1,
                            eq: Arc::new(Equation {
                                attrs: eq.attrs.clone(),
                                name: eq.name.clone(),
                                pats: eq.pats.clone(),
                                guard: eq.guard.clone(),
                                body: body1,
                                locals: locals1,
                                span: eq.span,
                            }),
                        });
                    }
                }
                other => new_decls.push(other),
            }
        }
        m.decls = new_decls;
    }

    // 8. Discover projected columns across lowered modules, precompute `.rodata` `XIDT` CSR
    //    hash-index slabs, reify `Table` bindings, and lower qualified index probes.
    let rec_schemas = collect_rec_schemas(&modules[library_len..]);
    let mut record_names: HashMap<&str, Vec<&str>> = HashMap::new();
    for key in rec_schemas.keys() {
        if let Some((owner, name)) = key.rsplit_once('/') {
            record_names.entry(owner).or_default().push(name);
        }
    }
    let record_scopes: HashMap<_, _> = modules[library_len..].iter()
        .map(|m| (m.name.text.as_str(), value_scope(m, &record_names)))
        .collect();
    let mut proj_cols: Vec<(String, IndexColumns)> = Vec::new();
    for td in &tables {
        if let TableKind::OpenKeyed(key_e) | TableKind::CloseTotal(key_e, _) = &td.kind {
            if let Some(col) = extract_field_getter(key_e) {
                let pair = (td.key.clone(), IndexColumns::Single(col));
                if !proj_cols.contains(&pair) {
                    proj_cols.push(pair);
                }
            }
        }
    }
    for m in modules[library_len..].iter() {
        if is_stdlib_rel_mod(&m.name.text) {
            continue;
        }
        let Some(sc) = mod_scopes.get(&m.name.text) else {
            continue;
        };
        let probes = ProbeScope::new(m, sc);
        for d in &m.decls {
            if let Decl::Equation { eq, .. } = d {
                collect_indexed_columns(&probes, &eq.body, &mut proj_cols);
                for ld in &eq.locals {
                    if let LocalDecl::Eq { body, .. }
                    | LocalDecl::Bind { body, .. }
                    | LocalDecl::Lazy { body, .. } = ld
                    {
                        collect_indexed_columns(&probes, body, &mut proj_cols);
                    }
                }
            }
        }
    }

    let mut rodata_map: HashMap<String, Term> = HashMap::new();
    let mut csr_specs: Vec<IndexedTableSpec> = Vec::new();
    for td in &tables {
        let rows = store.get(&td.key).cloned().unwrap_or_default();
        let sp = td.span;
        let mut row_terms = Vec::with_capacity(rows.len());
        let mut all_ok = true;
        for r in &rows {
            if let Some(rt) = reify_rel_val(sp, td.row_ty.as_ref(), r) {
                row_terms.push(rt);
            } else {
                all_ok = false;
                break;
            }
        }
        if !all_ok {
            continue;
        }
        let rec_fields: Vec<(String, Type)> = match &td.row_ty {
            Some(Type::Con(cp, _)) => {
                let rn = con_path_string(cp);
                record_scopes.get(td.mod_name.as_str())
                    .and_then(|scope| scope.get(&rn))
                    .and_then(|key| rec_schemas.get(key))
                    .cloned()
                    .unwrap_or_default()
            }
            _ => Vec::new(),
        };

        let mut idx_pairs = Vec::new();
        let mut csr_cols = Vec::new();
        for (tk, col_spec) in &proj_cols {
            if tk != &td.key {
                continue;
            }
            let scalar = |name: &str| {
                let ty = rec_fields.iter().find(|(col, _)| col == name).map(|(_, ty)| ty);
                declared_key_scalar(&finite_env, &td.mod_name, ty)
            };
            let (entry, label, slab) = match col_spec {
                IndexColumns::Single(col) => {
                    let Some(sc) = scalar(col) else { continue };
                    let Some(slab) = encode_xidt_slab(col, &sc, &rows) else { continue };
                    (CsrIndexEntry::Single(col.clone(), sc), col.clone(), slab)
                }
                IndexColumns::Pair(a, b) => {
                    let (Some(x), Some(y)) = (scalar(a), scalar(b)) else { continue };
                    let Some(slab) = encode_xidt_pair_slab(a, b, &x, &y, &rows) else { continue };
                    (CsrIndexEntry::Pair(a.clone(), b.clone(), x, y), pair_label(a, b), slab)
                }
            };
            idx_pairs.push(Term::Tuple(vec![Term::Str(label, sp), Term::Bytes(slab, sp)], sp));
            csr_cols.push(entry);
        }

        let is_total = matches!(td.kind, TableKind::CloseTotal(_, _));
        let is_equiv = matches!(
            td.kind,
            TableKind::OpenEquiv | TableKind::EquivFromPairs(_)
        );

        let mut equiv_scalar = None;
        if is_equiv {
            let elem_ty = match &td.row_ty {
                Some(Type::Tuple(ts, _)) if !ts.is_empty() => Some(&ts[0]),
                _ => None,
            };
            if let Some(sc) = declared_key_scalar(&finite_env, &td.mod_name, elem_ty) {
                if let Some(slab) = encode_xidt_tuple_fst_slab(&sc, &rows) {
                    idx_pairs.push(Term::Tuple(
                        vec![Term::Str("#fst".into(), sp), Term::Bytes(slab, sp)],
                        sp,
                    ));
                    equiv_scalar = Some(sc);
                }
            }
        }

        let dense_key = if is_total {
            let eff_kty = td.key_ty.clone().or_else(|| {
                total_keys_map
                    .get(&td.key)
                    .and_then(|ks| ks.first())
                    .and_then(|k0| finite_env.infer_key_ty_from_sample(sp, k0))
            });
            eff_kty.and_then(|kty| finite_env.dense_key_shape(&td.mod_name, &kty))
        } else {
            None
        };

        let arr_e = mk_app(
            mk_var(Some("__cinch_rel_arr"), "from-list", sp),
            vec![Term::List(row_terms, sp)],
            sp,
        );
        let ctor_helper = if is_total {
            "total-from-rodata"
        } else {
            "from-rodata"
        };
        let rodata_e = mk_app(
            t_helper(ctor_helper, sp),
            vec![arr_e, Term::List(idx_pairs, sp)],
            sp,
        );
        rodata_map.insert(td.key.clone(), rodata_e);
        if !csr_cols.is_empty() || dense_key.is_some() || equiv_scalar.is_some() {
            csr_specs.push(IndexedTableSpec {
                tbl_key: td.key.clone(),
                is_total,
                is_equiv,
                dense_key,
                equiv_scalar,
                cols: csr_cols,
            });
        }
    }

    // Build deterministic synthetic local names for non-empty imported
    // `TypedAttrDef` tables (e.g. `mem/heap/*`) so runtime `table/*` and
    // `query` reads observe the current compilation unit's populated rows
    // without mutating precompiled library `.o` bindings.
    let mut non_empty_imported_keys: Vec<String> = imported_attr_keys
        .iter()
        .filter(|k| {
            rodata_map.contains_key(*k)
                && store.get(*k).is_some_and(|rows| !rows.is_empty())
        })
        .cloned()
        .collect();
    non_empty_imported_keys.sort();
    let ext_attr_names: HashMap<String, String> = non_empty_imported_keys
        .iter()
        .enumerate()
        .map(|(i, k)| (k.clone(), format!("__cinch_ext_attr_{i}")))
        .collect();

    // 9. Rewrite table RHSs to `.rodata` terms, lower index probes, splice generated
    //    declarations + witnesses, and ensure hygienic `__cinch_rel_*` helper imports!
    for m in modules[..library_len].iter_mut() {
        if is_stdlib_rel_mod(&m.name.text) {
            continue;
        }
        let mname = m.name.text.clone();
        if let Some(wits) = witnesses_by_mod.remove(&mname) {
            m.decls.extend(wits);
            ensure_rel_helper_imports(m);
        }
    }

    for m in modules[library_len..].iter_mut() {
        if is_stdlib_rel_mod(&m.name.text) {
            continue;
        }
        let mname = m.name.text.clone();
        let empty_sc = HashMap::new();
        let sc = mod_scopes.get(&mname).unwrap_or(&empty_sc);
        let probes = ProbeScope::new(m, sc);
        let mut used_ext_attrs: HashSet<String> = HashSet::new();

        for d in &mut m.decls {
            let mut target = d;
            while let Decl::Attributed { inner: sub, .. } = target {
                target = sub;
            }
            match target {
                Decl::Equation { eq, .. } => {
                    let tkey = format!("{mname}/{}", eq.name.text);
                    let eq_mut = Arc::make_mut(eq);
                    if let Some(ro_rhs) = rodata_map.get(&tkey) {
                        eq_mut.body = ro_rhs.clone();
                    } else {
                        if eq_mut.locals.is_empty()
                            && eq_mut.pats.iter().all(|pat| probes.is_safe_param(pat))
                        {
                            eq_mut.body = rewrite_csr_probes(&probes, &csr_specs, &eq_mut.body);
                        }
                        if !ext_attr_names.is_empty() {
                            rewrite_ext_attr_refs_in_eq(
                                sc,
                                &ext_attr_names,
                                eq_mut,
                                &mut used_ext_attrs,
                            );
                        }
                    }
                }
                Decl::Instance(inst) if !ext_attr_names.is_empty() => {
                    for eq in &mut inst.methods {
                        rewrite_ext_attr_refs_in_eq(
                            sc,
                            &ext_attr_names,
                            eq,
                            &mut used_ext_attrs,
                        );
                    }
                }
                _ => {}
            }
        }

        if !used_ext_attrs.is_empty() {
            for k in &non_empty_imported_keys {
                if used_ext_attrs.contains(k) {
                    if let (Some(local_name), Some(ro_rhs)) =
                        (ext_attr_names.get(k), rodata_map.get(k))
                    {
                        let sp = m.span;
                        let payload_ty = match k.as_str() {
                            "mem/heap/heap-promote" => {
                                Type::Con(mk_con_path("__cinch_rel_heap/LintLevel", sp), sp)
                            }
                            "mem/heap/no-alloc"
                            | "mem/heap/in-place"
                            | "mem/heap/allow-alloc"
                            | "mem/heap/global-heap" => Type::Con(mk_con_path("Unit", sp), sp),
                            _ => attr_defs
                                .iter()
                                .find(|a| &a.key == k)
                                .and_then(|a| a.payload_ty.clone())
                                .unwrap_or_else(|| Type::Con(mk_con_path("Unit", sp), sp)),
                        };
                        let attached_ty = Type::App(
                            Box::new(Type::Con(mk_con_path("__cinch_rel_a/Attached", sp), sp)),
                            Box::new(payload_ty),
                            sp,
                        );
                        let tbl_closed = Type::App(
                            Box::new(Type::Con(mk_con_path("__cinch_rel_t/Table", sp), sp)),
                            Box::new(Type::Con(mk_con_path("__cinch_rel_t/Closed", sp), sp)),
                            sp,
                        );
                        let sig_ty = Type::App(Box::new(tbl_closed), Box::new(attached_ty), sp);
                        m.decls.push(Decl::ValueSig {
                            name: Name::new(local_name, sp),
                            modifier: None,
                            ty: sig_ty,
                            span: sp,
                        });
                        m.decls.push(Decl::Equation {
                            modifier: None,
                            eq: Arc::new(Equation {
                                attrs: Vec::new(),
                                name: Name::new(local_name, sp),
                                pats: Vec::new(),
                                guard: None,
                                body: ro_rhs.clone(),
                                locals: Vec::new(),
                                span: sp,
                            }),
                        });
                    }
                }
            }
        }

        if let Some(spliced) = spliced_by_mod.remove(&mname) {
            m.decls.extend(spliced);
        }
        if let Some(wits) = witnesses_by_mod.remove(&mname) {
            m.decls.extend(wits);
        }
        ensure_rel_helper_imports(m);
    }

    Ok(())
}
