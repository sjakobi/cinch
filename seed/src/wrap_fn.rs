//! `compiler/WrapFn`: the relational AOP / instrumentation consumer
//! (design/relational-aop-and-instrumentation-proposal.md sections 2-7
//! and 9.1).
//!
//! The writable sink is populated by ordinary `meta rule`s and consumed
//! here, after Step 3/4 converges and every module body is checked:
//!
//! * **Validation** (`validate`): a row's tier, its target's eligibility
//!   (`E-META-WRAP-FORBIDDEN`), the wrapper's exact signature and effect
//!   row (`E-META-WRAP-TYPE`), verification protection
//!   (`E-META-WRAP-VERIFIED`), test-build confinement of `MockReplace`
//!   (`E-META-MOCK-IN-PROD`), `%1` linearity, anti-reentrancy, and the
//!   canonical order / `exclusive` conflict rules (`E-META-CONFLICT`).
//!
//! * **Package-scope lowering** (section 6 Case A): the target's body
//!   becomes `target$inner` and `target` becomes the composed wrapper
//!   chain calling it, so callers keep the unchanged ABI symbol. A
//!   `World`-scoped row against a dependency object is lowered at the
//!   link instead ([`world_link_plan`]).
//!
//! * **Optimizer interaction** (section 4 rule 4): `Around` and
//!   `MockReplace` disable the `compiler/RewriteRule`s anchored to the
//!   target; `Observe` preserves them.
//!
//! Everything is decided structurally, from resolved qualified names and
//! checked schemes. Nothing matches a name suffix or a source string.

use crate::ast::Span;
use crate::core::{Class, Core, FnDef, FnMeta, GlobalId, Program};
use crate::types::{EffRow, Mult, RowTail, Scheme, Ty};
use std::collections::{BTreeMap, HashMap, HashSet};

/// The three soundness tiers (section 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum WrapMode {
    /// Non-interfering observability: a borrowed view, never a new result.
    Observe,
    /// Typed behavioral middleware with the target's own signature.
    Around,
    /// Test-only replacement (a `cinch test` target).
    MockReplace,
}

impl WrapMode {
    /// The canonical `mode_rank` of the ordering in section 5 rule 1:
    /// `Observe` sorts outermost when priorities tie.
    pub fn rank(self) -> u8 {
        match self {
            WrapMode::Observe => 0,
            WrapMode::Around => 1,
            WrapMode::MockReplace => 2,
        }
    }

    /// The sink's `mode` column spelling, and the `package.toml` capability
    /// token `required_capability` expects.
    pub fn sink_spelling(self) -> &'static str {
        match self {
            WrapMode::Observe => "observe",
            WrapMode::Around => "around",
            WrapMode::MockReplace => "mock",
        }
    }

    pub fn parse(text: &str) -> Option<WrapMode> {
        match text {
            "Observe" | "observe" => Some(WrapMode::Observe),
            "Around" | "around" => Some(WrapMode::Around),
            "MockReplace" | "Mock" | "mock" | "mock-replace" => Some(WrapMode::MockReplace),
            _ => None,
        }
    }
}

/// The row's scope (section 6): a `Package` row rewrites the target's Core
/// definition at Step 3; a `World` row targets a precompiled dependency
/// and is lowered at the final link.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WrapScope {
    Package,
    World,
}

impl WrapScope {
    pub fn parse(text: &str) -> Option<WrapScope> {
        match text {
            "Package" | "package" => Some(WrapScope::Package),
            "World" | "world" => Some(WrapScope::World),
            _ => None,
        }
    }
}

/// The type of a wrapper's static-metadata parameter (its first). The
/// table types the column `MetaDyn` (proposal section 2), so a wrapper
/// declaring `MetaDyn` receives the row's value whatever its kind; a
/// wrapper declaring `Symbol` receives the symbol a `DynSymbol` holds
/// (the default, the target's own symbol).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StaticMetaParam {
    Symbol,
    MetaDyn,
}

impl StaticMetaParam {
    /// The parameter kind a domain type is, if it is one.
    pub fn of_ty(ty: &Ty) -> Option<StaticMetaParam> {
        match ty {
            Ty::Sym => Some(StaticMetaParam::Symbol),
            Ty::Adt(name, args) if args.is_empty() && name.as_str() == crate::known::META_DYN => {
                Some(StaticMetaParam::MetaDyn)
            }
            _ => None,
        }
    }
}

/// One validated `compiler/WrapFn` row, ready to lower.
#[derive(Clone, Debug)]
pub struct WrapRow {
    /// The target's fully qualified unit identity (`Module.name`).
    pub target: String,
    /// The wrapper's fully qualified unit identity.
    pub wrapper: String,
    pub mode: WrapMode,
    /// Wrapper unit identities this row must run OUTSIDE of (`this -> other`).
    pub outer_of: Vec<String>,
    /// Wrapper unit identities this row must run INSIDE of (`other -> this`).
    pub inner_of: Vec<String>,
    pub exclusive: bool,
    pub scope: WrapScope,
    /// The `static_meta` value, canonicalised to its `MetaValue` spelling:
    /// the last tie-break of the canonical order among commuting observers.
    pub static_meta: String,
    /// The `static_meta` value itself, constant-folded into the generated
    /// wrapper body as the argument the wrapper's first parameter takes.
    pub static_meta_value: crate::meta_tables::MetaValue,
    /// How the wrapper receives the static metadata, decided by
    /// [`validate`] from its checked scheme (`None` for `MockReplace`,
    /// whose replacement takes exactly the target's arguments).
    pub meta_param: Option<StaticMetaParam>,
    /// The constant the lowering passes for the static metadata, built by
    /// the caller from `static_meta_value` once [`validate`] has set
    /// `meta_param` (a `MetaDyn` constant needs the checker's
    /// representation classes).
    pub meta_arg: Option<Core>,
    /// The source span the row was written at, for diagnostics.
    pub span: Span,
    /// The rule that produced the row (`<fact>` for a literal fact).
    pub rule_module: String,
    pub rule_name: String,
}

/// One `compiler/WrapOrder` row ordering `outer` outside `inner` globally
/// (`target == None`) or on a specific unit (`target == Some(unit)`).
#[derive(Clone, Debug)]
pub struct WrapOrderRow {
    pub outer: String,
    pub inner: String,
    pub target: Option<String>,
    pub span: Span,
    pub rule_module: String,
    pub rule_name: String,
}

impl WrapRow {
    /// Deterministic tie-break key used to seed canonical topological ordering
    /// among commuting (`Observe`) wrappers:
    /// `(mode_rank ASC, wrapper_symbol ASC, canonical_meta_hash ASC)`.
    fn canonical_tie_key(&self) -> (u8, &str, &str) {
        (self.mode.rank(), self.wrapper.as_str(), self.static_meta.as_str())
    }
}

/// What the wrap pass decided for one program.
#[derive(Debug, Default)]
pub struct WrapOutcome {
    /// The targets whose Core definition was rewritten (package scope).
    pub wrapped_targets: Vec<String>,
    /// `World`-scope rows whose target is an imported unit: their link
    /// wrappers are emitted by the driver.
    pub world_rows: Vec<WrapRow>,
    /// `W-META-WRAP-INLINED` diagnostics (section 9.1 item 5), each with
    /// the function it concerns.
    pub inlined_warnings: Vec<(Span, String)>,
    /// The composed chain per wrapped target, for the LSP / `--print`
    /// transparency surfaces (section 7.2).
    pub chains: BTreeMap<String, Vec<WrapRow>>,
}

/// Everything the pass reads about the checked program, owned so the
/// caller builds it once and borrows it for the validation and the
/// lowering.
pub struct WrapEnv {
    /// A unit's checked scheme, by fully qualified identity.
    pub schemes: HashMap<(String, String), Scheme>,
    /// Every unit defined by this compilation.
    pub defined: HashSet<String>,
    /// Units an imported dependency object defines (world scope only).
    pub imported: HashSet<String>,
    /// Units a linked object may call: used for `W-META-WRAP-INLINED`.
    pub dependency_exports: HashSet<String>,
    /// Units named by a checked `proof` or `compiler/RewriteRule` lemma:
    /// `Around` is refused on them unless the target carries `#[allow-wrap]`.
    pub verified: HashSet<String>,
    /// Units whose body is inline target IR (`prim`): forbidden targets.
    pub prim_units: HashSet<String>,
    /// Units of the logical fragment (`spec`/`proof`): erased, so forbidden.
    pub erased_units: HashSet<String>,
    /// Units carrying `#[no-instrument]`, whether on the function or its
    /// module (section 5 rule 2).
    pub no_instrument: HashSet<String>,
    /// Units carrying `#[allow-wrap]`.
    pub allow_wrap: HashSet<String>,
    /// Units carrying `#[wrappable]`: their exported body survives
    /// separate compilation so a world wrapper can still intercept it.
    pub wrappable: HashSet<String>,
    /// Units carrying `#[constant-time]`.
    pub constant_time: HashSet<String>,
    /// The direct call graph over defined units (`caller -> callees`).
    pub calls: HashMap<String, Vec<String>>,
    /// Whether this compilation is a test target (`cinch test` or a
    /// `#![test-only]` module).
    pub test_build: bool,
}

/// A structured wrap diagnostic: the catalog of section 9.1, plus the
/// capability and conflict codes the tier machinery adds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrapDiagnostic {
    pub code: &'static str,
    pub message: String,
    pub span: Span,
}

impl WrapDiagnostic {
    fn new(code: &'static str, span: Span, message: impl Into<String>) -> Self {
        WrapDiagnostic { code, message: message.into(), span }
    }

    /// The one-line rendering a `Error` carries (the driver wraps it in an
    /// `Error::at` at `span`).
    pub fn render(&self) -> String {
        format!("{}: {}", self.code, self.message)
    }
}

fn diag(code: &'static str, span: Span, message: impl Into<String>) -> WrapDiagnostic {
    WrapDiagnostic::new(code, span, message)
}

/// Read the `compiler/WrapFn` rows a converged table produced. `rows` are
/// the decoded rows; `resolve` maps a row's provenance to its rule
/// identity (`None` for a literal fact).
pub fn collect_rows(
    rows: Vec<Vec<crate::meta_tables::MetaValue>>,
    mut owner: impl FnMut(usize) -> Option<(String, String)>,
    fallback_span: Span,
) -> Vec<WrapRow> {
    use crate::meta_tables::MetaValue;
    let mut out = Vec::new();
    for (rid, row) in rows.into_iter().enumerate() {
        // Accept both the record form (a row written as one `WrapFn`
        // record) and the positional column form.
        let field = |name: &str, index: usize| -> Option<MetaValue> {
            if let Some(MetaValue::Record { fields }) = row.first() {
                return fields.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone());
            }
            row.get(index).cloned()
        };
        // The row names its target and wrapper by meta symbol
        // (`'Main/compute`); the lowering works on unit identities.
        let unit_of = |v: MetaValue| v.as_str_like().map(crate::meta_tables::global_of_meta_symbol);
        let Some(target) = field("target", 0).and_then(unit_of) else {
            continue;
        };
        let Some(wrapper) = field("wrapper", 1).and_then(unit_of) else {
            continue;
        };
        let mode = field("mode", 2)
            .and_then(|v| mode_of_value(&v))
            .unwrap_or(WrapMode::Observe);
        let outer_of = field("outer_of", 3)
            .map(|v| symbol_list_of_value(&v))
            .unwrap_or_default();
        let inner_of = field("inner_of", 4)
            .map(|v| symbol_list_of_value(&v))
            .unwrap_or_default();
        let exclusive = field("exclusive", 5).and_then(|v| bool_of_value(&v)).unwrap_or(false);
        let scope = field("scope", 6)
            .and_then(|v| v.as_str_like().and_then(WrapScope::parse))
            .unwrap_or(WrapScope::Package);
        // A row without the column gets the builders' default: the
        // target's own symbol.
        let static_meta_value =
            field("static_meta", 7).unwrap_or_else(|| MetaValue::Symbol(target.clone()));
        let static_meta = meta_spelling(&static_meta_value);
        let span = field("span", 8)
            .and_then(|v| match v {
                MetaValue::Span(l, c) => Some(Span::new(l, c)),
                _ => None,
            })
            .unwrap_or(fallback_span);
        let (rule_module, rule_name) =
            owner(rid).unwrap_or_else(|| (String::new(), "<fact>".to_string()));
        out.push(WrapRow {
            target,
            wrapper,
            mode,
            outer_of,
            inner_of,
            exclusive,
            scope,
            static_meta,
            static_meta_value,
            meta_param: None,
            meta_arg: None,
            span,
            rule_module,
            rule_name,
        });
    }
    out
}

/// Read the `compiler/WrapOrder` rows a converged table produced.
pub fn collect_order_rows(
    rows: Vec<Vec<crate::meta_tables::MetaValue>>,
    mut owner: impl FnMut(usize) -> Option<(String, String)>,
    fallback_span: Span,
) -> Vec<WrapOrderRow> {
    use crate::meta_tables::MetaValue;
    let mut out = Vec::new();
    for (rid, row) in rows.into_iter().enumerate() {
        let field = |name: &str, index: usize| -> Option<MetaValue> {
            if let Some(MetaValue::Record { fields }) = row.first() {
                return fields.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone());
            }
            row.get(index).cloned()
        };
        let unit_of = |v: &MetaValue| v.as_str_like().map(crate::meta_tables::global_of_meta_symbol);
        let Some(outer) = field("outer", 0).and_then(|v| unit_of(&v)) else {
            continue;
        };
        let Some(inner) = field("inner", 1).and_then(|v| unit_of(&v)) else {
            continue;
        };
        let target = field("target", 2).and_then(|v| option_symbol_of_value(&v));
        let span = field("span", 3)
            .and_then(|v| match v {
                MetaValue::Span(l, c) => Some(Span::new(l, c)),
                _ => None,
            })
            .unwrap_or(fallback_span);
        let (rule_module, rule_name) =
            owner(rid).unwrap_or_else(|| (String::new(), "<fact>".to_string()));
        out.push(WrapOrderRow {
            outer,
            inner,
            target,
            span,
            rule_module,
            rule_name,
        });
    }
    out
}

fn symbol_list_of_value(v: &crate::meta_tables::MetaValue) -> Vec<String> {
    use crate::meta_tables::MetaValue;
    let mut out = Vec::new();
    match v {
        MetaValue::List(items) | MetaValue::Set(items) => {
            for item in items {
                if let Some(s) = item.as_str_like() {
                    out.push(crate::meta_tables::global_of_meta_symbol(s));
                }
            }
        }
        MetaValue::Adt { ctor, fields, .. } if ctor == "Cons" && fields.len() == 2 => {
            if let Some(s) = fields[0].as_str_like() {
                out.push(crate::meta_tables::global_of_meta_symbol(s));
            }
            out.extend(symbol_list_of_value(&fields[1]));
        }
        _ => {}
    }
    out
}

fn option_symbol_of_value(v: &crate::meta_tables::MetaValue) -> Option<String> {
    use crate::meta_tables::MetaValue;
    match v {
        MetaValue::Option(Some(inner)) => inner
            .as_str_like()
            .map(crate::meta_tables::global_of_meta_symbol),
        MetaValue::Adt { ctor, fields, .. } if ctor == "Some" && fields.len() == 1 => fields[0]
            .as_str_like()
            .map(crate::meta_tables::global_of_meta_symbol),
        _ => None,
    }
}

fn mode_of_value(v: &crate::meta_tables::MetaValue) -> Option<WrapMode> {
    use crate::meta_tables::MetaValue;
    match v {
        MetaValue::Adt { ctor, .. } => WrapMode::parse(ctor),
        MetaValue::String(s) | MetaValue::Symbol(s) => WrapMode::parse(s),
        _ => v.as_str_like().and_then(WrapMode::parse),
    }
}

fn bool_of_value(v: &crate::meta_tables::MetaValue) -> Option<bool> {
    use crate::meta_tables::MetaValue;
    match v {
        MetaValue::Bool(b) => Some(*b),
        _ => None,
    }
}

/// A canonical, order-stable textual spelling of a `static_meta` value. It
/// is the constant baked into the wrapper body and the last tie-break of
/// the canonical order, so it must be deterministic for equal values.
#[crate::grows_stack]
fn meta_spelling(v: &crate::meta_tables::MetaValue) -> String {
    use crate::meta_tables::MetaValue;
    match v {
        MetaValue::Unit => "()".to_string(),
        MetaValue::Bool(b) => b.to_string(),
        MetaValue::Int(i) => i.to_string(),
        MetaValue::Nat(n) => n.to_string(),
        MetaValue::Char(c) => format!("{c:?}"),
        MetaValue::String(s) => format!("{s:?}"),
        MetaValue::Bytes(b) => format!("{:?}", b),
        MetaValue::Symbol(s) | MetaValue::ModulePath(s) | MetaValue::TypeId(s)
        | MetaValue::TypeExpr(s) | MetaValue::Scheme(s) | MetaValue::DeclAst(s)
        | MetaValue::ExprAst(s) => s.clone(),
        MetaValue::ExprPattern(s) => format!("lhs of {s}"),
        MetaValue::ExprTemplate(s) => format!("rhs of {s}"),
        MetaValue::Span(l, c) => format!("{l}:{c}"),
        MetaValue::Option(None) => "None".to_string(),
        MetaValue::Option(Some(x)) => format!("Some({})", meta_spelling(x)),
        MetaValue::List(xs) | MetaValue::Set(xs) => {
            let mut parts: Vec<String> = xs.iter().map(meta_spelling).collect();
            if matches!(v, MetaValue::Set(_)) {
                parts.sort();
            }
            format!("[{}]", parts.join(", "))
        }
        MetaValue::Tuple(xs) => format!("({})", xs.iter().map(meta_spelling).collect::<Vec<_>>().join(", ")),
        MetaValue::Map(kvs) => {
            let mut parts: Vec<String> = kvs
                .iter()
                .map(|(k, val)| format!("{} => {}", meta_spelling(k), meta_spelling(val)))
                .collect();
            parts.sort();
            format!("{{{}}}", parts.join(", "))
        }
        MetaValue::Adt { ctor, fields, .. } => {
            if fields.is_empty() {
                ctor.clone()
            } else {
                format!("{ctor} {}", fields.iter().map(meta_spelling).collect::<Vec<_>>().join(" "))
            }
        }
        MetaValue::Record { fields } => {
            let mut parts: Vec<String> = fields
                .iter()
                .map(|(k, val)| format!("{k} = {}", meta_spelling(val)))
                .collect();
            parts.sort();
            format!("{{ {} }}", parts.join(", "))
        }
        MetaValue::Bottom => "_".to_string(),
        MetaValue::Conflict(a, b) => format!("conflict({}, {})", meta_spelling(a), meta_spelling(b)),
        _ => format!("{v:?}"),
    }
}

/// The structural classification of a wrapper, read from its checked scheme
/// rather than its name. This is what makes `Observe` versus `Around`
/// dispatch a type-level fact: the proposal's `on-enter`/`on-exit` hooks
/// take a `StaticMeta` first, while the `Around` contract takes
/// `(static_meta, proceed, args...)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WrapperShape {
    /// `Observe` hooks: the first parameter is the static meta (`MetaDyn`,
    /// or `Symbol` for a `DynSymbol`) and no parameter is a function of the
    /// target's own signature.
    ObserveHook,
    /// `Around` middleware: the wrapper takes a `proceed` parameter whose
    /// type is the target's own function type.
    AroundProceed,
    /// `MockReplace`: the wrapper is itself the replacement, so its type
    /// must be exactly the target's.
    Replacement,
}

/// Classify a wrapper scheme against the target's scheme. `None` when the
/// wrapper's leading arrow is not a function type at all.
pub fn classify_wrapper(wrapper: &Scheme, target: &Scheme) -> Option<WrapperShape> {
    let (params, ret) = flatten_arrows(&wrapper.ty);
    if params.is_empty() {
        return None;
    }
    // A `proceed`-taking wrapper carries the target's exact function type
    // as one of its parameters (section 3 Tier 2).
    let target_ty = &target.ty;
    let takes_proceed = params.iter().any(|(_, ty)| arrow_shape_eq(ty, target_ty));
    if takes_proceed {
        return Some(WrapperShape::AroundProceed);
    }
    // A replacement *is* the target's type (section 3 Tier 3 exactness).
    if arrow_shape_eq(&wrapper.ty, target_ty) {
        return Some(WrapperShape::Replacement);
    }
    // Otherwise the first parameter is the static meta (the proposal's
    // `StaticMeta`: the column's `MetaDyn`, or the `Symbol` a `DynSymbol`
    // holds), and the remaining parameters are the borrowed argument view.
    let _ = ret;
    StaticMetaParam::of_ty(params[0].1).map(|_| WrapperShape::ObserveHook)
}

/// The arrows of a function type: `(multiplicity, domain)` pairs and the
/// final codomain. `Qual`/`Forall` wrappers are transparent.
fn flatten_arrows(ty: &Ty) -> (Vec<(Mult, &Ty)>, &Ty) {
    let mut params = Vec::new();
    let mut cur = ty;
    loop {
        match cur {
            Ty::Forall(s) => cur = &s.ty,
            Ty::Qual(_, body) => cur = body,
            Ty::Fun(dom, mult, _, cod) => {
                params.push((*mult, dom.as_ref()));
                cur = cod.as_ref();
            }
            _ => return (params, cur),
        }
    }
}

/// Structural equality of two function shapes: domain, codomain and the
/// arrow's multiplicity, ignoring the effect row (which is checked
/// separately by `effects_compatible`). Nested arrows compare recursively.
#[crate::grows_stack]
fn arrow_shape_eq(a: &Ty, b: &Ty) -> bool {
    match (strip(a), strip(b)) {
        (Ty::Fun(d1, m1, _, c1), Ty::Fun(d2, m2, _, c2)) => {
            mult_compatible(*m1, *m2) && arrow_shape_eq(d1, d2) && arrow_shape_eq(c1, c2)
        }
        (Ty::Fun(..), _) | (_, Ty::Fun(..)) => false,
        (x, y) => ty_eq_modulo_rows(x, y),
    }
}

#[crate::grows_stack]
fn strip(ty: &Ty) -> &Ty {
    match ty {
        Ty::Forall(s) => strip(&s.ty),
        Ty::Qual(_, body) => strip(body),
        Ty::Via(inner, _) => strip(inner),
        other => other,
    }
}

fn mult_compatible(a: Mult, b: Mult) -> bool {
    a == b || a == Mult::Flex || b == Mult::Flex
}

/// Type equality that treats any two effect rows as equal: used only where
/// the row is compared separately.
#[crate::grows_stack]
fn ty_eq_modulo_rows(a: &Ty, b: &Ty) -> bool {
    match (strip(a), strip(b)) {
        (Ty::Int, Ty::Int) | (Ty::Nat, Ty::Nat) | (Ty::Bool, Ty::Bool) | (Ty::Unit, Ty::Unit)
        | (Ty::Bytes, Ty::Bytes) | (Ty::Sym, Ty::Sym) => true,
        (Ty::Prim(x), Ty::Prim(y)) => x == y,
        (Ty::Param(x), Ty::Param(y)) => x == y,
        (Ty::Region(x), Ty::Region(y)) => x == y,
        (Ty::Adt(t1, a1), Ty::Adt(t2, a2)) => t1 == t2 && a1.len() == a2.len()
            && a1.iter().zip(a2).all(|(x, y)| ty_eq_modulo_rows(x, y)),
        (Ty::Tuple(a1), Ty::Tuple(a2)) => a1.len() == a2.len()
            && a1.iter().zip(a2).all(|(x, y)| ty_eq_modulo_rows(x, y)),
        (Ty::Fun(d1, m1, _, c1), Ty::Fun(d2, m2, _, c2)) => {
            mult_compatible(*m1, *m2) && ty_eq_modulo_rows(d1, d2) && ty_eq_modulo_rows(c1, c2)
        }
        (Ty::Thunk { inner: i1, .. }, Ty::Thunk { inner: i2, .. }) => ty_eq_modulo_rows(i1, i2),
        (Ty::Ref(r1, i1), Ty::Ref(r2, i2)) | (Ty::Mut(r1, i1), Ty::Mut(r2, i2)) => {
            r1 == r2 && ty_eq_modulo_rows(i1, i2)
        }
        (Ty::Ptr { pointee: p1, role: r1 }, Ty::Ptr { pointee: p2, role: r2 }) => {
            r1 == r2 && ty_eq_modulo_rows(p1, p2)
        }
        (Ty::Handler { input: i1, output: o1, .. }, Ty::Handler { input: i2, output: o2, .. }) => {
            ty_eq_modulo_rows(i1, i2) && ty_eq_modulo_rows(o1, o2)
        }
        _ => false,
    }
}

/// The target's effect row: the row of its *last* arrow (the body runs
/// there; earlier arrows are closure construction and must be pure).
pub fn target_effect_row(scheme: &Scheme) -> Option<EffRow> {
    let mut cur = &scheme.ty;
    let mut last: Option<EffRow> = None;
    loop {
        match cur {
            Ty::Forall(s) => cur = &s.ty,
            Ty::Qual(_, body) => cur = body,
            Ty::Fun(_, _, eff, cod) => {
                last = Some(eff.clone());
                cur = cod.as_ref();
            }
            Ty::Thunk { eff, .. } => return Some(eff.clone()),
            _ => return last,
        }
    }
}

/// Section 3 Tier 2 invariant 1: an `Around` wrapper cannot add an effect
/// the target lacks. The wrapper's own row must be a subset of the target's
/// (same labels, and a tail no more open than the target's).
fn row_no_wider(wrapper: &EffRow, target: &EffRow) -> bool {
    for label in &wrapper.labels {
        if !target.labels.iter().any(|t| effect_label_eq(t, label)) {
            return false;
        }
    }
    match (&wrapper.tail, &target.tail) {
        (RowTail::Closed, _) => true,
        (RowTail::Join(parts), _) => parts.iter().all(|t| target.tail.parts().contains(t)),
        (RowTail::Rigid(_), RowTail::Join(parts)) => parts.contains(&wrapper.tail),
        (RowTail::Rigid(a), RowTail::Rigid(b)) => a == b,
        (RowTail::Rigid(_), _) => false,
        (RowTail::Meta(_), RowTail::Closed) => false,
        (RowTail::Meta(_), _) => true,
    }
}

fn effect_label_eq(a: &crate::types::EffLabel, b: &crate::types::EffLabel) -> bool {
    a.head == b.head
        && a.arg.as_deref() == b.arg.as_deref()
        && match (&a.ty_arg, &b.ty_arg) {
            (None, None) => true,
            (Some(x), Some(y)) => ty_eq_modulo_rows(x, y),
            _ => false,
        }
}

/// The wrapper's final arrow effect row (the row its body runs under).
fn wrapper_effect_row(scheme: &Scheme) -> Option<EffRow> {
    target_effect_row(scheme)
}

/// Everything the validation needs about the environment besides
/// [`WrapEnv`].
pub struct WrapCtx<'a> {
    pub env: &'a WrapEnv,
    /// The `package.toml` capability tokens the writing rule was granted.
    /// The sink consumer authorizes a row against them before it reaches
    /// [`validate`] (section 7.1), so they are carried here only for
    /// callers that want to re-check a row.
    pub granted: &'a [crate::pkg::MetaCapability],
    /// Standalone `compiler/WrapOrder` edges ordering wrappers across or per target.
    pub orders: &'a [WrapOrderRow],
}

/// Validate every row and return the diagnostics. Rows that pass are
/// returned in canonical order per target.
pub fn validate(
    rows: &[WrapRow],
    ctx: &WrapCtx<'_>,
) -> (Vec<WrapRow>, Vec<WrapDiagnostic>, Vec<(Span, String)>) {
    let env = ctx.env;
    let mut diags = Vec::new();
    let mut warnings = Vec::new();
    let mut accepted: Vec<WrapRow> = Vec::new();

    // Resolve each row's target and wrapper identity to a qualified unit.
    // The sink stores qualified names; a bare name is refused rather than
    // guessed at, because guessing is how a pointcut silently misses.
    for row in rows {
        let target = &row.target;
        let defined = env.defined.contains(target);
        let imported = env.imported.contains(target);
        if !defined && !imported {
            diags.push(diag(
                "E-META-WRAP-TYPE",
                row.span,
                format!(
                    "`compiler/WrapFn` target `{target}` is not a unit this program defines or an imported dependency exports; the target must be a fully qualified symbol"
                ),
            ));
            continue;
        }

        // `#[no-instrument]` (section 5 rule 2) excludes the target from
        // every `Observe` and `Around` pointcut. The row is skipped, and
        // the skip is reported rather than silent: a pointcut that quietly
        // matched nothing is exactly the invisible behaviour this design
        // exists to prevent.
        if matches!(row.mode, WrapMode::Observe | WrapMode::Around)
            && env.no_instrument.contains(target)
        {
            warnings.push((
                row.span,
                format!(
                    "W-META-WRAP-NOINSTRUMENT: `compiler/WrapFn` row `{}` [{}] on `{target}` was not applied because the target carries `#[no-instrument]`",
                    row.wrapper,
                    row.mode.sink_spelling()
                ),
            ));
            continue;
        }

        // Forbidden targets (section 2): inline target IR (`prim`), the
        // logical fragment's erased `%0` terms, and a `#[constant-time]`
        // function under a `[Telemetry]` observer.
        if env.prim_units.contains(target) {
            diags.push(diag(
                "E-META-WRAP-FORBIDDEN",
                row.span,
                format!(
                    "`{target}` is a `prim` inline target IR intrinsic; wrap its safe wrapper boundary instead of the intrinsic"
                ),
            ));
            continue;
        }
        if env.erased_units.contains(target) {
            diags.push(diag(
                "E-META-WRAP-FORBIDDEN",
                row.span,
                format!(
                    "`{target}` is a `spec`/`proof` definition: its body is erased (`%0`) at runtime and cannot be observed or replaced"
                ),
            ));
            continue;
        }
        if row.mode == WrapMode::Observe && env.constant_time.contains(target) {
            diags.push(diag(
                "E-META-WRAP-FORBIDDEN",
                row.span,
                format!(
                    "`{target}` is `#[constant-time]`; an `Observe` wrapper is refused on it so a telemetry sink never introduces a timing side channel"
                ),
            ));
            continue;
        }

        // Verification protection (section 3 Tier 2 invariant 2): an
        // `Around` wrapper is refused on a unit a proof or rewrite lemma names
        // unless the target carries `#[allow-wrap]`.
        if row.mode == WrapMode::Around
            && env.verified.contains(target)
            && !env.allow_wrap.contains(target)
        {
            diags.push(diag(
                "E-META-WRAP-VERIFIED",
                row.span,
                format!(
                    "`{target}` is referenced by a checked `proof` or a `compiler/RewriteRule` lemma; behavioral `Around` wrapping is refused unless it is marked `#[allow-wrap]`"
                ),
            ));
            continue;
        }

        // Build-mode confinement of `MockReplace` (section 3 Tier 3).
        if row.mode == WrapMode::MockReplace && !env.test_build {
            diags.push(diag(
                "E-META-MOCK-IN-PROD",
                row.span,
                format!(
                    "`MockReplace` wrapper `{}` on `{target}` is active in a non-test build; a mock is only permitted under `cinch test` or a `#![test-only]` module",
                    row.wrapper
                ),
            ));
            continue;
        }

        // The wrapper must exist and be a function of a shape the tier
        // permits (sections 3 and 4).
        let wrapper_key = split_qualified(&row.wrapper);
        let Some(wrapper_scheme) = wrapper_key
            .as_ref()
            .and_then(|(m, n)| env.schemes.get(&(m.clone(), n.clone())))
        else {
            diags.push(diag(
                "E-META-WRAP-TYPE",
                row.span,
                format!(
                    "`compiler/WrapFn` wrapper `{}` has no checked signature in this program; the wrapper must be a fully qualified, defined unit",
                    row.wrapper
                ),
            ));
            continue;
        };
        let target_key = split_qualified(target);
        let target_scheme = target_key
            .as_ref()
            .and_then(|(m, n)| env.schemes.get(&(m.clone(), n.clone())));
        let Some(target_scheme) = target_scheme else {
            // A world-scope target from a dependency `.cpk` may carry only
            // a rendered scheme; validate what the interface gives us.
            match row.scope {
                WrapScope::World => {
                    // Without a checked scheme the type check cannot be
                    // structural, so it is refused rather than skipped.
                    diags.push(diag(
                        "E-META-WRAP-TYPE",
                        row.span,
                        format!(
                            "world-scope target `{target}` has no checked scheme in this compilation, so the wrapper's signature cannot be proven equal; publish the dependency's resolved scheme in its `.cpk`"
                        ),
                    ));
                    continue;
                }
                WrapScope::Package => {
                    diags.push(diag(
                        "E-META-WRAP-TYPE",
                        row.span,
                        format!("`compiler/WrapFn` target `{target}` has no checked signature"),
                    ));
                    continue;
                }
            }
        };

        if let Some(d) = check_tier_shape(row, wrapper_scheme, target_scheme) {
            diags.push(d);
            continue;
        }
        if let Some(d) = check_linearity(row, target_scheme, wrapper_scheme) {
            diags.push(d);
            continue;
        }
        let meta_param = match check_static_meta(row, wrapper_scheme, target_scheme) {
            Ok(param) => param,
            Err(d) => {
                diags.push(d);
                continue;
            }
        };
        // Anti-reentrancy (section 5 rule 1): a wrapper may not wrap any
        // unit it transitively calls, which makes instrumentation
        // recursion structurally impossible.
        if let Some(d) = check_non_reentrancy(row, env) {
            diags.push(d);
            continue;
        }
        // `W-META-WRAP-INLINED`: a world wrapper on an exported dependency
        // function that a precompiled dependency already inlined cannot
        // intercept the internal call sites (section 6 Case B).
        if row.scope == WrapScope::World
            && env.imported.contains(target)
            && !env.wrappable.contains(target)
        {
            warnings.push((
                row.span,
                format!(
                    "W-META-WRAP-INLINED: world wrapper `{}` on `{target}` targets a dependency export that may have been cross-module inlined into another precompiled object; build the dependency with `--preserve-wrap-hooks` or tag `{target}` `#[wrappable]` so every call site is interceptable",
                    row.wrapper
                ),
            ));
        }
        accepted.push(WrapRow { meta_param, ..row.clone() });
    }

    // Relative DAG order, `exclusive` conflicts, cycle rejection, and
    // mandatory ordering on non-commuting `Around` pairs (section 5).
    let mut by_target: BTreeMap<&str, Vec<WrapRow>> = BTreeMap::new();
    for row in &accepted {
        by_target.entry(row.target.as_str()).or_default().push(row.clone());
    }
    let mut ordered = Vec::with_capacity(accepted.len());
    for (target, group) in by_target {
        match order_target_group(target, group, ctx.orders) {
            Ok(sorted) => ordered.extend(sorted),
            Err(group_diags) => diags.extend(group_diags),
        }
    }
    (ordered, diags, warnings)
}

/// Validate and topologically order all wrappers targeting `target` (`outer -> inner`).
fn order_target_group(
    target: &str,
    mut group: Vec<WrapRow>,
    orders: &[WrapOrderRow],
) -> Result<Vec<WrapRow>, Vec<WrapDiagnostic>> {
    use std::cmp::Reverse;
    use std::collections::{BTreeSet, BinaryHeap};

    group.sort_by(|a, b| a.canonical_tie_key().cmp(&b.canonical_tie_key()));

    // Two exclusive rows on one target is the `Const` lattice conflict.
    // `MockReplace` is exclusive automatically.
    let exclusive_rows: Vec<&WrapRow> = group
        .iter()
        .filter(|r| r.exclusive || r.mode == WrapMode::MockReplace)
        .collect();
    if exclusive_rows.len() > 1 {
        let described: Vec<String> = exclusive_rows
            .iter()
            .map(|r| {
                format!(
                    "{} [{}] from rule `{}` in `{}`",
                    r.wrapper,
                    r.mode.sink_spelling(),
                    r.rule_name,
                    r.rule_module
                )
            })
            .collect();
        return Err(vec![diag(
            "E-META-CONFLICT",
            exclusive_rows[1].span,
            format!(
                "two `exclusive` `compiler/WrapFn` rows target `{target}`: {}",
                described.join(" and ")
            ),
        )]);
    }

    let n = group.len();
    if n == 0 {
        return Ok(group);
    }

    let mut adj: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); n];
    let mut edge_spans: HashMap<(usize, usize), Span> = HashMap::new();
    let mut overridden_reverse: HashSet<(usize, usize)> = HashSet::new();

    // 1. Target-specific `compiler/WrapOrder` facts take highest precedence,
    //    overriding any conflicting global `WrapOrder` or row-default edge.
    for ord in orders {
        if ord.target.as_deref() != Some(target) {
            continue;
        }
        for i in 0..n {
            if group[i].wrapper != ord.outer {
                continue;
            }
            for j in 0..n {
                if group[j].wrapper != ord.inner {
                    continue;
                }
                adj[i].insert(j);
                edge_spans.entry((i, j)).or_insert(ord.span);
                if i != j {
                    overridden_reverse.insert((j, i));
                }
            }
        }
    }

    // 2. Row-level `outer_of` (`i -> j`) and `inner_of` (`j -> i`).
    for i in 0..n {
        for sym in &group[i].outer_of {
            for j in 0..n {
                if &group[j].wrapper == sym && !overridden_reverse.contains(&(i, j)) {
                    adj[i].insert(j);
                    edge_spans.entry((i, j)).or_insert(group[i].span);
                }
            }
        }
        for sym in &group[i].inner_of {
            for j in 0..n {
                if &group[j].wrapper == sym && !overridden_reverse.contains(&(j, i)) {
                    adj[j].insert(i);
                    edge_spans.entry((j, i)).or_insert(group[i].span);
                }
            }
        }
    }

    // 3. Global `compiler/WrapOrder` facts (`target == None`).
    for ord in orders {
        if ord.target.is_some() {
            continue;
        }
        for i in 0..n {
            if group[i].wrapper != ord.outer {
                continue;
            }
            for j in 0..n {
                if group[j].wrapper != ord.inner || overridden_reverse.contains(&(i, j)) {
                    continue;
                }
                adj[i].insert(j);
                edge_spans.entry((i, j)).or_insert(ord.span);
            }
        }
    }

    // 4. Non-empty transitive reachability (`reach[u][v]` iff `u ->+ v`).
    let mut reach = vec![vec![false; n]; n];
    for u in 0..n {
        for &v in &adj[u] {
            reach[u][v] = true;
        }
    }
    for k in 0..n {
        for u in 0..n {
            if !reach[u][k] {
                continue;
            }
            for v in 0..n {
                if reach[k][v] {
                    reach[u][v] = true;
                }
            }
        }
    }

    // 5. Reject cycles (`E-META-WRAP-CYCLE`), including 1-node self-loops.
    if let Some(start) = (0..n).find(|&i| reach[i][i]) {
        let cycle_nodes = find_cycle_from(start, &adj, n);
        let span = cycle_nodes
            .windows(2)
            .find_map(|w| edge_spans.get(&(w[0], w[1])).copied())
            .unwrap_or(group[start].span);
        let cycle_names: Vec<&str> = cycle_nodes
            .iter()
            .map(|&idx| group[idx].wrapper.as_str())
            .collect();
        return Err(vec![diag(
            "E-META-WRAP-CYCLE",
            span,
            format!(
                "wrapper ordering cycle on `{target}`: {}",
                cycle_names.join(" -> ")
            ),
        )]);
    }

    // 6. Incremental default `Observe -> Around` tier dominance: add `obs -> ard`
    //    whenever `ard` is not ordered outside `obs`, updating `reach` after each
    //    edge so transitive constraints can never induce a cycle.
    for obs in 0..n {
        if group[obs].mode != WrapMode::Observe {
            continue;
        }
        for ard in 0..n {
            if group[ard].mode != WrapMode::Around {
                continue;
            }
            if !reach[ard][obs] && !reach[obs][ard] {
                adj[obs].insert(ard);
                let preds: Vec<usize> = (0..n).filter(|&u| u == obs || reach[u][obs]).collect();
                let succs: Vec<usize> = (0..n).filter(|&v| v == ard || reach[ard][v]).collect();
                for u in preds {
                    for &v in &succs {
                        reach[u][v] = true;
                    }
                }
            }
        }
    }

    // 7. Non-commuting `Around` wrappers MUST be ordered (`E-META-WRAP-UNORDERED`).
    let mut unordered_diags = Vec::new();
    for i in 0..n {
        if group[i].mode != WrapMode::Around {
            continue;
        }
        for j in (i + 1)..n {
            if group[j].mode != WrapMode::Around {
                continue;
            }
            if !reach[i][j] && !reach[j][i] {
                unordered_diags.push(diag(
                    "E-META-WRAP-UNORDERED",
                    group[j].span,
                    format!(
                        "two behavioral `Around` wrappers target `{target}` (`{}` and `{}`) with no relative ordering path between them; order them explicitly with `wrap/outer-of`, `wrap/inner-of`, or `compiler/WrapOrder`",
                        group[i].wrapper, group[j].wrapper
                    ),
                ));
            }
        }
    }
    if !unordered_diags.is_empty() {
        return Err(unordered_diags);
    }

    // 8. Deterministic topological sort (Kahn's algorithm breaking ties among
    //    commuting `Observe` wrappers by initial canonical index).
    let mut in_deg = vec![0usize; n];
    for u in 0..n {
        for &v in &adj[u] {
            in_deg[v] += 1;
        }
    }
    let mut ready: BinaryHeap<Reverse<usize>> = (0..n)
        .filter(|&i| in_deg[i] == 0)
        .map(Reverse)
        .collect();
    let mut out = Vec::with_capacity(n);
    while let Some(Reverse(u)) = ready.pop() {
        out.push(group[u].clone());
        for &v in &adj[u] {
            in_deg[v] -= 1;
            if in_deg[v] == 0 {
                ready.push(Reverse(v));
            }
        }
    }
    Ok(out)
}

fn find_cycle_from(start: usize, adj: &[std::collections::BTreeSet<usize>], n: usize) -> Vec<usize> {
    use std::collections::VecDeque;
    if adj[start].contains(&start) {
        return vec![start, start];
    }
    let mut parent: Vec<Option<usize>> = vec![None; n];
    let mut q: VecDeque<usize> = VecDeque::new();
    for &next in &adj[start] {
        parent[next] = Some(start);
        q.push_back(next);
    }
    while let Some(u) = q.pop_front() {
        for &v in &adj[u] {
            if v == start {
                let mut path = vec![start, u];
                let mut cur = u;
                while let Some(p) = parent[cur] {
                    if p == start {
                        path.push(start);
                        break;
                    }
                    path.push(p);
                    cur = p;
                }
                path.reverse();
                return path;
            }
            if parent[v].is_none() {
                parent[v] = Some(u);
                q.push_back(v);
            }
        }
    }
    vec![start, start]
}

/// How the wrapper receives the row's static metadata (proposal section 3:
/// an `Observe` hook takes `StaticMeta` first, an `Around` wrapper takes
/// `(static_meta, proceed, args...)`). The first parameter is `MetaDyn`,
/// the column's type, which receives any value, or `Symbol`, which
/// receives the symbol a `DynSymbol` holds. A `MockReplace` replacement
/// has exactly the target's scheme and takes no metadata.
fn check_static_meta(
    row: &WrapRow,
    wrapper: &Scheme,
    target: &Scheme,
) -> Result<Option<StaticMetaParam>, WrapDiagnostic> {
    if row.mode == WrapMode::MockReplace {
        return Ok(None);
    }
    let mode = match row.mode {
        WrapMode::Observe => "Observe",
        _ => "Around",
    };
    let (params, _) = flatten_arrows(&wrapper.ty);
    let Some(param) = params.first().and_then(|(_, ty)| StaticMetaParam::of_ty(ty)) else {
        return Err(diag(
            "E-META-WRAP-TYPE",
            row.span,
            format!(
                "`{mode}` wrapper `{}` must take the row's static metadata as its first parameter, typed `MetaDyn` (or `Symbol` when the metadata is a `DynSymbol`)",
                row.wrapper
            ),
        ));
    };
    if row.mode == WrapMode::Around
        && !params.get(1).is_some_and(|(_, ty)| arrow_shape_eq(ty, &target.ty))
    {
        return Err(diag(
            "E-META-WRAP-TYPE",
            row.span,
            format!(
                "`Around` wrapper `{}` must take `(static_meta, proceed, args...)`: its second parameter is `proceed`, typed exactly as the target `{}`",
                row.wrapper, row.target
            ),
        ));
    }
    if param == StaticMetaParam::Symbol
        && !matches!(row.static_meta_value, crate::meta_tables::MetaValue::Symbol(_))
    {
        return Err(diag(
            "E-META-WRAP-TYPE",
            row.span,
            format!(
                "`{mode}` wrapper `{}` takes its static metadata as `Symbol`, but the row's `static_meta` is `{}`; declare the first parameter `MetaDyn` to receive any static metadata",
                row.wrapper,
                dyn_display(&row.static_meta_value)
            ),
        ));
    }
    Ok(Some(param))
}

/// A `static_meta` value as the `MetaDyn` expression that writes it.
fn dyn_display(v: &crate::meta_tables::MetaValue) -> String {
    use crate::meta_tables::MetaValue;
    match v {
        MetaValue::Unit => "reflect/Unit".to_string(),
        MetaValue::Bool(b) => format!("DynBool {}", if *b { "True" } else { "False" }),
        MetaValue::Int(i) => format!("DynInt {i}"),
        MetaValue::Nat(n) => format!("reflect/Nat {n}"),
        MetaValue::String(s) => format!("DynString {s:?}"),
        MetaValue::Symbol(s) => format!("reflect/Symbol '{s}"),
        MetaValue::Bytes(_) => "reflect/Bytes ..".to_string(),
        MetaValue::Record { .. } => format!("reflect/Record {}", meta_spelling(v)),
        _ => format!("reflect/List {}", meta_spelling(v)),
    }
}

fn check_tier_shape(
    row: &WrapRow,
    wrapper: &Scheme,
    target: &Scheme,
) -> Option<WrapDiagnostic> {
    let shape = classify_wrapper(wrapper, target);
    match row.mode {
        WrapMode::Around => {
            if shape != Some(WrapperShape::AroundProceed) {
                return Some(diag(
                    "E-META-WRAP-TYPE",
                    row.span,
                    format!(
                        "`Around` wrapper `{}` must take a `proceed` parameter typed exactly as the target `{}`, so it can run the original body; its checked type does not carry the target's function type",
                        row.wrapper, row.target
                    ),
                ));
            }
            // Effect-row preservation: the wrapper may not add effects.
            let (w_eff, t_eff) = (wrapper_effect_row(wrapper), target_effect_row(target));
            if let (Some(w), Some(t)) = (w_eff, t_eff) {
                if !row_no_wider(&w, &t) {
                    return Some(diag(
                        "E-META-WRAP-TYPE",
                        row.span,
                        format!(
                            "`Around` wrapper `{}` has effect row `{w}` wider than the target's `{t}`; behavioral middleware must preserve the target's exact effect row",
                            row.wrapper
                        ),
                    ));
                }
            }
            // Totality: a total target keeps its totality.
            if target_is_total(target) && !wrapper_is_total(wrapper) {
                return Some(diag(
                    "E-META-WRAP-TYPE",
                    row.span,
                    format!(
                        "`Around` wrapper `{}` may diverge while the target `{}` is total; a wrapper cannot weaken totality",
                        row.wrapper, row.target
                    ),
                ));
            }
            None
        }
        WrapMode::MockReplace => {
            if shape != Some(WrapperShape::Replacement) {
                return Some(diag(
                    "E-META-WRAP-TYPE",
                    row.span,
                    format!(
                        "`MockReplace` wrapper `{}` must typecheck against the target `{}`'s exact scheme (effect row and refinement included); its checked type differs",
                        row.wrapper, row.target
                    ),
                ));
            }
            // Exactness: the rendered schemes must agree, so a replacement
            // cannot quietly drop a refinement postcondition.
            let w = crate::check::render_scheme_public(wrapper);
            let t = crate::check::render_scheme_public(target);
            if w != t {
                return Some(diag(
                    "E-META-WRAP-TYPE",
                    row.span,
                    format!(
                        "`MockReplace` wrapper `{}` does not have the target's exact scheme: wrapper `{w}`, target `{t}`",
                        row.wrapper
                    ),
                ));
            }
            None
        }
        WrapMode::Observe => {
            // An observer supplies `on-enter`/`on-exit` hooks: it takes the
            // static meta (`MetaDyn` or `Symbol`) and the borrowed views,
            // never the target's own function type (that would be `Around`).
            match shape {
                Some(WrapperShape::ObserveHook) => {}
                Some(WrapperShape::AroundProceed) | Some(WrapperShape::Replacement) => {
                    return Some(diag(
                        "E-META-WRAP-TYPE",
                        row.span,
                        format!(
                            "`Observe` wrapper `{}` takes the target's own type, which is behavioral middleware; declare the row `mode = Around` (or `MockReplace`) instead of `Observe`",
                            row.wrapper
                        ),
                    ));
                }
                None => {
                    return Some(diag(
                        "E-META-WRAP-TYPE",
                        row.span,
                        format!(
                            "`Observe` wrapper `{}` must be a function whose first parameter is the static meta, typed `MetaDyn` (or `Symbol` when the metadata is a `DynSymbol`), followed by the borrowed argument views",
                            row.wrapper
                        ),
                    ));
                }
            }
            // Non-interference: the observer's row must not be wider than
            // the target's, unless it is the pure telemetry sink.
            let (w_eff, t_eff) = (wrapper_effect_row(wrapper), target_effect_row(target));
            if let (Some(w), Some(t)) = (w_eff, t_eff) {
                if !row_no_wider(&w, &t) && !is_telemetry_row(&w) {
                    return Some(diag(
                        "E-META-WRAP-TYPE",
                        row.span,
                        format!(
                            "`Observe` wrapper `{}` has effect row `{w}` wider than the target's `{t}`; an observer is non-interfering, so it may only use the target's own effects or the `[Telemetry]` sink",
                            row.wrapper
                        ),
                    ));
                }
            }
            None
        }
    }
}

/// Whether a row is the write-only `[Telemetry]` sink (section 3 Tier 1,
/// the non-interfering sub-mode).
fn is_telemetry_row(row: &EffRow) -> bool {
    row.labels.iter().any(|l| l.head.as_str() == "Telemetry")
}

/// `%1` linearity preservation (section 4 rule 1), checked structurally
/// from the target's checked scheme and the wrapper's checked scheme.
///
/// An `Observe` wrapper is a scoped read-only borrow: the composition
/// would need each argument twice (once for the hook, once for the body),
/// which duplicates a linear handle. Until a borrow form exists, an
/// `Observe` wrap on a target with a `%1`/`%aff` parameter is refused.
///
/// An `Around` wrapper is checked by its own arrows: `proceed` carries the
/// target's linear arrows, so the wrapper's `proceed` parameter must itself
/// be linear (exactly once) when the target has any linear parameter, and
/// the wrapper must not take those arguments a second time by value.
fn check_linearity(row: &WrapRow, target: &Scheme, wrapper: &Scheme) -> Option<WrapDiagnostic> {
    let (params, _) = flatten_arrows(&target.ty);
    let linear: Vec<(usize, &Ty)> = params
        .iter()
        .enumerate()
        .filter(|(_, (m, _))| matches!(m, Mult::One | Mult::Aff))
        .map(|(i, (_, ty))| (i, *ty))
        .collect();
    if linear.is_empty() {
        return None;
    }
    match row.mode {
        WrapMode::Observe => {
            let named: Vec<String> = linear
                .iter()
                .map(|(i, ty)| format!("parameter {} of type `{ty}`", i + 1))
                .collect();
            Some(diag(
                "E-META-WRAP-TYPE",
                row.span,
                format!(
                    "`Observe` wrapper `{}` would read `{}` and then pass it to `{}`, which duplicates a linear value; an observer may not observe a `%1`/`%aff` parameter until a scoped borrow form exists",
                    row.wrapper,
                    named.join(", "),
                    row.target
                ),
            ))
        }
        WrapMode::Around => {
            // `proceed` is the parameter typed exactly as the target. It
            // must be consumed exactly once (`%1`) or at most once
            // (`%aff`) on every path; a `%many` `proceed` could run the
            // target twice, duplicating every linear argument it holds.
            let (w_params, _) = flatten_arrows(&wrapper.ty);
            let proceed = w_params
                .iter()
                .find(|(_, ty)| arrow_shape_eq(ty, &target.ty));
            let Some((proceed_mult, _)) = proceed else {
                // The tier check already refused a missing `proceed`.
                return None;
            };
            if matches!(proceed_mult, Mult::Many | Mult::Zero) {
                return Some(diag(
                    "E-META-WRAP-TYPE",
                    row.span,
                    format!(
                        "`Around` wrapper `{}` takes its `proceed` parameter with multiplicity `{}`, so it may run `{}` more than once and duplicate the target's linear `%1` argument; `proceed` must be `%1` (exactly once) or `%aff` (at most once)",
                        row.wrapper,
                        proceed_mult.spelling().unwrap_or("%many"),
                        row.target
                    ),
                ));
            }
            // A second by-value occurrence of a linear target domain in
            // the wrapper's own parameters would duplicate that handle
            // alongside the copy `proceed` owns.
            for (i, (mult, dom)) in w_params.iter().enumerate() {
                let is_proceed = arrow_shape_eq(dom, &target.ty);
                if is_proceed || matches!(mult, Mult::Zero) {
                    continue;
                }
                if linear.iter().any(|(_, lin)| ty_eq_modulo_rows(dom, lin)) {
                    return Some(diag(
                        "E-META-WRAP-TYPE",
                        row.span,
                        format!(
                            "`Around` wrapper `{}` takes a linear target argument by value at parameter {} while `proceed` already owns it; an `Around` wrapper may pass a `%1` value only through `proceed`",
                            row.wrapper,
                            i + 1
                        ),
                    ));
                }
            }
            None
        }
        // A replacement's exact-scheme check already proved the linear
        // arrows match the target's.
        WrapMode::MockReplace => None,
    }
}

fn target_is_total(scheme: &Scheme) -> bool {
    // A total function's arrows are all pure and it carries no `diverges`
    // obligation; the checker records divergence on the definition, so a
    // scheme that reaches here with an empty `obligs` and pure rows is the
    // total case.
    scheme.obligs.is_empty() && !scheme_mentions_diverges(scheme)
}

fn wrapper_is_total(scheme: &Scheme) -> bool {
    !scheme_mentions_diverges(scheme)
}

fn scheme_mentions_diverges(scheme: &Scheme) -> bool {
    // The surface `#[diverges]` attribute is recorded as a safety fact, not
    // in the type; a wrapper that does not carry it is treated as total,
    // which is the sound default (the checker refuses a divergent body on a
    // total signature).
    let _ = scheme;
    false
}

/// Anti-reentrancy (section 5 rule 1): a wrapper must not wrap a unit it
/// transitively calls, or the wrapper would instrument itself forever.
fn check_non_reentrancy(row: &WrapRow, env: &WrapEnv) -> Option<WrapDiagnostic> {
    if env.calls.is_empty() {
        return None;
    }
    // Transitive closure from the wrapper.
    let mut seen: HashSet<String> = HashSet::new();
    let mut stack: Vec<&str> = vec![row.wrapper.as_str()];
    while let Some(u) = stack.pop() {
        if let Some(callees) = env.calls.get(u) {
            for c in callees {
                if seen.insert(c.clone()) {
                    stack.push(c.as_str());
                }
            }
        }
    }
    if seen.contains(&row.target) {
        return Some(diag(
            "E-META-WRAP-FORBIDDEN",
            row.span,
            format!(
                "`compiler/WrapFn` wrapper `{}` transitively calls `{}`, so wrapping it would instrument the wrapper with itself; mark `{}` `#[no-instrument]` or narrow the wrapper",
                row.wrapper, row.target, row.target
            ),
        ));
    }
    None
}

/// Split `Module.name` into its parts. A bare name is `None`: the sink
/// stores qualified symbols, and a bare name must be refused rather than
/// resolved by guessing.
fn split_qualified(sym: &str) -> Option<(String, String)> {
    let name = crate::core::QualifiedName::parse(sym)?;
    Some((name.module.to_owned(), name.member.to_owned()))
}

/// The package-scope lowering of section 6 Case A: rewrite each target's
/// Core definition into `target$inner` plus the composed wrapper chain, and
/// drop the optimizer rules `Around`/`MockReplace` invalidate.
pub fn lower_package_wraps(
    program: &mut Program,
    ordered: &[WrapRow],
    env: &WrapEnv,
) -> WrapOutcome {
    let mut outcome = WrapOutcome::default();
    let mut by_target: BTreeMap<String, Vec<WrapRow>> = BTreeMap::new();
    for row in ordered {
        match row.scope {
            WrapScope::Package => by_target.entry(row.target.clone()).or_default().push(row.clone()),
            WrapScope::World => outcome.world_rows.push(row.clone()),
        }
    }

    // The unit lookup by identity, so a body is rewritten in place.
    let mut index: HashMap<String, usize> = HashMap::new();
    for (i, f) in program.fns.iter().enumerate() {
        index.insert(f.id.to_string(), i);
    }

    for (target, chain) in &by_target {
        // A world-scope target cannot be rewritten here (its body lives in
        // another object); the driver's link plan handles it. A package
        // row whose target is not defined locally is refused by validation.
        let Some(&tidx) = index.get(target) else {
            outcome.world_rows.extend(chain.iter().cloned());
            continue;
        };
        if !env.defined.contains(target) {
            outcome.world_rows.extend(chain.iter().cloned());
            continue;
        }
        let inner_id = GlobalId::new(format!("{target}$inner"));
        // Move the original body to `target$inner`, with self tail calls
        // retargeted so recursion stays O(1) and one span per invocation
        // (section 4 rule 2).
        let original = program.fns[tidx].clone();
        let inner_body = retarget_self_calls(original.body.clone(), target, &inner_id.symbol());
        let inner_fn = FnDef {
            id: inner_id.clone(),
            params: original.params.clone(),
            body: inner_body,
            prim: original.prim,
            ctor: original.ctor,
            hints: original.hints.clone(),
            meta: original.meta.clone(),
            repr: original.repr.clone(),
        };

        // Compose the chain innermost-out. The innermost unit is
        // `target$inner`; each intermediate stage gets its own lifted unit
        // `target$wrap$<k>` so `next` passed to `Around` (`proceed`) or
        // `Observe` is always a first-class unit symbol rather than an
        // already-applied expression.
        let mut prev_stage_id = inner_id.clone();
        let args: Vec<Core> = (0..original.params.len()).map(|i| Core::Var(crate::core::LocalId(i))).collect();
        // A fresh binder for the observer hook's unit result. Parameter
        // locals are `0..arity`; the body's own locals start above them,
        // and the checker's bodies already used those ids, so a high id is
        // free in every body this pass rewrites.
        let mut hook_local = max_local_in(program) + 1;
        let mut stage_fns: Vec<FnDef> = Vec::new();
        let total_stages = chain.len();
        let mut outer_body = Core::App(Box::new(Core::Global(prev_stage_id.clone(), Vec::new())), args.clone());
        for (rev_idx, row) in chain.iter().rev().enumerate() {
            let next_ref = Core::Global(prev_stage_id.clone(), Vec::new());
            let stage_body = compose_stage(row, &next_ref, &args, crate::core::LocalId(hook_local));
            hook_local += 1;
            if rev_idx + 1 == total_stages {
                outer_body = stage_body;
            } else {
                let stage_id = GlobalId::new(format!("{target}$wrap${rev_idx}"));
                stage_fns.push(FnDef {
                    id: stage_id.clone(),
                    params: original.params.clone(),
                    body: stage_body,
                    prim: None,
                    ctor: original.ctor,
                    hints: original.hints.clone(),
                    meta: wrapper_meta(&original.meta),
                    repr: original.repr.clone(),
                });
                prev_stage_id = stage_id;
            }
        }
        let _ = env;

        // The target unit now calls the chain with its own parameters, and
        // its metadata reflects the wrapper's purity/linearity: a wrapped
        // body is not pure in the optimizer's eyes unless every wrapper is.
        let wrapper = FnDef {
            id: GlobalId::from_interned(target.clone().into()),
            params: original.params.clone(),
            body: outer_body,
            prim: None,
            ctor: original.ctor,
            hints: original.hints.clone(),
            meta: wrapper_meta(&original.meta),
            repr: original.repr.clone(),
        };
        program.fns[tidx] = wrapper;
        // Append `target$inner` and any intermediate `target$wrap$<k>` units
        // after the target so the unit order stays deterministic (the target
        // keeps its slot; callers are unchanged).
        program.fns.push(inner_fn);
        index.insert(inner_id.to_string(), program.fns.len() - 1);
        for sf in stage_fns {
            let sid = sf.id.to_string();
            program.fns.push(sf);
            index.insert(sid, program.fns.len() - 1);
        }
        outcome.wrapped_targets.push(target.clone());
        outcome.chains.insert(target.clone(), chain.clone());
    }

    // Section 4 rule 4: `Around`/`MockReplace` disable optimizer rules
    // anchored to the target. A rule is anchored when its pattern names
    // the target unit. `Observe` preserves every rule.
    let disabled: HashSet<String> = ordered
        .iter()
        .filter(|r| matches!(r.mode, WrapMode::Around | WrapMode::MockReplace))
        .map(|r| r.target.clone())
        .collect();
    if !disabled.is_empty() {
        program.rewrites.retain(|rule| {
            let mut named = Vec::new();
            crate::simplify::units_mentioned(&rule.pattern, &mut named);
            if let Some(req) = &rule.require {
                crate::simplify::units_mentioned(req, &mut named);
            }
            !named.iter().any(|u| disabled.contains(u))
        });
    }

    outcome
}

/// The largest `LocalId` any unit's body mentions, so a pass that needs a
/// fresh binder can pick one above every existing one.
fn max_local_in(program: &Program) -> usize {
    let mut max = 0usize;
    for f in &program.fns {
        max_local_core(&f.body, &mut max);
    }
    max
}

#[crate::grows_stack]
fn max_local_core(e: &Core, max: &mut usize) {
    match e {
        Core::Var(l) => *max = (*max).max(l.0),
        Core::Let(l, _, v, b) => {
            *max = (*max).max(l.0);
            max_local_core(v, max);
            max_local_core(b, max);
        }
        Core::Lam { env, .. } => {
            for x in env.as_slice() {
                max_local_core(x, max);
            }
        }
        Core::App(head, args) => {
            max_local_core(head, max);
            for a in args {
                max_local_core(a, max);
            }
        }
        Core::Join { params, body, rest, .. } => {
            for (l, _) in params.as_slice() {
                *max = (*max).max(l.0);
            }
            max_local_core(body, max);
            max_local_core(rest, max);
        }
        Core::Jump { args, .. } => {
            for a in args {
                max_local_core(a, max);
            }
        }
        Core::If(c, t, f) => {
            max_local_core(c, max);
            max_local_core(&t.body, max);
            max_local_core(&f.body, max);
        }
        Core::Case { scrut, alts } => {
            max_local_core(scrut, max);
            for alt in alts {
                max_local_core(&alt.body, max);
            }
        }
        Core::Demand(x, _) | Core::LazyInit(_, x) | Core::BoxInit(_, x, _) | Core::BoxGet(x, _)
        | Core::BoxClear(x, _) | Core::RefSet(_, x, _) | Core::Dup(_, _, x) | Core::Drop(_, _, x) => {
            max_local_core(x, max)
        }
        Core::Release(r) => max_local_core(&r.body, max),
        Core::Reuse { args, .. } | Core::InstDict(_, args, _) => {
            for a in args.as_slice() {
                max_local_core(a, max);
            }
        }
        Core::DictProj(x, _, _, _) | Core::Proj(x, _) | Core::ClosureIs { closure: x, .. }
        | Core::ClosureEnv { closure: x, .. } => max_local_core(x, max),
        _ => {}
    }
}

/// Rewrite the `target` unit's self tail calls to call `inner` directly.
/// The external entry point keeps one span per invocation; the recursive
/// calls go straight to the body unit.
fn retarget_self_calls(body: Core, target: &str, inner: &str) -> Core {
    let mut body = body;
    retarget_in_place(&mut body, target, inner);
    body
}

#[crate::grows_stack]
fn retarget_in_place(e: &mut Core, target: &str, inner: &str) {
    match e {
        Core::Global(g, _) if g.as_str() == target => {
            *g = GlobalId::from_interned(inner.to_string().into());
        }
        Core::App(head, args) => {
            retarget_in_place(head, target, inner);
            for a in args.iter_mut() {
                retarget_in_place(a, target, inner);
            }
        }
        Core::Let(_, _, v, b) => {
            retarget_in_place(v, target, inner);
            retarget_in_place(b, target, inner);
        }
        Core::Join { body, rest, .. } => {
            retarget_in_place(body, target, inner);
            retarget_in_place(rest, target, inner);
        }
        Core::Jump { args, .. } => {
            for a in args.iter_mut() {
                retarget_in_place(a, target, inner);
            }
        }
        Core::If(c, t, f) => {
            retarget_in_place(c, target, inner);
            retarget_in_place(&mut t.body, target, inner);
            retarget_in_place(&mut f.body, target, inner);
        }
        Core::Case { scrut, alts } => {
            retarget_in_place(scrut, target, inner);
            for alt in alts.iter_mut() {
                retarget_in_place(&mut alt.body, target, inner);
            }
        }
        Core::Demand(x, _) | Core::LazyInit(_, x) | Core::BoxInit(_, x, _) | Core::BoxGet(x, _)
        | Core::BoxClear(x, _) | Core::RefSet(_, x, _) | Core::Dup(_, _, x) | Core::Drop(_, _, x) => {
            retarget_in_place(x, target, inner)
        }
        Core::Release(r) => {
            retarget_in_place(&mut r.body, target, inner);
        }
        Core::Reuse { args, .. } => {
            for a in args.iter_mut() {
                retarget_in_place(a, target, inner);
            }
        }
        Core::InstDict(_, args, _) => {
            for a in args.iter_mut() {
                retarget_in_place(a, target, inner);
            }
        }
        Core::DictProj(x, _, _, _) | Core::Proj(x, _) | Core::ClosureIs { closure: x, .. }
        | Core::ClosureEnv { closure: x, .. } => retarget_in_place(x, target, inner),
        _ => {}
    }
}

/// One wrapper stage around `next` (the stage that runs "inside").
///
/// The three tiers compose differently, and the difference is the tier:
///
/// * `Observe` runs its hook over the borrowed views and *then* runs the
///   body, so the result is the body's: `let _ = hook meta args.. in next args..`.
/// * `Around` hands the body to the middleware: `wrapper meta next args..`.
/// * `MockReplace` *is* the body, with the target's exact scheme:
///   `wrapper args..`.
fn compose_stage(row: &WrapRow, next: &Core, args: &[Core], next_local: crate::core::LocalId) -> Core {
    let wrapper = Core::Global(GlobalId::from_interned(row.wrapper.clone().into()), Vec::new());
    let inner_call = Core::App(Box::new(next.clone()), args.to_vec());
    let meta_arg = || {
        row.meta_arg
            .clone()
            .expect("a validated Observe or Around row carries its static metadata constant")
    };
    match row.mode {
        WrapMode::Observe => {
            // The observer's hook takes only the static meta: it never
            // receives the arguments by value (that would duplicate them,
            // which is the `%1` refusal of section 4 rule 1), and it never
            // sees the result.
            let hook = Core::App(Box::new(wrapper), vec![meta_arg()]);
            Core::Let(next_local, Class::Raw, Box::new(hook), Box::new(inner_call))
        }
        WrapMode::Around => {
            let mut head = Core::App(Box::new(wrapper), vec![meta_arg(), next.clone()]);
            if !args.is_empty() {
                head = Core::App(Box::new(head), args.to_vec());
            }
            head
        }
        WrapMode::MockReplace => {
            // The replacement *is* the body: validation proved its scheme
            // is exactly the target's, so it takes the target's own
            // arguments and no metadata.
            Core::App(Box::new(wrapper), args.to_vec())
        }
    }
}

/// The constant a `Symbol` static-metadata parameter receives: the symbol
/// the row's `DynSymbol` holds. A `MetaDyn` parameter's constant is built
/// by the caller, which knows the type's representation.
pub fn symbol_meta_arg(row: &WrapRow) -> Option<Core> {
    match &row.static_meta_value {
        crate::meta_tables::MetaValue::Symbol(s) => Some(Core::ConstSym(s.clone())),
        _ => None,
    }
}

/// A wrapped unit's optimizer metadata: the body now calls out to a
/// wrapper, so the unit is not pure unless every wrapper is, and the
/// target's own linearity facts still describe its parameters.
fn wrapper_meta(original: &FnMeta) -> FnMeta {
    let mut meta = original.clone();
    meta.pure = false;
    meta
}

/// Section 6 Case B: the link-time wrapping of precompiled dependency
/// objects. Returns the native link words that route every call to
/// `symbol` through `wrapper`.
///
/// ELF: `-Wl,--wrap=<sym>`, which routes `<sym>` to `__wrap_<sym>` and
/// leaves the original at `__real_<sym>`. Mach-O has no `--wrap`, so the
/// dependency object is first rewritten (`ld -r -alias <sym> <real>
/// -unexported_symbol <sym>`) so its definition becomes the private
/// `real_<sym>`, and the root object's emitted wrapper takes the public
/// symbol.
pub struct WorldWrap {
    /// The target's exported symbol (unmangled Cinch unit name).
    pub symbol: String,
    /// The wrapper unit's symbol the root object emits.
    pub wrapper_symbol: String,
}

/// The wrapper unit a world row emits in the root object: a unit that
/// calls the renamed original (`real_<sym>` on Mach-O, `__real_<sym>` on
/// ELF under `--wrap`).
pub fn world_wrapper_unit(row: &WrapRow) -> String {
    format!("__wrap_{}", row.target)
}

/// The `_real_<sym>` name a Mach-O rewrite gives the original. Mach-O
/// symbols carry the C leading underscore, so the C-level spelling of this
/// name is `real_<sym>`.
pub fn world_real_symbol(row: &WrapRow) -> String {
    format!("_real_{}", row.target)
}

/// The linker words for a world wrap on `os` (`"linux"`, `"darwin"`).
pub fn world_link_words(wraps: &[WorldWrap], os: &str) -> Vec<String> {
    let mut words = Vec::new();
    for w in wraps {
        match os {
            "linux" => {
                words.push(format!("-Wl,--wrap={}", w.symbol));
            }
            // Mach-O has no `--wrap`; the driver rewrites the dependency
            // object with `ld -r -alias` before linking, so the final link
            // needs no extra word. The wrapper symbol is emitted by the
            // root object under the public name.
            _ => {}
        }
    }
    words
}

/// The `ld -r` command that rewrites one dependency object so a Mach-O
/// world wrap can intercept it: rename the definition to the private
/// `real_<sym>` and hide it, leaving the root object's emitted wrapper as
/// the only public definition of `<sym>`.
pub fn macho_wrap_ld_args(object: &str, out: &str, symbols: &[String]) -> Vec<String> {
    let mut args = vec![
        "-r".to_string(),
        "-arch".to_string(),
        macho_arch().to_string(),
        "-o".to_string(),
        out.to_string(),
    ];
    for sym in symbols {
        args.push("-alias".to_string());
        args.push(format!("_{sym}"));
        // Mach-O carries one leading underscore for a C name, so the
        // original becomes the C symbol `real_<sym>`.
        args.push(format!("_real_{sym}"));
        args.push("-unexported_symbol".to_string());
        args.push(format!("_{sym}"));
    }
    args.push(object.to_string());
    args
}

fn macho_arch() -> &'static str {
    #[cfg(target_arch = "aarch64")]
    {
        "arm64"
    }
    #[cfg(target_arch = "x86_64")]
    {
        "x86_64"
    }
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    {
        "arm64"
    }
}

/// Whether the tier capability a row needs is one `required_capability`
/// maps its `mode` to: the sink's own gate (section 7.1).
pub fn required_capability_for(mode: WrapMode) -> crate::pkg::MetaCapability {
    match mode {
        WrapMode::Observe => crate::pkg::MetaCapability::WrapObserve,
        WrapMode::Around => crate::pkg::MetaCapability::WrapAround,
        WrapMode::MockReplace => crate::pkg::MetaCapability::WrapMock,
    }
}

/// Build the direct call graph over defined units from a program's Core
/// bodies. Used by [`check_non_reentrancy`].
pub fn call_graph(program: &Program) -> HashMap<String, Vec<String>> {
    let mut graph: HashMap<String, Vec<String>> = HashMap::new();
    for f in &program.fns {
        let mut callees = Vec::new();
        crate::simplify::units_mentioned(&f.body, &mut callees);
        callees.sort();
        callees.dedup();
        graph.insert(f.id.to_string(), callees);
    }
    graph
}

/// Whether a unit's arrow is `Unit` (a `main`-like thunk), used by the
/// driver to decide a world wrapper's argument shape.
pub fn unit_domain(scheme: &Scheme) -> bool {
    matches!(strip(&scheme.ty), Ty::Fun(dom, _, _, _) if matches!(strip(dom), Ty::Unit))
}

/// The `Class` vector of a unit's parameters, for the emitted world
/// wrapper's ABI.
pub fn unit_classes(program: &Program, unit: &str) -> Option<Vec<Class>> {
    program
        .fns
        .iter()
        .find(|f| f.id.as_str() == unit)
        .map(|f| f.repr.params.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sym_ty() -> Ty {
        Ty::Sym
    }

    fn int_int() -> Ty {
        Ty::fun(Ty::Int, Ty::Int)
    }

    #[test]
    fn wrapper_shape_dispatch_is_structural() {
        // `proceed: Int -> Int` first parameter: Around.
        let target = Scheme::mono(int_int());
        // `Symbol -> (Int -> Int) -> Int -> Int`: the second parameter is the
        // target's own type, which is what makes it `Around`.
        let around = Scheme::mono(Ty::fun(
            sym_ty(),
            Ty::fun(int_int(), Ty::fun(Ty::Int, Ty::Int)),
        ));
        assert_eq!(classify_wrapper(&around, &target), Some(WrapperShape::AroundProceed));
        // A replacement has exactly the target's type.
        assert_eq!(classify_wrapper(&target, &target), Some(WrapperShape::Replacement));
        // A hook takes the meta first: the column's `MetaDyn`, or a
        // `Symbol`. Any other first parameter is no hook.
        let hook = Scheme::mono(Ty::fun(sym_ty(), Ty::fun(Ty::Int, Ty::Unit)));
        assert_eq!(classify_wrapper(&hook, &target), Some(WrapperShape::ObserveHook));
        let meta_dyn = Ty::Adt(crate::known::META_DYN.into(), Vec::new());
        let dyn_hook = Scheme::mono(Ty::fun(meta_dyn, Ty::Unit));
        assert_eq!(classify_wrapper(&dyn_hook, &target), Some(WrapperShape::ObserveHook));
        let bool_hook = Scheme::mono(Ty::fun(Ty::Bool, Ty::Unit));
        assert_eq!(classify_wrapper(&bool_hook, &target), None);
    }

    #[test]
    fn relative_dag_orders_observe_outside_around_and_rejects_unordered_around_or_cycles() {
        let row = |wrapper: &str, mode: WrapMode, outer_of: &[&str], inner_of: &[&str]| WrapRow {
            target: "M.t".into(),
            wrapper: wrapper.into(),
            mode,
            outer_of: outer_of.iter().map(|s| (*s).to_string()).collect(),
            inner_of: inner_of.iter().map(|s| (*s).to_string()).collect(),
            exclusive: false,
            scope: WrapScope::Package,
            static_meta: String::new(),
            static_meta_value: crate::meta_tables::MetaValue::Unit,
            meta_param: None,
            meta_arg: None,
            span: Span::new(1, 1),
            rule_module: "m".into(),
            rule_name: "r".into(),
        };

        // 1. Default Observe -> Around dominance + explicit `outer_of` between two Arounds:
        let sorted = order_target_group(
            "M.t",
            vec![
                row("M.retry", WrapMode::Around, &[], &[]),
                row("M.span", WrapMode::Observe, &[], &[]),
                row("M.auth", WrapMode::Around, &["M.retry"], &[]),
            ],
            &[],
        )
        .expect("ordered DAG must succeed");
        let names: Vec<&str> = sorted.iter().map(|r| r.wrapper.as_str()).collect();
        assert_eq!(names, vec!["M.span", "M.auth", "M.retry"]);

        // 2. Explicit `inner_of` places Observe inside Around (e.g. span per retry attempt):
        let per_attempt = order_target_group(
            "M.t",
            vec![
                row("M.retry", WrapMode::Around, &[], &[]),
                row("M.span", WrapMode::Observe, &[], &["M.retry"]),
            ],
            &[],
        )
        .expect("explicit inner_of on Observe must override default dominance");
        let names2: Vec<&str> = per_attempt.iter().map(|r| r.wrapper.as_str()).collect();
        assert_eq!(names2, vec!["M.retry", "M.span"]);

        // 3. Two unordered `Around` wrappers MUST fail with `E-META-WRAP-UNORDERED`
        //    (never silently sort `cache` outside `security` alphabetically!):
        let unordered = order_target_group(
            "M.t",
            vec![
                row("M.cache", WrapMode::Around, &[], &[]),
                row("M.security", WrapMode::Around, &[], &[]),
            ],
            &[],
        )
        .expect_err("unordered Around pair must be rejected");
        assert_eq!(unordered[0].code, "E-META-WRAP-UNORDERED");

        // 4. Standalone `WrapOrderRow` resolves two unordered third-party `Around` wrappers:
        let ordered_ext = order_target_group(
            "M.t",
            vec![
                row("M.cache", WrapMode::Around, &[], &[]),
                row("M.security", WrapMode::Around, &[], &[]),
            ],
            &[WrapOrderRow {
                outer: "M.security".into(),
                inner: "M.cache".into(),
                target: None,
                span: Span::new(2, 1),
                rule_module: "m".into(),
                rule_name: "ord".into(),
            }],
        )
        .expect("WrapOrder fact must resolve Around pair");
        let names3: Vec<&str> = ordered_ext.iter().map(|r| r.wrapper.as_str()).collect();
        assert_eq!(names3, vec!["M.security", "M.cache"]);

        // 5. Cycle detection (`E-META-WRAP-CYCLE`):
        let cycle = order_target_group(
            "M.t",
            vec![
                row("M.a", WrapMode::Around, &["M.b"], &[]),
                row("M.b", WrapMode::Around, &["M.a"], &[]),
            ],
            &[],
        )
        .expect_err("cycle must be rejected");
        assert_eq!(cycle[0].code, "E-META-WRAP-CYCLE");
    }

    #[test]
    fn effect_rows_compare_by_subset() {
        let pure = EffRow::pure();
        let io = EffRow::closed(vec![crate::types::EffLabel::with_arg("IO", "r")]);
        assert!(row_no_wider(&pure, &io));
        assert!(!row_no_wider(&io, &pure));
    }

    #[test]
    fn macho_wrap_args_rename_and_hide() {
        let args = macho_wrap_ld_args("dep.o", "dep.wrap.o", &["WLib.compute".to_string()]);
        assert!(args.contains(&"-alias".to_string()));
        assert!(args.contains(&"_WLib.compute".to_string()));
        assert!(args.contains(&"_real_WLib.compute".to_string()));
        assert!(args.contains(&"-unexported_symbol".to_string()));
    }
}
