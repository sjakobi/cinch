//! Lambda-set flow analysis and closed-set devirtualization (Brandon et al.,
//! PLDI 2023, *Better Defunctionalization through Lambda Set Specialization*,
//! adapted to Cinch's uniform ABI-10 closure layout).
//!
//! Direct higher-order calls and fixed-depth records of functions are eliminated
//! by `specialise-arguments` + `known-constructor` + `known-closure-call` in
//! `crate::simplify`. This pass handles the remaining common functional pattern:
//! closures stored inside recursive, multi-site, or homogeneous data structures
//! (`List (I64 -> I64)`, `Option (a -> b)`, `List Action`, trees, queues).
//!
//! Because every ABI-10 `KIND_CLOSURE` block already carries:
//! - word 0 (`+0`): `ptrtoint (ptr @"<fn_id>.app" to i64)` (exact target tag)
//! - word 1 (`+8`): `arity_words`
//! - word 2 (`+16`): `filled_words` (`env_len`)
//! - word `3 + j`: captured environment word `j`
//!
//! a whole-program 0-CFA flow analysis over the unified lattice
//! `AbsVal = { lams: LamSet, ctors: CtorSet }` can prove that an indirect call
//! `f a1 .. an` only ever receives closures from a small closed finite set
//! `S = { (fn_0, env_0), ..., (fn_{k-1}, env_{k-1}) }` (`1 <= k <= 4`), and
//! rewrite the call into direct `Core::ClosureIs` + `Core::ClosureEnv` + direct
//! `Core::Global(fn_i)` calls — without changing closure layouts, breaking
//! separate compilation, or adding any runtime overhead when `k == 1`. Subsequent
//! simplifier iterations then inline the devirtualized lambda bodies directly
//! into the consumer loop.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::core::{
    CAlt, CBranch, CPat, Class, CmpOp, Core, FnDef, FnHints, FnMeta, GlobalId, ImportedLssSummary,
    JoinId, LocalId, LssStats, ParamContract, PrimOp, Program, UnitRepr,
};
use crate::types::Scalar;

/// Maximum finite lambda set tracked before widening to `Unknown` (Top).
const MAX_LAM_SET: usize = 16;
/// Maximum finite constructor-site set tracked before widening to `Unknown`.
const MAX_CTOR_SET: usize = 32;
/// Maximum finite dictionary set tracked before widening to `Unknown`.
const MAX_DICT_SET: usize = 8;
/// Maximum closed lambda-set cardinality to devirtualize into a linear cascade.
const MAX_DEVIRT: usize = 4;
/// Maximum closed lambda-set cardinality to devirtualize when eligible for
/// `#Defunc$W` ADT `Core::Case` -> LLVM `switch` lowering.
const MAX_WEB_DEVIRT: usize = 12;
/// Maximum known targets for guarded devirtualization when an open/external
/// source also flows to the call site (`exhaustive: false`).
const MAX_GUARDED_DEVIRT: usize = 2;
/// Maximum fixed-point iterations over the program.
const MAX_FIXPOINT_ITERS: usize = 24;
/// Maximum polyvariant clones per source function.
const MAX_POLY_CLONES_PER_FN: usize = 4;
/// Maximum total polyvariant clones created in one pass.
const MAX_TOTAL_POLY_CLONES: usize = 32;
/// Maximum Core AST node count for a function eligible for polyvariant cloning.
const MAX_POLY_BODY_NODES: usize = 200;
/// Maximum opt-in `#[specialize]` clones per source function.
const MAX_SPEC_CLONES_PER_FN: usize = 16;
/// Maximum total opt-in `#[specialize]` clones created in one round.
const MAX_TOTAL_SPEC_CLONES: usize = 128;
/// Maximum Core AST node count for an opt-in `#[specialize]` target function.
const MAX_SPEC_BODY_NODES: usize = 600;
/// Maximum constructor nesting depth in polyvariant call-site signatures.
const MAX_SIG_DEPTH: usize = 2;
/// Maximum factory clones per source factory function.
const MAX_FACTORY_CLONES_PER_FN: usize = 4;
/// Maximum total factory clones created in one pass.
const MAX_TOTAL_FACTORY_CLONES: usize = 16;
/// Maximum Core AST node count for a function eligible for 1-CFA factory cloning.
const MAX_FACTORY_BODY_NODES: usize = 80;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct ClosureTarget {
    fn_id: String,
    env_len: usize,
    classes: Vec<Class>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum LamSet {
    Finite(BTreeSet<ClosureTarget>),
    /// External/unknown closures may flow here alongside up to `MAX_LAM_SET`
    /// explicitly observed local targets (enables guarded devirtualization).
    OpenWith(BTreeSet<ClosureTarget>),
    Unknown,
}

impl LamSet {
    fn bottom() -> Self {
        LamSet::Finite(BTreeSet::new())
    }

    fn open_empty() -> Self {
        LamSet::OpenWith(BTreeSet::new())
    }

    fn singleton(t: ClosureTarget) -> Self {
        let mut s = BTreeSet::new();
        s.insert(t);
        LamSet::Finite(s)
    }

    #[crate::grows_stack]
    fn insert(&mut self, t: ClosureTarget) -> bool {
        match self {
            LamSet::Unknown => false,
            LamSet::Finite(s) | LamSet::OpenWith(s) => {
                if s.contains(&t) {
                    return false;
                }
                if s.len() + 1 > MAX_LAM_SET {
                    *self = LamSet::Unknown;
                    return true;
                }
                s.insert(t)
            }
        }
    }

    fn join_from(&mut self, other: &LamSet) -> bool {
        match (&mut *self, other) {
            (LamSet::Unknown, _) => false,
            (_, LamSet::Unknown) => {
                *self = LamSet::Unknown;
                true
            }
            (LamSet::Finite(a), LamSet::Finite(b)) => {
                let before = a.len();
                for t in b {
                    if !a.contains(t) {
                        if a.len() + 1 > MAX_LAM_SET {
                            *self = LamSet::Unknown;
                            return true;
                        }
                        a.insert(t.clone());
                    }
                }
                a.len() != before
            }
            (LamSet::OpenWith(a), LamSet::Finite(b))
            | (LamSet::OpenWith(a), LamSet::OpenWith(b)) => {
                let before = a.len();
                for t in b {
                    if !a.contains(t) {
                        if a.len() + 1 > MAX_LAM_SET {
                            *self = LamSet::Unknown;
                            return true;
                        }
                        a.insert(t.clone());
                    }
                }
                a.len() != before
            }
            (LamSet::Finite(a), LamSet::OpenWith(b)) => {
                let mut merged = std::mem::take(a);
                for t in b {
                    if !merged.contains(t) {
                        if merged.len() + 1 > MAX_LAM_SET {
                            *self = LamSet::Unknown;
                            return true;
                        }
                        merged.insert(t.clone());
                    }
                }
                *self = LamSet::OpenWith(merged);
                true
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct CtorSiteId(usize);

#[derive(Clone, Debug, PartialEq, Eq)]
enum CtorSet {
    Finite(BTreeSet<CtorSiteId>),
    Unknown,
}

impl CtorSet {
    fn bottom() -> Self {
        CtorSet::Finite(BTreeSet::new())
    }

    fn singleton(id: CtorSiteId) -> Self {
        let mut s = BTreeSet::new();
        s.insert(id);
        CtorSet::Finite(s)
    }

    fn join_from(&mut self, other: &CtorSet) -> bool {
        match (&mut *self, other) {
            (CtorSet::Unknown, _) => false,
            (_, CtorSet::Unknown) => {
                *self = CtorSet::Unknown;
                true
            }
            (CtorSet::Finite(a), CtorSet::Finite(b)) => {
                let before = a.len();
                for &id in b {
                    if !a.contains(&id) {
                        if a.len() + 1 > MAX_CTOR_SET {
                            *self = CtorSet::Unknown;
                            return true;
                        }
                        a.insert(id);
                    }
                }
                a.len() != before
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct DictTarget {
    inst_id: String,
    classes: Vec<Class>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum DictSet {
    Finite(BTreeSet<DictTarget>),
    Unknown,
}

impl DictSet {
    fn bottom() -> Self {
        DictSet::Finite(BTreeSet::new())
    }

    fn singleton(t: DictTarget) -> Self {
        let mut s = BTreeSet::new();
        s.insert(t);
        DictSet::Finite(s)
    }

    fn join_from(&mut self, other: &DictSet) -> bool {
        match (&mut *self, other) {
            (DictSet::Unknown, _) => false,
            (_, DictSet::Unknown) => {
                *self = DictSet::Unknown;
                true
            }
            (DictSet::Finite(a), DictSet::Finite(b)) => {
                let before = a.len();
                for t in b {
                    if !a.contains(t) {
                        if a.len() + 1 > MAX_DICT_SET {
                            *self = DictSet::Unknown;
                            return true;
                        }
                        a.insert(t.clone());
                    }
                }
                a.len() != before
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct AbsVal {
    lams: LamSet,
    ctors: CtorSet,
    dicts: DictSet,
}

impl AbsVal {
    #[crate::grows_stack]
    fn bottom() -> Self {
        AbsVal { lams: LamSet::bottom(), ctors: CtorSet::bottom(), dicts: DictSet::bottom() }
    }

    fn top() -> Self {
        AbsVal { lams: LamSet::open_empty(), ctors: CtorSet::Unknown, dicts: DictSet::Unknown }
    }

    fn lam(t: ClosureTarget) -> Self {
        AbsVal { lams: LamSet::singleton(t), ctors: CtorSet::bottom(), dicts: DictSet::bottom() }
    }

    fn ctor(id: CtorSiteId) -> Self {
        AbsVal { lams: LamSet::bottom(), ctors: CtorSet::singleton(id), dicts: DictSet::bottom() }
    }

    fn dict(t: DictTarget) -> Self {
        AbsVal { lams: LamSet::bottom(), ctors: CtorSet::bottom(), dicts: DictSet::singleton(t) }
    }

    #[crate::grows_stack]
    fn join_from(&mut self, other: &AbsVal) -> bool {
        let a = self.lams.join_from(&other.lams);
        let b = self.ctors.join_from(&other.ctors);
        let c = self.dicts.join_from(&other.dicts);
        a || b || c
    }
}

struct CtorSite {
    ctor_name: String,
    data_name: Option<String>,
    tag: usize,
    arity: usize,
    fields: Vec<AbsVal>,
}

/// Whether `op` is a pure scalar primitive whose return value is never a
/// closure or ADT block and whose arguments never escape as closures.
fn is_pure_scalar_prim(op: PrimOp) -> bool {
    matches!(
        op,
        PrimOp::Arith { .. }
            | PrimOp::Neg { .. }
            | PrimOp::Bit { .. }
            | PrimOp::BitNot { .. }
            | PrimOp::BitScan { .. }
            | PrimOp::Rotate { .. }
            | PrimOp::Shift { .. }
            | PrimOp::Cmp { .. }
            | PrimOp::NotBool
            | PrimOp::AndBool
            | PrimOp::OrBool
            | PrimOp::EqBool
            | PrimOp::NeBool
            | PrimOp::Nat(_)
            | PrimOp::Int(_)
            | PrimOp::CharToU32
            | PrimOp::Bound { .. }
            | PrimOp::Sym(_)
            | PrimOp::WordCmp { .. }
            | PrimOp::WordOp {
                op: crate::core::WordOp::TestMask
                    | crate::core::WordOp::And
                    | crate::core::WordOp::Or
                    | crate::core::WordOp::Shl
                    | crate::core::WordOp::Shr
                    | crate::core::WordOp::Ushr
                    | crate::core::WordOp::Add
                    | crate::core::WordOp::Sub
                    | crate::core::WordOp::NanCanon,
            }
    )
}

fn is_single_word_concrete(c: Class) -> bool {
    matches!(c, Class::Raw | Class::Obj | Class::TObj)
}

fn symbol_in_external_modules(sym: &str, ext_mods: &[String]) -> bool {
    ext_mods.iter().any(|m| {
        sym.strip_prefix(m.as_str())
            .is_some_and(|rest| rest.starts_with('.'))
    })
}

struct FnInfo {
    arity: usize,
    params: Vec<Class>,
    result: Option<Class>,
    definable: bool,
    external_callable: bool,
}

struct InstInfo {
    subdict_count: usize,
    methods: Vec<String>,
    /// Per method slot: whether the slot's closure also saves dictionary
    /// values (`FnDef::repr.dictionary_values`, `crate::dictionary_values`):
    /// the dictionary computes them when it is built, and the method unit
    /// takes them ahead of the subdictionaries.
    valued: Vec<bool>,
    tparams: usize,
    own: Vec<usize>,
}

struct Analyzer {
    first_loss: Option<String>,
    /// Function metadata for every locally defined unit in `program.fns`.
    fns: HashMap<String, FnInfo>,
    /// Instance dictionary metadata: instance id -> methods & subdict count.
    instances: HashMap<String, InstInfo>,
    /// Constructor metadata: ctor unit name -> (tag, arity).
    ctors: HashMap<String, (usize, usize)>,
    /// Constructor owner data type: ctor unit name -> data name.
    ctor_data: HashMap<String, String>,
    /// Constructor allocation sites indexed by AST pointer address during the
    /// read-only analysis pass.
    site_by_ptr: HashMap<usize, CtorSiteId>,
    sites: Vec<CtorSite>,
    /// Per-unit local abstract values (indices `0..arity` are parameters).
    locals: HashMap<String, HashMap<LocalId, AbsVal>>,
    /// Per-unit join-point parameter abstract values.
    join_params: HashMap<String, HashMap<(JoinId, usize), AbsVal>>,
    /// Per-unit return abstract values.
    returns: HashMap<String, AbsVal>,
    /// Whether any lattice entry grew during the current fixed-point iteration.
    changed: bool,
    /// Closure targets already marked as escaped (their remaining params are `Top`).
    escaped_lams: HashSet<(String, usize)>,
    /// Constructor sites already marked as escaped (their fields have escaped).
    escaped_sites: HashSet<CtorSiteId>,
    /// Entry/export/method/foreign/quoted roots seeded at Top.
    top_units: HashSet<String>,
    /// Closure targets stored in evidence-handler vtables (`EvOp::Push`/`PushEx`),
    /// which must retain their closure-block ABI for runtime `VtableSlot` dispatch.
    ev_vtable_targets: HashSet<(String, usize)>,
    /// Closures built or entered implicitly by generic apply. Only the
    /// final layout pass needs these facts, after devirtualization.
    runtime_targets: Option<HashSet<TargetKey>>,
    /// Higher-order summaries imported from external `.cpk` package objects.
    imported_lss: BTreeMap<String, ImportedLssSummary>,
}

const EV_ID_TARGET: &str = "#ev$id";

impl Analyzer {
    #[crate::grows_stack]
    fn new(program: &Program) -> Self {
        let mut fns = HashMap::new();
        let mut ctors = HashMap::new();
        let mut ctor_data = HashMap::new();
        for f in &program.fns {
            if let Some((tag, arity)) = f.ctor {
                ctors.insert(f.id.to_string(), (tag, arity));
                if let Some(d) = &f.repr.data {
                    ctor_data.insert(f.id.to_string(), d.clone());
                }
            }
            let is_ext = symbol_in_external_modules(&f.id.symbol(), &program.external_modules)
                || program.imported_units.contains_key(f.id.as_str());
            let definable = f.prim.is_none() && f.ctor.is_none() && !f.meta.prim_body && !is_ext;
            let external_callable =
                f.prim.is_none() && f.ctor.is_none() && !f.meta.prim_body && is_ext;
            fns.insert(
                f.id.to_string(),
                FnInfo {
                    arity: f.params.len(),
                    params: f.repr.params.clone(),
                    result: f.repr.result,
                    definable,
                    external_callable,
                },
            );
        }
        for (sym, u) in &program.imported_units {
            if ctors.contains_key(sym) || sym.ends_with(".mk") {
                continue;
            }
            fns.entry(sym.clone()).or_insert_with(|| FnInfo {
                arity: u.params.len(),
                params: u.params.clone(),
                result: u.result,
                definable: false,
                external_callable: true,
            });
        }
        let valued_units: HashSet<&str> = program
            .fns
            .iter()
            .filter(|f| !f.repr.dictionary_values.is_empty())
            .map(|f| f.id.as_str())
            .collect();
        let mut instances = HashMap::new();
        for inst in &program.instances {
            instances.insert(
                inst.id.to_string(),
                InstInfo {
                    subdict_count: inst.subdict_count,
                    methods: inst.methods.iter().map(|m| m.to_string()).collect(),
                    valued: inst.methods.iter().map(|m| valued_units.contains(m.as_str())).collect(),
                    tparams: inst.tparams,
                    own: inst.own.clone(),
                },
            );
        }
        for (inst_id, dict) in &program.imported_dictionaries {
            if dict.values.is_empty() && !instances.contains_key(inst_id) {
                let methods: Vec<String> = dict.methods.iter().map(|(m, _)| m.clone()).collect();
                let valued = methods.iter().map(|m| valued_units.contains(m.as_str())).collect();
                instances.insert(
                    inst_id.clone(),
                    InstInfo {
                        subdict_count: dict.context_arity,
                        methods,
                        valued,
                        tparams: 0,
                        own: Vec::new(),
                    },
                );
            }
        }
        Analyzer {
            first_loss: None,
            fns,
            instances,
            ctors,
            ctor_data,
            site_by_ptr: HashMap::new(),
            sites: Vec::new(),
            locals: HashMap::new(),
            join_params: HashMap::new(),
            returns: HashMap::new(),
            changed: false,
            escaped_lams: HashSet::new(),
            escaped_sites: HashSet::new(),
            top_units: HashSet::new(),
            ev_vtable_targets: HashSet::new(),
            runtime_targets: None,
            imported_lss: program.imported_lss.clone(),
        }
    }

    fn eval_ev_prim_readonly(&self, unit: &str, op: crate::core::EvOp, args: &[Core]) -> AbsVal {
        use crate::core::EvOp;
        match op {
            EvOp::EntryMarker
            | EvOp::EntrySlotAborts
            | EvOp::EntrySlotMode
            | EvOp::IsYielding
            | EvOp::IsCaught
            | EvOp::YieldSlot
            | EvOp::Push
            | EvOp::PushEx
            | EvOp::Pop
            | EvOp::Lookup
            | EvOp::Abort
            | EvOp::Capture
            | EvOp::TraceSite | EvOp::TraceTail | EvOp::CleanupSite
            | EvOp::RestoreTrace | EvOp::TracePrompt | EvOp::BeginAttachment | EvOp::EndCleanup | EvOp::Attach | EvOp::EnterCause | EvOp::LeaveCause
            | EvOp::YieldRehandle => AbsVal::bottom(),
            EvOp::TakeTrace => AbsVal::top(),
            EvOp::IdClosure => AbsVal::lam(ClosureTarget {
                fn_id: EV_ID_TARGET.to_string(),
                env_len: 0,
                classes: Vec::new(),
            }),
            EvOp::VtableSlot
            | EvOp::TakeYieldArg
            | EvOp::YieldExtend
            | EvOp::TakeYieldCont => {
                let _ = (unit, args);
                AbsVal::top()
            }
        }
    }

    fn mark_ev_vtable_push(&mut self, h_val: &AbsVal, capture_mask: Option<u64>) {
        if let CtorSet::Finite(sids) = &h_val.ctors {
            let sids: Vec<CtorSiteId> = sids.iter().copied().collect();
            for sid in sids {
                self.escaped_sites.insert(sid);
                let fields = self.sites[sid.0].fields.clone();
                for (slot_idx, fv) in fields.iter().enumerate() {
                    if let LamSet::Finite(targets) | LamSet::OpenWith(targets) = &fv.lams {
                        let targets: Vec<ClosureTarget> = targets.iter().cloned().collect();
                        for t in targets {
                            self.ev_vtable_targets.insert((t.fn_id.clone(), t.env_len));
                            if self.escaped_lams.insert((t.fn_id.clone(), t.env_len)) {
                                if let Some(arity) = self.fns.get(&t.fn_id).map(|i| i.arity) {
                                    if slot_idx == 0 {
                                        if capture_mask != Some(0) {
                                            for j in t.env_len..arity {
                                                self.join_local(&t.fn_id, LocalId(j), &AbsVal::top());
                                            }
                                        }
                                    } else {
                                        let captures_k = slot_idx >= 64
                                            || capture_mask.is_none_or(|m| (m & (1u64 << slot_idx)) != 0);
                                        if t.env_len < arity {
                                            let last_param = arity - 1;
                                            for j in t.env_len..last_param {
                                                self.join_local(&t.fn_id, LocalId(j), &AbsVal::top());
                                            }
                                            let k_val = if captures_k {
                                                AbsVal::top()
                                            } else {
                                                AbsVal::lam(ClosureTarget {
                                                    fn_id: EV_ID_TARGET.to_string(),
                                                    env_len: 0,
                                                    classes: Vec::new(),
                                                })
                                            };
                                            self.join_local(&t.fn_id, LocalId(last_param), &k_val);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    let non_lam = AbsVal {
                        lams: LamSet::bottom(),
                        ctors: fv.ctors.clone(),
                        dicts: fv.dicts.clone(),
                    };
                    self.mark_escape(&non_lam);
                }
            }
        }
        let direct = AbsVal {
            lams: h_val.lams.clone(),
            ctors: CtorSet::bottom(),
            dicts: h_val.dicts.clone(),
        };
        self.mark_escape(&direct);
    }

    fn is_local_definable(&self, id: &str) -> bool {
        self.fns.get(id).is_some_and(|i| i.definable)
    }

    fn eval_imported_summary_val(
        &self,
        sum: &ImportedLssSummary,
        arg_vals: &[AbsVal],
    ) -> AbsVal {
        if !sum.ret_closed {
            return AbsVal::top();
        }
        let mut res = AbsVal {
            lams: LamSet::Finite(BTreeSet::new()),
            ctors: CtorSet::Unknown,
            dicts: DictSet::Unknown,
        };
        for (fn_id, env_len, _) in &sum.ret_targets {
            res.lams.insert(ClosureTarget {
                fn_id: fn_id.clone(),
                env_len: *env_len,
                classes: Vec::new(),
            });
        }
        for &p_idx in &sum.ret_params {
            if let Some(pv) = arg_vals.get(p_idx) {
                res.lams.join_from(&pv.lams);
            }
        }
        res
    }

    #[crate::grows_stack]
    fn register_sites(&mut self, e: &Core) {
        let ptr = e as *const Core as usize;
        match e {
            Core::Ctor(id, _) | Core::Global(id, _) => {
                if let Some(&(tag, 0)) = self.ctors.get(id.as_str()) {
                    let sid = CtorSiteId(self.sites.len());
                    self.sites.push(CtorSite {
                        ctor_name: id.to_string(),
                        data_name: self.ctor_data.get(id.as_str()).cloned(),
                        tag,
                        arity: 0,
                        fields: Vec::new(),
                    });
                    self.site_by_ptr.insert(ptr, sid);
                }
            }
            Core::App(head, args) => {
                if let Core::Ctor(id, _) | Core::Global(id, _) = &**head {
                    if let Some(&(tag, arity)) = self.ctors.get(id.as_str()) {
                        if args.len() == arity {
                            let sid = CtorSiteId(self.sites.len());
                            self.sites.push(CtorSite {
                                ctor_name: id.to_string(),
                                data_name: self.ctor_data.get(id.as_str()).cloned(),
                                tag,
                                arity,
                                fields: vec![AbsVal::bottom(); arity],
                            });
                            self.site_by_ptr.insert(ptr, sid);
                        }
                    }
                }
                self.register_sites(head);
                for a in args {
                    self.register_sites(a);
                }
            }
            Core::Reuse { ctor, args, .. } => {
                if let Some(&(tag, arity)) = self.ctors.get(ctor.as_str()) {
                    if args.len() == arity {
                        let sid = CtorSiteId(self.sites.len());
                        self.sites.push(CtorSite {
                            ctor_name: ctor.to_string(),
                            data_name: self.ctor_data.get(ctor.as_str()).cloned(),
                            tag,
                            arity,
                            fields: vec![AbsVal::bottom(); arity],
                        });
                        self.site_by_ptr.insert(ptr, sid);
                    }
                }
                for a in args {
                    self.register_sites(a);
                }
            }
            Core::Lam { env, .. } | Core::InstDict(_, env, _) => {
                for a in env {
                    self.register_sites(a);
                }
            }
            Core::Let(_, _, v, b) => {
                self.register_sites(v);
                self.register_sites(b);
            }
            Core::Join { body, rest, .. } => {
                self.register_sites(body);
                self.register_sites(rest);
            }
            Core::Jump { args, .. } => {
                for a in args {
                    self.register_sites(a);
                }
            }
            Core::If(c, t, f) => {
                self.register_sites(c);
                self.register_sites(&t.body);
                self.register_sites(&f.body);
            }
            Core::Case { scrut, alts } => {
                self.register_sites(scrut);
                for a in alts {
                    self.register_sites(&a.body);
                }
            }
            Core::DictProj(d, ..)
            | Core::Proj(d, _)
            | Core::ClosureIs { closure: d, .. }
            | Core::ClosureEnv { closure: d, .. }
            | Core::Demand(d, _)
            | Core::BoxGet(d, _)
            | Core::BoxClear(d, _)
            | Core::LazyInit(_, d)
            | Core::BoxInit(_, d, _)
            | Core::RefSet(_, d, _)
            | Core::Dup(_, _, d)
            | Core::Drop(_, _, d) => self.register_sites(d),
            Core::Release(rel) => { let d = &rel.body; self.register_sites(d) },
            Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => {
                for h in holes {
                    self.register_sites(h);
                }
            }
            _ => {}
        }
    }

    fn seed_boundaries(&mut self, program: &Program) {
        let open_program = program.main.is_none();
        let private_modules: HashSet<&str> =
            program.private_modules.iter().map(String::as_str).collect();
        let mut top_units: HashSet<String> = HashSet::new();
        if open_program {
            for f in &program.fns {
                if private_modules.is_empty()
                    || !crate::core::symbol_in_modules(&f.id.symbol(), &private_modules)
                {
                    top_units.insert(f.id.to_string());
                }
            }
        } else if let Some(m) = &program.main {
            top_units.insert(m.to_string());
        }
        for inst in &program.instances {
            for m in &inst.methods {
                top_units.insert(m.to_string());
            }
        }
        for name in program.foreigns.keys() {
            top_units.insert(name.clone());
        }
        // Any unit whose closure/name is referenced inside a quotation or
        // retained as a top-level export boundary starts at Top.
        for f in &program.fns {
            collect_quoted_units(&f.body, &mut top_units);
        }
        for name in &top_units {
            if let Some(info) = self.fns.get(name) {
                let arity = info.arity;
                for i in 0..arity {
                    self.join_local(name, LocalId(i), &AbsVal::top());
                }
            }
        }
        self.top_units = top_units;
    }

    fn join_local(&mut self, unit: &str, l: LocalId, val: &AbsVal) {
        let map = self.locals.entry(unit.to_string()).or_default();
        let entry = map.entry(l).or_insert_with(AbsVal::bottom);
        if entry.join_from(val) {
            self.changed = true;
        }
    }

    fn get_local(&self, unit: &str, l: LocalId) -> AbsVal {
        self.locals
            .get(unit)
            .and_then(|m| m.get(&l))
            .cloned()
            .unwrap_or_else(AbsVal::bottom)
    }

    fn join_return(&mut self, unit: &str, val: &AbsVal) {
        let entry = self
            .returns
            .entry(unit.to_string())
            .or_insert_with(AbsVal::bottom);
        if entry.join_from(val) {
            self.changed = true;
        }
    }

    fn get_return(&self, unit: &str) -> AbsVal {
        self.returns
            .get(unit)
            .cloned()
            .unwrap_or_else(AbsVal::bottom)
    }

    fn join_join_param(&mut self, unit: &str, jid: JoinId, idx: usize, val: &AbsVal) {
        let map = self.join_params.entry(unit.to_string()).or_default();
        let entry = map.entry((jid, idx)).or_insert_with(AbsVal::bottom);
        if entry.join_from(val) {
            self.changed = true;
        }
    }

    fn get_join_param(&self, unit: &str, jid: JoinId, idx: usize) -> AbsVal {
        self.join_params
            .get(unit)
            .and_then(|m| m.get(&(jid, idx)))
            .cloned()
            .unwrap_or_else(AbsVal::bottom)
    }

    fn join_site_field(&mut self, sid: CtorSiteId, idx: usize, val: &AbsVal) {
        let changed = self.sites[sid.0].fields[idx].join_from(val);
        if changed {
            self.changed = true;
            if self.escaped_sites.contains(&sid) {
                let v = self.sites[sid.0].fields[idx].clone();
                self.mark_escape(&v);
            }
        }
    }

    /// Soundly mark a value as escaping to an opaque sink (unknown call,
    /// primitive/foreign, mutable cell, dictionary, quotation). Any closure
    /// reachable from `val` may be invoked externally with unknown arguments.
    #[crate::grows_stack]
    fn mark_escape(&mut self, val: &AbsVal) {
        if let LamSet::Finite(targets) | LamSet::OpenWith(targets) = &val.lams {
            let targets: Vec<ClosureTarget> = targets.iter().cloned().collect();
            for t in targets {
                if self.escaped_lams.insert((t.fn_id.clone(), t.env_len)) {
                    if let Some(info) = self.fns.get(&t.fn_id) {
                        let arity = info.arity;
                        for j in t.env_len..arity {
                            self.join_local(&t.fn_id, LocalId(j), &AbsVal::top());
                        }
                    }
                }
            }
        }
        if let CtorSet::Finite(sids) = &val.ctors {
            let sids: Vec<CtorSiteId> = sids.iter().copied().collect();
            for sid in sids {
                if self.escaped_sites.insert(sid) {
                    let fields = self.sites[sid.0].fields.clone();
                    for f in &fields {
                        self.mark_escape(f);
                    }
                }
            }
        }
        if let DictSet::Finite(dicts) = &val.dicts {
            let dts: Vec<String> = dicts.iter().map(|d| d.inst_id.clone()).collect();
            for inst_id in dts {
                if let Some(inst) = self.instances.get(&inst_id) {
                    let sub = inst.subdict_count;
                    let methods = inst.methods.clone();
                    for m in methods {
                        if self.escaped_lams.insert((m.clone(), sub)) {
                            if let Some(info) = self.fns.get(&m) {
                                let arity = info.arity;
                                for j in sub..arity {
                                    self.join_local(&m, LocalId(j), &AbsVal::top());
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    fn resolve_dict_proj(&self, dv: &AbsVal, idx: usize) -> AbsVal {
        let DictSet::Finite(set) = &dv.dicts else {
            return AbsVal::top();
        };
        if set.is_empty() {
            return AbsVal::bottom();
        }
        let mut lams = BTreeSet::new();
        for dt in set {
            let Some(inst) = self.instances.get(&dt.inst_id) else {
                return AbsVal::top();
            };
            // A slot whose closure saves dictionary values holds words only
            // the built dictionary has, so it is not the bare method unit
            // over the subdictionaries.
            if inst.tparams != 0
                || !dt.classes.is_empty()
                || inst.own.get(idx).copied().unwrap_or(0) != 0
                || inst.valued.get(idx).copied().unwrap_or(true)
            {
                return AbsVal::top();
            }
            let Some(method_id) = inst.methods.get(idx) else {
                return AbsVal::top();
            };
            let Some(info) = self.fns.get(method_id) else {
                return AbsVal::top();
            };
            if !info.definable || info.arity <= inst.subdict_count {
                return AbsVal::top();
            }
            if lams.len() + 1 > MAX_LAM_SET {
                return AbsVal::top();
            }
            lams.insert(ClosureTarget {
                fn_id: method_id.clone(),
                env_len: inst.subdict_count,
                classes: dt.classes.clone(),
            });
        }
        AbsVal {
            lams: LamSet::Finite(lams),
            ctors: CtorSet::bottom(),
            dicts: DictSet::bottom(),
        }
    }

    fn eval_closure_env(&self, lams: &LamSet, index: usize) -> AbsVal {
        let LamSet::Finite(targets) = lams else {
            return AbsVal::top();
        };
        if targets.is_empty() {
            return AbsVal::bottom();
        }
        let mut res = AbsVal::bottom();
        for t in targets {
            let Some(info) = self.fns.get(&t.fn_id) else {
                return AbsVal::top();
            };
            if !info.definable || index >= t.env_len || index >= info.arity {
                return AbsVal::top();
            }
            res.join_from(&self.get_local(&t.fn_id, LocalId(index)));
        }
        res
    }

    fn narrow_for_closure_is(
        &self,
        unit: &str,
        narrowed: &HashMap<LocalId, LamSet>,
        cond: &Core,
    ) -> Option<(HashMap<LocalId, LamSet>, HashMap<LocalId, LamSet>)> {
        let Core::ClosureIs {
            closure,
            fn_id,
            env_len,
            check_env_len,
        } = cond
        else {
            return None;
        };
        let Core::Var(clo_var) = &**closure else {
            return None;
        };
        let cur_lams = narrowed
            .get(clo_var)
            .cloned()
            .unwrap_or_else(|| self.get_local(unit, *clo_var).lams);
        let mut then_narrowed = narrowed.clone();
        if *check_env_len {
            then_narrowed.insert(
                *clo_var,
                LamSet::singleton(ClosureTarget {
                    fn_id: fn_id.to_string(),
                    env_len: *env_len,
                    classes: Vec::new(),
                }),
            );
        } else if let LamSet::Finite(set) = &cur_lams {
            let filtered = set.iter().filter(|t| t.fn_id == fn_id.symbol()).cloned().collect();
            then_narrowed.insert(*clo_var, LamSet::Finite(filtered));
        }
        let mut else_narrowed = narrowed.clone();
        if let LamSet::Finite(set) = &cur_lams {
            let filtered = set
                .iter()
                .filter(|t| !(t.fn_id == fn_id.symbol() && (!*check_env_len || t.env_len == *env_len)))
                .cloned()
                .collect();
            else_narrowed.insert(*clo_var, LamSet::Finite(filtered));
        }
        Some((then_narrowed, else_narrowed))
    }

    fn note_escape(&mut self, unit: &str, args: &[AbsVal], missing: Option<&str>) {
        if self.first_loss.is_some() {
            return;
        }
        for (i, arg) in args.iter().enumerate() {
            if let LamSet::Finite(set) = &arg.lams {
                if let Some(target) = set.first() {
                    let reason = match missing {
                        Some(name) => format!("missing-summary at={name}"),
                        None => "escape at=indirect".to_owned(),
                    };
                    self.first_loss = Some(format!(
                        "{reason} arg={i} target={} in={unit}", target.fn_id
                    ));
                    break;
                }
            }
        }
    }

    fn branch_result(&mut self, unit: &str, mut yes: AbsVal, no: AbsVal) -> AbsVal {
        let closed = matches!((&yes.lams, &no.lams), (LamSet::Finite(_), LamSet::Finite(_)));
        yes.join_from(&no);
        if closed && matches!(yes.lams, LamSet::Unknown) && self.first_loss.is_none() {
            self.first_loss = Some(format!("budget at=if in={unit}"));
        }
        yes
    }

    // The result of under-application has no construction site in Core.
    // Record it here, while we still know which argument a callee returned.
    fn partial_target(&mut self, target: &ClosureTarget, env_len: usize) -> ClosureTarget {
        if let Some(runtime) = &mut self.runtime_targets {
            runtime.insert((target.fn_id.clone(), env_len));
        }
        ClosureTarget { env_len, ..target.clone() }
    }

    #[crate::grows_stack]
    fn eval_indirect_app(&mut self, unit: &str, hv: &AbsVal, arg_vals: &[AbsVal], depth: usize) -> AbsVal {
        // Excess arguments call the returned closure via its apply stub.
        if depth > 0 {
            if let (Some(runtime), LamSet::Finite(set) | LamSet::OpenWith(set)) =
                (&mut self.runtime_targets, &hv.lams)
            {
                runtime.extend(set.iter().map(|t| (t.fn_id.clone(), t.env_len)));
            }
        }
        if depth > 4 {
            // The rest of this call is opaque. Its callee and any functions
            // it returns must still be callable by the runtime.
            self.mark_escape(hv);
            for a in arg_vals {
                self.mark_escape(a);
            }
            return AbsVal::top();
        }
        if !matches!(hv.lams, LamSet::Finite(_)) {
            self.note_escape(unit, arg_vals, None);
        }
        let targets = match &hv.lams {
            LamSet::Unknown => {
                for a in arg_vals {
                    self.mark_escape(a);
                }
                return AbsVal::top();
            }
            LamSet::OpenWith(set) => {
                for a in arg_vals {
                    self.mark_escape(a);
                }
                let mut res = AbsVal::top();
                for t in set {
                    if let Some(info) = self.fns.get(&t.fn_id) {
                        if info.definable && t.env_len <= info.arity {
                            let ar = info.arity;
                            let total = t.env_len + arg_vals.len();
                            if total <= ar {
                                for (k, a) in arg_vals.iter().enumerate() {
                                    self.join_local(&t.fn_id, LocalId(t.env_len + k), a);
                                }
                                if total == ar {
                                    let ret = self.get_return(&t.fn_id);
                                    res.join_from(&ret);
                                } else {
                                    res.lams.insert(self.partial_target(t, total));
                                }
                            } else {
                                let need = ar - t.env_len;
                                for (k, a) in arg_vals[..need].iter().enumerate() {
                                    self.join_local(&t.fn_id, LocalId(t.env_len + k), a);
                                }
                                // Open calls do not track the remaining applications.
                                self.mark_escape(&self.get_return(&t.fn_id));
                            }
                        }
                    }
                }
                return res;
            }
            LamSet::Finite(set) => set.iter().cloned().collect::<Vec<_>>(),
        };
        let mut res = AbsVal::bottom();
        for t in targets {
            let Some(info) = self.fns.get(&t.fn_id) else {
                for a in arg_vals {
                    self.mark_escape(a);
                }
                res.join_from(&AbsVal::top());
                continue;
            };
            if !info.definable || t.env_len > info.arity {
                if !info.definable && t.env_len == 0 && arg_vals.len() >= info.arity {
                    let ar = info.arity;
                    if let Some(sum) = self.imported_lss.get(&t.fn_id).cloned() {
                        for (k, a) in arg_vals[..ar].iter().enumerate() {
                            if sum.called_params.get(k).copied().unwrap_or(true) {
                                self.mark_escape(a);
                            }
                        }
                        let ret = self.eval_imported_summary_val(&sum, &arg_vals[..ar]);
                        if arg_vals.len() == ar {
                            res.join_from(&ret);
                        } else {
                            let tail_res = self.eval_indirect_app(unit, &ret, &arg_vals[ar..], depth + 1);
                            res.join_from(&tail_res);
                        }
                        continue;
                    }
                }
                for a in arg_vals {
                    self.mark_escape(a);
                }
                res.join_from(&AbsVal::top());
                continue;
            }
            let ar = info.arity;
            let total = t.env_len + arg_vals.len();
            if total == ar {
                for (k, a) in arg_vals.iter().enumerate() {
                    self.join_local(&t.fn_id, LocalId(t.env_len + k), a);
                }
                let ret = self.get_return(&t.fn_id);
                res.join_from(&ret);
            } else if total < ar {
                for (k, a) in arg_vals.iter().enumerate() {
                    self.join_local(&t.fn_id, LocalId(t.env_len + k), a);
                }
                res.lams.insert(self.partial_target(&t, total));
            } else {
                let need = ar - t.env_len;
                for (k, a) in arg_vals[..need].iter().enumerate() {
                    self.join_local(&t.fn_id, LocalId(t.env_len + k), a);
                }
                let ret = self.get_return(&t.fn_id);
                let tail_res = self.eval_indirect_app(unit, &ret, &arg_vals[need..], depth + 1);
                res.join_from(&tail_res);
            }
        }
        res
    }

    fn eval(&mut self, unit: &str, e: &Core) -> AbsVal {
        let empty = HashMap::new();
        self.eval_with_narrowing(unit, e, &empty)
    }

    #[crate::grows_stack]
    fn eval_with_narrowing(
        &mut self,
        unit: &str,
        e: &Core,
        narrowed: &HashMap<LocalId, LamSet>,
    ) -> AbsVal {
        let ptr = e as *const Core as usize;
        match e {
            Core::Int(_)
            | Core::Wide(_)
            | Core::ConstBig { .. }
            | Core::ConstBytes(_)
            | Core::ConstString { .. }
            | Core::ConstSym(_)
            | Core::Bool(_)
            | Core::Unit
            | Core::Fault
            | Core::EvAllocEntry
            | Core::Bubble
            | Core::Zero(_)
            | Core::SyntaxLit(..)
            | Core::StrLit(_)
            | Core::LazyAlloc
            | Core::BoxAlloc => AbsVal::bottom(),
            Core::SpliceVal(_) | Core::Prim(_) | Core::Foreign(_) => AbsVal::top(),
            Core::Var(l) => {
                let mut v = self.get_local(unit, *l);
                if let Some(nl) = narrowed.get(l) {
                    v.lams = nl.clone();
                }
                v
            }
            Core::Ctor(id, _) => {
                if let Some(&sid) = self.site_by_ptr.get(&ptr) {
                    AbsVal::ctor(sid)
                } else {
                    // Non-nullary constructor used as a first-class function value.
                    let _ = id;
                    AbsVal::top()
                }
            }
            Core::Global(id, classes) => {
                if let Some(info) = self.fns.get(id.as_str()) {
                    if !info.definable {
                        if let Some(&sid) = self.site_by_ptr.get(&ptr) {
                            AbsVal::ctor(sid)
                        } else if info.external_callable && info.arity > 0 {
                            AbsVal::lam(ClosureTarget {
                                fn_id: id.to_string(),
                                env_len: 0,
                                classes: classes.clone(),
                            })
                        } else if info.external_callable && info.arity == 0 {
                            if let Some(sum) = self.imported_lss.get(id.as_str()) {
                                self.eval_imported_summary_val(sum, &[])
                            } else {
                                AbsVal::top()
                            }
                        } else {
                            AbsVal::top()
                        }
                    } else if info.arity == 0 {
                        self.get_return(&id.symbol())
                    } else {
                        AbsVal::lam(ClosureTarget {
                            fn_id: id.to_string(),
                            env_len: 0,
                            classes: classes.clone(),
                        })
                    }
                } else if self.instances.contains_key(id.as_str()) {
                    AbsVal::dict(DictTarget {
                        inst_id: id.to_string(),
                        classes: classes.clone(),
                    })
                } else {
                    AbsVal::top()
                }
            }
            Core::Lam { fn_id, env, classes } => {
                let env_vals: Vec<AbsVal> = env
                    .iter()
                    .map(|a| self.eval_with_narrowing(unit, a, narrowed))
                    .collect();
                if let Some(info) = self.fns.get(fn_id.as_str()) {
                    if info.definable && env.len() <= info.arity {
                        for (j, v) in env_vals.iter().enumerate() {
                            self.join_local(&fn_id.symbol(), LocalId(j), v);
                        }
                        return AbsVal::lam(ClosureTarget {
                            fn_id: fn_id.to_string(),
                            env_len: env.len(),
                            classes: classes.to_vec(),
                        });
                    }
                }
                for v in &env_vals {
                    self.mark_escape(v);
                }
                AbsVal::top()
            }
            Core::App(head, args) => {
                let arg_vals: Vec<AbsVal> = args
                    .iter()
                    .map(|a| self.eval_with_narrowing(unit, a, narrowed))
                    .collect();
                match &**head {
                    Core::Ctor(..) => {
                        if let Some(&sid) = self.site_by_ptr.get(&ptr) {
                            for (j, v) in arg_vals.iter().enumerate() {
                                self.join_site_field(sid, j, v);
                            }
                            return AbsVal::ctor(sid);
                        }
                        for v in &arg_vals {
                            self.mark_escape(v);
                        }
                        AbsVal::top()
                    }
                    Core::Prim(op) => {
                        if matches!(
                            op,
                            PrimOp::WordOp {
                                op: crate::core::WordOp::TagOr | crate::core::WordOp::Untag
                            }
                        ) {
                            arg_vals.first().cloned().unwrap_or_else(AbsVal::top)
                        } else if let PrimOp::Ev { op: ev_op, .. } = op {
                            use crate::core::EvOp;
                            match ev_op {
                                EvOp::EntryMarker
                                | EvOp::EntrySlotAborts
                                | EvOp::EntrySlotMode
                                | EvOp::IsYielding
                                | EvOp::IsCaught
                                | EvOp::YieldSlot
                                | EvOp::IdClosure
                                | EvOp::TraceSite | EvOp::TraceTail | EvOp::CleanupSite
                                | EvOp::RestoreTrace | EvOp::TracePrompt | EvOp::BeginAttachment | EvOp::EndCleanup | EvOp::Attach | EvOp::EnterCause | EvOp::LeaveCause
                                | EvOp::TakeTrace
                                | EvOp::VtableSlot => {}
                                EvOp::Push | EvOp::PushEx => {
                                    let cap_mask = if *ev_op == EvOp::Push {
                                        Some(0)
                                    } else {
                                        match args.get(4) {
                                            Some(Core::Int(m)) if *m >= 0 => Some(*m as u64),
                                            _ => None,
                                        }
                                    };
                                    for (idx, v) in arg_vals.iter().enumerate() {
                                        if idx == 2 {
                                            self.mark_ev_vtable_push(v, cap_mask);
                                        } else {
                                            self.mark_escape(v);
                                        }
                                    }
                                }
                                EvOp::Pop
                                | EvOp::Lookup
                                | EvOp::Abort
                                | EvOp::Capture
                                | EvOp::YieldRehandle
                                | EvOp::TakeYieldArg
                                | EvOp::YieldExtend
                                | EvOp::TakeYieldCont => {
                                    for v in &arg_vals {
                                        self.mark_escape(v);
                                    }
                                }
                            }
                            self.eval_ev_prim_readonly(unit, *ev_op, args)
                        } else if is_pure_scalar_prim(*op) {
                            AbsVal::bottom()
                        } else {
                            for v in &arg_vals {
                                self.mark_escape(v);
                            }
                            AbsVal::top()
                        }
                    }
                    Core::Foreign(_) => {
                        for v in &arg_vals {
                            self.mark_escape(v);
                        }
                        AbsVal::top()
                    }
                    Core::Global(id, classes) => {
                        if let Some(&sid) = self.site_by_ptr.get(&ptr) {
                            for (j, v) in arg_vals.iter().enumerate() {
                                self.join_site_field(sid, j, v);
                            }
                            return AbsVal::ctor(sid);
                        }
                        let Some(info) = self.fns.get(id.as_str()) else {
                            for v in &arg_vals {
                                self.mark_escape(v);
                            }
                            return AbsVal::top();
                        };
                        if !info.definable {
                            let ar = info.arity;
                            if info.external_callable && !self.imported_lss.contains_key(id.as_str()) {
                                self.note_escape(unit, &arg_vals, Some(id.as_str()));
                            }
                            if let Some(sum) = self.imported_lss.get(id.as_str()).cloned() {
                                if args.len() == ar {
                                    for (j, v) in arg_vals.iter().enumerate() {
                                        if sum.called_params.get(j).copied().unwrap_or(true) {
                                            self.mark_escape(v);
                                        }
                                    }
                                    return self.eval_imported_summary_val(&sum, &arg_vals);
                                } else if args.len() > ar {
                                    for (j, v) in arg_vals[..ar].iter().enumerate() {
                                        if sum.called_params.get(j).copied().unwrap_or(true) {
                                            self.mark_escape(v);
                                        }
                                    }
                                    let ret =
                                        self.eval_imported_summary_val(&sum, &arg_vals[..ar]);
                                    return self.eval_indirect_app(unit, &ret, &arg_vals[ar..], 0);
                                }
                            }
                            for v in &arg_vals {
                                self.mark_escape(v);
                            }
                            return AbsVal::top();
                        }
                        let ar = info.arity;
                        if args.len() == ar {
                            for (j, v) in arg_vals.iter().enumerate() {
                                self.join_local(&id.symbol(), LocalId(j), v);
                            }
                            self.get_return(&id.symbol())
                        } else if args.len() < ar {
                            for (j, v) in arg_vals.iter().enumerate() {
                                self.join_local(&id.symbol(), LocalId(j), v);
                            }
                            AbsVal::lam(ClosureTarget {
                                fn_id: id.to_string(),
                                env_len: args.len(),
                                classes: classes.clone(),
                            })
                        } else {
                            for (j, v) in arg_vals[..ar].iter().enumerate() {
                                self.join_local(&id.symbol(), LocalId(j), v);
                            }
                            let ret = self.get_return(&id.symbol());
                            self.eval_indirect_app(unit, &ret, &arg_vals[ar..], 0)
                        }
                    }
                    _ => {
                        let hv = self.eval_with_narrowing(unit, head, narrowed);
                        self.eval_indirect_app(unit, &hv, &arg_vals, 0)
                    }
                }
            }
            Core::Reuse { args, .. } => {
                let arg_vals: Vec<AbsVal> = args
                    .iter()
                    .map(|a| self.eval_with_narrowing(unit, a, narrowed))
                    .collect();
                if let Some(&sid) = self.site_by_ptr.get(&ptr) {
                    for (j, v) in arg_vals.iter().enumerate() {
                        self.join_site_field(sid, j, v);
                    }
                    return AbsVal::ctor(sid);
                }
                for v in &arg_vals {
                    self.mark_escape(v);
                }
                AbsVal::top()
            }
            Core::Let(l, _, v, body) => {
                let vv = self.eval_with_narrowing(unit, v, narrowed);
                self.join_local(unit, *l, &vv);
                let sub = narrowed_without(narrowed, &[*l]);
                self.eval_with_narrowing(unit, body, sub.as_ref().unwrap_or(narrowed))
            }
            Core::Join { id, params, body, rest } => {
                for (j, (p, _)) in params.iter().enumerate() {
                    let jp = self.get_join_param(unit, *id, j);
                    self.join_local(unit, *p, &jp);
                }
                let mut res = self.eval_with_narrowing(unit, rest, narrowed);
                let p_ids: Vec<LocalId> = params.iter().map(|(p, _)| *p).collect();
                let sub = narrowed_without(narrowed, &p_ids);
                let bv = self.eval_with_narrowing(unit, body, sub.as_ref().unwrap_or(narrowed));
                res.join_from(&bv);
                res
            }
            Core::Jump { id, args } => {
                for (j, a) in args.iter().enumerate() {
                    let av = self.eval_with_narrowing(unit, a, narrowed);
                    self.join_join_param(unit, *id, j, &av);
                }
                AbsVal::bottom()
            }
            Core::If(cond, then_b, else_b) => {
                let _ = self.eval_with_narrowing(unit, cond, narrowed);
                if let Some((then_n, else_n)) = self.narrow_for_closure_is(unit, narrowed, cond) {
                    let res = self.eval_with_narrowing(unit, &then_b.body, &then_n);
                    let ev = self.eval_with_narrowing(unit, &else_b.body, &else_n);
                    self.branch_result(unit, res, ev)
                } else {
                    let res = self.eval_with_narrowing(unit, &then_b.body, narrowed);
                    let ev = self.eval_with_narrowing(unit, &else_b.body, narrowed);
                    self.branch_result(unit, res, ev)
                }
            }
            Core::Case { scrut, alts } => {
                let sv = self.eval_with_narrowing(unit, scrut, narrowed);
                let mut res = AbsVal::bottom();
                for alt in alts {
                    let mut binders = Vec::new();
                    match &alt.pat {
                        CPat::Wild => {}
                        CPat::Var(l, _) => {
                            binders.push(*l);
                            self.join_local(unit, *l, &sv);
                        }
                        CPat::Con { tag, fields, .. } => {
                            binders.extend(fields.iter().copied());
                            match &sv.ctors {
                                CtorSet::Unknown => {
                                    for &f in fields {
                                        self.join_local(unit, f, &AbsVal::top());
                                    }
                                }
                                CtorSet::Finite(sids) => {
                                    let sids: Vec<CtorSiteId> = sids.iter().copied().collect();
                                    for sid in sids {
                                        if self.sites[sid.0].tag == *tag {
                                            if self.sites[sid.0].arity == fields.len() {
                                                for (j, &f) in fields.iter().enumerate() {
                                                    let fv = self.sites[sid.0].fields[j].clone();
                                                    self.join_local(unit, f, &fv);
                                                }
                                            } else {
                                                for &f in fields {
                                                    self.join_local(unit, f, &AbsVal::top());
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    let sub = narrowed_without(narrowed, &binders);
                    let av = self.eval_with_narrowing(unit, &alt.body, sub.as_ref().unwrap_or(narrowed));
                    res.join_from(&av);
                }
                res
            }
            Core::Proj(inner, field) => {
                let iv = self.eval_with_narrowing(unit, inner, narrowed);
                if field.mutable || field.access.is_some() {
                    return AbsVal::top();
                }
                match &iv.ctors {
                    CtorSet::Unknown => AbsVal::top(),
                    CtorSet::Finite(sids) => {
                        let mut res = AbsVal::bottom();
                        for &sid in sids {
                            if field.slot < self.sites[sid.0].arity {
                                res.join_from(&self.sites[sid.0].fields[field.slot]);
                            }
                        }
                        res
                    }
                }
            }
            Core::ClosureIs { closure, .. } => {
                let _ = self.eval_with_narrowing(unit, closure, narrowed);
                AbsVal::bottom()
            }
            Core::DictProj(dict, idx, ..) => {
                let dv = self.eval_with_narrowing(unit, dict, narrowed);
                self.resolve_dict_proj(&dv, *idx)
            }
            Core::ClosureEnv { closure, index, .. } => {
                let cv = self.eval_with_narrowing(unit, closure, narrowed);
                let eff_lams = match &**closure {
                    Core::Var(v) => narrowed.get(v).unwrap_or(&cv.lams),
                    _ => &cv.lams,
                };
                self.eval_closure_env(eff_lams, *index)
            }
            Core::Demand(closure, _)
            | Core::BoxGet(closure, _)
            | Core::BoxClear(closure, _) => {
                let _ = self.eval_with_narrowing(unit, closure, narrowed);
                AbsVal::top()
            }
            Core::InstDict(inst_id, subs, classes) => {
                for s in subs {
                    let sv = self.eval_with_narrowing(unit, s, narrowed);
                    self.mark_escape(&sv);
                }
                if self.instances.contains_key(inst_id.as_str()) {
                    AbsVal::dict(DictTarget {
                        inst_id: inst_id.to_string(),
                        classes: classes.to_vec(),
                    })
                } else {
                    AbsVal::top()
                }
            }
            Core::LazyInit(_, v) | Core::BoxInit(_, v, _) | Core::RefSet(_, v, _) => {
                let vv = self.eval_with_narrowing(unit, v, narrowed);
                self.mark_escape(&vv);
                AbsVal::bottom()
            }
            Core::Dup(_, _, body) | Core::Drop(_, _, body) => {
                self.eval_with_narrowing(unit, body, narrowed)
            }
            Core::Release(rel) => {
                let body = &rel.body;
                self.eval_with_narrowing(unit, body, narrowed)
            }
            Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => {
                for h in holes {
                    let hv = self.eval_with_narrowing(unit, h, narrowed);
                    self.mark_escape(&hv);
                }
                AbsVal::top()
            }
        }
    }

    /// Read-only evaluation of an expression against the converged fixed point.
    fn eval_readonly(&self, unit: &str, e: &Core) -> AbsVal {
        let empty = HashMap::new();
        self.eval_readonly_with_narrowing(unit, e, &empty)
    }

    #[crate::grows_stack]
    fn eval_readonly_with_narrowing(
        &self,
        unit: &str,
        e: &Core,
        narrowed: &HashMap<LocalId, LamSet>,
    ) -> AbsVal {
        let ptr = e as *const Core as usize;
        match e {
            Core::Var(l) => {
                let mut v = self.get_local(unit, *l);
                if let Some(nl) = narrowed.get(l) {
                    v.lams = nl.clone();
                }
                v
            }
            Core::Global(id, classes) => match self.fns.get(id.as_str()) {
                Some(info) if info.definable && info.arity == 0 => self.get_return(&id.symbol()),
                Some(info) if (info.definable || info.external_callable) && info.arity > 0 => {
                    AbsVal::lam(ClosureTarget {
                        fn_id: id.to_string(),
                        env_len: 0,
                        classes: classes.clone(),
                    })
                }
                Some(info) if info.external_callable && info.arity == 0 => {
                    match self.imported_lss.get(id.as_str()) {
                        Some(sum) => self.eval_imported_summary_val(sum, &[]),
                        None => AbsVal::top(),
                    }
                }
                None if self.instances.contains_key(id.as_str()) => AbsVal::dict(DictTarget {
                    inst_id: id.to_string(),
                    classes: classes.clone(),
                }),
                _ => AbsVal::top(),
            },
            Core::Lam { fn_id, env, classes } => match self.fns.get(fn_id.as_str()) {
                Some(info) if info.definable && env.len() <= info.arity => AbsVal::lam(ClosureTarget {
                    fn_id: fn_id.to_string(),
                    env_len: env.len(),
                    classes: classes.to_vec(),
                }),
                _ => AbsVal::top(),
            },
            Core::Ctor(..) => match self.site_by_ptr.get(&ptr) {
                Some(&sid) => AbsVal::ctor(sid),
                None => AbsVal::top(),
            },
            Core::InstDict(inst_id, _, classes) => {
                if self.instances.contains_key(inst_id.as_str()) {
                    AbsVal::dict(DictTarget {
                        inst_id: inst_id.to_string(),
                        classes: classes.to_vec(),
                    })
                } else {
                    AbsVal::top()
                }
            }
            Core::DictProj(dict, idx, ..) => {
                let dv = self.eval_readonly_with_narrowing(unit, dict, narrowed);
                self.resolve_dict_proj(&dv, *idx)
            }
            Core::Proj(inner, field) if !field.mutable && field.access.is_none() => {
                let iv = self.eval_readonly_with_narrowing(unit, inner, narrowed);
                match &iv.ctors {
                    CtorSet::Unknown => AbsVal::top(),
                    CtorSet::Finite(sids) => {
                        let mut res = AbsVal::bottom();
                        for &sid in sids {
                            if field.slot < self.sites[sid.0].arity {
                                res.join_from(&self.sites[sid.0].fields[field.slot]);
                            }
                        }
                        res
                    }
                }
            }
            Core::ClosureIs { .. } => AbsVal::bottom(),
            Core::ClosureEnv { closure, index, .. } => {
                let cv = self.eval_readonly_with_narrowing(unit, closure, narrowed);
                let eff_lams = match &**closure {
                    Core::Var(v) => narrowed.get(v).unwrap_or(&cv.lams),
                    _ => &cv.lams,
                };
                self.eval_closure_env(eff_lams, *index)
            }
            Core::App(head, args) => match &**head {
                Core::Global(id, classes) => {
                    if let Some(&sid) = self.site_by_ptr.get(&ptr) {
                        return AbsVal::ctor(sid);
                    }
                    match self.fns.get(id.as_str()) {
                        Some(info) if info.definable && args.len() == info.arity => self.get_return(&id.symbol()),
                        Some(info) if info.definable && args.len() < info.arity => AbsVal::lam(ClosureTarget {
                            fn_id: id.to_string(),
                            env_len: args.len(),
                            classes: classes.clone(),
                        }),
                        Some(info) if !info.definable && args.len() == info.arity => {
                            if let Some(sum) = self.imported_lss.get(id.as_str()) {
                                let arg_vals: Vec<AbsVal> = args
                                    .iter()
                                    .map(|a| self.eval_readonly_with_narrowing(unit, a, narrowed))
                                    .collect();
                                self.eval_imported_summary_val(sum, &arg_vals)
                            } else {
                                AbsVal::top()
                            }
                        }
                        _ => AbsVal::top(),
                    }
                }
                Core::Ctor(..) => match self.site_by_ptr.get(&ptr) {
                    Some(&sid) => AbsVal::ctor(sid),
                    None => AbsVal::top(),
                },
                Core::Prim(PrimOp::WordOp {
                    op: crate::core::WordOp::TagOr | crate::core::WordOp::Untag,
                }) => args
                    .first()
                    .map(|a| self.eval_readonly_with_narrowing(unit, a, narrowed))
                    .unwrap_or_else(AbsVal::top),
                Core::Prim(PrimOp::Ev { op: ev_op, .. }) => self.eval_ev_prim_readonly(unit, *ev_op, args),
                _ => AbsVal::top(),
            },
            Core::Let(l, _, _, body) => {
                let sub = narrowed_without(narrowed, &[*l]);
                self.eval_readonly_with_narrowing(unit, body, sub.as_ref().unwrap_or(narrowed))
            }
            Core::Dup(_, _, body) | Core::Drop(_, _, body) => {
                self.eval_readonly_with_narrowing(unit, body, narrowed)
            }
            Core::Release(rel) => {
                let body = &rel.body;
                self.eval_readonly_with_narrowing(unit, body, narrowed)
            }
            Core::If(c, t, f) => {
                if let Some((then_n, else_n)) = self.narrow_for_closure_is(unit, narrowed, c) {
                    let mut res = self.eval_readonly_with_narrowing(unit, &t.body, &then_n);
                    res.join_from(&self.eval_readonly_with_narrowing(unit, &f.body, &else_n));
                    res
                } else {
                    let mut res = self.eval_readonly_with_narrowing(unit, &t.body, narrowed);
                    res.join_from(&self.eval_readonly_with_narrowing(unit, &f.body, narrowed));
                    res
                }
            }
            Core::Case { alts, .. } => {
                let mut res = AbsVal::bottom();
                for a in alts {
                    let binders: Vec<LocalId> = match &a.pat {
                        CPat::Wild => Vec::new(),
                        CPat::Var(l, _) => vec![*l],
                        CPat::Con { fields, .. } => fields.to_vec(),
                    };
                    let sub = narrowed_without(narrowed, &binders);
                    res.join_from(&self.eval_readonly_with_narrowing(
                        unit,
                        &a.body,
                        sub.as_ref().unwrap_or(narrowed),
                    ));
                }
                res
            }
            _ => AbsVal::top(),
        }
    }

    fn run_fixpoint(&mut self, program: &Program) -> bool {
        for f in &program.fns {
            if self.is_local_definable(&f.id.symbol()) {
                self.register_sites(&f.body);
            }
        }
        self.seed_boundaries(program);
        for _ in 0..MAX_FIXPOINT_ITERS {
            self.changed = false;
            for f in &program.fns {
                if !self.is_local_definable(&f.id.symbol()) {
                    continue;
                }
                let rv = self.eval(&f.id.symbol(), &f.body);
                self.join_return(&f.id.symbol(), &rv);
            }
            // An unknown caller of an escaped closure can also observe its
            // result. In particular a delayed producer can return a record
            // of closures. All consumers of a field must agree on its ABI.
            // Revisit growing results, including transitive escapes where
            // the new closure has no remaining parameters to widen.
            let escaped = self.escaped_lams.len();
            let results: Vec<_> = self.escaped_lams.iter()
                .filter_map(|(id, _)| self.returns.get(id).cloned())
                .collect();
            for result in results {
                self.mark_escape(&result);
            }
            self.changed |= self.escaped_lams.len() != escaped;
            if !self.changed {
                return true;
            }
        }
        false
    }
}

fn narrowed_without(
    narrowed: &HashMap<LocalId, LamSet>,
    binders: &[LocalId],
) -> Option<HashMap<LocalId, LamSet>> {
    if binders.iter().any(|b| narrowed.contains_key(b)) {
        let mut copy = narrowed.clone();
        for b in binders {
            copy.remove(b);
        }
        Some(copy)
    } else {
        None
    }
}

#[crate::grows_stack]
fn collect_quoted_units(e: &Core, out: &mut HashSet<String>) {
    #[crate::grows_stack]
    fn walk_all(e: &Core, out: &mut HashSet<String>) {
        match e {
            Core::Global(id, _) => {
                out.insert(id.to_string());
            }
            Core::Lam { fn_id, env, .. } => {
                out.insert(fn_id.to_string());
                for a in env {
                    walk_all(a, out);
                }
            }
            Core::ClosureIs { closure, fn_id, .. } => {
                out.insert(fn_id.to_string());
                walk_all(closure, out);
            }
            Core::App(h, args) => {
                walk_all(h, out);
                for a in args {
                    walk_all(a, out);
                }
            }
            Core::InstDict(_, env, _) | Core::Reuse { args: env, .. } => {
                for a in env {
                    walk_all(a, out);
                }
            }
            Core::Let(_, _, v, b) => {
                walk_all(v, out);
                walk_all(b, out);
            }
            Core::Join { body, rest, .. } => {
                walk_all(body, out);
                walk_all(rest, out);
            }
            Core::Jump { args, .. } => {
                for a in args {
                    walk_all(a, out);
                }
            }
            Core::If(c, t, f) => {
                walk_all(c, out);
                walk_all(&t.body, out);
                walk_all(&f.body, out);
            }
            Core::Case { scrut, alts } => {
                walk_all(scrut, out);
                for a in alts {
                    walk_all(&a.body, out);
                }
            }
            Core::DictProj(d, ..)
            | Core::Proj(d, _)
            | Core::ClosureEnv { closure: d, .. }
            | Core::Demand(d, _)
            | Core::BoxGet(d, _)
            | Core::BoxClear(d, _)
            | Core::LazyInit(_, d)
            | Core::BoxInit(_, d, _)
            | Core::RefSet(_, d, _)
            | Core::Dup(_, _, d)
            | Core::Drop(_, _, d) => walk_all(d, out),
            Core::Release(rel) => { let d = &rel.body; walk_all(d, out) },
            Core::Quote { holes, body, .. } => {
                for h in holes {
                    walk_all(h, out);
                }
                if let Some(b) = body {
                    walk_all(b, out);
                }
            }
            Core::DeclsQuote { holes, .. } => {
                for h in holes {
                    walk_all(h, out);
                }
            }
            _ => {}
        }
    }
    match e {
        Core::Quote { holes, body, .. } => {
            for h in holes {
                collect_quoted_units(h, out);
            }
            if let Some(b) = body {
                walk_all(b, out);
            }
        }
        Core::DeclsQuote { holes, .. } => {
            for h in holes {
                collect_quoted_units(h, out);
            }
        }
        Core::App(h, args) => {
            collect_quoted_units(h, out);
            for a in args {
                collect_quoted_units(a, out);
            }
        }
        Core::Lam { env, .. } | Core::InstDict(_, env, _) | Core::Reuse { args: env, .. } => {
            for a in env {
                collect_quoted_units(a, out);
            }
        }
        Core::Let(_, _, v, b) => {
            collect_quoted_units(v, out);
            collect_quoted_units(b, out);
        }
        Core::Join { body, rest, .. } => {
            collect_quoted_units(body, out);
            collect_quoted_units(rest, out);
        }
        Core::Jump { args, .. } => {
            for a in args {
                collect_quoted_units(a, out);
            }
        }
        Core::If(c, t, f) => {
            collect_quoted_units(c, out);
            collect_quoted_units(&t.body, out);
            collect_quoted_units(&f.body, out);
        }
        Core::Case { scrut, alts } => {
            collect_quoted_units(scrut, out);
            for a in alts {
                collect_quoted_units(&a.body, out);
            }
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => collect_quoted_units(d, out),
        Core::Release(rel) => { let d = &rel.body; collect_quoted_units(d, out) },
        _ => {}
    }
}

fn is_trivial_arg(e: &Core) -> bool {
    matches!(e, Core::Var(_) | Core::Int(_) | Core::Bool(_) | Core::Unit)
}

#[crate::grows_stack]
fn approx_word_class(e: &Core, fns: &HashMap<String, FnInfo>) -> Option<Class> {
    match e {
        Core::Int(_) | Core::Bool(_) | Core::Unit => Some(Class::Raw),
        Core::ConstString { .. }
        | Core::ConstBytes(_)
        | Core::ConstSym(_)
        | Core::Ctor(..)
        | Core::Lam { .. } => Some(Class::Obj),
        Core::App(h, _) => match &**h {
            Core::Ctor(..) => Some(Class::Obj),
            Core::Global(gid, _) => fns.get(gid.as_str()).and_then(|info| info.result),
            Core::Prim(PrimOp::Ev { class, .. }) => Some(*class),
        Core::Prim(op) => Some(if is_pure_scalar_prim(*op) { Class::Raw } else { Class::Obj }),
            _ => None,
        },
        Core::Global(gid, _) => fns.get(gid.as_str()).and_then(|info| info.result),
        Core::Let(_, _, _, b) | Core::Dup(_, _, b) | Core::Drop(_, _, b) => {
            approx_word_class(b, fns)
        }
        _ => None,
    }
}

/// Build the direct call `fn_id(ClosureEnv(clo, 0, c0), ..., arg_exprs...)`,
/// supporting exact saturated calls, under-applied partial closures, and
/// over-applied curried calls, as well as caller-provided env substitution.
fn build_direct_call(
    clo_var: LocalId,
    target: &ClosureTarget,
    info: &FnInfo,
    arg_exprs: &[Core],
    known_clo_env: Option<&(String, Vec<Core>)>,
) -> Core {
    let mut env_args = Vec::with_capacity(target.env_len);
    if let Some((fid, kenv)) = known_clo_env {
        if fid == &target.fn_id && kenv.len() == target.env_len {
            env_args.extend(kenv.iter().cloned());
        } else {
            for j in 0..target.env_len {
                env_args.push(Core::ClosureEnv {
                    closure: Box::new(Core::Var(clo_var)),
                    index: j,
                    class: info.params[j],
                    borrowed: false,
                });
            }
        }
    } else {
        for j in 0..target.env_len {
            env_args.push(Core::ClosureEnv {
                closure: Box::new(Core::Var(clo_var)),
                index: j,
                class: info.params[j],
                borrowed: false,
            });
        }
    }
    let rem = info.arity.saturating_sub(target.env_len);
    if arg_exprs.len() < rem {
        env_args.extend(arg_exprs.iter().cloned());
        Core::Lam {
            fn_id: GlobalId::from_interned((target.fn_id.clone()).into()),
            env: (env_args).into(),
            classes: (target.classes.clone()).into(),
        }
    } else if arg_exprs.len() == rem {
        env_args.extend(arg_exprs.iter().cloned());
        Core::App(
            Box::new(Core::Global(GlobalId::from_interned((target.fn_id.clone()).into()), target.classes.clone())),
            env_args,
        )
    } else {
        env_args.extend(arg_exprs[..rem].iter().cloned());
        let sat = Core::App(
            Box::new(Core::Global(GlobalId::from_interned((target.fn_id.clone()).into()), target.classes.clone())),
            env_args,
        );
        Core::App(Box::new(sat), arg_exprs[rem..].to_vec())
    }
}

fn all_distinct_fn_ids(targets: &[ClosureTarget]) -> bool {
    let mut seen: HashSet<&str> = HashSet::with_capacity(targets.len());
    targets.iter().all(|t| seen.insert(t.fn_id.as_str()))
}

struct Plan {
    targets: Vec<ClosureTarget>,
    arg_classes: Vec<Class>,
    /// True if all targets in the closed lambda set matched cleanly (no
    /// fallback to `@__apply` needed on the final arm).
    exhaustive: bool,
    /// False when all targets in `targets` have distinct `fn_id`s, allowing
    /// `ClosureIs` to compare only the word-0 `.app` pointer.
    check_env_len: bool,
    /// True when the head is `DictProj` of a closed singleton zero-subdict
    /// dictionary, allowing direct rewrite without projecting the dictionary.
    skip_dict_proj: bool,
    /// When `Some(ar)`, the original `Core::App(Core::Global(..), args)` is
    /// over-applied (`args.len() > ar`), and the cascade devirtualizes the
    /// result of applying the first `ar` arguments to the remaining arguments.
    overapply_prefix: Option<usize>,
    /// True when the callee's lambda set is strictly `{ EV_ID_TARGET }`,
    /// allowing `Apply(k, [arg])` to rewrite directly to `arg`.
    identity_resumption: bool,
}

fn plan_devirt(
    analyzer: &Analyzer,
    main_id: Option<&str>,
    hv: &AbsVal,
    args: &[Core],
    closed_web_keys: &HashSet<TargetKey>,
) -> Option<Plan> {
    plan_devirt_inner(&analyzer.fns, main_id, hv, args, Some(closed_web_keys))
}

fn plan_devirt_inner(
    fns: &HashMap<String, FnInfo>,
    main_id: Option<&str>,
    hv: &AbsVal,
    args: &[Core],
    closed_web_keys: Option<&HashSet<TargetKey>>,
) -> Option<Plan> {
    let argc = args.len();
    let (set, exhaustive, cap) = match &hv.lams {
        LamSet::Finite(set) => {
            let web_ok = !set.is_empty()
                && set.len() <= MAX_WEB_DEVIRT
                && closed_web_keys.is_none_or(|keys| {
                    set.iter()
                        .all(|t| keys.contains(&(t.fn_id.clone(), t.env_len)))
                });
            (
                set,
                true,
                if web_ok { MAX_WEB_DEVIRT } else { MAX_DEVIRT },
            )
        }
        LamSet::OpenWith(set) => (set, false, MAX_GUARDED_DEVIRT),
        LamSet::Unknown => return None,
    };
    if set.is_empty() || set.len() > cap {
        return None;
    }
    let mut targets: Vec<ClosureTarget> = Vec::with_capacity(set.len());
    let mut common_ret: Option<Class> = None;
    let mut arg_classes: Vec<Option<Class>> = vec![None; argc];
    for t in set {
        if main_id.is_some_and(|m| m == t.fn_id) {
            return None;
        }
        let info = fns.get(&t.fn_id)?;
        // The original call remains the fallback for every open set.
        // Mismatched entries belong there, never in the exact-call arm.
        if !exhaustive && t.env_len.checked_add(argc) != Some(info.arity) {
            continue;
        }
        if (!info.definable && !info.external_callable) || t.env_len >= info.arity {
            return None;
        }
        let rem = info.arity - t.env_len;
        if !info.definable && argc < rem {
            // Do not synthesize under-applied `Core::Lam` over an external
            // function whose `.app` stub has internal linkage in its package.
            return None;
        }
        // Exact match is always valid; under- or over-applied currying requires a
        // closed finite lambda set (and under-applied requires a singleton target).
        if rem != argc {
            if !exhaustive {
                return None;
            }
            if argc < rem && set.len() != 1 {
                return None;
            }
            if argc > rem && !info.result.is_none_or(|c| matches!(c, Class::Obj | Class::TObj)) {
                return None;
            }
        }
        if !info.params.iter().all(|&c| is_single_word_concrete(c))
            || !info.result.is_none_or(is_single_word_concrete)
        {
            return None;
        }
        let take_n = rem.min(argc);
        for j in 0..take_n {
            let c = info.params[t.env_len + j];
            match arg_classes[j] {
                None => arg_classes[j] = Some(c),
                Some(prev) if prev != c => return None,
                Some(_) => {}
            }
        }
        if rem == argc {
            if let Some(rc) = info.result {
                match common_ret {
                    None => common_ret = Some(rc),
                    Some(prev_rc) if prev_rc != rc => return None,
                    Some(_) => {}
                }
            }
        }
        targets.push(t.clone());
    }
    let mut final_classes: Vec<Class> = Vec::with_capacity(argc);
    for (j, oc) in arg_classes.into_iter().enumerate() {
        if let Some(c) = oc {
            final_classes.push(c);
        } else if is_trivial_arg(&args[j]) {
            final_classes.push(Class::Raw);
        } else if let Some(ac) = approx_word_class(&args[j], fns) {
            final_classes.push(ac);
        } else {
            return None;
        }
    }
    if targets.is_empty() {
        return None;
    }
    let check_env_len = !exhaustive || !all_distinct_fn_ids(&targets);
    Some(Plan {
        targets,
        arg_classes: final_classes,
        exhaustive,
        check_env_len,
        skip_dict_proj: false,
        overapply_prefix: None,
        identity_resumption: false,
    })
}

#[test]
fn guarded_dispatch_selects_only_exact_residual_arity() {
    // The same worker can reach the site with distinct prefix lengths.
    // Matching only its code pointer would dispatch the wrong closure.
    let fns = HashMap::from([("worker".to_owned(), FnInfo {
        arity: 3,
        params: vec![Class::Raw; 3],
        result: Some(Class::Obj),
        definable: true,
        external_callable: false,
    })]);
    let target = |env_len| ClosureTarget {
        fn_id: "worker".to_owned(),
        env_len,
        classes: vec![Class::Raw; env_len],
    };
    let args = [Core::Int(1), Core::Int(2)];
    let plan = |lams| plan_devirt_inner(&fns, None, &AbsVal { lams, ..AbsVal::top() }, &args, None);
    for mismatch in [0, 2] {
        let set = BTreeSet::from([target(1), target(mismatch)]);
        let guarded = plan(LamSet::OpenWith(set)).unwrap();
        assert_eq!(guarded.targets, vec![target(1)]);
        assert!(!guarded.exhaustive && guarded.check_env_len);
        assert!(plan(LamSet::OpenWith(BTreeSet::from([target(mismatch)]))).is_none());
    }
    assert!(plan(LamSet::Unknown).is_none());
}

#[crate::grows_stack]
fn collect_plans(
    unit: &str,
    e: &Core,
    analyzer: &Analyzer,
    main_id: Option<&str>,
    closed_web_keys: &HashSet<TargetKey>,
    excluded: &mut HashMap<LocalId, Vec<(String, Option<usize>)>>,
    out: &mut HashMap<usize, Plan>,
) {
    match e {
        Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => {
            // Never emit `ClosureIs` inside a quotation's retained body.
            for h in holes {
                collect_plans(unit, h, analyzer, main_id, closed_web_keys, excluded, out);
            }
            return;
        }
        Core::App(head, args) => {
            let direct_head = matches!(
                &**head,
                Core::Global(..)
                    | Core::Ctor(..)
                    | Core::Prim(_)
                    | Core::Foreign(_)
                    | Core::Lam { .. }
            );
            if !direct_head && !args.is_empty() {
                let mut hv = analyzer.eval_readonly(unit, head);
                if let (Core::Var(v), LamSet::OpenWith(set)) = (&**head, &mut hv.lams) {
                    if let Some(ex) = excluded.get(v) {
                        set.retain(|t| {
                            !ex.iter().any(|(fid, elen)| {
                                *fid == t.fn_id && elen.is_none_or(|n| n == t.env_len)
                            })
                        });
                    }
                }
                let ev_id_only = matches!(
                    &hv.lams,
                    LamSet::Finite(set)
                        if set.len() == 1
                            && set.iter().next().is_some_and(|t| t.fn_id == EV_ID_TARGET && t.env_len == 0)
                ) && args.len() == 1;
                if ev_id_only {
                    out.insert(
                        e as *const Core as usize,
                        Plan {
                            targets: Vec::new(),
                            arg_classes: Vec::new(),
                            exhaustive: true,
                            check_env_len: false,
                            skip_dict_proj: false,
                            overapply_prefix: None,
                            identity_resumption: true,
                        },
                    );
                } else if let Some(mut plan) = plan_devirt(analyzer, main_id, &hv, args, closed_web_keys) {
                    if matches!(&**head, Core::DictProj(..))
                        && plan.exhaustive
                        && plan.targets.len() == 1
                        && plan.targets[0].env_len == 0
                    {
                        plan.skip_dict_proj = true;
                    }
                    out.insert(e as *const Core as usize, plan);
                } else if matches!(&**head, Core::DictProj(..)) {
                    if let LamSet::Finite(set) = &hv.lams {
                        if set.len() == 1 {
                            let t = set.iter().next().unwrap();
                            if t.env_len == 0 && main_id.is_none_or(|m| m != t.fn_id) {
                                if let Some(info) = analyzer.fns.get(&t.fn_id) {
                                    if info.definable
                                        && args.len() <= info.arity
                                        && info.params.iter().all(|&c| is_single_word_concrete(c))
                                        && info.result.is_none_or(is_single_word_concrete)
                                    {
                                        out.insert(
                                            e as *const Core as usize,
                                            Plan {
                                                targets: vec![t.clone()],
                                                arg_classes: info.params[..args.len()].to_vec(),
                                                exhaustive: true,
                                                check_env_len: false,
                                                skip_dict_proj: true,
                                                overapply_prefix: None,
                                                identity_resumption: false,
                                            },
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if let Core::Global(id, _) = &**head {
                if let Some(info) = analyzer.fns.get(id.as_str()) {
                    if (info.definable || info.external_callable)
                        && args.len() > info.arity
                        && info.result.is_none_or(|c| matches!(c, Class::Obj | Class::TObj))
                    {
                        let hv = if info.definable {
                            analyzer.get_return(&id.symbol())
                        } else if let Some(sum) = analyzer.imported_lss.get(id.as_str()) {
                            let arg_vals: Vec<AbsVal> = args[..info.arity]
                                .iter()
                                .map(|a| analyzer.eval_readonly(unit, a))
                                .collect();
                            analyzer.eval_imported_summary_val(sum, &arg_vals)
                        } else {
                            AbsVal::top()
                        };
                        if let Some(mut plan) = plan_devirt(
                            analyzer,
                            main_id,
                            &hv,
                            &args[info.arity..],
                            closed_web_keys,
                        ) {
                            plan.overapply_prefix = Some(info.arity);
                            out.insert(e as *const Core as usize, plan);
                        }
                    }
                }
            }
            collect_plans(unit, head, analyzer, main_id, closed_web_keys, excluded, out);
            for a in args {
                collect_plans(unit, a, analyzer, main_id, closed_web_keys, excluded, out);
            }
            return;
        }
        Core::Lam { env, .. } | Core::InstDict(_, env, _) | Core::Reuse { args: env, .. } => {
            for a in env {
                collect_plans(unit, a, analyzer, main_id, closed_web_keys, excluded, out);
            }
        }
        Core::Let(lhs, _, v, b) => {
            collect_plans(unit, v, analyzer, main_id, closed_web_keys, excluded, out);
            let aliased = match &**v {
                Core::Var(src) => excluded.get(src).cloned(),
                _ => None,
            };
            if let Some(prev) = aliased {
                let saved = excluded.insert(*lhs, prev);
                collect_plans(unit, b, analyzer, main_id, closed_web_keys, excluded, out);
                match saved {
                    Some(old) => { excluded.insert(*lhs, old); }
                    None => { excluded.remove(lhs); }
                }
            } else {
                collect_plans(unit, b, analyzer, main_id, closed_web_keys, excluded, out);
            }
        }
        Core::Join { body, rest, .. } => {
            collect_plans(unit, body, analyzer, main_id, closed_web_keys, excluded, out);
            collect_plans(unit, rest, analyzer, main_id, closed_web_keys, excluded, out);
        }
        Core::Jump { args, .. } => {
            for a in args {
                collect_plans(unit, a, analyzer, main_id, closed_web_keys, excluded, out);
            }
        }
        Core::If(c, t, f) => {
            collect_plans(unit, c, analyzer, main_id, closed_web_keys, excluded, out);
            collect_plans(unit, &t.body, analyzer, main_id, closed_web_keys, excluded, out);
            if let Core::ClosureIs { closure, fn_id, env_len, check_env_len } = &**c {
                if let Core::Var(v) = &**closure {
                    let entry = (fn_id.to_string(), check_env_len.then_some(*env_len));
                    excluded.entry(*v).or_default().push(entry);
                    collect_plans(unit, &f.body, analyzer, main_id, closed_web_keys, excluded, out);
                    if let Some(list) = excluded.get_mut(v) {
                        list.pop();
                        if list.is_empty() {
                            excluded.remove(v);
                        }
                    }
                    return;
                }
            }
            collect_plans(unit, &f.body, analyzer, main_id, closed_web_keys, excluded, out);
        }
        Core::Case { scrut, alts } => {
            collect_plans(unit, scrut, analyzer, main_id, closed_web_keys, excluded, out);
            for a in alts {
                collect_plans(unit, &a.body, analyzer, main_id, closed_web_keys, excluded, out);
            }
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => collect_plans(unit, d, analyzer, main_id, closed_web_keys, excluded, out),
        Core::Release(rel) => { let d = &rel.body; collect_plans(unit, d, analyzer, main_id, closed_web_keys, excluded, out) },
        _ => {}
    }
}

fn extract_trivial_closure_env(
    v: &Core,
    fns: &HashMap<String, FnInfo>,
) -> Option<(String, Vec<Core>)> {
    match v {
        Core::Lam { fn_id, env, .. } if env.iter().all(is_trivial_arg) => {
            Some((fn_id.to_string(), env.to_vec()))
        }
        Core::App(h, args) => {
            if let Core::Global(gid, _) = &**h {
                if fns.get(gid.as_str()).is_some_and(|i| args.len() < i.arity)
                    && args.iter().all(is_trivial_arg)
                {
                    return Some((gid.to_string(), args.clone()));
                }
            }
            None
        }
        _ => None,
    }
}

fn known_envs_without_shadow(
    known_envs: &HashMap<LocalId, (String, Vec<Core>)>,
    binders: &[LocalId],
) -> HashMap<LocalId, (String, Vec<Core>)> {
    if binders.is_empty() || known_envs.is_empty() {
        return known_envs.clone();
    }
    known_envs
        .iter()
        .filter(|(k, (_, env))| {
            !binders.contains(k)
                && !env.iter().any(|a| matches!(a, Core::Var(v) if binders.contains(v)))
        })
        .map(|(k, v)| (*k, v.clone()))
        .collect()
}

#[crate::grows_stack]
fn rewrite_plans(
    e: &mut Core,
    plans: &HashMap<usize, Plan>,
    fns: &HashMap<String, FnInfo>,
    known_envs: &HashMap<LocalId, (String, Vec<Core>)>,
    next_local: &mut usize,
    rewritten: &mut usize,
    stats: &mut LssStats,
) {
    let ptr = e as *const Core as usize;
    match e {
        Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => {
            for h in holes {
                rewrite_plans(h, plans, fns, known_envs, next_local, rewritten, stats);
            }
            return;
        }
        Core::App(head, args) => {
            rewrite_plans(head, plans, fns, known_envs, next_local, rewritten, stats);
            for a in args.iter_mut() {
                rewrite_plans(a, plans, fns, known_envs, next_local, rewritten, stats);
            }
            if let Some(plan) = plans.get(&ptr) {
                let Core::App(mut head, mut args) = std::mem::replace(e, Core::Unit) else {
                    unreachable!()
                };
                if plan.identity_resumption {
                    *e = args.into_iter().next().unwrap_or(Core::Unit);
                    stats.devirtualized_calls += 1;
                    *rewritten += 1;
                    return;
                }
                if let Some(ar) = plan.overapply_prefix {
                    let extra = args.split_off(ar);
                    let sat = Core::App(head, args);
                    head = Box::new(sat);
                    args = extra;
                }
                if plan.skip_dict_proj {
                    if let Core::DictProj(dict, _, _, _) = *head {
                        let t = &plan.targets[0];
                        let info = &fns[&t.fn_id];
                        let call = if args.len() < info.arity {
                            Core::Lam {
                                fn_id: GlobalId::from_interned((t.fn_id.clone()).into()),
                                env: (args).into(),
                                classes: (t.classes.clone()).into(),
                            }
                        } else if args.len() == info.arity {
                            Core::App(
                                Box::new(Core::Global(GlobalId::from_interned((t.fn_id.clone()).into()), t.classes.clone())),
                                args,
                            )
                        } else {
                            let rest = args.split_off(info.arity);
                            let sat = Core::App(
                                Box::new(Core::Global(GlobalId::from_interned((t.fn_id.clone()).into()), t.classes.clone())),
                                args,
                            );
                            Core::App(Box::new(sat), rest)
                        };
                        *e = if matches!(&*dict, Core::Var(_))
                            || matches!(&*dict, Core::InstDict(_, subs, _) if subs.is_empty())
                        {
                            call
                        } else {
                            let tmp = LocalId(*next_local);
                            *next_local += 1;
                            Core::Let(tmp, Class::Obj, dict, Box::new(call))
                        };
                        stats.dicts_concretized += 1;
                        *rewritten += 1;
                        return;
                    }
                }
                let inline_env = extract_trivial_closure_env(&head, fns);
                let mut bindings: Vec<(LocalId, Class, Core)> = Vec::new();
                // Bind the closure expression first (strict left-to-right order)
                // whenever it is not already a local variable, because `ClosureIs`
                // and `ClosureEnv` require a `Core::Var` container.
                let clo_var = match *head {
                    Core::Var(v) => v,
                    other => {
                        let tmp = LocalId(*next_local);
                        *next_local += 1;
                        bindings.push((tmp, Class::Obj, other));
                        tmp
                    }
                };
                let known_clo_env = inline_env.as_ref().or_else(|| known_envs.get(&clo_var));
                // Bind any non-trivial argument expressions once in left-to-right
                // order so they evaluate once before the dispatch cascade.
                for (j, arg) in args.iter_mut().enumerate() {
                    if !is_trivial_arg(arg) {
                        let tmp = LocalId(*next_local);
                        *next_local += 1;
                        let orig = std::mem::replace(arg, Core::Var(tmp));
                        bindings.push((tmp, plan.arg_classes[j], orig));
                    }
                }
                let mut dispatch = if plan.exhaustive {
                    let last = plan.targets.last().expect("non-empty targets");
                    let info = &fns[&last.fn_id];
                    let mut acc = build_direct_call(clo_var, last, info, &args, known_clo_env);
                    for t in plan.targets[..plan.targets.len() - 1].iter().rev() {
                        let info = &fns[&t.fn_id];
                        let then_branch = build_direct_call(clo_var, t, info, &args, known_clo_env);
                        let cond = Core::ClosureIs {
                            closure: Box::new(Core::Var(clo_var)),
                            fn_id: GlobalId::from_interned((t.fn_id.clone()).into()),
                            env_len: t.env_len,
                            check_env_len: plan.check_env_len,
                        };
                        acc = Core::If(
                            Box::new(cond),
                            crate::core::CBranch::new(then_branch),
                            crate::core::CBranch::new(acc),
                        );
                    }
                    acc
                } else {
                    let mut acc = Core::App(Box::new(Core::Var(clo_var)), args.clone());
                    for t in plan.targets.iter().rev() {
                        let info = &fns[&t.fn_id];
                        let then_branch = build_direct_call(clo_var, t, info, &args, known_clo_env);
                        let cond = Core::ClosureIs {
                            closure: Box::new(Core::Var(clo_var)),
                            fn_id: GlobalId::from_interned((t.fn_id.clone()).into()),
                            env_len: t.env_len,
                            check_env_len: plan.check_env_len,
                        };
                        acc = Core::If(
                            Box::new(cond),
                            crate::core::CBranch::new(then_branch),
                            crate::core::CBranch::new(acc),
                        );
                    }
                    acc
                };
                for (tmp, cls, val) in bindings.into_iter().rev() {
                    dispatch = Core::Let(tmp, cls, Box::new(val), Box::new(dispatch));
                }
                *e = dispatch;
                if plan.exhaustive {
                    stats.devirtualized_calls += 1;
                } else {
                    stats.guarded_devirt_calls += 1;
                }
                *rewritten += 1;
            }
            return;
        }
        Core::Lam { env, .. } | Core::InstDict(_, env, _) | Core::Reuse { args: env, .. } => {
            for a in env {
                rewrite_plans(a, plans, fns, known_envs, next_local, rewritten, stats);
            }
        }
        Core::Let(lhs, _, v, b) => {
            rewrite_plans(v, plans, fns, known_envs, next_local, rewritten, stats);
            let mut inner_envs = known_envs_without_shadow(known_envs, &[*lhs]);
            if let Some(env_entry) = extract_trivial_closure_env(v, fns) {
                inner_envs.insert(*lhs, env_entry);
            }
            rewrite_plans(b, plans, fns, &inner_envs, next_local, rewritten, stats);
        }
        Core::Join { params, body, rest, .. } => {
            let p_ids: Vec<LocalId> = params.iter().map(|(id, _)| *id).collect();
            let body_envs = known_envs_without_shadow(known_envs, &p_ids);
            rewrite_plans(body, plans, fns, &body_envs, next_local, rewritten, stats);
            rewrite_plans(rest, plans, fns, known_envs, next_local, rewritten, stats);
        }
        Core::Jump { args, .. } => {
            for a in args {
                rewrite_plans(a, plans, fns, known_envs, next_local, rewritten, stats);
            }
        }
        Core::If(c, t, f) => {
            rewrite_plans(c, plans, fns, known_envs, next_local, rewritten, stats);
            rewrite_plans(&mut t.body, plans, fns, known_envs, next_local, rewritten, stats);
            rewrite_plans(&mut f.body, plans, fns, known_envs, next_local, rewritten, stats);
        }
        Core::Case { scrut, alts } => {
            rewrite_plans(scrut, plans, fns, known_envs, next_local, rewritten, stats);
            for a in alts {
                let mut binders = Vec::new();
                match &a.pat {
                    CPat::Var(l, _) => binders.push(*l),
                    CPat::Con { fields, .. } => binders.extend(fields.iter().copied()),
                    CPat::Wild => {}
                }
                let alt_envs = known_envs_without_shadow(known_envs, &binders);
                rewrite_plans(&mut a.body, plans, fns, &alt_envs, next_local, rewritten, stats);
            }
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => {
            rewrite_plans(d, plans, fns, known_envs, next_local, rewritten, stats);
        }
        Core::Release(rel) => {
            let d = &mut rel.body;
            rewrite_plans(d, plans, fns, known_envs, next_local, rewritten, stats);
        }
        _ => {}
    }
}

#[crate::grows_stack]
fn normalize_partial_global_apps(
    e: &mut Core,
    fns: &HashMap<String, FnInfo>,
    main_id: Option<&str>,
    rewritten: &mut usize,
) {
    match e {
        Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => {
            for h in holes {
                normalize_partial_global_apps(h, fns, main_id, rewritten);
            }
        }
        Core::App(head, args) => {
            normalize_partial_global_apps(head, fns, main_id, rewritten);
            for a in args.iter_mut() {
                normalize_partial_global_apps(a, fns, main_id, rewritten);
            }
            if let Core::Global(gid, classes) = &**head {
                if classes.is_empty()
                    && !args.is_empty()
                    && args.iter().all(is_trivial_arg)
                    && main_id.is_none_or(|m| m != gid.symbol())
                {
                    if let Some(info) = fns.get(gid.as_str()) {
                        if info.definable
                            && args.len() < info.arity
                            && info.params.iter().all(|&c| is_single_word_concrete(c))
                            && info.result.is_none_or(is_single_word_concrete)
                        {
                            *e = Core::Lam {
                                fn_id: gid.clone(),
                                env: std::mem::take(args).into(),
                                classes: (Vec::new()).into(),
                            };
                            *rewritten += 1;
                        }
                    }
                }
            }
        }
        Core::Lam { env, .. } | Core::InstDict(_, env, _) | Core::Reuse { args: env, .. } => {
            for a in env {
                normalize_partial_global_apps(a, fns, main_id, rewritten);
            }
        }
        Core::Jump { args: env, .. } => {
            for a in env {
                normalize_partial_global_apps(a, fns, main_id, rewritten);
            }
        }
        Core::Let(_, _, v, b) => {
            normalize_partial_global_apps(v, fns, main_id, rewritten);
            normalize_partial_global_apps(b, fns, main_id, rewritten);
        }
        Core::Join { body, rest, .. } => {
            normalize_partial_global_apps(body, fns, main_id, rewritten);
            normalize_partial_global_apps(rest, fns, main_id, rewritten);
        }
        Core::If(c, t, f) => {
            normalize_partial_global_apps(c, fns, main_id, rewritten);
            normalize_partial_global_apps(&mut t.body, fns, main_id, rewritten);
            normalize_partial_global_apps(&mut f.body, fns, main_id, rewritten);
        }
        Core::Case { scrut, alts } => {
            normalize_partial_global_apps(scrut, fns, main_id, rewritten);
            for a in alts {
                normalize_partial_global_apps(&mut a.body, fns, main_id, rewritten);
            }
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => normalize_partial_global_apps(d, fns, main_id, rewritten),
        Core::Release(rel) => { let d = &mut rel.body; normalize_partial_global_apps(d, fns, main_id, rewritten) },
        _ => {}
    }
}

#[crate::grows_stack]
fn count_indirect_in_expr(e: &Core) -> usize {
    match e {
        Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => {
            holes.iter().map(count_indirect_in_expr).sum()
        }
        Core::App(h, args) => {
            let direct = matches!(
                &**h,
                Core::Global(..)
                    | Core::Ctor(..)
                    | Core::Prim(_)
                    | Core::Foreign(_)
                    | Core::Lam { .. }
            );
            let self_hit = usize::from(!direct && !args.is_empty());
            self_hit + count_indirect_in_expr(h) + args.iter().map(count_indirect_in_expr).sum::<usize>()
        }
        Core::Lam { env, .. } | Core::InstDict(_, env, _) | Core::Reuse { args: env, .. } => {
            env.iter().map(count_indirect_in_expr).sum()
        }
        Core::Jump { args: env, .. } => {
            env.iter().map(count_indirect_in_expr).sum()
        }
        Core::Let(_, _, v, b) => count_indirect_in_expr(v) + count_indirect_in_expr(b),
        Core::Join { body, rest, .. } => count_indirect_in_expr(body) + count_indirect_in_expr(rest),
        Core::If(c, t, f) => {
            count_indirect_in_expr(c)
                + count_indirect_in_expr(&t.body)
                + count_indirect_in_expr(&f.body)
        }
        Core::Case { scrut, alts } => {
            count_indirect_in_expr(scrut)
                + alts.iter().map(|a| count_indirect_in_expr(&a.body)).sum::<usize>()
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => count_indirect_in_expr(d),
        Core::Release(rel) => { let d = &rel.body; count_indirect_in_expr(d) },
        _ => 0,
    }
}

fn count_remaining_indirect_applies(program: &Program) -> usize {
    program
        .fns
        .iter()
        .filter(|f| f.prim.is_none() && f.ctor.is_none() && !f.meta.prim_body)
        .map(|f| count_indirect_in_expr(&f.body))
        .sum()
}

fn is_lifted_lambda_name(name: &str) -> bool {
    let base = crate::repr::base_unit(name);
    base.rsplit('.').next().is_some_and(|last| {
        last.strip_prefix("lam")
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    })
}

#[crate::grows_stack]
fn collect_disallowed_lam_dedup(e: &Core, in_quote: bool, out: &mut HashSet<String>) {
    match e {
        Core::Quote { holes, body, .. } => {
            if let Some(b) = body {
                collect_disallowed_lam_dedup(b, true, out);
            }
            for h in holes {
                collect_disallowed_lam_dedup(h, in_quote, out);
            }
        }
        Core::DeclsQuote { holes, .. } => {
            for h in holes {
                collect_disallowed_lam_dedup(h, in_quote, out);
            }
        }
        Core::Global(id, classes) => {
            if in_quote || !classes.is_empty() {
                out.insert(id.to_string());
            }
        }
        Core::Lam { fn_id, env, classes } => {
            if in_quote || !classes.is_empty() {
                out.insert(fn_id.to_string());
            }
            for a in env {
                collect_disallowed_lam_dedup(a, in_quote, out);
            }
        }
        Core::App(h, args) => {
            collect_disallowed_lam_dedup(h, in_quote, out);
            for a in args {
                collect_disallowed_lam_dedup(a, in_quote, out);
            }
        }
        Core::InstDict(_, args, _) | Core::Reuse { args, .. } => {
            for a in args {
                collect_disallowed_lam_dedup(a, in_quote, out);
            }
        }
        Core::Jump { args, .. } => {
            for a in args {
                collect_disallowed_lam_dedup(a, in_quote, out);
            }
        }
        Core::Let(_, _, v, b) => {
            collect_disallowed_lam_dedup(v, in_quote, out);
            collect_disallowed_lam_dedup(b, in_quote, out);
        }
        Core::Join { body, rest, .. } => {
            collect_disallowed_lam_dedup(body, in_quote, out);
            collect_disallowed_lam_dedup(rest, in_quote, out);
        }
        Core::If(c, t, f) => {
            collect_disallowed_lam_dedup(c, in_quote, out);
            collect_disallowed_lam_dedup(&t.body, in_quote, out);
            collect_disallowed_lam_dedup(&f.body, in_quote, out);
        }
        Core::Case { scrut, alts } => {
            collect_disallowed_lam_dedup(scrut, in_quote, out);
            for a in alts {
                collect_disallowed_lam_dedup(&a.body, in_quote, out);
            }
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => {
            collect_disallowed_lam_dedup(d, in_quote, out);
        }
        Core::Release(rel) => {
            let d = &rel.body;
            collect_disallowed_lam_dedup(d, in_quote, out);
        }
        _ => {}
    }
}

#[crate::grows_stack]
fn body_mentions_global(e: &Core, target: &str) -> bool {
    match e {
        Core::Global(id, _) => id.symbol() == target,
        Core::Lam { fn_id, env, .. } => {
            fn_id.symbol() == target || env.iter().any(|a| body_mentions_global(a, target))
        }
        Core::ClosureIs { closure, fn_id, .. } => {
            fn_id.symbol() == target || body_mentions_global(closure, target)
        }
        Core::App(h, args) => {
            body_mentions_global(h, target) || args.iter().any(|a| body_mentions_global(a, target))
        }
        Core::InstDict(_, args, _) | Core::Reuse { args, .. } => {
            args.iter().any(|a| body_mentions_global(a, target))
        }
        Core::Jump { args, .. } => {
            args.iter().any(|a| body_mentions_global(a, target))
        }
        Core::Let(_, _, v, b) => body_mentions_global(v, target) || body_mentions_global(b, target),
        Core::Join { body, rest, .. } => {
            body_mentions_global(body, target) || body_mentions_global(rest, target)
        }
        Core::If(c, t, f) => {
            body_mentions_global(c, target)
                || body_mentions_global(&t.body, target)
                || body_mentions_global(&f.body, target)
        }
        Core::Case { scrut, alts } => {
            body_mentions_global(scrut, target)
                || alts.iter().any(|a| body_mentions_global(&a.body, target))
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => body_mentions_global(d, target),
        Core::Release(rel) => { let d = &rel.body; body_mentions_global(d, target) },
        Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => {
            holes.iter().any(|h| body_mentions_global(h, target))
        }
        _ => false,
    }
}

fn lam_alpha_hash(arity: usize, e: &Core) -> Option<u64> {
    use std::hash::{Hash, Hasher};
    struct HashCx {
        locals: HashMap<usize, usize>,
        joins: HashMap<JoinId, usize>,
        next_local: usize,
        next_join: usize,
        h: std::collections::hash_map::DefaultHasher,
    }
    impl HashCx {
        fn local(&mut self, id: LocalId) -> bool {
            let Some(&idx) = self.locals.get(&id.0) else {
                return false;
            };
            idx.hash(&mut self.h);
            true
        }
        fn bind(&mut self, id: LocalId) -> usize {
            let idx = self.next_local;
            self.next_local += 1;
            self.locals.insert(id.0, idx);
            idx.hash(&mut self.h);
            idx
        }
        #[crate::grows_stack]
        fn go(&mut self, e: &Core) -> bool {
            std::mem::discriminant(e).hash(&mut self.h);
            match e {
                Core::Int(n) => n.hash(&mut self.h),
                Core::Wide(n) => n.hash(&mut self.h),
                Core::ConstBig { nat, digits } => (nat, digits).hash(&mut self.h),
                Core::ConstBytes(b) => b.hash(&mut self.h),
                Core::ConstString { ctor, bytes } => (ctor, bytes).hash(&mut self.h),
                Core::ConstSym(s) => s.hash(&mut self.h),
                Core::Bool(b) => b.hash(&mut self.h),
                Core::Zero(c) => c.hash(&mut self.h),
                Core::Unit | Core::Fault | Core::EvAllocEntry | Core::Bubble | Core::LazyAlloc | Core::BoxAlloc => {}
                Core::Var(x) => return self.local(*x),
                Core::Global(id, cs) | Core::Ctor(id, cs) => {
                    if !cs.is_empty() {
                        return false;
                    }
                    id.hash(&mut self.h);
                }
                Core::Prim(op) => op.hash(&mut self.h),
                Core::DictProj(d, i, site, c) => {
                    (i, format!("{site:?}"), c).hash(&mut self.h);
                    return self.go(d);
                }
                Core::ClosureIs { closure, fn_id, env_len, check_env_len } => {
                    (fn_id, env_len, check_env_len).hash(&mut self.h);
                    return self.go(closure);
                }
                Core::ClosureEnv { closure, index, class, borrowed } => {
                    (index, class, borrowed).hash(&mut self.h);
                    return self.go(closure);
                }
                Core::Proj(d, field) => {
                    format!("{field:?}").hash(&mut self.h);
                    return self.go(d);
                }
                Core::InstDict(id, args, cs) => {
                    (id, args.len(), cs).hash(&mut self.h);
                    return args.iter().all(|a| self.go(a));
                }
                Core::App(f, args) => {
                    args.len().hash(&mut self.h);
                    return self.go(f) && args.iter().all(|a| self.go(a));
                }
                Core::Lam { fn_id, env, classes } => {
                    if !classes.is_empty() {
                        return false;
                    }
                    (fn_id, env.len()).hash(&mut self.h);
                    return env.iter().all(|a| self.go(a));
                }
                Core::Let(x, c, v, b) => {
                    c.hash(&mut self.h);
                    if !self.go(v) {
                        return false;
                    }
                    let prev = self.locals.get(&x.0).copied();
                    self.bind(*x);
                    let ok = self.go(b);
                    match prev {
                        Some(p) => { self.locals.insert(x.0, p); }
                        None => { self.locals.remove(&x.0); }
                    }
                    return ok;
                }
                Core::If(c, t, f) => {
                    (t.weight, f.weight).hash(&mut self.h);
                    return self.go(c) && self.go(&t.body) && self.go(&f.body);
                }
                Core::Case { scrut, alts } => {
                    if !self.go(scrut) {
                        return false;
                    }
                    alts.len().hash(&mut self.h);
                    for a in alts {
                        a.weight.hash(&mut self.h);
                        let mut saved: Vec<(usize, Option<usize>)> = Vec::new();
                        match &a.pat {
                            CPat::Wild => 0u8.hash(&mut self.h),
                            CPat::Var(x, c) => {
                                (1u8, c).hash(&mut self.h);
                                saved.push((x.0, self.locals.get(&x.0).copied()));
                                self.bind(*x);
                            }
                            CPat::Con { tag, fields, classes } => {
                                (2u8, tag, fields.len(), classes).hash(&mut self.h);
                                for f in fields {
                                    saved.push((f.0, self.locals.get(&f.0).copied()));
                                    self.bind(*f);
                                }
                            }
                        }
                        let ok = self.go(&a.body);
                        for (k, prev) in saved.into_iter().rev() {
                            match prev {
                                Some(p) => { self.locals.insert(k, p); }
                                None => { self.locals.remove(&k); }
                            }
                        }
                        if !ok {
                            return false;
                        }
                    }
                }
                Core::Join { id, params, body, rest } => {
                    let jidx = self.next_join;
                    self.next_join += 1;
                    let prev_j = self.joins.insert(*id, jidx);
                    jidx.hash(&mut self.h);
                    let mut saved: Vec<(usize, Option<usize>)> = Vec::with_capacity(params.len());
                    for (p, c) in params {
                        c.hash(&mut self.h);
                        saved.push((p.0, self.locals.get(&p.0).copied()));
                        self.bind(*p);
                    }
                    let ok_body = self.go(body);
                    for (k, prev) in saved.into_iter().rev() {
                        match prev {
                            Some(p) => { self.locals.insert(k, p); }
                            None => { self.locals.remove(&k); }
                        }
                    }
                    let ok_rest = ok_body && self.go(rest);
                    match prev_j {
                        Some(p) => { self.joins.insert(*id, p); }
                        None => { self.joins.remove(id); }
                    }
                    return ok_rest;
                }
                Core::Jump { id, args } => {
                    let Some(&jidx) = self.joins.get(id) else {
                        return false;
                    };
                    (jidx, args.len()).hash(&mut self.h);
                    return args.iter().all(|a| self.go(a));
                }
                Core::Demand(d, c) | Core::BoxGet(d, c) | Core::BoxClear(d, c) => {
                    c.hash(&mut self.h);
                    return self.go(d);
                }
                Core::LazyInit(x, v) => {
                    if !self.local(*x) {
                        return false;
                    }
                    return self.go(v);
                }
                Core::BoxInit(x, v, c) | Core::RefSet(x, v, c) => {
                    c.hash(&mut self.h);
                    if !self.local(*x) {
                        return false;
                    }
                    return self.go(v);
                }
                Core::Foreign(_)
                | Core::Dup(..)
                | Core::Drop(..)
                | Core::Release(_)
                | Core::Reuse { .. }
                | Core::Quote { .. }
                | Core::DeclsQuote { .. }
                | Core::SpliceVal(_)
                | Core::SyntaxLit(..)
                | Core::StrLit(_) => return false,
            }
            true
        }
    }
    let mut cx = HashCx {
        locals: (0..arity).map(|i| (i, i)).collect(),
        joins: HashMap::new(),
        next_local: arity,
        next_join: 0,
        h: std::collections::hash_map::DefaultHasher::new(),
    };
    cx.go(e).then(|| cx.h.finish())
}

fn alpha_eq_fn_bodies(arity: usize, a: &Core, b: &Core) -> bool {
    struct EqCx {
        a_to_b: HashMap<usize, usize>,
        b_bound: HashSet<usize>,
        joins_a_to_b: HashMap<JoinId, JoinId>,
        joins_b_bound: HashSet<JoinId>,
    }
    impl EqCx {
        fn local(&self, a: LocalId, b: LocalId) -> bool {
            self.a_to_b.get(&a.0) == Some(&b.0)
        }
        fn jump(&self, a: JoinId, b: JoinId) -> bool {
            self.joins_a_to_b.get(&a) == Some(&b)
        }
        fn push_bind(&mut self, a: LocalId, b: LocalId) -> Option<(usize, Option<usize>, usize, bool)> {
            if self.b_bound.contains(&b.0) && self.a_to_b.get(&a.0) != Some(&b.0) {
                return None;
            }
            let prev_a = self.a_to_b.insert(a.0, b.0);
            let inserted_b = self.b_bound.insert(b.0);
            Some((a.0, prev_a, b.0, inserted_b))
        }
        fn pop_bind(&mut self, saved: (usize, Option<usize>, usize, bool)) {
            let (ak, prev_a, bk, inserted_b) = saved;
            match prev_a {
                Some(p) => { self.a_to_b.insert(ak, p); }
                None => { self.a_to_b.remove(&ak); }
            }
            if inserted_b {
                self.b_bound.remove(&bk);
            }
        }
        #[crate::grows_stack]
        fn all(&mut self, a: &[Core], b: &[Core]) -> bool {
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| self.go(x, y))
        }
        #[crate::grows_stack]
        fn go(&mut self, a: &Core, b: &Core) -> bool {
            match (a, b) {
                (Core::Int(x), Core::Int(y)) => x == y,
                (Core::Wide(x), Core::Wide(y)) => x == y,
                (Core::ConstBig { nat: n1, digits: d1 }, Core::ConstBig { nat: n2, digits: d2 }) => n1 == n2 && d1 == d2,
                (Core::ConstBytes(x), Core::ConstBytes(y)) => x == y,
                (Core::ConstString { ctor: c1, bytes: b1 }, Core::ConstString { ctor: c2, bytes: b2 }) => c1 == c2 && b1 == b2,
                (Core::ConstSym(x), Core::ConstSym(y)) => x == y,
                (Core::Bool(x), Core::Bool(y)) => x == y,
                (Core::Zero(x), Core::Zero(y)) => x == y,
                (Core::Unit, Core::Unit)
                | (Core::Fault, Core::Fault)
                | (Core::EvAllocEntry, Core::EvAllocEntry)
                | (Core::Bubble, Core::Bubble)
                | (Core::LazyAlloc, Core::LazyAlloc)
                | (Core::BoxAlloc, Core::BoxAlloc) => true,
                (Core::Var(x), Core::Var(y)) => self.local(*x, *y),
                (Core::Global(i1, c1), Core::Global(i2, c2))
                | (Core::Ctor(i1, c1), Core::Ctor(i2, c2)) => c1.is_empty() && c2.is_empty() && i1 == i2,
                (Core::Prim(x), Core::Prim(y)) => x == y,
                (Core::DictProj(d1, i1, s1, c1), Core::DictProj(d2, i2, s2, c2)) => {
                    i1 == i2 && s1 == s2 && c1 == c2 && self.go(d1, d2)
                }
                (
                    Core::ClosureIs { closure: d1, fn_id: f1, env_len: n1, check_env_len: k1 },
                    Core::ClosureIs { closure: d2, fn_id: f2, env_len: n2, check_env_len: k2 },
                ) => f1 == f2 && n1 == n2 && k1 == k2 && self.go(d1, d2),
                (
                    Core::ClosureEnv { closure: d1, index: i1, class: c1, borrowed: b1 },
                    Core::ClosureEnv { closure: d2, index: i2, class: c2, borrowed: b2 },
                ) => i1 == i2 && c1 == c2 && b1 == b2 && self.go(d1, d2),
                (Core::Proj(d1, f1), Core::Proj(d2, f2)) => f1 == f2 && self.go(d1, d2),
                (Core::InstDict(i1, a1, c1), Core::InstDict(i2, a2, c2)) => {
                    i1 == i2 && c1 == c2 && self.all(a1, a2)
                }
                (Core::App(h1, a1), Core::App(h2, a2)) => self.go(h1, h2) && self.all(a1, a2),
                (
                    Core::Lam { fn_id: f1, env: e1, classes: c1 },
                    Core::Lam { fn_id: f2, env: e2, classes: c2 },
                ) => c1.is_empty() && c2.is_empty() && f1 == f2 && self.all(e1, e2),
                (Core::Let(x, c1, v1, b1), Core::Let(y, c2, v2, b2)) => {
                    if c1 != c2 || !self.go(v1, v2) {
                        return false;
                    }
                    let Some(saved) = self.push_bind(*x, *y) else {
                        return false;
                    };
                    let ok = self.go(b1, b2);
                    self.pop_bind(saved);
                    ok
                }
                (Core::If(c1, t1, f1), Core::If(c2, t2, f2)) => {
                    t1.weight == t2.weight
                        && f1.weight == f2.weight
                        && self.go(c1, c2)
                        && self.go(&t1.body, &t2.body)
                        && self.go(&f1.body, &f2.body)
                }
                (Core::Case { scrut: s1, alts: a1 }, Core::Case { scrut: s2, alts: a2 }) => {
                    if a1.len() != a2.len() || !self.go(s1, s2) {
                        return false;
                    }
                    for (x, y) in a1.iter().zip(a2) {
                        if x.weight != y.weight {
                            return false;
                        }
                        let mut saved = Vec::new();
                        let pat_ok = match (&x.pat, &y.pat) {
                            (CPat::Wild, CPat::Wild) => true,
                            (CPat::Var(p, c1), CPat::Var(q, c2)) => {
                                if c1 == c2 {
                                    if let Some(s) = self.push_bind(*p, *q) {
                                        saved.push(s);
                                        true
                                    } else {
                                        false
                                    }
                                } else {
                                    false
                                }
                            }
                            (
                                CPat::Con { tag: t1, fields: f1, classes: k1 },
                                CPat::Con { tag: t2, fields: f2, classes: k2 },
                            ) => {
                                if t1 == t2 && k1 == k2 && f1.len() == f2.len() {
                                    let mut all_ok = true;
                                    for (p, q) in f1.iter().zip(f2) {
                                        if let Some(s) = self.push_bind(*p, *q) {
                                            saved.push(s);
                                        } else {
                                            all_ok = false;
                                            break;
                                        }
                                    }
                                    all_ok
                                } else {
                                    false
                                }
                            }
                            _ => false,
                        };
                        let ok = pat_ok && self.go(&x.body, &y.body);
                        for s in saved.into_iter().rev() {
                            self.pop_bind(s);
                        }
                        if !ok {
                            return false;
                        }
                    }
                    true
                }
                (
                    Core::Join { id: j1, params: p1, body: b1, rest: r1 },
                    Core::Join { id: j2, params: p2, body: b2, rest: r2 },
                ) => {
                    if p1.len() != p2.len()
                        || !p1.iter().zip(p2).all(|((_, c1), (_, c2))| c1 == c2)
                        || (self.joins_b_bound.contains(j2) && self.joins_a_to_b.get(j1) != Some(j2))
                    {
                        return false;
                    }
                    let prev_j = self.joins_a_to_b.insert(*j1, *j2);
                    let ins_j = self.joins_b_bound.insert(*j2);
                    let mut saved = Vec::with_capacity(p1.len());
                    let mut params_ok = true;
                    for ((pa, _), (pb, _)) in p1.iter().zip(p2) {
                        if let Some(s) = self.push_bind(*pa, *pb) {
                            saved.push(s);
                        } else {
                            params_ok = false;
                            break;
                        }
                    }
                    let ok_body = params_ok && self.go(b1, b2);
                    for s in saved.into_iter().rev() {
                        self.pop_bind(s);
                    }
                    let ok = ok_body && self.go(r1, r2);
                    match prev_j {
                        Some(p) => { self.joins_a_to_b.insert(*j1, p); }
                        None => { self.joins_a_to_b.remove(j1); }
                    }
                    if ins_j {
                        self.joins_b_bound.remove(j2);
                    }
                    ok
                }
                (Core::Jump { id: j1, args: a1 }, Core::Jump { id: j2, args: a2 }) => {
                    self.jump(*j1, *j2) && self.all(a1, a2)
                }
                (Core::Demand(d1, c1), Core::Demand(d2, c2))
                | (Core::BoxGet(d1, c1), Core::BoxGet(d2, c2))
                | (Core::BoxClear(d1, c1), Core::BoxClear(d2, c2)) => c1 == c2 && self.go(d1, d2),
                (Core::LazyInit(x1, v1), Core::LazyInit(x2, v2)) => {
                    self.local(*x1, *x2) && self.go(v1, v2)
                }
                (Core::BoxInit(x1, v1, c1), Core::BoxInit(x2, v2, c2))
                | (Core::RefSet(x1, v1, c1), Core::RefSet(x2, v2, c2)) => {
                    c1 == c2 && self.local(*x1, *x2) && self.go(v1, v2)
                }
                _ => false,
            }
        }
    }
    let mut cx = EqCx {
        a_to_b: (0..arity).map(|i| (i, i)).collect(),
        b_bound: (0..arity).collect(),
        joins_a_to_b: HashMap::new(),
        joins_b_bound: HashSet::new(),
    };
    cx.go(a, b)
}

#[crate::grows_stack]
fn rewrite_lam_aliases_expr(e: &mut Core, aliases: &HashMap<String, String>) {
    match e {
        Core::Quote { .. } | Core::DeclsQuote { .. } => {}
        Core::Global(id, classes) => {
            if classes.is_empty() {
                if let Some(target) = aliases.get(id.as_str()) {
                    *id = crate::core::GlobalId::from_interned((target.clone()).into());
                }
            }
        }
        Core::Lam { fn_id, env, classes } => {
            if classes.is_empty() {
                if let Some(target) = aliases.get(fn_id.as_str()) {
                    *fn_id = crate::core::GlobalId::from_interned((target.clone()).into());
                }
            }
            for a in env {
                rewrite_lam_aliases_expr(a, aliases);
            }
        }
        Core::ClosureIs { closure, fn_id, .. } => {
            if let Some(target) = aliases.get(fn_id.as_str()) {
                *fn_id = crate::core::GlobalId::from_interned((target.clone()).into());
            }
            rewrite_lam_aliases_expr(closure, aliases);
        }
        Core::App(h, args) => {
            rewrite_lam_aliases_expr(h, aliases);
            for a in args {
                rewrite_lam_aliases_expr(a, aliases);
            }
        }
        Core::InstDict(_, args, _) | Core::Reuse { args, .. } => {
            for a in args {
                rewrite_lam_aliases_expr(a, aliases);
            }
        }
        Core::Jump { args, .. } => {
            for a in args {
                rewrite_lam_aliases_expr(a, aliases);
            }
        }
        Core::Let(_, _, v, b) => {
            rewrite_lam_aliases_expr(v, aliases);
            rewrite_lam_aliases_expr(b, aliases);
        }
        Core::Join { body, rest, .. } => {
            rewrite_lam_aliases_expr(body, aliases);
            rewrite_lam_aliases_expr(rest, aliases);
        }
        Core::If(c, t, f) => {
            rewrite_lam_aliases_expr(c, aliases);
            rewrite_lam_aliases_expr(&mut t.body, aliases);
            rewrite_lam_aliases_expr(&mut f.body, aliases);
        }
        Core::Case { scrut, alts } => {
            rewrite_lam_aliases_expr(scrut, aliases);
            for a in alts {
                rewrite_lam_aliases_expr(&mut a.body, aliases);
            }
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => rewrite_lam_aliases_expr(d, aliases),
        Core::Release(rel) => { let d = &mut rel.body; rewrite_lam_aliases_expr(d, aliases) },
        _ => {}
    }
}

fn dedup_lifted_lambdas(program: &mut Program) -> usize {
    let mut total_merged = 0usize;
    let mut disallowed: HashSet<String> = HashSet::new();
    if let Some(m) = &program.main {
        disallowed.insert(m.to_string());
    }
    for inst in &program.instances {
        disallowed.insert(inst.id.to_string());
        for m in &inst.methods {
            disallowed.insert(m.to_string());
        }
    }
    for f in &program.fns {
        collect_disallowed_lam_dedup(&f.body, false, &mut disallowed);
    }

    let default_hints = FnHints::default();
    for _ in 0..3 {
        type SigKey = (
            usize,
            Vec<Class>,
            Option<Class>,
            bool,
            Vec<(usize, crate::types::Mult)>,
            Vec<usize>,
            Vec<usize>,
            Vec<usize>,
            Vec<(usize, String)>,
            u64,
        );
        let mut buckets: HashMap<SigKey, Vec<usize>> = HashMap::new();
        let mut aliases: HashMap<String, String> = HashMap::new();

        for (idx, f) in program.fns.iter().enumerate() {
            if !is_lifted_lambda_name(&f.id.symbol())
                || disallowed.contains(f.id.as_str())
                || f.prim.is_some()
                || f.ctor.is_some()
                || f.meta.prim_body
                || f.repr.tparams != 0
                || f.params.is_empty()
                || f.hints != default_hints
                || body_mentions_global(&f.body, &f.id.symbol())
            {
                continue;
            }
            let Some(h) = lam_alpha_hash(f.params.len(), &f.body) else {
                continue;
            };
            let key: SigKey = (
                f.params.len(),
                f.repr.params.clone(),
                f.repr.result,
                f.meta.pure,
                f.meta.linear.clone(),
                f.meta.unique_params.clone(),
                f.meta.immortal_params.clone(),
                f.meta.pure_arrows.clone(),
                f.meta.dicts.clone(),
                h,
            );
            let entries = buckets.entry(key).or_default();
            if let Some(&canon_idx) = entries.iter().find(|&&ci| {
                alpha_eq_fn_bodies(f.params.len(), &program.fns[ci].body, &f.body)
            }) {
                aliases.insert(f.id.to_string(), program.fns[canon_idx].id.to_string());
            } else {
                entries.push(idx);
            }
        }
        if aliases.is_empty() {
            break;
        }
        total_merged += aliases.len();
        for f in &mut program.fns {
            rewrite_lam_aliases_expr(&mut f.body, &aliases);
        }
        program.fns.retain(|f| !aliases.contains_key(f.id.as_str()));
    }
    total_merged
}

/// Run closed lambda-set flow analysis over `program` and devirtualize
/// saturated/curried indirect calls whose receiver lambda set is provably
/// closed (`1 <= |S| <= 4` linear, or `<= 12` when ADT-web eligible).
/// Returns `(rewrites, LssStats)`.
pub fn devirtualize(program: &mut Program, next_local: &mut usize) -> (usize, LssStats) {
    let mut stats = LssStats::default();
    let dedup_count = dedup_lifted_lambdas(program);
    let mut analyzer = Analyzer::new(program);
    if !analyzer.run_fixpoint(program) {
        return (dedup_count, stats);
    }
    let first_loss = analyzer.first_loss.take();
    let mut cloned = false;
    let fac_count = factory_specialize(program, &analyzer);
    if fac_count > 0 {
        stats.factory_clones += fac_count;
        cloned = true;
        analyzer = Analyzer::new(program);
        if !analyzer.run_fixpoint(program) {
            return (dedup_count + fac_count, stats);
        }
    }
    let mut spec_budgets: HashMap<String, u8> = program
        .fns
        .iter()
        .filter_map(|f| f.hints.specialize.map(|k| (f.id.to_string(), k)))
        .collect();
    let max_rounds: usize = spec_budgets.values().copied().max().unwrap_or(1).max(1) as usize;
    for round in 0..max_rounds {
        let poly_count = polyvariant_specialize(program, &analyzer, &mut spec_budgets, round);
        if poly_count == 0 {
            break;
        }
        stats.poly_clones += poly_count;
        cloned = true;
        analyzer = Analyzer::new(program);
        if !analyzer.run_fixpoint(program) {
            return (dedup_count + 1, stats);
        }
    }
    let cont_count = contify_continuations(program, &analyzer, next_local);
    if cont_count > 0 {
        stats.contified_webs += cont_count;
        cloned = true;
        analyzer = Analyzer::new(program);
        if !analyzer.run_fixpoint(program) {
            return (dedup_count + 1, stats);
        }
    }
    let main_id = program.main.as_ref().map(|m| m.as_str());
    let closed_web_keys = compute_closed_web_eligible_keys(program, &analyzer, main_id);

    // First collect all rewrite plans while AST addresses match `analyzer`.
    let mut per_fn_plans: Vec<HashMap<usize, Plan>> = Vec::with_capacity(program.fns.len());
    let mut total_planned = 0usize;
    for f in &program.fns {
        let mut plans = HashMap::new();
        if f.prim.is_none() && f.ctor.is_none() && !f.meta.prim_body {
            let mut excluded = HashMap::new();
            collect_plans(
                &f.id.symbol(),
                &f.body,
                &analyzer,
                main_id,
                &closed_web_keys,
                &mut excluded,
                &mut plans,
            );
        }
        total_planned += plans.len();
        per_fn_plans.push(plans);
    }
    let mut rewritten = 0usize;
    if total_planned > 0 {
        for (f, plans) in program.fns.iter_mut().zip(per_fn_plans.iter()) {
            if plans.is_empty() {
                continue;
            }
            let empty_known = HashMap::new();
            rewrite_plans(
                &mut f.body,
                plans,
                &analyzer.fns,
                &empty_known,
                next_local,
                &mut rewritten,
                &mut stats,
            );
        }
        cloned = cloned || rewritten > 0;
    }
    let mut norm_rw = 0usize;
    for f in &mut program.fns {
        if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body {
            continue;
        }
        normalize_partial_global_apps(&mut f.body, &analyzer.fns, main_id, &mut norm_rw);
    }
    let web_rw = specialize_webs(program, next_local, &mut stats);
    stats.remaining_indirect_apply = count_remaining_indirect_applies(program);
    if std::env::var_os("CINCH_LSS_STATS").is_some() {
        if let Some(loss) = first_loss {
            eprintln!("lss first-loss: {loss}");
        }
        eprintln!(
            "lss stats: devirt={} guarded={} poly={} factory={} dicts={} webs(obj={},raw={},enum={},adt={}) slots(pruned={},dedup={},flat={}) contified={} remaining_apply={}",
            stats.devirtualized_calls,
            stats.guarded_devirt_calls,
            stats.poly_clones,
            stats.factory_clones,
            stats.dicts_concretized,
            stats.webs_obj,
            stats.webs_raw,
            stats.webs_enum,
            stats.webs_adt,
            stats.pruned_slots,
            stats.deduped_slots,
            stats.flattened_slots,
            stats.contified_webs,
            stats.remaining_indirect_apply,
        );
    }
    let total_rw = rewritten + norm_rw + web_rw + dedup_count + usize::from(cloned && rewritten == 0);
    (total_rw, stats)
}

fn core_node_count(e: &Core, limit: usize) -> usize {
    #[crate::grows_stack]
    fn go(e: &Core, acc: &mut usize, limit: usize) {
        if *acc > limit {
            return;
        }
        *acc += 1;
        match e {
            Core::App(h, args) => {
                go(h, acc, limit);
                for a in args {
                    go(a, acc, limit);
                }
            }
            Core::Lam { env, .. } | Core::InstDict(_, env, _) | Core::Reuse { args: env, .. } => {
                for a in env {
                    go(a, acc, limit);
                }
            }
            Core::Let(_, _, v, b) => {
                go(v, acc, limit);
                go(b, acc, limit);
            }
            Core::Join { body, rest, .. } => {
                go(body, acc, limit);
                go(rest, acc, limit);
            }
            Core::Jump { args, .. } => {
                for a in args {
                    go(a, acc, limit);
                }
            }
            Core::If(c, t, f) => {
                go(c, acc, limit);
                go(&t.body, acc, limit);
                go(&f.body, acc, limit);
            }
            Core::Case { scrut, alts } => {
                go(scrut, acc, limit);
                for a in alts {
                    go(&a.body, acc, limit);
                }
            }
            Core::DictProj(d, ..)
            | Core::Proj(d, _)
            | Core::ClosureIs { closure: d, .. }
            | Core::ClosureEnv { closure: d, .. }
            | Core::Demand(d, _)
            | Core::BoxGet(d, _)
            | Core::BoxClear(d, _)
            | Core::LazyInit(_, d)
            | Core::BoxInit(_, d, _)
            | Core::RefSet(_, d, _)
            | Core::Dup(_, _, d)
            | Core::Drop(_, _, d) => go(d, acc, limit),
            Core::Release(rel) => { let d = &rel.body; go(d, acc, limit) },
            Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => {
                for h in holes {
                    go(h, acc, limit);
                }
            }
            _ => {}
        }
    }
    let mut acc = 0usize;
    go(e, &mut acc, limit);
    acc
}

#[crate::grows_stack]
fn has_indirect_app(e: &Core) -> bool {
    match e {
        Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => {
            holes.iter().any(has_indirect_app)
        }
        Core::App(h, args) => {
            let direct = matches!(
                &**h,
                Core::Global(..)
                    | Core::Ctor(..)
                    | Core::Prim(_)
                    | Core::Foreign(_)
                    | Core::Lam { .. }
            );
            if !direct && !args.is_empty() {
                return true;
            }
            has_indirect_app(h) || args.iter().any(has_indirect_app)
        }
        Core::Lam { env, .. } | Core::InstDict(_, env, _) | Core::Reuse { args: env, .. } => {
            env.iter().any(has_indirect_app)
        }
        Core::Let(_, _, v, b) => has_indirect_app(v) || has_indirect_app(b),
        Core::Join { body, rest, .. } => has_indirect_app(body) || has_indirect_app(rest),
        Core::Jump { args, .. } => args.iter().any(has_indirect_app),
        Core::If(c, t, f) => {
            has_indirect_app(c) || has_indirect_app(&t.body) || has_indirect_app(&f.body)
        }
        Core::Case { scrut, alts } => {
            has_indirect_app(scrut) || alts.iter().any(|a| has_indirect_app(&a.body))
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => has_indirect_app(d),
        Core::Release(rel) => { let d = &rel.body; has_indirect_app(d) },
        _ => false,
    }
}

fn lam_set_sig(lams: &LamSet) -> String {
    let mut out = String::new();
    match lams {
        LamSet::Finite(set) => {
            if set.is_empty() {
                return String::new();
            }
            out.push_str("F[");
            for (i, t) in set.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&t.fn_id);
                out.push('#');
                out.push_str(&t.env_len.to_string());
            }
            out.push(']');
        }
        LamSet::OpenWith(set) => {
            out.push_str("O[");
            for (i, t) in set.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&t.fn_id);
                out.push('#');
                out.push_str(&t.env_len.to_string());
            }
            out.push(']');
        }
        LamSet::Unknown => out.push('T'),
    }
    out
}

fn dict_set_sig(dicts: &DictSet) -> String {
    match dicts {
        DictSet::Unknown => "DT".to_string(),
        DictSet::Finite(set) => {
            if set.is_empty() {
                return String::new();
            }
            let mut out = String::from("D[");
            for (i, d) in set.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&d.inst_id);
            }
            out.push(']');
            out
        }
    }
}

#[crate::grows_stack]
fn abs_sig(analyzer: &Analyzer, val: &AbsVal, depth: usize) -> String {
    let lam_s = lam_set_sig(&val.lams);
    let dict_s = dict_set_sig(&val.dicts);
    let mut ctor_parts: BTreeSet<String> = BTreeSet::new();
    if depth > 0 {
        if let CtorSet::Finite(sids) = &val.ctors {
            for sid in sids {
                let site = &analyzer.sites[sid.0];
                let fsigs: Vec<String> = site
                    .fields
                    .iter()
                    .map(|f| abs_sig(analyzer, f, depth - 1))
                    .collect();
                if fsigs.iter().any(|s| s != "_") {
                    ctor_parts.insert(format!("({}:[{}])", site.tag, fsigs.join(",")));
                }
            }
        }
    }
    let mut parts: Vec<String> = Vec::new();
    if !lam_s.is_empty() {
        parts.push(lam_s);
    }
    if !dict_s.is_empty() {
        parts.push(dict_s);
    }
    parts.extend(ctor_parts);
    if parts.is_empty() {
        "_".to_string()
    } else {
        parts.join("+")
    }
}

fn sig_is_useful(sig: &str) -> bool {
    sig != "_"
}

#[crate::grows_stack]
fn collect_poly_sites(
    caller: &str,
    e: &Core,
    analyzer: &Analyzer,
    default_eligible: &HashSet<String>,
    spec_eligible: &HashSet<String>,
    spec_budgets: &HashMap<String, u8>,
    round: usize,
    out: &mut Vec<(usize, String, Vec<String>, u8)>,
) {
    match e {
        Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => {
            for h in holes {
                collect_poly_sites(caller, h, analyzer, default_eligible, spec_eligible, spec_budgets, round, out);
            }
        }
        Core::App(head, args) => {
            if let Core::Global(callee, classes) = &**head {
                if classes.is_empty() && callee.symbol() != caller {
                    let caller_b = spec_budgets.get(caller).copied().unwrap_or(0);
                    let callee_b = spec_budgets.get(callee.as_str()).copied().unwrap_or(0);
                    let eff_b = caller_b.max(callee_b);
                    let allowed = if eff_b > 0 {
                        spec_eligible.contains(callee.as_str())
                    } else {
                        round == 0 && default_eligible.contains(callee.as_str())
                    };
                    if allowed {
                        if let Some(info) = analyzer.fns.get(callee.as_str()) {
                            if args.len() == info.arity {
                                let site_sigs: Vec<String> = args
                                    .iter()
                                    .map(|a| {
                                        let v = analyzer.eval_readonly(caller, a);
                                        abs_sig(analyzer, &v, MAX_SIG_DEPTH)
                                    })
                                    .collect();
                                let callee_sigs: Vec<String> = (0..info.arity)
                                    .map(|i| {
                                        let v = analyzer.get_local(&callee.symbol(), LocalId(i));
                                        abs_sig(analyzer, &v, MAX_SIG_DEPTH)
                                    })
                                    .collect();
                                let sharpens = site_sigs
                                    .iter()
                                    .zip(callee_sigs.iter())
                                    .any(|(s, c)| sig_is_useful(s) && s != c);
                                if sharpens {
                                    out.push((e as *const Core as usize, callee.to_string(), site_sigs, eff_b));
                                }
                            }
                        }
                    }
                }
            }
            collect_poly_sites(caller, head, analyzer, default_eligible, spec_eligible, spec_budgets, round, out);
            for a in args {
                collect_poly_sites(caller, a, analyzer, default_eligible, spec_eligible, spec_budgets, round, out);
            }
        }
        Core::Lam { env, .. } | Core::InstDict(_, env, _) | Core::Reuse { args: env, .. } => {
            for a in env {
                collect_poly_sites(caller, a, analyzer, default_eligible, spec_eligible, spec_budgets, round, out);
            }
        }
        Core::Let(_, _, v, b) => {
            collect_poly_sites(caller, v, analyzer, default_eligible, spec_eligible, spec_budgets, round, out);
            collect_poly_sites(caller, b, analyzer, default_eligible, spec_eligible, spec_budgets, round, out);
        }
        Core::Join { body, rest, .. } => {
            collect_poly_sites(caller, body, analyzer, default_eligible, spec_eligible, spec_budgets, round, out);
            collect_poly_sites(caller, rest, analyzer, default_eligible, spec_eligible, spec_budgets, round, out);
        }
        Core::Jump { args, .. } => {
            for a in args {
                collect_poly_sites(caller, a, analyzer, default_eligible, spec_eligible, spec_budgets, round, out);
            }
        }
        Core::If(c, t, f) => {
            collect_poly_sites(caller, c, analyzer, default_eligible, spec_eligible, spec_budgets, round, out);
            collect_poly_sites(caller, &t.body, analyzer, default_eligible, spec_eligible, spec_budgets, round, out);
            collect_poly_sites(caller, &f.body, analyzer, default_eligible, spec_eligible, spec_budgets, round, out);
        }
        Core::Case { scrut, alts } => {
            collect_poly_sites(caller, scrut, analyzer, default_eligible, spec_eligible, spec_budgets, round, out);
            for a in alts {
                collect_poly_sites(caller, &a.body, analyzer, default_eligible, spec_eligible, spec_budgets, round, out);
            }
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => {
            collect_poly_sites(caller, d, analyzer, default_eligible, spec_eligible, spec_budgets, round, out);
        }
        Core::Release(rel) => {
            let d = &rel.body;
            collect_poly_sites(caller, d, analyzer, default_eligible, spec_eligible, spec_budgets, round, out);
        }
        _ => {}
    }
}

#[crate::grows_stack]
fn rewrite_self_calls(e: &mut Core, from: &str, to: &str, arity: usize) {
    match e {
        Core::Quote { .. } | Core::DeclsQuote { .. } => {}
        Core::App(head, args) => {
            if let Core::Global(id, classes) = &mut **head {
                if classes.is_empty() && id.symbol() == from && args.len() == arity {
                    *id = crate::core::GlobalId::from_interned((to.to_string()).into());
                }
            }
            rewrite_self_calls(head, from, to, arity);
            for a in args {
                rewrite_self_calls(a, from, to, arity);
            }
        }
        Core::Lam { env, .. } | Core::InstDict(_, env, _) | Core::Reuse { args: env, .. } => {
            for a in env {
                rewrite_self_calls(a, from, to, arity);
            }
        }
        Core::Let(_, _, v, b) => {
            rewrite_self_calls(v, from, to, arity);
            rewrite_self_calls(b, from, to, arity);
        }
        Core::Join { body, rest, .. } => {
            rewrite_self_calls(body, from, to, arity);
            rewrite_self_calls(rest, from, to, arity);
        }
        Core::Jump { args, .. } => {
            for a in args {
                rewrite_self_calls(a, from, to, arity);
            }
        }
        Core::If(c, t, f) => {
            rewrite_self_calls(c, from, to, arity);
            rewrite_self_calls(&mut t.body, from, to, arity);
            rewrite_self_calls(&mut f.body, from, to, arity);
        }
        Core::Case { scrut, alts } => {
            rewrite_self_calls(scrut, from, to, arity);
            for a in alts {
                rewrite_self_calls(&mut a.body, from, to, arity);
            }
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => rewrite_self_calls(d, from, to, arity),
        Core::Release(rel) => { let d = &mut rel.body; rewrite_self_calls(d, from, to, arity) },
        _ => {}
    }
}

#[crate::grows_stack]
fn rewrite_poly_redirects(e: &mut Core, redirects: &HashMap<usize, String>) {
    let ptr = e as *const Core as usize;
    match e {
        Core::Quote { .. } | Core::DeclsQuote { .. } => {}
        Core::App(head, args) => {
            if let Some(target) = redirects.get(&ptr) {
                if let Core::Global(id, _) = &mut **head {
                    *id = crate::core::GlobalId::from_interned((target.clone()).into());
                }
            }
            rewrite_poly_redirects(head, redirects);
            for a in args {
                rewrite_poly_redirects(a, redirects);
            }
        }
        Core::Lam { env, .. } | Core::InstDict(_, env, _) | Core::Reuse { args: env, .. } => {
            for a in env {
                rewrite_poly_redirects(a, redirects);
            }
        }
        Core::Let(_, _, v, b) => {
            rewrite_poly_redirects(v, redirects);
            rewrite_poly_redirects(b, redirects);
        }
        Core::Join { body, rest, .. } => {
            rewrite_poly_redirects(body, redirects);
            rewrite_poly_redirects(rest, redirects);
        }
        Core::Jump { args, .. } => {
            for a in args {
                rewrite_poly_redirects(a, redirects);
            }
        }
        Core::If(c, t, f) => {
            rewrite_poly_redirects(c, redirects);
            rewrite_poly_redirects(&mut t.body, redirects);
            rewrite_poly_redirects(&mut f.body, redirects);
        }
        Core::Case { scrut, alts } => {
            rewrite_poly_redirects(scrut, redirects);
            for a in alts {
                rewrite_poly_redirects(&mut a.body, redirects);
            }
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => rewrite_poly_redirects(d, redirects),
        Core::Release(rel) => { let d = &mut rel.body; rewrite_poly_redirects(d, redirects) },
        _ => {}
    }
}

fn polyvariant_specialize(
    program: &mut Program,
    analyzer: &Analyzer,
    spec_budgets: &mut HashMap<String, u8>,
    round: usize,
) -> usize {
    let mut default_eligible: HashSet<String> = HashSet::new();
    let mut spec_eligible: HashSet<String> = HashSet::new();
    let mut fn_idx: HashMap<String, usize> = HashMap::new();
    for (idx, f) in program.fns.iter().enumerate() {
        fn_idx.insert(f.id.to_string(), idx);
        let Some(info) = analyzer.fns.get(f.id.as_str()) else { continue };
        if !info.definable
            || f.params.is_empty()
            || analyzer.top_units.contains(f.id.as_str())
            || analyzer.escaped_lams.iter().any(|(fid, _)| fid == &f.id.symbol())
        {
            continue;
        }
        let is_clone = f.id.as_str().contains("$lss");
        let has_budget = spec_budgets.get(f.id.as_str()).copied().unwrap_or(0) > 0;
        let nodes = core_node_count(&f.body, MAX_SPEC_BODY_NODES);
        if !is_clone && nodes <= MAX_POLY_BODY_NODES && has_indirect_app(&f.body) {
            default_eligible.insert(f.id.to_string());
        }
        if (!is_clone || has_budget) && nodes <= MAX_SPEC_BODY_NODES {
            spec_eligible.insert(f.id.to_string());
        }
    }
    if (round == 0 && default_eligible.is_empty() && spec_eligible.is_empty())
        || (round > 0 && (spec_budgets.is_empty() || spec_eligible.is_empty()))
    {
        return 0;
    }

    let mut raw_sites: Vec<(usize, String, Vec<String>, u8)> = Vec::new();
    for f in &program.fns {
        if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body {
            continue;
        }
        collect_poly_sites(
            &f.id.symbol(),
            &f.body,
            analyzer,
            &default_eligible,
            &spec_eligible,
            spec_budgets,
            round,
            &mut raw_sites,
        );
    }
    if raw_sites.is_empty() {
        return 0;
    }

    let mut per_fn_counts: HashMap<String, usize> = HashMap::new();
    let mut sig_to_clone: HashMap<(String, Vec<String>), String> = HashMap::new();
    let mut redirects: HashMap<usize, String> = HashMap::new();
    let mut clone_specs: Vec<(String, String)> = Vec::new();
    let mut clone_budgets: HashMap<String, u8> = HashMap::new();

    for (ptr, callee, sigs, eff_b) in raw_sites {
        let next_b = eff_b.saturating_sub(1);
        let key = (callee.clone(), sigs);
        let clone_name = if let Some(existing) = sig_to_clone.get(&key) {
            if next_b > 0 {
                let entry = clone_budgets.entry(existing.clone()).or_insert(0);
                *entry = (*entry).max(next_b);
            }
            existing.clone()
        } else {
            let total_cap = if eff_b > 0 { MAX_TOTAL_SPEC_CLONES } else { MAX_TOTAL_POLY_CLONES };
            let per_fn_cap = if eff_b > 0 { MAX_SPEC_CLONES_PER_FN } else { MAX_POLY_CLONES_PER_FN };
            if clone_specs.len() >= total_cap {
                continue;
            }
            let cnt = per_fn_counts.get(&callee).copied().unwrap_or(0);
            if cnt >= per_fn_cap {
                continue;
            }
            let mut k = cnt;
            let name = loop {
                let cand = format!("{callee}$lss{k}");
                if !analyzer.fns.contains_key(&cand) && !sig_to_clone.values().any(|v| v == &cand) {
                    break cand;
                }
                k += 1;
            };
            per_fn_counts.insert(callee.clone(), k + 1);
            sig_to_clone.insert(key, name.clone());
            clone_specs.push((callee, name.clone()));
            if next_b > 0 {
                clone_budgets.insert(name.clone(), next_b);
            }
            name
        };
        redirects.insert(ptr, clone_name);
    }
    if clone_specs.is_empty() {
        return 0;
    }

    let mut new_fns: Vec<crate::core::FnDef> = Vec::with_capacity(clone_specs.len());
    for (callee, clone_name) in clone_specs {
        let mut cloned = program.fns[fn_idx[&callee]].clone();
        let next_b = clone_budgets.get(&clone_name).copied().unwrap_or(0);
        if next_b > 0 {
            spec_budgets.insert(clone_name.clone(), next_b);
            cloned.hints.specialize = Some(next_b);
        } else {
            cloned.hints.specialize = None;
        }
        cloned.id = GlobalId::from_interned((clone_name.clone()).into());
        rewrite_self_calls(&mut cloned.body, &callee, &clone_name, cloned.params.len());
        new_fns.push(cloned);
    }

    for f in &mut program.fns {
        if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body {
            continue;
        }
        rewrite_poly_redirects(&mut f.body, &redirects);
    }
    let count = new_fns.len();
    program.fns.extend(new_fns);
    count
}

// =========================================================================
// Phase 8: Multi-Target Continuation Contification (#5)
// =========================================================================

#[crate::grows_stack]
fn collect_non_saturated_globals(e: &Core, arities: &HashMap<String, usize>, out: &mut HashSet<String>) {
    match e {
        Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => {
            for h in holes {
                collect_non_saturated_globals(h, arities, out);
            }
        }
        Core::Global(id, _) => {
            if arities.get(id.as_str()).copied().unwrap_or(0) > 0 {
                out.insert(id.to_string());
            }
        }
        Core::Lam { fn_id, env, .. } => {
            out.insert(fn_id.to_string());
            for a in env {
                collect_non_saturated_globals(a, arities, out);
            }
        }
        Core::App(head, args) => {
            let sat_mono = match &**head {
                Core::Global(id, classes)
                    if classes.is_empty() && arities.get(id.as_str()).copied() == Some(args.len()) =>
                {
                    true
                }
                _ => false,
            };
            if !sat_mono {
                collect_non_saturated_globals(head, arities, out);
            }
            for a in args {
                collect_non_saturated_globals(a, arities, out);
            }
        }
        Core::InstDict(_, args, _) | Core::Reuse { args, .. } => {
            for a in args {
                collect_non_saturated_globals(a, arities, out);
            }
        }
        Core::Jump { args, .. } => {
            for a in args {
                collect_non_saturated_globals(a, arities, out);
            }
        }
        Core::Let(_, _, v, b) => {
            collect_non_saturated_globals(v, arities, out);
            collect_non_saturated_globals(b, arities, out);
        }
        Core::Join { body, rest, .. } => {
            collect_non_saturated_globals(body, arities, out);
            collect_non_saturated_globals(rest, arities, out);
        }
        Core::If(c, t, f) => {
            collect_non_saturated_globals(c, arities, out);
            collect_non_saturated_globals(&t.body, arities, out);
            collect_non_saturated_globals(&f.body, arities, out);
        }
        Core::Case { scrut, alts } => {
            collect_non_saturated_globals(scrut, arities, out);
            for a in alts {
                collect_non_saturated_globals(&a.body, arities, out);
            }
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => collect_non_saturated_globals(d, arities, out),
        Core::Release(rel) => { let d = &rel.body; collect_non_saturated_globals(d, arities, out) },
        _ => {}
    }
}

#[crate::grows_stack]
fn collect_cont_tail_uses(
    e: &Core,
    k_id: LocalId,
    in_tail: bool,
    eligible_arities: &HashMap<String, usize>,
    has_direct_k_call: &mut bool,
    mutual_edges: &mut Vec<(String, usize)>,
) -> bool {
    match e {
        Core::Let(lhs, _, v, b) => {
            if *lhs == k_id || local_id_used(k_id, v) {
                return false;
            }
            collect_cont_tail_uses(b, k_id, in_tail, eligible_arities, has_direct_k_call, mutual_edges)
        }
        Core::If(c, t, f) => {
            if local_id_used(k_id, c) {
                return false;
            }
            collect_cont_tail_uses(&t.body, k_id, in_tail, eligible_arities, has_direct_k_call, mutual_edges)
                && collect_cont_tail_uses(&f.body, k_id, in_tail, eligible_arities, has_direct_k_call, mutual_edges)
        }
        Core::Case { scrut, alts } => {
            if local_id_used(k_id, scrut) {
                return false;
            }
            alts.iter().all(|a| {
                !pat_binds_local(&a.pat, k_id)
                    && collect_cont_tail_uses(&a.body, k_id, in_tail, eligible_arities, has_direct_k_call, mutual_edges)
            })
        }
        Core::Join {
            params, body, rest, ..
        } => {
            if !in_tail || params.iter().any(|(id, _)| *id == k_id) {
                return !local_id_used(k_id, e);
            }
            collect_cont_tail_uses(body, k_id, true, eligible_arities, has_direct_k_call, mutual_edges)
                && collect_cont_tail_uses(rest, k_id, true, eligible_arities, has_direct_k_call, mutual_edges)
        }
        Core::Jump { args, .. } => in_tail && !args.iter().any(|a| local_id_used(k_id, a)),
        Core::App(h, args) if in_tail => match &**h {
            Core::Var(v) if *v == k_id && args.len() == 1 && !local_id_used(k_id, &args[0]) => {
                *has_direct_k_call = true;
                true
            }
            Core::Global(g, classes)
                if classes.is_empty() && eligible_arities.get(g.as_str()).copied() == Some(args.len()) =>
            {
                let mut k_pos: Option<usize> = None;
                for (j, a) in args.iter().enumerate() {
                    if matches!(a, Core::Var(v) if *v == k_id) {
                        if k_pos.is_some() {
                            return false;
                        }
                        k_pos = Some(j);
                    } else if local_id_used(k_id, a) {
                        return false;
                    }
                }
                let Some(pos) = k_pos else {
                    return false;
                };
                if !mutual_edges.iter().any(|(gn, p)| gn == &g.symbol() && *p == pos) {
                    mutual_edges.push((g.to_string(), pos));
                }
                true
            }
            _ => false,
        },
        Core::Fault => in_tail,
        _ => !in_tail && !local_id_used(k_id, e),
    }
}

#[crate::grows_stack]
fn rewrite_cont_tail(e: &mut Core, specs: &HashMap<String, ContifySpec>, k_idx: usize) {
    match e {
        Core::Let(_, _, _, b) => rewrite_cont_tail(b, specs, k_idx),
        Core::If(_, t, f) => {
            rewrite_cont_tail(&mut t.body, specs, k_idx);
            rewrite_cont_tail(&mut f.body, specs, k_idx);
        }
        Core::Case { alts, .. } => {
            for a in alts {
                rewrite_cont_tail(&mut a.body, specs, k_idx);
            }
        }
        Core::Join { body, rest, .. } => {
            rewrite_cont_tail(body, specs, k_idx);
            rewrite_cont_tail(rest, specs, k_idx);
        }
        Core::App(h, args) => {
            if matches!(&**h, Core::Var(v) if v.0 == k_idx) && args.len() == 1 {
                let inner = std::mem::replace(&mut args[0], Core::Unit);
                *e = inner;
                return;
            }
            let matched = match &**h {
                Core::Global(g, classes) if classes.is_empty() => specs
                    .get(g.as_str())
                    .filter(|s| args.len() == s.orig_params.len())
                    .map(|s| (s.cont_name.clone(), s.k_idx)),
                _ => None,
            };
            if let Some((cont_name, target_k_idx)) = matched {
                if matches!(args.get(target_k_idx), Some(Core::Var(v)) if v.0 == k_idx) {
                    let mut orig_args = std::mem::take(args);
                    orig_args.remove(target_k_idx);
                    if orig_args.is_empty() {
                        *e = Core::Global(GlobalId::from_interned((cont_name).into()), vec![]);
                    } else {
                        if let Core::Global(g, _) = &mut **h {
                            *g = crate::core::GlobalId::from_interned((cont_name).into());
                        }
                        *args = orig_args;
                    }
                }
            }
        }
        _ => {}
    }
}

fn shift_local_id(l: &mut LocalId, dropped: usize) {
    if l.0 > dropped {
        l.0 -= 1;
    }
}

fn shift_pat_locals(pat: &mut CPat, dropped: usize) {
    match pat {
        CPat::Wild => {}
        CPat::Var(l, _) => shift_local_id(l, dropped),
        CPat::Con { fields, .. } => {
            for l in fields {
                shift_local_id(l, dropped);
            }
        }
    }
}

#[crate::grows_stack]
fn shift_locals_after_drop(e: &mut Core, dropped: usize) {
    match e {
        Core::Var(l) => shift_local_id(l, dropped),
        Core::Let(lhs, _, v, b) => {
            shift_local_id(lhs, dropped);
            shift_locals_after_drop(v, dropped);
            shift_locals_after_drop(b, dropped);
        }
        Core::Join {
            params, body, rest, ..
        } => {
            for (l, _) in params {
                shift_local_id(l, dropped);
            }
            shift_locals_after_drop(body, dropped);
            shift_locals_after_drop(rest, dropped);
        }
        Core::Case { scrut, alts } => {
            shift_locals_after_drop(scrut, dropped);
            for a in alts {
                shift_pat_locals(&mut a.pat, dropped);
                shift_locals_after_drop(&mut a.body, dropped);
            }
        }
        Core::If(c, t, f) => {
            shift_locals_after_drop(c, dropped);
            shift_locals_after_drop(&mut t.body, dropped);
            shift_locals_after_drop(&mut f.body, dropped);
        }
        Core::App(h, args) => {
            shift_locals_after_drop(h, dropped);
            for a in args {
                shift_locals_after_drop(a, dropped);
            }
        }
        Core::Lam { env, .. } | Core::InstDict(_, env, _) => {
            for a in env {
                shift_locals_after_drop(a, dropped);
            }
        }
        Core::Jump { args: env, .. } => {
            for a in env {
                shift_locals_after_drop(a, dropped);
            }
        }
        Core::Reuse { token, args, .. } => {
            shift_local_id(token, dropped);
            for a in args {
                shift_locals_after_drop(a, dropped);
            }
        }
        Core::LazyInit(l, d)
        | Core::BoxInit(l, d, _)
        | Core::RefSet(l, d, _)
        | Core::Dup(l, _, d)
        | Core::Drop(l, _, d) => {
            shift_local_id(l, dropped);
            shift_locals_after_drop(d, dropped);
        }
        Core::Release(rel) => {
            let crate::core::CoreRelease { block, moved, rest, token, body } = rel.as_mut();
            shift_local_id(block, dropped);
            for (l, _) in moved.iter_mut().chain(rest.iter_mut()) {
                shift_local_id(l, dropped);
            }
            if let Some(t) = token {
                shift_local_id(t, dropped);
            }
            shift_locals_after_drop(body, dropped);
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _) => shift_locals_after_drop(d, dropped),
        Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => {
            for h in holes {
                shift_locals_after_drop(h, dropped);
            }
        }
        _ => {}
    }
}

struct ContifySpec {
    cont_name: String,
    k_idx: usize,
    orig_params: Vec<Class>,
    arg_class: Class,
}

#[crate::grows_stack]
fn rewrite_cont_callers(
    e: &mut Core,
    specs: &HashMap<String, ContifySpec>,
    next_local: &mut usize,
) {
    match e {
        Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => {
            for h in holes {
                rewrite_cont_callers(h, specs, next_local);
            }
        }
        Core::App(head, args) => {
            rewrite_cont_callers(head, specs, next_local);
            for a in args.iter_mut() {
                rewrite_cont_callers(a, specs, next_local);
            }
            let matched = match &**head {
                Core::Global(id, classes) if classes.is_empty() => {
                    specs.get(id.as_str()).filter(|s| args.len() == s.orig_params.len())
                }
                _ => None,
            };
            if let Some(spec) = matched {
                let mut orig_args = std::mem::take(args);
                let mut bindings: Vec<(LocalId, Class, Core)> = Vec::new();
                let mut rem_args: Vec<Core> = Vec::with_capacity(orig_args.len() - 1);
                let mut k_expr = Core::Unit;
                for (j, a) in orig_args.drain(..).enumerate() {
                    if j == spec.k_idx {
                        if is_trivial_arg(&a) {
                            k_expr = a;
                        } else {
                            let tmp = LocalId(*next_local);
                            *next_local += 1;
                            bindings.push((tmp, Class::Obj, a));
                            k_expr = Core::Var(tmp);
                        }
                    } else if is_trivial_arg(&a) {
                        rem_args.push(a);
                    } else {
                        let tmp = LocalId(*next_local);
                        *next_local += 1;
                        let cls = spec.orig_params.get(j).copied().unwrap_or(Class::Obj);
                        bindings.push((tmp, cls, a));
                        rem_args.push(Core::Var(tmp));
                    }
                }
                let direct_call = if rem_args.is_empty() {
                    Core::Global(GlobalId::from_interned((spec.cont_name.clone()).into()), vec![])
                } else {
                    Core::App(
                        Box::new(Core::Global(GlobalId::from_interned((spec.cont_name.clone()).into()), vec![])),
                        rem_args,
                    )
                };
                let res_id = LocalId(*next_local);
                *next_local += 1;
                let k_apply = Core::App(Box::new(k_expr), vec![Core::Var(res_id)]);
                let mut out = Core::Let(res_id, spec.arg_class, Box::new(direct_call), Box::new(k_apply));
                for (bid, bcls, brhs) in bindings.into_iter().rev() {
                    out = Core::Let(bid, bcls, Box::new(brhs), Box::new(out));
                }
                *e = out;
            }
        }
        Core::Lam { env, .. } | Core::InstDict(_, env, _) | Core::Reuse { args: env, .. } => {
            for a in env {
                rewrite_cont_callers(a, specs, next_local);
            }
        }
        Core::Jump { args: env, .. } => {
            for a in env {
                rewrite_cont_callers(a, specs, next_local);
            }
        }
        Core::Let(_, _, v, b) => {
            rewrite_cont_callers(v, specs, next_local);
            rewrite_cont_callers(b, specs, next_local);
        }
        Core::Join { body, rest, .. } => {
            rewrite_cont_callers(body, specs, next_local);
            rewrite_cont_callers(rest, specs, next_local);
        }
        Core::If(c, t, f) => {
            rewrite_cont_callers(c, specs, next_local);
            rewrite_cont_callers(&mut t.body, specs, next_local);
            rewrite_cont_callers(&mut f.body, specs, next_local);
        }
        Core::Case { scrut, alts } => {
            rewrite_cont_callers(scrut, specs, next_local);
            for a in alts {
                rewrite_cont_callers(&mut a.body, specs, next_local);
            }
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => rewrite_cont_callers(d, specs, next_local),
        Core::Release(rel) => { let d = &mut rel.body; rewrite_cont_callers(d, specs, next_local) },
        _ => {}
    }
}

struct ContCand {
    k_idx: usize,
    arg_cls: Class,
    orig_params: Vec<Class>,
    has_direct_k_call: bool,
    mutual_edges: Vec<(String, usize)>,
}

fn contify_continuations(program: &mut Program, analyzer: &Analyzer, next_local: &mut usize) -> usize {
    let mut arities: HashMap<String, usize> = HashMap::new();
    let mut fn_by_name: HashMap<String, usize> = HashMap::new();
    let mut existing_names: HashSet<String> = HashSet::new();
    for (idx, f) in program.fns.iter().enumerate() {
        existing_names.insert(f.id.to_string());
        if f.prim.is_none() && f.ctor.is_none() && !f.meta.prim_body {
            arities.insert(f.id.to_string(), f.params.len());
            fn_by_name.insert(f.id.to_string(), idx);
        }
    }
    let mut non_saturated: HashSet<String> = HashSet::new();
    for f in &program.fns {
        if f.prim.is_none() && f.ctor.is_none() && !f.meta.prim_body {
            collect_non_saturated_globals(&f.body, &arities, &mut non_saturated);
        }
    }
    let main_id = program.main.as_ref().map(|m| m.as_str());

    // Step 1: collect all structurally eligible functions and their arities.
    let mut eligible_arities: HashMap<String, usize> = HashMap::new();
    let mut eligible_order: Vec<(usize, String)> = Vec::new();
    for (idx, f) in program.fns.iter().enumerate() {
        let Some(info) = analyzer.fns.get(f.id.as_str()) else { continue };
        if !info.definable
            || f.params.is_empty()
            || f.repr.value_result.is_some()
            || !f.repr.value_params.is_empty()
            || f.repr.result == Some(Class::Wide)
            || analyzer.top_units.contains(f.id.as_str())
            || main_id == Some(f.id.as_str())
            || f.id.as_str().contains("$cont")
            || non_saturated.contains(f.id.as_str())
            || analyzer.escaped_lams.iter().any(|(fid, _)| fid == &f.id.symbol())
        {
            continue;
        }
        eligible_arities.insert(f.id.to_string(), f.params.len());
        eligible_order.push((idx, f.id.to_string()));
    }

    // Step 2: discover local continuation candidates (direct k calls + mutual tail edges).
    let mut cands: HashMap<String, ContCand> = HashMap::new();
    for (idx, fname) in &eligible_order {
        let f = &program.fns[*idx];
        let mut chosen: Option<ContCand> = None;
        for ki in 0..f.params.len() {
            if f.repr.params.get(ki).copied() != Some(Class::Obj) {
                continue;
            }
            let kv = analyzer.get_local(&f.id.symbol(), LocalId(ki));
            let LamSet::Finite(targets) = &kv.lams else { continue };
            if targets.is_empty() || targets.len() > MAX_WEB_DEVIRT {
                continue;
            }
            let mut common_cls: Option<Class> = None;
            let mut targets_ok = true;
            for t in targets {
                let Some(ti) = analyzer.fns.get(&t.fn_id) else {
                    targets_ok = false;
                    break;
                };
                if !ti.definable || ti.arity != t.env_len + 1 {
                    targets_ok = false;
                    break;
                }
                let Some(tfn_idx) = fn_by_name.get(&t.fn_id).copied() else {
                    targets_ok = false;
                    break;
                };
                let tfn = &program.fns[tfn_idx];
                if !tfn.repr.value_params.is_empty() {
                    targets_ok = false;
                    break;
                }
                let Some(&acls) = tfn.repr.params.get(t.env_len) else {
                    targets_ok = false;
                    break;
                };
                if matches!(acls, Class::Wide) || acls.is_val() {
                    targets_ok = false;
                    break;
                }
                match common_cls {
                    None => common_cls = Some(acls),
                    Some(prev) if prev == acls => {}
                    Some(_) => {
                        targets_ok = false;
                        break;
                    }
                }
            }
            let Some(arg_cls) = common_cls else { continue };
            if !targets_ok {
                continue;
            }
            let mut has_direct_k_call = false;
            let mut mutual_edges: Vec<(String, usize)> = Vec::new();
            if collect_cont_tail_uses(
                &f.body,
                LocalId(ki),
                true,
                &eligible_arities,
                &mut has_direct_k_call,
                &mut mutual_edges,
            ) && (has_direct_k_call || !mutual_edges.is_empty())
            {
                chosen = Some(ContCand {
                    k_idx: ki,
                    arg_cls,
                    orig_params: f.repr.params.clone(),
                    has_direct_k_call,
                    mutual_edges,
                });
                break;
            }
        }
        if let Some(cand) = chosen {
            cands.insert(fname.clone(), cand);
        }
    }

    // Step 3: Fluet-Weeks greatest-fixed-point pruning across mutual tail edges.
    loop {
        let mut to_remove: Vec<String> = Vec::new();
        for (fname, cand) in &cands {
            let edges_ok = cand.mutual_edges.iter().all(|(callee, pos)| {
                cands.get(callee).is_some_and(|cc| {
                    cc.k_idx == *pos && cc.arg_cls == cand.arg_cls
                })
            });
            if !edges_ok {
                to_remove.push(fname.clone());
            }
        }
        if to_remove.is_empty() {
            break;
        }
        for name in to_remove {
            cands.remove(&name);
        }
    }

    // Step 4: keep only candidates that can reach a direct continuation invocation `k arg`.
    let mut can_reach_k: HashSet<String> = cands
        .iter()
        .filter(|(_, c)| c.has_direct_k_call)
        .map(|(n, _)| n.clone())
        .collect();
    loop {
        let mut added = false;
        for (fname, cand) in &cands {
            if !can_reach_k.contains(fname)
                && cand
                    .mutual_edges
                    .iter()
                    .any(|(callee, _)| can_reach_k.contains(callee))
            {
                can_reach_k.insert(fname.clone());
                added = true;
            }
        }
        if !added {
            break;
        }
    }
    cands.retain(|name, _| can_reach_k.contains(name));

    if cands.is_empty() {
        return 0;
    }

    // Step 5: assign `$cont` names & specs for all surviving SCC members before rewriting bodies.
    let mut specs: HashMap<String, ContifySpec> = HashMap::new();
    let mut surviving_order: Vec<(usize, String)> = Vec::new();
    for (idx, fname) in &eligible_order {
        let Some(cand) = cands.get(fname) else { continue };
        let mut k = 0usize;
        let cont_name = loop {
            let cand_name = if k == 0 {
                format!("{fname}$cont")
            } else {
                format!("{fname}$cont{k}")
            };
            if existing_names.insert(cand_name.clone()) {
                break cand_name;
            }
            k += 1;
        };
        specs.insert(
            fname.clone(),
            ContifySpec {
                cont_name,
                k_idx: cand.k_idx,
                orig_params: cand.orig_params.clone(),
                arg_class: cand.arg_cls,
            },
        );
        surviving_order.push((*idx, fname.clone()));
    }

    let mut new_cont_fns: Vec<crate::core::FnDef> = Vec::with_capacity(surviving_order.len());
    for (idx, fname) in surviving_order {
        let cand = &cands[&fname];
        let spec = &specs[&fname];
        let f = &program.fns[idx];
        let ki = cand.k_idx;
        let mut cf = f.clone();
        cf.id = GlobalId::from_interned((spec.cont_name.clone()).into());
        cf.params.remove(ki);
        if ki < cf.repr.params.len() {
            cf.repr.params.remove(ki);
        }
        if ki < cf.repr.value_params.len() {
            cf.repr.value_params.remove(ki);
        }
        if ki < cf.meta.contract.params.len() {
            cf.meta.contract.params.remove(ki);
        }
        cf.meta.contract.result_range = None;
        cf.meta.contract.result_narrow = None;
        cf.repr.result = Some(cand.arg_cls);
        cf.repr.value_result = None;
        cf.meta.unique_params = cf
            .meta
            .unique_params
            .iter()
            .filter_map(|&i| {
                if i == ki {
                    None
                } else if i > ki {
                    Some(i - 1)
                } else {
                    Some(i)
                }
            })
            .collect();
        cf.meta.immortal_params = cf
            .meta
            .immortal_params
            .iter()
            .filter_map(|&i| {
                if i == ki {
                    None
                } else if i > ki {
                    Some(i - 1)
                } else {
                    Some(i)
                }
            })
            .collect();
        rewrite_cont_tail(&mut cf.body, &specs, ki);
        shift_locals_after_drop(&mut cf.body, ki);
        new_cont_fns.push(cf);
    }

    for f in &mut program.fns {
        if f.prim.is_none() && f.ctor.is_none() && !f.meta.prim_body {
            rewrite_cont_callers(&mut f.body, &specs, next_local);
        }
    }
    for f in &mut new_cont_fns {
        rewrite_cont_callers(&mut f.body, &specs, next_local);
    }
    let count = new_cont_fns.len();
    program.fns.extend(new_cont_fns);
    count
}

// =========================================================================
// Phase 8: 1-CFA Factory-Site Cloning (#7a)
// =========================================================================

#[crate::grows_stack]
fn collect_global_and_lam_refs(e: &Core, out: &mut HashSet<String>) {
    match e {
        Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => {
            for h in holes {
                collect_global_and_lam_refs(h, out);
            }
        }
        Core::Global(id, classes) if classes.is_empty() => {
            out.insert(id.to_string());
        }
        Core::Lam { fn_id, env, .. } => {
            out.insert(fn_id.to_string());
            for a in env {
                collect_global_and_lam_refs(a, out);
            }
        }
        Core::App(h, args) => {
            collect_global_and_lam_refs(h, out);
            for a in args {
                collect_global_and_lam_refs(a, out);
            }
        }
        Core::InstDict(_, env, _) | Core::Reuse { args: env, .. } => {
            for a in env {
                collect_global_and_lam_refs(a, out);
            }
        }
        Core::Jump { args: env, .. } => {
            for a in env {
                collect_global_and_lam_refs(a, out);
            }
        }
        Core::Let(_, _, v, b) => {
            collect_global_and_lam_refs(v, out);
            collect_global_and_lam_refs(b, out);
        }
        Core::Join { body, rest, .. } => {
            collect_global_and_lam_refs(body, out);
            collect_global_and_lam_refs(rest, out);
        }
        Core::If(c, t, f) => {
            collect_global_and_lam_refs(c, out);
            collect_global_and_lam_refs(&t.body, out);
            collect_global_and_lam_refs(&f.body, out);
        }
        Core::Case { scrut, alts } => {
            collect_global_and_lam_refs(scrut, out);
            for a in alts {
                collect_global_and_lam_refs(&a.body, out);
            }
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => collect_global_and_lam_refs(d, out),
        Core::Release(rel) => { let d = &rel.body; collect_global_and_lam_refs(d, out) },
        _ => {}
    }
}

#[crate::grows_stack]
fn rewrite_global_and_lam_refs(e: &mut Core, renames: &HashMap<String, String>) {
    match e {
        Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => {
            for h in holes {
                rewrite_global_and_lam_refs(h, renames);
            }
        }
        Core::Global(id, classes) if classes.is_empty() => {
            if let Some(to) = renames.get(id.as_str()) {
                *id = crate::core::GlobalId::from_interned((to.clone()).into());
            }
        }
        Core::Lam { fn_id, env, .. } => {
            if let Some(to) = renames.get(fn_id.as_str()) {
                *fn_id = crate::core::GlobalId::from_interned((to.clone()).into());
            }
            for a in env {
                rewrite_global_and_lam_refs(a, renames);
            }
        }
        Core::App(h, args) => {
            rewrite_global_and_lam_refs(h, renames);
            for a in args {
                rewrite_global_and_lam_refs(a, renames);
            }
        }
        Core::InstDict(_, env, _) | Core::Reuse { args: env, .. } => {
            for a in env {
                rewrite_global_and_lam_refs(a, renames);
            }
        }
        Core::Jump { args: env, .. } => {
            for a in env {
                rewrite_global_and_lam_refs(a, renames);
            }
        }
        Core::Let(_, _, v, b) => {
            rewrite_global_and_lam_refs(v, renames);
            rewrite_global_and_lam_refs(b, renames);
        }
        Core::Join { body, rest, .. } => {
            rewrite_global_and_lam_refs(body, renames);
            rewrite_global_and_lam_refs(rest, renames);
        }
        Core::If(c, t, f) => {
            rewrite_global_and_lam_refs(c, renames);
            rewrite_global_and_lam_refs(&mut t.body, renames);
            rewrite_global_and_lam_refs(&mut f.body, renames);
        }
        Core::Case { scrut, alts } => {
            rewrite_global_and_lam_refs(scrut, renames);
            for a in alts {
                rewrite_global_and_lam_refs(&mut a.body, renames);
            }
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => rewrite_global_and_lam_refs(d, renames),
        Core::Release(rel) => { let d = &mut rel.body; rewrite_global_and_lam_refs(d, renames) },
        _ => {}
    }
}

#[crate::grows_stack]
fn subst_const_params(e: &mut Core, substs: &HashMap<LocalId, Core>) {
    if substs.is_empty() {
        return;
    }
    match e {
        Core::Var(l) => {
            if let Some(repl) = substs.get(l) {
                *e = repl.clone();
            }
        }
        Core::Let(lhs, _, v, b) => {
            subst_const_params(v, substs);
            if substs.contains_key(lhs) {
                let mut inner = substs.clone();
                inner.remove(lhs);
                subst_const_params(b, &inner);
            } else {
                subst_const_params(b, substs);
            }
        }
        Core::Join {
            params, body, rest, ..
        } => {
            subst_const_params(rest, substs);
            let mut inner = substs.clone();
            for (l, _) in params {
                inner.remove(l);
            }
            subst_const_params(body, &inner);
        }
        Core::Case { scrut, alts } => {
            subst_const_params(scrut, substs);
            for a in alts {
                let mut inner = substs.clone();
                inner.retain(|k, _| !pat_binds_local(&a.pat, *k));
                subst_const_params(&mut a.body, &inner);
            }
        }
        Core::If(c, t, f) => {
            subst_const_params(c, substs);
            subst_const_params(&mut t.body, substs);
            subst_const_params(&mut f.body, substs);
        }
        Core::App(h, args) => {
            subst_const_params(h, substs);
            for a in args {
                subst_const_params(a, substs);
            }
        }
        Core::Lam { env, .. } | Core::InstDict(_, env, _) | Core::Reuse { args: env, .. } => {
            for a in env {
                subst_const_params(a, substs);
            }
        }
        Core::Jump { args: env, .. } => {
            for a in env {
                subst_const_params(a, substs);
            }
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => subst_const_params(d, substs),
        Core::Release(rel) => { let d = &mut rel.body; subst_const_params(d, substs) },
        Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => {
            for h in holes {
                subst_const_params(h, substs);
            }
        }
        _ => {}
    }
}

#[crate::grows_stack]
fn fold_trivial_factory_consts(e: &mut Core, ctors: &HashMap<String, (usize, usize)>) {
    match e {
        Core::Let(_, _, v, b) => {
            fold_trivial_factory_consts(v, ctors);
            fold_trivial_factory_consts(b, ctors);
        }
        Core::Join { body, rest, .. } => {
            fold_trivial_factory_consts(body, ctors);
            fold_trivial_factory_consts(rest, ctors);
        }
        Core::App(h, args) => {
            fold_trivial_factory_consts(h, ctors);
            for a in args.iter_mut() {
                fold_trivial_factory_consts(a, ctors);
            }
            if args.len() == 2 {
                if let (Core::Prim(PrimOp::Cmp { ty, op }), Core::Int(a), Core::Int(b)) =
                    (&**h, &args[0], &args[1])
                {
                    if matches!(ty, Scalar::I64 | Scalar::I32 | Scalar::I16 | Scalar::I8 | Scalar::U64 | Scalar::U32 | Scalar::U16 | Scalar::U8) {
                        let res = match op {
                            CmpOp::Eq => a == b,
                            CmpOp::Ne => a != b,
                            CmpOp::Lt => a < b,
                            CmpOp::Le => a <= b,
                            CmpOp::Gt => a > b,
                            CmpOp::Ge => a >= b,
                        };
                        *e = Core::Bool(res);
                    }
                } else if let (Core::Prim(op), Core::Bool(a), Core::Bool(b)) =
                    (&**h, &args[0], &args[1])
                {
                    let res = match op {
                        PrimOp::AndBool => Some(*a && *b),
                        PrimOp::OrBool => Some(*a || *b),
                        PrimOp::EqBool => Some(*a == *b),
                        PrimOp::NeBool => Some(*a != *b),
                        _ => None,
                    };
                    if let Some(val) = res {
                        *e = Core::Bool(val);
                    }
                }
            } else if args.len() == 1 {
                if let (Core::Prim(PrimOp::NotBool), Core::Bool(a)) = (&**h, &args[0]) {
                    *e = Core::Bool(!*a);
                }
            }
        }
        Core::If(c, t, f) => {
            fold_trivial_factory_consts(c, ctors);
            fold_trivial_factory_consts(&mut t.body, ctors);
            fold_trivial_factory_consts(&mut f.body, ctors);
            match &**c {
                Core::Bool(true) => {
                    let chosen = *std::mem::replace(&mut t.body, Box::new(Core::Unit));
                    *e = chosen;
                }
                Core::Bool(false) => {
                    let chosen = *std::mem::replace(&mut f.body, Box::new(Core::Unit));
                    *e = chosen;
                }
                _ => {}
            }
        }
        Core::Case { scrut, alts } => {
            fold_trivial_factory_consts(scrut, ctors);
            for a in alts.iter_mut() {
                fold_trivial_factory_consts(&mut a.body, ctors);
            }
            if let Core::Ctor(cname, _) = &**scrut {
                if let Some(&(ctag, 0)) = ctors.get(cname.as_str()) {
                    let mut chosen: Option<Core> = None;
                    for a in alts.iter_mut() {
                        match &a.pat {
                            CPat::Con { tag, fields, .. } if *tag == ctag && fields.is_empty() => {
                                chosen = Some(std::mem::replace(&mut a.body, Core::Unit));
                                break;
                            }
                            CPat::Wild => {
                                chosen = Some(std::mem::replace(&mut a.body, Core::Unit));
                                break;
                            }
                            _ => {}
                        }
                    }
                    if let Some(body) = chosen {
                        *e = body;
                    }
                }
            }
        }
        Core::Lam { env, .. } | Core::InstDict(_, env, _) | Core::Reuse { args: env, .. } => {
            for a in env {
                fold_trivial_factory_consts(a, ctors);
            }
        }
        Core::Jump { args: env, .. } => {
            for a in env {
                fold_trivial_factory_consts(a, ctors);
            }
        }
        _ => {}
    }
}

struct FactorySite {
    ptr: usize,
    callee: String,
    sigs: Vec<String>,
    const_args: Vec<Option<Core>>,
}

#[crate::grows_stack]
fn collect_factory_sites(
    caller: &str,
    e: &Core,
    analyzer: &Analyzer,
    eligible: &HashSet<String>,
    out: &mut Vec<FactorySite>,
) {
    match e {
        Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => {
            for h in holes {
                collect_factory_sites(caller, h, analyzer, eligible, out);
            }
        }
        Core::App(head, args) => {
            if let Core::Global(callee, classes) = &**head {
                if classes.is_empty() && callee.symbol() != caller && eligible.contains(callee.as_str()) {
                    if let Some(info) = analyzer.fns.get(callee.as_str()) {
                        if args.len() == info.arity {
                            let mut sigs = Vec::with_capacity(args.len());
                            let mut const_args = Vec::with_capacity(args.len());
                            let mut any_useful = false;
                            for a in args {
                                match a {
                                    Core::Int(n) => {
                                        sigs.push(format!("I:{n}"));
                                        const_args.push(Some(Core::Int(*n)));
                                        any_useful = true;
                                    }
                                    Core::Bool(b) => {
                                        sigs.push(format!("B:{b}"));
                                        const_args.push(Some(Core::Bool(*b)));
                                        any_useful = true;
                                    }
                                    Core::Ctor(c, cs) if cs.is_empty() => {
                                        sigs.push(format!("K:{}", c.symbol()));
                                        const_args.push(Some(Core::Ctor(c.clone(), vec![])));
                                        any_useful = true;
                                    }
                                    _ => {
                                        let v = analyzer.eval_readonly(caller, a);
                                        let s = abs_sig(analyzer, &v, MAX_SIG_DEPTH);
                                        if sig_is_useful(&s) {
                                            sigs.push(s);
                                            any_useful = true;
                                        } else {
                                            sigs.push("*".to_string());
                                        }
                                        const_args.push(None);
                                    }
                                }
                            }
                            if any_useful {
                                out.push(FactorySite {
                                    ptr: e as *const Core as usize,
                                    callee: callee.to_string(),
                                    sigs,
                                    const_args,
                                });
                            }
                        }
                    }
                }
            }
            collect_factory_sites(caller, head, analyzer, eligible, out);
            for a in args {
                collect_factory_sites(caller, a, analyzer, eligible, out);
            }
        }
        Core::Lam { env, .. } | Core::InstDict(_, env, _) | Core::Reuse { args: env, .. } => {
            for a in env {
                collect_factory_sites(caller, a, analyzer, eligible, out);
            }
        }
        Core::Jump { args: env, .. } => {
            for a in env {
                collect_factory_sites(caller, a, analyzer, eligible, out);
            }
        }
        Core::Let(_, _, v, b) => {
            collect_factory_sites(caller, v, analyzer, eligible, out);
            collect_factory_sites(caller, b, analyzer, eligible, out);
        }
        Core::Join { body, rest, .. } => {
            collect_factory_sites(caller, body, analyzer, eligible, out);
            collect_factory_sites(caller, rest, analyzer, eligible, out);
        }
        Core::If(c, t, f) => {
            collect_factory_sites(caller, c, analyzer, eligible, out);
            collect_factory_sites(caller, &t.body, analyzer, eligible, out);
            collect_factory_sites(caller, &f.body, analyzer, eligible, out);
        }
        Core::Case { scrut, alts } => {
            collect_factory_sites(caller, scrut, analyzer, eligible, out);
            for a in alts {
                collect_factory_sites(caller, &a.body, analyzer, eligible, out);
            }
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => collect_factory_sites(caller, d, analyzer, eligible, out),
        Core::Release(rel) => { let d = &rel.body; collect_factory_sites(caller, d, analyzer, eligible, out) },
        _ => {}
    }
}

fn factory_specialize(program: &mut Program, analyzer: &Analyzer) -> usize {
    let mut fn_idx: HashMap<String, usize> = HashMap::new();
    let mut existing_names: HashSet<String> = HashSet::new();
    let mut referrers: HashMap<String, HashSet<String>> = HashMap::new();
    let mut refs_by_fn: HashMap<String, HashSet<String>> = HashMap::new();
    for (idx, f) in program.fns.iter().enumerate() {
        existing_names.insert(f.id.to_string());
        fn_idx.insert(f.id.to_string(), idx);
        if f.prim.is_none() && f.ctor.is_none() && !f.meta.prim_body {
            let mut refs = HashSet::new();
            collect_global_and_lam_refs(&f.body, &mut refs);
            for r in &refs {
                referrers.entry(r.clone()).or_default().insert(f.id.to_string());
            }
            refs_by_fn.insert(f.id.to_string(), refs);
        }
    }

    let main_id = program.main.as_ref().map(|m| m.as_str());
    let mut eligible: HashSet<String> = HashSet::new();
    for f in &program.fns {
        let Some(info) = analyzer.fns.get(f.id.as_str()) else { continue };
        let returns_lam = matches!(
            analyzer.returns.get(f.id.as_str()).map(|v| &v.lams),
            Some(LamSet::Finite(set)) if !set.is_empty()
        );
        let is_self_rec = referrers
            .get(f.id.as_str())
            .is_some_and(|rs| rs.contains(f.id.as_str()));
        if info.definable
            && returns_lam
            && !is_self_rec
            && !f.params.is_empty()
            && !analyzer.top_units.contains(f.id.as_str())
            && main_id != Some(f.id.as_str())
            && !f.id.as_str().contains("$fac")
            && !f.id.as_str().contains("$lss")
            && !f.id.as_str().contains("$cont")
            && !analyzer.escaped_lams.iter().any(|(fid, _)| fid == &f.id.symbol())
            && core_node_count(&f.body, MAX_FACTORY_BODY_NODES) <= MAX_FACTORY_BODY_NODES
        {
            eligible.insert(f.id.to_string());
        }
    }
    if eligible.is_empty() {
        return 0;
    }

    let mut raw_sites: Vec<FactorySite> = Vec::new();
    for f in &program.fns {
        if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body {
            continue;
        }
        collect_factory_sites(&f.id.symbol(), &f.body, analyzer, &eligible, &mut raw_sites);
    }
    if raw_sites.is_empty() {
        return 0;
    }

    let mut distinct_by_fn: HashMap<String, HashSet<Vec<String>>> = HashMap::new();
    for s in &raw_sites {
        distinct_by_fn
            .entry(s.callee.clone())
            .or_default()
            .insert(s.sigs.clone());
    }

    let mut per_fn_counts: HashMap<String, usize> = HashMap::new();
    let mut sig_to_clone: HashMap<(String, Vec<String>), String> = HashMap::new();
    let mut redirects: HashMap<usize, String> = HashMap::new();
    struct FacSpec {
        callee: String,
        fac_name: String,
        suffix_idx: usize,
        const_args: Vec<Option<Core>>,
    }
    let mut fac_specs: Vec<FacSpec> = Vec::new();

    for site in raw_sites {
        if distinct_by_fn
            .get(&site.callee)
            .map_or(0, |s| s.len())
            < 2
        {
            continue;
        }
        let key = (site.callee.clone(), site.sigs);
        let fac_name = if let Some(existing) = sig_to_clone.get(&key) {
            existing.clone()
        } else {
            if fac_specs.len() >= MAX_TOTAL_FACTORY_CLONES {
                continue;
            }
            let cnt = per_fn_counts.get(&site.callee).copied().unwrap_or(0);
            if cnt >= MAX_FACTORY_CLONES_PER_FN {
                continue;
            }
            let mut k = cnt;
            let name = loop {
                let cand = format!("{}$fac{k}", site.callee);
                if existing_names.insert(cand.clone()) {
                    break cand;
                }
                k += 1;
            };
            per_fn_counts.insert(site.callee.clone(), k + 1);
            sig_to_clone.insert(key, name.clone());
            fac_specs.push(FacSpec {
                callee: site.callee,
                fac_name: name.clone(),
                suffix_idx: k,
                const_args: site.const_args,
            });
            name
        };
        redirects.insert(site.ptr, fac_name);
    }

    if fac_specs.is_empty() {
        return 0;
    }

    let mut private_lams_cache: HashMap<String, Vec<String>> = HashMap::new();
    let mut new_fns: Vec<crate::core::FnDef> = Vec::new();
    let cloned_fac_count = fac_specs.len();

    for spec in fac_specs {
        let priv_lams = private_lams_cache
            .entry(spec.callee.clone())
            .or_insert_with(|| {
                let mut found = Vec::new();
                if let Some(refs) = refs_by_fn.get(&spec.callee) {
                    let mut sorted: Vec<&String> = refs.iter().collect();
                    sorted.sort();
                    for r in sorted {
                        if r == &spec.callee
                            || analyzer.top_units.contains(r.as_str())
                            || main_id == Some(r.as_str())
                            || !analyzer.fns.get(r.as_str()).is_some_and(|i| i.definable)
                        {
                            continue;
                        }
                        if let Some(rs) = referrers.get(r.as_str()) {
                            let only_callee = rs.contains(&spec.callee)
                                && rs.iter().all(|u| u == &spec.callee || u == r);
                            if only_callee {
                                found.push(r.clone());
                            }
                        }
                    }
                }
                found
            });

        let mut lam_renames: HashMap<String, String> = HashMap::new();
        for l_name in priv_lams.iter() {
            let mut m = spec.suffix_idx;
            let l_clone = loop {
                let cand = format!("{l_name}$fac{m}");
                if existing_names.insert(cand.clone()) {
                    break cand;
                }
                m += 1;
            };
            lam_renames.insert(l_name.clone(), l_clone);
        }

        for (l_name, l_clone) in &lam_renames {
            let mut ldef = program.fns[fn_idx[l_name]].clone();
            ldef.id = GlobalId::from_interned((l_clone.clone()).into());
            rewrite_global_and_lam_refs(&mut ldef.body, &lam_renames);
            new_fns.push(ldef);
        }

        let mut fdef = program.fns[fn_idx[&spec.callee]].clone();
        fdef.id = GlobalId::from_interned((spec.fac_name).into());
        let mut substs = HashMap::new();
        for (j, opt_c) in spec.const_args.into_iter().enumerate() {
            if let Some(c) = opt_c {
                substs.insert(LocalId(j), c);
            }
        }
        subst_const_params(&mut fdef.body, &substs);
        fold_trivial_factory_consts(&mut fdef.body, &analyzer.ctors);
        rewrite_global_and_lam_refs(&mut fdef.body, &lam_renames);
        new_fns.push(fdef);
    }

    for f in &mut program.fns {
        if f.prim.is_none() && f.ctor.is_none() && !f.meta.prim_body {
            rewrite_poly_redirects(&mut f.body, &redirects);
        }
    }
    program.fns.extend(new_fns);
    cloned_fac_count
}

// =========================================================================
// Phase 4: Web-Local Closure Representation Specialization
// =========================================================================

type TargetKey = (String, usize);

#[derive(Clone, Debug)]
struct SingleCtorInfo {
    tag: usize,
    classes: Vec<Class>,
}

#[derive(Clone, Debug)]
enum SlotRepl {
    Kept(usize),
    Const(Core),
    DupOf(usize),
    FlattenedCtor {
        ctor_name: String,
        classes: Vec<Class>,
        start_pos: usize,
    },
}

#[derive(Clone, Debug)]
struct WebAdtVariant {
    ctor_name: String,
    tag: usize,
    field_classes: Vec<Class>,
    slot_replacements: Vec<SlotRepl>,
    flat_fn: Option<String>,
}

#[derive(Clone, Debug)]
enum WebLowering {
    /// Single-capture `Class::Obj` passthrough: closure represented directly
    /// as the captured `Obj` word (no header, no allocation).
    ObjPassthrough,
    /// Single-member monomorphic web keeping a single `Class::Raw` word:
    /// represented directly as an unboxed `Class::Raw` scalar (`i64`), zero
    /// heap allocation and zero RC operations.
    RawPassthrough {
        variant: WebAdtVariant,
    },
    /// Monomorphic web with zero kept fields (all captureless or pruned):
    /// represented directly as a `Class::Raw` discriminant `Core::Int(tag)`
    /// switched via `icmp eq`, zero heap/static blocks and zero RC.
    RawEnumTag {
        variants: HashMap<TargetKey, WebAdtVariant>,
        ordered: Vec<(TargetKey, WebAdtVariant)>,
    },
    /// Captureless multi-lambda enum or compact `#Defunc$W` ADT carrying only
    /// retained/flattened captured fields `(fn_id, env_len)` -> `WebAdtVariant`.
    Adt {
        variants: HashMap<TargetKey, WebAdtVariant>,
        ordered: Vec<(TargetKey, WebAdtVariant)>,
    },
}

#[derive(Default)]
struct MonoUnboxCarriers {
    fn_params: HashMap<String, Vec<usize>>,
    fn_results: HashSet<String>,
    lets: HashMap<String, HashSet<LocalId>>,
    join_params: HashMap<String, HashSet<(JoinId, usize)>>,
    pat_vars: HashMap<String, HashSet<LocalId>>,
    claimed_sites: HashSet<CtorSiteId>,
    ctor_site_rewrites: HashMap<usize, String>,
    case_con_slots: HashMap<usize, Vec<(usize, usize)>>,
    proj_ptrs: HashSet<usize>,
    cloned_ctor_fns: Vec<FnDef>,
    saw_niche_obj: bool,
    max_sentinel: Option<i64>,
}

impl MonoUnboxCarriers {
    fn merge_from(&mut self, other: MonoUnboxCarriers) {
        for (u, ps) in other.fn_params {
            self.fn_params.entry(u).or_default().extend(ps);
        }
        self.fn_results.extend(other.fn_results);
        for (u, ls) in other.lets {
            self.lets.entry(u).or_default().extend(ls);
        }
        for (u, js) in other.join_params {
            self.join_params.entry(u).or_default().extend(js);
        }
        for (u, pvs) in other.pat_vars {
            self.pat_vars.entry(u).or_default().extend(pvs);
        }
        self.claimed_sites.extend(other.claimed_sites);
        self.ctor_site_rewrites.extend(other.ctor_site_rewrites);
        for (ptr, entries) in other.case_con_slots {
            self.case_con_slots.entry(ptr).or_default().extend(entries);
        }
        self.proj_ptrs.extend(other.proj_ptrs);
        self.cloned_ctor_fns.extend(other.cloned_ctor_fns);
        self.saw_niche_obj |= other.saw_niche_obj;
        if let Some(s) = other.max_sentinel {
            self.max_sentinel = Some(self.max_sentinel.map_or(s, |m| m.max(s)));
        }
    }
}

struct ContainerUnboxPlan {
    sites: HashSet<CtorSiteId>,
    // (dname, suffix, tag) -> unboxed field slot indices
    slots: HashMap<(String, String, usize), BTreeSet<usize>>,
    // (dname, suffix) -> new_dname
    new_datas: HashMap<(String, String), String>,
    // (dname, suffix, tag) -> new_ctor_name
    new_ctors: HashMap<(String, String, usize), String>,
    // sid -> (dname, suffix)
    site_families: HashMap<CtorSiteId, (String, String)>,
}

fn ctor_intersects(ctors: &CtorSet, set: &HashSet<CtorSiteId>) -> bool {
    match ctors {
        CtorSet::Finite(s) => s.iter().any(|id| set.contains(id)),
        CtorSet::Unknown => false,
    }
}

fn ctor_subset_of(ctors: &CtorSet, set: &HashSet<CtorSiteId>) -> bool {
    match ctors {
        CtorSet::Finite(s) => s.iter().all(|id| set.contains(id)),
        CtorSet::Unknown => false,
    }
}

fn ctor_suffix(name: &str) -> &str {
    let base_len = crate::repr::base_unit(name).len();
    &name[base_len..]
}

fn absval_ctor_family(
    ctors: &CtorSet,
    plan: &ContainerUnboxPlan,
) -> Option<(String, String)> {
    let CtorSet::Finite(sids) = ctors else {
        return None;
    };
    let mut found: Option<(String, String)> = None;
    for sid in sids {
        let fk = plan.site_families.get(sid)?;
        if let Some(prev) = &found {
            if prev != fk {
                return None;
            }
        } else {
            found = Some(fk.clone());
        }
    }
    found
}

fn accept_unboxed_carrier_class(cls: Class, allow_niche_obj: bool, carriers: &mut MonoUnboxCarriers) -> bool {
    if cls == Class::Obj {
        true
    } else if allow_niche_obj && cls == Class::TObj {
        carriers.saw_niche_obj = true;
        true
    } else {
        false
    }
}

fn match_wordcmp_sentinel<'a>(
    op: PrimOp,
    args: &'a [Core],
) -> Option<(i64, &'a Core)> {
    if !matches!(
        op,
        PrimOp::WordCmp {
            op: CmpOp::Eq | CmpOp::Ne,
            ..
        }
    ) || args.len() != 2
    {
        return None;
    }
    match (&args[0], &args[1]) {
        (Core::Int(s), other) | (other, Core::Int(s)) if *s >= 0 && *s < 16 => Some((*s, other)),
        _ => None,
    }
}

fn lamset_intersects(lams: &LamSet, member_set: &HashSet<TargetKey>) -> bool {
    match lams {
        LamSet::Finite(set) | LamSet::OpenWith(set) => set
            .iter()
            .any(|t| member_set.contains(&(t.fn_id.clone(), t.env_len))),
        LamSet::Unknown => false,
    }
}

fn lamset_subset_of(lams: &LamSet, member_set: &HashSet<TargetKey>) -> bool {
    match lams {
        LamSet::Finite(set) => set
            .iter()
            .all(|t| member_set.contains(&(t.fn_id.clone(), t.env_len))),
        LamSet::OpenWith(_) | LamSet::Unknown => false,
    }
}

fn expr_intersects_web(e: &Core, unit: &str, analyzer: &Analyzer, member_set: &HashSet<TargetKey>) -> bool {
    let av = analyzer.eval_readonly(unit, e);
    lamset_intersects(&av.lams, member_set)
}

#[crate::grows_stack]
fn check_mono_unbox_expr(
    e: &Core,
    unit: &str,
    analyzer: &Analyzer,
    member_set: &HashSet<TargetKey>,
    allow_niche_obj: bool,
    container: Option<&ContainerUnboxPlan>,
    carriers: &mut MonoUnboxCarriers,
) -> bool {
    let ptr = e as *const Core as usize;
    let c_intersects = |ctors: &CtorSet| container.is_some_and(|c| ctor_intersects(ctors, &c.sites));
    let expr_ctor_intersects = |ex: &Core| {
        container.is_some_and(|c| ctor_intersects(&analyzer.eval_readonly(unit, ex).ctors, &c.sites))
    };
    match e {
        Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => {
            !holes.iter().any(|h| expr_intersects_web(h, unit, analyzer, member_set) || expr_ctor_intersects(h))
        }
        Core::Let(lhs, cls, v, b) => {
            if !check_mono_unbox_expr(v, unit, analyzer, member_set, allow_niche_obj, container, carriers)
                || !check_mono_unbox_expr(b, unit, analyzer, member_set, allow_niche_obj, container, carriers)
            {
                return false;
            }
            let lv = analyzer.get_local(unit, *lhs);
            let rv = analyzer.eval_readonly(unit, v);
            let touches = lamset_intersects(&lv.lams, member_set) || lamset_intersects(&rv.lams, member_set);
            if touches {
                if !accept_unboxed_carrier_class(*cls, allow_niche_obj, carriers)
                    || !lamset_subset_of(&lv.lams, member_set)
                    || !lamset_subset_of(&rv.lams, member_set)
                {
                    return false;
                }
                carriers.lets.entry(unit.to_string()).or_default().insert(*lhs);
            }
            if c_intersects(&lv.ctors) || c_intersects(&rv.ctors) {
                if *cls != Class::Obj
                    || container.is_some_and(|c| !ctor_subset_of(&lv.ctors, &c.sites) || !ctor_subset_of(&rv.ctors, &c.sites))
                {
                    return false;
                }
            }
            true
        }
        Core::Join {
            id,
            params,
            body,
            rest,
        } => {
            for (idx, (pid, cls)) in params.iter().enumerate() {
                let pv = analyzer.get_local(unit, *pid);
                let jv = analyzer
                    .join_params
                    .get(unit)
                    .and_then(|m| m.get(&(*id, idx)));
                let touches = lamset_intersects(&pv.lams, member_set)
                    || jv.is_some_and(|v| lamset_intersects(&v.lams, member_set));
                if touches {
                    if !accept_unboxed_carrier_class(*cls, allow_niche_obj, carriers)
                        || !lamset_subset_of(&pv.lams, member_set)
                        || jv.is_some_and(|v| !lamset_subset_of(&v.lams, member_set))
                    {
                        return false;
                    }
                    carriers
                        .join_params
                        .entry(unit.to_string())
                        .or_default()
                        .insert((*id, idx));
                }
                if c_intersects(&pv.ctors) || jv.is_some_and(|v| c_intersects(&v.ctors)) {
                    if *cls != Class::Obj
                        || container.is_some_and(|c| {
                            !ctor_subset_of(&pv.ctors, &c.sites)
                                || jv.is_some_and(|v| !ctor_subset_of(&v.ctors, &c.sites))
                        })
                    {
                        return false;
                    }
                }
            }
            check_mono_unbox_expr(body, unit, analyzer, member_set, allow_niche_obj, container, carriers)
                && check_mono_unbox_expr(rest, unit, analyzer, member_set, allow_niche_obj, container, carriers)
        }
        Core::Jump { args, .. } => args
            .iter()
            .all(|a| check_mono_unbox_expr(a, unit, analyzer, member_set, allow_niche_obj, container, carriers)),
        Core::If(c, t, fe) => {
            if expr_intersects_web(c, unit, analyzer, member_set) || expr_ctor_intersects(c) {
                return false;
            }
            check_mono_unbox_expr(c, unit, analyzer, member_set, allow_niche_obj, container, carriers)
                && check_mono_unbox_expr(&t.body, unit, analyzer, member_set, allow_niche_obj, container, carriers)
                && check_mono_unbox_expr(&fe.body, unit, analyzer, member_set, allow_niche_obj, container, carriers)
        }
        Core::Case { scrut, alts } => {
            if !check_mono_unbox_expr(scrut, unit, analyzer, member_set, allow_niche_obj, container, carriers) {
                return false;
            }
            let sv = analyzer.eval_readonly(unit, scrut);
            if lamset_intersects(&sv.lams, member_set) {
                return false;
            }
            let scrut_ctr = c_intersects(&sv.ctors);
            let scrut_fk = if scrut_ctr {
                let Some(c) = container else {
                    return false;
                };
                if !ctor_subset_of(&sv.ctors, &c.sites) {
                    return false;
                }
                let Some(fk) = absval_ctor_family(&sv.ctors, c) else {
                    return false;
                };
                Some((c, fk))
            } else {
                None
            };
            for (alt_idx, alt) in alts.iter().enumerate() {
                match &alt.pat {
                    CPat::Con { tag, fields, classes } => {
                        if let Some((c, ref fk)) = scrut_fk {
                            let tag_slots = c.slots.get(&(fk.0.to_string(), fk.1.clone(), *tag));
                            for (slot_idx, fid) in fields.iter().enumerate() {
                                let fv = analyzer.get_local(unit, *fid);
                                if tag_slots.is_some_and(|s| s.contains(&slot_idx)) {
                                    if classes.get(slot_idx).copied() != Some(Class::Obj)
                                        || !lamset_subset_of(&fv.lams, member_set)
                                    {
                                        return false;
                                    }
                                    carriers
                                        .case_con_slots
                                        .entry(ptr)
                                        .or_default()
                                        .push((alt_idx, slot_idx));
                                } else if lamset_intersects(&fv.lams, member_set) {
                                    return false;
                                }
                            }
                        } else {
                            for fid in fields {
                                let fv = analyzer.get_local(unit, *fid);
                                if lamset_intersects(&fv.lams, member_set) || c_intersects(&fv.ctors) {
                                    return false;
                                }
                            }
                        }
                    }
                    CPat::Var(l, cls) => {
                        let lv = analyzer.get_local(unit, *l);
                        if lamset_intersects(&lv.lams, member_set) {
                            if !accept_unboxed_carrier_class(*cls, allow_niche_obj, carriers)
                                || !lamset_subset_of(&lv.lams, member_set)
                            {
                                return false;
                            }
                            carriers
                                .pat_vars
                                .entry(unit.to_string())
                                .or_default()
                                .insert(*l);
                        }
                        if c_intersects(&lv.ctors)
                            && (*cls != Class::Obj
                                || container.is_some_and(|c| !ctor_subset_of(&lv.ctors, &c.sites)))
                        {
                            return false;
                        }
                    }
                    CPat::Wild => {}
                }
                if !check_mono_unbox_expr(&alt.body, unit, analyzer, member_set, allow_niche_obj, container, carriers) {
                    return false;
                }
            }
            true
        }
        Core::Lam { env, .. } => {
            for a in env {
                if expr_intersects_web(a, unit, analyzer, member_set)
                    || expr_ctor_intersects(a)
                    || !check_mono_unbox_expr(a, unit, analyzer, member_set, allow_niche_obj, container, carriers)
                {
                    return false;
                }
            }
            true
        }
        Core::InstDict(_, args, _) => {
            !args
                .iter()
                .any(|a| expr_intersects_web(a, unit, analyzer, member_set) || expr_ctor_intersects(a))
                && args
                    .iter()
                    .all(|a| check_mono_unbox_expr(a, unit, analyzer, member_set, allow_niche_obj, container, carriers))
        }
        Core::Reuse { args, .. } => {
            for a in args {
                if !check_mono_unbox_expr(a, unit, analyzer, member_set, allow_niche_obj, container, carriers) {
                    return false;
                }
            }
            if let Some(c) = container {
                if let Some(&sid) = analyzer.site_by_ptr.get(&ptr) {
                    if c.sites.contains(&sid) {
                        let fk = c.site_families[&sid].clone();
                        let tag = analyzer.sites[sid.0].tag;
                        let tag_slots = c.slots.get(&(fk.0.to_string(), fk.1.clone(), tag));
                        for (j, a) in args.iter().enumerate() {
                            let av = analyzer.eval_readonly(unit, a);
                            if tag_slots.is_some_and(|s| s.contains(&j)) {
                                if !lamset_subset_of(&av.lams, member_set) {
                                    return false;
                                }
                            } else if lamset_intersects(&av.lams, member_set) {
                                return false;
                            }
                        }
                        if let Some(new_cname) = c.new_ctors.get(&(fk.0, fk.1, tag)) {
                            carriers.ctor_site_rewrites.insert(ptr, new_cname.clone());
                            return true;
                        }
                        return false;
                    }
                }
            }
            !args
                .iter()
                .any(|a| expr_intersects_web(a, unit, analyzer, member_set))
        }
        Core::Ctor(_, _classes) | Core::Global(_, _classes) => {
            if let Some(c) = container {
                if let Some(&sid) = analyzer.site_by_ptr.get(&ptr) {
                    if c.sites.contains(&sid) {
                        let fk = c.site_families[&sid].clone();
                        let tag = analyzer.sites[sid.0].tag;
                        if let Some(new_cname) = c.new_ctors.get(&(fk.0, fk.1, tag)) {
                            carriers.ctor_site_rewrites.insert(ptr, new_cname.clone());
                            return true;
                        }
                        return false;
                    }
                }
            }
            true
        }
        Core::App(head, args) => {
            for a in args {
                if !check_mono_unbox_expr(a, unit, analyzer, member_set, allow_niche_obj, container, carriers) {
                    return false;
                }
            }
            if let Some(c) = container {
                if let Some(&sid) = analyzer.site_by_ptr.get(&ptr) {
                    if c.sites.contains(&sid) {
                        if !matches!(&**head, Core::Ctor(..) | Core::Global(..)) {
                            return false;
                        }
                        let fk = c.site_families[&sid].clone();
                        let tag = analyzer.sites[sid.0].tag;
                        let tag_slots = c.slots.get(&(fk.0.to_string(), fk.1.clone(), tag));
                        for (j, a) in args.iter().enumerate() {
                            let av = analyzer.eval_readonly(unit, a);
                            if tag_slots.is_some_and(|s| s.contains(&j)) {
                                if !lamset_subset_of(&av.lams, member_set) {
                                    return false;
                                }
                            } else if lamset_intersects(&av.lams, member_set) {
                                return false;
                            }
                        }
                        if let Some(new_cname) = c.new_ctors.get(&(fk.0, fk.1, tag)) {
                            carriers.ctor_site_rewrites.insert(ptr, new_cname.clone());
                            return true;
                        }
                        return false;
                    }
                }
            }
            let any_arg_touches = args
                .iter()
                .any(|a| expr_intersects_web(a, unit, analyzer, member_set));
            let any_arg_ctr = args.iter().any(expr_ctor_intersects);
            match &**head {
                Core::Ctor(_, classes) => !any_arg_touches && (!any_arg_ctr || classes.is_empty()),
                Core::Global(gid, classes) => {
                    if analyzer.ctors.contains_key(gid.as_str()) {
                        return !any_arg_touches && (!any_arg_ctr || classes.is_empty());
                    }
                    if any_arg_touches || any_arg_ctr {
                        if !classes.is_empty() {
                            return false;
                        }
                        let Some(info) = analyzer.fns.get(gid.as_str()) else {
                            return false;
                        };
                        if !info.definable || args.len() != info.arity {
                            return false;
                        }
                    }
                    true
                }
                Core::Prim(op) => {
                    if !any_arg_ctr && allow_niche_obj {
                        if let Some((sentinel, clo_arg)) = match_wordcmp_sentinel(*op, args) {
                            let cv = analyzer.eval_readonly(unit, clo_arg);
                            if lamset_intersects(&cv.lams, member_set) {
                                if !lamset_subset_of(&cv.lams, member_set) {
                                    return false;
                                }
                                carriers.saw_niche_obj = true;
                                carriers.max_sentinel =
                                    Some(carriers.max_sentinel.map_or(sentinel, |m| m.max(sentinel)));
                                return true;
                            }
                        }
                    }
                    !any_arg_touches && !any_arg_ctr
                }
                _ => {
                    if any_arg_touches
                        || any_arg_ctr
                        || expr_intersects_web(head, unit, analyzer, member_set)
                        || expr_ctor_intersects(head)
                    {
                        return false;
                    }
                    check_mono_unbox_expr(head, unit, analyzer, member_set, allow_niche_obj, container, carriers)
                }
            }
        }
        Core::ClosureIs { closure, .. } | Core::ClosureEnv { closure, .. } => {
            check_mono_unbox_expr(closure, unit, analyzer, member_set, allow_niche_obj, container, carriers)
        }
        Core::Proj(d, field) => {
            if !check_mono_unbox_expr(d, unit, analyzer, member_set, allow_niche_obj, container, carriers) {
                return false;
            }
            if expr_intersects_web(d, unit, analyzer, member_set) {
                return false;
            }
            let dv = analyzer.eval_readonly(unit, d);
            if c_intersects(&dv.ctors) {
                let Some(c) = container else {
                    return false;
                };
                if field.mutable || field.access.is_some() || !ctor_subset_of(&dv.ctors, &c.sites) {
                    return false;
                }
                let Some(fk) = absval_ctor_family(&dv.ctors, c) else {
                    return false;
                };
                let CtorSet::Finite(sids) = &dv.ctors else {
                    return false;
                };
                let mut any_unboxed = false;
                let mut any_non_unboxed = false;
                for sid in sids {
                    let tag = analyzer.sites[sid.0].tag;
                    let is_u = c
                        .slots
                        .get(&(fk.0.to_string(), fk.1.clone(), tag))
                        .is_some_and(|s| s.contains(&field.slot));
                    if is_u {
                        any_unboxed = true;
                    } else {
                        any_non_unboxed = true;
                    }
                }
                if any_unboxed && any_non_unboxed {
                    return false;
                }
                if any_unboxed {
                    if field.class != Class::Obj {
                        return false;
                    }
                    carriers.proj_ptrs.insert(ptr);
                }
            }
            true
        }
        Core::DictProj(d, ..)
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => {
            !expr_intersects_web(d, unit, analyzer, member_set)
                && !expr_ctor_intersects(d)
                && check_mono_unbox_expr(d, unit, analyzer, member_set, allow_niche_obj, container, carriers)
        }
        Core::Release(rel) => {
            let body = &rel.body;
            check_mono_unbox_expr(body, unit, analyzer, member_set, allow_niche_obj, container, carriers)
        }
        _ => true,
    }
}

fn check_mono_unboxable(
    program: &Program,
    analyzer: &Analyzer,
    members: &[TargetKey],
    closure_targets: &HashSet<&str>,
    main_id: Option<&str>,
    allow_niche_obj: bool,
    already_claimed: &HashSet<CtorSiteId>,
    flattened_ctors: &HashSet<String>,
    existing_datas: &mut HashSet<String>,
    next_unbox_idx: &mut usize,
) -> Option<MonoUnboxCarriers> {
    let member_set: HashSet<TargetKey> = members.iter().cloned().collect();
    let ctor_fns: HashMap<&str, &FnDef> = program
        .fns
        .iter()
        .filter(|f| f.ctor.is_some())
        .map(|f| (f.id.as_str(), f))
        .collect();

    // Seed container sites whose fields hold closures in this web.
    let mut unboxed_sites: HashSet<CtorSiteId> = HashSet::new();
    let mut unboxed_slots: HashMap<(String, String, usize), BTreeSet<usize>> = HashMap::new();
    let mut site_families: HashMap<CtorSiteId, (String, String)> = HashMap::new();

    for (sid_idx, site) in analyzer.sites.iter().enumerate() {
        let sid = CtorSiteId(sid_idx);
        for (slot_idx, fv) in site.fields.iter().enumerate() {
            if lamset_intersects(&fv.lams, &member_set) {
                if analyzer.escaped_sites.contains(&sid)
                    || already_claimed.contains(&sid)
                    || flattened_ctors.contains(&site.ctor_name)
                    || !lamset_subset_of(&fv.lams, &member_set)
                {
                    return None;
                }
                let Some(dname) = site.data_name.as_ref() else {
                    return None;
                };
                if dname.starts_with("#Defunc$")
                    || program.plans.contains_key(&site.ctor_name)
                    || program.plans.contains_key(crate::repr::base_unit(&site.ctor_name).as_ref())
                    || program.poly_niche.contains_key(dname)
                    || program.poly_niche_ctors.contains_key(&site.ctor_name)
                {
                    return None;
                }
                let Some(cf) = ctor_fns.get(site.ctor_name.as_str()) else {
                    return None;
                };
                if cf.repr.tparams > 0 || cf.repr.fields.get(slot_idx).copied() != Some(Class::Obj) {
                    return None;
                }
                let fk = (dname.clone(), ctor_suffix(&site.ctor_name).to_string());
                site_families.insert(sid, fk.clone());
                unboxed_sites.insert(sid);
                unboxed_slots
                    .entry((fk.0, fk.1, site.tag))
                    .or_default()
                    .insert(slot_idx);
            }
        }
    }

    let container_plan = if unboxed_sites.is_empty() {
        None
    } else {
        // Compute transitive closure over every CtorSet in the program so sibling
        // constructors (e.g. Nil alongside Cons) join safely while mixing with
        // differently-typed sites (e.g. List String) fails and aborts cleanly.
        let mut all_csets: Vec<&CtorSet> = Vec::new();
        for lmap in analyzer.locals.values() {
            for lv in lmap.values() {
                all_csets.push(&lv.ctors);
            }
        }
        for jmap in analyzer.join_params.values() {
            for jv in jmap.values() {
                all_csets.push(&jv.ctors);
            }
        }
        for rv in analyzer.returns.values() {
            all_csets.push(&rv.ctors);
        }
        for site in &analyzer.sites {
            for fv in &site.fields {
                all_csets.push(&fv.ctors);
            }
        }

        loop {
            let mut changed = false;
            for cs in &all_csets {
                let CtorSet::Finite(sids) = cs else {
                    continue;
                };
                let mut seed_fk: Option<(String, String)> = None;
                for sid in sids {
                    if unboxed_sites.contains(sid) {
                        seed_fk = site_families.get(sid).cloned();
                        break;
                    }
                }
                let Some(fk) = seed_fk else {
                    continue;
                };
                for &other_sid in sids {
                    if analyzer.escaped_sites.contains(&other_sid)
                        || already_claimed.contains(&other_sid)
                    {
                        return None;
                    }
                    let site = &analyzer.sites[other_sid.0];
                    if flattened_ctors.contains(&site.ctor_name) {
                        return None;
                    }
                    let Some(dname) = site.data_name.as_ref() else {
                        return None;
                    };
                    let other_fk = (dname.clone(), fk.1.clone());
                    let suffix_ok = if site.fields.is_empty() {
                        ctor_suffix(&site.ctor_name) == fk.1.as_str()
                            || ctor_suffix(&site.ctor_name).is_empty()
                    } else {
                        ctor_suffix(&site.ctor_name) == fk.1.as_str()
                    };
                    if dname != &fk.0 || !suffix_ok {
                        return None;
                    }
                    let Some(cf) = ctor_fns.get(site.ctor_name.as_str()) else {
                        return None;
                    };
                    if cf.repr.tparams > 0 && !site.fields.is_empty() {
                        return None;
                    }
                    if let Some(slots) = unboxed_slots.get(&(fk.0.to_string(), fk.1.clone(), site.tag)) {
                        for &slot_idx in slots {
                            let Some(fv) = site.fields.get(slot_idx) else {
                                return None;
                            };
                            if !lamset_intersects(&fv.lams, &member_set)
                                || !lamset_subset_of(&fv.lams, &member_set)
                            {
                                return None;
                            }
                        }
                    }
                    if unboxed_sites.insert(other_sid) {
                        site_families.insert(other_sid, other_fk);
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }

        let mut families: BTreeSet<(String, String)> = site_families.values().cloned().collect();
        let families: Vec<(String, String)> = std::mem::take(&mut families).into_iter().collect();
        let mut new_datas: HashMap<(String, String), String> = HashMap::new();
        let mut new_ctors: HashMap<(String, String, usize), String> = HashMap::new();
        let mut temp_existing = existing_datas.clone();
        let mut temp_idx = *next_unbox_idx;
        for fk in families {
            let new_dname = loop {
                let cand = format!("#Defunc$u{temp_idx}");
                temp_idx += 1;
                if !temp_existing.contains(&cand) {
                    temp_existing.insert(cand.clone());
                    break cand;
                }
            };
            new_datas.insert(fk.clone(), new_dname);
        }
        for ((dname, suffix), new_dname) in &new_datas {
            let mut found_any = false;
            for f in &program.fns {
                let Some((tag, _)) = f.ctor else { continue };
                if f.repr.data.as_deref() == Some(dname.as_str())
                    && ((f.repr.tparams == 0 && ctor_suffix(&f.id.symbol()) == suffix.as_str())
                        || (f.repr.fields.is_empty() && ctor_suffix(&f.id.symbol()).is_empty()))
                {
                    found_any = true;
                    let key = (dname.clone(), suffix.clone(), tag);
                    new_ctors
                        .entry(key)
                        .or_insert_with(|| format!("{new_dname}${tag}"));
                }
            }
            if !found_any {
                return None;
            }
        }
        Some(ContainerUnboxPlan {
            sites: unboxed_sites,
            slots: unboxed_slots,
            new_datas,
            new_ctors,
            site_families,
        })
    };

    let mut foreign_units: HashSet<&str> = HashSet::new();
    for (k, p) in &program.foreigns {
        foreign_units.insert(k.as_str());
        foreign_units.insert(p.unit.as_str());
    }
    let mut carriers = MonoUnboxCarriers::default();
    for f in &program.fns {
        if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body {
            continue;
        }
        let mut fn_touched = false;
        let mut fn_ctr_touched = false;
        for i in 0..f.params.len() {
            let av = analyzer.get_local(&f.id.symbol(), LocalId(i));
            if lamset_intersects(&av.lams, &member_set) {
                let pcls = f.repr.params.get(i).copied();
                if !lamset_subset_of(&av.lams, &member_set)
                    || !pcls.is_some_and(|c| accept_unboxed_carrier_class(c, allow_niche_obj, &mut carriers))
                {
                    return None;
                }
                carriers.fn_params.entry(f.id.to_string()).or_default().push(i);
                fn_touched = true;
            }
            if container_plan.as_ref().is_some_and(|c| ctor_intersects(&av.ctors, &c.sites)) {
                let c = container_plan.as_ref().unwrap();
                if !ctor_subset_of(&av.ctors, &c.sites) || f.repr.params.get(i).copied() != Some(Class::Obj) {
                    return None;
                }
                fn_ctr_touched = true;
            }
        }
        let rv = analyzer.get_return(&f.id.symbol());
        if lamset_intersects(&rv.lams, &member_set) {
            if !lamset_subset_of(&rv.lams, &member_set)
                || !f.repr.result.is_some_and(|c| accept_unboxed_carrier_class(c, allow_niche_obj, &mut carriers))
            {
                return None;
            }
            carriers.fn_results.insert(f.id.to_string());
            fn_touched = true;
        }
        if container_plan.as_ref().is_some_and(|c| ctor_intersects(&rv.ctors, &c.sites)) {
            let c = container_plan.as_ref().unwrap();
            if !ctor_subset_of(&rv.ctors, &c.sites) || f.repr.result != Some(Class::Obj) {
                return None;
            }
            fn_ctr_touched = true;
        }
        if fn_touched || fn_ctr_touched {
            if f.repr.tparams > 0
                || main_id == Some(f.id.as_str())
                || analyzer.top_units.contains(f.id.as_str())
                || foreign_units.contains(f.id.as_str())
                || closure_targets.contains(f.id.as_str())
            {
                return None;
            }
        }
        if !check_mono_unbox_expr(
            &f.body,
            &f.id.symbol(),
            analyzer,
            &member_set,
            allow_niche_obj,
            container_plan.as_ref(),
            &mut carriers,
        ) {
            return None;
        }
    }

    if let Some(c) = container_plan {
        for ((dname, suffix), new_dname) in &c.new_datas {
            existing_datas.insert(new_dname.clone());
            let mut cloned_tags: HashSet<usize> = HashSet::new();
            for f in &program.fns {
                let Some((tag, _)) = f.ctor else { continue };
                if f.repr.data.as_deref() == Some(dname.as_str())
                    && ((f.repr.tparams == 0 && ctor_suffix(&f.id.symbol()) == suffix.as_str())
                        || (f.repr.fields.is_empty() && ctor_suffix(&f.id.symbol()).is_empty()))
                {
                    if !cloned_tags.insert(tag) {
                        continue;
                    }
                    let mut cloned = f.clone();
                    cloned.id = GlobalId::from_interned((c.new_ctors[&(dname.clone(), suffix.clone(), tag)].clone()).into());
                    cloned.repr.data = Some(new_dname.clone());
                    cloned.repr.tparams = 0;
                    if cloned.repr.fields.is_empty() {
                        cloned.repr.params.clear();
                    }
                    if let Some(slots) = c.slots.get(&(dname.clone(), suffix.clone(), tag)) {
                        for &slot_idx in slots {
                            if let Some(cl) = cloned.repr.fields.get_mut(slot_idx) {
                                *cl = Class::Raw;
                            }
                            if let Some(cl) = cloned.repr.params.get_mut(slot_idx) {
                                *cl = Class::Raw;
                            }
                        }
                    }
                    carriers.cloned_ctor_fns.push(cloned);
                }
            }
        }
        *next_unbox_idx += c.new_datas.len();
        carriers.claimed_sites.extend(c.sites);
    }

    Some(carriers)
}

#[crate::grows_stack]
fn apply_container_unbox_in_place_expr(e: &mut Core, carriers: &MonoUnboxCarriers) {
    let ptr = e as *const Core as usize;
    match e {
        Core::App(head, args) => {
            if let Some(new_name) = carriers.ctor_site_rewrites.get(&ptr) {
                match &mut **head {
                    Core::Ctor(gid, classes) | Core::Global(gid, classes) => {
                        *gid = crate::core::GlobalId::from_interned((new_name.clone()).into());
                        classes.clear();
                    }
                    _ => {}
                }
            } else {
                apply_container_unbox_in_place_expr(head, carriers);
            }
            for a in args {
                apply_container_unbox_in_place_expr(a, carriers);
            }
        }
        Core::Ctor(gid, classes) | Core::Global(gid, classes) => {
            if let Some(new_name) = carriers.ctor_site_rewrites.get(&ptr) {
                *gid = crate::core::GlobalId::from_interned((new_name.clone()).into());
                classes.clear();
            }
        }
        Core::Reuse { ctor, args, .. } => {
            if let Some(new_name) = carriers.ctor_site_rewrites.get(&ptr) {
                *ctor = crate::core::GlobalId::from_interned((new_name.clone()).into());
            }
            for a in args {
                apply_container_unbox_in_place_expr(a, carriers);
            }
        }
        Core::Case { scrut, alts } => {
            if let Some(slots) = carriers.case_con_slots.get(&ptr) {
                for &(alt_idx, slot) in slots {
                    if let Some(alt) = alts.get_mut(alt_idx) {
                        if let CPat::Con { classes, .. } = &mut alt.pat {
                            if let Some(c) = classes.get_mut(slot) {
                                *c = Class::Raw;
                            }
                        }
                    }
                }
            }
            apply_container_unbox_in_place_expr(scrut, carriers);
            for a in alts {
                apply_container_unbox_in_place_expr(&mut a.body, carriers);
            }
        }
        Core::Proj(d, field) => {
            if carriers.proj_ptrs.contains(&ptr) {
                field.class = Class::Raw;
            }
            apply_container_unbox_in_place_expr(d, carriers);
        }
        Core::Let(_, _, v, b) => {
            apply_container_unbox_in_place_expr(v, carriers);
            apply_container_unbox_in_place_expr(b, carriers);
        }
        Core::Join { body, rest, .. } => {
            apply_container_unbox_in_place_expr(body, carriers);
            apply_container_unbox_in_place_expr(rest, carriers);
        }
        Core::If(c, t, fe) => {
            apply_container_unbox_in_place_expr(c, carriers);
            apply_container_unbox_in_place_expr(&mut t.body, carriers);
            apply_container_unbox_in_place_expr(&mut fe.body, carriers);
        }
        Core::Lam { env, .. } | Core::InstDict(_, env, _) => {
            for a in env {
                apply_container_unbox_in_place_expr(a, carriers);
            }
        }
        Core::Jump { args: env, .. } => {
            for a in env {
                apply_container_unbox_in_place_expr(a, carriers);
            }
        }
        Core::DictProj(d, ..)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => {
            apply_container_unbox_in_place_expr(d, carriers);
        }
        Core::Release(rel) => {
            let d = &mut rel.body;
            apply_container_unbox_in_place_expr(d, carriers);
        }
        Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => {
            for h in holes {
                apply_container_unbox_in_place_expr(h, carriers);
            }
        }
        _ => {}
    }
}

#[crate::grows_stack]
fn apply_mono_unbox_to_expr(
    e: &mut Core,
    lets: Option<&HashSet<LocalId>>,
    joins: Option<&HashSet<(JoinId, usize)>>,
    pat_vars: Option<&HashSet<LocalId>>,
) {
    match e {
        Core::Let(lhs, cls, v, b) => {
            if lets.is_some_and(|s| s.contains(lhs)) {
                *cls = Class::Raw;
            }
            apply_mono_unbox_to_expr(v, lets, joins, pat_vars);
            apply_mono_unbox_to_expr(b, lets, joins, pat_vars);
        }
        Core::Join {
            id,
            params,
            body,
            rest,
        } => {
            for (idx, (_, cls)) in params.iter_mut().enumerate() {
                if joins.is_some_and(|s| s.contains(&(*id, idx))) {
                    *cls = Class::Raw;
                }
            }
            apply_mono_unbox_to_expr(body, lets, joins, pat_vars);
            apply_mono_unbox_to_expr(rest, lets, joins, pat_vars);
        }
        Core::Case { scrut, alts } => {
            apply_mono_unbox_to_expr(scrut, lets, joins, pat_vars);
            for alt in alts {
                if let CPat::Var(l, cls) = &mut alt.pat {
                    if pat_vars.is_some_and(|s| s.contains(l)) {
                        *cls = Class::Raw;
                    }
                }
                apply_mono_unbox_to_expr(&mut alt.body, lets, joins, pat_vars);
            }
        }
        Core::If(c, t, fe) => {
            apply_mono_unbox_to_expr(c, lets, joins, pat_vars);
            apply_mono_unbox_to_expr(&mut t.body, lets, joins, pat_vars);
            apply_mono_unbox_to_expr(&mut fe.body, lets, joins, pat_vars);
        }
        Core::App(h, args) => {
            apply_mono_unbox_to_expr(h, lets, joins, pat_vars);
            for a in args {
                apply_mono_unbox_to_expr(a, lets, joins, pat_vars);
            }
        }
        Core::Lam { env, .. }
        | Core::InstDict(_, env, _)
        | Core::Reuse { args: env, .. } => {
            for a in env {
                apply_mono_unbox_to_expr(a, lets, joins, pat_vars);
            }
        }
        Core::Jump { args: env, .. } => {
            for a in env {
                apply_mono_unbox_to_expr(a, lets, joins, pat_vars);
            }
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => {
            apply_mono_unbox_to_expr(d, lets, joins, pat_vars);
        }
        Core::Release(rel) => {
            let d = &mut rel.body;
            apply_mono_unbox_to_expr(d, lets, joins, pat_vars);
        }
        Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => {
            for h in holes {
                apply_mono_unbox_to_expr(h, lets, joins, pat_vars);
            }
        }
        _ => {}
    }
}

#[derive(Clone, Debug)]
enum EnvSlotStat {
    Const(Core),
    NonConst { discardable: bool },
}

fn collect_ctor_catalog(
    program: &Program,
) -> (HashSet<String>, HashMap<String, SingleCtorInfo>) {
    let mut nullary_ctors = HashSet::new();
    let mut by_data: HashMap<String, Vec<(String, usize, Vec<Class>)>> = HashMap::new();
    for f in &program.fns {
        let Some((tag, arity)) = f.ctor else { continue };
        if arity == 0 {
            nullary_ctors.insert(f.id.to_string());
        }
        if let Some(dname) = &f.repr.data {
            by_data
                .entry(dname.clone())
                .or_default()
                .push((f.id.to_string(), tag, f.repr.fields.clone()));
        }
    }
    let mut single_ctors = HashMap::new();
    for (dname, ctors) in by_data {
        if dname.starts_with("#Defunc$") || ctors.len() != 1 {
            continue;
        }
        let (cname, tag, classes) = &ctors[0];
        if (1..=3).contains(&classes.len())
            && classes.iter().all(|&c| is_single_word_concrete(c))
        {
            single_ctors.insert(
                cname.clone(),
                SingleCtorInfo {
                    tag: *tag,
                    classes: classes.clone(),
                },
            );
        }
    }
    (nullary_ctors, single_ctors)
}

fn is_immortal_const_arg(e: &Core, nullary_ctors: &HashSet<String>) -> bool {
    match e {
        Core::Int(_) | Core::Bool(_) | Core::Unit | Core::ConstString { .. } => true,
        Core::Ctor(id, classes) => classes.is_empty() && nullary_ctors.contains(id.as_str()),
        Core::Lam { env, classes, .. } => env.is_empty() && classes.is_empty(),
        _ => false,
    }
}

fn same_const_arg(a: &Core, b: &Core) -> bool {
    match (a, b) {
        (Core::Int(x), Core::Int(y)) => x == y,
        (Core::Bool(x), Core::Bool(y)) => x == y,
        (Core::Unit, Core::Unit) => true,
        (
            Core::ConstString { ctor: c1, bytes: b1 },
            Core::ConstString { ctor: c2, bytes: b2 },
        ) => c1 == c2 && b1 == b2,
        (Core::Ctor(c1, cl1), Core::Ctor(c2, cl2)) => c1 == c2 && cl1 == cl2,
        (
            Core::Lam { fn_id: f1, env: e1, classes: c1 },
            Core::Lam { fn_id: f2, env: e2, classes: c2 },
        ) => f1 == f2 && e1.is_empty() && e2.is_empty() && c1 == c2,
        _ => false,
    }
}

fn classify_env_arg(e: &Core, nullary_ctors: &HashSet<String>) -> EnvSlotStat {
    if is_immortal_const_arg(e, nullary_ctors) {
        EnvSlotStat::Const(e.clone())
    } else {
        EnvSlotStat::NonConst {
            discardable: is_trivial_arg(e),
        }
    }
}

fn pat_binds_local(pat: &CPat, target: LocalId) -> bool {
    match pat {
        CPat::Wild => false,
        CPat::Var(l, _) => *l == target,
        CPat::Con { fields, .. } => fields.iter().any(|l| *l == target),
    }
}

#[crate::grows_stack]
fn local_id_used(target: LocalId, e: &Core) -> bool {
    match e {
        Core::Var(v) => *v == target,
        Core::Let(lhs, _, v, b) => {
            local_id_used(target, v) || (*lhs != target && local_id_used(target, b))
        }
        Core::Join {
            params, body, rest, ..
        } => {
            local_id_used(target, rest)
                || (!params.iter().any(|(id, _)| *id == target) && local_id_used(target, body))
        }
        Core::Case { scrut, alts } => {
            local_id_used(target, scrut)
                || alts
                    .iter()
                    .any(|a| !pat_binds_local(&a.pat, target) && local_id_used(target, &a.body))
        }
        Core::RefSet(v, d, _)
        | Core::BoxInit(v, d, _)
        | Core::LazyInit(v, d)
        | Core::Dup(v, _, d)
        | Core::Drop(v, _, d) => *v == target || local_id_used(target, d),
        Core::Release(rel) => {
            let crate::core::CoreRelease { block, moved, rest, body, .. } = rel.as_ref();
            *block == target
                || (!moved.iter().chain(rest).any(|(id, _)| *id == target)
                    && local_id_used(target, body))
        }
        Core::Lam { env, .. }
        | Core::InstDict(_, env, _)
        | Core::Reuse { args: env, .. } => env.iter().any(|a| local_id_used(target, a)),
        Core::Jump { args: env, .. } => env.iter().any(|a| local_id_used(target, a)),
        Core::App(h, args) => {
            local_id_used(target, h) || args.iter().any(|a| local_id_used(target, a))
        }
        Core::If(c, t, f) => {
            local_id_used(target, c)
                || local_id_used(target, &t.body)
                || local_id_used(target, &f.body)
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _) => local_id_used(target, d),
        Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => {
            holes.iter().any(|h| local_id_used(target, h))
        }
        _ => false,
    }
}

fn is_flat_copyable(e: &Core, nullary_ctors: &HashSet<String>) -> bool {
    match e {
        Core::Var(_) | Core::Int(_) | Core::Bool(_) | Core::Unit | Core::ConstString { .. } => true,
        Core::Ctor(id, cls) => cls.is_empty() && nullary_ctors.contains(id.as_str()),
        _ => false,
    }
}

fn known_ctors_without_shadow(
    known: &HashMap<LocalId, (String, Vec<Core>)>,
    binders: &[LocalId],
) -> HashMap<LocalId, (String, Vec<Core>)> {
    if binders.is_empty() || known.is_empty() {
        return known.clone();
    }
    known
        .iter()
        .filter(|(k, (_, args))| {
            !binders.contains(k)
                && !args.iter().any(|a| matches!(a, Core::Var(v) if binders.contains(v)))
        })
        .map(|(k, v)| (*k, v.clone()))
        .collect()
}

fn resolve_flat_ctor_arg(
    e: &Core,
    nullary_ctors: &HashSet<String>,
    single_ctors: &HashMap<String, SingleCtorInfo>,
    known_ctors: &HashMap<LocalId, (String, Vec<Core>)>,
) -> Option<(String, Vec<Core>)> {
    match e {
        Core::Var(v) => known_ctors.get(v).cloned(),
        Core::App(h, args) => {
            if let Core::Ctor(cid, cls) = &**h {
                if cls.is_empty()
                    && single_ctors.contains_key(cid.as_str())
                    && args.iter().all(|a| is_flat_copyable(a, nullary_ctors))
                {
                    return Some((cid.to_string(), args.clone()));
                }
            }
            None
        }
        _ => None,
    }
}

struct WebScanCtx<'a> {
    analyzer: &'a Analyzer,
    main_id: Option<&'a str>,
    nullary_ctors: &'a HashSet<String>,
    single_ctors: &'a HashMap<String, SingleCtorInfo>,
    pre_devirt_allow_closed: bool,
}

struct WebDisjointSet {
    parent: Vec<usize>,
    tainted: Vec<bool>,
    has_consume: Vec<bool>,
    has_create: Vec<bool>,
    keys: Vec<TargetKey>,
    index: HashMap<TargetKey, usize>,
    env_stats: HashMap<TargetKey, Vec<EnvSlotStat>>,
    env_same_as: HashMap<TargetKey, Vec<Option<usize>>>,
    env_flat_ctor: HashMap<TargetKey, Vec<Option<String>>>,
    tainted_sites: HashSet<CtorSiteId>,
}

impl WebDisjointSet {
    #[crate::grows_stack]
    fn new() -> Self {
        Self {
            parent: Vec::new(),
            tainted: Vec::new(),
            has_consume: Vec::new(),
            has_create: Vec::new(),
            keys: Vec::new(),
            index: HashMap::new(),
            env_stats: HashMap::new(),
            env_same_as: HashMap::new(),
            env_flat_ctor: HashMap::new(),
            tainted_sites: HashSet::new(),
        }
    }

    fn record_env(
        &mut self,
        key: &TargetKey,
        args: &[Core],
        param_classes: Option<&[Class]>,
        ctx: &WebScanCtx,
        known_ctors: &HashMap<LocalId, (String, Vec<Core>)>,
    ) {
        let entry = self.env_stats.entry(key.clone()).or_insert_with(|| {
            args.iter()
                .map(|a| classify_env_arg(a, ctx.nullary_ctors))
                .collect()
        });
        if entry.len() == args.len() {
            for (slot, arg) in entry.iter_mut().zip(args.iter()) {
                let next = classify_env_arg(arg, ctx.nullary_ctors);
                *slot = match (&*slot, &next) {
                    (EnvSlotStat::Const(a), EnvSlotStat::Const(b)) if same_const_arg(a, b) => {
                        EnvSlotStat::Const(a.clone())
                    }
                    (EnvSlotStat::Const(_), EnvSlotStat::Const(_)) => {
                        EnvSlotStat::NonConst { discardable: true }
                    }
                    (EnvSlotStat::Const(_), EnvSlotStat::NonConst { discardable })
                    | (EnvSlotStat::NonConst { discardable }, EnvSlotStat::Const(_)) => {
                        EnvSlotStat::NonConst {
                            discardable: *discardable,
                        }
                    }
                    (
                        EnvSlotStat::NonConst { discardable: d1 },
                        EnvSlotStat::NonConst { discardable: d2 },
                    ) => EnvSlotStat::NonConst {
                        discardable: *d1 && *d2,
                    },
                };
            }
        }

        let same_here: Vec<Option<usize>> = args
            .iter()
            .enumerate()
            .map(|(j, aj)| {
                let Core::Var(vj) = aj else { return None };
                (0..j).find(|&i| {
                    matches!(&args[i], Core::Var(vi) if vi == vj)
                        && param_classes.is_some_and(|ps| ps.get(i) == ps.get(j) && ps.get(i).is_some())
                })
            })
            .collect();
        let same_entry = self
            .env_same_as
            .entry(key.clone())
            .or_insert_with(|| same_here.clone());
        if same_entry.len() == same_here.len() {
            for (cur, h) in same_entry.iter_mut().zip(same_here.into_iter()) {
                if *cur != h {
                    *cur = None;
                }
            }
        }

        let flat_here: Vec<Option<String>> = args
            .iter()
            .map(|a| {
                resolve_flat_ctor_arg(a, ctx.nullary_ctors, ctx.single_ctors, known_ctors)
                    .map(|(c, _)| c)
            })
            .collect();
        let flat_entry = self
            .env_flat_ctor
            .entry(key.clone())
            .or_insert_with(|| flat_here.clone());
        if flat_entry.len() == flat_here.len() {
            for (cur, h) in flat_entry.iter_mut().zip(flat_here.into_iter()) {
                match (&*cur, h) {
                    (Some(a), Some(b)) if *a == b => {}
                    _ => *cur = None,
                }
            }
        }
    }

    fn intern(&mut self, key: TargetKey) -> usize {
        if let Some(&id) = self.index.get(&key) {
            return id;
        }
        let id = self.keys.len();
        self.parent.push(id);
        self.tainted.push(false);
        self.has_consume.push(false);
        self.has_create.push(false);
        self.keys.push(key.clone());
        self.index.insert(key, id);
        id
    }

    fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }

    fn union(&mut self, a: usize, b: usize) {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra == rb {
            return;
        }
        self.parent[rb] = ra;
        self.tainted[ra] |= self.tainted[rb];
        self.has_consume[ra] |= self.has_consume[rb];
        self.has_create[ra] |= self.has_create[rb];
    }

    fn union_lamset(&mut self, set: &BTreeSet<ClosureTarget>, taint: bool) {
        let mut first: Option<usize> = None;
        for t in set {
            let id = self.intern((t.fn_id.clone(), t.env_len));
            if !t.classes.is_empty() || taint {
                let r = self.find(id);
                self.tainted[r] = true;
            }
            if let Some(f) = first {
                self.union(f, id);
            } else {
                first = Some(id);
            }
        }
    }

    fn taint_lamset(&mut self, lams: &LamSet) {
        match lams {
            LamSet::Unknown => {}
            LamSet::Finite(set) => self.union_lamset(set, true),
            LamSet::OpenWith(set) => self.union_lamset(set, true),
        }
    }

    fn taint_ctors(&mut self, analyzer: &Analyzer, ctors: &CtorSet) {
        let CtorSet::Finite(sids) = ctors else {
            return;
        };
        let mut stack: Vec<CtorSiteId> = sids.iter().copied().collect();
        while let Some(sid) = stack.pop() {
            if !self.tainted_sites.insert(sid) {
                continue;
            }
            for f in &analyzer.sites[sid.0].fields {
                self.taint_lamset(&f.lams);
                if let CtorSet::Finite(sub) = &f.ctors {
                    for &ss in sub {
                        if !self.tainted_sites.contains(&ss) {
                            stack.push(ss);
                        }
                    }
                }
            }
        }
    }

    fn taint_absval(&mut self, analyzer: &Analyzer, v: &AbsVal) {
        self.taint_lamset(&v.lams);
        self.taint_ctors(analyzer, &v.ctors);
    }

    fn taint_on_widen(&mut self, analyzer: &Analyzer, src: &AbsVal, dst: &AbsVal) {
        if matches!(dst.lams, LamSet::Unknown | LamSet::OpenWith(_)) {
            self.taint_lamset(&src.lams);
        }
        if matches!(dst.ctors, CtorSet::Unknown) {
            self.taint_ctors(analyzer, &src.ctors);
        }
    }

    fn absorb_absval(&mut self, v: &AbsVal) {
        let has_other = !matches!(&v.ctors, CtorSet::Finite(s) if s.is_empty())
            || !matches!(&v.dicts, DictSet::Finite(s) if s.is_empty());
        match &v.lams {
            LamSet::Unknown => {}
            LamSet::Finite(set) if !set.is_empty() => self.union_lamset(set, has_other),
            LamSet::Finite(_) => {}
            LamSet::OpenWith(set) => self.union_lamset(set, true),
        }
    }
}

#[crate::grows_stack]
fn has_closure_ops(e: &Core) -> bool {
    match e {
        Core::ClosureIs { .. } | Core::ClosureEnv { .. } | Core::Lam { .. } => true,
        Core::App(h, args) => has_closure_ops(h) || args.iter().any(has_closure_ops),
        Core::InstDict(_, env, _) | Core::Reuse { args: env, .. } => env.iter().any(has_closure_ops),
        Core::Let(_, _, v, b) => has_closure_ops(v) || has_closure_ops(b),
        Core::Join { body, rest, .. } => has_closure_ops(body) || has_closure_ops(rest),
        Core::Jump { args, .. } => args.iter().any(has_closure_ops),
        Core::If(c, t, f) => has_closure_ops(c) || has_closure_ops(&t.body) || has_closure_ops(&f.body),
        Core::Case { scrut, alts } => has_closure_ops(scrut) || alts.iter().any(|a| has_closure_ops(&a.body)),
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => has_closure_ops(d),
        Core::Release(rel) => { let d = &rel.body; has_closure_ops(d) },
        Core::Global(..) => true,
        _ => false,
    }
}

fn match_exhaustive_cascade<'a>(
    mut e: &'a Core,
    unit: &str,
    analyzer: &Analyzer,
) -> Option<(LocalId, Vec<(TargetKey, &'a Core)>)> {
    let Core::If(cond, _, _) = e else {
        return None;
    };
    let Core::ClosureIs { closure, .. } = &**cond else {
        return None;
    };
    let Core::Var(clo_var) = &**closure else {
        return None;
    };
    let mut branches: Vec<(TargetKey, &'a Core)> = Vec::new();
    let mut seen: HashSet<TargetKey> = HashSet::new();
    let scrut_lams = analyzer.eval_readonly(unit, &Core::Var(*clo_var)).lams;
    let mut all_distinct_fns = true;
    loop {
        match e {
            Core::If(c, t, f) => {
                let Core::ClosureIs { closure: cl, fn_id, env_len, check_env_len } = &**c else {
                    break;
                };
                let Core::Var(v) = &**cl else {
                    return None;
                };
                if *v != *clo_var {
                    return None;
                }
                if !check_env_len {
                    all_distinct_fns = false;
                }
                let key = (fn_id.to_string(), *env_len);
                if seen.insert(key.clone()) {
                    branches.push((key, &*t.body));
                }
                e = &*f.body;
            }
            _ => break,
        }
    }
    if branches.is_empty() {
        return None;
    }
    // Check else leaf is direct (no un-devirtualized App(Var(clo_var), ..) fallback).
    if let Core::App(h, _) = e {
        if matches!(&**h, Core::Var(v) if *v == *clo_var) {
            return None;
        }
    }
    // Recover last target key from scrutinee's remaining lambda set or direct App head.
    let last_key = match &scrut_lams {
        LamSet::Finite(set) => {
            let rem: Vec<TargetKey> = set
                .iter()
                .map(|t| (t.fn_id.clone(), t.env_len))
                .filter(|k| !seen.contains(k))
                .collect();
            if rem.len() == 1 {
                rem.into_iter().next().unwrap()
            } else if let Core::App(h, args) = e {
                if let Core::Global(gid, _) = &**h {
                    let info = analyzer.fns.get(gid.as_str())?;
                    let tail_n = args
                        .iter()
                        .skip_while(|a| matches!(a, Core::ClosureEnv { closure, .. } if matches!(&**closure, Core::Var(v) if *v == *clo_var)))
                        .count();
                    let elen = info.arity.checked_sub(tail_n)?;
                    (gid.to_string(), elen)
                } else {
                    return None;
                }
            } else {
                return None;
            }
        }
        _ => return None,
    };
    let _ = all_distinct_fns;
    // A leaf for a target an earlier test took is never reached.
    if !seen.contains(&last_key) {
        branches.push((last_key, e));
    }
    Some((*clo_var, branches))
}

#[crate::grows_stack]
fn scan_webs_expr(
    unit: &str,
    e: &Core,
    is_app_head: bool,
    in_tail: bool,
    ctx: &WebScanCtx,
    known_ctors: &HashMap<LocalId, (String, Vec<Core>)>,
    uf: &mut WebDisjointSet,
    handled_ptrs: &mut HashSet<usize>,
) {
    let analyzer = ctx.analyzer;
    let ptr = e as *const Core as usize;
    if handled_ptrs.contains(&ptr) {
        return;
    }
    let val = analyzer.eval_readonly(unit, e);
    uf.absorb_absval(&val);
    if in_tail {
        if let Some(ret) = analyzer.returns.get(unit) {
            uf.taint_on_widen(analyzer, &val, ret);
        }
    }
    match e {
        Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => {
            for h in holes {
                scan_webs_hole_taint(unit, h, analyzer, uf);
            }
        }
        Core::Lam { fn_id, env, classes } => {
            let key = (fn_id.to_string(), env.len());
            let pclasses = analyzer.fns.get(fn_id.as_str()).map(|i| i.params.as_slice());
            uf.record_env(&key, env, pclasses, ctx, known_ctors);
            let id = uf.intern(key);
            let r = uf.find(id);
            uf.has_create[r] = true;
            if !classes.is_empty() {
                uf.tainted[r] = true;
            }
            let is_definable = analyzer.fns.get(fn_id.as_str()).is_some_and(|i| i.definable);
            for (k, a) in env.iter().enumerate() {
                let av = analyzer.eval_readonly(unit, a);
                if is_definable {
                    let pval = analyzer.get_local(&fn_id.symbol(), LocalId(k));
                    uf.taint_on_widen(analyzer, &av, &pval);
                } else {
                    uf.taint_absval(analyzer, &av);
                }
                scan_webs_expr(unit, a, false, false, ctx, known_ctors, uf, handled_ptrs);
            }
        }
        Core::Global(gid, classes) if !is_app_head => {
            if let Some(info) = analyzer.fns.get(gid.as_str()) {
                if info.definable && info.arity > 0 {
                    let id = uf.intern((gid.to_string(), 0));
                    let r = uf.find(id);
                    uf.has_create[r] = true;
                    if !classes.is_empty() {
                        uf.tainted[r] = true;
                    }
                }
            }
        }
        Core::App(head, args) => {
            match &**head {
                Core::Global(gid, classes) => {
                    if let Some(&sid) = analyzer.site_by_ptr.get(&ptr) {
                        for (j, a) in args.iter().enumerate() {
                            let av = analyzer.eval_readonly(unit, a);
                            if j < analyzer.sites[sid.0].fields.len() {
                                uf.taint_on_widen(analyzer, &av, &analyzer.sites[sid.0].fields[j]);
                            } else {
                                uf.taint_absval(analyzer, &av);
                            }
                        }
                    } else if let Some(info) = analyzer.fns.get(gid.as_str()) {
                        if info.definable {
                            if args.len() < info.arity {
                                let key = (gid.to_string(), args.len());
                                uf.record_env(&key, args, Some(info.params.as_slice()), ctx, known_ctors);
                                let id = uf.intern(key);
                                let r = uf.find(id);
                                uf.has_create[r] = true;
                                if !classes.is_empty() {
                                    uf.tainted[r] = true;
                                }
                                for (k, a) in args.iter().enumerate() {
                                    let av = analyzer.eval_readonly(unit, a);
                                    let pval = analyzer.get_local(&gid.symbol(), LocalId(k));
                                    uf.taint_on_widen(analyzer, &av, &pval);
                                }
                            } else if args.len() == info.arity {
                                for (k, a) in args.iter().enumerate() {
                                    let pval = analyzer.get_local(&gid.symbol(), LocalId(k));
                                    let av = analyzer.eval_readonly(unit, a);
                                    uf.taint_on_widen(analyzer, &av, &pval);
                                }
                            } else {
                                let rv = analyzer.get_return(&gid.symbol());
                                uf.taint_absval(analyzer, &rv);
                                for a in args {
                                    let av = analyzer.eval_readonly(unit, a);
                                    uf.taint_absval(analyzer, &av);
                                }
                            }
                        } else {
                            for a in args {
                                let av = analyzer.eval_readonly(unit, a);
                                uf.taint_absval(analyzer, &av);
                            }
                        }
                    } else {
                        for a in args {
                            let av = analyzer.eval_readonly(unit, a);
                            uf.taint_absval(analyzer, &av);
                        }
                    }
                }
                Core::Ctor(..) => {
                    if let Some(&sid) = analyzer.site_by_ptr.get(&ptr) {
                        for (j, a) in args.iter().enumerate() {
                            let av = analyzer.eval_readonly(unit, a);
                            if j < analyzer.sites[sid.0].fields.len() {
                                uf.taint_on_widen(analyzer, &av, &analyzer.sites[sid.0].fields[j]);
                            } else {
                                uf.taint_absval(analyzer, &av);
                            }
                        }
                    } else {
                        for a in args {
                            let av = analyzer.eval_readonly(unit, a);
                            uf.taint_absval(analyzer, &av);
                        }
                    }
                }
                Core::Prim(_) | Core::Foreign(_) => {
                    for a in args {
                        let av = analyzer.eval_readonly(unit, a);
                        uf.taint_absval(analyzer, &av);
                    }
                }
                _ => {
                    // Remaining indirect App or un-rewritten DictProj/Lam: taint all head & arg targets
                    // unless we're in the pre-devirt closed-web discovery scan and `plan_devirt`
                    // will rewrite this call under `MAX_WEB_DEVIRT`.
                    let hv = analyzer.eval_readonly(unit, head);
                    let devirt_ok = ctx.pre_devirt_allow_closed
                        && matches!(&hv.lams, LamSet::Finite(_))
                        && plan_devirt_inner(&analyzer.fns, ctx.main_id, &hv, args, None).is_some();
                    if devirt_ok {
                        if let LamSet::Finite(set) = &hv.lams {
                            for t in set {
                                let id = uf.intern((t.fn_id.clone(), t.env_len));
                                let r = uf.find(id);
                                uf.has_consume[r] = true;
                            }
                        }
                        for a in args {
                            let av = analyzer.eval_readonly(unit, a);
                            uf.taint_absval(analyzer, &av);
                        }
                        for a in args {
                            scan_webs_expr(unit, a, false, false, ctx, known_ctors, uf, handled_ptrs);
                        }
                        return;
                    } else {
                        uf.taint_absval(analyzer, &hv);
                        // Generic over-application calls the returned closure via
                        // its apply stub. Its representation must stay callable.
                        if let LamSet::Finite(set) | LamSet::OpenWith(set) = &hv.lams {
                            for t in set {
                                if let Some(info) = analyzer.fns.get(&t.fn_id) {
                                    if t.env_len + args.len() > info.arity {
                                        if let Some(ret) = analyzer.returns.get(&t.fn_id) {
                                            uf.taint_absval(analyzer, ret);
                                        }
                                    }
                                }
                            }
                        }
                        for a in args {
                            let av = analyzer.eval_readonly(unit, a);
                            uf.taint_absval(analyzer, &av);
                        }
                    }
                }
            }
            scan_webs_expr(unit, head, true, false, ctx, known_ctors, uf, handled_ptrs);
            for a in args {
                scan_webs_expr(unit, a, false, false, ctx, known_ctors, uf, handled_ptrs);
            }
        }
        Core::Let(lhs, _, v, b) => {
            let lv = analyzer.get_local(unit, *lhs);
            let vv = analyzer.eval_readonly(unit, v);
            uf.taint_on_widen(analyzer, &vv, &lv);
            scan_webs_expr(unit, v, false, false, ctx, known_ctors, uf, handled_ptrs);
            let mut body_ctors = known_ctors_without_shadow(known_ctors, &[*lhs]);
            if let Some(entry) = resolve_flat_ctor_arg(v, ctx.nullary_ctors, ctx.single_ctors, known_ctors) {
                body_ctors.insert(*lhs, entry);
            }
            scan_webs_expr(unit, b, false, in_tail, ctx, &body_ctors, uf, handled_ptrs);
        }
        Core::Join { params, body, rest, .. } => {
            let p_ids: Vec<LocalId> = params.iter().map(|(id, _)| *id).collect();
            let body_ctors = known_ctors_without_shadow(known_ctors, &p_ids);
            scan_webs_expr(unit, body, false, in_tail, ctx, &body_ctors, uf, handled_ptrs);
            scan_webs_expr(unit, rest, false, in_tail, ctx, known_ctors, uf, handled_ptrs);
        }
        Core::Jump { id, args } => {
            for (j, a) in args.iter().enumerate() {
                let jp = analyzer.get_join_param(unit, *id, j);
                let av = analyzer.eval_readonly(unit, a);
                uf.taint_on_widen(analyzer, &av, &jp);
                scan_webs_expr(unit, a, false, false, ctx, known_ctors, uf, handled_ptrs);
            }
        }
        Core::If(c, t, f) => {
            if let Some((clo_var, branches)) = match_exhaustive_cascade(e, unit, analyzer) {
                let mut first_id: Option<usize> = None;
                let scrut_lams = analyzer.eval_readonly(unit, &Core::Var(clo_var)).lams;
                let mut valid = true;
                let mut expected_env_by_target: HashMap<usize, usize> = HashMap::new();
                for (key, body) in &branches {
                    let tid = uf.intern(key.clone());
                    let tr = uf.find(tid);
                    uf.has_consume[tr] = true;
                    expected_env_by_target.insert(tr, key.1);
                    if let Some(f0) = first_id {
                        uf.union(f0, tid);
                    } else {
                        first_id = Some(tid);
                    }
                    let mut cur_e: &Core = body;
                    if cur_e as *const Core as usize == ptr {
                        valid = false;
                    }
                    let _ = &mut cur_e;
                }
                if let LamSet::Finite(set) = &scrut_lams {
                    for st in set {
                        let tid = uf.intern((st.fn_id.clone(), st.env_len));
                        if let Some(f0) = first_id {
                            uf.union(f0, tid);
                        }
                    }
                } else {
                    valid = false;
                }
                let mut walk_if = e;
                for (bidx, (key, body)) in branches.iter().enumerate() {
                    if bidx < branches.len() - 1 {
                        handled_ptrs.insert(walk_if as *const Core as usize);
                        let Core::If(cc, _, ff) = walk_if else { unreachable!() };
                        handled_ptrs.insert(&**cc as *const Core as usize);
                        if !verify_branch_closure_envs(body, clo_var, key.1) {
                            let tid = uf.intern(key.clone());
                            let r = uf.find(tid);
                            uf.tainted[r] = true;
                        }
                        scan_branch_without_tainting_own_env(unit, body, clo_var, in_tail, ctx, known_ctors, uf, handled_ptrs);
                        walk_if = &*ff.body;
                    } else {
                        if !verify_branch_closure_envs(body, clo_var, key.1) {
                            let tid = uf.intern(key.clone());
                            let r = uf.find(tid);
                            uf.tainted[r] = true;
                        }
                        scan_branch_without_tainting_own_env(unit, body, clo_var, in_tail, ctx, known_ctors, uf, handled_ptrs);
                    }
                }
                if !valid {
                    if let Some(f0) = first_id {
                        let r = uf.find(f0);
                        uf.tainted[r] = true;
                    }
                }
                return;
            }
            let tv = analyzer.eval_readonly(unit, &t.body);
            let fv = analyzer.eval_readonly(unit, &f.body);
            uf.taint_on_widen(analyzer, &tv, &val);
            uf.taint_on_widen(analyzer, &fv, &val);
            scan_webs_expr(unit, c, false, false, ctx, known_ctors, uf, handled_ptrs);
            scan_webs_expr(unit, &t.body, false, in_tail, ctx, known_ctors, uf, handled_ptrs);
            scan_webs_expr(unit, &f.body, false, in_tail, ctx, known_ctors, uf, handled_ptrs);
        }
        Core::Case { scrut, alts } => {
            let sv = analyzer.eval_readonly(unit, scrut);
            for a in alts {
                let mut binders = Vec::new();
                match &a.pat {
                    CPat::Wild => {}
                    CPat::Var(l, _) => {
                        binders.push(*l);
                        let lv = analyzer.get_local(unit, *l);
                        uf.taint_on_widen(analyzer, &sv, &lv);
                    }
                    CPat::Con { tag, fields, .. } => {
                        binders.extend(fields.iter().copied());
                        for (j, fvar) in fields.iter().enumerate() {
                            let fv = analyzer.get_local(unit, *fvar);
                            if let CtorSet::Finite(sids) = &sv.ctors {
                                for &sid in sids {
                                    let site = &analyzer.sites[sid.0];
                                    if site.tag == *tag && j < site.fields.len() {
                                        uf.taint_on_widen(analyzer, &site.fields[j], &fv);
                                    }
                                }
                            }
                        }
                    }
                }
                let av = analyzer.eval_readonly(unit, &a.body);
                uf.taint_on_widen(analyzer, &av, &val);
                let alt_ctors = known_ctors_without_shadow(known_ctors, &binders);
                scan_webs_expr(unit, &a.body, false, in_tail, ctx, &alt_ctors, uf, handled_ptrs);
            }
            scan_webs_expr(unit, scrut, false, false, ctx, known_ctors, uf, handled_ptrs);
        }
        Core::ClosureIs { closure, fn_id, env_len, .. } => {
            // Standalone ClosureIs outside a recognized exhaustive cascade taints target & scrutinee.
            let id = uf.intern((fn_id.to_string(), *env_len));
            let r = uf.find(id);
            uf.tainted[r] = true;
            let cv = analyzer.eval_readonly(unit, closure);
            uf.taint_absval(analyzer, &cv);
            scan_webs_expr(unit, closure, false, false, ctx, known_ctors, uf, handled_ptrs);
        }
        Core::ClosureEnv { closure, index, .. } => {
            let cv = analyzer.eval_readonly(unit, closure);
            if let (Core::Var(_), LamSet::Finite(set)) = (&**closure, &cv.lams) {
                if set.len() == 1 {
                    let t = set.iter().next().unwrap();
                    let id = uf.intern((t.fn_id.clone(), t.env_len));
                    let r = uf.find(id);
                    uf.has_consume[r] = true;
                    if *index >= t.env_len {
                        uf.tainted[r] = true;
                    }
                } else {
                    uf.taint_absval(analyzer, &cv);
                }
            } else {
                uf.taint_absval(analyzer, &cv);
            }
            scan_webs_expr(unit, closure, false, false, ctx, known_ctors, uf, handled_ptrs);
        }
        Core::DictProj(d, idx, ..) => {
            let dv = analyzer.eval_readonly(unit, d);
            let pv = analyzer.resolve_dict_proj(&dv, *idx);
            uf.taint_absval(analyzer, &pv);
            scan_webs_expr(unit, d, false, false, ctx, known_ctors, uf, handled_ptrs);
        }
        Core::Proj(d, field) => {
            let dv = analyzer.eval_readonly(unit, d);
            if let CtorSet::Finite(sids) = &dv.ctors {
                for &sid in sids {
                    if field.slot < analyzer.sites[sid.0].fields.len() {
                        uf.taint_on_widen(analyzer, &analyzer.sites[sid.0].fields[field.slot], &val);
                    }
                }
            }
            scan_webs_expr(unit, d, false, false, ctx, known_ctors, uf, handled_ptrs);
        }
        Core::LazyInit(_, d) | Core::BoxInit(_, d, _) | Core::RefSet(_, d, _) => {
            let dv = analyzer.eval_readonly(unit, d);
            uf.taint_absval(analyzer, &dv);
            scan_webs_expr(unit, d, false, false, ctx, known_ctors, uf, handled_ptrs);
        }
        Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => {
            scan_webs_expr(unit, d, false, false, ctx, known_ctors, uf, handled_ptrs);
        }
        Core::Release(rel) => {
            let d = &rel.body;
            scan_webs_expr(unit, d, false, false, ctx, known_ctors, uf, handled_ptrs);
        }
        Core::InstDict(_, env, _) => {
            for a in env {
                let av = analyzer.eval_readonly(unit, a);
                uf.taint_absval(analyzer, &av);
                scan_webs_expr(unit, a, false, false, ctx, known_ctors, uf, handled_ptrs);
            }
        }
        Core::Reuse { args: env, .. } => {
            if let Some(&sid) = analyzer.site_by_ptr.get(&ptr) {
                for (j, a) in env.iter().enumerate() {
                    let av = analyzer.eval_readonly(unit, a);
                    if j < analyzer.sites[sid.0].fields.len() {
                        uf.taint_on_widen(analyzer, &av, &analyzer.sites[sid.0].fields[j]);
                    } else {
                        uf.taint_absval(analyzer, &av);
                    }
                    scan_webs_expr(unit, a, false, false, ctx, known_ctors, uf, handled_ptrs);
                }
            } else {
                for a in env {
                    let av = analyzer.eval_readonly(unit, a);
                    uf.taint_absval(analyzer, &av);
                    scan_webs_expr(unit, a, false, false, ctx, known_ctors, uf, handled_ptrs);
                }
            }
        }
        _ => {}
    }
}

#[crate::grows_stack]
fn scan_branch_without_tainting_own_env(
    unit: &str,
    e: &Core,
    clo_var: LocalId,
    in_tail: bool,
    ctx: &WebScanCtx,
    known_ctors: &HashMap<LocalId, (String, Vec<Core>)>,
    uf: &mut WebDisjointSet,
    handled_ptrs: &mut HashSet<usize>,
) {
    mark_branch_closure_envs(e, clo_var, handled_ptrs);
    scan_webs_expr(unit, e, false, in_tail, ctx, known_ctors, uf, handled_ptrs);
}

#[crate::grows_stack]
fn mark_branch_closure_envs(e: &Core, clo_var: LocalId, handled_ptrs: &mut HashSet<usize>) {
    match e {
        Core::ClosureEnv { closure, .. } if matches!(&**closure, Core::Var(v) if *v == clo_var) => {
            handled_ptrs.insert(e as *const Core as usize);
        }
        Core::App(h, args) => {
            mark_branch_closure_envs(h, clo_var, handled_ptrs);
            for a in args {
                mark_branch_closure_envs(a, clo_var, handled_ptrs);
            }
        }
        Core::Let(_, _, v, b) => {
            mark_branch_closure_envs(v, clo_var, handled_ptrs);
            mark_branch_closure_envs(b, clo_var, handled_ptrs);
        }
        Core::If(c, t, f) => {
            mark_branch_closure_envs(c, clo_var, handled_ptrs);
            mark_branch_closure_envs(&t.body, clo_var, handled_ptrs);
            mark_branch_closure_envs(&f.body, clo_var, handled_ptrs);
        }
        Core::Case { scrut, alts } => {
            mark_branch_closure_envs(scrut, clo_var, handled_ptrs);
            for a in alts {
                mark_branch_closure_envs(&a.body, clo_var, handled_ptrs);
            }
        }
        Core::Lam { env, .. } | Core::InstDict(_, env, _) | Core::Reuse { args: env, .. } => {
            for a in env {
                mark_branch_closure_envs(a, clo_var, handled_ptrs);
            }
        }
        Core::Jump { args: env, .. } => {
            for a in env {
                mark_branch_closure_envs(a, clo_var, handled_ptrs);
            }
        }
        Core::Join { body, rest, .. } => {
            mark_branch_closure_envs(body, clo_var, handled_ptrs);
            mark_branch_closure_envs(rest, clo_var, handled_ptrs);
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => mark_branch_closure_envs(d, clo_var, handled_ptrs),
        Core::Release(rel) => { let d = &rel.body; mark_branch_closure_envs(d, clo_var, handled_ptrs) },
        _ => {}
    }
}

#[crate::grows_stack]
fn verify_branch_closure_envs(e: &Core, clo_var: LocalId, env_len: usize) -> bool {
    match e {
        Core::ClosureEnv { closure, index, .. } if matches!(&**closure, Core::Var(v) if *v == clo_var) => {
            *index < env_len
        }
        Core::App(h, args) => {
            verify_branch_closure_envs(h, clo_var, env_len)
                && args.iter().all(|a| verify_branch_closure_envs(a, clo_var, env_len))
        }
        Core::Let(_, _, v, b) => {
            verify_branch_closure_envs(v, clo_var, env_len)
                && verify_branch_closure_envs(b, clo_var, env_len)
        }
        Core::If(c, t, f) => {
            verify_branch_closure_envs(c, clo_var, env_len)
                && verify_branch_closure_envs(&t.body, clo_var, env_len)
                && verify_branch_closure_envs(&f.body, clo_var, env_len)
        }
        Core::Case { scrut, alts } => {
            verify_branch_closure_envs(scrut, clo_var, env_len)
                && alts.iter().all(|a| verify_branch_closure_envs(&a.body, clo_var, env_len))
        }
        Core::Lam { env, .. } | Core::InstDict(_, env, _) | Core::Reuse { args: env, .. } => {
            env.iter().all(|a| verify_branch_closure_envs(a, clo_var, env_len))
        }
        Core::Jump { args: env, .. } => {
            env.iter().all(|a| verify_branch_closure_envs(a, clo_var, env_len))
        }
        Core::Join { body, rest, .. } => {
            verify_branch_closure_envs(body, clo_var, env_len)
                && verify_branch_closure_envs(rest, clo_var, env_len)
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => verify_branch_closure_envs(d, clo_var, env_len),
        Core::Release(rel) => { let d = &rel.body; verify_branch_closure_envs(d, clo_var, env_len) },
        _ => true,
    }
}

#[crate::grows_stack]
fn scan_webs_hole_taint(unit: &str, e: &Core, analyzer: &Analyzer, uf: &mut WebDisjointSet) {
    let v = analyzer.eval_readonly(unit, e);
    uf.taint_absval(analyzer, &v);
    match e {
        Core::Lam { fn_id, env, .. } => {
            let id = uf.intern((fn_id.to_string(), env.len()));
            let r = uf.find(id);
            uf.tainted[r] = true;
            for a in env {
                scan_webs_hole_taint(unit, a, analyzer, uf);
            }
        }
        Core::Global(gid, _) => {
            let id = uf.intern((gid.to_string(), 0));
            let r = uf.find(id);
            uf.tainted[r] = true;
        }
        Core::ClosureIs { fn_id, env_len, .. } => {
            let id = uf.intern((fn_id.to_string(), *env_len));
            let r = uf.find(id);
            uf.tainted[r] = true;
        }
        Core::App(h, args) => {
            scan_webs_hole_taint(unit, h, analyzer, uf);
            for a in args {
                scan_webs_hole_taint(unit, a, analyzer, uf);
            }
        }
        _ => {}
    }
}

#[crate::grows_stack]
fn subst_closure_envs_with_replacements(e: &mut Core, clo_var: LocalId, replacements: &[Core]) {
    match e {
        Core::ClosureEnv { closure, index, .. }
            if matches!(&**closure, Core::Var(v) if *v == clo_var) =>
        {
            *e = replacements[*index].clone();
        }
        Core::App(h, args) => {
            subst_closure_envs_with_replacements(h, clo_var, replacements);
            for a in args {
                subst_closure_envs_with_replacements(a, clo_var, replacements);
            }
        }
        Core::Lam { env, .. }
        | Core::InstDict(_, env, _)
        | Core::Reuse { args: env, .. }
         => {
            for a in env {
                subst_closure_envs_with_replacements(a, clo_var, replacements);
            }
        }
       Core::Jump { args: env, .. } => {
            for a in env {
                subst_closure_envs_with_replacements(a, clo_var, replacements);
            }
        }
        Core::Let(_, _, v, b) => {
            subst_closure_envs_with_replacements(v, clo_var, replacements);
            subst_closure_envs_with_replacements(b, clo_var, replacements);
        }
        Core::Join { body, rest, .. } => {
            subst_closure_envs_with_replacements(body, clo_var, replacements);
            subst_closure_envs_with_replacements(rest, clo_var, replacements);
        }
        Core::If(c, t, f) => {
            subst_closure_envs_with_replacements(c, clo_var, replacements);
            subst_closure_envs_with_replacements(&mut t.body, clo_var, replacements);
            subst_closure_envs_with_replacements(&mut f.body, clo_var, replacements);
        }
        Core::Case { scrut, alts } => {
            subst_closure_envs_with_replacements(scrut, clo_var, replacements);
            for a in alts {
                subst_closure_envs_with_replacements(&mut a.body, clo_var, replacements);
            }
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => {
            subst_closure_envs_with_replacements(d, clo_var, replacements)
        }
        Core::Release(rel) => {
            let d = &mut rel.body;
            subst_closure_envs_with_replacements(d, clo_var, replacements)
        }
        _ => {}
    }
}

fn build_variant_replacements(
    env_len: usize,
    variant: &WebAdtVariant,
    next_local: &mut usize,
) -> (Vec<LocalId>, Vec<Core>) {
    let mut field_vars = Vec::with_capacity(variant.field_classes.len());
    for _ in 0..variant.field_classes.len() {
        let lv = LocalId(*next_local);
        *next_local += 1;
        field_vars.push(lv);
    }
    let mut replacements = Vec::with_capacity(env_len);
    for slot in &variant.slot_replacements {
        match slot {
            SlotRepl::Kept(pos) | SlotRepl::DupOf(pos) => {
                replacements.push(Core::Var(field_vars[*pos]));
            }
            SlotRepl::Const(c) => {
                replacements.push(c.clone());
            }
            SlotRepl::FlattenedCtor {
                ctor_name,
                classes,
                start_pos,
                ..
            } => {
                let args: Vec<Core> = (0..classes.len())
                    .map(|off| Core::Var(field_vars[*start_pos + off]))
                    .collect();
                replacements.push(Core::App(
                    Box::new(Core::Ctor(GlobalId::from_interned((ctor_name.clone()).into()), Vec::new())),
                    args,
                ));
            }
        }
    }
    (field_vars, replacements)
}

#[crate::grows_stack]
fn check_only_deconstructed(
    target: LocalId,
    expected_tag: usize,
    expected_classes: &[Class],
    e: &Core,
    found: &mut bool,
) -> bool {
    match e {
        Core::Var(v) => *v != target,
        Core::Proj(scrut, pf)
            if matches!(&**scrut, Core::Var(v) if *v == target)
                && !pf.mutable
                && pf.access.is_none()
                && pf.slot < expected_classes.len() =>
        {
            *found = true;
            true
        }
        Core::Case { scrut, alts }
            if matches!(&**scrut, Core::Var(v) if *v == target)
                && alts.len() == 1 =>
        {
            let alt = &alts[0];
            let CPat::Con { tag, fields, classes } = &alt.pat else {
                return false;
            };
            if *tag != expected_tag
                || fields.len() != expected_classes.len()
                || classes.as_slice() != expected_classes
            {
                return false;
            }
            *found = true;
            fields.contains(&target)
                || check_only_deconstructed(target, expected_tag, expected_classes, &alt.body, found)
        }
        Core::Let(lhs, _, v, b) => {
            check_only_deconstructed(target, expected_tag, expected_classes, v, found)
                && (*lhs == target
                    || check_only_deconstructed(target, expected_tag, expected_classes, b, found))
        }
        Core::Join { params, body, rest, .. } => {
            check_only_deconstructed(target, expected_tag, expected_classes, rest, found)
                && (params.iter().any(|(p, _)| *p == target)
                    || check_only_deconstructed(target, expected_tag, expected_classes, body, found))
        }
        Core::Case { scrut, alts } => {
            check_only_deconstructed(target, expected_tag, expected_classes, scrut, found)
                && alts.iter().all(|a| {
                    pat_binds_local(&a.pat, target)
                        || check_only_deconstructed(target, expected_tag, expected_classes, &a.body, found)
                })
        }
        Core::If(c, t, f) => {
            check_only_deconstructed(target, expected_tag, expected_classes, c, found)
                && check_only_deconstructed(target, expected_tag, expected_classes, &t.body, found)
                && check_only_deconstructed(target, expected_tag, expected_classes, &f.body, found)
        }
        Core::App(h, args) => {
            check_only_deconstructed(target, expected_tag, expected_classes, h, found)
                && args
                    .iter()
                    .all(|a| check_only_deconstructed(target, expected_tag, expected_classes, a, found))
        }
        Core::Lam { env, .. } | Core::InstDict(_, env, _) | Core::Reuse { args: env, .. } => {
            env.iter()
                .all(|a| check_only_deconstructed(target, expected_tag, expected_classes, a, found))
        }
        Core::Jump { args: env, .. } => {
            env.iter()
                .all(|a| check_only_deconstructed(target, expected_tag, expected_classes, a, found))
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _) => {
            check_only_deconstructed(target, expected_tag, expected_classes, d, found)
        }
        Core::RefSet(v, d, _)
        | Core::BoxInit(v, d, _)
        | Core::LazyInit(v, d)
        | Core::Dup(v, _, d)
        | Core::Drop(v, _, d) => {
            *v != target && check_only_deconstructed(target, expected_tag, expected_classes, d, found)
        }
        Core::Release(rel) => {
            let crate::core::CoreRelease { block, moved, rest, body, .. } = rel.as_ref();
            *block != target
                && (moved.iter().chain(rest).any(|(id, _)| *id == target)
                    || check_only_deconstructed(target, expected_tag, expected_classes, body, found))
        }
        Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => holes
            .iter()
            .all(|h| check_only_deconstructed(target, expected_tag, expected_classes, h, found)),
        _ => true,
    }
}

#[crate::grows_stack]
fn rewrite_flattened_body(
    e: &Core,
    flat_slots: &HashMap<LocalId, Vec<(LocalId, Class)>>,
    lmap: &HashMap<LocalId, LocalId>,
    next_local: &mut usize,
) -> Core {
    match e {
        Core::Var(v) => Core::Var(lmap.get(v).copied().unwrap_or(*v)),
        Core::Proj(scrut, pf) => {
            if let Core::Var(v) = &**scrut {
                if !lmap.contains_key(v) {
                    if let Some(fparams) = flat_slots.get(v) {
                        if let Some((fv, _)) = fparams.get(pf.slot) {
                            return Core::Var(*fv);
                        }
                    }
                }
            }
            Core::Proj(
                Box::new(rewrite_flattened_body(scrut, flat_slots, lmap, next_local)),
                pf.clone(),
            )
        }
        Core::Case { scrut, alts } => {
            if let Core::Var(v) = &**scrut {
                if !lmap.contains_key(v) && alts.len() == 1 {
                    if let (Some(fparams), CPat::Con { fields, .. }) =
                        (flat_slots.get(v), &alts[0].pat)
                    {
                        if fparams.len() == fields.len() {
                            let mut inner_lmap = lmap.clone();
                            for (orig_f, (new_p, _)) in fields.iter().zip(fparams.iter()) {
                                inner_lmap.insert(*orig_f, *new_p);
                            }
                            return rewrite_flattened_body(
                                &alts[0].body,
                                flat_slots,
                                &inner_lmap,
                                next_local,
                            );
                        }
                    }
                }
            }
            let scrut1 = rewrite_flattened_body(scrut, flat_slots, lmap, next_local);
            let mut alts1 = Vec::with_capacity(alts.len());
            for alt in alts {
                let mut alt_map = lmap.clone();
                let pat1 = match &alt.pat {
                    CPat::Wild => CPat::Wild,
                    CPat::Var(id, cls) => {
                        let nid = LocalId(*next_local);
                        *next_local += 1;
                        alt_map.insert(*id, nid);
                        CPat::Var(nid, *cls)
                    }
                    CPat::Con { tag, fields, classes } => {
                        let mut nf = Vec::with_capacity(fields.len());
                        for &fid in fields {
                            let nid = LocalId(*next_local);
                            *next_local += 1;
                            alt_map.insert(fid, nid);
                            nf.push(nid);
                        }
                        CPat::Con {
                            tag: *tag,
                            fields: (nf).into(),
                            classes: classes.clone(),
                        }
                    }
                };
                alts1.push(CAlt::new(
                    pat1,
                    rewrite_flattened_body(&alt.body, flat_slots, &alt_map, next_local),
                ));
            }
            Core::Case {
                scrut: Box::new(scrut1),
                alts: alts1,
            }
        }
        Core::Let(lhs, cls, v, b) => {
            let v1 = rewrite_flattened_body(v, flat_slots, lmap, next_local);
            let nid = LocalId(*next_local);
            *next_local += 1;
            let mut inner = lmap.clone();
            inner.insert(*lhs, nid);
            let b1 = rewrite_flattened_body(b, flat_slots, &inner, next_local);
            Core::Let(nid, *cls, Box::new(v1), Box::new(b1))
        }
        Core::Join { id, params, body, rest } => {
            let mut jmap = lmap.clone();
            let mut nparams = Vec::with_capacity(params.len());
            for &(pid, cls) in params {
                let nid = LocalId(*next_local);
                *next_local += 1;
                jmap.insert(pid, nid);
                nparams.push((nid, cls));
            }
            Core::Join {
                id: *id,
                params: (nparams).into(),
                body: Box::new(rewrite_flattened_body(body, flat_slots, &jmap, next_local)),
                rest: Box::new(rewrite_flattened_body(rest, flat_slots, lmap, next_local)),
            }
        }
        Core::Jump { id, args } => Core::Jump {
            id: *id,
            args: args
                .iter()
                .map(|a| rewrite_flattened_body(a, flat_slots, lmap, next_local))
                .collect(),
        },
        Core::If(c, t, f) => Core::If(
            Box::new(rewrite_flattened_body(c, flat_slots, lmap, next_local)),
            crate::core::CBranch::new(rewrite_flattened_body(&t.body, flat_slots, lmap, next_local)),
            crate::core::CBranch::new(rewrite_flattened_body(&f.body, flat_slots, lmap, next_local)),
        ),
        Core::App(h, args) => Core::App(
            Box::new(rewrite_flattened_body(h, flat_slots, lmap, next_local)),
            args.iter()
                .map(|a| rewrite_flattened_body(a, flat_slots, lmap, next_local))
                .collect(),
        ),
        Core::Lam { fn_id, env, classes } => Core::Lam {
            fn_id: fn_id.clone(),
            env: env
                .iter()
                .map(|a| rewrite_flattened_body(a, flat_slots, lmap, next_local))
                .collect(),
            classes: classes.clone(),
        },
        Core::InstDict(id, env, cls) => Core::InstDict(
            id.clone(),
            env.iter()
                .map(|a| rewrite_flattened_body(a, flat_slots, lmap, next_local))
                .collect(),
            cls.clone(),
        ),
        Core::Reuse {
            token,
            ctor,
            args,
            already_set,
        } => Core::Reuse {
            token: lmap.get(token).copied().unwrap_or(*token),
            ctor: ctor.clone(),
            args: args
                .iter()
                .map(|a| rewrite_flattened_body(a, flat_slots, lmap, next_local))
                .collect(),
            already_set: already_set.clone(),
        },
        Core::DictProj(d, idx, name, cls) => Core::DictProj(
            Box::new(rewrite_flattened_body(d, flat_slots, lmap, next_local)),
            *idx,
            name.clone(),
            *cls,
        ),
        Core::ClosureIs {
            closure,
            fn_id,
            env_len,
            check_env_len,
        } => Core::ClosureIs {
            closure: Box::new(rewrite_flattened_body(closure, flat_slots, lmap, next_local)),
            fn_id: fn_id.clone(),
            env_len: *env_len,
            check_env_len: *check_env_len,
        },
        Core::ClosureEnv {
            closure,
            index,
            class,
            borrowed,
        } => Core::ClosureEnv {
            closure: Box::new(rewrite_flattened_body(closure, flat_slots, lmap, next_local)),
            index: *index,
            class: *class,
            borrowed: *borrowed,
        },
        Core::Demand(d, c) => Core::Demand(
            Box::new(rewrite_flattened_body(d, flat_slots, lmap, next_local)),
            *c,
        ),
        Core::BoxGet(d, c) => Core::BoxGet(
            Box::new(rewrite_flattened_body(d, flat_slots, lmap, next_local)),
            *c,
        ),
        Core::BoxClear(d, c) => Core::BoxClear(
            Box::new(rewrite_flattened_body(d, flat_slots, lmap, next_local)),
            *c,
        ),
        other => other.clone(),
    }
}

fn build_flattened_worker_fn(
    orig: &FnDef,
    flat_name: String,
    slot_replacements: &[SlotRepl],
) -> FnDef {
    let mut new_params = Vec::new();
    let mut new_classes = Vec::new();
    let mut flat_slots: HashMap<LocalId, Vec<(LocalId, Class)>> = HashMap::new();
    let mut param_remap: HashMap<LocalId, LocalId> = HashMap::new();
    for j in 0..orig.params.len() {
        if let Some(SlotRepl::FlattenedCtor { classes, .. }) = slot_replacements.get(j) {
            let mut fps = Vec::with_capacity(classes.len());
            for (fi, &fc) in classes.iter().enumerate() {
                let nid = LocalId(new_params.len());
                new_params.push(format!("{}_f{fi}", orig.params[j]));
                new_classes.push(fc);
                fps.push((nid, fc));
            }
            flat_slots.insert(LocalId(j), fps);
        } else {
            let nid = LocalId(new_params.len());
            param_remap.insert(LocalId(j), nid);
            new_params.push(orig.params[j].clone());
            new_classes.push(orig.repr.params[j]);
        }
    }
    let mut next_local = new_params.len();
    let body = rewrite_flattened_body(&orig.body, &flat_slots, &param_remap, &mut next_local);
    let mut repr = orig.repr.clone();
    repr.params = new_classes;
    FnDef {
        id: GlobalId::from_interned((flat_name).into()),
        params: new_params,
        body,
        prim: None,
        ctor: None,
        hints: orig.hints.clone(),
        meta: orig.meta.clone(),
        repr,
    }
}

#[crate::grows_stack]
fn rewrite_arm_flat_calls(
    e: &mut Core,
    clo_var: LocalId,
    orig_fn: &str,
    flat_fn: &str,
    slot_replacements: &[SlotRepl],
    field_vars: &[LocalId],
) {
    match e {
        Core::App(head, args) => {
            rewrite_arm_flat_calls(head, clo_var, orig_fn, flat_fn, slot_replacements, field_vars);
            for a in args.iter_mut() {
                rewrite_arm_flat_calls(a, clo_var, orig_fn, flat_fn, slot_replacements, field_vars);
            }
            if let Core::Global(gid, cls) = &**head {
                if gid.symbol() == orig_fn && cls.is_empty() && args.len() >= slot_replacements.len() {
                    let all_match = slot_replacements.iter().enumerate().all(|(j, sr)| {
                        if matches!(sr, SlotRepl::FlattenedCtor { .. }) {
                            matches!(&args[j], Core::ClosureEnv { closure, index, .. }
                                if *index == j && matches!(&**closure, Core::Var(v) if *v == clo_var))
                        } else {
                            true
                        }
                    });
                    if all_match {
                        let old_args = std::mem::take(args);
                        let mut flat_args = Vec::with_capacity(old_args.len() + 4);
                        for (j, a) in old_args.into_iter().enumerate() {
                            if let Some(SlotRepl::FlattenedCtor {
                                classes, start_pos, ..
                            }) = slot_replacements.get(j)
                            {
                                for off in 0..classes.len() {
                                    flat_args.push(Core::Var(field_vars[start_pos + off]));
                                }
                            } else {
                                flat_args.push(a);
                            }
                        }
                        *args = flat_args;
                        if let Core::Global(gid_mut, _) = &mut **head {
                            *gid_mut = crate::core::GlobalId::from_interned((flat_fn.to_string()).into());
                        }
                    }
                }
            }
        }
        Core::Lam { env, .. } | Core::InstDict(_, env, _) | Core::Reuse { args: env, .. } => {
            for a in env {
                rewrite_arm_flat_calls(a, clo_var, orig_fn, flat_fn, slot_replacements, field_vars);
            }
        }
        Core::Jump { args: env, .. } => {
            for a in env {
                rewrite_arm_flat_calls(a, clo_var, orig_fn, flat_fn, slot_replacements, field_vars);
            }
        }
        Core::Let(_, _, v, b) => {
            rewrite_arm_flat_calls(v, clo_var, orig_fn, flat_fn, slot_replacements, field_vars);
            rewrite_arm_flat_calls(b, clo_var, orig_fn, flat_fn, slot_replacements, field_vars);
        }
        Core::Join { body, rest, .. } => {
            rewrite_arm_flat_calls(body, clo_var, orig_fn, flat_fn, slot_replacements, field_vars);
            rewrite_arm_flat_calls(rest, clo_var, orig_fn, flat_fn, slot_replacements, field_vars);
        }
        Core::If(c, t, f) => {
            rewrite_arm_flat_calls(c, clo_var, orig_fn, flat_fn, slot_replacements, field_vars);
            rewrite_arm_flat_calls(&mut t.body, clo_var, orig_fn, flat_fn, slot_replacements, field_vars);
            rewrite_arm_flat_calls(&mut f.body, clo_var, orig_fn, flat_fn, slot_replacements, field_vars);
        }
        Core::Case { scrut, alts } => {
            rewrite_arm_flat_calls(scrut, clo_var, orig_fn, flat_fn, slot_replacements, field_vars);
            for a in alts {
                rewrite_arm_flat_calls(&mut a.body, clo_var, orig_fn, flat_fn, slot_replacements, field_vars);
            }
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::ClosureIs { closure: d, .. }
        | Core::ClosureEnv { closure: d, .. }
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => {
            rewrite_arm_flat_calls(d, clo_var, orig_fn, flat_fn, slot_replacements, field_vars);
        }
        Core::Release(rel) => {
            let d = &mut rel.body;
            rewrite_arm_flat_calls(d, clo_var, orig_fn, flat_fn, slot_replacements, field_vars);
        }
        _ => {}
    }
}

fn build_web_ctor_args(
    mut moved_args: Vec<Core>,
    variant: &WebAdtVariant,
    nullary_ctors: &HashSet<String>,
    single_ctors: &HashMap<String, SingleCtorInfo>,
    known_ctors: &HashMap<LocalId, (String, Vec<Core>)>,
) -> Vec<Core> {
    let mut kept_args = Vec::with_capacity(variant.field_classes.len());
    for (j, sr) in variant.slot_replacements.iter().enumerate() {
        let arg = std::mem::replace(&mut moved_args[j], Core::Unit);
        match sr {
            SlotRepl::Kept(_) => kept_args.push(arg),
            SlotRepl::Const(_) | SlotRepl::DupOf(_) => {}
            SlotRepl::FlattenedCtor {
                ctor_name, classes, ..
            } => {
                if let Some((cn, inner_args)) =
                    resolve_flat_ctor_arg(&arg, nullary_ctors, single_ctors, known_ctors)
                {
                    if cn == *ctor_name && inner_args.len() == classes.len() {
                        kept_args.extend(inner_args);
                        continue;
                    }
                }
                for (fidx, fc) in classes.iter().enumerate() {
                    kept_args.push(Core::Proj(
                        Box::new(arg.clone()),
                        Box::new(crate::core::ProjField::slot(fidx, *fc)),
                    ));
                }
            }
        }
    }
    kept_args
}

fn build_web_disjoint_set(
    program: &Program,
    analyzer: &Analyzer,
    ctx: &WebScanCtx,
) -> WebDisjointSet {
    let mut uf = WebDisjointSet::new();
    for rv in analyzer.returns.values() {
        uf.absorb_absval(rv);
    }
    for lmap in analyzer.locals.values() {
        for lv in lmap.values() {
            uf.absorb_absval(lv);
        }
    }
    for jmap in analyzer.join_params.values() {
        for jv in jmap.values() {
            uf.absorb_absval(jv);
        }
    }
    for site in &analyzer.sites {
        for fv in &site.fields {
            uf.absorb_absval(fv);
        }
    }
    let escaped_sids: BTreeSet<CtorSiteId> = analyzer.escaped_sites.iter().copied().collect();
    uf.taint_ctors(analyzer, &CtorSet::Finite(escaped_sids));
    for key in analyzer
        .escaped_lams
        .iter()
        .chain(&analyzer.ev_vtable_targets)
        .chain(analyzer.runtime_targets.iter().flatten())
    {
        let id = uf.intern(key.clone());
        let r = uf.find(id);
        uf.tainted[r] = true;
    }
    {
        let id = uf.intern((EV_ID_TARGET.to_string(), 0));
        let r = uf.find(id);
        uf.tainted[r] = true;
    }

    let mut handled_ptrs: HashSet<usize> = HashSet::new();
    let empty_ctors = HashMap::new();
    for f in &program.fns {
        if !analyzer.is_local_definable(&f.id.symbol()) {
            continue;
        }
        scan_webs_expr(&f.id.symbol(), &f.body, false, true, ctx, &empty_ctors, &mut uf, &mut handled_ptrs);
    }

    for idx in 0..uf.keys.len() {
        let (fid, env_len) = &uf.keys[idx];
        let ok = ctx.main_id.is_none_or(|m| m != fid)
            && !analyzer.top_units.contains(fid)
            && analyzer.fns.get(fid).is_some_and(|info| {
                info.definable
                    && *env_len <= info.arity
                    && info.params.iter().all(|&c| is_single_word_concrete(c))
                    && info.result.is_none_or(is_single_word_concrete)
            });
        if !ok {
            let r = uf.find(idx);
            uf.tainted[r] = true;
        }
    }
    uf
}

fn compute_closed_web_eligible_keys(
    program: &Program,
    analyzer: &Analyzer,
    main_id: Option<&str>,
) -> HashSet<TargetKey> {
    let (nullary_ctors, single_ctors) = collect_ctor_catalog(program);
    let ctx = WebScanCtx {
        analyzer,
        main_id,
        nullary_ctors: &nullary_ctors,
        single_ctors: &single_ctors,
        pre_devirt_allow_closed: true,
    };
    let mut uf = build_web_disjoint_set(program, analyzer, &ctx);
    let mut by_root: HashMap<usize, Vec<TargetKey>> = HashMap::new();
    for idx in 0..uf.keys.len() {
        let r = uf.find(idx);
        if uf.tainted[r] || !uf.has_create[r] {
            continue;
        }
        by_root.entry(r).or_default().push(uf.keys[idx].clone());
    }
    let mut out = HashSet::new();
    for (_, members) in by_root {
        if members.len() <= MAX_WEB_DEVIRT {
            for m in members {
                out.insert(m);
            }
        }
    }
    out
}

fn find_direct_app_using_closure_env<'a>(
    e: &'a Core,
    unit: &str,
    analyzer: &Analyzer,
    key_to_web: &HashMap<TargetKey, usize>,
    webs: &[WebLowering],
    known_web_envs: &HashMap<LocalId, Vec<Core>>,
) -> Option<(LocalId, usize)> {
    match e {
        Core::ClosureEnv { closure, index, .. } => {
            let Core::Var(clo_var) = &**closure else {
                return None;
            };
            if known_web_envs.contains_key(clo_var) {
                return None;
            }
            let cv = analyzer.eval_readonly(unit, closure);
            if let LamSet::Finite(set) = &cv.lams {
                if set.len() == 1 {
                    let t = set.iter().next().unwrap();
                    let k = (t.fn_id.clone(), t.env_len);
                    if let Some(&wi) = key_to_web.get(&k) {
                        if let WebLowering::Adt { variants, .. } = &webs[wi] {
                            if let Some(variant) = variants.get(&k) {
                                if !matches!(variant.slot_replacements[*index], SlotRepl::Kept(_)) {
                                    return None;
                                }
                                return Some((*clo_var, wi));
                            }
                        }
                    }
                }
            }
            None
        }
        _ => None,
    }
}

fn extract_trivial_web_env(
    v: &Core,
    fns: &HashMap<String, FnInfo>,
    key_to_web: &HashMap<TargetKey, usize>,
) -> Option<Vec<Core>> {
    match v {
        Core::Lam {
            fn_id,
            env,
            classes,
        } if classes.is_empty() && env.iter().all(is_trivial_arg) => {
            let k = (fn_id.to_string(), env.len());
            key_to_web.contains_key(&k).then(|| env.to_vec())
        }
        Core::App(h, args) => {
            if let Core::Global(gid, classes) = &**h {
                if classes.is_empty()
                    && args.iter().all(is_trivial_arg)
                    && fns
                        .get(gid.as_str())
                        .is_some_and(|i| i.definable && args.len() < i.arity)
                {
                    let k = (gid.to_string(), args.len());
                    return key_to_web.contains_key(&k).then(|| args.clone());
                }
            }
            None
        }
        _ => None,
    }
}

fn web_envs_without_shadow(
    known: &HashMap<LocalId, Vec<Core>>,
    binders: &[LocalId],
) -> HashMap<LocalId, Vec<Core>> {
    if binders.is_empty() || known.is_empty() {
        return known.clone();
    }
    known
        .iter()
        .filter(|(k, env)| {
            !binders.contains(k)
                && !env
                    .iter()
                    .any(|a| matches!(a, Core::Var(v) if binders.contains(v)))
        })
        .map(|(k, v)| (*k, v.clone()))
        .collect()
}

struct WebRewriteCtx<'a> {
    analyzer: &'a Analyzer,
    key_to_web: &'a HashMap<TargetKey, usize>,
    webs: &'a [WebLowering],
    nullary_ctors: &'a HashSet<String>,
    single_ctors: &'a HashMap<String, SingleCtorInfo>,
}

#[crate::grows_stack]
fn rewrite_webs_expr(
    e: &mut Core,
    unit: &str,
    ctx: &WebRewriteCtx,
    known_web_envs: &HashMap<LocalId, Vec<Core>>,
    known_ctors: &HashMap<LocalId, (String, Vec<Core>)>,
    next_local: &mut usize,
    rewritten: &mut usize,
) {
    let analyzer = ctx.analyzer;
    let key_to_web = ctx.key_to_web;
    let webs = ctx.webs;
    match e {
        Core::Quote { .. } | Core::DeclsQuote { .. } => {}
        Core::If(..) => {
            if let Some((clo_var, raw_branches)) = match_exhaustive_cascade(e, unit, analyzer) {
                if let Some(&wi) = raw_branches.first().and_then(|(k, _)| key_to_web.get(k)) {
                    match &webs[wi] {
                        WebLowering::RawEnumTag { variants, .. } => {
                            let branch_info: Vec<(TargetKey, Core)> = raw_branches
                                .into_iter()
                                .map(|(k, b)| (k, b.clone()))
                                .collect();
                            let mut built_arms: Vec<(usize, Core)> = Vec::with_capacity(branch_info.len());
                            for (k, mut body) in branch_info {
                                rewrite_webs_expr(
                                    &mut body,
                                    unit,
                                    ctx,
                                    known_web_envs,
                                    known_ctors,
                                    next_local,
                                    rewritten,
                                );
                                let variant = &variants[&k];
                                let replacements: Vec<Core> = variant
                                    .slot_replacements
                                    .iter()
                                    .map(|r| match r {
                                        SlotRepl::Const(c) => c.clone(),
                                        _ => Core::Int(0),
                                    })
                                    .collect();
                                subst_closure_envs_with_replacements(&mut body, clo_var, &replacements);
                                built_arms.push((variant.tag, body));
                            }
                            let mut acc = built_arms.pop().map(|(_, b)| b).unwrap_or(Core::Unit);
                            for (tag, body) in built_arms.into_iter().rev() {
                                let cond = Core::App(
                                    Box::new(Core::Prim(PrimOp::Cmp {
                                        ty: Scalar::I64,
                                        op: CmpOp::Eq,
                                    })),
                                    vec![Core::Var(clo_var), Core::Int(tag as i64)],
                                );
                                acc = Core::If(
                                    Box::new(cond),
                                    CBranch::new(body),
                                    CBranch::new(acc),
                                );
                            }
                            *e = acc;
                            *rewritten += 1;
                            return;
                        }
                        WebLowering::Adt {
                            variants, ordered, ..
                        } => {
                            let branch_info: Vec<(TargetKey, Core)> = raw_branches
                                .into_iter()
                                .map(|(k, b)| (k, b.clone()))
                                .collect();
                            let mut alts: Vec<CAlt<Core>> = Vec::with_capacity(ordered.len());
                            for (k, mut body) in branch_info {
                                rewrite_webs_expr(
                                    &mut body,
                                    unit,
                                    ctx,
                                    known_web_envs,
                                    known_ctors,
                                    next_local,
                                    rewritten,
                                );
                                let variant = &variants[&k];
                                let (field_vars, replacements) =
                                    build_variant_replacements(k.1, variant, next_local);
                                if let Some(flat_fn) = &variant.flat_fn {
                                    rewrite_arm_flat_calls(
                                        &mut body,
                                        clo_var,
                                        &k.0,
                                        flat_fn,
                                        &variant.slot_replacements,
                                        &field_vars,
                                    );
                                }
                                subst_closure_envs_with_replacements(&mut body, clo_var, &replacements);
                                alts.push(CAlt::new(
                                    CPat::Con {
                                        tag: variant.tag,
                                        fields: (field_vars).into(),
                                        classes: (variant.field_classes.clone()).into(),
                                    },
                                    body,
                                ));
                            }
                            alts.sort_by_key(|a| match &a.pat {
                                CPat::Con { tag, .. } => *tag,
                                _ => usize::MAX,
                            });
                            *e = Core::Case {
                                scrut: Box::new(Core::Var(clo_var)),
                                alts,
                            };
                            *rewritten += 1;
                            return;
                        }
                        _ => {}
                    }
                }
            }
            let Core::If(c, t, f) = e else { unreachable!() };
            rewrite_webs_expr(c, unit, ctx, known_web_envs, known_ctors, next_local, rewritten);
            rewrite_webs_expr(&mut t.body, unit, ctx, known_web_envs, known_ctors, next_local, rewritten);
            rewrite_webs_expr(&mut f.body, unit, ctx, known_web_envs, known_ctors, next_local, rewritten);
        }
        Core::App(head, args) => {
            let mut single_adt_unbox: Option<(LocalId, TargetKey, WebAdtVariant)> = None;
            for a in args.iter() {
                if let Some((clo_var, wi)) = find_direct_app_using_closure_env(
                    a,
                    unit,
                    analyzer,
                    key_to_web,
                    webs,
                    known_web_envs,
                ) {
                    if let WebLowering::Adt {
                        variants, ..
                    } = &webs[wi]
                    {
                        let cv = analyzer.eval_readonly(unit, &Core::Var(clo_var));
                        if let LamSet::Finite(set) = &cv.lams {
                            if set.len() == 1 {
                                let t = set.iter().next().unwrap();
                                let tk = (t.fn_id.clone(), t.env_len);
                                if let Some(variant) = variants.get(&tk) {
                                    single_adt_unbox =
                                        Some((clo_var, tk, variant.clone()));
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            if let Some((clo_var, tk, variant)) = single_adt_unbox {
                rewrite_webs_expr(head, unit, ctx, known_web_envs, known_ctors, next_local, rewritten);
                for a in args.iter_mut() {
                    rewrite_webs_expr(a, unit, ctx, known_web_envs, known_ctors, next_local, rewritten);
                }
                let (field_vars, replacements) =
                    build_variant_replacements(tk.1, &variant, next_local);
                let mut inner = std::mem::replace(e, Core::Unit);
                if let Some(flat_fn) = &variant.flat_fn {
                    rewrite_arm_flat_calls(
                        &mut inner,
                        clo_var,
                        &tk.0,
                        flat_fn,
                        &variant.slot_replacements,
                        &field_vars,
                    );
                }
                subst_closure_envs_with_replacements(&mut inner, clo_var, &replacements);
                if field_vars.is_empty() {
                    *e = inner;
                } else {
                    let alts = vec![CAlt::new(
                        CPat::Con {
                            tag: variant.tag,
                            fields: (field_vars).into(),
                            classes: (variant.field_classes).into(),
                        },
                        inner,
                    )];
                    *e = Core::Case {
                        scrut: Box::new(Core::Var(clo_var)),
                        alts,
                    };
                }
                *rewritten += 1;
                return;
            }
            if let Core::Global(gid, classes) = &**head {
                if classes.is_empty() {
                    if let Some(info) = analyzer.fns.get(gid.as_str()) {
                        if info.definable && args.len() < info.arity {
                            let k = (gid.to_string(), args.len());
                            if let Some(&wi) = key_to_web.get(&k) {
                                for a in args.iter_mut() {
                                    rewrite_webs_expr(a, unit, ctx, known_web_envs, known_ctors, next_local, rewritten);
                                }
                                let moved_args = std::mem::take(args);
                                match &webs[wi] {
                                    WebLowering::ObjPassthrough => {
                                        *e = moved_args.into_iter().next().unwrap();
                                        *rewritten += 1;
                                        return;
                                    }
                                    WebLowering::RawPassthrough { variant, .. } => {
                                        let kept_args = build_web_ctor_args(
                                            moved_args,
                                            variant,
                                            ctx.nullary_ctors,
                                            ctx.single_ctors,
                                            known_ctors,
                                        );
                                        *e = kept_args.into_iter().next().unwrap();
                                        *rewritten += 1;
                                        return;
                                    }
                                    WebLowering::RawEnumTag { variants, .. } => {
                                        let variant = &variants[&k];
                                        *e = Core::Int(variant.tag as i64);
                                        *rewritten += 1;
                                        return;
                                    }
                                    WebLowering::Adt { variants, .. } => {
                                        let variant = &variants[&k];
                                        let kept_args = build_web_ctor_args(
                                            moved_args,
                                            variant,
                                            ctx.nullary_ctors,
                                            ctx.single_ctors,
                                            known_ctors,
                                        );
                                        *e = if kept_args.is_empty() {
                                            Core::Ctor(GlobalId::from_interned((variant.ctor_name.clone()).into()), Vec::new())
                                        } else {
                                            Core::App(
                                                Box::new(Core::Ctor(
                                                    GlobalId::from_interned((variant.ctor_name.clone()).into()),
                                                    Vec::new(),
                                                )),
                                                kept_args,
                                            )
                                        };
                                        *rewritten += 1;
                                        return;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if !matches!(&**head, Core::Global(..)) {
                rewrite_webs_expr(head, unit, ctx, known_web_envs, known_ctors, next_local, rewritten);
            }
            for a in args.iter_mut() {
                rewrite_webs_expr(a, unit, ctx, known_web_envs, known_ctors, next_local, rewritten);
            }
        }
        Core::Lam {
            fn_id,
            env,
            classes,
        } => {
            for a in env.iter_mut() {
                rewrite_webs_expr(a, unit, ctx, known_web_envs, known_ctors, next_local, rewritten);
            }
            if classes.is_empty() {
                let k = (fn_id.to_string(), env.len());
                if let Some(&wi) = key_to_web.get(&k) {
                    let moved_env = std::mem::take(env);
                    match &webs[wi] {
                        WebLowering::ObjPassthrough => {
                            *e = moved_env.into_iter().next().unwrap();
                            *rewritten += 1;
                            return;
                        }
                        WebLowering::RawPassthrough { variant, .. } => {
                            let kept_args = build_web_ctor_args(
                                (moved_env).to_vec(),
                                variant,
                                ctx.nullary_ctors,
                                ctx.single_ctors,
                                known_ctors,
                            );
                            *e = kept_args.into_iter().next().unwrap();
                            *rewritten += 1;
                            return;
                        }
                        WebLowering::RawEnumTag { variants, .. } => {
                            let variant = &variants[&k];
                            *e = Core::Int(variant.tag as i64);
                            *rewritten += 1;
                            return;
                        }
                        WebLowering::Adt { variants, .. } => {
                            let variant = &variants[&k];
                            let kept_args = build_web_ctor_args(
                                (moved_env).to_vec(),
                                variant,
                                ctx.nullary_ctors,
                                ctx.single_ctors,
                                known_ctors,
                            );
                            *e = if kept_args.is_empty() {
                                Core::Ctor(GlobalId::from_interned((variant.ctor_name.clone()).into()), Vec::new())
                            } else {
                                Core::App(
                                    Box::new(Core::Ctor(
                                        GlobalId::from_interned((variant.ctor_name.clone()).into()),
                                        Vec::new(),
                                    )),
                                    kept_args,
                                )
                            };
                            *rewritten += 1;
                            return;
                        }
                    }
                }
            }
        }
        Core::Global(gid, classes) => {
            if classes.is_empty() {
                let k = (gid.to_string(), 0);
                if let Some(&wi) = key_to_web.get(&k) {
                    match &webs[wi] {
                        WebLowering::RawEnumTag { variants, .. } => {
                            let variant = &variants[&k];
                            *e = Core::Int(variant.tag as i64);
                            *rewritten += 1;
                            return;
                        }
                        WebLowering::Adt { variants, .. } => {
                            let variant = &variants[&k];
                            *e = Core::Ctor(GlobalId::from_interned((variant.ctor_name.clone()).into()), Vec::new());
                            *rewritten += 1;
                            return;
                        }
                        _ => {}
                    }
                }
            }
        }
        Core::ClosureEnv { closure, index, .. } => {
            let clo_clone = closure.clone();
            let idx = *index;
            if let Core::Var(clo_var) = &*clo_clone {
                if let Some(known_env) = known_web_envs.get(clo_var) {
                    if idx < known_env.len() {
                        *e = known_env[idx].clone();
                        *rewritten += 1;
                        return;
                    }
                }
                let cv = analyzer.eval_readonly(unit, &clo_clone);
                if let LamSet::Finite(set) = &cv.lams {
                    if set.len() == 1 {
                        let t = set.iter().next().unwrap();
                        let k = (t.fn_id.clone(), t.env_len);
                        if let Some(&wi) = key_to_web.get(&k) {
                            match &webs[wi] {
                                WebLowering::ObjPassthrough if idx == 0 => {
                                    *e = *clo_clone;
                                    *rewritten += 1;
                                    return;
                                }
                                WebLowering::RawPassthrough { variant, .. } => {
                                    if let Some(repl) = variant.slot_replacements.get(idx) {
                                        if let SlotRepl::Const(rep) = repl {
                                            *e = rep.clone();
                                        } else {
                                            *e = *clo_clone;
                                        }
                                        *rewritten += 1;
                                        return;
                                    }
                                }
                                WebLowering::RawEnumTag { variants, .. } => {
                                    if let Some(variant) = variants.get(&k) {
                                        if let Some(SlotRepl::Const(rep)) = variant.slot_replacements.get(idx) {
                                            *e = rep.clone();
                                            *rewritten += 1;
                                            return;
                                        }
                                    }
                                }
                                WebLowering::Adt {
                                    variants, ordered, ..
                                } => {
                                    if let Some(variant) = variants.get(&k) {
                                        if let SlotRepl::Const(rep) = &variant.slot_replacements[idx] {
                                            *e = rep.clone();
                                            *rewritten += 1;
                                            return;
                                        }
                                        let (field_vars, replacements) =
                                            build_variant_replacements(k.1, variant, next_local);
                                        let chosen = replacements[idx].clone();
                                        let mut alts = vec![CAlt::new(
                                            CPat::Con {
                                                tag: variant.tag,
                                                fields: (field_vars).into(),
                                                classes: (variant.field_classes.clone()).into(),
                                            },
                                            chosen,
                                        )];
                                        if ordered.len() > 1 {
                                            alts.push(CAlt::new(CPat::Wild, Core::Fault));
                                        }
                                        *e = Core::Case {
                                            scrut: clo_clone,
                                            alts,
                                        };
                                        *rewritten += 1;
                                        return;
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
            rewrite_webs_expr(closure, unit, ctx, known_web_envs, known_ctors, next_local, rewritten);
        }
        Core::Let(lhs, _, v, b) => {
            let opt_env = extract_trivial_web_env(v, &analyzer.fns, key_to_web);
            let opt_ctor = resolve_flat_ctor_arg(v, ctx.nullary_ctors, ctx.single_ctors, known_ctors);
            rewrite_webs_expr(v, unit, ctx, known_web_envs, known_ctors, next_local, rewritten);
            let mut inner_envs = web_envs_without_shadow(known_web_envs, &[*lhs]);
            if let Some(env) = opt_env {
                inner_envs.insert(*lhs, env);
            }
            let mut inner_ctors = known_ctors_without_shadow(known_ctors, &[*lhs]);
            if let Some(c_entry) = opt_ctor {
                inner_ctors.insert(*lhs, c_entry);
            }
            rewrite_webs_expr(b, unit, ctx, &inner_envs, &inner_ctors, next_local, rewritten);
        }
        Core::Join {
            params, body, rest, ..
        } => {
            let p_ids: Vec<LocalId> = params.iter().map(|(id, _)| *id).collect();
            let body_envs = web_envs_without_shadow(known_web_envs, &p_ids);
            let body_ctors = known_ctors_without_shadow(known_ctors, &p_ids);
            rewrite_webs_expr(body, unit, ctx, &body_envs, &body_ctors, next_local, rewritten);
            rewrite_webs_expr(rest, unit, ctx, known_web_envs, known_ctors, next_local, rewritten);
        }
        Core::Jump { args, .. } => {
            for a in args {
                rewrite_webs_expr(a, unit, ctx, known_web_envs, known_ctors, next_local, rewritten);
            }
        }
        Core::InstDict(_, args, _) | Core::Reuse { args, .. } => {
            for a in args {
                rewrite_webs_expr(a, unit, ctx, known_web_envs, known_ctors, next_local, rewritten);
            }
        }
        Core::Case { scrut, alts } => {
            rewrite_webs_expr(scrut, unit, ctx, known_web_envs, known_ctors, next_local, rewritten);
            for a in alts {
                let mut binders = Vec::new();
                match &a.pat {
                    CPat::Var(l, _) => binders.push(*l),
                    CPat::Con { fields, .. } => binders.extend(fields.iter().copied()),
                    CPat::Wild => {}
                }
                let alt_envs = web_envs_without_shadow(known_web_envs, &binders);
                let alt_ctors = known_ctors_without_shadow(known_ctors, &binders);
                rewrite_webs_expr(&mut a.body, unit, ctx, &alt_envs, &alt_ctors, next_local, rewritten);
            }
        }
        Core::ClosureIs {
            closure,
            fn_id,
            env_len,
            check_env_len,
        } => {
            let cv = analyzer.eval_readonly(unit, closure);
            if let LamSet::Finite(set) = &cv.lams {
                let mut raw_enum_wi: Option<usize> = None;
                let mut all_in_enum = !set.is_empty();
                for t in set {
                    let tk = (t.fn_id.clone(), t.env_len);
                    if let Some(&wi) = key_to_web.get(&tk) {
                        if matches!(webs[wi], WebLowering::RawEnumTag { .. }) {
                            if let Some(prev) = raw_enum_wi {
                                if prev != wi {
                                    all_in_enum = false;
                                    break;
                                }
                            } else {
                                raw_enum_wi = Some(wi);
                            }
                            continue;
                        }
                    }
                    all_in_enum = false;
                    break;
                }
                if all_in_enum {
                    if let Some(wi) = raw_enum_wi {
                        if let WebLowering::RawEnumTag { ordered, .. } = &webs[wi] {
                            let matched_tag = ordered.iter().find_map(|(k, v)| {
                                if k.0 == fn_id.symbol() && (!*check_env_len || k.1 == *env_len) {
                                    Some(v.tag)
                                } else {
                                    None
                                }
                            });
                            if let Some(tag) = matched_tag {
                                rewrite_webs_expr(
                                    closure,
                                    unit,
                                    ctx,
                                    known_web_envs,
                                    known_ctors,
                                    next_local,
                                    rewritten,
                                );
                                *e = Core::App(
                                    Box::new(Core::Prim(PrimOp::Cmp {
                                        ty: Scalar::I64,
                                        op: CmpOp::Eq,
                                    })),
                                    vec![(**closure).clone(), Core::Int(tag as i64)],
                                );
                                *rewritten += 1;
                                return;
                            }
                        }
                    }
                }
            }
            rewrite_webs_expr(closure, unit, ctx, known_web_envs, known_ctors, next_local, rewritten);
        }
        Core::DictProj(d, ..)
        | Core::Proj(d, _)
        | Core::Demand(d, _)
        | Core::BoxGet(d, _)
        | Core::BoxClear(d, _)
        | Core::LazyInit(_, d)
        | Core::BoxInit(_, d, _)
        | Core::RefSet(_, d, _)
        | Core::Dup(_, _, d)
        | Core::Drop(_, _, d) => {
            rewrite_webs_expr(d, unit, ctx, known_web_envs, known_ctors, next_local, rewritten);
        }
        Core::Release(rel) => {
            let d = &mut rel.body;
            rewrite_webs_expr(d, unit, ctx, known_web_envs, known_ctors, next_local, rewritten);
        }
        _ => {}
    }
}

fn specialize_webs(program: &mut Program, next_local: &mut usize, stats: &mut LssStats) -> usize {
    let any_closure_work = program.fns.iter().any(|f| {
        f.prim.is_none() && f.ctor.is_none() && !f.meta.prim_body && has_closure_ops(&f.body)
    });
    if !any_closure_work {
        return 0;
    }
    let mut analyzer = Analyzer::new(program);
    analyzer.runtime_targets = Some(HashSet::new());
    if !analyzer.run_fixpoint(program) {
        return 0;
    }
    let main_id = program.main.as_ref().map(|m| m.as_str());
    let (nullary_ctors, single_ctors) = collect_ctor_catalog(program);
    let scan_ctx = WebScanCtx {
        analyzer: &analyzer,
        main_id,
        nullary_ctors: &nullary_ctors,
        single_ctors: &single_ctors,
        pre_devirt_allow_closed: false,
    };
    let mut uf = build_web_disjoint_set(program, &analyzer, &scan_ctx);

    // Group non-tainted webs with both creation and consumption sites.
    let mut by_root: HashMap<usize, Vec<TargetKey>> = HashMap::new();
    for idx in 0..uf.keys.len() {
        let r = uf.find(idx);
        if uf.tainted[r] || !uf.has_create[r] || !uf.has_consume[r] {
            continue;
        }
        by_root.entry(r).or_default().push(uf.keys[idx].clone());
    }
    if by_root.is_empty() {
        return 0;
    }

    let mut existing_datas: HashSet<String> = HashSet::new();
    let mut existing_ctors: HashSet<String> = HashSet::new();
    let mut existing_fn_names: HashSet<String> = HashSet::new();
    for f in &program.fns {
        existing_fn_names.insert(f.id.to_string());
        if f.ctor.is_some() {
            existing_ctors.insert(f.id.to_string());
            if let Some(d) = &f.repr.data {
                existing_datas.insert(d.clone());
            }
        }
    }

    // Precompute all untainted web keys so constant zero-cap Lam pruning
    // never substitutes a Lam that itself lowers into another `#Defunc$` web.
    let mut web_member_set: HashSet<TargetKey> = HashSet::new();
    for members in by_root.values() {
        if members.len() <= MAX_WEB_DEVIRT {
            for k in members {
                web_member_set.insert(k.clone());
            }
        }
    }

    let mut roots: Vec<usize> = by_root.keys().copied().collect();
    roots.sort_by(|a, b| by_root[a].cmp(&by_root[b]));

    let mut webs: Vec<WebLowering> = Vec::new();
    let mut key_to_web: HashMap<TargetKey, usize> = HashMap::new();
    let mut new_ctor_fns: Vec<FnDef> = Vec::new();
    let mut new_flat_fns: Vec<FnDef> = Vec::new();
    let mut next_web_idx = 0usize;
    let mut flat_idx = 0usize;

    let mut closure_targets_owned: HashSet<String> = HashSet::new();
    for idx in 0..uf.keys.len() {
        let r = uf.find(idx);
        if uf.has_create[r] {
            closure_targets_owned.insert(uf.keys[idx].0.clone());
        }
    }
    let closure_targets: HashSet<&str> = closure_targets_owned.iter().map(String::as_str).collect();
    let flattened_ctors: HashSet<String> = uf
        .env_flat_ctor
        .values()
        .flatten()
        .flatten()
        .cloned()
        .collect();
    let mut mono_carriers = MonoUnboxCarriers::default();
    let mut next_unbox_idx = 0usize;

    for r in roots {
        let mut members = by_root.remove(&r).unwrap();
        members.sort();
        if members.is_empty() || members.len() > MAX_WEB_DEVIRT {
            continue;
        }
        // Tier 1: zero-capture singleton is already an immortal static closure.
        if members.len() == 1 && members[0].1 == 0 {
            continue;
        }
        // Tier 2a: single-capture Class::Obj passthrough.
        if members.len() == 1 && members[0].1 == 1 {
            let info = &analyzer.fns[&members[0].0];
            if info.params[0] == Class::Obj {
                let wi = webs.len();
                key_to_web.insert(members[0].clone(), wi);
                webs.push(WebLowering::ObjPassthrough);
                stats.webs_obj += 1;
                continue;
            }
        }

        // Compute pruned / deduped / flattened slot plans for every member before
        // choosing Tier 2b (`RawPassthrough`), Tier 3a (`RawEnumTag`), or Tier 3b/4 (`Adt`).
        let mut prepared: Vec<(TargetKey, Vec<Class>, Vec<SlotRepl>, bool)> =
            Vec::with_capacity(members.len());
        let mut all_empty = true;
        let mut any_flat = false;
        let mut local_pruned = 0usize;
        let mut local_deduped = 0usize;
        let mut local_flattened = 0usize;

        for k in &members {
            let info = &analyzer.fns[&k.0];
            let orig_fn = program.fns.iter().find(|f| f.id.symbol() == k.0);
            let fn_body = orig_fn.map(|f| &f.body);
            let slot_stats = uf.env_stats.get(k);
            let same_as = uf.env_same_as.get(k);
            let flat_ctors = uf.env_flat_ctor.get(k);

            let mut field_classes: Vec<Class> = Vec::new();
            let mut slot_replacements: Vec<SlotRepl> = Vec::with_capacity(k.1);
            let mut orig_to_kept_pos: Vec<Option<usize>> = vec![None; k.1];
            let mut has_flat = false;

            for j in 0..k.1 {
                let mut pruned: Option<Core> = None;
                if let Some(st) = slot_stats.and_then(|v| v.get(j)) {
                    match st {
                        EnvSlotStat::Const(lit) => {
                            let lam_conflict = matches!(
                                lit,
                                Core::Lam { fn_id, env, .. }
                                    if web_member_set.contains(&(fn_id.to_string(), env.len()))
                            );
                            if !lam_conflict {
                                pruned = Some(lit.clone());
                            }
                        }
                        EnvSlotStat::NonConst { discardable: true } => {
                            if fn_body.is_some_and(|b| !local_id_used(LocalId(j), b)) {
                                pruned = Some(match info.params[j] {
                                    Class::Raw => Core::Int(0),
                                    other => Core::Zero(other),
                                });
                            }
                        }
                        EnvSlotStat::NonConst { discardable: false } => {}
                    }
                }
                if let Some(rep) = pruned {
                    local_pruned += 1;
                    slot_replacements.push(SlotRepl::Const(rep));
                    continue;
                }
                if let Some(Some(prev_i)) = same_as.and_then(|v| v.get(j)) {
                    if let Some(pos_i) = orig_to_kept_pos[*prev_i] {
                        local_deduped += 1;
                        slot_replacements.push(SlotRepl::DupOf(pos_i));
                        continue;
                    }
                }
                if info.params[j] == Class::Obj {
                    if let Some(Some(cname)) = flat_ctors.and_then(|v| v.get(j)) {
                        if let (Some(cinfo), Some(b)) = (single_ctors.get(cname), fn_body) {
                            let mut found = false;
                            if check_only_deconstructed(LocalId(j), cinfo.tag, &cinfo.classes, b, &mut found)
                                && found
                            {
                                let start_pos = field_classes.len();
                                field_classes.extend(cinfo.classes.iter().copied());
                                slot_replacements.push(SlotRepl::FlattenedCtor {
                                    ctor_name: cname.clone(),
                                    classes: cinfo.classes.clone(),
                                    start_pos,
                                });
                                local_flattened += 1;
                                has_flat = true;
                                continue;
                            }
                        }
                    }
                }
                let pos = field_classes.len();
                orig_to_kept_pos[j] = Some(pos);
                field_classes.push(info.params[j]);
                slot_replacements.push(SlotRepl::Kept(pos));
            }
            if !field_classes.is_empty() {
                all_empty = false;
            }
            if has_flat {
                any_flat = true;
            }
            prepared.push((k.clone(), field_classes, slot_replacements, has_flat));
        }

        // Tier 2b: single-member monomorphic web keeping 1 `Class::Raw` word.
        if prepared.len() == 1 && !any_flat && prepared[0].1 == [Class::Raw] {
            if let Some(carriers) = check_mono_unboxable(
                program,
                &analyzer,
                &members,
                &closure_targets,
                main_id,
                false,
                &mono_carriers.claimed_sites,
                &flattened_ctors,
                &mut existing_datas,
                &mut next_unbox_idx,
            ) {
                let (k, field_classes, slot_replacements, _) = prepared.into_iter().next().unwrap();
                stats.pruned_slots += local_pruned;
                stats.deduped_slots += local_deduped;
                stats.flattened_slots += local_flattened;
                stats.webs_raw += 1;
                mono_carriers.merge_from(carriers);
                let wi = webs.len();
                key_to_web.insert(k.clone(), wi);
                let variant = WebAdtVariant {
                    ctor_name: String::new(),
                    tag: 0,
                    field_classes,
                    slot_replacements,
                    flat_fn: None,
                };
                webs.push(WebLowering::RawPassthrough { variant });
                continue;
            }
        }

        // Tier 3a: monomorphic web with 0 kept fields lowered to bare `i64` tags.
        if all_empty {
            if let Some(carriers) = check_mono_unboxable(
                program,
                &analyzer,
                &members,
                &closure_targets,
                main_id,
                true,
                &mono_carriers.claimed_sites,
                &flattened_ctors,
                &mut existing_datas,
                &mut next_unbox_idx,
            ) {
                let tag_offset = if carriers.saw_niche_obj {
                    carriers.max_sentinel.map_or(1, |s| (s as usize) + 1).max(1)
                } else {
                    0
                };
                stats.pruned_slots += local_pruned;
                stats.deduped_slots += local_deduped;
                stats.flattened_slots += local_flattened;
                stats.webs_enum += 1;
                mono_carriers.merge_from(carriers);
                let wi = webs.len();
                let mut variants: HashMap<TargetKey, WebAdtVariant> = HashMap::new();
                let mut ordered: Vec<(TargetKey, WebAdtVariant)> =
                    Vec::with_capacity(prepared.len());
                for (tag_idx, (k, field_classes, slot_replacements, _)) in
                    prepared.into_iter().enumerate()
                {
                    let variant = WebAdtVariant {
                        ctor_name: String::new(),
                        tag: tag_offset + tag_idx,
                        field_classes,
                        slot_replacements,
                        flat_fn: None,
                    };
                    key_to_web.insert(k.clone(), wi);
                    variants.insert(k.clone(), variant.clone());
                    ordered.push((k, variant));
                }
                webs.push(WebLowering::RawEnumTag { variants, ordered });
                continue;
            }
        }

        // Tier 3b & Tier 4: enum or compact `#Defunc$W` ADT with richer capture
        // pruning (Raw + immortal/dead Obj), deduplication, and product flattening.
        stats.pruned_slots += local_pruned;
        stats.deduped_slots += local_deduped;
        stats.flattened_slots += local_flattened;
        let adt_name = loop {
            let cand = format!("#Defunc${next_web_idx}");
            next_web_idx += 1;
            if !existing_datas.contains(&cand) {
                existing_datas.insert(cand.clone());
                break cand;
            }
        };
        let wi = webs.len();
        let mut variants: HashMap<TargetKey, WebAdtVariant> = HashMap::new();
        let mut ordered: Vec<(TargetKey, WebAdtVariant)> = Vec::with_capacity(prepared.len());
        for (tag, (k, field_classes, slot_replacements, has_flat)) in
            prepared.into_iter().enumerate()
        {
            let orig_fn = program.fns.iter().find(|f| f.id.symbol() == k.0);
            let flat_fn = if has_flat {
                orig_fn.map(|orig| {
                    let fname = loop {
                        let cand = format!("{}$flat{flat_idx}", orig.id.symbol());
                        flat_idx += 1;
                        if !existing_fn_names.contains(&cand) {
                            existing_fn_names.insert(cand.clone());
                            break cand;
                        }
                    };
                    new_flat_fns.push(build_flattened_worker_fn(orig, fname.clone(), &slot_replacements));
                    fname
                })
            } else {
                None
            };

            let ctor_name = format!("{adt_name}${tag}");
            existing_ctors.insert(ctor_name.clone());
            new_ctor_fns.push(FnDef {
                id: GlobalId::from_interned((ctor_name.clone()).into()),
                params: (0..field_classes.len()).map(|i| format!("f{i}")).collect(),
                body: Core::Unit,
                prim: None,
                ctor: Some((tag, field_classes.len())),
                hints: FnHints::default(),
                meta: FnMeta::default(),
                repr: UnitRepr {
                    tparams: 0,
                    params: field_classes.clone(),
                    fields: field_classes.clone(),
                    result: Some(Class::Obj),
                    data: Some(adt_name.clone()),
                    ..UnitRepr::default()
                },
            });
            let variant = WebAdtVariant {
                ctor_name,
                tag,
                field_classes,
                slot_replacements,
                flat_fn,
            };
            key_to_web.insert(k.clone(), wi);
            variants.insert(k.clone(), variant.clone());
            ordered.push((k, variant));
        }
        if all_empty {
            stats.webs_enum += 1;
        } else {
            stats.webs_adt += 1;
        }
        webs.push(WebLowering::Adt {
            variants,
            ordered,
        });
    }

    if webs.is_empty() {
        return 0;
    }

    // Apply container constructor/case/proj rewrites in place while AST node
    // pointer addresses still match `analyzer.site_by_ptr` and `case`/`proj` ptrs.
    if !mono_carriers.ctor_site_rewrites.is_empty()
        || !mono_carriers.case_con_slots.is_empty()
        || !mono_carriers.proj_ptrs.is_empty()
    {
        for f in &mut program.fns {
            if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body {
                continue;
            }
            apply_container_unbox_in_place_expr(&mut f.body, &mono_carriers);
        }
    }

    let rw_ctx = WebRewriteCtx {
        analyzer: &analyzer,
        key_to_web: &key_to_web,
        webs: &webs,
        nullary_ctors: &nullary_ctors,
        single_ctors: &single_ctors,
    };
    let empty_known_web_envs = HashMap::new();
    let empty_known_ctors = HashMap::new();
    let mut rewritten = 0usize;
    for f in &mut program.fns {
        if f.prim.is_some() || f.ctor.is_some() || f.meta.prim_body {
            continue;
        }
        rewrite_webs_expr(
            &mut f.body,
            &f.id.symbol(),
            &rw_ctx,
            &empty_known_web_envs,
            &empty_known_ctors,
            next_local,
            &mut rewritten,
        );
    }
    if rewritten > 0 || !mono_carriers.cloned_ctor_fns.is_empty() {
        for f in &mut program.fns {
            if let Some(param_idxs) = mono_carriers.fn_params.get(f.id.as_str()) {
                for &pi in param_idxs {
                    if let Some(c) = f.repr.params.get_mut(pi) {
                        *c = Class::Raw;
                    }
                    f.meta.unique_params.retain(|&u| u != pi);
                    f.meta.immortal_params.retain(|&u| u != pi);
                    if let Some(pc) = f.meta.contract.params.get_mut(pi) {
                        *pc = ParamContract::default();
                    }
                }
            }
            if mono_carriers.fn_results.contains(f.id.as_str()) {
                f.repr.result = Some(Class::Raw);
            }
            let lets = mono_carriers.lets.get(f.id.as_str());
            let joins = mono_carriers.join_params.get(f.id.as_str());
            let pat_vars = mono_carriers.pat_vars.get(f.id.as_str());
            if lets.is_some() || joins.is_some() || pat_vars.is_some() {
                apply_mono_unbox_to_expr(&mut f.body, lets, joins, pat_vars);
            }
        }
        let cloned_ctors = std::mem::take(&mut mono_carriers.cloned_ctor_fns);
        program.fns.extend(cloned_ctors);
        program.fns.extend(new_ctor_fns);
        program.fns.extend(new_flat_fns);
    }
    rewritten
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SumAbsVal {
    ret_closed: bool,
    ret_params: BTreeSet<usize>,
    ret_targets: BTreeSet<(String, usize)>,
}

impl SumAbsVal {
    fn bottom() -> Self {
        SumAbsVal {
            ret_closed: true,
            ret_params: BTreeSet::new(),
            ret_targets: BTreeSet::new(),
        }
    }

    fn top() -> Self {
        SumAbsVal {
            ret_closed: false,
            ret_params: BTreeSet::new(),
            ret_targets: BTreeSet::new(),
        }
    }

    fn param(idx: usize) -> Self {
        let mut ret_params = BTreeSet::new();
        ret_params.insert(idx);
        SumAbsVal {
            ret_closed: true,
            ret_params,
            ret_targets: BTreeSet::new(),
        }
    }

    fn target(fn_id: String, env_len: usize) -> Self {
        let mut ret_targets = BTreeSet::new();
        ret_targets.insert((fn_id, env_len));
        SumAbsVal {
            ret_closed: true,
            ret_params: BTreeSet::new(),
            ret_targets,
        }
    }

    fn join_from(&mut self, other: &Self) -> bool {
        if !self.ret_closed {
            return false;
        }
        if !other.ret_closed {
            self.ret_closed = false;
            self.ret_params.clear();
            self.ret_targets.clear();
            return true;
        }
        let mut changed = false;
        for &p in &other.ret_params {
            if self.ret_params.insert(p) {
                changed = true;
            }
        }
        for t in &other.ret_targets {
            if self.ret_targets.insert(t.clone()) {
                changed = true;
            }
        }
        if self.ret_targets.len() > MAX_LAM_SET {
            self.ret_closed = false;
            self.ret_params.clear();
            self.ret_targets.clear();
            return true;
        }
        changed
    }
}

#[derive(Clone, Debug)]
struct FnSumState {
    ret: SumAbsVal,
    called_params: Vec<bool>,
}

struct SumAnalyzer<'a> {
    program: &'a Program,
    fns: HashMap<&'a str, &'a FnDef>,
    locals: HashMap<&'a str, HashMap<LocalId, SumAbsVal>>,
    join_params: HashMap<&'a str, HashMap<(JoinId, usize), SumAbsVal>>,
    states: HashMap<&'a str, FnSumState>,
    changed: bool,
}

impl<'a> SumAnalyzer<'a> {
    fn is_definable(&self, f: &FnDef) -> bool {
        f.prim.is_none()
            && f.ctor.is_none()
            && !f.meta.prim_body
            && !symbol_in_external_modules(&f.id.symbol(), &self.program.external_modules)
            && !self.program.imported_units.contains_key(f.id.as_str())
    }

    fn mark_called(&mut self, unit: &str, v: &SumAbsVal) {
        if let Some(st) = self.states.get_mut(unit) {
            for &p in &v.ret_params {
                if let Some(slot) = st.called_params.get_mut(p) {
                    if !*slot {
                        *slot = true;
                        self.changed = true;
                    }
                }
            }
        }
    }

    fn join_local(&mut self, unit: &'a str, l: LocalId, val: &SumAbsVal) {
        let entry = self
            .locals
            .entry(unit)
            .or_default()
            .entry(l)
            .or_insert_with(SumAbsVal::bottom);
        if entry.join_from(val) {
            self.changed = true;
        }
    }

    fn get_local(&self, unit: &str, l: LocalId) -> SumAbsVal {
        self.locals
            .get(unit)
            .and_then(|m| m.get(&l))
            .cloned()
            .unwrap_or_else(SumAbsVal::bottom)
    }

    fn join_join_param(&mut self, unit: &'a str, jid: JoinId, idx: usize, val: &SumAbsVal) {
        let entry = self
            .join_params
            .entry(unit)
            .or_default()
            .entry((jid, idx))
            .or_insert_with(SumAbsVal::bottom);
        if entry.join_from(val) {
            self.changed = true;
        }
    }

    fn get_join_param(&self, unit: &str, jid: JoinId, idx: usize) -> SumAbsVal {
        self.join_params
            .get(unit)
            .and_then(|m| m.get(&(jid, idx)))
            .cloned()
            .unwrap_or_else(SumAbsVal::bottom)
    }

    fn instantiate_imported(
        &mut self,
        unit: &str,
        sum: &ImportedLssSummary,
        arg_vals: &[SumAbsVal],
    ) -> SumAbsVal {
        for (j, av) in arg_vals.iter().enumerate() {
            if sum.called_params.get(j).copied().unwrap_or(true) {
                self.mark_called(unit, av);
            }
        }
        if !sum.ret_closed {
            return SumAbsVal::top();
        }
        let mut res = SumAbsVal::bottom();
        for (fid, env_len, _) in &sum.ret_targets {
            if !res.join_from(&SumAbsVal::target(fid.clone(), *env_len)) {
                // Keep ret_targets updated even if join_from did not report change on fresh bottom.
            }
        }
        for &p in &sum.ret_params {
            if let Some(av) = arg_vals.get(p) {
                res.join_from(av);
            }
        }
        res
    }

    fn instantiate_local(
        &mut self,
        caller: &str,
        callee: &str,
        arg_vals: &[SumAbsVal],
    ) -> SumAbsVal {
        let Some(st) = self.states.get(callee).cloned() else {
            for av in arg_vals {
                self.mark_called(caller, av);
            }
            return SumAbsVal::top();
        };
        for (j, av) in arg_vals.iter().enumerate() {
            if st.called_params.get(j).copied().unwrap_or(true) {
                self.mark_called(caller, av);
            }
        }
        if !st.ret.ret_closed {
            return SumAbsVal::top();
        }
        let mut res = SumAbsVal::bottom();
        for t in &st.ret.ret_targets {
            res.join_from(&SumAbsVal::target(t.0.to_string(), t.1));
        }
        for &p in &st.ret.ret_params {
            if let Some(av) = arg_vals.get(p) {
                res.join_from(av);
            }
        }
        res
    }

    #[crate::grows_stack]
    fn eval_indirect(
        &mut self,
        caller: &'a str,
        hv: &SumAbsVal,
        arg_vals: &[SumAbsVal],
        depth: usize,
    ) -> SumAbsVal {
        if depth > 4 || !hv.ret_closed || !hv.ret_params.is_empty() {
            for av in arg_vals {
                self.mark_called(caller, av);
            }
            return SumAbsVal::top();
        }
        if hv.ret_targets.is_empty() {
            return SumAbsVal::bottom();
        }
        let mut res = SumAbsVal::bottom();
        for (fid, env_len) in &hv.ret_targets {
            if *env_len == 0 {
                if let Some(&cf) = self.fns.get(fid.as_str()) {
                    if self.is_definable(cf) {
                        let ar = cf.params.len();
                        if arg_vals.len() == ar {
                            let one = self.instantiate_local(caller, fid, arg_vals);
                            res.join_from(&one);
                            continue;
                        } else if arg_vals.len() > ar {
                            let sat = self.instantiate_local(caller, fid, &arg_vals[..ar]);
                            let tail = self.eval_indirect(caller, &sat, &arg_vals[ar..], depth + 1);
                            res.join_from(&tail);
                            continue;
                        }
                    }
                }
            }
            for av in arg_vals {
                self.mark_called(caller, av);
            }
            res.join_from(&SumAbsVal::top());
        }
        res
    }

    #[crate::grows_stack]
    fn eval(&mut self, unit: &'a str, e: &Core) -> SumAbsVal {
        match e {
            Core::Int(_)
            | Core::Wide(_)
            | Core::ConstBig { .. }
            | Core::ConstBytes(_)
            | Core::ConstString { .. }
            | Core::ConstSym(_)
            | Core::Bool(_)
            | Core::Unit
            | Core::Fault
            | Core::EvAllocEntry
            | Core::Bubble
            | Core::Zero(_)
            | Core::SyntaxLit(..)
            | Core::StrLit(_)
            | Core::LazyAlloc
            | Core::BoxAlloc => SumAbsVal::bottom(),
            Core::SpliceVal(_) | Core::Prim(_) | Core::Foreign(_) | Core::Ctor(..) => {
                SumAbsVal::top()
            }
            Core::Var(l) => self.get_local(unit, *l),
            Core::Global(id, classes) => {
                if let Some(&cf) = self.fns.get(id.as_str()) {
                    if self.is_definable(cf) {
                        if cf.params.is_empty() {
                            return self
                                .states
                                .get(id.as_str())
                                .map(|s| s.ret.clone())
                                .unwrap_or_else(SumAbsVal::bottom);
                        } else if classes.is_empty()
                            && cf.repr.params.iter().all(|&c| is_single_word_concrete(c))
                            && cf.repr.result.is_none_or(is_single_word_concrete)
                        {
                            return SumAbsVal::target(id.to_string(), 0);
                        }
                    }
                }
                SumAbsVal::top()
            }
            Core::Lam { fn_id, env, classes } => {
                for a in env {
                    let av = self.eval(unit, a);
                    self.mark_called(unit, &av);
                }
                if let Some(&cf) = self.fns.get(fn_id.as_str()) {
                    if self.is_definable(cf)
                        && env.len() <= cf.params.len()
                        && classes.is_empty()
                        && cf.repr.params.iter().all(|&c| is_single_word_concrete(c))
                        && cf.repr.result.is_none_or(is_single_word_concrete)
                    {
                        return SumAbsVal::target(fn_id.to_string(), env.len());
                    }
                }
                SumAbsVal::top()
            }
            Core::App(head, args) => {
                let arg_vals: Vec<SumAbsVal> = args.iter().map(|a| self.eval(unit, a)).collect();
                match &**head {
                    Core::Prim(op) => {
                        if matches!(
                            op,
                            PrimOp::WordOp {
                                op: crate::core::WordOp::TagOr | crate::core::WordOp::Untag
                            }
                        ) {
                            arg_vals.first().cloned().unwrap_or_else(SumAbsVal::top)
                        } else if let PrimOp::Ev { op: ev_op, .. } = op {
                            use crate::core::EvOp;
                            match ev_op {
                                EvOp::EntryMarker
                                | EvOp::EntrySlotAborts
                                | EvOp::EntrySlotMode
                                | EvOp::IsYielding
                                | EvOp::IsCaught
                                | EvOp::TraceSite | EvOp::TraceTail | EvOp::CleanupSite
                                | EvOp::RestoreTrace | EvOp::TracePrompt | EvOp::BeginAttachment | EvOp::EndCleanup | EvOp::Attach | EvOp::EnterCause | EvOp::LeaveCause
                                | EvOp::YieldSlot => SumAbsVal::bottom(),
                                EvOp::TakeTrace => SumAbsVal::top(),
                                EvOp::Push
                                | EvOp::PushEx
                                | EvOp::Pop
                                | EvOp::Lookup
                                | EvOp::Abort
                                | EvOp::Capture
                                | EvOp::YieldRehandle => {
                                    for av in &arg_vals {
                                        self.mark_called(unit, av);
                                    }
                                    SumAbsVal::bottom()
                                }
                                EvOp::VtableSlot | EvOp::IdClosure => SumAbsVal::top(),
                                EvOp::TakeYieldArg
                                | EvOp::YieldExtend
                                | EvOp::TakeYieldCont => {
                                    for av in &arg_vals {
                                        self.mark_called(unit, av);
                                    }
                                    SumAbsVal::top()
                                }
                            }
                        } else if is_pure_scalar_prim(*op) {
                            SumAbsVal::bottom()
                        } else {
                            for av in &arg_vals {
                                self.mark_called(unit, av);
                            }
                            SumAbsVal::top()
                        }
                    }
                    Core::Ctor(..) | Core::Foreign(_) => {
                        for av in &arg_vals {
                            self.mark_called(unit, av);
                        }
                        SumAbsVal::top()
                    }
                    Core::Global(id, classes) => {
                        if let Some(&cf) = self.fns.get(id.as_str()) {
                            if self.is_definable(cf) {
                                let ar = cf.params.len();
                                if args.len() == ar {
                                    return self.instantiate_local(unit, &id.symbol(), &arg_vals);
                                } else if args.len() < ar {
                                    for av in &arg_vals {
                                        self.mark_called(unit, av);
                                    }
                                    if classes.is_empty()
                                        && cf.repr.params.iter().all(|&c| is_single_word_concrete(c))
                                        && cf.repr.result.is_none_or(is_single_word_concrete)
                                    {
                                        return SumAbsVal::target(id.to_string(), args.len());
                                    }
                                    return SumAbsVal::top();
                                } else {
                                    let sat =
                                        self.instantiate_local(unit, &id.symbol(), &arg_vals[..ar]);
                                    return self.eval_indirect(
                                        unit,
                                        &sat,
                                        &arg_vals[ar..],
                                        0,
                                    );
                                }
                            }
                        }
                        if let Some(sum) = self.program.imported_lss.get(id.as_str()) {
                            if let Some(u) = self.program.imported_units.get(id.as_str()) {
                                let ar = u.params.len();
                                if args.len() == ar {
                                    return self.instantiate_imported(unit, sum, &arg_vals);
                                } else if args.len() > ar {
                                    let sat = self.instantiate_imported(
                                        unit,
                                        sum,
                                        &arg_vals[..ar],
                                    );
                                    return self.eval_indirect(
                                        unit,
                                        &sat,
                                        &arg_vals[ar..],
                                        0,
                                    );
                                }
                            }
                        }
                        for av in &arg_vals {
                            self.mark_called(unit, av);
                        }
                        SumAbsVal::top()
                    }
                    _ => {
                        let hv = self.eval(unit, head);
                        self.mark_called(unit, &hv);
                        self.eval_indirect(unit, &hv, &arg_vals, 0)
                    }
                }
            }
            Core::Let(l, _, v, body) => {
                let vv = self.eval(unit, v);
                self.join_local(unit, *l, &vv);
                self.eval(unit, body)
            }
            Core::Dup(_, _, body) | Core::Drop(_, _, body) => {
                self.eval(unit, body)
            }
            Core::Release(rel) => {
                let body = &rel.body;
                self.eval(unit, body)
            }
            Core::Join { id, params, body, rest } => {
                for (j, (p, _)) in params.iter().enumerate() {
                    let jp = self.get_join_param(unit, *id, j);
                    self.join_local(unit, *p, &jp);
                }
                let mut res = self.eval(unit, rest);
                let bv = self.eval(unit, body);
                res.join_from(&bv);
                res
            }
            Core::Jump { id, args } => {
                for (j, a) in args.iter().enumerate() {
                    let av = self.eval(unit, a);
                    self.join_join_param(unit, *id, j, &av);
                }
                SumAbsVal::bottom()
            }
            Core::If(cond, t, f) => {
                let _ = self.eval(unit, cond);
                let mut res = self.eval(unit, &t.body);
                let fv = self.eval(unit, &f.body);
                res.join_from(&fv);
                res
            }
            Core::Case { scrut, alts } => {
                let sv = self.eval(unit, scrut);
                let mut res = SumAbsVal::bottom();
                for alt in alts {
                    match &alt.pat {
                        CPat::Wild => {}
                        CPat::Var(l, _) => self.join_local(unit, *l, &sv),
                        CPat::Con { fields, .. } => {
                            self.mark_called(unit, &sv);
                            for &f in fields {
                                self.join_local(unit, f, &SumAbsVal::top());
                            }
                        }
                    }
                    let av = self.eval(unit, &alt.body);
                    res.join_from(&av);
                }
                res
            }
            Core::ClosureIs { closure, .. } => {
                let _ = self.eval(unit, closure);
                SumAbsVal::bottom()
            }
            Core::Proj(inner, _)
            | Core::ClosureEnv { closure: inner, .. }
            | Core::Demand(inner, _)
            | Core::BoxGet(inner, _)
            | Core::BoxClear(inner, _)
            | Core::DictProj(inner, ..) => {
                let iv = self.eval(unit, inner);
                self.mark_called(unit, &iv);
                SumAbsVal::top()
            }
            Core::Reuse { args, .. } | Core::InstDict(_, args, _) => {
                for a in args {
                    let av = self.eval(unit, a);
                    self.mark_called(unit, &av);
                }
                SumAbsVal::top()
            }
            Core::LazyInit(_, v) | Core::BoxInit(_, v, _) | Core::RefSet(_, v, _) => {
                let vv = self.eval(unit, v);
                self.mark_called(unit, &vv);
                SumAbsVal::bottom()
            }
            Core::Quote { holes, .. } | Core::DeclsQuote { holes, .. } => {
                for h in holes {
                    let hv = self.eval(unit, h);
                    self.mark_called(unit, &hv);
                }
                SumAbsVal::top()
            }
        }
    }
}

/// Compute modular higher-order / lambda-set summaries for exported `.cpk`
/// units without caller-to-callee parameter pollution.
pub fn compute_lss_summaries(
    program: &Program,
    exported_units: &HashSet<&str>,
) -> BTreeMap<String, ImportedLssSummary> {
    let fns: HashMap<&str, &FnDef> = program.fns.iter().map(|f| (f.id.as_str(), f)).collect();
    let mut analyzer = SumAnalyzer {
        program,
        fns,
        locals: HashMap::new(),
        join_params: HashMap::new(),
        states: HashMap::new(),
        changed: false,
    };
    let mut unit_names: Vec<&str> = Vec::new();
    for f in &program.fns {
        if analyzer.is_definable(f) {
            let name = f.id.as_str();
            let arity = f.params.len();
            let mut lmap = HashMap::new();
            for j in 0..arity {
                lmap.insert(LocalId(j), SumAbsVal::param(j));
            }
            analyzer.locals.insert(name, lmap);
            analyzer.states.insert(
                name,
                FnSumState {
                    ret: SumAbsVal::bottom(),
                    called_params: vec![false; arity],
                },
            );
            unit_names.push(name);
        }
    }
    for _ in 0..MAX_FIXPOINT_ITERS {
        analyzer.changed = false;
        for &name in &unit_names {
            let body = &analyzer.fns[name].body;
            let rv = analyzer.eval(name, body);
            if let Some(st) = analyzer.states.get_mut(name) {
                if st.ret.join_from(&rv) {
                    analyzer.changed = true;
                }
            }
        }
        if !analyzer.changed {
            break;
        }
    }
    // A partial summary can omit a return target or a called parameter.
    // Let importers use their conservative fallback if the budget ran out.
    if analyzer.changed {
        return BTreeMap::new();
    }
    let mut out = BTreeMap::new();
    for f in &program.fns {
        let name = f.id.as_str();
        if !exported_units.contains(name) || !analyzer.is_definable(f) {
            continue;
        }
        let Some(st) = analyzer.states.get(name) else {
            continue;
        };
        let mut ret_closed = st.ret.ret_closed;
        let mut ret_params: Vec<usize> = Vec::new();
        let mut ret_targets: Vec<(String, usize, usize)> = Vec::new();
        if ret_closed {
            ret_params.extend(st.ret.ret_params.iter().copied());
            for (t_id, env_len) in &st.ret.ret_targets {
                let valid = exported_units.contains(t_id.as_str())
                    && analyzer.fns.get(t_id.as_str()).is_some_and(|tf| {
                        analyzer.is_definable(tf)
                            && *env_len < tf.params.len()
                            && tf.repr.params.iter().all(|&c| is_single_word_concrete(c))
                            && tf.repr.result.is_none_or(is_single_word_concrete)
                    });
                if !valid {
                    ret_closed = false;
                    ret_params.clear();
                    ret_targets.clear();
                    break;
                }
                let ar = analyzer.fns[t_id.as_str()].params.len();
                ret_targets.push((t_id.clone(), *env_len, ar));
            }
        }
        let has_ret_info = ret_closed && (!ret_params.is_empty() || !ret_targets.is_empty());
        let has_uncalled_obj_param = (0..f.params.len()).any(|j| {
            !st.called_params[j]
                && !matches!(
                    f.repr.params.get(j).copied(),
                    Some(Class::Raw | Class::Wide | Class::Val { .. })
                )
        });
        if has_ret_info || has_uncalled_obj_param {
            out.insert(
                f.id.to_string(),
                ImportedLssSummary {
                    ret_closed,
                    ret_params,
                    ret_targets,
                    called_params: st.called_params.clone(),
                },
            );
        }
    }
    out
}
