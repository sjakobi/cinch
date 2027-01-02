//! Reference counting insertion over `Core` (design/reclamation.md
//! section 4; Perceus, Reinking et al., PLDI 2021). The pass runs on the
//! residual program after the specialization collector (every class is
//! concrete) and before code generation, at every driver site the
//! collector runs.
//!
//! # Ownership (slice S6a)
//!
//! Every word of class `Obj` or `TObj` is a counted reference; `Raw`
//! words (and the open `Param` classes of generic bodies no copy reached)
//! are never counted. Every counted binder is OWNED: function and closure
//! parameters, `let` binders, and the pattern binders a `case`
//! alternative dups. Borrow inference is S6b.
//!
//! Each owned binder is consumed exactly once on every path: by an owned
//! use (an argument, a constructor field, a closure environment slot, a
//! dictionary argument, a quotation hole, a stored value, a returned
//! value, the closure of a dynamic application) or by a `Drop`. A use
//! that is not the binder's last on its path is preceded by a `Dup`. A
//! binder dead on a path is dropped at the start of that path: right
//! after its `let`, at the entry of each branch and alternative that does
//! not use it, and so always before a tail call, which is why no count
//! operation ever follows a `musttail` call.
//!
//! Borrowed positions read a binder without consuming it: a `case`
//! scrutinee, the container of a projection (`Proj`, `DictProj`,
//! `Demand`, `BoxGet`), and the cell a `BoxInit`, `LazyInit` or `RefSet`
//! writes. When such a read is the binder's last use, the binder is
//! dropped right after it. A projection's result is an owned reference:
//! code generation dups the loaded word by the node's class before the
//! container can be released.
//!
//! A `case` alternative's constructor fields are borrowed from the
//! scrutinee: the fields the body uses are dupped at entry, and the
//! scrutinee is then dropped if the body does not use it (Perceus's basic
//! rule; drop specialization is S6b). A variable alternative's binder is
//! the scrutinee word itself: it takes over the scrutinee's reference when
//! the body does not use the scrutinee, and dups it otherwise.
//!
//! `RefSet` replaces a binder's value: the old value dies during the
//! stored expression (its last use there consumes it, or it is dropped
//! before), and the binder owns the new one.
//!
//! A quotation body is a closed body of its own, transformed with no
//! owned parameters (its holes produce owned values); the runtime
//! evaluator (`runtime/src/eval.rs`) runs the count operations placed
//! there with the node conventions code generation uses.
//!
//! # Verification
//!
//! [`verify`] re-derives the ownership of a transformed body and refuses any
//! path on which an owned binder is not consumed exactly once: a
//! compiler-bug trap at compile time (design/no-faults.md). It runs in every
//! build, release included, because the bootstrap's own seed is a release
//! binary and a check that only exists in a configuration nobody ships is a
//! check that does not run. [`verify_program`] applies it to a whole
//! program, and every pass after counting that moves or rewrites a body
//! calls it on what it produced: a body can be balanced where the counting
//! pass left it and unbalanced after a later move, which is exactly how
//! `crate::coalesce` dupped a dead field for months.

use crate::core::{symbol_in_modules, CAlt, CBranch, CPat, Core, FnDef, GlobalId, LocalId, Program};
use crate::repr::Class;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

type Set = BTreeSet<usize>;

/// Whether a word of class `c` is counted.
fn counted(c: Class) -> bool {
    matches!(c, Class::Obj | Class::TObj)
}

/// A parameter's class with any open parameter resolved to `Raw` (never
/// counted, which can only leak): the convention of code generation's
/// closure shapes.
fn concrete(c: Class) -> Class {
    if c.is_param() {
        Class::Raw
    } else {
        c
    }
}

/// Insert the count operations into every unit with a `Core` body, when
/// the profile reclaims ([`crate::core::TargetProfile::reclaim`]), with
/// every parameter owned. This is the form for an artifact whose units
/// other artifacts call (library objects, package objects, incremental
/// unit objects): owned parameters are the convention every separately
/// compiled caller assumes.
/// Repeated subterms move into shared units first
/// ([`crate::core::share_repeated_subterms`]): that needs the final
/// specialized program and must precede counting, which balances each
/// unit separately.
#[crate::grows_stack]
pub fn insert(program: Program, profile: &crate::core::TargetProfile) -> crate::Result<Program> {
    insert_with(program, profile, None)
}

/// What an open program knows about the units other artifacts define or
/// call: the artifact's own units (the rest are defined elsewhere and only
/// called here), and the borrowed parameters the objects it links
/// published for theirs (`Program::lent_entries`, the object ABI's `lent`
/// rows).
pub struct Boundary<'a> {
    /// The modules this artifact defines; empty: every module.
    pub modules: &'a [String],
    /// Published modes of units another object defines, by unit, with the
    /// width of the worker that takes them (`crate::core::LentEntry`).
    pub imported: &'a std::collections::BTreeMap<String, (Vec<bool>, usize)>,
    /// Whether every caller of every unit is in this program (an
    /// executable emitted whole): then a unit's own symbol may take the
    /// lent convention, since nothing else calls it.
    pub closed: bool,
}

/// [`insert`] for an open program (a library or package object, or a
/// program linking package objects) with borrow inference across the
/// boundary. Its own units are inferred as a closed program's are, since
/// every direct call the inference reads is in this artifact; what keeps
/// that sound against the callers it cannot see is that a unit given a
/// lent parameter keeps its public symbol owned (code generation runs the
/// body in a worker and makes the symbol a wrapper that drops the lent
/// arguments, `Program::lent_entries`). A unit another object defines is
/// called with the modes that object published, which are fixed: no call
/// here may withdraw them, so a call that would have (an owned local in
/// tail position) keeps the reference and releases it after the call.
pub fn insert_open(
    program: Program,
    profile: &crate::core::TargetProfile,
    boundary: &Boundary<'_>,
) -> crate::Result<Program> {
    insert_with(program, profile, Some(boundary))
}

/// [`insert`] for a closed program, one whose every caller of every unit
/// is in `program` (an executable emitted whole): parameters that are only
/// read are inferred borrowed ([`borrow_modes`]), so neither the caller's
/// dup nor the callee's drop is emitted for them.
pub fn insert_closed(program: Program, profile: &crate::core::TargetProfile) -> crate::Result<Program> {
    let none = std::collections::BTreeMap::new();
    insert_with(program, profile, Some(&Boundary { modules: &[], imported: &none, closed: true }))
}

/// `boundary` is `None` for the all-owned convention ([`insert`]); a
/// closed program is the boundary that defines everything and imports
/// nothing.
#[crate::grows_stack]
fn insert_with(
    program: Program,
    profile: &crate::core::TargetProfile,
    boundary: Option<&Boundary<'_>>,
) -> crate::Result<Program> {
    insert_with_projection_impl(program, profile, boundary, None)
}

/// Count the real program while retaining its opt-in production source edges.
pub fn insert_with_projection(program: Program, profile: &crate::core::TargetProfile,
    projection: &mut crate::production_provenance::ProductionSourceProjection) -> crate::Result<Program> {
    insert_with_projection_impl(program, profile, None, Some(projection))
}

pub fn insert_open_with_projection(program: Program, profile: &crate::core::TargetProfile,
    boundary: &Boundary<'_>, projection: &mut crate::production_provenance::ProductionSourceProjection) -> crate::Result<Program> {
    insert_with_projection_impl(program, profile, Some(boundary), Some(projection))
}

pub fn insert_closed_with_projection(program: Program, profile: &crate::core::TargetProfile,
    projection: &mut crate::production_provenance::ProductionSourceProjection) -> crate::Result<Program> {
    let none = std::collections::BTreeMap::new();
    insert_with_projection_impl(program, profile,
        Some(&Boundary { modules: &[], imported: &none, closed: true }), Some(projection))
}

#[crate::grows_stack]
fn insert_with_projection_impl(
    mut program: Program,
    profile: &crate::core::TargetProfile,
    boundary: Option<&Boundary<'_>>,
    mut projection: Option<&mut crate::production_provenance::ProductionSourceProjection>,
) -> crate::Result<Program> {
    crate::applications::insert_boundaries(&mut program);
    crate::core::share_repeated_subterms_with_projection(&mut program, projection.as_deref_mut());
    // The wide edges first, reclaiming or not: a wide value in a word
    // position is a box, and its unbox binds an owned `Obj` word that the
    // counts below then account for (design/wide-scalars.md section 3).
    crate::wide::insert_edges(&mut program);
    if !profile.reclaim {
        if let Some(projection) = projection.as_deref_mut() { projection.retain_program(&program); }
        return Ok(program);
    }
    close_join_captures(&mut program, projection.as_deref_mut());
    name_call_arguments(&mut program);
    let ctors = Ctors::of(&program);
    let shipped: HashSet<&str> = boundary.into_iter().flat_map(|b| b.modules).map(String::as_str).collect();
    let private_modules: HashSet<&str> = program.private_modules.iter().map(String::as_str).collect();
    let ships = |unit: &str| shipped.is_empty() || symbol_in_modules(unit, &shipped);
    // Defined here: shipped, or a private copy (`Program::private_modules`).
    let private = |unit: &str| symbol_in_modules(unit, &private_modules);
    let (mut modes, prims) = match boundary {
        Some(b) => borrow_modes(&program, &ctors, b, |unit| ships(unit) || private(unit)),
        None => Default::default(),
    };
    // An open program runs a lending unit's body in a word-typed worker
    // behind its owned symbol (`crate::core::LentEntry`), which a wide
    // position cannot cross; a wide unit there keeps every parameter owned.
    // A tail-call group shares one worker signature, so a wide member keeps
    // the whole group owned.
    if boundary.is_some_and(|b| !b.closed) {
        let mut wide: std::collections::HashSet<&str> = program
            .fns
            .iter()
            .filter(|f| {
                f.repr.result.is_some_and(|c| c == crate::repr::Class::Wide || c.is_val())
                    || f.repr.params.iter().any(|c| *c == crate::repr::Class::Wide || c.is_val())
            })
            .map(|f| f.id.as_str())
            .collect();
        wide.extend(
            program
                .imported_units
                .iter()
                .filter(|(_, u)| {
                    u.result.is_some_and(|c| c == crate::repr::Class::Wide || c.is_val())
                        || u.params.iter().any(|c| *c == crate::repr::Class::Wide || c.is_val())
                })
                .map(|(name, _)| name.as_str()),
        );
        if !wide.is_empty() {
            let wide_groups: std::collections::HashSet<String> = crate::core::tail_groups(&program)
                .into_iter()
                .filter(|(group, _)| group.members.iter().any(|m| wide.contains(m.as_str())))
                .flat_map(|(group, _)| group.members)
                .collect();
            modes.retain(|k, _| {
                prims.contains(k.as_str()) || !(wide.contains(k.as_str()) || wide_groups.contains(k.as_str()))
            });
        }
    }
    program.lent = modes.iter().filter(|(k, _)| prims.contains(*k)).map(|(k, m)| (k.clone(), m.clone())).collect();
    // The whole mode map reaches the stack allocation pass, which reads a
    // lent reference as one the callee cannot store or return
    // (`crate::stack::Options`).
    program.borrowed = modes.iter().map(|(k, m)| (k.clone(), m.clone())).collect();
    // An open program's units that lend a parameter keep an owned public
    // symbol for the callers this artifact cannot see; the lent body runs
    // in a worker (`crate::core::LentEntry`). The units another object
    // defines are reached at the worker that object published.
    program.lent_entries.clear();
    if let Some(b) = boundary.filter(|b| !b.closed) {
        // A private copy is called only from this artifact (and through its
        // own apply stub), so it takes the lent convention at its symbol,
        // as a closed program's units do.
        for (unit, _) in modes.iter().filter(|(k, _)| !prims.contains(*k) && !private(k)) {
            let entry = match b.imported.get(unit) {
                Some((_, width)) if !ships(unit) => crate::core::LentEntry::Imported { width: *width },
                _ => crate::core::LentEntry::Local,
            };
            program.lent_entries.insert(unit.clone(), entry);
        }
    }
    let mut results: HashMap<String, Class> = program
        .imported_units
        .iter()
        .filter_map(|(k, u)| u.result.map(|c| (k.clone(), concrete(c))))
        .collect();
    for f in &program.fns {
        if let Some(c) = f.repr.result {
            results.insert(f.id.to_string(), concrete(c));
        }
    }
    #[cfg(not(target_os = "wasi"))]
    {
        use rayon::prelude::*;
        let trace = verifying() && std::env::var_os("CINCH_RC_TRACE").is_some();
        program.fns.par_iter_mut().try_for_each(|f| -> crate::Result<()> {
            if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body {
                return Ok(());
            }
            let borrowed = borrowed_params(&modes, f);
            let body = transform(f, &modes, &borrowed, &ctors, &results);
            if trace {
                verify(f, &body, &modes, &borrowed).map_err(|m| {
                    eprintln!("cinch-rc: {}\n  input: {:?}\n  output: {:?}", f.id, f.body, body);
                    crate::Error::plain(format!("compiler bug: ownership verifier rejected {}: {m}", f.id))
                })?;
            }
            f.body = body;
            Ok(())
        })?;
    }
    #[cfg(target_os = "wasi")]
    for f in &mut program.fns {
        if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body {
            continue;
        }
        let borrowed = borrowed_params(&modes, f);
        let body = transform(f, &modes, &borrowed, &ctors, &results);
        if verifying() && std::env::var_os("CINCH_RC_TRACE").is_some() {
            verify(f, &body, &modes, &borrowed).map_err(|m| {
                if std::env::var_os("CINCH_RC_TRACE").is_some() {
                    eprintln!("cinch-rc: {}\n  input: {:?}\n  output: {:?}", f.id, f.body, body);
                }
                crate::Error::plain(format!("compiler bug: ownership verifier rejected {}: {m}", f.id))
            })?;
        }
        f.body = body;
    }
    if verifying() {
        verify_program(&program)?;
    }
    let closed = boundary.is_some_and(|b| b.closed);
    prove_uniqueness(&mut program, closed);
    if let Some(projection) = projection.as_deref_mut() { projection.retain_program(&program); }
    Ok(program)
}

/// Whether [`verify`] runs. On in every build, release included: the
/// bootstrap's seed is a release binary, so a check gated on
/// `debug_assertions` never ran on the artifact that ships.
/// `CINCH_RC_VERIFY=0` turns it off, for a measurement that needs the pass
/// out of the profile.
pub(crate) fn verifying() -> bool {
    static ON: std::sync::LazyLock<bool> =
        std::sync::LazyLock::new(|| std::env::var_os("CINCH_RC_VERIFY").is_none_or(|v| v != "0"));
    *ON
}

/// Re-derive the ownership of every unit of `program` with [`verify`], the
/// modes it was counted with, and the parameters each unit only lends. A
/// pass that runs after counting and moves or rewrites a body calls this on
/// what it produced: the certificate has to cover the program code
/// generation reads, not the one the counting pass handed over.
#[crate::grows_stack]
pub fn verify_program(program: &Program) -> crate::Result<()> {
    let modes: Modes = program.borrowed.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    let globals: HashMap<&str, &FnDef> = program.fns.iter().map(|f| (f.id.as_str(), f)).collect();
    #[cfg(not(target_os = "wasi"))]
    {
        use rayon::prelude::*;
        program.fns.par_iter().try_for_each(|f| -> crate::Result<()> {
            if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body {
                return Ok(());
            }
            let borrowed = borrowed_params(&modes, f);
            verify_body(&param_classes(f), &f.body, &modes, &borrowed, Some(&globals), Some(&program.imported_units))
                .map_err(|m| crate::Error::plain(format!("compiler bug: ownership verifier rejected {}: {m}", f.id)))
        })?;
    }
    #[cfg(target_os = "wasi")]
    for f in &program.fns {
        if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body {
            continue;
        }
        let borrowed = borrowed_params(&modes, f);
        verify_body(
            &param_classes(f),
            &f.body,
            &modes,
            &borrowed,
            Some(&globals),
            Some(&program.imported_units),
        )
        .map_err(|m| crate::Error::plain(format!("compiler bug: ownership verifier rejected {}: {m}", f.id)))?;
    }
    Ok(())
}

/// Borrowed parameter modes by unit name (`true` borrowed), for the units
/// that have at least one borrowed parameter.
type Modes = HashMap<String, Vec<bool>>;

/// Optional refusal witnesses. Recording is off in ordinary builds; when
/// requested, each counted formal has one stable reason or a lent decision.
#[derive(Default)]
struct BorrowReport {
    reasons: Option<HashMap<(String, usize), &'static str>>,
    owned_details: Option<HashMap<(String, usize), &'static str>>,
    work: BorrowWork,
    work_enabled: bool,
}

/// Work counters are populated only with CINCH_BORROW_REPORT enabled.
#[derive(Default, serde::Serialize)]
struct BorrowWork {
    unit_visits: usize,
    reuse_requests: usize,
    reuse_scans: usize,
    reuse_skipped_owned: usize,
    reuse_nodes: usize,
    allocation_nodes: usize,
    cache_entries: usize,
    cached_ids: usize,
    cache_slot_bytes: usize,
}

impl BorrowReport {
    fn record_owned(&mut self, unit: &str, param: usize, detail: &'static str) {
        self.record(unit, param, "owned-use");
        if let Some(details) = &mut self.owned_details {
            details.entry((unit.to_string(), param)).or_insert(detail);
        }
    }
    #[crate::grows_stack]
    fn reuse_scrutinees(&mut self, body: &Core, ctors: &Ctors) -> Set {
        let mut out = Set::new();
        if self.work_enabled {
            self.work.reuse_scans += 1;
            reuse_scrutinees::<true>(body, ctors, &mut out, &mut self.work);
        } else {
            reuse_scrutinees::<false>(body, ctors, &mut out, &mut self.work);
        }
        out
    }

    fn record(&mut self, unit: &str, param: usize, reason: &'static str) {
        if let Some(reasons) = &mut self.reasons {
            reasons.entry((unit.to_string(), param)).or_insert(reason);
        }
    }

    fn emit(
        &self,
        program: &Program,
        modes: &Modes,
        excluded: &HashSet<String>,
        closed: bool,
        defines: impl Fn(&str) -> bool,
    ) {
        let Some(reasons) = &self.reasons else {
            self.emit_work();
            return;
        };
        eprintln!("cinch-borrow: {{\"event\":\"begin\"}}");
        for f in &program.fns {
            if f.ctor.is_some() || f.meta.prim_body || f.prim.is_some() {
                continue;
            }
            for (i, class) in param_classes(f).into_iter().enumerate().filter(|(_, c)| counted(*c)) {
                let lent = modes.get(f.id.as_str()).is_some_and(|m| m[i]);
                let reason = if !closed && (f.repr.result == Some(Class::Wide) || f.repr.params.contains(&Class::Wide)) {
                    "wide-boundary"
                } else if lent {
                    "lent"
                } else if program.main.as_ref() == Some(&f.id) {
                    "entry"
                } else if excluded.contains(f.id.as_str()) {
                    "owned-boundary"
                } else if !defines(&f.id.symbol()) {
                    "imported-owned"
                } else {
                    reasons.get(&(f.id.to_string(), i)).copied().unwrap_or("owned")
                };
                let mut row = serde_json::json!({
                    "unit": f.id.symbol(), "param": i + 1, "class": format!("{class:?}"), "reason": reason
                });
                if reason == "owned-use" {
                    if let Some(detail) = self.owned_details.as_ref().and_then(|d| d.get(&(f.id.to_string(), i))) {
                        row["use"] = (*detail).into();
                    }
                }
                eprintln!("cinch-borrow: {row}");
            }
        }
        eprintln!("cinch-borrow: {{\"event\":\"end\"}}");
        // Keep work counters outside the per-formal report stream.
        self.emit_work();
    }

    fn emit_work(&self) {
        if self.work_enabled {
            eprintln!("cinch-borrow-work: {}", serde_json::to_string(&self.work).expect("work counters serialize"));
        }
    }
}

fn borrowed_params(modes: &Modes, f: &FnDef) -> Set {
    modes.get(f.id.as_str()).map_or_else(Set::new, |m| (0..m.len()).filter(|i| m[*i]).collect())
}

/// Generic child traversal omits application heads. These walkers need
/// computed heads too, but their usual leaf heads contain nothing to scan.
fn computed_call_head(e: &Core) -> Option<&Core> {
    match e {
        Core::App(head, _) if !matches!(&**head,
            Core::Global(..) | Core::Prim(_) | Core::Ctor(..) | Core::Var(_) | Core::Foreign(_)) => Some(head),
        _ => None,
    }
}

/// Borrowed parameter inference (design/reclamation.md section 4, Lean 4
/// and Perceus). The entry, `foreign export` targets and quotation targets
/// keep the owned convention. Units used as values can participate because
/// their apply stubs release the arguments the body lends. Every counted parameter
/// starts borrowed, and becomes owned until a fixed point when:
///
/// - the unit uses it anywhere but a borrowed position: a `case`
///   scrutinee, a projection's container, or a borrowed parameter of a
///   direct call;
/// - a call passes it a computed counted value (which the caller would
///   have to bind and drop after the call);
/// - a call in tail position passes it anything but a borrowed parameter
///   of the caller or an uncounted value, since nothing may follow a tail
///   call (the constant-stack rule) and a drop after it would be needed.
///
/// A primitive unit (a `prim`-bodied definition or a `Core::Prim`
/// symbol) takes part the same way, starting from the parameters its
/// runtime operation only reads: its wrapper releases the others on
/// return. Returns the modes and the primitive units among them.
/// The parameters that must be owned whatever [`borrow_modes`] would infer:
/// a parameter a `case` matches on whose arm could take a cell reuse. Lean
/// reaches the same rule from the other side (`OwnReason.isForced` for a
/// reset target, `PropagateBorrow`), and without it the two passes cancel:
/// a borrowed scrutinee never reaches the unique path a reuse needs.
#[crate::grows_stack]
fn reuse_scrutinees<const MEASURE: bool>(body: &Core, ctors: &Ctors, out: &mut Set, work: &mut BorrowWork) {
    if MEASURE { work.reuse_nodes += 1; }
    if let Core::Case { scrut, alts } = body {
        if let Core::Var(p) = &**scrut {
            for a in alts {
                if let CPat::Con { tag, fields, classes } = &a.pat {
                    let layout = ReuseLayout::of(fields.len(), classes.iter().copied());
                    if reuse_allocation_anywhere::<MEASURE>(&a.body, layout, *tag, ctors, work) {
                        out.insert(p.0);
                    }
                }
            }
        }
    }
    if let Some(head) = computed_call_head(body) {
        reuse_scrutinees::<MEASURE>(head, ctors, out, work);
    }
    for k in crate::core::child_slots_imm(body) {
        reuse_scrutinees::<MEASURE>(k, ctors, out, work);
    }
}

#[crate::grows_stack]
fn borrow_modes(
    program: &Program,
    ctors: &Ctors,
    boundary: &Boundary<'_>,
    defines: impl Fn(&str) -> bool,
) -> (Modes, HashSet<String>) {
    let mut report = BorrowReport {
        reasons: std::env::var_os("CINCH_BORROW_REPORT").map(|_| HashMap::new()),
        owned_details: std::env::var_os("CINCH_BORROW_REPORT").map(|_| HashMap::new()),
        work_enabled: std::env::var_os("CINCH_BORROW_REPORT").is_some()
            || std::env::var_os("CINCH_BORROW_WORK").is_some(),
        ..BorrowReport::default()
    };
    let mut excluded: std::collections::HashSet<String> = std::collections::HashSet::new();
    // A unit another object defines is not inferred here: its modes are
    // what that object published, or none (owned).
    let mut fixed: std::collections::HashSet<String> = std::collections::HashSet::new();
    if let Some(main) = &program.main {
        excluded.insert(main.to_string());
    }
    if let Some(gh) = &program.global_heap {
        excluded.insert(gh.unit.clone());
    }
    for plan in program.foreigns.values() {
        if plan.export {
            excluded.insert(plan.unit.clone());
        }
    }
    let mut prim_ops: HashMap<String, crate::core::PrimOp> = HashMap::new();
    for f in &program.fns {
        value_uses(&f.body, false, &mut excluded, &mut prim_ops);
    }
    let mut modes: Modes = HashMap::new();
    let mut prims: std::collections::HashSet<String> = std::collections::HashSet::new();
    // In an open object, a lent primitive runs its zero-RC body in a
    // module-private `@"<sym>#borrow"` worker while keeping its public
    // `linkonce_odr` / exported `@"<sym>"` entry owned, matching the
    // self-hosted compiler (`RuntimeIr.Ownership`). That avoids link-time
    // convention mismatches across objects while eliminating per-call RC
    // retain/release inside `base.o` and `library.o`.
    let lend_prims = true;
    for f in &program.fns {
        if f.ctor.is_some() || f.meta.prim_body || excluded.contains(f.id.as_str()) {
            continue;
        }
        if f.prim.is_some() && !lend_prims {
            continue;
        }
        if !defines(&f.id.symbol()) {
            if f.prim.is_none() {
                if let Some((m, _)) = boundary.imported.get(f.id.as_str()).filter(|(m, _)| m.len() == f.arity() && m.iter().any(|b| *b)) {
                    modes.insert(f.id.to_string(), m.clone());
                    fixed.insert(f.id.to_string());
                }
            }
            continue;
        }
        let m: Vec<bool> = param_classes(f)
            .into_iter()
            .enumerate()
            .map(|(i, c)| counted(c) && f.prim.is_none_or(|op| !crate::codegen::prim_consumes(op, i)))
            .collect();
        if m.iter().any(|b| *b) {
            modes.insert(f.id.to_string(), m);
            if f.prim.is_some() {
                prims.insert(f.id.to_string());
            }
        }
    }
    for (symbol, (m, _)) in boundary.imported {
        if defines(symbol) || modes.contains_key(symbol) || excluded.contains(symbol.as_str()) {
            continue;
        }
        if program
            .imported_units
            .get(symbol)
            .is_some_and(|u| m.len() == u.params.len() && m.iter().any(|b| *b))
        {
            modes.insert(symbol.clone(), m.clone());
            fixed.insert(symbol.clone());
        }
    }
    for (symbol, op) in prim_ops {
        if excluded.contains(&symbol) || !lend_prims {
            continue;
        }
        let m: Vec<bool> = (0..op.arity()).map(|i| !crate::codegen::prim_consumes(op, i)).collect();
        if m.iter().any(|b| *b) {
            modes.insert(symbol.clone(), m);
            prims.insert(symbol);
        }
    }
    let units: Vec<(&FnDef, UnitFacts)> = program
        .fns
        .iter()
        .filter(|f| f.prim.is_none() && f.ctor.is_none() && !f.meta.prim_body && defines(&f.id.symbol()))
        .map(|f| (f, UnitFacts::of(&param_classes(f), &f.body)))
        .collect();
    let index: HashMap<&str, usize> = units.iter().enumerate().map(|(i, (f, _))| (f.id.as_str(), i)).collect();
    // Who calls each unit directly: a change to a unit's modes revisits
    // its callers (their parameters may now flow into an owned position)
    // and the unit itself (its tail calls see its own parameters).
    let mut callers: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, (f, _)) in units.iter().enumerate() {
        direct_callees(&f.body, &mut |k| {
            let list = callers.entry(k).or_default();
            if list.last() != Some(&i) {
                list.push(i);
            }
        });
    }
    let mut queue: Vec<usize> = (0..units.len()).rev().collect();
    let mut queued = vec![true; units.len()];
    // Reuse eligibility reads only the immutable body and constructor
    // metadata. After its first application, every reuse target is owned.
    // Modes only lose loans, so later visits cannot need those facts again:
    // cache just that the rule ran, even when its answer was empty. Flags
    // belong to this pass; a later compilation may redefine the same names.
    // The opt-out is for controlled work/allocation measurements and for
    // reproducing uncached inference with otherwise identical code.
    let cache_reuse = std::env::var("CINCH_BORROW_REUSE_CACHE").as_deref() != Ok("0");
    let skip_owned = std::env::var("CINCH_BORROW_SKIP_OWNED").as_deref() != Ok("0");
    let mut reuse_checked = if cache_reuse { vec![false; units.len()] } else { Vec::new() };
    let mut killed: Vec<String> = Vec::new();
    while let Some(u) = queue.pop() {
        if report.work_enabled { report.work.unit_visits += 1; }
        queued[u] = false;
        let (f, cx) = &units[u];
        let mut mine = borrowed_params(&modes, f);
        // The unit's own parameters.
        if !mine.is_empty() {
            let names: HashMap<usize, usize> = mine.iter().map(|p| (*p, *p)).collect();
            let mut owned = Set::new();
            let mut details = report.reasons.as_ref().map(|_| HashMap::new());
            owned_uses(&f.body, &names, &modes, cx, &mut owned, &mut details, "return");
            for &p in &owned {
                report.record_owned(&f.id.symbol(), p, details.as_ref().and_then(|d| d.get(&p)).copied().unwrap_or("other"));
            }
            // A reuse target is owned by construction (Lean's forced
            // ownership rule for a reset target).
            if report.work_enabled { report.work.reuse_requests += 1; }
            if !cache_reuse || !reuse_checked[u] {
                // Reuse can only withdraw another loan. If the earlier
                // analysis already owns every candidate, no scan can
                // change the answer, and those loans can never return.
                if skip_owned && mine.is_subset(&owned) {
                    if report.work_enabled { report.work.reuse_skipped_owned += 1; }
                } else {
                    owned.extend(report.reuse_scrutinees(&f.body, ctors));
                }
                if cache_reuse { reuse_checked[u] = true; }
            }
            for &p in &owned {
                report.record(&f.id.symbol(), p, "reuse");
            }
            owned.retain(|p| mine.contains(p));
            if !owned.is_empty() {
                let m = modes.get_mut(f.id.as_str()).expect("a unit with borrowed parameters");
                for p in &owned {
                    m[*p] = false;
                    mine.remove(p);
                }
                killed.push(f.id.to_string());
            }
        }
        // What its calls pass to borrowed parameters.
        call_sites(&f.body, true, &mut mine, cx, &mut modes, &prims, &fixed, &mut killed, &mut report);
        for k in killed.drain(..) {
            for &c in callers.get(&k).into_iter().flatten().chain(index.get(k.as_str())) {
                if !queued[c] {
                    queued[c] = true;
                    queue.push(c);
                }
            }
        }
    }
    if report.work_enabled {
        report.work.cache_entries = reuse_checked.iter().filter(|checked| **checked).count();
        report.work.cache_slot_bytes = reuse_checked.capacity() * std::mem::size_of::<bool>();
    }
    modes.retain(|_, m| m.iter().any(|b| *b));
    prims.retain(|p| modes.contains_key(p));
    report.emit(program, &modes, &excluded, boundary.closed, defines);
    (modes, prims)
}

/// The modes of a saturated call's head, when it is a unit that has
/// borrowed parameters.
fn callee_modes<'m>(modes: &'m Modes, head: &Core, args: usize) -> Option<&'m [bool]> {
    static WORD_CMP_MODES: [bool; 2] = [true, false];
    static VIEW_NEW_MODES: [bool; 2] = [false, true];
    static VIEW_IS_MODES: [bool; 2] = [true, true];
    static VIEW_CARRIER_MODES: [bool; 1] = [true];
    static HEAP_PROMOTE_MODES: [bool; 2] = [true, false];
    match head {
        Core::Global(g, _) => modes.get(g.as_str()).map(Vec::as_slice),
        Core::Prim(crate::core::PrimOp::WordCmp { .. }) if args == 2 => Some(&WORD_CMP_MODES[..]),
        Core::Prim(crate::core::PrimOp::WordOp { op: crate::core::WordOp::TestMask }) if args == 2 => Some(&WORD_CMP_MODES[..]),
        Core::Prim(crate::core::PrimOp::ViewProxyNew { .. }) if args == 2 => Some(&VIEW_NEW_MODES[..]),
        Core::Prim(crate::core::PrimOp::ViewProxyIs) if args == 2 => Some(&VIEW_IS_MODES[..]),
        Core::Prim(crate::core::PrimOp::ViewProxyCarrier { .. }) if args == 1 => Some(&VIEW_CARRIER_MODES[..]),
        Core::Prim(crate::core::PrimOp::HeapPromoteIn { .. }) if args == 2 => Some(&HEAP_PROMOTE_MODES[..]),
        Core::Prim(crate::core::PrimOp::Value(
            crate::core::ValOp::StackBorrowMut
            | crate::core::ValOp::RawCellBorrowMut
            | crate::core::ValOp::ValBorrowPtr { .. }
            | crate::core::ValOp::Touch,
        )) if args == 1 => Some(&VIEW_CARRIER_MODES[..]),
        Core::Prim(op) => modes.get(&op.symbol()).map(Vec::as_slice),
        _ => None,
    }
    .filter(|m| m.len() == args)
}

/// Mark the units whose calling convention must stay owned: every unit a
/// quotation body names (`quoted`; the runtime evaluator calls it with
/// the owned convention) and every primitive used other than saturated.
/// Record the primitive operations `e` calls saturated by symbol.
#[crate::grows_stack]
fn value_uses(
    e: &Core,
    quoted: bool,
    out: &mut std::collections::HashSet<String>,
    prims: &mut HashMap<String, crate::core::PrimOp>,
) {
    match e {
        // A unit used as a value (a global word, a closure, a dictionary
        // method, a partial or over-application) is entered through its
        // apply stub, which owns the frame words and drops the ones the
        // unit lends (`codegen::stub_saturate`), so the unit keeps its
        // inferred modes. A quotation is different: the runtime evaluator
        // calls what it names with the owned convention.
        Core::Global(g, _) => {
            if quoted {
                out.insert(g.to_string());
            }
        }
        Core::Prim(op) => {
            out.insert(op.symbol());
        }
        Core::Lam { fn_id, .. } => {
            if quoted {
                out.insert(fn_id.to_string());
            }
        }
        Core::App(h, args) => match &**h {
            Core::Global(g, _) => {
                if quoted {
                    out.insert(g.to_string());
                }
            }
            Core::Prim(op) => {
                if matches!(op, crate::core::PrimOp::ViewProxyNew { .. } | crate::core::PrimOp::ViewProxyIs) {
                    if let Some(Core::Global(step, _)) = args.get(1) {
                        out.insert(step.to_string());
                    }
                }
                if quoted || op.arity() != args.len() {
                    out.insert(op.symbol());
                } else {
                    prims.insert(op.symbol(), *op);
                }
            }
            other => value_uses(other, quoted, out, prims),
        },
        Core::Quote { body: Some(b), .. } => value_uses(b, true, out, prims),
        _ => {}
    }
    for k in crate::core::child_slots_imm(e) {
        value_uses(k, quoted, out, prims);
    }
}

/// Every direct call head of `e` that may carry modes: a unit or a
/// primitive symbol.
#[crate::grows_stack]
fn direct_callees(e: &Core, out: &mut impl FnMut(String)) {
    if let Core::App(h, _) = e {
        match &**h {
            Core::Global(g, _) => out(g.to_string()),
            Core::Prim(op) => out(op.symbol()),
            other => direct_callees(other, out),
        }
    }
    for k in crate::core::child_slots_imm(e) {
        direct_callees(k, out);
    }
}

/// Add to `out` the parameters that `e` uses other than in a borrowed
/// position, for the parameters `names` maps from their names (the
/// parameter and its [`let_alias`] renamings).
#[crate::grows_stack]
fn owned_uses(e: &Core, names: &HashMap<usize, usize>, modes: &Modes, cx: &UnitFacts, out: &mut Set,
    details: &mut Option<HashMap<usize, &'static str>>, context: &'static str) {
    let named = |c: &Core| match c {
        Core::Var(x) => names.get(&x.0).copied(),
        _ => None,
    };
    match e {
        Core::Var(x) => {
            if let Some(p) = names.get(&x.0) {
                out.insert(*p);
                if let Some(details) = details { details.entry(*p).or_insert(context); }
            }
        }
        Core::Let(x, c, v, b) if let_alias(*x, *c, v, &cx.classes, &cx.written).is_some_and(|y| names.contains_key(&y)) => {
            let p = named(v).expect("an alias of a tracked name");
            let mut names = names.clone();
            names.insert(x.0, p);
            owned_uses(b, &names, modes, cx, out, details, context);
        }
        Core::Let(_, _, value, body) => {
            owned_uses(value, names, modes, cx, out, details, "binding");
            owned_uses(body, names, modes, cx, out, details, context);
        }
        Core::Case { scrut, alts } if named(scrut).is_some() => {
            for a in alts {
                if let CPat::Var(x, _) = &a.pat {
                    // Unlike a constructor field, a variable alternative
                    // is the original word. Returning, storing or capturing
                    // it retains the parameter itself, which must stay owned
                    // (stack allocation trusts a loan not to escape).
                    let mut aliases = names.clone();
                    aliases.insert(x.0, named(scrut).expect("a tracked scrutinee"));
                    owned_uses(&a.body, &aliases, modes, cx, out, details, context);
                } else {
                    owned_uses(&a.body, names, modes, cx, out, details, context);
                }
            }
        }
        Core::Proj(d, _)
        | Core::DictProj(d, ..)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
            if named(d).is_some() => {}
        Core::LazyInit(l, v) | Core::BoxInit(l, v, _) | Core::RefSet(l, v, _) => {
            if let Some(p) = names.get(&l.0) {
                out.insert(*p);
                if let Some(details) = details { details.entry(*p).or_insert("write-target"); }
            }
            owned_uses(v, names, modes, cx, out, details, "store");
        }
        Core::Lam { env: values, .. } => for v in values {
            owned_uses(v, names, modes, cx, out, details, "capture");
        },
        Core::InstDict(_, values, _) => for v in values {
            owned_uses(v, names, modes, cx, out, details, "dictionary");
        },
        Core::Quote { holes, .. } => for v in holes {
            owned_uses(v, names, modes, cx, out, details, "quotation-hole");
        },
        Core::Jump { args, .. } => for v in args {
            owned_uses(v, names, modes, cx, out, details, "join-argument");
        },
        Core::App(h, args) => {
            let callee = callee_modes(modes, h, args.len());
            if callee.is_none() {
                owned_uses(h, names, modes, cx, out, details, "dynamic-callee");
            }
            let argument_context = match &**h {
                Core::Ctor(..) => "constructor-field",
                Core::Global(..) | Core::Prim(_) => "owned-argument",
                _ => "dynamic-argument",
            };
            let env_var = |c: &Core| match c {
                Core::ClosureEnv { closure, .. } => named(closure),
                _ => None,
            };
            for (i, a) in args.iter().enumerate() {
                if !(callee.is_some_and(|m| m[i]) && (named(a).is_some() || env_var(a).is_some())) {
                    owned_uses(a, names, modes, cx, out, details, argument_context);
                }
            }
        }
        other => {
            for k in crate::core::child_slots_imm(other) {
                owned_uses(k, names, modes, cx, out, details, context);
            }
        }
    }
}

/// Apply the call-site rules of [`borrow_modes`] to the calls in `e`
/// (`tail` when `e` is in tail position), for a caller whose borrowed
/// names are `mine`: its borrowed parameters, their [`let_alias`]
/// renamings and the fields of a `case` on any of them. Each callee
/// whose modes change is pushed to `killed`.
#[allow(clippy::too_many_arguments)]
#[crate::grows_stack]
fn call_sites(
    e: &Core,
    tail: bool,
    mine: &mut Set,
    cx: &UnitFacts,
    modes: &mut Modes,
    prims: &std::collections::HashSet<String>,
    fixed: &std::collections::HashSet<String>,
    killed: &mut Vec<String>,
    report: &mut BorrowReport,
) {
    match e {
        Core::App(h, args) => {
            let key = match &**h {
                Core::Global(g, _) => Some(g.as_str().into()),
                Core::Prim(op) => Some(std::borrow::Cow::Owned(op.symbol())),
                other => {
                    call_sites(other, false, mine, cx, modes, prims, fixed, killed, report);
                    None
                }
            };
            if let Some(k) = key {
                // A primitive is a leaf: an owned local it is lent is
                // released after it returns, keeping its lent convention.
                let leaf = prims.contains(k.as_ref());
                // Another object's published modes are fixed: the call keeps
                // what it lends and releases it after, tail position or not.
                if fixed.contains(k.as_ref()) {
                    for a in args {
                        call_sites(a, false, mine, cx, modes, prims, fixed, killed, report);
                    }
                    return;
                }
                if let Some(m) = modes.get_mut(k.as_ref()).filter(|m| m.len() == args.len()) {
                    let mut changed = false;
                    for (i, a) in args.iter().enumerate() {
                        let fine = !m[i]
                            || match a {
                                Core::Var(x) => !tail || leaf || mine.contains(&x.0) || !cx.classes.get(&x.0).copied().is_some_and(counted),
                                Core::ClosureEnv { closure, .. }
                                    if matches!(&**closure, Core::Var(x) if !tail || leaf || mine.contains(&x.0) || !cx.classes.get(&x.0).copied().is_some_and(counted)) => true,
                                // A literal owns nothing a callee could keep or a caller
                                // must release (an immediate, or an immortal static
                                // block), so lending one costs nothing.
                                Core::ConstString { .. } | Core::ConstBytes(_) | Core::ConstSym(_) => true,
                                // A `Nat`/`Int` literal is static only while it is an
                                // immediate; a larger one is parsed into a fresh bignum
                                // at run time, an owned temporary like any call result.
                                Core::ConstBig { .. } => small_literal(a),
                                other => expr_class_in(other, &cx.classes).is_some_and(|c| !counted(c)),
                            };
                        if !fine {
                            report.record(k.as_ref(), i, if matches!(a, Core::Var(_)) { "tail-owned-argument" } else { "computed-argument" });
                            m[i] = false;
                            changed = true;
                        }
                    }
                    if changed {
                        killed.push(k.into_owned());
                    }
                }
            }
            for a in args {
                call_sites(a, false, mine, cx, modes, prims, fixed, killed, report);
            }
        }
        Core::Let(x, c, v, b) => {
            if let_alias(*x, *c, v, &cx.classes, &cx.written).is_some_and(|y| mine.contains(&y)) {
                mine.insert(x.0);
                call_sites(b, tail, mine, cx, modes, prims, fixed, killed, report);
                mine.remove(&x.0);
                return;
            }
            call_sites(v, false, mine, cx, modes, prims, fixed, killed, report);
            call_sites(b, tail, mine, cx, modes, prims, fixed, killed, report);
        }
        Core::If(c, t, f) => {
            call_sites(c, false, mine, cx, modes, prims, fixed, killed, report);
            call_sites(&t.body, tail, mine, cx, modes, prims, fixed, killed, report);
            call_sites(&f.body, tail, mine, cx, modes, prims, fixed, killed, report);
        }
        Core::Case { scrut, alts } => {
            call_sites(scrut, false, mine, cx, modes, prims, fixed, killed, report);
            let lent = matches!(&**scrut, Core::Var(s) if mine.contains(&s.0));
            for a in alts {
                match &a.pat {
                    // The fields of a borrowed scrutinee are borrowed too.
                    CPat::Con { fields, .. } if lent => {
                        let added: Vec<usize> = fields
                            .iter()
                            .map(|x| x.0)
                            .filter(|x| cx.classes.get(x).copied().is_some_and(counted) && mine.insert(*x))
                            .collect();
                        call_sites(&a.body, tail, mine, cx, modes, prims, fixed, killed, report);
                        for x in added {
                            mine.remove(&x);
                        }
                    }
                    CPat::Var(x, c) if lent && let_alias(*x, *c, scrut, &cx.classes, &cx.written).is_some() => {
                        let added = mine.insert(x.0);
                        call_sites(&a.body, tail, mine, cx, modes, prims, fixed, killed, report);
                        if added {
                            mine.remove(&x.0);
                        }
                    }
                    _ => call_sites(&a.body, tail, mine, cx, modes, prims, fixed, killed, report),
                }
            }
        }
        // A quotation body's calls are the evaluator's (no unit there is
        // a candidate, see `value_uses`).
        other => {
            for k in crate::core::child_slots_imm(other) {
                call_sites(k, false, mine, cx, modes, prims, fixed, killed, report);
            }
        }
    }
}

/// A unit's binder classes and the binders it writes through
/// (`LazyInit`, `BoxInit`, `RefSet` targets).
struct UnitFacts {
    classes: HashMap<usize, Class>,
    written: Set,
}

impl UnitFacts {
    #[crate::grows_stack]
    fn of(params: &[Class], body: &Core) -> UnitFacts {
        #[crate::grows_stack]
        fn walk(e: &Core, out: &mut Set) {
            if let Core::LazyInit(l, _) | Core::BoxInit(l, ..) | Core::RefSet(l, ..) = e {
                out.insert(l.0);
            }
            if let Some(head) = computed_call_head(e) { walk(head, out); }
            for k in crate::core::child_slots_imm(e) {
                walk(k, out);
            }
        }
        let mut written = Set::new();
        walk(body, &mut written);
        UnitFacts { classes: binder_classes(params, body), written }
    }
}

/// The variable a `let x = y` renames: the pass binds no new reference
/// for `x` but reads `y` wherever `x` is used, so a borrowed `y` stays
/// borrowed through it. Only for a counted binder of `y`'s class that is
/// never written through (a `RefSet` replaces its binder's own value).
fn let_alias(x: LocalId, c: Class, v: &Core, classes: &HashMap<usize, Class>, written: &Set) -> Option<usize> {
    match v {
        Core::Var(y)
            if counted(c)
                && classes.get(&y.0) == Some(&c)
                && classes.get(&x.0) == Some(&c)
                && !written.contains(&x.0) =>
        {
            Some(y.0)
        }
        _ => None,
    }
}

fn param_classes(f: &FnDef) -> Vec<Class> {
    (0..f.arity()).map(|i| f.repr.params.get(i).copied().map_or(Class::Raw, concrete)).collect()
}

/// Every binder's class: the parameters', and the `let` and pattern
/// binders' recorded classes.
#[crate::grows_stack]
fn binder_classes(params: &[Class], body: &Core) -> HashMap<usize, Class> {
    #[crate::grows_stack]
    fn walk(e: &Core, out: &mut HashMap<usize, Class>) {
        match e {
            Core::Let(x, c, ..) => {
                out.insert(x.0, concrete(*c));
            }
            Core::Join { params, .. } => {
                for (x, c) in params {
                    out.insert(x.0, concrete(*c));
                }
            }
            Core::Release(rel) => {
                let crate::core::CoreRelease { token, ..  } = &**rel;
                if let Some(t) = token {
                    out.insert(t.0, Class::Raw);
                }
            }
            Core::Case { alts, .. } => {
                for a in alts {
                    match &a.pat {
                        CPat::Var(x, c) => {
                            out.insert(x.0, concrete(*c));
                        }
                        CPat::Con { fields, classes, .. } => {
                            for (i, x) in fields.iter().enumerate() {
                                out.insert(x.0, classes.get(i).copied().map_or(Class::Raw, concrete));
                            }
                        }
                        CPat::Wild => {}
                    }
                }
            }
            _ => {}
        }
        // A quotation body is closed runtime-side code; its binders are
        // the evaluator's.
        if let Core::Quote { holes, .. } = e {
            for h in holes {
                walk(h, out);
            }
            return;
        }
        if let Core::App(h, _) = e {
            walk(h, out);
        }
        for k in crate::core::child_slots_imm(e) {
            walk(k, out);
        }
    }
    let mut out: HashMap<usize, Class> = HashMap::new();
    for (i, c) in params.iter().enumerate() {
        out.insert(i, *c);
    }
    walk(body, &mut out);
    out
}

/// A single wide scalar needs two uncounted words. Keep it separate
/// from a pair of word fields, even when their payload sizes agree.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ReuseLayout {
    Words(usize),
    SingleWide,
    Unsupported,
}

impl ReuseLayout {
    fn of(arity: usize, classes: impl Iterator<Item = Class>) -> Self {
        for class in classes {
            if class == Class::Wide && arity == 1 {
                return Self::SingleWide;
            }
            if class == Class::Wide || class.is_val() {
                return Self::Unsupported;
            }
        }
        Self::Words(arity)
    }
}

/// What the reuse insertion reads about one constructor unit.
#[derive(Clone)]
struct CtorFact {
    fields: usize,
    tag: usize,
    /// The constructor has a boundary layout plan (attribute annotations
    /// specification section 4.3): its payload words are its recorded C
    /// layout, not its fields, so its cells are not interchangeable with
    /// a uniform constructor's.
    planned: bool,
    /// The qualified data type whose constructors share a tag space.
    data: Option<String>,
    /// The class of each runtime field (`Cons` is `[Param(0), Obj]`): the
    /// reference discipline of each payload word, which is what the
    /// family-crossing proof compares.
    classes: Vec<Class>,
}

/// A program's constructors: by unit name, and by data type and tag.
///
/// A `case` arm names its block by tag alone, so the block's payload word
/// count is only knowable through the data type of the constructor the
/// arm is being compared with. Requiring that lookup to succeed is what
/// makes the reuse's word-for-word overwrite a proof rather than a guess.
struct Ctors {
    by_unit: HashMap<String, CtorFact>,
    by_data: HashMap<String, Vec<(usize, CtorFact)>>,
}

impl Ctors {
    #[crate::grows_stack]
    fn of(program: &Program) -> Ctors {
        let mut by_unit: HashMap<String, CtorFact> = HashMap::new();
        let mut by_data: HashMap<String, Vec<(usize, CtorFact)>> = HashMap::new();
        for f in &program.fns {
            let Some((tag, fields)) = f.ctor else {
                continue;
            };
            // A wide field takes two payload words, so a constructor with
            // one is, like a boundary layout, not word-for-word
            // interchangeable with a uniform constructor of its field count.
            let planned = program.plans.contains_key(f.id.as_str())
                || program.plans.contains_key(crate::repr::base_unit(&f.id.symbol()).as_ref())
                || ReuseLayout::of(fields, f.repr.fields.iter().copied()) == ReuseLayout::Unsupported;
            let fact = CtorFact { tag, fields, planned, data: f.repr.data.clone(), classes: f.repr.fields.clone() };
            if let Some(d) = &f.repr.data {
                by_data.entry(d.clone()).or_default().push((tag, fact.clone()));
            }
            by_unit.insert(f.id.to_string(), fact);
        }
        Ctors { by_unit, by_data }
    }

    /// The constructor a `case` arm's `tag` names inside `data`, which is
    /// what the dying block really is: a tag alone does not say, and the
    /// arm's scrutinee type does.
    fn at_tag(&self, data: &str, tag: usize) -> Option<&CtorFact> {
        self.by_data.get(data)?.iter().find(|(t, _)| *t == tag).map(|(_, f)| f)
    }

    /// The dying block's payload word count, when the arm's tag provably
    /// names a uniform constructor of `data` with `fields` fields. Only
    /// then does the block have exactly `fields` payload words, which is
    /// what the reuse overwrites.
    fn payload_words(&self, data: &str, tag: usize, fields: usize) -> Option<usize> {
        let ctor = self.at_tag(data, tag)?;
        (!ctor.planned && ctor.fields == fields && !ctor.classes.contains(&Class::Wide)).then_some(fields)
    }
}

/// Rewrite the first constructor allocation on a spine into a reuse of the
/// cell the dying `block` leaves behind, or `None`.
///
/// The spine is what a `Release` body evaluates without branching: `let`
/// values, the count operations around them, and the arguments of a call
/// or a jump, which are evaluated in order before the transfer and never
/// skipped. A reuse under a branch could be skipped on some path, and the
/// cell the release kept alive would leak, so nothing else is searched.
/// One reuse per release: the token is read exactly once.
///
/// A call argument is on the spine and used to be missed. The
/// pattern-match-rebuild shape of a recursive accumulator
/// (`reverse-into ys (Cons y acc)`) puts the fresh constructor in an
/// argument of the recursive call, so the inliner's unrolled copies reused
/// their cells while the residual iteration, the one that carries the loop
/// for the whole tail, allocated one per element. Every argument is
/// evaluated after the `Release` bound the token and before the call, so
/// the reuse is reached on the same path that reached the `Release`.
#[crate::grows_stack]
fn insert_reuse(
    e: &Core,
    token: usize,
    layout: ReuseLayout,
    tag: usize,
    fields: &[LocalId],
    relaxed: bool,
    ctors: &Ctors,
) -> Option<Core> {
    if let Some(r) = reuse_allocation(e, token, layout, tag, fields, relaxed, ctors) {
        return Some(r);
    }
    match e {
        Core::Let(x, c, v, b) => {
            // The value is evaluated first, so its allocation is the
            // earlier one: reuse it and leave the continuation alone.
            if let Some(v2) = insert_reuse(v, token, layout, tag, fields, relaxed, ctors) {
                return Some(Core::Let(*x, *c, Box::new(v2), b.clone()));
            }
            let b2 = insert_reuse(b, token, layout, tag, fields, relaxed, ctors)?;
            Some(Core::Let(*x, *c, v.clone(), Box::new(b2)))
        }
        Core::Dup(x, c, b) => insert_reuse(b, token, layout, tag, fields, relaxed, ctors)
            .map(|b2| Core::Dup(*x, *c, Box::new(b2))),
        Core::Drop(x, c, b) => insert_reuse(b, token, layout, tag, fields, relaxed, ctors)
            .map(|b2| Core::Drop(*x, *c, Box::new(b2))),
        // The computed head runs before the arguments and the transfer.
        // Its unconditional spine can take the token under the same rule
        // as an argument. Leaf heads cannot allocate here.
        Core::App(f, args) => {
            if computed_call_head(e).is_some() {
                if let Some(head) = insert_reuse(f, token, layout, tag, fields, relaxed, ctors) {
                    return Some(Core::App(Box::new(head), args.clone()));
                }
            }
            let (i, a2) = insert_reuse_in_args(args, token, layout, tag, fields, relaxed, ctors)?;
            let mut args = args.clone();
            args[i] = a2;
            Some(Core::App(f.clone(), args))
        }
        // A jump hands its arguments to a join point's parameters, in the
        // same order and with the same "evaluated before the transfer"
        // rule, so its arguments are on the spine for the same reason.
        Core::Jump { id, args } => {
            let (i, a2) = insert_reuse_in_args(args, token, layout, tag, fields, relaxed, ctors)?;
            let mut args = args.clone();
            args[i] = a2;
            Some(Core::Jump { id: *id, args })
        }
        _ => None,
    }
}

/// The first argument of `args` that a reuse can be written into, with the
/// rewritten argument.
#[crate::grows_stack]
fn insert_reuse_in_args(
    args: &[Core],
    token: usize,
    layout: ReuseLayout,
    tag: usize,
    fields: &[LocalId],
    relaxed: bool,
    ctors: &Ctors,
) -> Option<(usize, Core)> {
    for (i, a) in args.iter().enumerate() {
        if let Some(a2) = insert_reuse(a, token, layout, tag, fields, relaxed, ctors) {
            return Some((i, a2));
        }
    }
    None
}

/// Write the `Reuse` of a reset/reuse pair into the arms of a branch,
/// leaving the `Release` at the head of the branch: the branch with a
/// `Reuse` on every arm that allocates a compatible constructor, or
/// `None` when no arm allocates one.
///
/// Lean's `expandResetReuse` (`ExpandResetReuse.lean`) pushes a copy of
/// the whole pair into every arm, so each path owns its own token and the
/// one-token-one-reuse rule holds per path. Copying the *release* is what
/// this pass must not do, and the bootstrap compiler proved it: the branch
/// head (an `if`'s condition, a `case`'s scrutinee) is evaluated after the
/// release and before the arms, so a field the head consumes is already
/// dead at arm entry. A release copied into the arm accounts for that
/// field there and drops it a second time, and the allocator reads the
/// second drop as a corrupt free list rather than as a double free.
///
/// The release therefore stays where the straight-line rule puts it, at
/// the head of the branch, carrying the moved-field set the whole arm body
/// computed (the union over the one body it had). Only the `Reuse` moves
/// into the arms, and every arm's reuse names that one token. Exactly one
/// arm runs per path, so the token is read at most once per path:
///
/// - an arm that allocates a compatible constructor writes into the kept
///   cell and clears the token, because the cell is that arm's now;
/// - an arm that allocates nothing compatible leaves the token set, and
///   the cell the unique path kept is freed where that path leaves the
///   release. The code generator owns that free (`emit_release` returns
///   the token's slot, and the emitter settles it at the release body's
///   every exit), because the pass cannot see the branch's arms as a
///   single continuation: a code generator that emitted the arms and
///   dropped the cell only on the reuse path leaked one block per call of
///   the shape below, and the compiler's own leak check reported it.
///
/// So the cell has exactly one owner on every path: the arm that reused
/// it, or the exit that found the token still bound. `Some` only when at
/// least one arm took a pair, because otherwise the release would bind a
/// token that no path reads.
#[crate::grows_stack]
fn branch_reuse(
    e: &Core,
    token: usize,
    layout: ReuseLayout,
    tag: usize,
    fields: &[LocalId],
    ctors: &Ctors,
) -> Option<Core> {
    if let Some(reused) = insert_reuse(e, token, layout, tag, fields, false, ctors)
        .or_else(|| insert_reuse(e, token, layout, tag, fields, true, ctors))
    {
        return Some(reused);
    }
    match e {
        Core::Let(x, c, v, b) => {
            // `v` has no unconditional straight-line reuse (checked by
            // `insert_reuse(e)` above), so descending only into `b` consumes
            // `token` at most once on any execution path.
            let b2 = branch_reuse(b, token, layout, tag, fields, ctors)?;
            Some(Core::Let(*x, *c, v.clone(), Box::new(b2)))
        }
        Core::Dup(x, c, b) => branch_reuse(b, token, layout, tag, fields, ctors)
            .map(|b2| Core::Dup(*x, *c, Box::new(b2))),
        Core::Drop(x, c, b) => branch_reuse(b, token, layout, tag, fields, ctors)
            .map(|b2| Core::Drop(*x, *c, Box::new(b2))),
        Core::Release(rel) => {
            let crate::core::CoreRelease { block, moved, rest, token: inner_tok, body  } = &**rel;
            let b2 = branch_reuse(body, token, layout, tag, fields, ctors)?;
            Some(Core::Release(Box::new(crate::core::CoreRelease {
                block: *block,
                moved: moved.clone(),
                rest: rest.clone(),
                token: *inner_tok,
                body: Box::new(b2),
            })))
        }
        Core::Case { scrut, alts } if !alts.is_empty() => {
            let mut bodies = Vec::with_capacity(alts.len());
            let mut any = false;
            for a in alts {
                match branch_reuse(&a.body, token, layout, tag, fields, ctors) {
                    Some(body) => {
                        any = true;
                        bodies.push(body);
                    }
                    None => bodies.push((*a.body).clone()),
                }
            }
            // Nothing to gain: a token no arm reads is a slot no path
            // uses, and the release is the same either way.
            if !any {
                return None;
            }
            let mut bodies = bodies.into_iter();
            let alts = alts
                .iter()
                .map(|a| CAlt {
                    pat: a.pat.clone(),
                    weight: a.weight,
                    body: Box::new(bodies.next().expect("one body per arm")),
                })
                .collect();
            Some(Core::Case { scrut: scrut.clone(), alts })
        }
        Core::If(c, t, f) => {
            let then_r = branch_reuse(&t.body, token, layout, tag, fields, ctors);
            let else_r = branch_reuse(&f.body, token, layout, tag, fields, ctors);
            if then_r.is_none() && else_r.is_none() {
                return None;
            }
            Some(Core::If(
                c.clone(),
                CBranch(Box::new(crate::core::CBranchInner {
                    weight: t.weight,
                    body: Box::new(then_r.unwrap_or_else(|| (*t.body).clone())),
                })),
                CBranch(Box::new(crate::core::CBranchInner {
                    weight: f.weight,
                    body: Box::new(else_r.unwrap_or_else(|| (*f.body).clone())),
                })),
            ))
        }
        _ => None,
    }
}

/// The payload words the dying block already holds, given the arm's field
/// binders: `i` is present when the reuse's argument for slot `i` is that
/// slot's own binder. The cell was never emptied of those words (the
/// `Release` moved them out to the binders and did not release them), so
/// writing them back is a store of the word that is already there. Lean
/// reaches the same conclusion from `oproj` chains (`partitionSelfSets`,
/// `ExpandResetReuse.lean`); the arm's binders are the same fact in a
/// cheaper form, because a `case` arm names its fields directly.
fn already_set(args: &[Core], fields: &[LocalId]) -> Vec<u32> {
    let mut out = Vec::new();
    for (i, a) in args.iter().enumerate() {
        let Core::Var(x) = a else {
            continue;
        };
        if fields.get(i) == Some(x) {
            out.push(i as u32);
        }
    }
    out
}

/// Whether any constructor allocation reachable in `e` could be a reuse of a
/// block of `words` payload words with tag `tag` (the borrow inference's
/// ownership question, which ignores whether the spine makes the reuse
/// legal).
#[crate::grows_stack]
fn reuse_allocation_anywhere<const MEASURE: bool>(e: &Core, layout: ReuseLayout, tag: usize, ctors: &Ctors, work: &mut BorrowWork) -> bool {
    if MEASURE { work.allocation_nodes += 1; }
    // Both passes are asked, so the forced-ownership rule covers exactly
    // what either pass could reuse.
    if compatible_ctor(e, layout, tag, false, ctors).is_some()
        || compatible_ctor(e, layout, tag, true, ctors).is_some()
    {
        return true;
    }
    if computed_call_head(e).is_some_and(|head| reuse_allocation_anywhere::<MEASURE>(head, layout, tag, ctors, work)) {
        return true;
    }
    crate::core::child_slots_imm(e)
        .into_iter()
        .any(|k| reuse_allocation_anywhere::<MEASURE>(k, layout, tag, ctors, work))
}

/// The constructor and fields of a saturated allocation whose cell is
/// interchangeable with a dying block of `words` payload words matched at
/// `tag`, if any.
///
/// Two proofs, one per pass. The first (`relaxed` off) requires the
/// block's tag to name, inside the *same* data type, an unplanned
/// constructor of the same field count: both payloads are then exactly
/// `words` words with the same class per word, which is what makes the
/// word-for-word overwrite safe and the block's later drop see what is
/// really there. The second (`relaxed` on) is Lean's `relaxedReuse`
/// (`ResetReuse.lean`, `mayReuse`): the constructors may come from
/// different data types, and the proof is carried by the word classes
/// instead. A word class is the reference discipline, so two unplanned
/// constructors of the same field count whose words agree class for class
/// leave a cell that drops exactly as it did; `Raw` words are not
/// references at all, and `Obj`/`TObj` are the counted ones, so a
/// disagreement there would be a live-reference bug and is refused.
fn compatible_ctor<'a>(
    e: &'a Core,
    layout: ReuseLayout,
    tag: usize,
    relaxed: bool,
    ctors: &Ctors,
) -> Option<(&'a GlobalId, &'a Vec<Core>)> {
    let Core::App(head, args) = e else {
        return None;
    };
    let Core::Ctor(id, _) = &**head else {
        return None;
    };
    // A mutable cell's address is observable through the borrow that
    // names it, so it is never built in another value's storage.
    if id.symbol() == crate::core::MUTABLE_CELL {
        return None;
    }
    let fact = ctors.by_unit.get(id.as_str())?;
    if layout == ReuseLayout::SingleWide {
        // Both cells have the same tag and exactly one inline i128.
        // No class parameters, boundary layouts or counted fields.
        return (!relaxed && !fact.planned && fact.tag == tag && fact.fields == 1
            && args.len() == 1 && fact.classes == [Class::Wide]).then_some((id, args));
    }
    let ReuseLayout::Words(words) = layout else { return None };
    if fact.classes.contains(&Class::Wide) {
        return None;
    }
    // Nullary constructors (`words == 0`) are immortal static singletons with
    // no heap cell to reuse. Rejecting them here also prevents `reuse_scrutinees`
    // from forcing ownership on borrowed lookups whose base arm is `Tip -> None`.
    if words == 0 || fact.planned || fact.fields != words || args.len() != words {
        return None;
    }
    let data = fact.data.as_deref()?;
    let dying = ctors.at_tag(data, tag)?;
    if !relaxed {
        ctors.payload_words(data, tag, words)?;
        return Some((id, args));
    }
    // The family-crossing proof: both sides unplanned, the same payload
    // word count, and a word class agreeing at every slot.
    if dying.planned || dying.fields != words || dying.classes.contains(&Class::Wide) {
        return None;
    }
    if dying.classes.len() != fact.classes.len() || dying.classes.is_empty() {
        return None;
    }
    if dying.classes.iter().zip(&fact.classes).any(|(a, b)| counted(*a) != counted(*b)) {
        return None;
    }
    Some((id, args))
}

/// The reuse of one compatible allocation, reading the cell `token` names.
fn reuse_allocation(
    e: &Core,
    token: usize,
    layout: ReuseLayout,
    tag: usize,
    fields: &[LocalId],
    relaxed: bool,
    ctors: &Ctors,
) -> Option<Core> {
    let (ctor, args) = compatible_ctor(e, layout, tag, relaxed, ctors)?;
    Some(Core::Reuse {
        token: LocalId(token),
        ctor: ctor.clone(),
        already_set: already_set(args, fields).into(),
        args: args.clone().into(),
    })
}

/// A jump ends its incoming path, so every counted value used by its target
/// must travel as an owned argument, not as an implicit lexical capture.
/// Close source-produced joins before borrow inference and counting, just as
/// the simplifier closes the joins it introduces itself.
#[crate::grows_stack]
fn close_join_captures(program: &mut Program, mut projection: Option<&mut crate::production_provenance::ProductionSourceProjection>) {
    #[crate::grows_stack]
    fn free(e: &Core, classes: &HashMap<usize, Class>) -> Set {
        let mut out = Set::new();
        let mention = |out: &mut Set, local: LocalId| {
            if classes.get(&local.0).copied().is_some_and(counted) {
                out.insert(local.0);
            }
        };
        match e {
            Core::Var(local) => mention(&mut out, *local),
            Core::Let(local, _, value, body) => {
                out = free(body, classes);
                out.remove(&local.0);
                out.extend(free(value, classes));
            }
            Core::Case { scrut, alts } => {
                out = free(scrut, classes);
                for alt in alts {
                    let mut arm = free(&alt.body, classes);
                    for local in pat_binders(&alt.pat) {
                        arm.remove(&local);
                    }
                    out.extend(arm);
                }
            }
            Core::Join { params, body, rest, .. } => {
                out = free(body, classes);
                for (local, _) in params {
                    out.remove(&local.0);
                }
                out.extend(free(rest, classes));
            }
            Core::BoxInit(local, value, _) | Core::LazyInit(local, value)
            | Core::RefSet(local, value, _) => {
                out = free(value, classes);
                mention(&mut out, *local);
            }
            Core::App(head, args) => {
                out = free(head, classes);
                for arg in args {
                    out.extend(free(arg, classes));
                }
            }
            Core::Quote { holes, .. } => {
                for hole in holes {
                    out.extend(free(hole, classes));
                }
            }
            other => for child in crate::core::child_slots_imm(other) {
                out.extend(free(child, classes));
            },
        }
        out
    }

    #[crate::grows_stack]
    fn rename(e: &mut Core, captures: &HashMap<usize, LocalId>) {
        match e {
            Core::Var(local) | Core::BoxInit(local, ..)
            | Core::LazyInit(local, _) | Core::RefSet(local, ..) => {
                if let Some(new) = captures.get(&local.0) {
                    *local = *new;
                }
            }
            Core::Quote { holes, .. } => {
                for hole in holes { rename(hole, captures); }
                return;
            }
            _ => {}
        }
        if let Core::App(head, _) = e { rename(head, captures); }
        for child in crate::core::child_slots(e) { rename(child, captures); }
    }

    #[crate::grows_stack]
    fn pass_captures(e: &mut Core, target: crate::core::JoinId, captures: &Set) {
        match e {
            Core::Jump { id, args } if *id == target => {
                args.extend(captures.iter().map(|local| Core::Var(LocalId(*local))));
                return;
            }
            Core::Join { id, body, .. } if *id == target => {
                // A same-named nested target shadows this one in its rest,
                // but not in its own body.
                pass_captures(body, target, captures);
                return;
            }
            Core::Quote { holes, .. } => {
                for hole in holes { pass_captures(hole, target, captures); }
                return;
            }
            _ => {}
        }
        if let Core::App(head, _) = e { pass_captures(head, target, captures); }
        for child in crate::core::child_slots(e) { pass_captures(child, target, captures); }
    }

    #[crate::grows_stack]
    fn close(e: &mut Core, classes: &mut HashMap<usize, Class>, next: &mut usize, unit: &crate::core::GlobalId, mut projection: Option<&mut crate::production_provenance::ProductionSourceProjection>) {
        if let Core::Join { id, params, body, rest } = e {
            let mut captures = free(body, classes);
            for (local, _) in params.iter() { captures.remove(&local.0); }
            if !captures.is_empty() {
                let mut renamed = HashMap::with_capacity(captures.len());
                params.reserve(captures.len());
                for local in &captures {
                    let class = classes[local];
                    let parameter = LocalId(*next);
                    *next += 1;
                    classes.insert(parameter.0, class);
                    params.push((parameter, class));
                    if let Some(projection) = projection.as_deref_mut() {
                        projection.copy_local(unit, LocalId(*local), unit, parameter);
                    }
                    renamed.insert(*local, parameter);
                }
                rename(body, &renamed);
                pass_captures(rest, *id, &captures);
            }
            // Closing an outer target adds uses to nested incoming paths.
            // Close those only afterwards, including jumps from inner bodies.
            close(body, classes, next, unit, projection.as_deref_mut());
            close(rest, classes, next, unit, projection.as_deref_mut());
            return;
        }
        if let Core::App(head, _) = e { close(head, classes, next, unit, projection.as_deref_mut()); }
        for child in crate::core::child_slots(e) { close(child, classes, next, unit, projection.as_deref_mut()); }
    }

    for function in &mut program.fns {
        if function.prim.is_some() || function.ctor.is_some() || function.meta.prim_body {
            continue;
        }
        let mut classes = UnitFacts::of(&param_classes(function), &function.body).classes;
        let mut next = max_local_in(&function.body).max(function.arity()) + 1;
        close(&mut function.body, &mut classes, &mut next, &function.id, projection.as_deref_mut());
    }
}

#[crate::grows_stack]
fn transform(f: &FnDef, modes: &Modes, borrowed: &Set, ctors: &Ctors, results: &HashMap<String, Class>) -> Core {
    transform_body(&param_classes(f), &f.body, true, modes, borrowed, ctors, results)
}

/// The count operations of a body whose parameters have the classes
/// `params`; those in `borrowed` are lent by the caller for the whole
/// call, the rest owned. A quotation body is a closed body with none: the
/// runtime evaluator runs the operations the pass places there exactly
/// as code generation runs them in a unit, and it has no form for drop
/// specialisation, so `specialize` is off there.
#[crate::grows_stack]
fn transform_body(
    params: &[Class],
    body: &Core,
    specialize: bool,
    modes: &Modes,
    borrowed: &Set,
    ctors: &Ctors,
    results: &HashMap<String, Class>,
) -> Core {
    let UnitFacts { classes: class, written } = UnitFacts::of(params, body);
    let mut next = params.len();
    crate::core::walk_locals(body, &mut |l| next = next.max(l.0 + 1));
    for k in class.keys() {
        next = next.max(k + 1);
    }
    let mut pass = Pass {
        class,
        written,
        fv: HashMap::new(),
        alias: HashMap::new(),
        next,
        specialize,
        modes,
        ctors,
        results,
    };
    let owned: Set = (0..params.len()).filter(|i| pass.counted(*i) && !borrowed.contains(i)).collect();
    pass.go(body, &owned, &Set::new())
}

struct Pass<'m> {
    class: HashMap<usize, Class>,
    /// Free counted binders of the original body's nodes, by address.
    /// Only nodes of the input body (alive for the whole pass) are keyed.
    fv: HashMap<*const Core, Rc<Set>>,
    /// Variable alternatives whose binder took over the scrutinee's
    /// reference: their uses are the scrutinee's.
    alias: HashMap<usize, usize>,
    next: usize,
    /// Place `Release` (drop specialisation) where an alternative keeps
    /// fields of a scrutinee it leaves dead.
    specialize: bool,
    /// The callees' borrowed parameters ([`borrow_modes`]).
    modes: &'m Modes,
    /// The program's constructors ([`Ctors`]), for reuse insertion.
    ctors: &'m Ctors,
    /// Direct call result classes, including unboxed wide results held
    /// temporarily while a borrowed argument is released.
    results: &'m HashMap<String, Class>,
    /// Binders written through ([`UnitFacts`]).
    written: Set,
}

impl Pass<'_> {
    fn class_of(&self, x: usize) -> Class {
        self.class.get(&x).copied().unwrap_or(Class::Raw)
    }

    #[crate::grows_stack]
    fn counted(&self, x: usize) -> bool {
        counted(self.class_of(x))
    }

    fn resolve(&self, x: usize) -> usize {
        let mut x = x;
        while let Some(s) = self.alias.get(&x) {
            x = *s;
        }
        x
    }

    #[crate::grows_stack]
    fn fresh(&mut self, c: Class) -> usize {
        let t = self.next;
        self.next += 1;
        self.class.insert(t, c);
        t
    }

    /// The free counted binders of an input node, before aliasing.
    #[crate::grows_stack]
    fn fv(&mut self, e: &Core) -> Rc<Set> {
        let key = e as *const Core;
        if let Some(s) = self.fv.get(&key) {
            return s.clone();
        }
        let mut s = Set::new();
        let add = |s: &mut Set, x: &LocalId, this: &Pass| {
            if this.counted(x.0) {
                s.insert(x.0);
            }
        };
        match e {
            Core::Var(x) => add(&mut s, x, self),
            Core::Let(x, _, v, b) => {
                s.extend(self.fv(v).iter());
                s.extend(self.fv(b).iter().filter(|y| **y != x.0));
            }
            // A jump's arguments are uses in the enclosing scope; the join's
            // parameters are bound in its body only, and the join id is not a
            // value.
            Core::Join { params, body, rest, .. } => {
                s.extend(self.fv(body).iter().filter(|y| !params.iter().any(|(x, _)| x.0 == **y)));
                s.extend(self.fv(rest).iter());
            }
            Core::Jump { args, .. } => {
                for a in args {
                    s.extend(self.fv(a).iter());
                }
            }
            Core::Case { scrut, alts } => {
                s.extend(self.fv(scrut).iter());
                for a in alts {
                    let bound: Vec<usize> = match &a.pat {
                        CPat::Var(x, _) => vec![x.0],
                        CPat::Con { fields, .. } => fields.iter().map(|x| x.0).collect(),
                        CPat::Wild => Vec::new(),
                    };
                    s.extend(self.fv(&a.body).iter().filter(|y| !bound.contains(y)));
                }
            }
            Core::LazyInit(l, v) | Core::BoxInit(l, v, _) | Core::RefSet(l, v, _) => {
                add(&mut s, l, self);
                s.extend(self.fv(v).iter());
            }
            Core::Dup(l, _, b) | Core::Drop(l, _, b) => {
                add(&mut s, l, self);
                s.extend(self.fv(b).iter());
            }
            Core::Quote { holes, .. } => {
                for h in holes {
                    s.extend(self.fv(h).iter());
                }
            }
            Core::App(h, args) => {
                s.extend(self.fv(h).iter());
                for a in args {
                    s.extend(self.fv(a).iter());
                }
            }
            other => {
                for k in crate::core::child_slots_imm(other) {
                    s.extend(self.fv(k).iter());
                }
            }
        }
        let s = Rc::new(s);
        self.fv.insert(key, s.clone());
        s
    }

    /// The owned binders an input node needs, through the aliases.
    #[crate::grows_stack]
    fn need(&mut self, e: &Core) -> Set {
        let fv = self.fv(e);
        fv.iter().map(|x| self.resolve(*x)).collect()
    }

    fn rc(&self, drop: bool, x: usize, body: Core) -> Core {
        let c = self.class_of(x);
        if drop {
            Core::Drop(LocalId(x), c, Box::new(body))
        } else {
            Core::Dup(LocalId(x), c, Box::new(body))
        }
    }

    /// `e` evaluated while owning `owned`, of which `live` must still be
    /// owned afterwards: everything else is consumed by `e` or dropped.
    #[crate::grows_stack]
    fn go(&mut self, e: &Core, owned: &Set, live: &Set) -> Core {
        // The fault path never returns: nothing after it runs.
        if matches!(e, Core::Fault) {
            return Core::Fault;
        }
        // Cooperative abort bubble returns early from the enclosing function:
        // drop every currently owned local, then bubble out.
        if matches!(e, Core::Bubble) {
            let mut core = Core::Bubble;
            for x in owned.iter().copied().rev() {
                core = self.rc(true, x, core);
            }
            return core;
        }
        let mut need = self.need(e);
        need.extend(live.iter().copied());
        let kept: Set = owned.intersection(&need).copied().collect();
        let dead: Vec<usize> = owned.difference(&need).copied().collect();
        let mut core = self.node(e, &kept, live);
        for x in dead.into_iter().rev() {
            core = self.rc(true, x, core);
        }
        core
    }

    /// Subexpressions evaluated in order, each owning what the previous
    /// left, with `live` owned after the last.
    #[crate::grows_stack]
    fn seq(&mut self, es: &[&Core], owned: &Set, live: &Set) -> Vec<Core> {
        let mut after: Vec<Set> = vec![live.clone(); es.len()];
        for i in (0..es.len().saturating_sub(1)).rev() {
            let mut s = after[i + 1].clone();
            s.extend(self.need(es[i + 1]));
            after[i] = s;
        }
        let mut cur = owned.clone();
        let mut out = Vec::with_capacity(es.len());
        for (i, e) in es.iter().enumerate() {
            let next: Set = cur.intersection(&after[i]).copied().collect();
            out.push(self.go(e, &cur, &next));
            cur = next;
        }
        out
    }

    #[crate::grows_stack]
    fn node(&mut self, e: &Core, owned: &Set, live: &Set) -> Core {
        match e {
            Core::Var(x) => {
                let x = self.resolve(x.0);
                if self.counted(x) && (live.contains(&x) || !owned.contains(&x)) {
                    self.rc(false, x, Core::Var(LocalId(x)))
                } else {
                    Core::Var(LocalId(x))
                }
            }
            Core::App(f, args) => {
                if let Some(m) = callee_modes(self.modes, f, args.len()) {
                    return self.borrowing_call(f, args, &m.to_vec(), owned, live);
                }
                let mut es: Vec<&Core> = vec![&**f];
                es.extend(args.iter());
                let mut v = self.seq(&es, owned, live);
                let f = v.remove(0);
                Core::App(Box::new(f), v)
            }
            Core::Lam { fn_id, env, classes } => {
                let es: Vec<&Core> = env.iter().collect();
                Core::Lam { fn_id: fn_id.clone(), env: self.seq(&es, owned, live).into(), classes: classes.clone() }
            }
            Core::InstDict(g, args, v) => {
                let es: Vec<&Core> = args.iter().collect();
                Core::InstDict(g.clone(), self.seq(&es, owned, live).into(), v.clone())
            }
            Core::Quote { template, holes, body } => {
                let es: Vec<&Core> = holes.iter().collect();
                Core::Quote {
                    template: template.clone(),
                    holes: (self.seq(&es, owned, live)).into(),
                    body: body.as_ref().map(|b| Box::new(transform_body(&[], b, false, self.modes, &Set::new(), self.ctors, self.results))),
                }
            }
            Core::Let(x, c, v, b) if let_alias(*x, *c, v, &self.class, &self.written).is_some() => {
                // A renaming binds nothing: `x`'s uses are `y`'s.
                let Core::Var(y) = &**v else { unreachable!("a let alias binds a variable") };
                let y = self.resolve(y.0);
                if y != x.0 {
                    self.alias.insert(x.0, y);
                }
                self.go(b, owned, live)
            }
            Core::Let(x, c, v, b) => {
                let mut fb = self.need(b);
                fb.remove(&x.0);
                fb.extend(live.iter().copied());
                let lv: Set = owned.intersection(&fb).copied().collect();
                let v2 = self.go(v, owned, &lv);
                let mut ob = lv;
                if self.counted(x.0) {
                    ob.insert(x.0);
                }
                let b2 = self.go(b, &ob, live);
                Core::Let(*x, *c, Box::new(v2), Box::new(b2))
            }
            Core::If(c, t, f) => {
                let mut nb = self.need(&t.body);
                nb.extend(self.need(&f.body));
                nb.extend(live.iter().copied());
                let after: Set = owned.intersection(&nb).copied().collect();
                let c2 = self.go(c, owned, &after);
                let t2 = self.go(&t.body, &after, live);
                let f2 = self.go(&f.body, &after, live);
                Core::If(
                    Box::new(c2),
                    CBranch(Box::new(crate::core::CBranchInner { weight: t.weight, body: Box::new(t2) })),
                    CBranch(Box::new(crate::core::CBranchInner { weight: f.weight, body: Box::new(f2) })),
                )
            }
            Core::Case { scrut, alts } => {
                if let Core::Var(s) = &**scrut {
                    let s = self.resolve(s.0);
                    return self.case_on(s, alts, owned, live);
                }
                // A computed scrutinee becomes an owned temporary.
                let mut na = live.clone();
                for a in alts {
                    let bound = pat_binders(&a.pat);
                    na.extend(self.need(&a.body).into_iter().filter(|y| !bound.contains(y)));
                }
                let after: Set = owned.intersection(&na).copied().collect();
                let s2 = self.go(scrut, owned, &after);
                let tc = self.scrut_class(scrut, alts);
                let t = self.fresh(tc);
                let mut o2 = after;
                if counted(tc) {
                    o2.insert(t);
                }
                let case = self.case_on(t, alts, &o2, live);
                Core::Let(LocalId(t), tc, Box::new(s2), Box::new(case))
            }
            // A join's parameters are OWNED by its body, exactly as a
            // function's are: every jump hands one reference over per
            // parameter, and the body consumes each exactly once on every
            // path (a jump may enter it more than once, so a body that reads
            // a value it does not own dups it). The continuation runs in the
            // enclosing scope, with the join's binders out of it.
            //
            // A parameter the body only LENDS is a bug, not a fallback: no
            // enclosing code runs after a jump, so there is no place to
            // release it, and the verifier refuses it. `crate::simplify`
            // keeps such a body out of a join (its parameters are the
            // body's own pattern binders, which the jump consumes).
            Core::Join { id, params, body, rest } => {
                let rest = self.go(rest, owned, live);
                let powned: Set = params
                    .iter()
                    .filter(|(x, _)| self.counted(x.0))
                    .map(|(x, _)| x.0)
                    .collect();
                let body = self.go(body, &powned, &Set::new());
                Core::Join {
                    id: *id,
                    params: params.clone(),
                    body: Box::new(body),
                    rest: Box::new(rest),
                }
            }
            // A jump is an owned use of every argument: the join's parameter
            // takes the reference over, and nothing follows the jump.
            Core::Jump { id, args } => {
                let es: Vec<&Core> = args.iter().collect();
                Core::Jump { id: *id, args: self.seq(&es, owned, live) }
            }
            Core::Proj(d, f) => {
                let f = f.clone();
                let class = f.class;
                self.borrowed(d, owned, live, class, move |d| Core::Proj(Box::new(d), f))
            }
            Core::DictProj(d, i, site, class) => {
                let (i, site, class) = (*i, site.clone(), *class);
                self.borrowed(d, owned, live, class, move |d| Core::DictProj(Box::new(d), i, site, class))
            }
            Core::ClosureIs { closure, fn_id, env_len, check_env_len } => {
                let (fn_id, env_len, check_env_len) = (fn_id.clone(), *env_len, *check_env_len);
                self.borrowed(closure, owned, live, Class::Raw, move |c| {
                    Core::ClosureIs { closure: Box::new(c), fn_id, env_len, check_env_len }
                })
            }
            Core::ClosureEnv { closure, index, class, borrowed } => {
                let (index, class, borrowed) = (*index, *class, *borrowed);
                self.borrowed(closure, owned, live, class, move |c| {
                    Core::ClosureEnv { closure: Box::new(c), index, class, borrowed }
                })
            }
            Core::Demand(d, class) => {
                let class = *class;
                self.borrowed(d, owned, live, class, move |d| Core::Demand(Box::new(d), class))
            }
            Core::BoxGet(d, class) => {
                let class = *class;
                self.borrowed(d, owned, live, class, move |d| Core::BoxGet(Box::new(d), class))
            }
            Core::BoxClear(d, class) => {
                let class = *class;
                self.borrowed(d, owned, live, Class::Raw, move |d| Core::BoxClear(Box::new(d), class))
            }
            Core::BoxInit(l, v, class) => {
                let (l, class) = (self.resolve(l.0), *class);
                self.write_through(l, v, owned, live, class, move |v| {
                    Core::BoxInit(LocalId(l), Box::new(v), class)
                })
            }
            Core::LazyInit(l, v) => {
                let l = self.resolve(l.0);
                self.write_through(l, v, owned, live, Class::Raw, move |v| {
                    Core::LazyInit(LocalId(l), Box::new(v))
                })
            }
            Core::RefSet(l, v, payload) => {
                let l = self.resolve(l.0);
                let payload = *payload;
                self.write_through(l, v, owned, live, Class::Raw, move |v| {
                    Core::RefSet(LocalId(l), Box::new(v), payload)
                })
            }
            // Leaves: constants, unit values, allocations, compile-time
            // forms (an input body has no count operations).
            other => other.clone(),
        }
    }

    /// The class of a computed scrutinee's temporary: a constructor
    /// pattern makes it a block; a variable alternative's binder records
    /// it; otherwise the expression's own class where it shows one, else
    /// `Raw` (uncounted, which can only leak).
    fn scrut_class(&self, scrut: &Core, alts: &[CAlt<Core>]) -> Class {
        if let Some(c) = self.expr_class(scrut) {
            return c;
        }
        if alts.iter().any(|a| matches!(a.pat, CPat::Con { .. })) {
            return Class::Obj;
        }
        for a in alts {
            if let CPat::Var(x, _) = &a.pat {
                return self.class_of(x.0);
            }
        }
        self.expr_class(scrut).unwrap_or(Class::Raw)
    }

    #[crate::grows_stack]
    fn expr_class(&self, e: &Core) -> Option<Class> {
        match e {
            Core::Var(x) => Some(self.class_of(self.resolve(x.0))),
            Core::Let(_, _, _, b) => self.expr_class(b),
            other => expr_class_in(other, &self.class),
        }
    }

    /// A saturated direct call of a unit with borrowed parameters `modes`
    /// ([`borrow_modes`]). A variable passed to a borrowed parameter is
    /// only read: it stays owned (or lent) across the evaluation of the
    /// other arguments and the call, and one the caller owns and needs no
    /// more is dropped after the call returns. A borrowed parameter's
    /// computed argument is uncounted by the inference's call-site rule,
    /// so it is evaluated as any other argument.
    #[crate::grows_stack]
    fn borrowing_call(&mut self, head: &Core, args: &[Core], modes: &[bool], owned: &Set, live: &Set) -> Core {
        let lent = |i: usize| {
            modes[i]
                && (matches!(args[i], Core::Var(_))
                    || matches!(&args[i], Core::ClosureEnv { closure, .. } if matches!(&**closure, Core::Var(_))))
        };
        let reads: Set = (0..args.len())
            .filter(|i| lent(*i))
            .filter_map(|i| match &args[i] {
                Core::Var(x) => Some(self.resolve(x.0)),
                Core::ClosureEnv { closure, .. } => match &**closure {
                    Core::Var(x) => Some(self.resolve(x.0)),
                    _ => None,
                },
                _ => None,
            })
            .filter(|x| self.counted(*x))
            .collect();
        let mut keep = live.clone();
        keep.extend(reads.iter().copied());
        let mut es: Vec<&Core> = vec![head];
        es.extend((0..args.len()).filter(|i| !lent(*i)).map(|i| &args[i]));
        let mut vals = self.seq(&es, owned, &keep).into_iter();
        let head = vals.next().expect("the call's head");
        let args: Vec<Core> = (0..args.len())
            .map(|i| match &args[i] {
                Core::Var(x) if lent(i) => Core::Var(LocalId(self.resolve(x.0))),
                Core::ClosureEnv { closure, index, class, .. } if lent(i) => {
                    let Core::Var(x) = &**closure else { unreachable!() };
                    Core::ClosureEnv {
                        closure: Box::new(Core::Var(LocalId(self.resolve(x.0)))),
                        index: *index,
                        class: *class,
                        borrowed: true,
                    }
                }
                _ => vals.next().expect("an owned argument"),
            })
            .collect();
        let mut call = Core::App(Box::new(head), args);
        let drops: Vec<usize> = reads.iter().copied().filter(|x| owned.contains(x) && !live.contains(x)).collect();
        if !drops.is_empty() {
            // Preserve the result's representation across the argument
            // drops. Calling an i128 result Raw would make the emitter
            // insert a box after counting, with no drop for that box.
            let class = match &call {
                Core::App(head, _) => match &**head {
                    Core::Global(id, _) => self.results.get(id.as_str()).copied(),
                    Core::Prim(op) => crate::codegen::prim_result_class(*op),
                    _ => None,
                },
                _ => None,
            }.map(concrete).unwrap_or(Class::Raw);
            let r = self.fresh(class);
            let mut after = Core::Var(LocalId(r));
            for x in drops.into_iter().rev() {
                after = self.rc(true, x, after);
            }
            call = Core::Let(LocalId(r), class, Box::new(call), Box::new(after));
        }
        call
    }

    /// Emit drop-specialization (`Core::Release`) and optional cell reuse for
    /// a `case` arm body where scrutinee `s` is dead.
    #[crate::grows_stack]
    fn emit_release_body(
        &mut self,
        s: usize,
        tag: usize,
        fields: &[LocalId],
        body_in: &Core,
        owned: &Set,
        live: &Set,
    ) -> Core {
        self.emit_release_body_with_sink(s, tag, fields, body_in, owned, live, None)
    }

    #[allow(clippy::too_many_arguments)]
    #[crate::grows_stack]
    fn emit_release_body_with_sink(
        &mut self,
        s: usize,
        tag: usize,
        fields: &[LocalId],
        body_in: &Core,
        owned: &Set,
        live: &Set,
        sink: Option<(usize, usize, &[LocalId])>,
    ) -> Core {
        let nb = self.need(body_in);
        let used: Vec<usize> =
            fields.iter().map(|x| x.0).filter(|x| self.counted(*x) && nb.contains(x)).collect();
        let mut o = owned.clone();
        o.remove(&s);
        o.extend(used.iter().copied());
        let body = match sink {
            Some((sk_s, sk_tag, sk_fields)) => {
                self.sink_release_branch(sk_s, sk_tag, sk_fields, body_in, &o, live)
            }
            None => self.go(body_in, &o, live),
        };
        let with_class = |x: usize| (LocalId(x), self.class_of(x));
        let moved = used.iter().map(|x| with_class(*x)).collect();
        let rest = fields
            .iter()
            .map(|x| x.0)
            .filter(|x| self.counted(*x) && !used.contains(x))
            .map(with_class)
            .collect();
        let layout = ReuseLayout::of(fields.len(), fields.iter().map(|x| self.class_of(x.0)));
        let found = insert_reuse(&body, self.next, layout, tag, fields, false, self.ctors)
            .or_else(|| insert_reuse(&body, self.next, layout, tag, fields, true, self.ctors));
        match found {
            Some(body) => {
                let token = self.fresh(Class::Raw);
                Core::Release(Box::new(crate::core::CoreRelease {
                    block: LocalId(s),
                    moved,
                    rest,
                    token: Some(LocalId(token)),
                    body: Box::new(body),
                }))
            }
            None => {
                let token = self.fresh(Class::Raw);
                match branch_reuse(&body, token, layout, tag, fields, self.ctors) {
                    Some(body) => Core::Release(Box::new(crate::core::CoreRelease {
                        block: LocalId(s),
                        moved,
                        rest,
                        token: Some(LocalId(token)),
                        body: Box::new(body),
                    })),
                    None => Core::Release(Box::new(crate::core::CoreRelease {
                        block: LocalId(s),
                        moved,
                        rest,
                        token: None,
                        body: Box::new(body),
                    })),
                }
            }
        }
    }

    /// Whether `body` is a branch/let/case spine where scrutinee `s` stays dead
    /// on at least one reachable branch (allowing `Core::Release` to sink there
    /// while leaving `else s` branches free of premature field dups; Lorenzen
    /// & Leijen, "Reference Counting with Frame Limited Reuse", ICFP 2022).
    #[crate::grows_stack]
    fn can_sink_release(&mut self, s: usize, fields: &[LocalId], body: &Core) -> bool {
        match body {
            Core::If(c, t, f) => {
                if self.need(c).contains(&s) {
                    return false;
                }
                !self.need(&t.body).contains(&s)
                    || !self.need(&f.body).contains(&s)
                    || self.can_sink_release(s, fields, &t.body)
                    || self.can_sink_release(s, fields, &f.body)
            }
            Core::Case { scrut, alts } => {
                // Do not sink past a match on a bare borrowed field of `s`:
                // its inner pattern binders would inherit `s` as an ancestor
                // and lose liveness if `s` is dropped before they are dupped.
                if let Core::Var(c) = &**scrut {
                    let c = self.resolve(c.0);
                    if fields.iter().any(|f| f.0 == c) {
                        return false;
                    }
                }
                !alts.is_empty()
                    && !self.need(scrut).contains(&s)
                    && alts.iter().any(|a| {
                        !pat_binders(&a.pat).contains(&s)
                            && (!self.need(&a.body).contains(&s)
                                || self.can_sink_release(s, fields, &a.body))
                    })
            }
            Core::Let(x, c, v, b) => {
                x.0 != s
                    && let_alias(*x, *c, v, &self.class, &self.written).is_none()
                    && !self.need(v).contains(&s)
                    && self.can_sink_release(s, fields, b)
            }
            _ => false,
        }
    }

    #[crate::grows_stack]
    fn sink_release_branch(
        &mut self,
        s: usize,
        tag: usize,
        fields: &[LocalId],
        br: &Core,
        after: &Set,
        live: &Set,
    ) -> Core {
        let br_need = self.need(br);
        if !br_need.contains(&s) {
            let mut bound_fields = Set::new();
            crate::core::walk_locals(br, &mut |l| {
                bound_fields.insert(l.0);
            });
            let reads_fields = fields.iter().any(|x| bound_fields.contains(&x.0));
            if reads_fields {
                self.emit_release_body(s, tag, fields, br, after, live)
            } else {
                self.go(br, after, live)
            }
        } else if self.can_sink_release(s, fields, br) {
            let mut need = br_need;
            need.extend(live.iter().copied());
            let kept: Set = after.intersection(&need).copied().collect();
            let dead: Vec<usize> = after.difference(&need).copied().collect();
            let mut body = self.sink_release_body(s, tag, fields, br, &kept, live);
            for x in dead.into_iter().rev() {
                body = self.rc(true, x, body);
            }
            body
        } else {
            let used: Vec<usize> =
                fields.iter().map(|x| x.0).filter(|x| self.counted(*x) && br_need.contains(x)).collect();
            let mut o = after.clone();
            o.extend(used.iter().copied());
            let mut body = self.go(br, &o, live);
            for x in used.into_iter().rev() {
                body = self.rc(false, x, body);
            }
            body
        }
    }

    #[crate::grows_stack]
    fn sink_release_body(
        &mut self,
        s: usize,
        tag: usize,
        fields: &[LocalId],
        body: &Core,
        owned: &Set,
        live: &Set,
    ) -> Core {
        match body {
            Core::If(c, t, f) => {
                let mut nb = self.need(&t.body);
                nb.extend(self.need(&f.body));
                nb.extend(live.iter().copied());
                nb.insert(s);
                let after: Set = owned.intersection(&nb).copied().collect();
                let c2 = self.go(c, owned, &after);
                let t2 = self.sink_release_branch(s, tag, fields, &t.body, &after, live);
                let f2 = self.sink_release_branch(s, tag, fields, &f.body, &after, live);
                Core::If(
                    Box::new(c2),
                    CBranch(Box::new(crate::core::CBranchInner { weight: t.weight, body: Box::new(t2) })),
                    CBranch(Box::new(crate::core::CBranchInner { weight: f.weight, body: Box::new(f2) })),
                )
            }
            Core::Case { scrut, alts } => {
                if let Core::Var(c) = &**scrut {
                    let c = self.resolve(c.0);
                    return self.case_on_with_sink(c, alts, owned, live, Some((s, tag, fields)));
                }
                let mut na = live.clone();
                na.insert(s);
                for a in alts {
                    let bound = pat_binders(&a.pat);
                    na.extend(self.need(&a.body).into_iter().filter(|y| !bound.contains(y)));
                }
                let after: Set = owned.intersection(&na).copied().collect();
                let s2 = self.go(scrut, owned, &after);
                let tc = self.scrut_class(scrut, alts);
                let t = self.fresh(tc);
                let mut o2 = after;
                if counted(tc) {
                    o2.insert(t);
                }
                let case = self.case_on_with_sink(t, alts, &o2, live, Some((s, tag, fields)));
                Core::Let(LocalId(t), tc, Box::new(s2), Box::new(case))
            }
            Core::Let(x, c, v, b) => {
                let mut fb = self.need(b);
                fb.remove(&x.0);
                fb.extend(live.iter().copied());
                fb.insert(s);
                let lv: Set = owned.intersection(&fb).copied().collect();
                let v2 = self.go(v, owned, &lv);
                let mut ob = lv;
                if self.counted(x.0) {
                    ob.insert(x.0);
                }
                let b2 = self.sink_release_body(s, tag, fields, b, &ob, live);
                Core::Let(*x, *c, Box::new(v2), Box::new(b2))
            }
            _ => unreachable!("sink_release_body called on non-sinkable node"),
        }
    }

    /// The alternatives of a `case` on the owned-or-raw binder `s`.
    #[crate::grows_stack]
    fn case_on(&mut self, s: usize, alts: &[CAlt<Core>], owned: &Set, live: &Set) -> Core {
        self.case_on_with_sink(s, alts, owned, live, None)
    }

    #[crate::grows_stack]
    fn case_on_with_sink(
        &mut self,
        s: usize,
        alts: &[CAlt<Core>],
        owned: &Set,
        live: &Set,
        sink: Option<(usize, usize, &[LocalId])>,
    ) -> Core {
        let mut out = Vec::with_capacity(alts.len());
        for a in alts {
            let eval_arm = |this: &mut Self, br: &Core, arm_owned: &Set| -> Core {
                match sink {
                    Some((sk_s, sk_tag, sk_fields)) => {
                        this.sink_release_branch(sk_s, sk_tag, sk_fields, br, arm_owned, live)
                    }
                    None => this.go(br, arm_owned, live),
                }
            };
            let body = match &a.pat {
                CPat::Con { tag, fields, .. } => {
                    let nb = self.need(&a.body);
                    // The arm reads the block whenever it uses any of its
                    // fields, counted or not: an `I64` field is read
                    // through the block just as an `Obj` one is, and an arm
                    // that reads only scalars is exactly the shape whose
                    // rebuild can take the cell. `moved` still carries only
                    // the counted fields, because only those hand a
                    // reference over.
                    let mut bound_fields = Set::new();
                    crate::core::walk_locals(&a.body, &mut |l| {
                        bound_fields.insert(l.0);
                    });
                    let reads_fields = fields.iter().any(|x| bound_fields.contains(&x.0));
                    let used: Vec<usize> =
                        fields.iter().map(|x| x.0).filter(|x| self.counted(*x) && nb.contains(x)).collect();
                    if self.specialize
                        && reads_fields
                        && self.class_of(s) == Class::Obj
                        && owned.contains(&s)
                        && !live.contains(&s)
                        && !nb.contains(&s)
                    {
                        self.emit_release_body_with_sink(s, *tag, fields, &a.body, owned, live, sink)
                    } else if self.specialize
                        && sink.is_none()
                        && reads_fields
                        && self.class_of(s) == Class::Obj
                        && owned.contains(&s)
                        && !live.contains(&s)
                        && self.can_sink_release(s, fields, &a.body)
                    {
                        // The scrutinee is live on at least one branch (e.g. a
                        // cold `else s` return), but dead on sibling branches.
                        // Keep `s` alive through conditions/lets without
                        // prematurely dupping fields, and sink `Core::Release`
                        // (unique move/reuse) into every branch where `s` dies.
                        self.sink_release_body(s, *tag, fields, &a.body, owned, live)
                    } else if self.counted(s) && !owned.contains(&s) {
                        // A borrowed scrutinee (a borrowed parameter, or a
                        // field of one) lives for the whole call, so its
                        // fields stay borrowed: an owned use dups one there.
                        eval_arm(self, &a.body, owned)
                    } else {
                        let mut o = owned.clone();
                        o.extend(used.iter().copied());
                        // The scrutinee's drop (when the body leaves it dead)
                        // sits inside, after the field dups.
                        let mut body = eval_arm(self, &a.body, &o);
                        for x in used.into_iter().rev() {
                            body = self.rc(false, x, body);
                        }
                        body
                    }
                }
                CPat::Var(x, _) => {
                    let x = x.0;
                    let nb = self.need(&a.body);
                    if !self.counted(x) || !nb.contains(&x) {
                        eval_arm(self, &a.body, owned)
                    } else if self.counted(s)
                        && self.class_of(s) == self.class_of(x)
                        && !owned.contains(&s)
                        && !self.written.contains(&x)
                    {
                        // A variable pattern is the scrutinee itself. Keep
                        // the borrowed name, as for a let alias, and acquire
                        // a reference only at an owned use in the body.
                        self.alias.insert(x, s);
                        let body = eval_arm(self, &a.body, owned);
                        self.alias.remove(&x);
                        body
                    } else if self.counted(s)
                        && self.class_of(s) == self.class_of(x)
                        && owned.contains(&s)
                        && !live.contains(&s)
                        && !nb.contains(&s)
                    {
                        // The body never reads the scrutinee: its
                        // reference becomes the binder's.
                        self.alias.insert(x, s);
                        let body = eval_arm(self, &a.body, owned);
                        self.alias.remove(&x);
                        body
                    } else {
                        let mut o = owned.clone();
                        o.insert(x);
                        let body = eval_arm(self, &a.body, &o);
                        self.rc(false, x, body)
                    }
                }
                CPat::Wild => eval_arm(self, &a.body, owned),
            };
            out.push(CAlt { pat: a.pat.clone(), weight: a.weight, body: Box::new(body) });
        }
        Core::Case { scrut: Box::new(Core::Var(LocalId(s))), alts: out }
    }

    /// A node that reads its container `d` (borrowed) and yields an owned
    /// result of class `class` (code generation dups the loaded word).
    #[crate::grows_stack]
    fn borrowed(
        &mut self,
        d: &Core,
        owned: &Set,
        live: &Set,
        class: Class,
        make: impl FnOnce(Core) -> Core,
    ) -> Core {
        let class = concrete(class);
        match d {
            Core::Var(r) => {
                let r = self.resolve(r.0);
                let node = make(Core::Var(LocalId(r)));
                if self.counted(r) && owned.contains(&r) && !live.contains(&r) {
                    // The container's last use: release it once the
                    // result holds its own reference.
                    let t = self.fresh(class);
                    Core::Let(LocalId(t), class, Box::new(node), Box::new(self.rc(true, r, Core::Var(LocalId(t)))))
                } else {
                    node
                }
            }
            _ => {
                // A computed container: an owned temporary (of its own
                // class; a block unless the expression says otherwise),
                // released after the read.
                let cc = self.expr_class(d).unwrap_or(Class::Obj);
                let d2 = self.go(d, owned, live);
                let tmp = self.fresh(cc);
                let node = make(Core::Var(LocalId(tmp)));
                let inner = if counted(cc) {
                    let t = self.fresh(class);
                    Core::Let(LocalId(t), class, Box::new(node), Box::new(self.rc(true, tmp, Core::Var(LocalId(t)))))
                } else {
                    node
                };
                Core::Let(LocalId(tmp), cc, Box::new(d2), Box::new(inner))
            }
        }
    }

    /// A node that writes through the binder `l` (borrowed) after
    /// evaluating `v` (owned). Keep the cell live while `v` runs, even if
    /// the write is the last use of the cell.
    #[allow(clippy::too_many_arguments)]
    #[crate::grows_stack]
    fn write_through(
        &mut self,
        l: usize,
        v: &Core,
        owned: &Set,
        live: &Set,
        class: Class,
        make: impl FnOnce(Core) -> Core,
    ) -> Core {
        let mut keep = live.clone();
        keep.insert(l);
        let lv: Set = owned.intersection(&keep).copied().collect();
        let v2 = self.go(v, owned, &lv);
        let node = make(v2);
        let holds = self.counted(l) && owned.contains(&l);
        if holds && !live.contains(&l) {
            let class = concrete(class);
            let t = self.fresh(class);
            Core::Let(LocalId(t), class, Box::new(node), Box::new(self.rc(true, l, Core::Var(LocalId(t)))))
        } else {
            node
        }
    }
}

fn pat_binders(p: &CPat) -> Vec<usize> {
    match p {
        CPat::Var(x, _) => vec![x.0],
        CPat::Con { fields, .. } => fields.iter().map(|x| x.0).collect(),
        CPat::Wild => Vec::new(),
    }
}

// ------------------------------------------------------------ the verifier

/// Re-derive the ownership of a transformed body: every counted binder
/// starts with the references its binding gives it (one for a parameter,
/// a `let`; none for a pattern binder, which borrows from
/// its live scrutinee until a `Dup`), an owned use or `Drop` takes one, a
/// `Dup` adds one, a borrowed read needs one, and every path that returns
/// ends with none held.
#[crate::grows_stack]
pub fn verify(f: &FnDef, body: &Core, modes: &Modes, borrowed: &Set) -> Result<(), String> {
    verify_body(&param_classes(f), body, modes, borrowed, None, None)
}

/// [`verify`] for a body whose parameters have the classes `params`, of
/// which those in `lent` are borrowed: alive throughout, holding no
/// reference of their own.
#[crate::grows_stack]
fn verify_body(
    params: &[Class],
    body: &Core,
    modes: &Modes,
    lent: &Set,
    globals: Option<&HashMap<&str, &FnDef>>,
    imported_units: Option<&std::collections::BTreeMap<String, crate::core::ImportedUnitAbi>>,
) -> Result<(), String> {
    let class = binder_classes(params, body);
    let mut st = State { cnt: HashMap::new(), parent: HashMap::new() };
    for i in 0..params.len() {
        if class.get(&i).copied().is_some_and(counted) && !lent.contains(&i) {
            st.cnt.insert(i, 1);
        }
    }
    let mut v = Verifier { class, modes, lent: lent.clone(), globals, imported_units };
    if v.value(body, &mut st)? {
        v.ended(&st)?;
    }
    Ok(())
}

#[derive(Clone, PartialEq, Eq)]
struct State {
    cnt: HashMap<usize, i64>,
    /// A pattern binder's scrutinee: it may be dupped while that lives.
    parent: HashMap<usize, usize>,
}

struct Verifier<'m, 'g, 'p> {
    class: HashMap<usize, Class>,
    modes: &'m Modes,
    /// Borrowed parameters.
    lent: Set,
    globals: Option<&'g HashMap<&'p str, &'p FnDef>>,
    imported_units: Option<&'p std::collections::BTreeMap<String, crate::core::ImportedUnitAbi>>,
}

impl Verifier<'_, '_, '_> {
    /// Independent of argument naming: a borrowed computed result may
    /// remain anonymous only when it owns no reference. Static closures
    /// and constructor words are immortal; a zero-arity global executes.
    #[crate::grows_stack]
    fn safe_borrow_argument(&self, head: &Core, index: usize, arg: &Core) -> bool {
        let globals = self.globals.expect("program verification has unit metadata");
        let raw = |class: Class| matches!(class, Class::Raw | Class::Wide | Class::Val { .. });
        let arity_of = |name: &str| {
            globals
                .get(name)
                .map(|f| f.arity())
                .or_else(|| self.imported_units.and_then(|m| m.get(name).map(|u| u.params.len())))
        };
        let result = |name: &str| {
            globals
                .get(name)
                .and_then(|f| f.repr.result)
                .or_else(|| self.imported_units.and_then(|m| m.get(name).and_then(|u| u.result)))
        };
        let param_class = |name: &str, idx: usize| {
            globals
                .get(name)
                .and_then(|f| f.repr.params.get(idx).copied())
                .or_else(|| {
                    self.imported_units
                        .and_then(|m| m.get(name).and_then(|u| u.params.get(idx).copied()))
                })
        };
        match arg {
            // A count operation in front of the result does not change what
            // the result owns: a value read from a block that is then dropped.
            Core::Let(_, _, _, body) | Core::Dup(_, _, body) | Core::Drop(_, _, body) => {
                return self.safe_borrow_argument(head, index, body)
            }
            Core::Release(rel) => return self.safe_borrow_argument(head, index, &rel.body),
            Core::If(_, yes, no) => return self.safe_borrow_argument(head, index, &yes.body)
                && self.safe_borrow_argument(head, index, &no.body),
            Core::Case { alts, .. } => return alts.iter()
                .all(|a| self.safe_borrow_argument(head, index, &a.body)),
            _ => {}
        }
        let immortal = match arg {
            Core::Int(_) | Core::Bool(_) | Core::Unit | Core::ConstSym(_) | Core::ConstString { .. }
            | Core::Ctor(..) => true,
            Core::Global(g, _) => arity_of(&g.symbol()).is_some_and(|a| a > 0),
            Core::Prim(op) => op.arity() > 0,
            Core::ConstBig { digits, .. } => digits.parse::<i64>()
                .is_ok_and(|v| v.unsigned_abs() < 1 << 29),
            _ => false,
        };
        if immortal { return true; }
        let class = match arg {
            Core::Var(x) => self.class.get(&x.0).copied(),
            Core::Global(g, _) => result(&g.symbol()),
            Core::Prim(op) => crate::codegen::prim_result_class(*op),
            Core::App(h, args) => match &**h {
                Core::Global(g, _) if arity_of(&g.symbol()).is_some_and(|a| a == args.len()) => result(&g.symbol()),
                Core::Prim(op) if op.arity() == args.len() => crate::codegen::prim_result_class(*op),
                Core::Ctor(..) => Some(Class::Obj),
                _ => None,
            },
            Core::ConstBytes(_) | Core::ConstString { .. } | Core::Lam { .. }
            | Core::InstDict(..) | Core::BoxAlloc | Core::LazyAlloc => Some(Class::Obj),
            Core::ConstBig { .. } => Some(Class::TObj),
            Core::Proj(_, access) => Some(access.class),
            Core::DictProj(_, _, _, c)
            | Core::ClosureEnv { class: c, .. }
            | Core::Demand(_, c)
            | Core::BoxGet(_, c)
            | Core::BoxInit(_, _, c) => Some(*c),
            Core::ClosureIs { .. }
            | Core::RefSet(..)
            | Core::LazyInit(..)
            | Core::BoxClear(..)
            | Core::Fault
            | Core::EvAllocEntry
            | Core::Bubble => Some(Class::Raw),
            Core::Zero(c) => Some(*c),
            _ => None,
        };
        if let Some(c) = class { return raw(c); }
        // A typed raw parameter also proves the result of a computed
        // application raw when its head does not expose a result class.
        match head {
            Core::Global(g, _) => param_class(&g.symbol(), index).is_some_and(raw),
            Core::Prim(op) => crate::codegen::prim_param_classes(*op).get(index).copied().is_some_and(raw),
            _ => false,
        }
    }

    fn counted(&self, x: usize) -> bool {
        self.class.get(&x).copied().is_some_and(counted)
    }

    #[crate::grows_stack]
    fn alive(&self, st: &State, x: usize) -> bool {
        if self.lent.contains(&x) || st.cnt.get(&x).copied().unwrap_or(0) > 0 {
            return true;
        }
        match st.parent.get(&x) {
            Some(p) => self.alive(st, *p),
            None => false,
        }
    }

    fn take(&self, st: &mut State, x: usize, what: &str) -> Result<(), String> {
        if !self.counted(x) {
            return Ok(());
        }
        let n = st.cnt.entry(x).or_insert(0);
        if *n < 1 {
            return Err(format!("{what} of v{x}, which holds no reference here"));
        }
        *n -= 1;
        Ok(())
    }

    fn read(&self, st: &State, x: usize) -> Result<(), String> {
        if self.counted(x) && !self.alive(st, x) {
            return Err(format!("borrowed read of v{x}, which is not alive here"));
        }
        Ok(())
    }

    fn ended(&self, st: &State) -> Result<(), String> {
        let mut held: Vec<(usize, i64)> = st.cnt.iter().filter(|(_, n)| **n != 0).map(|(x, n)| (*x, *n)).collect();
        held.sort();
        match held.first() {
            None => Ok(()),
            Some((x, n)) => Err(format!("a returning path still holds {n} reference(s) to v{x}")),
        }
    }

    /// Branches from one state: every branch that returns normally must
    /// leave the same holdings. `Ok(false)` when none returns.
    fn join(&self, st: &mut State, outs: Vec<State>) -> Result<bool, String> {
        let mut it = outs.into_iter();
        let Some(first) = it.next() else {
            return Ok(false);
        };
        let norm = |s: &State| -> Vec<(usize, i64)> {
            let mut v: Vec<(usize, i64)> = s.cnt.iter().filter(|(_, n)| **n != 0).map(|(x, n)| (*x, *n)).collect();
            v.sort();
            v
        };
        let want = norm(&first);
        for s in it {
            if norm(&s) != want {
                return Err(format!("branches disagree on held references: {want:?} versus {:?}", norm(&s)));
            }
        }
        st.cnt = first.cnt;
        Ok(true)
    }

    /// Evaluate `e` for its owned value; `Ok(false)` when it never
    /// returns (the fault path).
    #[crate::grows_stack]
    fn value(&mut self, e: &Core, st: &mut State) -> Result<bool, String> {
        match e {
            Core::Fault => Ok(false),
            Core::Bubble => {
                if let Some((&x, &n)) = st.cnt.iter().find(|(_, n)| **n > 0) {
                    return Err(format!("bubble leaks v{x} (count {n})"));
                }
                Ok(false)
            }
            Core::EvAllocEntry | Core::Zero(_) => Ok(true),
            Core::Var(x) => {
                self.take(st, x.0, "owned use")?;
                Ok(true)
            }
            Core::Dup(x, _, b) => {
                if self.counted(x.0) {
                    if !self.alive(st, x.0) {
                        return Err(format!("dup of v{}, which is not alive here", x.0));
                    }
                    *st.cnt.entry(x.0).or_insert(0) += 1;
                }
                self.value(b, st)
            }
            Core::Drop(x, _, b) => {
                self.take(st, x.0, "drop")?;
                self.value(b, st)
            }
            Core::Release(rel) => {
                let crate::core::CoreRelease { block, moved, body, ..  } = &**rel;
                // The moved fields are read through the block before it
                // is released, and each ends with its own reference.
                for (m, _) in moved {
                    if self.counted(m.0) && !self.alive(st, m.0) {
                        return Err(format!("release moves v{}, which is not alive here", m.0));
                    }
                }
                self.take(st, block.0, "release")?;
                for (m, _) in moved {
                    if self.counted(m.0) {
                        *st.cnt.entry(m.0).or_insert(0) += 1;
                    }
                }
                self.value(body, st)
            }
            Core::Let(x, _, v, b) => {
                if !self.value(v, st)? {
                    return Ok(false);
                }
                if self.counted(x.0) {
                    st.cnt.insert(x.0, 1);
                    st.parent.remove(&x.0);
                }
                self.value(b, st)
            }
            Core::App(f, args) => {
                if !self.value(f, st)? {
                    return Ok(false);
                }
                let modes = callee_modes(self.modes, f, args.len());
                let Some(modes) = modes else {
                    return self.all(args, st);
                };
                // A variable passed to a borrowed parameter is read when
                // the call is made, after every argument.
                let mut reads = Vec::new();
                for (i, a) in args.iter().enumerate() {
                    match a {
                        Core::Var(x) if modes[i] => reads.push(x.0),
                        Core::ClosureEnv { closure, borrowed: true, .. } if modes[i] => {
                            let Core::Var(x) = &**closure else {
                                return Err(format!("borrowed closure-env on non-variable closure: {}", short(a)));
                            };
                            reads.push(x.0);
                        }
                        _ => {
                            if matches!(a, Core::ClosureEnv { borrowed: true, .. }) {
                                return Err(format!("borrowed closure-env in owned argument {}: {}", i + 1, short(a)));
                            }
                            if modes[i] && self.globals.is_some() && !self.safe_borrow_argument(f, i, a) {
                                return Err(format!("unbound owned argument {} to a borrowed parameter: {}", i + 1, short(a)));
                            }
                            if !self.value(a, st)? {
                                return Ok(false);
                            }
                        }
                    }
                }
                for x in reads {
                    self.read(st, x)?;
                }
                Ok(true)
            }
            Core::Lam { env: args, .. } | Core::InstDict(_, args, _) => self.all(args, st),
            // A reuse stores one owned reference per argument into the
            // cell, exactly as a constructor allocation does. Its token is
            // a `Raw` word the enclosing `Release` bound, so there is no
            // reference to account for.
            Core::Reuse { args, .. } => self.all(args, st),
            Core::Quote { holes, body, .. } => {
                if let Some(b) = body {
                    verify_body(&[], b, self.modes, &Set::new(), self.globals, self.imported_units)
                        .map_err(|m| format!("in a quotation body: {m}"))?;
                }
                self.all(holes, st)
            }
            Core::If(c, t, f) => {
                if !self.value(c, st)? {
                    return Ok(false);
                }
                let mut outs = Vec::new();
                for b in [&t.body, &f.body] {
                    let mut s = st.clone();
                    if self.value(b, &mut s)? {
                        outs.push(s);
                    }
                }
                self.join(st, outs)
            }
            Core::Case { scrut, alts } => {
                let s = match &**scrut {
                    Core::Var(s) => {
                        self.read(st, s.0)?;
                        s.0
                    }
                    _ => return Err("a case on a computed scrutinee (it must be bound first)".into()),
                };
                let mut outs = Vec::new();
                for a in alts {
                    let mut st2 = st.clone();
                    for x in pat_binders(&a.pat) {
                        if self.counted(x) {
                            st2.cnt.insert(x, 0);
                            st2.parent.insert(x, s);
                        }
                    }
                    if self.value(&a.body, &mut st2)? {
                        for x in pat_binders(&a.pat) {
                            st2.parent.remove(&x);
                        }
                        outs.push(st2);
                    }
                }
                self.join(st, outs)
            }
            Core::ClosureEnv { closure: d, borrowed, .. } => {
                if *borrowed {
                    return Err("borrowed closure-env outside a borrowed call argument".into());
                }
                match &**d {
                    Core::Var(r) => {
                        self.read(st, r.0)?;
                        Ok(true)
                    }
                    other => {
                        Err(format!("a projection from an unbound container {}", short(other)))
                    }
                }
            }
            Core::Proj(d, _)
            | Core::DictProj(d, ..)
            | Core::ClosureIs { closure: d, .. }
            | Core::Demand(d, _)
            | Core::BoxGet(d, _)
            | Core::BoxClear(d, _) => match &**d {
                Core::Var(r) => {
                    self.read(st, r.0)?;
                    Ok(true)
                }
                other => {
                    // A container read twice over (`Proj (Proj r i) j`)
                    // is never produced: each computed container is
                    // bound.
                    Err(format!("a projection from an unbound container {}", short(other)))
                }
            },
            Core::BoxInit(l, v, _) | Core::LazyInit(l, v) | Core::RefSet(l, v, _) => {
                if !self.value(v, st)? {
                    return Ok(false);
                }
                self.read(st, l.0)?;
                Ok(true)
            }
            Core::Join { id, params, body, rest } => {
                // The body is a code block of its own entry: one reference
                // per counted parameter, and it must consume each on every
                // path while leaving the enclosing holdings as it found them
                // (it may dup them, never take them).
                let mut s = st.clone();
                for (x, _) in params {
                    if self.counted(x.0) {
                        s.cnt.insert(x.0, 1);
                        s.parent.remove(&x.0);
                    }
                }
                if self.value(body, &mut s)? {
                    for (x, _) in params {
                        if self.counted(x.0) && s.cnt.get(&x.0).copied().unwrap_or(0) != 0 {
                            return Err(format!(
                                "join j{} leaves its parameter v{} unconsumed on a path",
                                id.0, x.0
                            ));
                        }
                    }
                    let norm = |state: &State, skip: &[(LocalId, Class)]| -> Vec<(usize, i64)> {
                        let mut v: Vec<(usize, i64)> = state
                            .cnt
                            .iter()
                            .filter(|(x, n)| **n != 0 && !skip.iter().any(|(p, _)| p.0 == **x))
                            .map(|(x, n)| (*x, *n))
                            .collect();
                        v.sort();
                        v
                    };
                    let after = norm(&s, params);
                    let before = norm(st, &[]);
                    if after != before {
                        return Err(format!(
                            "join j{}'s body changes the enclosing holdings: {before:?} to {after:?}",
                            id.0
                        ));
                    }
                }
                self.value(rest, st)
            }
            Core::Jump { args, .. } => {
                // A jump hands one owned reference per argument over and
                // never returns to this block.
                if !self.all(args, st)? {
                    return Ok(false);
                }
                Ok(false)
            }
            _ => Ok(true),
        }
    }

    #[crate::grows_stack]
    fn all(&mut self, es: &[Core], st: &mut State) -> Result<bool, String> {
        for a in es {
            if !self.value(a, st)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

fn short(e: &Core) -> String {
    let s = format!("{e:?}");
    s.chars().take(80).collect()
}

/// The class of `e`'s value when its form fixes it, binders by `classes`.
/// Bind the computed arguments of every saturated direct call to locals,
/// left to right, before borrow inference runs.
///
/// A callee's parameter is lent only while every caller passes it a local
/// (`call_sites`): a computed argument (`f (g x)`) is an owned temporary the
/// callee would have to release, so one such call site withdrew the lent
/// mode for every caller of the unit. That made the common shapes owned
/// everywhere: `natCmp (slots-read s i) x` cost a dup before and a drop
/// inside every comparison, and the drops in turn made `natCmp` too large
/// for clang to inline. Named first, the temporary is an ordinary local:
/// the callee borrows it, and the caller releases it after the call.
///
/// Evaluation order is kept: an argument is named only when every computed
/// argument before it is named too, so the arguments still run left to
/// right. An argument whose class is not known is left in place, and with
/// it every argument after it. Values (locals, immediate constants and
/// static closures of positive-arity units) need no name.
#[crate::grows_stack]
fn name_call_arguments(program: &mut Program) {
    let mut results: HashMap<String, Class> = program
        .imported_units
        .iter()
        .filter_map(|(k, u)| u.result.map(|c| (k.clone(), c)))
        .filter(|(_, c)| !c.is_param())
        .collect();
    for f in &program.fns {
        if let Some(c) = f.repr.result {
            if !c.is_param() {
                results.insert(f.id.to_string(), c);
            }
        }
    }
    let mut arity: HashMap<String, usize> = program
        .imported_units
        .iter()
        .map(|(k, u)| (k.clone(), u.params.len()))
        .collect();
    for f in &program.fns {
        arity.insert(f.id.to_string(), f.params.len());
    }
    // A saturated call's argument has the callee's parameter class, which
    // names an argument whose own form does not fix one. A callee with
    // fixed modes (another object's unit) needs that: no call here can
    // withdraw its lent mode, so every counted computed argument must
    // reach it as a local the caller releases.
    let mut params: HashMap<String, Vec<Class>> = program
        .imported_units
        .iter()
        .map(|(k, u)| (k.clone(), u.params.clone()))
        .collect();
    for f in &program.fns {
        if f.ctor.is_none() {
            params.insert(f.id.to_string(), f.repr.params.clone());
        }
    }
    let cx = Callees { results: &results, arity: &arity, params: &params };
    let process = |f: &mut crate::core::FnDef| {
        if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body {
            return;
        }
        let mut next = max_local_in(&f.body).max(f.params.len()) + 1;
        let mut classes: HashMap<usize, Class> = HashMap::new();
        name_args_in(&mut f.body, &cx, &mut classes, &mut next);
    };
    #[cfg(not(target_os = "wasi"))]
    {
        use rayon::prelude::*;
        program.fns.par_iter_mut().for_each(process);
    }
    #[cfg(target_os = "wasi")]
    for f in program.fns.iter_mut() {
        process(f);
    }
}

fn max_local_in(e: &Core) -> usize {
    let mut most = 0;
    crate::core::walk_locals(e, &mut |l| most = most.max(l.0));
    most
}

/// Whether an argument needs no name: evaluating it is free and repeatable.
fn trivial_argument(e: &Core, cx: &Callees<'_>) -> bool {
    matches!(
        e,
        // String literals are immortal static blocks. Keep their addresses
        // available to constant initializers, including the trace site table.
        Core::Var(_) | Core::Int(_) | Core::Bool(_) | Core::Unit | Core::ConstSym(_)
            | Core::ConstString { .. } | Core::Prim(_) | Core::Ctor(..)
    ) || matches!(e, Core::Global(g, _) if cx.arity.get(g.as_str()).is_some_and(|n| *n > 0))
        || small_literal(e)
}

/// A `Nat`/`Int` literal that is an immediate word on every target (code
/// generation's `immediate_word` keeps 30 bits plus the tag even on a
/// 32-bit word), so it needs no allocation and no count.
fn small_literal(e: &Core) -> bool {
    matches!(e, Core::ConstBig { digits, .. } if digits.parse::<i64>().is_ok_and(|v| v.unsigned_abs() < 1 << 29))
}

/// The class of a computed argument, when it is known. Only a saturated
/// call has its callee's result class: fewer arguments build a closure, an
/// `Obj`, and more apply the result, whose class is not known here.
#[crate::grows_stack]
fn argument_class(e: &Core, cx: &Callees<'_>, classes: &HashMap<usize, Class>) -> Option<Class> {
    let applied = |given: usize, arity: usize, result: Option<Class>| match given.cmp(&arity) {
        std::cmp::Ordering::Equal => result,
        std::cmp::Ordering::Less => Some(Class::Obj),
        std::cmp::Ordering::Greater => None,
    };
    match e {
        // A nested call can already have its own argument temporaries.
        // Look through them with the same result and arity information.
        Core::Let(_, _, _, body) => argument_class(body, cx, classes),
        // A positive-arity global is a static closure; a zero-arity
        // global executes its thunk and owns the resulting value.
        Core::Global(g, _) => cx.arity.get(g.as_str()).and_then(|a| {
            if *a == 0 { cx.results.get(g.as_str()).copied() } else { Some(Class::Obj) }
        }),
        Core::App(head, args) => match &**head {
            Core::Global(g, _) => cx.arity.get(g.as_str()).and_then(|a| applied(args.len(), *a, cx.results.get(g.as_str()).copied())),
            Core::Prim(op) => applied(args.len(), op.arity(), crate::codegen::prim_result_class(*op).filter(|c| !matches!(c, Class::Param(_)))),
            Core::Ctor(..) => Some(Class::Obj),
            _ => None,
        },
        other => expr_class_in(other, classes).filter(|c| !matches!(c, Class::Param(_))),
    }
}

/// What the argument naming reads about the program's units.
struct Callees<'a> {
    results: &'a HashMap<String, Class>,
    arity: &'a HashMap<String, usize>,
    params: &'a HashMap<String, Vec<Class>>,
}

#[crate::grows_stack]
fn name_args_in(e: &mut Core, cx: &Callees<'_>, classes: &mut HashMap<usize, Class>, next: &mut usize) {
    if let Core::Let(l, c, _, _) = e {
        classes.insert(l.0, *c);
    }
    // child_slots deliberately excludes the application head. It can
    // itself compute a borrowed call, whose temporaries need names too.
    if let Core::App(head, _) = e {
        name_args_in(head, cx, classes, next);
    }
    for k in crate::core::child_slots(e) {
        name_args_in(k, cx, classes, next);
    }
    let Core::App(head, args) = e else { return };
    let (saturated, params) = match &**head {
        Core::Global(g, _) => (cx.arity.get(g.as_str()) == Some(&args.len()), cx.params.get(g.as_str())),
        Core::Prim(op) => (op.arity() == args.len(), None),
        _ => (false, None),
    };
    if !saturated {
        return;
    }
    // The longest prefix of the arguments in which every computed
    // argument has a known class: those are named; the rest stay.
    let mut plan: Vec<Option<Class>> = Vec::with_capacity(args.len());
    for (i, a) in args.iter().enumerate() {
        if trivial_argument(a, cx)
            || matches!(a, Core::ClosureEnv { closure, .. } if matches!(&**closure, Core::Var(_)))
        {
            plan.push(None);
            continue;
        }
        let param = params.and_then(|ps| ps.get(i)).copied().filter(|c| !c.is_param());
        match argument_class(a, cx, classes).or(param) {
            Some(c) => plan.push(Some(c)),
            None => break,
        }
    }
    // Only worth it when a named argument is counted (a raw temporary
    // owns nothing to lend).
    if !plan.iter().any(|c| c.is_some_and(|c| matches!(c, Class::Obj | Class::TObj))) {
        return;
    }
    let mut bindings: Vec<(LocalId, Class, Core)> = Vec::new();
    for (i, slot) in plan.iter().enumerate() {
        if let Some(c) = slot {
            let l = LocalId(*next);
            *next += 1;
            classes.insert(l.0, *c);
            let value = std::mem::replace(&mut args[i], Core::Var(l));
            bindings.push((l, *c, value));
        }
    }
    let mut out = std::mem::replace(e, Core::Unit);
    for (l, c, value) in bindings.into_iter().rev() {
        out = Core::Let(l, c, Box::new(value), Box::new(out));
    }
    *e = out;
}

#[crate::grows_stack]
fn expr_class_in(e: &Core, classes: &HashMap<usize, Class>) -> Option<Class> {
    match e {
        Core::Var(x) => Some(classes.get(&x.0).copied().unwrap_or(Class::Raw)),
        Core::Let(_, _, _, b) => expr_class_in(b, classes),
        Core::ConstBig { .. } => Some(Class::TObj),
        Core::ConstBytes(_) | Core::ConstString { .. } | Core::Lam { .. } | Core::InstDict(..)
        | Core::LazyAlloc | Core::BoxAlloc => Some(Class::Obj),
        Core::Int(_)
        | Core::Bool(_)
        | Core::Unit
        | Core::ConstSym(_)
        | Core::ClosureIs { .. }
        | Core::LazyInit(..)
        | Core::RefSet(..)
        | Core::BoxClear(..) => Some(Class::Raw),
        Core::Proj(_, f) => Some(concrete(f.class)),
        Core::DictProj(_, _, _, c)
        | Core::ClosureEnv { class: c, .. }
        | Core::Demand(_, c)
        | Core::BoxGet(_, c)
        | Core::BoxInit(_, _, c) => {
            Some(concrete(*c))
        }
        Core::App(f, _) if matches!(**f, Core::Ctor(..)) => Some(Class::Obj),
        Core::App(f, _)
            if matches!(
                **f,
                Core::Prim(crate::core::PrimOp::Value(crate::core::ValOp::RawCellBorrowMut))
            ) =>
        {
            Some(Class::Obj)
        }
        Core::App(f, _)
            if matches!(
                **f,
                Core::Prim(crate::core::PrimOp::Value(
                    crate::core::ValOp::StackBorrowMut
                        | crate::core::ValOp::ValBorrowPtr { .. }
                        | crate::core::ValOp::StackAlloc { .. }
                        | crate::core::ValOp::PlaceGep { .. }
                        | crate::core::ValOp::PlaceIndex { .. }
                        | crate::core::ValOp::RefAsPtr
                        | crate::core::ValOp::StaticAddr { .. }
                        | crate::core::ValOp::Touch
                ))
            ) =>
        {
            Some(Class::Raw)
        }
        _ => None,
    }
}

/// Interprocedural static uniqueness analysis over post-RC Core:
/// computes `returns_unique` (units whose every exit produces a fresh
/// uniquely-owned non-nullary heap block) and `unique_params` (owned `Obj`
/// parameters proven unique at every closed-program call site), then
/// marks `Core::Release` sites whose `block` is statically
/// unique in `program.unique_releases`.
#[crate::grows_stack]
fn prove_uniqueness(program: &mut Program, closed: bool) {
    program.unique_releases.clear();
    let non_nullary_ctors: HashSet<&str> = program
        .fns
        .iter()
        .filter(|f| f.ctor.is_some_and(|(_, arity)| arity > 0))
        .map(|f| f.id.as_str())
        .collect();
    let mut arities: HashMap<&str, usize> = program
        .imported_units
        .iter()
        .map(|(name, u)| (name.as_str(), u.params.len()))
        .collect();
    arities.extend(
        program
            .fns
            .iter()
            .map(|f| (f.id.as_str(), f.arity())),
    );
    let exported: HashSet<&str> = program
        .foreigns
        .values()
        .filter(|fp| fp.export)
        .map(|fp| fp.unit.as_str())
        .collect();
    let foreign_imports: HashSet<&str> = program
        .foreigns
        .values()
        .filter(|fp| !fp.export)
        .map(|fp| fp.unit.as_str())
        .collect();
    let instance_methods: HashSet<&str> = program
        .instances
        .iter()
        .flat_map(|inst| inst.methods.iter().map(|m| m.as_str()))
        .collect();
    let main_unit = program.main.as_ref().map(|g| g.as_str());

    // Collect every unit that escapes as a first-class value (closure, partial
    // application, or dictionary slot) and every unit with at least one direct call.
    #[crate::grows_stack]
    fn scan_refs(
        e: &Core,
        arities: &HashMap<&str, usize>,
        indirect: &mut HashSet<String>,
        direct_called: &mut HashSet<String>,
    ) {
        match e {
            Core::Global(g, _) => {
                indirect.insert(g.to_string());
            }
            Core::Lam { fn_id, env, .. } => {
                indirect.insert(fn_id.to_string());
                for a in env {
                    scan_refs(a, arities, indirect, direct_called);
                }
            }
            Core::App(h, args) => {
                if let Core::Global(g, _) = &**h {
                    if arities.get(g.as_str()) == Some(&args.len()) {
                        direct_called.insert(g.to_string());
                    } else {
                        indirect.insert(g.to_string());
                    }
                } else {
                    scan_refs(h, arities, indirect, direct_called);
                }
                for a in args {
                    scan_refs(a, arities, indirect, direct_called);
                }
            }
            Core::InstDict(_, args, _) => {
                for a in args {
                    scan_refs(a, arities, indirect, direct_called);
                }
            }
            _ => {
                for child in crate::core::child_slots_imm(e) {
                    scan_refs(child, arities, indirect, direct_called);
                }
            }
        }
    }
    let mut indirect: HashSet<String> = HashSet::new();
    let mut direct_called: HashSet<String> = HashSet::new();
    for f in &program.fns {
        if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body {
            continue;
        }
        scan_refs(&f.body, &arities, &mut indirect, &mut direct_called);
    }

    let body_available = |f: &FnDef| {
        f.prim.is_none()
            && f.ctor.is_none()
            && !f.meta.prim_body
            && !foreign_imports.contains(f.id.as_str())
            && !matches!(
                program.lent_entries.get(f.id.as_str()),
                Some(crate::core::LentEntry::Imported { .. })
            )
    };
    let is_internal = |f: &FnDef| {
        closed
            && body_available(f)
            && main_unit != Some(f.id.as_str())
            && !exported.contains(f.id.as_str())
            && !instance_methods.contains(f.id.as_str())
            && !indirect.contains(f.id.as_str())
            && direct_called.contains(f.id.as_str())
    };

    // Collect locals that are duplicated or could acquire an external alias
    // before a Release (any Dup, mutable store, or argument to a borrowed
    // primitive/unknown call).
    #[crate::grows_stack]
    fn collect_aliased(
        e: &Core,
        borrowed_map: &std::collections::BTreeMap<String, Vec<bool>>,
        arities: &HashMap<&str, usize>,
        out: &mut HashSet<usize>,
    ) {
        match e {
            Core::Dup(x, _, body) => {
                out.insert(x.0);
                collect_aliased(body, borrowed_map, arities, out);
            }
            Core::RefSet(x, v, _) | Core::BoxInit(x, v, _) | Core::LazyInit(x, v) => {
                out.insert(x.0);
                if let Core::Var(y) = &**v {
                    out.insert(y.0);
                }
                collect_aliased(v, borrowed_map, arities, out);
            }
            Core::App(h, args) => {
                let is_known_local = match &**h {
                    Core::Global(g, _) if arities.get(g.as_str()) == Some(&args.len()) => {
                        Some(g.as_str())
                    }
                    _ => None,
                };
                for (i, a) in args.iter().enumerate() {
                    if let Core::Var(x) = a {
                        let is_borrowed = is_known_local
                            .and_then(|g| borrowed_map.get(g))
                            .and_then(|m| m.get(i))
                            .copied()
                            .unwrap_or(false);
                        // Any borrowed argument or primitive/indirect argument may
                        // inspect or retain the value before a later Release.
                        if is_borrowed || matches!(&**h, Core::Prim(_)) {
                            out.insert(x.0);
                        }
                    }
                    collect_aliased(a, borrowed_map, arities, out);
                }
                if !matches!(&**h, Core::Global(..) | Core::Ctor(..) | Core::Prim(_)) {
                    collect_aliased(h, borrowed_map, arities, out);
                }
            }
            _ => {
                for child in crate::core::child_slots_imm(e) {
                    collect_aliased(child, borrowed_map, arities, out);
                }
            }
        }
    }

    let mut aliased_by_unit: HashMap<String, HashSet<usize>> = HashMap::new();
    for f in &program.fns {
        if !body_available(f) {
            continue;
        }
        let mut aliased = HashSet::new();
        collect_aliased(&f.body, &program.borrowed, &arities, &mut aliased);
        aliased_by_unit.insert(f.id.to_string(), aliased);
    }

    // Greatest fixed point over `returns_unique` and `unique_params`.
    let mut returns_unique: HashSet<String> = program
        .fns
        .iter()
        .filter(|f| {
            (body_available(f) && f.repr.result == Some(Class::Obj))
                || (matches!(f.repr.result, Some(Class::Obj | Class::TObj))
                    && program.type_returns_unique.contains(f.id.as_str()))
        })
        .map(|f| f.id.to_string())
        .chain(program.type_returns_unique.iter().cloned())
        .collect();
    let fixed_returns_unique: HashSet<String> = program.type_returns_unique.iter().cloned().collect();

    let mut unique_params: HashMap<String, Vec<bool>> = HashMap::new();
    for f in &program.fns {
        if !body_available(f) {
            continue;
        }
        let borrowed = program.borrowed.get(f.id.as_str());
        // A linear source value can have temporary aliases after lowering.
        // For example, projecting a builder from a tuple retains it while
        // later projections still need the tuple. Releasing the builder as
        // unique at the callee would free the tuple's live reference.
        // Require the same post-RC call-site proof for linear parameters.
        if !is_internal(f) {
            continue;
        }
        let mut mask = vec![false; f.arity()];
        for (i, unique) in mask.iter_mut().enumerate() {
            let cls = f.repr.params.get(i).copied();
            let is_bor = borrowed.and_then(|m| m.get(i)).copied().unwrap_or(false);
            *unique = !is_bor && (cls == Some(Class::Obj)
                || (cls == Some(Class::TObj) && f.meta.unique_params.contains(&i)));
        }
        if mask.iter().any(|&b| b) {
            unique_params.insert(f.id.to_string(), mask);
        }
    }

    #[crate::grows_stack]
    fn is_unique_expr(
        e: &Core,
        unique_locals: &HashSet<usize>,
        aliased: &HashSet<usize>,
        returns_unique: &HashSet<String>,
        non_nullary_ctors: &HashSet<&str>,
        arities: &HashMap<&str, usize>,
    ) -> bool {
        match e {
            Core::Var(x) => unique_locals.contains(&x.0),
            Core::Reuse { .. } | Core::Fault => true,
            Core::App(h, args) => match &**h {
                Core::Ctor(g, _) => !args.is_empty() && non_nullary_ctors.contains(g.as_str()),
                Core::Global(g, _) => {
                    arities.get(g.as_str()) == Some(&args.len())
                        && returns_unique.contains(g.as_str())
                }
                _ => false,
            },
            Core::Let(x, c, v, body) => {
                if *c == Class::Obj
                    && !aliased.contains(&x.0)
                    && is_unique_expr(v, unique_locals, aliased, returns_unique, non_nullary_ctors, arities)
                {
                    let mut next = unique_locals.clone();
                    next.insert(x.0);
                    is_unique_expr(body, &next, aliased, returns_unique, non_nullary_ctors, arities)
                } else {
                    is_unique_expr(body, unique_locals, aliased, returns_unique, non_nullary_ctors, arities)
                }
            }
            Core::Dup(_, _, body) | Core::Drop(_, _, body) => {
                is_unique_expr(body, unique_locals, aliased, returns_unique, non_nullary_ctors, arities)
            }
            Core::Release(r) => {
                is_unique_expr(&r.body, unique_locals, aliased, returns_unique, non_nullary_ctors, arities)
            }
            Core::If(_, t, f) => {
                is_unique_expr(&t.body, unique_locals, aliased, returns_unique, non_nullary_ctors, arities)
                    && is_unique_expr(&f.body, unique_locals, aliased, returns_unique, non_nullary_ctors, arities)
            }
            Core::Case { scrut, alts } => {
                let scrut_unique = matches!(&**scrut, Core::Var(s) if unique_locals.contains(&s.0));
                !alts.is_empty()
                    && alts.iter().all(|a| {
                        if let CPat::Var(v, _) = a.pat {
                            if scrut_unique && !aliased.contains(&v.0) {
                                let mut next = unique_locals.clone();
                                next.insert(v.0);
                                return is_unique_expr(&a.body, &next, aliased, returns_unique, non_nullary_ctors, arities);
                            }
                        }
                        is_unique_expr(&a.body, unique_locals, aliased, returns_unique, non_nullary_ctors, arities)
                    })
            }
            _ => false,
        }
    }

    #[crate::grows_stack]
    fn walk_calls_and_releases(
        e: &Core,
        unique_locals: &mut HashSet<usize>,
        aliased: &HashSet<usize>,
        returns_unique: &HashSet<String>,
        non_nullary_ctors: &HashSet<&str>,
        arities: &HashMap<&str, usize>,
        unique_params: &mut HashMap<String, Vec<bool>>,
        changed: &mut bool,
        mut record_release: Option<&mut BTreeSet<usize>>,
    ) {
        match e {
            Core::Let(x, c, v, body) => {
                walk_calls_and_releases(
                    v, unique_locals, aliased, returns_unique, non_nullary_ctors, arities,
                    unique_params, changed, record_release.as_deref_mut(),
                );
                let inserted = *c == Class::Obj
                    && !aliased.contains(&x.0)
                    && is_unique_expr(v, unique_locals, aliased, returns_unique, non_nullary_ctors, arities)
                    && unique_locals.insert(x.0);
                walk_calls_and_releases(
                    body, unique_locals, aliased, returns_unique, non_nullary_ctors, arities,
                    unique_params, changed, record_release,
                );
                if inserted {
                    unique_locals.remove(&x.0);
                }
            }
            Core::Release(rel) => {
                let crate::core::CoreRelease { block, body, ..  } = &**rel;
                if let Some(rec) = record_release.as_deref_mut() {
                    if unique_locals.contains(&block.0) {
                        rec.insert(block.0);
                    }
                }
                walk_calls_and_releases(
                    body, unique_locals, aliased, returns_unique, non_nullary_ctors, arities,
                    unique_params, changed, record_release,
                );
            }
            Core::Case { scrut, alts } => {
                walk_calls_and_releases(
                    scrut, unique_locals, aliased, returns_unique, non_nullary_ctors, arities,
                    unique_params, changed, record_release.as_deref_mut(),
                );
                let scrut_unique = matches!(&**scrut, Core::Var(s) if unique_locals.contains(&s.0));
                for a in alts {
                    let inserted = match a.pat {
                        CPat::Var(v, _) if scrut_unique && !aliased.contains(&v.0) => unique_locals.insert(v.0),
                        _ => false,
                    };
                    walk_calls_and_releases(
                        &a.body, unique_locals, aliased, returns_unique, non_nullary_ctors, arities,
                        unique_params, changed, record_release.as_deref_mut(),
                    );
                    if inserted {
                        if let CPat::Var(v, _) = a.pat {
                            unique_locals.remove(&v.0);
                        }
                    }
                }
            }
            Core::App(h, args) => {
                if let Core::Global(g, _) = &**h {
                    if arities.get(g.as_str()) == Some(&args.len()) {
                        if let Some(mask) = unique_params.get_mut(g.as_str()) {
                            for (i, a) in args.iter().enumerate() {
                                if mask.get(i).copied().unwrap_or(false)
                                    && !is_unique_expr(a, unique_locals, aliased, returns_unique, non_nullary_ctors, arities)
                                {
                                    mask[i] = false;
                                    *changed = true;
                                }
                            }
                        }
                    }
                } else {
                    walk_calls_and_releases(
                        h, unique_locals, aliased, returns_unique, non_nullary_ctors, arities,
                        unique_params, changed, record_release.as_deref_mut(),
                    );
                }
                for a in args {
                    walk_calls_and_releases(
                        a, unique_locals, aliased, returns_unique, non_nullary_ctors, arities,
                        unique_params, changed, record_release.as_deref_mut(),
                    );
                }
            }
            _ => {
                for child in crate::core::child_slots_imm(e) {
                    walk_calls_and_releases(
                        child, unique_locals, aliased, returns_unique, non_nullary_ctors, arities,
                        unique_params, changed, record_release.as_deref_mut(),
                    );
                }
            }
        }
    }

    let seed_locals = |f: &FnDef, aliased: &HashSet<usize>, up: &HashMap<String, Vec<bool>>| -> HashSet<usize> {
        let mut s = HashSet::new();
        if let Some(mask) = up.get(f.id.as_str()) {
            for (i, &u) in mask.iter().enumerate() {
                if u && !aliased.contains(&i) {
                    s.insert(i);
                }
            }
        }
        s
    };

    loop {
        let mut changed = false;
        for f in &program.fns {
            if !body_available(f) {
                continue;
            }
            let aliased = &aliased_by_unit[f.id.as_str()];
            let mut locals = seed_locals(f, aliased, &unique_params);
            if returns_unique.contains(f.id.as_str())
                && !fixed_returns_unique.contains(f.id.as_str())
                && !is_unique_expr(&f.body, &locals, aliased, &returns_unique, &non_nullary_ctors, &arities)
            {
                returns_unique.remove(f.id.as_str());
                changed = true;
            }
            walk_calls_and_releases(
                &f.body, &mut locals, aliased, &returns_unique, &non_nullary_ctors, &arities,
                &mut unique_params, &mut changed, None,
            );
        }
        if !changed {
            break;
        }
    }

    // Final pass: collect statically-unique `Core::Release` blocks per unit,
    // and elide redundant `EnsureUnique` COW checks on statically-unique locals.
    #[crate::grows_stack]
    fn elide_ensure_unique(
        e: &mut Core,
        unique_locals: &mut HashSet<usize>,
        aliased: &HashSet<usize>,
        returns_unique: &HashSet<String>,
        non_nullary_ctors: &HashSet<&str>,
        arities: &HashMap<&str, usize>,
        ensure_unique_units: &HashSet<String>,
    ) {
        match e {
            Core::Let(x, c, v, body) => {
                elide_ensure_unique(v, unique_locals, aliased, returns_unique, non_nullary_ctors, arities, ensure_unique_units);
                let inserted = matches!(*c, Class::Obj | Class::TObj)
                    && !aliased.contains(&x.0)
                    && is_unique_expr(v, unique_locals, aliased, returns_unique, non_nullary_ctors, arities)
                    && unique_locals.insert(x.0);
                elide_ensure_unique(body, unique_locals, aliased, returns_unique, non_nullary_ctors, arities, ensure_unique_units);
                if inserted {
                    unique_locals.remove(&x.0);
                }
            }
            Core::App(h, args) => {
                for a in args.iter_mut() {
                    elide_ensure_unique(a, unique_locals, aliased, returns_unique, non_nullary_ctors, arities, ensure_unique_units);
                }
                let is_eu = match &**h {
                    Core::Prim(
                        crate::core::PrimOp::Platform(crate::core::PlatformOp::BytesEnsureUnique)
                        | crate::core::PrimOp::Array { op: crate::arrays::ArrayOp::EnsureUnique, .. },
                    ) => args.len() == 1,
                    Core::Prim(crate::core::PrimOp::Slots { op: crate::slots::SlotOp::EnsureUnique, .. }) => args.len() == 4,
                    Core::Global(g, _) if ensure_unique_units.contains(g.as_str()) => !args.is_empty(),
                    _ => false,
                };
                if is_eu {
                    let arg_uniq = matches!(&args[0], Core::Var(v) if unique_locals.contains(&v.0));
                    let rest_pure = args[1..].iter().all(|a| matches!(a, Core::Var(_) | Core::Int(_) | Core::Unit));
                    if arg_uniq && rest_pure {
                        let first = args.swap_remove(0);
                        *e = first;
                        return;
                    }
                }
                elide_ensure_unique(h, unique_locals, aliased, returns_unique, non_nullary_ctors, arities, ensure_unique_units);
            }
            _ => {
                for child in crate::core::child_slots(e) {
                    elide_ensure_unique(child, unique_locals, aliased, returns_unique, non_nullary_ctors, arities, ensure_unique_units);
                }
            }
        }
    }

    let ensure_unique_units: HashSet<String> = program
        .fns
        .iter()
        .filter(|f| {
            matches!(
                f.prim,
                Some(
                    crate::core::PrimOp::Platform(crate::core::PlatformOp::BytesEnsureUnique)
                    | crate::core::PrimOp::Array { op: crate::arrays::ArrayOp::EnsureUnique, .. }
                    | crate::core::PrimOp::Slots { op: crate::slots::SlotOp::EnsureUnique, .. }
                )
            )
        })
        .map(|f| f.id.to_string())
        .collect();

    let mut dummy_changed = false;
    for f in &program.fns {
        if !body_available(f) {
            continue;
        }
        let aliased = &aliased_by_unit[f.id.as_str()];
        let mut locals = seed_locals(f, aliased, &unique_params);
        let mut rec = BTreeSet::new();
        walk_calls_and_releases(
            &f.body, &mut locals, aliased, &returns_unique, &non_nullary_ctors, &arities,
            &mut unique_params, &mut dummy_changed, Some(&mut rec),
        );
        if !rec.is_empty() {
            program.unique_releases.insert(f.id.to_string(), rec);
        }
    }
    let receives_frame = program.stack.receives_frame.clone();
    for f in &mut program.fns {
        if !body_available(f) || receives_frame.contains(f.id.as_str()) {
            continue;
        }
        let aliased = &aliased_by_unit[f.id.as_str()];
        let mut locals = seed_locals(f, aliased, &unique_params);
        elide_ensure_unique(
            &mut f.body, &mut locals, aliased, &returns_unique, &non_nullary_ctors, &arities,
            &ensure_unique_units,
        );
    }
}

#[cfg(test)]
mod owned_use_tests {
    use super::*;
    use crate::core::{FnHints, FnMeta, UnitRepr};

    #[test]
    fn ownership_witnesses_distinguish_escapes_and_consuming_calls() {
        let var = || Core::Var(LocalId(0));
        for (body, expected) in [
            (var(), "return"),
            (Core::App(Box::new(Core::Ctor(GlobalId::new("Main.Box"), vec![])), vec![var()]), "constructor-field"),
            (Core::Lam { fn_id: GlobalId::new("Main.worker"), env: vec![var()].into(), classes: Default::default() }, "capture"),
            (Core::RefSet(LocalId(9), Box::new(var()), Class::Obj), "store"),
            (Core::App(Box::new(var()), vec![Core::Unit]), "dynamic-callee"),
            (Core::App(Box::new(Core::Var(LocalId(9))), vec![var()]), "dynamic-argument"),
            (Core::App(Box::new(Core::Global(GlobalId::new("Main.take"), vec![])), vec![var()]), "owned-argument"),
        ] {
            let facts = UnitFacts::of(&[Class::Obj], &body);
            let mut out = Set::new();
            let mut details = Some(HashMap::new());
            owned_uses(&body, &[(0, 0)].into_iter().collect(), &Modes::new(), &facts,
                &mut out, &mut details, "return");
            assert_eq!(out, [0].into_iter().collect());
            assert_eq!(details.unwrap().get(&0), Some(&expected));
        }
    }

    #[test]
    fn nullary_ctor_arm_does_not_force_ownership_on_lookup() {
        // `lookup s = case s of Tip -> None; Bin x l r -> Some x`
        // `Tip` and `None` both have 0 fields; nullary constructors are static
        // singletons and must not claim cell reuse (which previously forced `s`
        // to be owned instead of lent).
        let tip = FnDef {
            id: GlobalId::new("T.Tip"),
            params: vec![],
            body: Core::Unit,
            prim: None,
            ctor: Some((0, 0)),
            hints: FnHints::default(),
            meta: FnMeta::default(),
            repr: UnitRepr { fields: vec![], data: Some("T.Tree".into()), ..UnitRepr::default() },
        };
        let bin = FnDef {
            id: GlobalId::new("T.Bin"),
            params: vec!["x".into(), "l".into(), "r".into()],
            body: Core::Unit,
            prim: None,
            ctor: Some((1, 3)),
            hints: FnHints::default(),
            meta: FnMeta::default(),
            repr: UnitRepr {
                params: vec![Class::Obj, Class::Obj, Class::Obj],
                fields: vec![Class::Obj, Class::Obj, Class::Obj],
                data: Some("T.Tree".into()),
                ..UnitRepr::default()
            },
        };
        let none = FnDef {
            id: GlobalId::new("T.None"),
            params: vec![],
            body: Core::Unit,
            prim: None,
            ctor: Some((0, 0)),
            hints: FnHints::default(),
            meta: FnMeta::default(),
            repr: UnitRepr { fields: vec![], data: Some("T.Opt".into()), ..UnitRepr::default() },
        };
        let some = FnDef {
            id: GlobalId::new("T.Some"),
            params: vec!["v".into()],
            body: Core::Unit,
            prim: None,
            ctor: Some((1, 1)),
            hints: FnHints::default(),
            meta: FnMeta::default(),
            repr: UnitRepr {
                params: vec![Class::Obj],
                fields: vec![Class::Obj],
                data: Some("T.Opt".into()),
                ..UnitRepr::default()
            },
        };
        let lookup = FnDef {
            id: GlobalId::new("T.lookup"),
            params: vec!["s".into()],
            body: Core::Case {
                scrut: Box::new(Core::Var(LocalId(0))),
                alts: vec![
                    CAlt::new(
                        CPat::Con { tag: 0, fields: vec![].into(), classes: vec![].into() },
                        Core::App(Box::new(Core::Ctor(GlobalId::new("T.None"), vec![])), vec![]),
                    ),
                    CAlt::new(
                        CPat::Con {
                            tag: 1,
                            fields: vec![LocalId(1), LocalId(2), LocalId(3)].into(),
                            classes: vec![Class::Obj, Class::Obj, Class::Obj].into(),
                        },
                        Core::App(
                            Box::new(Core::Ctor(GlobalId::new("T.Some"), vec![])),
                            vec![Core::Var(LocalId(1))],
                        ),
                    ),
                ],
            },
            prim: None,
            ctor: None,
            hints: FnHints::default(),
            meta: FnMeta::default(),
            repr: UnitRepr { params: vec![Class::Obj], result: Some(Class::Obj), ..UnitRepr::default() },
        };
        let program = Program::from_functions(vec![tip, bin, none, some, lookup]);
        let profile = crate::core::TargetProfile { reclaim: true, ..crate::core::TargetProfile::native() };
        let out = insert_closed(program, &profile).expect("rc insert_closed");
        assert_eq!(
            out.borrowed.get("T.lookup"),
            Some(&vec![true]),
            "nullary Tip -> None must not block borrowing `s`"
        );
    }

    #[test]
    fn branch_sunk_release_reuses_cell_despite_cold_scrutinee_return() {
        // `upd flag s = case s of Bin k v -> if flag then Bin k k else s`
        // Even though the `else` branch returns `s` directly, the `then` branch
        // leaves `s` dead and must emit `Core::Release` + `Core::Reuse`, while
        // the `else` branch returns `s` with zero dups/drops, passing `verify`.
        let bin = FnDef {
            id: GlobalId::new("T.Bin"),
            params: vec!["k".into(), "v".into()],
            body: Core::Unit,
            prim: None,
            ctor: Some((0, 2)),
            hints: FnHints::default(),
            meta: FnMeta::default(),
            repr: UnitRepr {
                params: vec![Class::Obj, Class::Obj],
                fields: vec![Class::Obj, Class::Obj].into(),
                data: Some("T.Pair".into()),
                ..UnitRepr::default()
            },
        };
        let upd = FnDef {
            id: GlobalId::new("T.upd"),
            params: vec!["flag".into(), "s".into()],
            body: Core::Case {
                scrut: Box::new(Core::Var(LocalId(1))),
                alts: vec![CAlt::new(
                    CPat::Con {
                        tag: 0,
                        fields: vec![LocalId(2), LocalId(3)].into(),
                        classes: vec![Class::Obj, Class::Obj].into(),
                    },
                    Core::If(
                        Box::new(Core::Var(LocalId(0))),
                        CBranch::new(Core::App(
                            Box::new(Core::Ctor(GlobalId::new("T.Bin"), vec![])),
                            vec![Core::Var(LocalId(2)), Core::Var(LocalId(2))],
                        )),
                        CBranch::new(Core::Var(LocalId(1))),
                    ),
                )],
            },
            prim: None,
            ctor: None,
            hints: FnHints::default(),
            meta: FnMeta::default(),
            repr: UnitRepr {
                params: vec![Class::Raw, Class::Obj],
                result: Some(Class::Obj),
                ..UnitRepr::default()
            },
        };
        let program = Program::from_functions(vec![bin, upd]);
        let profile = crate::core::TargetProfile { reclaim: true, ..crate::core::TargetProfile::native() };
        let out = insert_closed(program, &profile).expect("rc insert_closed");
        let f = out.fns.iter().find(|f| f.id.symbol() == "T.upd").expect("T.upd");
        let Core::Case { alts, .. } = &f.body else { panic!("expected Case") };
        let Core::If(_, yes, no) = &*alts[0].body else {
            panic!("expected branch-sunk If at arm entry, got {:?}", alts[0].body);
        };
        assert!(
            matches!(&*yes.body, Core::Release(r) if r.token.is_some()),
            "expected Core::Release with reuse token on dead-scrutinee branch, got {:?}",
            yes.body
        );
        assert!(
            matches!(&*no.body, Core::Var(LocalId(1))),
            "expected zero-RC direct return of scrutinee on else branch, got {:?}",
            no.body
        );
    }

    #[test]
    fn nested_if_let_branch_reuse_reuses_cell_on_deep_arm() {
        // `upd a b s = case s of Bin k v -> if a then (let x = k in if b then Bin x v else Bin v x) else Bin v k`
        // Recursive `branch_reuse` must thread the release token through `Let`
        // and nested `If` so every deep constructor arm emits `Core::Reuse`.
        let bin = FnDef {
            id: GlobalId::new("T.Bin"),
            params: vec!["k".into(), "v".into()],
            body: Core::Unit,
            prim: None,
            ctor: Some((0, 2)),
            hints: FnHints::default(),
            meta: FnMeta::default(),
            repr: UnitRepr {
                params: vec![Class::Obj, Class::Obj],
                fields: vec![Class::Obj, Class::Obj].into(),
                data: Some("T.Pair".into()),
                ..UnitRepr::default()
            },
        };
        let deep = Core::Let(
            LocalId(5),
            Class::Obj,
            Box::new(Core::Var(LocalId(3))),
            Box::new(Core::If(
                Box::new(Core::Var(LocalId(1))),
                CBranch::new(Core::App(
                    Box::new(Core::Ctor(GlobalId::new("T.Bin"), vec![])),
                    vec![Core::Var(LocalId(5)), Core::Var(LocalId(4))],
                )),
                CBranch::new(Core::App(
                    Box::new(Core::Ctor(GlobalId::new("T.Bin"), vec![])),
                    vec![Core::Var(LocalId(4)), Core::Var(LocalId(5))],
                )),
            )),
        );
        let upd = FnDef {
            id: GlobalId::new("T.upd2"),
            params: vec!["a".into(), "b".into(), "s".into()],
            body: Core::Case {
                scrut: Box::new(Core::Var(LocalId(2))),
                alts: vec![CAlt::new(
                    CPat::Con {
                        tag: 0,
                        fields: vec![LocalId(3), LocalId(4)].into(),
                        classes: vec![Class::Obj, Class::Obj].into(),
                    },
                    Core::If(
                        Box::new(Core::Var(LocalId(0))),
                        CBranch::new(deep),
                        CBranch::new(Core::App(
                            Box::new(Core::Ctor(GlobalId::new("T.Bin"), vec![])),
                            vec![Core::Var(LocalId(4)), Core::Var(LocalId(3))],
                        )),
                    ),
                )],
            },
            prim: None,
            ctor: None,
            hints: FnHints::default(),
            meta: FnMeta::default(),
            repr: UnitRepr {
                params: vec![Class::Raw, Class::Raw, Class::Obj],
                result: Some(Class::Obj),
                ..UnitRepr::default()
            },
        };
        let program = Program::from_functions(vec![bin, upd]);
        let profile = crate::core::TargetProfile { reclaim: true, ..crate::core::TargetProfile::native() };
        let out = insert_closed(program, &profile).expect("rc insert_closed");
        let f = out.fns.iter().find(|f| f.id.symbol() == "T.upd2").expect("T.upd2");
        #[crate::grows_stack]
        fn count_reuse(e: &Core) -> usize {
            let mut n = usize::from(matches!(e, Core::Reuse { .. }));
            for c in crate::core::child_slots_imm(e) {
                n += count_reuse(c);
            }
            n
        }
        let Core::Case { alts, .. } = &f.body else { panic!("expected Case") };
        assert!(
            matches!(&*alts[0].body, Core::Release(r) if r.token.is_some()),
            "expected Core::Release with reuse token, got {:?}",
            alts[0].body
        );
        assert_eq!(
            count_reuse(&alts[0].body),
            3,
            "all three nested If/Let arms must reuse the released cell: {:?}",
            alts[0].body
        );
    }

    #[test]
    fn branch_sunk_case_release_and_reuse_skips_unchanged_arm() {
        // Tree node `T.Node l k r`:
        // case t of
        //   Node l k r -> case ord of
        //     0 (EQ) -> t
        //     1 (LT) -> Node (pass l) k r
        //     2 (GT) -> Node l k (pass r)
        // `t` stays live in EQ (so Release cannot sit above the inner Case),
        // and sinks into LT and GT with `already_set` preserving unchanged fields!
        let node = FnDef {
            id: GlobalId::new("T.Node"),
            params: vec!["l".into(), "k".into(), "r".into()],
            body: Core::Unit,
            prim: None,
            ctor: Some((0, 3)),
            hints: FnHints::default(),
            meta: FnMeta::default(),
            repr: UnitRepr {
                data: Some("T.Tree".into()),
                params: vec![Class::Obj, Class::Raw, Class::Obj],
                fields: vec![Class::Obj, Class::Raw, Class::Obj].into(),
                result: Some(Class::Obj),
                ..UnitRepr::default()
            },
        };
        let eq_c = FnDef {
            id: GlobalId::new("T.EQ"),
            params: vec![],
            body: Core::Unit,
            prim: None,
            ctor: Some((0, 0)),
            hints: FnHints::default(),
            meta: FnMeta::default(),
            repr: UnitRepr { data: Some("T.Ord".into()), result: Some(Class::Raw), ..UnitRepr::default() },
        };
        let lt_c = FnDef {
            id: GlobalId::new("T.LT"),
            params: vec![],
            body: Core::Unit,
            prim: None,
            ctor: Some((1, 0)),
            hints: FnHints::default(),
            meta: FnMeta::default(),
            repr: UnitRepr { data: Some("T.Ord".into()), result: Some(Class::Raw), ..UnitRepr::default() },
        };
        let gt_c = FnDef {
            id: GlobalId::new("T.GT"),
            params: vec![],
            body: Core::Unit,
            prim: None,
            ctor: Some((2, 0)),
            hints: FnHints::default(),
            meta: FnMeta::default(),
            repr: UnitRepr { data: Some("T.Ord".into()), result: Some(Class::Raw), ..UnitRepr::default() },
        };
        let pass = FnDef {
            id: GlobalId::new("T.pass"),
            params: vec!["x".into()],
            body: Core::Var(LocalId(0)),
            prim: None,
            ctor: None,
            hints: FnHints::default(),
            meta: FnMeta::default(),
            repr: UnitRepr {
                params: vec![Class::Obj],
                result: Some(Class::Obj),
                ..UnitRepr::default()
            },
        };
        let upd = FnDef {
            id: GlobalId::new("T.upd_ord"),
            params: vec!["ord".into(), "t".into()],
            body: Core::Case {
                scrut: Box::new(Core::Var(LocalId(1))),
                alts: vec![CAlt::new(
                    CPat::Con {
                        tag: 0,
                        fields: vec![LocalId(2), LocalId(3), LocalId(4)].into(),
                        classes: vec![Class::Obj, Class::Raw, Class::Obj].into(),
                    },
                    Core::Case {
                        scrut: Box::new(Core::Var(LocalId(0))),
                        alts: vec![
                            CAlt::new(
                                CPat::Con { tag: 0, fields: vec![].into(), classes: vec![].into() },
                                Core::Var(LocalId(1)),
                            ),
                            CAlt::new(
                                CPat::Con { tag: 1, fields: vec![].into(), classes: vec![].into() },
                                Core::App(
                                    Box::new(Core::Ctor(GlobalId::new("T.Node"), vec![])),
                                    vec![
                                        Core::App(
                                            Box::new(Core::Global(GlobalId::new("T.pass"), vec![])),
                                            vec![Core::Var(LocalId(2))],
                                        ),
                                        Core::Var(LocalId(3)),
                                        Core::Var(LocalId(4)),
                                    ],
                                ),
                            ),
                            CAlt::new(
                                CPat::Con { tag: 2, fields: vec![].into(), classes: vec![].into() },
                                Core::App(
                                    Box::new(Core::Ctor(GlobalId::new("T.Node"), vec![])),
                                    vec![
                                        Core::Var(LocalId(2)),
                                        Core::Var(LocalId(3)),
                                        Core::App(
                                            Box::new(Core::Global(GlobalId::new("T.pass"), vec![])),
                                            vec![Core::Var(LocalId(4))],
                                        ),
                                    ],
                                ),
                            ),
                        ],
                    },
                )],
            },
            prim: None,
            ctor: None,
            hints: FnHints::default(),
            meta: FnMeta::default(),
            repr: UnitRepr {
                params: vec![Class::Raw, Class::Obj],
                result: Some(Class::Obj),
                ..UnitRepr::default()
            },
        };
        let program = Program::from_functions(vec![node, eq_c, lt_c, gt_c, pass, upd]);
        let profile = crate::core::TargetProfile { reclaim: true, ..crate::core::TargetProfile::native() };
        let out = insert_closed(program, &profile).expect("rc insert_closed");
        let f = out.fns.iter().find(|f| f.id.symbol() == "T.upd_ord").expect("T.upd_ord");
        let Core::Case { alts, .. } = &f.body else { panic!("expected outer Case") };
        let Core::Case { alts: inner_alts, .. } = &*alts[0].body else {
            panic!("expected sunk inner Case without premature Release, got {:?}", alts[0].body);
        };
        assert!(
            matches!(*inner_alts[0].body, Core::Var(LocalId(1))),
            "EQ arm must return t untouched, got {:?}",
            inner_alts[0].body
        );
        match &*inner_alts[1].body {
            Core::Release(rel) if rel.token.is_some() => {
                let Core::Reuse { already_set, .. } = &*rel.body else {
                    panic!("expected Reuse in LT arm, got {:?}", rel.body);
                };
                assert_eq!(already_set.as_slice(), &[1, 2], "LT arm must skip storing k and r");
            }
            other => panic!("expected Release+Reuse in LT arm, got {:?}", other),
        }
        match &*inner_alts[2].body {
            Core::Release(rel) if rel.token.is_some() => {
                let Core::Reuse { already_set, .. } = &*rel.body else {
                    panic!("expected Reuse in GT arm, got {:?}", rel.body);
                };
                assert_eq!(already_set.as_slice(), &[0, 1], "GT arm must skip storing l and k");
            }
            other => panic!("expected Release+Reuse in GT arm, got {:?}", other),
        }
    }
}
