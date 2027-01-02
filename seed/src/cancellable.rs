//! Bounded polyvariant higher-order flow analysis for cancellable concurrency scopes.
//!
//! Lowered post-`fill_evidence` and post-`hoist_lambdas_in`, every function unit
//! already has explicit closures (`MkClos`), `letrec` lifted functions, and
//! evidence-filled dictionaries (`InstDict` / `DictProj` / `Opaque`).
//! This module lowers those bodies into a compact Flow IR (`CFn` / `CExpr`),
//! simplifies & bundles private helpers for self-contained `.iface` serialization
//! (`cancellable-flow=...`), and runs a finite-depth bounded polyvariant abstract
//! interpreter to verify that no `#[diverges]` value lacking a `Cancel`
//! checkpoint can be executed inside `spawn`, `with-background`, `timeout`, or `race`.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::arrays::ArrayComputeOp;
use crate::ast::Span;
use crate::check::{DictActual, ECore};
use crate::core::{ConcOp, Core, FnDef, HeapOp, LocalId, ParOp, PlatformOp, PrimOp};
use crate::slots::SlotOp;
use crate::types::{effect_label_hash, EffLabel, EffRow, Mult, RowTail, Ty};
use crate::{Error, Result};

// ---------------------------------------------------------------------------
// Flow IR
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum ConcKind {
    Spawn,
    WithBackground,
    Timeout,
    Race,
}

impl ConcKind {
    pub(crate) fn label(self) -> &'static str {
        match self {
            ConcKind::Spawn => "spawn",
            ConcKind::WithBackground => "with-background",
            ConcKind::Timeout => "timeout",
            ConcKind::Race => "race",
        }
    }

    fn code(self) -> char {
        match self {
            ConcKind::Spawn => 'S',
            ConcKind::WithBackground => 'W',
            ConcKind::Timeout => 'T',
            ConcKind::Race => 'R',
        }
    }

    fn from_code(c: char) -> Option<Self> {
        match c {
            'S' => Some(ConcKind::Spawn),
            'W' => Some(ConcKind::WithBackground),
            'T' => Some(ConcKind::Timeout),
            'R' => Some(ConcKind::Race),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct CFn {
    pub arity: u16,
    pub suspended: bool,
    pub locals: Vec<CLocalFn>,
    pub body: CExpr,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct CLocalFn {
    pub arity: u16,
    pub suspended: bool,
    pub body: CExpr,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CtorFlowRepr {
    Normal { tag: u16, arity: u16 },
    TransparentPayload,
    TransparentNullary,
    MutableCell,
    Unpacked { tag: u16, field_spans: Vec<Option<u16>> },
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum CExpr {
    Triv,
    Var(u32),
    Fn(String),
    LocalUnit(u32),
    Div(String),
    ConcPrim(ConcKind),
    InConc(ConcKind, Box<CExpr>),
    ForceThunk(Box<CExpr>),
    ForceErased(Box<CExpr>),
    MkClos(String, Vec<CExpr>),
    MkLocalClos(u32, Vec<CExpr>),
    Lam { params: Vec<u32>, body: Box<CExpr> },
    App(Box<CExpr>, Vec<CExpr>),
    Dict { inst: String, subs: Vec<CExpr> },
    LocalDict(Vec<u32>, Vec<CExpr>),
    OpaqueDict(String),
    DictProj(Box<CExpr>, u16),
    CtorFn(u16, u16),
    Ctor(u16, Vec<CExpr>),
    Proj(Box<CExpr>, Option<u16>, u16),
    Seq(Vec<CExpr>, Box<CExpr>),
    Join(Vec<CExpr>),
    Let(u32, Box<CExpr>, Box<CExpr>),
    JoinPoint { id: u32, params: Vec<u32>, body: Box<CExpr>, rest: Box<CExpr> },
    Jump(u32, Vec<CExpr>),
    CellAlloc(u32),
    CellInit(u32, Box<CExpr>),
    CellRead(Box<CExpr>, bool),
    ForeignCall(Vec<CExpr>),
    Handle {
        site: u32,
        label: String,
        abort_lo: u32,
        abort_hi: u32,
        capture_lo: u32,
        capture_hi: u32,
        handler: Box<CExpr>,
        body: Box<CExpr>,
    },
    Perform {
        label: String,
        slot: u16,
        args: Vec<CExpr>,
    },
}

// ---------------------------------------------------------------------------
// Lowering from ECore and Core
// ---------------------------------------------------------------------------

struct LowerState {
    vars: HashMap<LocalId, u32>,
    joins: HashMap<u32, u32>,
    quote_holes: Vec<Vec<u32>>,
    next_var: u32,
    next_cell: u32,
    next_join: u32,
}

impl LowerState {
    fn new(param_ids: &[LocalId]) -> Self {
        let mut vars = HashMap::with_capacity(param_ids.len());
        for (i, &p) in param_ids.iter().enumerate() {
            vars.insert(p, i as u32);
        }
        Self {
            vars,
            joins: HashMap::new(),
            quote_holes: Vec::new(),
            next_var: param_ids.len() as u32,
            next_cell: 0,
            next_join: 0,
        }
    }

    fn fresh_var(&mut self) -> u32 {
        let v = self.next_var;
        self.next_var += 1;
        v
    }

    fn fresh_cell(&mut self) -> u32 {
        let c = self.next_cell;
        self.next_cell += 1;
        c
    }

    fn join_id(&mut self, jid: u32) -> u32 {
        if let Some(&id) = self.joins.get(&jid) {
            id
        } else {
            let id = self.next_join;
            self.next_join += 1;
            self.joins.insert(jid, id);
            id
        }
    }
}

fn lower_dict_actual(actual: &DictActual, st: &LowerState) -> CExpr {
    match actual {
        DictActual::Instance(inst, subs) => CExpr::Dict {
            inst: inst.to_string(),
            subs: subs.iter().map(|s| lower_dict_actual(s, st)).collect(),
        },
        DictActual::Opaque(cls) => CExpr::OpaqueDict(cls.clone()),
        DictActual::Binder(l) => st.vars.get(l).copied().map_or(CExpr::Triv, CExpr::Var),
        DictActual::Unknown => CExpr::Triv,
    }
}

fn conc_kind_of(op: ConcOp) -> Option<ConcKind> {
    match op {
        ConcOp::Spawn => Some(ConcKind::Spawn),
        ConcOp::WithBackground => Some(ConcKind::WithBackground),
        ConcOp::Timeout => Some(ConcKind::Timeout),
        ConcOp::Race => Some(ConcKind::Race),
        _ => None,
    }
}

fn flatten_ecore_app<'a>(mut e: &'a ECore) -> (&'a ECore, Vec<&'a ECore>) {
    let mut chunks: Vec<&'a [ECore]> = Vec::new();
    while let ECore::App(h, args) = e {
        chunks.push(args.as_slice());
        e = h.as_ref();
    }
    let flat: Vec<&'a ECore> = chunks.into_iter().rev().flat_map(|c| c.iter()).collect();
    (e, flat)
}

fn flatten_core_app<'a>(mut e: &'a Core) -> (&'a Core, Vec<&'a Core>) {
    let mut chunks: Vec<&'a [Core]> = Vec::new();
    while let Core::App(h, args) = e {
        chunks.push(args.as_slice());
        e = h.as_ref();
    }
    let flat: Vec<&'a Core> = chunks.into_iter().rev().flat_map(|c| c.iter()).collect();
    (e, flat)
}

fn apply_excess(head: CExpr, rest: Vec<CExpr>) -> CExpr {
    if rest.is_empty() {
        head
    } else {
        CExpr::App(Box::new(head), rest)
    }
}

fn build_ctor_saturated_unpacked(
    tag: u16,
    field_spans: &[Option<u16>],
    args: Vec<CExpr>,
    st: &mut LowerState,
) -> CExpr {
    let mut physical = Vec::new();
    let mut lets = Vec::new();
    for (arg, span_opt) in args.into_iter().zip(field_spans.iter()) {
        if let Some(n) = span_opt {
            let tmp = st.fresh_var();
            lets.push((tmp, arg));
            for slot in 0..*n {
                physical.push(CExpr::Proj(Box::new(CExpr::Var(tmp)), None, slot));
            }
        } else {
            physical.push(arg);
        }
    }
    let mut cur = CExpr::Ctor(tag, physical);
    for (v, rhs) in lets.into_iter().rev() {
        cur = CExpr::Let(v, Box::new(rhs), Box::new(cur));
    }
    cur
}

fn build_ctor_ref(repr: CtorFlowRepr, st: &mut LowerState) -> CExpr {
    match repr {
        CtorFlowRepr::Normal { tag, arity } => {
            if arity == 0 {
                CExpr::Ctor(tag, Vec::new())
            } else {
                CExpr::CtorFn(tag, arity)
            }
        }
        CtorFlowRepr::TransparentPayload => {
            let p = st.fresh_var();
            CExpr::Lam {
                params: vec![p],
                body: Box::new(CExpr::Var(p)),
            }
        }
        CtorFlowRepr::TransparentNullary => CExpr::Triv,
        CtorFlowRepr::MutableCell => {
            let p = st.fresh_var();
            let c = st.fresh_var();
            let site = st.fresh_cell();
            CExpr::Lam {
                params: vec![p],
                body: Box::new(CExpr::Let(
                    c,
                    Box::new(CExpr::CellAlloc(site)),
                    Box::new(CExpr::Seq(
                        vec![CExpr::CellInit(c, Box::new(CExpr::Var(p)))],
                        Box::new(CExpr::Var(c)),
                    )),
                )),
            }
        }
        CtorFlowRepr::Unpacked { tag, field_spans } => {
            let params: Vec<u32> = (0..field_spans.len()).map(|_| st.fresh_var()).collect();
            let args: Vec<CExpr> = params.iter().map(|&p| CExpr::Var(p)).collect();
            let body = build_ctor_saturated_unpacked(tag, &field_spans, args, st);
            if params.is_empty() {
                body
            } else {
                CExpr::Lam {
                    params,
                    body: Box::new(body),
                }
            }
        }
        CtorFlowRepr::Unknown => CExpr::Ctor(u16::MAX, Vec::new()),
    }
}

fn build_ctor_app(repr: CtorFlowRepr, mut args: Vec<CExpr>, st: &mut LowerState) -> CExpr {
    match repr {
        CtorFlowRepr::Normal { tag, arity } => {
            let arity_u = usize::from(arity);
            if args.len() == arity_u {
                CExpr::Ctor(tag, args)
            } else if args.len() > arity_u {
                let fields: Vec<CExpr> = args[..arity_u].to_vec();
                let rest: Vec<CExpr> = args[arity_u..].to_vec();
                CExpr::App(Box::new(CExpr::Ctor(tag, fields)), rest)
            } else {
                CExpr::App(Box::new(CExpr::CtorFn(tag, arity)), args)
            }
        }
        CtorFlowRepr::TransparentPayload => {
            if args.is_empty() {
                build_ctor_ref(CtorFlowRepr::TransparentPayload, st)
            } else {
                let first = args.remove(0);
                apply_excess(first, args)
            }
        }
        CtorFlowRepr::TransparentNullary => CExpr::Seq(args, Box::new(CExpr::Triv)),
        CtorFlowRepr::MutableCell => {
            if args.is_empty() {
                build_ctor_ref(CtorFlowRepr::MutableCell, st)
            } else {
                let init = args.remove(0);
                let c = st.fresh_var();
                let site = st.fresh_cell();
                let cell = CExpr::Let(
                    c,
                    Box::new(CExpr::CellAlloc(site)),
                    Box::new(CExpr::Seq(
                        vec![CExpr::CellInit(c, Box::new(init))],
                        Box::new(CExpr::Var(c)),
                    )),
                );
                apply_excess(cell, args)
            }
        }
        CtorFlowRepr::Unpacked { tag, field_spans } => {
            let need = field_spans.len();
            if args.len() >= need {
                let rest = args.split_off(need);
                let sat = build_ctor_saturated_unpacked(tag, &field_spans, args, st);
                apply_excess(sat, rest)
            } else {
                let missing = need - args.len();
                let extra: Vec<u32> = (0..missing).map(|_| st.fresh_var()).collect();
                args.extend(extra.iter().map(|&p| CExpr::Var(p)));
                let body = build_ctor_saturated_unpacked(tag, &field_spans, args, st);
                CExpr::Lam {
                    params: extra,
                    body: Box::new(body),
                }
            }
        }
        CtorFlowRepr::Unknown => CExpr::Seq(args, Box::new(CExpr::Triv)),
    }
}

fn row_has_ungrounded_vars(row: &EffRow) -> bool {
    !matches!(row.tail, RowTail::Closed)
        || row.labels.iter().any(|l| {
            l.arg.is_some() || l.ty_arg.as_deref().is_some_and(ty_has_ungrounded_vars)
        })
}

fn ty_has_ungrounded_vars(ty: &Ty) -> bool {
    match ty {
        Ty::Param(_)
        | Ty::Meta(_)
        | Ty::Region(_)
        | Ty::Forall(_)
        | Ty::Qual(..)
        | Ty::Ref(..)
        | Ty::Mut(..)
        | Ty::Idx(_)
        | Ty::Prp(_)
        | Ty::Lazy { .. } => true,
        Ty::Later { clock: Some(_), .. } => true,
        Ty::Fun(_, m, eff, _) => {
            if matches!(m, Mult::Flex) || row_has_ungrounded_vars(eff) {
                return true;
            }
            let mut found = false;
            ty.visit_shallow(&mut |sub| found |= ty_has_ungrounded_vars(sub));
            found
        }
        Ty::Pi { mult, eff, .. } => {
            if matches!(mult, Mult::Flex) || row_has_ungrounded_vars(eff) {
                return true;
            }
            let mut found = false;
            ty.visit_shallow(&mut |sub| found |= ty_has_ungrounded_vars(sub));
            found
        }
        Ty::Thunk { eff, .. } | Ty::Row(eff) => {
            if row_has_ungrounded_vars(eff) {
                return true;
            }
            let mut found = false;
            ty.visit_shallow(&mut |sub| found |= ty_has_ungrounded_vars(sub));
            found
        }
        Ty::Handler { label, eff, resumption, .. } => {
            if label.arg.is_some()
                || label.ty_arg.as_deref().is_some_and(ty_has_ungrounded_vars)
                || row_has_ungrounded_vars(eff)
                || matches!(resumption, Mult::Flex)
            {
                return true;
            }
            let mut found = false;
            ty.visit_shallow(&mut |sub| found |= ty_has_ungrounded_vars(sub));
            found
        }
        _ => {
            let mut found = false;
            ty.visit_shallow(&mut |sub| found |= ty_has_ungrounded_vars(sub));
            found
        }
    }
}

fn eff_label_key(label: &EffLabel, zonk_ty: &dyn Fn(&Ty) -> Ty) -> String {
    match &label.ty_arg {
        Some(ty) => {
            let zty = zonk_ty(ty);
            if !ty_has_ungrounded_vars(&zty) {
                let h = effect_label_hash(label.head.as_str(), Some(&zty)) as u64;
                format!("{}#{h:016x}", label.head)
            } else {
                format!("{}@*", label.head)
            }
        }
        None => label.head.to_string(),
    }
}

fn split_eff_label(s: &str) -> (&str, Option<&str>) {
    if let Some((head, _)) = s.split_once('#') {
        (head, Some(s))
    } else if let Some(head) = s.strip_suffix("@*") {
        (head, Some("@*"))
    } else {
        (s, None)
    }
}

fn eff_label_is_wildcard(s: &str) -> bool {
    split_eff_label(s).1 == Some("@*")
}

fn eff_labels_match(frame_label: &str, perf_label: &str) -> bool {
    if frame_label == perf_label {
        return true;
    }
    let (fh, ftag) = split_eff_label(frame_label);
    let (ph, ptag) = split_eff_label(perf_label);
    if fh != ph {
        return false;
    }
    matches!((ftag, ptag), (Some("@*"), Some(_)) | (Some(_), Some("@*")))
}

fn eta_pad_prim(prim: &PrimOp, mut args: Vec<CExpr>, needed: usize, st: &mut LowerState) -> CExpr {
    let missing = needed - args.len();
    let extra: Vec<u32> = (0..missing).map(|_| st.fresh_var()).collect();
    args.extend(extra.iter().map(|&p| CExpr::Var(p)));
    let body = lower_prim_app(prim, args, st);
    CExpr::Lam {
        params: extra,
        body: Box::new(body),
    }
}

fn lower_prim_ref(prim: &PrimOp, st: &mut LowerState) -> CExpr {
    match prim {
        PrimOp::Conc(op) if conc_kind_of(*op).is_some() => {
            CExpr::ConcPrim(conc_kind_of(*op).unwrap())
        }
        _ => lower_prim_app(prim, Vec::new(), st),
    }
}

fn lower_prim_app(prim: &PrimOp, mut args: Vec<CExpr>, st: &mut LowerState) -> CExpr {
    match prim {
        PrimOp::WordOp {
            op: crate::core::WordOp::Untag | crate::core::WordOp::TagOr,
        } => {
            if args.is_empty() {
                eta_pad_prim(prim, args, 1, st)
            } else {
                let first = args.remove(0);
                CExpr::Seq(args, Box::new(first))
            }
        }
        PrimOp::ApplyErased => {
            if args.is_empty() {
                eta_pad_prim(prim, args, 1, st)
            } else {
                let first = args.remove(0);
                apply_excess(CExpr::ForceErased(Box::new(first)), args)
            }
        }
        PrimOp::Delay => {
            if args.is_empty() {
                eta_pad_prim(prim, args, 1, st)
            } else {
                let first = args.remove(0);
                apply_excess(first, args)
            }
        }
        PrimOp::Force | PrimOp::Eval => {
            if args.is_empty() {
                eta_pad_prim(prim, args, 1, st)
            } else {
                let first = args.remove(0);
                apply_excess(CExpr::ForceThunk(Box::new(first)), args)
            }
        }
        PrimOp::ViewProxyNew { .. } => {
            if args.len() < 2 {
                return eta_pad_prim(prim, args, 2, st);
            }
            let c = args.remove(0);
            let step = args.remove(0);
            let v = st.fresh_var();
            let joined = CExpr::Join(vec![
                CExpr::Var(v),
                CExpr::App(Box::new(step), vec![CExpr::Var(v)]),
            ]);
            CExpr::Let(v, Box::new(c), Box::new(apply_excess(joined, args)))
        }
        PrimOp::ViewProxyCarrier { .. } => {
            if args.is_empty() {
                eta_pad_prim(prim, args, 1, st)
            } else {
                let x = args.remove(0);
                apply_excess(x, args)
            }
        }
        PrimOp::ViewProxyIs => CExpr::Seq(args, Box::new(CExpr::Triv)),
        PrimOp::Par { op, .. } => match op {
            ParOp::Both => {
                if args.len() < 2 {
                    return eta_pad_prim(prim, args, 2, st);
                }
                let f = args.remove(0);
                let g = args.remove(0);
                let pair = CExpr::Ctor(
                    0,
                    vec![CExpr::ForceThunk(Box::new(f)), CExpr::ForceThunk(Box::new(g))],
                );
                apply_excess(pair, args)
            }
            ParOp::Tabulate => {
                if args.len() < 2 {
                    return eta_pad_prim(prim, args, 2, st);
                }
                let n = args.remove(0);
                let f = args.remove(0);
                let call = CExpr::App(Box::new(f), vec![CExpr::ForeignCall(Vec::new())]);
                let mut fargs = vec![n, call];
                fargs.extend(args);
                CExpr::ForeignCall(fargs)
            }
            ParOp::MapArray => {
                if args.len() < 2 {
                    return eta_pad_prim(prim, args, 2, st);
                }
                let f = args.remove(0);
                let arr = args.remove(0);
                let call = CExpr::App(Box::new(f), vec![CExpr::ForeignCall(Vec::new())]);
                let mut fargs = vec![arr, call];
                fargs.extend(args);
                CExpr::ForeignCall(fargs)
            }
            ParOp::Workers => CExpr::Seq(args, Box::new(CExpr::Triv)),
        },
        PrimOp::Conc(op) => match op {
            ConcOp::WithScope | ConcOp::RunBlockingOrAbandon => {
                if args.is_empty() {
                    eta_pad_prim(prim, args, 1, st)
                } else {
                    let f = args.remove(0);
                    apply_excess(CExpr::ForceThunk(Box::new(f)), args)
                }
            }
            ConcOp::RunBlocking => {
                if args.is_empty() {
                    eta_pad_prim(prim, args, 1, st)
                } else {
                    let f = args.remove(0);
                    let rb = CExpr::Div("run-blocking".to_string());
                    let call = apply_excess(CExpr::ForceThunk(Box::new(f)), args);
                    CExpr::Seq(vec![rb], Box::new(call))
                }
            }
            ConcOp::RunBlockingWithCancel => {
                if args.len() < 2 {
                    eta_pad_prim(prim, args, 2, st)
                } else {
                    let tok = args.remove(0);
                    let f = args.remove(0);
                    let call = apply_excess(CExpr::ForceThunk(Box::new(f)), args);
                    CExpr::Seq(vec![CExpr::ForceThunk(Box::new(tok))], Box::new(call))
                }
            }
            ConcOp::WithBackground if args.len() >= 2 => {
                let bg = args.remove(0);
                let fg = args.remove(0);
                let bg_call = CExpr::InConc(ConcKind::WithBackground, Box::new(bg));
                let fg_call = apply_excess(CExpr::ForceThunk(Box::new(fg)), args);
                CExpr::Seq(vec![bg_call], Box::new(fg_call))
            }
            ConcOp::Spawn | ConcOp::Timeout if args.len() >= 2 => {
                let kind = conc_kind_of(*op).unwrap();
                let pre = args.remove(0);
                let comp = args.remove(0);
                let in_c = CExpr::InConc(kind, Box::new(comp));
                let call = apply_excess(in_c, args);
                CExpr::Seq(vec![pre], Box::new(call))
            }
            ConcOp::Race if args.len() >= 2 => {
                let a = args.remove(0);
                let b = args.remove(0);
                let join = CExpr::Join(vec![
                    CExpr::InConc(ConcKind::Race, Box::new(a)),
                    CExpr::InConc(ConcKind::Race, Box::new(b)),
                ]);
                apply_excess(join, args)
            }
            ConcOp::JoinN(n) => {
                let need = n.saturating_add(1);
                if args.len() < need {
                    return eta_pad_prim(prim, args, need, st);
                }
                let scope = args.remove(0);
                let handles: Vec<CExpr> = args.drain(..*n).collect();
                // Each spawned handle holds a `Result e a` (`Err` = tag 0, `Ok` = tag 1).
                // Project `Ok` payloads before re-wrapping into `Ok v` (n == 1) or
                // `Ok (v1, ..., vn)` (n >= 2), and preserve each handle's `Err` payload.
                let mut ok_fields: Vec<CExpr> = Vec::with_capacity(handles.len());
                let mut join_arms: Vec<CExpr> = Vec::with_capacity(handles.len() + 2);
                for h in handles {
                    ok_fields.push(CExpr::Proj(Box::new(h.clone()), Some(1), 0));
                    join_arms.push(CExpr::Ctor(0, vec![CExpr::Proj(Box::new(h), Some(0), 0)]));
                }
                let ok_payload = if ok_fields.len() == 1 {
                    ok_fields.into_iter().next().unwrap()
                } else {
                    CExpr::Ctor(0, ok_fields)
                };
                join_arms.push(CExpr::Ctor(1, vec![ok_payload]));
                join_arms.push(CExpr::Ctor(0, vec![CExpr::ForeignCall(Vec::new())]));
                let joined = CExpr::Seq(vec![scope], Box::new(CExpr::Join(join_arms)));
                apply_excess(joined, args)
            }
            other => match conc_kind_of(*other) {
                Some(kind) => apply_excess(CExpr::ConcPrim(kind), args),
                None => CExpr::Seq(args, Box::new(CExpr::Triv)),
            },
        },
        PrimOp::Slots {
            op: SlotOp::RunMut,
            ..
        } => {
            if args.is_empty() {
                eta_pad_prim(prim, args, 1, st)
            } else {
                let f = args.remove(0);
                apply_excess(CExpr::ForceThunk(Box::new(f)), args)
            }
        }
        PrimOp::Heap { op, .. } => match op {
            HeapOp::With | HeapOp::In => {
                if args.len() < 2 {
                    return eta_pad_prim(prim, args, 2, st);
                }
                let head = args.remove(0);
                let thunk = args.remove(0);
                apply_excess(
                    CExpr::Seq(vec![head], Box::new(CExpr::ForceThunk(Box::new(thunk)))),
                    args,
                )
            }
            HeapOp::TryWith => {
                if args.len() < 4 {
                    return eta_pad_prim(prim, args, 4, st);
                }
                let spec = args.remove(0);
                let thunk = args.remove(0);
                let on_ok = args.remove(0);
                let on_err = args.remove(0);
                let res = CExpr::ForceThunk(Box::new(thunk));
                let joined = CExpr::Join(vec![
                    CExpr::App(Box::new(on_ok), vec![res]),
                    CExpr::App(Box::new(on_err), vec![CExpr::Triv]),
                ]);
                apply_excess(CExpr::Seq(vec![spec], Box::new(joined)), args)
            }
            HeapOp::Measure => {
                if args.len() < 3 {
                    return eta_pad_prim(prim, args, 3, st);
                }
                let spec = args.remove(0);
                let thunk = args.remove(0);
                let on_res = args.remove(0);
                let res = CExpr::ForceThunk(Box::new(thunk));
                let call = CExpr::App(
                    Box::new(on_res),
                    vec![res, CExpr::Triv, CExpr::Triv, CExpr::Triv, CExpr::Triv],
                );
                apply_excess(CExpr::Seq(vec![spec], Box::new(call)), args)
            }
            HeapOp::Open | HeapOp::Use => {
                if args.len() < 3 {
                    return eta_pad_prim(prim, args, 3, st);
                }
                let spec = args.remove(0);
                let wrap = args.remove(0);
                let body = args.remove(0);
                let handle = CExpr::App(Box::new(wrap), vec![CExpr::Triv]);
                let call = CExpr::App(Box::new(body), vec![handle]);
                apply_excess(CExpr::Seq(vec![spec], Box::new(call)), args)
            }
            HeapOp::Loop => {
                if args.len() < 3 {
                    return eta_pad_prim(prim, args, 3, st);
                }
                let spec = args.remove(0);
                let init = args.remove(0);
                let step = args.remove(0);
                let call = CExpr::App(Box::new(step), vec![init]);
                apply_excess(CExpr::Seq(vec![spec], Box::new(call)), args)
            }
            _ => CExpr::ForeignCall(args),
        },
        PrimOp::Platform(PlatformOp::ArenaEscapeRun) => {
            if args.len() < 5 {
                return eta_pad_prim(prim, args, 5, st);
            }
            let bytes = args.remove(0);
            let body = args.remove(0);
            let on_ok = args.remove(0);
            let on_err = args.remove(0);
            let on_abort = args.remove(0);
            let bv = st.fresh_var();
            let res = CExpr::App(Box::new(body), vec![CExpr::Var(bv)]);
            let joined = CExpr::Join(vec![
                CExpr::App(Box::new(on_ok), vec![res]),
                CExpr::App(Box::new(on_err), vec![CExpr::ForeignCall(Vec::new())]),
                CExpr::App(Box::new(on_abort), vec![CExpr::Triv]),
            ]);
            CExpr::Let(bv, Box::new(bytes), Box::new(apply_excess(joined, args)))
        }
        PrimOp::Platform(PlatformOp::ArenaEscapeAbort) => CExpr::ForeignCall(args),
        PrimOp::ArrayCompute { op, .. } => match op {
            ArrayComputeOp::TabulateU8
            | ArrayComputeOp::TabulateI32
            | ArrayComputeOp::TabulateU32
            | ArrayComputeOp::TabulateF32
            | ArrayComputeOp::TabulateF64 => {
                if args.len() < 2 {
                    return eta_pad_prim(prim, args, 2, st);
                }
                let len = args.remove(0);
                let f = args.remove(0);
                let call = CExpr::App(Box::new(f), vec![CExpr::ForeignCall(Vec::new())]);
                let mut fargs = vec![len, call];
                fargs.extend(args);
                CExpr::ForeignCall(fargs)
            }
            ArrayComputeOp::MapU8
            | ArrayComputeOp::MapI32
            | ArrayComputeOp::MapU32
            | ArrayComputeOp::MapF32
            | ArrayComputeOp::MapF64
            | ArrayComputeOp::FilterPackedI32 => {
                if args.len() < 2 {
                    return eta_pad_prim(prim, args, 2, st);
                }
                let f = args.remove(0);
                let arr = args.remove(0);
                let call = CExpr::App(Box::new(f), vec![CExpr::ForeignCall(Vec::new())]);
                let mut fargs = vec![arr, call];
                fargs.extend(args);
                CExpr::ForeignCall(fargs)
            }
            ArrayComputeOp::ZipWithI32 | ArrayComputeOp::ZipWithF32 => {
                if args.len() < 3 {
                    return eta_pad_prim(prim, args, 3, st);
                }
                let f = args.remove(0);
                let a = args.remove(0);
                let b = args.remove(0);
                let call = CExpr::App(
                    Box::new(f),
                    vec![CExpr::ForeignCall(Vec::new()), CExpr::ForeignCall(Vec::new())],
                );
                let mut fargs = vec![a, b, call];
                fargs.extend(args);
                CExpr::ForeignCall(fargs)
            }
            ArrayComputeOp::FoldlI32 | ArrayComputeOp::FoldlF32 => {
                if args.len() < 3 {
                    return eta_pad_prim(prim, args, 3, st);
                }
                let f = args.remove(0);
                let init = args.remove(0);
                let arr = args.remove(0);
                let call = CExpr::App(Box::new(f), vec![init, CExpr::ForeignCall(Vec::new())]);
                let mut fargs = vec![arr, call];
                fargs.extend(args);
                CExpr::ForeignCall(fargs)
            }
            _ => CExpr::ForeignCall(args),
        },
        PrimOp::Ad { .. } => {
            if args.len() < 3 {
                return eta_pad_prim(prim, args, 3, st);
            }
            let f = args.remove(0);
            let x = args.remove(0);
            let y = args.remove(0);
            let primal = CExpr::App(Box::new(f), vec![x]);
            let tangent = CExpr::ForeignCall(vec![y]);
            apply_excess(CExpr::Ctor(0, vec![primal, tangent]), args)
        }
        PrimOp::Slots { .. }
        | PrimOp::Managed { .. }
        | PrimOp::Array { .. }
        | PrimOp::Stm { .. }
        | PrimOp::MVar { .. }
        | PrimOp::Atomic(_)
        | PrimOp::RwLock { .. }
        | PrimOp::Channel { .. }
        | PrimOp::Select(_)
        | PrimOp::Value(_) => CExpr::ForeignCall(args),
        _ => CExpr::Seq(args, Box::new(CExpr::Triv)),
    }
}

fn lower_ecore_expr(
    e: &ECore,
    st: &mut LowerState,
    supplied_dicts: &HashMap<LocalId, DictActual>,
    ctor_repr_of: &dyn Fn(&str) -> CtorFlowRepr,
    zonk_ty: &dyn Fn(&Ty) -> Ty,
) -> CExpr {
    match e {
        ECore::At(_, inner)
        | ECore::WithRepr { body: inner, .. }
        | ECore::LitFold { body: inner, .. }
        | ECore::EffCheck(inner, _)
        | ECore::PolyIntro { body: inner, .. }
        | ECore::BoxClear(inner, _) => {
            lower_ecore_expr(inner, st, supplied_dicts, ctor_repr_of, zonk_ty)
        }
        ECore::Var(l) => match (st.vars.get(l).copied(), supplied_dicts.get(l)) {
            (Some(vid), Some(DictActual::Opaque(cls))) => {
                CExpr::Join(vec![CExpr::Var(vid), CExpr::OpaqueDict(cls.clone())])
            }
            (Some(vid), _) => CExpr::Var(vid),
            (None, Some(actual)) => lower_dict_actual(actual, st),
            (None, None) => CExpr::Triv,
        },
        ECore::Global(gid, _) => CExpr::Fn(gid.to_string()),
        ECore::Foreign(_) => CExpr::ForeignCall(Vec::new()),
        ECore::Ctor(gid, _) => build_ctor_ref(ctor_repr_of(gid.as_str()), st),
        ECore::Prim(p) => lower_prim_ref(p, st),
        ECore::MkClos { fn_id, env } => CExpr::MkClos(
            fn_id.to_string(),
            env.iter()
                .map(|a| lower_ecore_expr(a, st, supplied_dicts, ctor_repr_of, zonk_ty))
                .collect(),
        ),
        ECore::InstDict(inst, subs, _, _) => CExpr::Dict {
            inst: inst.to_string(),
            subs: subs
                .iter()
                .map(|s| lower_ecore_expr(s, st, supplied_dicts, ctor_repr_of, zonk_ty))
                .collect(),
        },
        ECore::DictProj(d, slot, _, _) => CExpr::DictProj(
            Box::new(lower_ecore_expr(d, st, supplied_dicts, ctor_repr_of, zonk_ty)),
            *slot as u16,
        ),
        ECore::Proj(inner, field, _, _) => CExpr::Proj(
            Box::new(lower_ecore_expr(inner, st, supplied_dicts, ctor_repr_of, zonk_ty)),
            None,
            field.slot as u16,
        ),
        ECore::App(_, _) => {
            let (head, raw_args) = flatten_ecore_app(e);
            let args: Vec<CExpr> = raw_args
                .iter()
                .map(|a| lower_ecore_expr(a, st, supplied_dicts, ctor_repr_of, zonk_ty))
                .collect();
            match head {
                ECore::Prim(p) => lower_prim_app(p, args, st),
                ECore::Foreign(_) => CExpr::ForeignCall(args),
                ECore::Global(gid, _)
                    if gid.as_str().starts_with("$poly_niche_scrut$") && args.len() == 1 =>
                {
                    args.into_iter().next().unwrap()
                }
                ECore::Ctor(gid, _) => build_ctor_app(ctor_repr_of(gid.as_str()), args, st),
                _ => CExpr::App(
                    Box::new(lower_ecore_expr(head, st, supplied_dicts, ctor_repr_of, zonk_ty)),
                    args,
                ),
            }
        }
        ECore::Let(l, rhs, rest) => {
            let lrhs = lower_ecore_expr(rhs, st, supplied_dicts, ctor_repr_of, zonk_ty);
            let vid = st.fresh_var();
            let prev = st.vars.insert(*l, vid);
            let lrest = lower_ecore_expr(rest, st, supplied_dicts, ctor_repr_of, zonk_ty);
            if let Some(p) = prev {
                st.vars.insert(*l, p);
            } else {
                st.vars.remove(l);
            }
            CExpr::Let(vid, Box::new(lrhs), Box::new(lrest))
        }
        ECore::If(c, t, f) => {
            let lc = lower_ecore_expr(c, st, supplied_dicts, ctor_repr_of, zonk_ty);
            let lt = lower_ecore_expr(&t.body, st, supplied_dicts, ctor_repr_of, zonk_ty);
            let lf = lower_ecore_expr(&f.body, st, supplied_dicts, ctor_repr_of, zonk_ty);
            CExpr::Seq(vec![lc], Box::new(CExpr::Join(vec![lt, lf])))
        }
        ECore::Case { scrut, alts } => {
            let ls = lower_ecore_expr(scrut, st, supplied_dicts, ctor_repr_of, zonk_ty);
            let sv = st.fresh_var();
            let mut arms = Vec::with_capacity(alts.len());
            for alt in alts {
                match &alt.pat {
                    crate::core::CPat::Wild => {
                        arms.push(lower_ecore_expr(
                            &alt.body,
                            st,
                            supplied_dicts,
                            ctor_repr_of,
                            zonk_ty,
                        ));
                    }
                    crate::core::CPat::Var(l, _) => {
                        let prev = st.vars.insert(*l, sv);
                        arms.push(lower_ecore_expr(
                            &alt.body,
                            st,
                            supplied_dicts,
                            ctor_repr_of,
                            zonk_ty,
                        ));
                        if let Some(p) = prev {
                            st.vars.insert(*l, p);
                        } else {
                            st.vars.remove(l);
                        }
                    }
                    crate::core::CPat::Con { tag, fields, .. } => {
                        let mut saved = Vec::with_capacity(fields.len());
                        let mut binders = Vec::with_capacity(fields.len());
                        for &fl in fields {
                            let fv = st.fresh_var();
                            saved.push((fl, st.vars.insert(fl, fv)));
                            binders.push(fv);
                        }
                        let mut body = lower_ecore_expr(
                            &alt.body,
                            st,
                            supplied_dicts,
                            ctor_repr_of,
                            zonk_ty,
                        );
                        for (slot, fv) in binders.into_iter().enumerate().rev() {
                            body = CExpr::Let(
                                fv,
                                Box::new(CExpr::Proj(
                                    Box::new(CExpr::Var(sv)),
                                    Some(*tag as u16),
                                    slot as u16,
                                )),
                                Box::new(body),
                            );
                        }
                        for (fl, prev) in saved {
                            if let Some(p) = prev {
                                st.vars.insert(fl, p);
                            } else {
                                st.vars.remove(&fl);
                            }
                        }
                        arms.push(body);
                    }
                }
            }
            CExpr::Let(sv, Box::new(ls), Box::new(CExpr::Join(arms)))
        }
        ECore::Join { id, params, body, rest } => {
            let jid = st.join_id(id.0 as u32);
            let lrest = lower_ecore_expr(rest, st, supplied_dicts, ctor_repr_of, zonk_ty);
            let mut saved = Vec::with_capacity(params.len());
            let mut lparams = Vec::with_capacity(params.len());
            for &(p, _) in params {
                let pv = st.fresh_var();
                saved.push((p, st.vars.insert(p, pv)));
                lparams.push(pv);
            }
            let lbody = lower_ecore_expr(body, st, supplied_dicts, ctor_repr_of, zonk_ty);
            for (p, prev) in saved {
                if let Some(prev_id) = prev {
                    st.vars.insert(p, prev_id);
                } else {
                    st.vars.remove(&p);
                }
            }
            CExpr::JoinPoint {
                id: jid,
                params: lparams,
                body: Box::new(lbody),
                rest: Box::new(lrest),
            }
        }
        ECore::Jump { id, args } => {
            let jid = st.join_id(id.0 as u32);
            let largs = args
                .iter()
                .map(|a| lower_ecore_expr(a, st, supplied_dicts, ctor_repr_of, zonk_ty))
                .collect();
            CExpr::Jump(jid, largs)
        }
        ECore::BoxAlloc | ECore::LazyAlloc => CExpr::CellAlloc(st.fresh_cell()),
        ECore::BoxInit(cell_l, val, _) | ECore::LazyInit(cell_l, val) => {
            let lv = lower_ecore_expr(val, st, supplied_dicts, ctor_repr_of, zonk_ty);
            if let Some(&cv) = st.vars.get(cell_l) {
                CExpr::CellInit(cv, Box::new(lv))
            } else {
                lv
            }
        }
        ECore::RefSet(cell_l, val, _) => {
            let lv = lower_ecore_expr(val, st, supplied_dicts, ctor_repr_of, zonk_ty);
            if let Some(&cv) = st.vars.get(cell_l) {
                CExpr::Seq(vec![CExpr::CellInit(cv, Box::new(lv))], Box::new(CExpr::Triv))
            } else {
                CExpr::Seq(vec![lv], Box::new(CExpr::Triv))
            }
        }
        ECore::BoxGet(inner, _) => CExpr::CellRead(
            Box::new(lower_ecore_expr(inner, st, supplied_dicts, ctor_repr_of, zonk_ty)),
            false,
        ),
        ECore::Demand(inner, _) => CExpr::CellRead(
            Box::new(lower_ecore_expr(inner, st, supplied_dicts, ctor_repr_of, zonk_ty)),
            true,
        ),
        ECore::HandleEvidence {
            label,
            abort_mask,
            capture_mask,
            handler,
            body,
            ..
        } => {
            let site = st.fresh_cell();
            let lh = lower_ecore_expr(handler, st, supplied_dicts, ctor_repr_of, zonk_ty);
            let lb = lower_ecore_expr(body, st, supplied_dicts, ctor_repr_of, zonk_ty);
            CExpr::Handle {
                site,
                label: eff_label_key(label, zonk_ty),
                abort_lo: *abort_mask as u32,
                abort_hi: (*abort_mask >> 32) as u32,
                capture_lo: *capture_mask as u32,
                capture_hi: (*capture_mask >> 32) as u32,
                handler: Box::new(lh),
                body: Box::new(lb),
            }
        }
        ECore::Perform { label, slot, args, .. } => CExpr::Perform {
            label: eff_label_key(label, zonk_ty),
            slot: *slot as u16,
            args: args
                .iter()
                .map(|a| lower_ecore_expr(a, st, supplied_dicts, ctor_repr_of, zonk_ty))
                .collect(),
        },
        ECore::Quote { holes, body, .. } => {
            let lholes: Vec<CExpr> = holes
                .iter()
                .map(|h| lower_ecore_expr(h, st, supplied_dicts, ctor_repr_of, zonk_ty))
                .collect();
            let hole_vars: Vec<u32> = (0..lholes.len()).map(|_| st.fresh_var()).collect();
            st.quote_holes.push(hole_vars.clone());
            let mut lbody = lower_ecore_expr(body, st, supplied_dicts, ctor_repr_of, zonk_ty);
            st.quote_holes.pop();
            if !hole_vars.is_empty()
                && (hole_vars.iter().any(|&hv| !free_in(&lbody, hv))
                    || expr_contains_hoisted_unit(&lbody))
            {
                lbody = CExpr::Seq(
                    vec![CExpr::ForeignCall(
                        hole_vars.iter().map(|&hv| CExpr::Var(hv)).collect(),
                    )],
                    Box::new(lbody),
                );
            }
            let p = st.fresh_var();
            let mut res = CExpr::Lam {
                params: vec![p],
                body: Box::new(lbody),
            };
            for (hv, lh) in hole_vars.into_iter().zip(lholes).rev() {
                res = CExpr::Let(hv, Box::new(lh), Box::new(res));
            }
            res
        }
        ECore::QuoteHole(idx) => {
            if let Some(&hv) = st.quote_holes.last().and_then(|hs| hs.get(*idx)) {
                CExpr::ForceThunk(Box::new(CExpr::Var(hv)))
            } else {
                CExpr::ForceThunk(Box::new(CExpr::ForeignCall(Vec::new())))
            }
        }
        ECore::DeclsQuote { holes, .. } => {
            if holes.is_empty() {
                CExpr::Triv
            } else {
                CExpr::Seq(
                    holes
                        .iter()
                        .map(|h| lower_ecore_expr(h, st, supplied_dicts, ctor_repr_of, zonk_ty))
                        .collect(),
                    Box::new(CExpr::Triv),
                )
            }
        }
        _ => CExpr::Triv,
    }
}

pub(crate) fn lower_ecore_fn(
    param_ids: &[LocalId],
    suspended: bool,
    body: &ECore,
    supplied_dicts: &HashMap<LocalId, DictActual>,
    ctor_repr_of: &dyn Fn(&str) -> CtorFlowRepr,
    zonk_ty: &dyn Fn(&Ty) -> Ty,
) -> CFn {
    let mut st = LowerState::new(param_ids);
    let lowered = lower_ecore_expr(body, &mut st, supplied_dicts, ctor_repr_of, zonk_ty);
    let arity = param_ids.len() as u16;
    let mut locals = Vec::new();
    let lifted = lift_lams_to_locals(simplify_and_normalize(arity, lowered), &mut locals);
    CFn {
        arity,
        suspended,
        locals,
        body: simplify_and_normalize(arity, lifted),
    }
}

fn lower_core_expr(
    e: &Core,
    st: &mut LowerState,
    ctor_repr_of: &dyn Fn(&str) -> CtorFlowRepr,
) -> CExpr {
    match e {
        Core::Dup(_, _, inner)
        | Core::Drop(_, _, inner)
        | Core::BoxClear(inner, _) => lower_core_expr(inner, st, ctor_repr_of),
        Core::Release(rel) => lower_core_expr(&rel.body, st, ctor_repr_of),
        Core::Var(l) => st.vars.get(l).copied().map_or(CExpr::Triv, CExpr::Var),
        Core::Global(gid, _) => CExpr::Fn(gid.to_string()),
        Core::Foreign(_) => CExpr::ForeignCall(Vec::new()),
        Core::Ctor(gid, _) => build_ctor_ref(ctor_repr_of(gid.as_str()), st),
        Core::Prim(p) => lower_prim_ref(p, st),
        Core::Lam { fn_id, env, .. } => CExpr::MkClos(
            fn_id.to_string(),
            env.iter().map(|a| lower_core_expr(a, st, ctor_repr_of)).collect(),
        ),
        Core::InstDict(inst, subs, _) => CExpr::Dict {
            inst: inst.to_string(),
            subs: subs.iter().map(|s| lower_core_expr(s, st, ctor_repr_of)).collect(),
        },
        Core::DictProj(d, slot, _, _) => {
            CExpr::DictProj(Box::new(lower_core_expr(d, st, ctor_repr_of)), *slot as u16)
        }
        Core::Proj(inner, field) => CExpr::Proj(
            Box::new(lower_core_expr(inner, st, ctor_repr_of)),
            None,
            field.slot as u16,
        ),
        Core::Reuse { ctor, args, .. } => {
            let largs: Vec<CExpr> = args.iter().map(|a| lower_core_expr(a, st, ctor_repr_of)).collect();
            build_ctor_app(ctor_repr_of(ctor.as_str()), largs, st)
        }
        Core::App(_, _) => {
            let (head, raw_args) = flatten_core_app(e);
            let args: Vec<CExpr> = raw_args
                .iter()
                .map(|a| lower_core_expr(a, st, ctor_repr_of))
                .collect();
            match head {
                Core::Prim(p) => lower_prim_app(p, args, st),
                Core::Foreign(_) => CExpr::ForeignCall(args),
                Core::Global(gid, _)
                    if gid.as_str().starts_with("$poly_niche_scrut$") && args.len() == 1 =>
                {
                    args.into_iter().next().unwrap()
                }
                Core::Ctor(gid, _) => build_ctor_app(ctor_repr_of(gid.as_str()), args, st),
                _ => CExpr::App(Box::new(lower_core_expr(head, st, ctor_repr_of)), args),
            }
        }
        Core::Let(l, _, rhs, rest) => {
            let lrhs = lower_core_expr(rhs, st, ctor_repr_of);
            let vid = st.fresh_var();
            let prev = st.vars.insert(*l, vid);
            let lrest = lower_core_expr(rest, st, ctor_repr_of);
            if let Some(p) = prev {
                st.vars.insert(*l, p);
            } else {
                st.vars.remove(l);
            }
            CExpr::Let(vid, Box::new(lrhs), Box::new(lrest))
        }
        Core::If(c, t, f) => CExpr::Seq(
            vec![lower_core_expr(c, st, ctor_repr_of)],
            Box::new(CExpr::Join(vec![
                lower_core_expr(&t.body, st, ctor_repr_of),
                lower_core_expr(&f.body, st, ctor_repr_of),
            ])),
        ),
        Core::Case { scrut, alts } => {
            let ls = lower_core_expr(scrut, st, ctor_repr_of);
            let sv = st.fresh_var();
            let mut arms = Vec::with_capacity(alts.len());
            for alt in alts {
                match &alt.pat {
                    crate::core::CPat::Wild => {
                        arms.push(lower_core_expr(&alt.body, st, ctor_repr_of));
                    }
                    crate::core::CPat::Var(l, _) => {
                        let prev = st.vars.insert(*l, sv);
                        arms.push(lower_core_expr(&alt.body, st, ctor_repr_of));
                        if let Some(p) = prev {
                            st.vars.insert(*l, p);
                        } else {
                            st.vars.remove(l);
                        }
                    }
                    crate::core::CPat::Con { tag, fields, .. } => {
                        let mut saved = Vec::with_capacity(fields.len());
                        let mut binders = Vec::with_capacity(fields.len());
                        for &fl in fields {
                            let fv = st.fresh_var();
                            saved.push((fl, st.vars.insert(fl, fv)));
                            binders.push(fv);
                        }
                        let mut body = lower_core_expr(&alt.body, st, ctor_repr_of);
                        for (slot, fv) in binders.into_iter().enumerate().rev() {
                            body = CExpr::Let(
                                fv,
                                Box::new(CExpr::Proj(
                                    Box::new(CExpr::Var(sv)),
                                    Some(*tag as u16),
                                    slot as u16,
                                )),
                                Box::new(body),
                            );
                        }
                        for (fl, prev) in saved {
                            if let Some(p) = prev {
                                st.vars.insert(fl, p);
                            } else {
                                st.vars.remove(&fl);
                            }
                        }
                        arms.push(body);
                    }
                }
            }
            CExpr::Let(sv, Box::new(ls), Box::new(CExpr::Join(arms)))
        }
        Core::Join { id, params, body, rest } => {
            let jid = st.join_id(id.0 as u32);
            let lrest = lower_core_expr(rest, st, ctor_repr_of);
            let mut saved = Vec::with_capacity(params.len());
            let mut lparams = Vec::with_capacity(params.len());
            for (p, _) in params {
                let pv = st.fresh_var();
                saved.push((*p, st.vars.insert(*p, pv)));
                lparams.push(pv);
            }
            let lbody = lower_core_expr(body, st, ctor_repr_of);
            for (p, prev) in saved {
                if let Some(prev_id) = prev {
                    st.vars.insert(p, prev_id);
                } else {
                    st.vars.remove(&p);
                }
            }
            CExpr::JoinPoint {
                id: jid,
                params: lparams,
                body: Box::new(lbody),
                rest: Box::new(lrest),
            }
        }
        Core::Jump { id, args } => {
            let jid = st.join_id(id.0 as u32);
            CExpr::Jump(jid, args.iter().map(|a| lower_core_expr(a, st, ctor_repr_of)).collect())
        }
        Core::BoxAlloc | Core::LazyAlloc => CExpr::CellAlloc(st.fresh_cell()),
        Core::BoxInit(cell_l, val, _) | Core::LazyInit(cell_l, val) => {
            let lv = lower_core_expr(val, st, ctor_repr_of);
            if let Some(&cv) = st.vars.get(cell_l) {
                CExpr::CellInit(cv, Box::new(lv))
            } else {
                lv
            }
        }
        Core::RefSet(cell_l, val, _) => {
            let lv = lower_core_expr(val, st, ctor_repr_of);
            if let Some(&cv) = st.vars.get(cell_l) {
                CExpr::Seq(vec![CExpr::CellInit(cv, Box::new(lv))], Box::new(CExpr::Triv))
            } else {
                CExpr::Seq(vec![lv], Box::new(CExpr::Triv))
            }
        }
        Core::BoxGet(inner, _) => CExpr::CellRead(Box::new(lower_core_expr(inner, st, ctor_repr_of)), false),
        Core::Demand(inner, _) => CExpr::CellRead(Box::new(lower_core_expr(inner, st, ctor_repr_of)), true),
        Core::ClosureIs { closure, .. } | Core::ClosureEnv { closure, .. } => {
            CExpr::Seq(vec![lower_core_expr(closure, st, ctor_repr_of)], Box::new(CExpr::Triv))
        }
        Core::Quote { holes, body, .. } => {
            let lholes: Vec<CExpr> = holes
                .iter()
                .map(|h| lower_core_expr(h, st, ctor_repr_of))
                .collect();
            if let Some(b) = body {
                let hole_vars: Vec<u32> = (0..lholes.len()).map(|_| st.fresh_var()).collect();
                st.quote_holes.push(hole_vars.clone());
                let mut lbody = lower_core_expr(b, st, ctor_repr_of);
                st.quote_holes.pop();
                if !hole_vars.is_empty()
                    && (hole_vars.iter().any(|&hv| !free_in(&lbody, hv))
                        || expr_contains_hoisted_unit(&lbody))
                {
                    lbody = CExpr::Seq(
                        vec![CExpr::ForeignCall(
                            hole_vars.iter().map(|&hv| CExpr::Var(hv)).collect(),
                        )],
                        Box::new(lbody),
                    );
                }
                let p = st.fresh_var();
                let mut res = CExpr::Lam {
                    params: vec![p],
                    body: Box::new(lbody),
                };
                for (hv, lh) in hole_vars.into_iter().zip(lholes).rev() {
                    res = CExpr::Let(hv, Box::new(lh), Box::new(res));
                }
                res
            } else {
                CExpr::ForeignCall(lholes)
            }
        }
        Core::SpliceVal(idx) => {
            if let Some(&hv) = st.quote_holes.last().and_then(|hs| hs.get(*idx)) {
                CExpr::ForceThunk(Box::new(CExpr::Var(hv)))
            } else {
                CExpr::ForceThunk(Box::new(CExpr::ForeignCall(Vec::new())))
            }
        }
        Core::DeclsQuote { holes, .. } => {
            if holes.is_empty() {
                CExpr::Triv
            } else {
                CExpr::Seq(
                    holes
                        .iter()
                        .map(|h| lower_core_expr(h, st, ctor_repr_of))
                        .collect(),
                    Box::new(CExpr::Triv),
                )
            }
        }
        _ => CExpr::Triv,
    }
}

pub(crate) fn lower_core_fn(
    fn_def: &FnDef,
    suspended: bool,
    ctor_repr_of: &dyn Fn(&str) -> CtorFlowRepr,
) -> CFn {
    let param_ids: Vec<LocalId> = (0..fn_def.params.len()).map(LocalId).collect();
    if let Some((tag, _)) = fn_def.ctor {
        let mut st = LowerState::new(&param_ids);
        let args: Vec<CExpr> = (0..fn_def.params.len() as u32).map(CExpr::Var).collect();
        let repr = match ctor_repr_of(fn_def.id.as_str()) {
            CtorFlowRepr::Unknown => CtorFlowRepr::Normal {
                tag: tag as u16,
                arity: fn_def.params.len() as u16,
            },
            r => r,
        };
        let lowered = build_ctor_app(repr, args, &mut st);
        let arity = param_ids.len() as u16;
        let mut locals = Vec::new();
        let lifted = lift_lams_to_locals(simplify_and_normalize(arity, lowered), &mut locals);
        return CFn {
            arity,
            suspended,
            locals,
            body: simplify_and_normalize(arity, lifted),
        };
    }
    if let Some(ref op) = fn_def.prim {
        let mut st = LowerState::new(&param_ids);
        let args: Vec<CExpr> = (0..fn_def.params.len() as u32).map(CExpr::Var).collect();
        let lowered = lower_prim_app(op, args, &mut st);
        let arity = fn_def.params.len() as u16;
        let mut locals = Vec::new();
        let lifted = lift_lams_to_locals(simplify_and_normalize(arity, lowered), &mut locals);
        return CFn {
            arity,
            suspended,
            locals,
            body: simplify_and_normalize(arity, lifted),
        };
    }
    let mut st = LowerState::new(&param_ids);
    let lowered = lower_core_expr(&fn_def.body, &mut st, ctor_repr_of);
    let arity = param_ids.len() as u16;
    let mut locals = Vec::new();
    let lifted = lift_lams_to_locals(simplify_and_normalize(arity, lowered), &mut locals);
    CFn {
        arity,
        suspended,
        locals,
        body: simplify_and_normalize(arity, lifted),
    }
}

// ---------------------------------------------------------------------------
// Simplification, Alpha-Normalization, Inert Pruning, Self-Contained Bundling
// ---------------------------------------------------------------------------

fn max_var_id(e: &CExpr) -> u32 {
    match e {
        CExpr::Var(v) => *v,
        CExpr::CellInit(c, v) => (*c).max(max_var_id(v)),
        CExpr::InConc(_, x)
        | CExpr::ForceThunk(x)
        | CExpr::ForceErased(x)
        | CExpr::DictProj(x, _)
        | CExpr::Proj(x, ..)
        | CExpr::CellRead(x, _) => max_var_id(x),
        CExpr::Lam { params, body } => params
            .iter()
            .copied()
            .fold(max_var_id(body), u32::max),
        CExpr::MkClos(_, xs)
        | CExpr::MkLocalClos(_, xs)
        | CExpr::Dict { subs: xs, .. }
        | CExpr::LocalDict(_, xs)
        | CExpr::Ctor(_, xs)
        | CExpr::Join(xs)
        | CExpr::ForeignCall(xs)
        | CExpr::Perform { args: xs, .. } => xs.iter().map(max_var_id).max().unwrap_or(0),
        CExpr::Jump(id, xs) => xs.iter().map(max_var_id).fold(*id, u32::max),
        CExpr::App(h, xs) => xs.iter().map(max_var_id).fold(max_var_id(h), u32::max),
        CExpr::Seq(es, r) => es.iter().map(max_var_id).fold(max_var_id(r), u32::max),
        CExpr::Let(v, r, b) => (*v).max(max_var_id(r)).max(max_var_id(b)),
        CExpr::JoinPoint { id, params, body, rest } => params
            .iter()
            .copied()
            .fold((*id).max(max_var_id(body)).max(max_var_id(rest)), u32::max),
        CExpr::Handle { handler, body, .. } => max_var_id(handler).max(max_var_id(body)),
        _ => 0,
    }
}

fn node_count(e: &CExpr) -> usize {
    match e {
        CExpr::Triv
        | CExpr::Var(_)
        | CExpr::Fn(_)
        | CExpr::LocalUnit(_)
        | CExpr::Div(_)
        | CExpr::ConcPrim(_)
        | CExpr::OpaqueDict(_)
        | CExpr::CtorFn(..)
        | CExpr::CellAlloc(_) => 1,
        CExpr::InConc(_, inner)
        | CExpr::ForceThunk(inner)
        | CExpr::ForceErased(inner)
        | CExpr::DictProj(inner, _)
        | CExpr::Proj(inner, ..)
        | CExpr::CellRead(inner, _)
        | CExpr::CellInit(_, inner) => 1 + node_count(inner),
        CExpr::Lam { params, body } => 1 + params.len() + node_count(body),
        CExpr::MkClos(_, xs)
        | CExpr::MkLocalClos(_, xs)
        | CExpr::Dict { subs: xs, .. }
        | CExpr::LocalDict(_, xs)
        | CExpr::Ctor(_, xs)
        | CExpr::Join(xs)
        | CExpr::Jump(_, xs)
        | CExpr::ForeignCall(xs)
        | CExpr::Perform { args: xs, .. } => 1 + xs.iter().map(node_count).sum::<usize>(),
        CExpr::App(h, args) => 1 + node_count(h) + args.iter().map(node_count).sum::<usize>(),
        CExpr::Seq(es, r) => 1 + node_count(r) + es.iter().map(node_count).sum::<usize>(),
        CExpr::Let(_, r, b) => 1 + node_count(r) + node_count(b),
        CExpr::JoinPoint { params, body, rest, .. } => {
            1 + params.len() + node_count(body) + node_count(rest)
        }
        CExpr::Handle { handler, body, .. } => 1 + node_count(handler) + node_count(body),
    }
}

fn is_cbv_pure_effect(e: &CExpr) -> bool {
    match e {
        CExpr::Triv
        | CExpr::Var(_)
        | CExpr::ConcPrim(_)
        | CExpr::OpaqueDict(_)
        | CExpr::CtorFn(..)
        | CExpr::Lam { .. } => true,
        CExpr::MkClos(_, xs)
        | CExpr::MkLocalClos(_, xs)
        | CExpr::Dict { subs: xs, .. }
        | CExpr::LocalDict(_, xs)
        | CExpr::Ctor(_, xs) => {
            xs.iter().all(is_cbv_pure_effect)
        }
        CExpr::Proj(inner, ..) => matches!(&**inner, CExpr::Var(_)) || is_cbv_pure_effect(inner),
        _ => false,
    }
}

fn is_eta_pure_head(e: &CExpr) -> bool {
    matches!(
        e,
        CExpr::Var(_)
            | CExpr::Fn(_)
            | CExpr::LocalUnit(_)
            | CExpr::ConcPrim(_)
            | CExpr::CtorFn(..)
    )
}

fn has_cell_ops(e: &CExpr) -> bool {
    match e {
        CExpr::CellAlloc(_) | CExpr::CellInit(..) => true,
        CExpr::InConc(_, x)
        | CExpr::ForceThunk(x)
        | CExpr::ForceErased(x)
        | CExpr::DictProj(x, _)
        | CExpr::Proj(x, ..)
        | CExpr::CellRead(x, _)
        | CExpr::Lam { body: x, .. } => has_cell_ops(x),
        CExpr::MkClos(_, xs)
        | CExpr::MkLocalClos(_, xs)
        | CExpr::Dict { subs: xs, .. }
        | CExpr::LocalDict(_, xs)
        | CExpr::Ctor(_, xs)
        | CExpr::Join(xs)
        | CExpr::Jump(_, xs)
        | CExpr::ForeignCall(xs)
        | CExpr::Perform { args: xs, .. } => xs.iter().any(has_cell_ops),
        CExpr::App(h, xs) => has_cell_ops(h) || xs.iter().any(has_cell_ops),
        CExpr::Seq(es, r) => has_cell_ops(r) || es.iter().any(has_cell_ops),
        CExpr::Let(_, r, b) => has_cell_ops(r) || has_cell_ops(b),
        CExpr::JoinPoint { body, rest, .. } => has_cell_ops(body) || has_cell_ops(rest),
        CExpr::Handle { handler, body, .. } => has_cell_ops(handler) || has_cell_ops(body),
        _ => false,
    }
}

fn expr_contains_hoisted_unit(e: &CExpr) -> bool {
    match e {
        CExpr::MkClos(..) | CExpr::Dict { .. } => true,
        CExpr::InConc(_, x)
        | CExpr::ForceThunk(x)
        | CExpr::ForceErased(x)
        | CExpr::DictProj(x, _)
        | CExpr::Proj(x, ..)
        | CExpr::CellRead(x, _)
        | CExpr::CellInit(_, x)
        | CExpr::Lam { body: x, .. } => expr_contains_hoisted_unit(x),
        CExpr::MkLocalClos(_, xs)
        | CExpr::LocalDict(_, xs)
        | CExpr::Ctor(_, xs)
        | CExpr::Join(xs)
        | CExpr::Jump(_, xs)
        | CExpr::ForeignCall(xs)
        | CExpr::Perform { args: xs, .. } => xs.iter().any(expr_contains_hoisted_unit),
        CExpr::App(h, xs) => {
            expr_contains_hoisted_unit(h) || xs.iter().any(expr_contains_hoisted_unit)
        }
        CExpr::Seq(es, r) => {
            expr_contains_hoisted_unit(r) || es.iter().any(expr_contains_hoisted_unit)
        }
        CExpr::Let(_, r, b) => expr_contains_hoisted_unit(r) || expr_contains_hoisted_unit(b),
        CExpr::JoinPoint { body, rest, .. } => {
            expr_contains_hoisted_unit(body) || expr_contains_hoisted_unit(rest)
        }
        CExpr::Handle { handler, body, .. } => {
            expr_contains_hoisted_unit(handler) || expr_contains_hoisted_unit(body)
        }
        _ => false,
    }
}

fn is_effect_barrier(e: &CExpr) -> bool {
    match e {
        CExpr::CellAlloc(_)
        | CExpr::CellInit(..)
        | CExpr::Div(_)
        | CExpr::Handle { .. }
        | CExpr::Perform { .. }
        | CExpr::ForeignCall(_)
        | CExpr::InConc(..) => true,
        CExpr::ForceThunk(x)
        | CExpr::ForceErased(x)
        | CExpr::DictProj(x, _)
        | CExpr::Proj(x, ..)
        | CExpr::CellRead(x, _)
        | CExpr::Lam { body: x, .. } => is_effect_barrier(x),
        CExpr::MkClos(_, xs)
        | CExpr::MkLocalClos(_, xs)
        | CExpr::Dict { subs: xs, .. }
        | CExpr::LocalDict(_, xs)
        | CExpr::Ctor(_, xs)
        | CExpr::Join(xs)
        | CExpr::Jump(_, xs) => xs.iter().any(is_effect_barrier),
        CExpr::App(h, xs) => is_effect_barrier(h) || xs.iter().any(is_effect_barrier),
        CExpr::Seq(es, r) => is_effect_barrier(r) || es.iter().any(is_effect_barrier),
        CExpr::Let(_, r, b) => is_effect_barrier(r) || is_effect_barrier(b),
        CExpr::JoinPoint { body, rest, .. } => is_effect_barrier(body) || is_effect_barrier(rest),
        _ => false,
    }
}

fn free_in(e: &CExpr, target: u32) -> bool {
    match e {
        CExpr::Var(v) => *v == target,
        CExpr::CellInit(c, v) => *c == target || free_in(v, target),
        CExpr::InConc(_, x)
        | CExpr::ForceThunk(x)
        | CExpr::ForceErased(x)
        | CExpr::DictProj(x, _)
        | CExpr::Proj(x, ..)
        | CExpr::CellRead(x, _) => free_in(x, target),
        CExpr::Lam { params, body } => !params.contains(&target) && free_in(body, target),
        CExpr::MkClos(_, xs)
        | CExpr::MkLocalClos(_, xs)
        | CExpr::Dict { subs: xs, .. }
        | CExpr::LocalDict(_, xs)
        | CExpr::Ctor(_, xs)
        | CExpr::Join(xs)
        | CExpr::Jump(_, xs)
        | CExpr::ForeignCall(xs)
        | CExpr::Perform { args: xs, .. } => xs.iter().any(|x| free_in(x, target)),
        CExpr::App(h, xs) => free_in(h, target) || xs.iter().any(|x| free_in(x, target)),
        CExpr::Seq(es, r) => free_in(r, target) || es.iter().any(|x| free_in(x, target)),
        CExpr::Let(v, r, b) => free_in(r, target) || (*v != target && free_in(b, target)),
        CExpr::JoinPoint { params, body, rest, .. } => {
            free_in(rest, target) || (!params.contains(&target) && free_in(body, target))
        }
        CExpr::Handle { handler, body, .. } => free_in(handler, target) || free_in(body, target),
        _ => false,
    }
}

fn var_use_stats(e: &CExpr, target: u32, under_lam_or_join: bool) -> (usize, bool, bool) {
    match e {
        CExpr::Var(v) if *v == target => (1, under_lam_or_join, false),
        CExpr::CellInit(c, v) => {
            let (n, u, mut ci) = var_use_stats(v, target, under_lam_or_join);
            if *c == target {
                ci = true;
            }
            (n + usize::from(*c == target), u, ci)
        }
        CExpr::InConc(_, x) => var_use_stats(x, target, true),
        CExpr::ForceThunk(x)
        | CExpr::ForceErased(x)
        | CExpr::DictProj(x, _)
        | CExpr::Proj(x, ..)
        | CExpr::CellRead(x, _) => var_use_stats(x, target, under_lam_or_join),
        CExpr::Lam { params, body } => {
            if params.contains(&target) {
                (0, false, false)
            } else {
                var_use_stats(body, target, true)
            }
        }
        CExpr::MkClos(_, xs)
        | CExpr::MkLocalClos(_, xs)
        | CExpr::Dict { subs: xs, .. }
        | CExpr::LocalDict(_, xs)
        | CExpr::Ctor(_, xs)
        | CExpr::Join(xs)
        | CExpr::Jump(_, xs)
        | CExpr::ForeignCall(xs)
        | CExpr::Perform { args: xs, .. } => xs.iter().fold((0, false, false), |(n, u, ci), x| {
            let (nx, ux, cix) = var_use_stats(x, target, under_lam_or_join);
            (n + nx, u || ux, ci || cix)
        }),
        CExpr::Handle { handler, body, .. } => {
            let (n1, u1, c1) = var_use_stats(handler, target, under_lam_or_join);
            let (n2, u2, c2) = var_use_stats(body, target, true);
            (n1 + n2, u1 || u2, c1 || c2)
        }
        CExpr::App(h, xs) => {
            let (mut n, mut u, mut ci) = var_use_stats(h, target, under_lam_or_join);
            for x in xs {
                let (nx, ux, cix) = var_use_stats(x, target, under_lam_or_join);
                n += nx;
                u |= ux;
                ci |= cix;
            }
            (n, u, ci)
        }
        CExpr::Seq(es, r) => {
            let (mut n, mut u, mut ci) = var_use_stats(r, target, under_lam_or_join);
            for x in es {
                let (nx, ux, cix) = var_use_stats(x, target, under_lam_or_join);
                n += nx;
                u |= ux;
                ci |= cix;
            }
            (n, u, ci)
        }
        CExpr::Let(v, r, b) => {
            let (mut n, mut u, mut ci) = var_use_stats(r, target, under_lam_or_join);
            if *v != target {
                let (nb, ub, cib) = var_use_stats(b, target, under_lam_or_join);
                n += nb;
                u |= ub;
                ci |= cib;
            }
            (n, u, ci)
        }
        CExpr::JoinPoint { params, body, rest, .. } => {
            let (mut n, mut u, mut ci) = var_use_stats(rest, target, under_lam_or_join);
            if !params.contains(&target) {
                let (nb, ub, cib) = var_use_stats(body, target, true);
                n += nb;
                u |= ub;
                ci |= cib;
            }
            (n, u, ci)
        }
        _ => (0, false, false),
    }
}

fn rename_vars_in(e: CExpr, ren: &HashMap<u32, u32>) -> CExpr {
    if ren.is_empty() {
        return e;
    }
    match e {
        CExpr::Var(v) => CExpr::Var(*ren.get(&v).unwrap_or(&v)),
        CExpr::Lam { params, body } => {
            let mut inner = ren.clone();
            for p in &params {
                inner.remove(p);
            }
            CExpr::Lam {
                params,
                body: Box::new(rename_vars_in(*body, &inner)),
            }
        }
        CExpr::Let(v, r, b) => {
            let r = rename_vars_in(*r, ren);
            let mut inner = ren.clone();
            inner.remove(&v);
            CExpr::Let(v, Box::new(r), Box::new(rename_vars_in(*b, &inner)))
        }
        CExpr::JoinPoint { id, params, body, rest } => {
            let rest = rename_vars_in(*rest, ren);
            let mut inner = ren.clone();
            for p in &params {
                inner.remove(p);
            }
            CExpr::JoinPoint {
                id,
                params,
                body: Box::new(rename_vars_in(*body, &inner)),
                rest: Box::new(rest),
            }
        }
        CExpr::CellInit(c, v) => {
            let c = *ren.get(&c).unwrap_or(&c);
            CExpr::CellInit(c, Box::new(rename_vars_in(*v, ren)))
        }
        CExpr::InConc(k, x) => CExpr::InConc(k, Box::new(rename_vars_in(*x, ren))),
        CExpr::ForceThunk(x) => CExpr::ForceThunk(Box::new(rename_vars_in(*x, ren))),
        CExpr::ForceErased(x) => CExpr::ForceErased(Box::new(rename_vars_in(*x, ren))),
        CExpr::DictProj(x, s) => CExpr::DictProj(Box::new(rename_vars_in(*x, ren)), s),
        CExpr::Proj(x, t, s) => CExpr::Proj(Box::new(rename_vars_in(*x, ren)), t, s),
        CExpr::CellRead(x, d) => CExpr::CellRead(Box::new(rename_vars_in(*x, ren)), d),
        CExpr::MkClos(id, xs) => {
            CExpr::MkClos(id, xs.into_iter().map(|x| rename_vars_in(x, ren)).collect())
        }
        CExpr::MkLocalClos(id, xs) => {
            CExpr::MkLocalClos(id, xs.into_iter().map(|x| rename_vars_in(x, ren)).collect())
        }
        CExpr::Dict { inst, subs } => CExpr::Dict {
            inst,
            subs: subs.into_iter().map(|x| rename_vars_in(x, ren)).collect(),
        },
        CExpr::LocalDict(id, subs) => {
            CExpr::LocalDict(id, subs.into_iter().map(|x| rename_vars_in(x, ren)).collect())
        }
        CExpr::Ctor(t, xs) => CExpr::Ctor(t, xs.into_iter().map(|x| rename_vars_in(x, ren)).collect()),
        CExpr::Join(xs) => CExpr::Join(xs.into_iter().map(|x| rename_vars_in(x, ren)).collect()),
        CExpr::Jump(id, xs) => {
            CExpr::Jump(id, xs.into_iter().map(|x| rename_vars_in(x, ren)).collect())
        }
        CExpr::ForeignCall(xs) => {
            CExpr::ForeignCall(xs.into_iter().map(|x| rename_vars_in(x, ren)).collect())
        }
        CExpr::Perform { label, slot, args } => CExpr::Perform {
            label,
            slot,
            args: args.into_iter().map(|x| rename_vars_in(x, ren)).collect(),
        },
        CExpr::Handle {
            site,
            label,
            abort_lo,
            abort_hi,
            capture_lo,
            capture_hi,
            handler,
            body,
        } => CExpr::Handle {
            site,
            label,
            abort_lo,
            abort_hi,
            capture_lo,
            capture_hi,
            handler: Box::new(rename_vars_in(*handler, ren)),
            body: Box::new(rename_vars_in(*body, ren)),
        },
        CExpr::App(h, xs) => CExpr::App(
            Box::new(rename_vars_in(*h, ren)),
            xs.into_iter().map(|x| rename_vars_in(x, ren)).collect(),
        ),
        CExpr::Seq(es, r) => CExpr::Seq(
            es.into_iter().map(|x| rename_vars_in(x, ren)).collect(),
            Box::new(rename_vars_in(*r, ren)),
        ),
        other => other,
    }
}

fn subst_var_cap_avoid(
    e: CExpr,
    from: u32,
    to: &CExpr,
    to_frees: &HashSet<u32>,
    next_fresh: &mut u32,
) -> CExpr {
    match e {
        CExpr::Var(v) if v == from => to.clone(),
        CExpr::Lam { params, body } => {
            if params.contains(&from) {
                CExpr::Lam { params, body }
            } else {
                let mut ren = HashMap::new();
                let new_params: Vec<u32> = params
                    .into_iter()
                    .map(|p| {
                        if to_frees.contains(&p) {
                            let fv = *next_fresh;
                            *next_fresh += 1;
                            ren.insert(p, fv);
                            fv
                        } else {
                            p
                        }
                    })
                    .collect();
                let renamed = rename_vars_in(*body, &ren);
                CExpr::Lam {
                    params: new_params,
                    body: Box::new(subst_var_cap_avoid(renamed, from, to, to_frees, next_fresh)),
                }
            }
        }
        CExpr::Let(v, r, b) => {
            let r = subst_var_cap_avoid(*r, from, to, to_frees, next_fresh);
            if v == from {
                CExpr::Let(v, Box::new(r), b)
            } else if to_frees.contains(&v) {
                let fv = *next_fresh;
                *next_fresh += 1;
                let mut ren = HashMap::new();
                ren.insert(v, fv);
                let b = rename_vars_in(*b, &ren);
                CExpr::Let(
                    fv,
                    Box::new(r),
                    Box::new(subst_var_cap_avoid(b, from, to, to_frees, next_fresh)),
                )
            } else {
                CExpr::Let(
                    v,
                    Box::new(r),
                    Box::new(subst_var_cap_avoid(*b, from, to, to_frees, next_fresh)),
                )
            }
        }
        CExpr::JoinPoint { id, params, body, rest } => {
            let rest = subst_var_cap_avoid(*rest, from, to, to_frees, next_fresh);
            let body = if params.contains(&from) {
                *body
            } else {
                let mut ren = HashMap::new();
                let new_params: Vec<u32> = params
                    .iter()
                    .map(|&p| {
                        if to_frees.contains(&p) {
                            let fv = *next_fresh;
                            *next_fresh += 1;
                            ren.insert(p, fv);
                            fv
                        } else {
                            p
                        }
                    })
                    .collect();
                let renamed = rename_vars_in(*body, &ren);
                return CExpr::JoinPoint {
                    id,
                    params: new_params,
                    body: Box::new(subst_var_cap_avoid(renamed, from, to, to_frees, next_fresh)),
                    rest: Box::new(rest),
                };
            };
            CExpr::JoinPoint {
                id,
                params,
                body: Box::new(body),
                rest: Box::new(rest),
            }
        }
        CExpr::InConc(k, x) => {
            CExpr::InConc(k, Box::new(subst_var_cap_avoid(*x, from, to, to_frees, next_fresh)))
        }
        CExpr::ForceThunk(x) => {
            CExpr::ForceThunk(Box::new(subst_var_cap_avoid(*x, from, to, to_frees, next_fresh)))
        }
        CExpr::ForceErased(x) => {
            CExpr::ForceErased(Box::new(subst_var_cap_avoid(*x, from, to, to_frees, next_fresh)))
        }
        CExpr::DictProj(x, s) => {
            CExpr::DictProj(Box::new(subst_var_cap_avoid(*x, from, to, to_frees, next_fresh)), s)
        }
        CExpr::Proj(x, t, s) => {
            CExpr::Proj(Box::new(subst_var_cap_avoid(*x, from, to, to_frees, next_fresh)), t, s)
        }
        CExpr::CellRead(x, d) => {
            CExpr::CellRead(Box::new(subst_var_cap_avoid(*x, from, to, to_frees, next_fresh)), d)
        }
        CExpr::CellInit(c, v) => {
            let c = if c == from {
                match to {
                    CExpr::Var(nv) => *nv,
                    _ => c,
                }
            } else {
                c
            };
            CExpr::CellInit(c, Box::new(subst_var_cap_avoid(*v, from, to, to_frees, next_fresh)))
        }
        CExpr::MkClos(id, xs) => CExpr::MkClos(
            id,
            xs.into_iter()
                .map(|x| subst_var_cap_avoid(x, from, to, to_frees, next_fresh))
                .collect(),
        ),
        CExpr::MkLocalClos(id, xs) => CExpr::MkLocalClos(
            id,
            xs.into_iter()
                .map(|x| subst_var_cap_avoid(x, from, to, to_frees, next_fresh))
                .collect(),
        ),
        CExpr::Dict { inst, subs } => CExpr::Dict {
            inst,
            subs: subs
                .into_iter()
                .map(|x| subst_var_cap_avoid(x, from, to, to_frees, next_fresh))
                .collect(),
        },
        CExpr::LocalDict(id, subs) => CExpr::LocalDict(
            id,
            subs.into_iter()
                .map(|x| subst_var_cap_avoid(x, from, to, to_frees, next_fresh))
                .collect(),
        ),
        CExpr::Ctor(t, xs) => CExpr::Ctor(
            t,
            xs.into_iter()
                .map(|x| subst_var_cap_avoid(x, from, to, to_frees, next_fresh))
                .collect(),
        ),
        CExpr::Join(xs) => CExpr::Join(
            xs.into_iter()
                .map(|x| subst_var_cap_avoid(x, from, to, to_frees, next_fresh))
                .collect(),
        ),
        CExpr::Jump(id, xs) => CExpr::Jump(
            id,
            xs.into_iter()
                .map(|x| subst_var_cap_avoid(x, from, to, to_frees, next_fresh))
                .collect(),
        ),
        CExpr::ForeignCall(xs) => CExpr::ForeignCall(
            xs.into_iter()
                .map(|x| subst_var_cap_avoid(x, from, to, to_frees, next_fresh))
                .collect(),
        ),
        CExpr::Perform { label, slot, args } => CExpr::Perform {
            label,
            slot,
            args: args
                .into_iter()
                .map(|x| subst_var_cap_avoid(x, from, to, to_frees, next_fresh))
                .collect(),
        },
        CExpr::Handle {
            site,
            label,
            abort_lo,
            abort_hi,
            capture_lo,
            capture_hi,
            handler,
            body,
        } => CExpr::Handle {
            site,
            label,
            abort_lo,
            abort_hi,
            capture_lo,
            capture_hi,
            handler: Box::new(subst_var_cap_avoid(*handler, from, to, to_frees, next_fresh)),
            body: Box::new(subst_var_cap_avoid(*body, from, to, to_frees, next_fresh)),
        },
        CExpr::App(h, xs) => CExpr::App(
            Box::new(subst_var_cap_avoid(*h, from, to, to_frees, next_fresh)),
            xs.into_iter()
                .map(|x| subst_var_cap_avoid(x, from, to, to_frees, next_fresh))
                .collect(),
        ),
        CExpr::Seq(es, r) => CExpr::Seq(
            es.into_iter()
                .map(|x| subst_var_cap_avoid(x, from, to, to_frees, next_fresh))
                .collect(),
            Box::new(subst_var_cap_avoid(*r, from, to, to_frees, next_fresh)),
        ),
        other => other,
    }
}

fn subst_var(e: CExpr, from: u32, to: &CExpr) -> CExpr {
    let mut fv_list = Vec::new();
    free_vars_ordered(to, &HashSet::new(), &mut fv_list);
    let to_frees: HashSet<u32> = fv_list.into_iter().collect();
    let mut next_fresh = max_var_id(&e).max(max_var_id(to)).max(from) + 1;
    subst_var_cap_avoid(e, from, to, &to_frees, &mut next_fresh)
}

pub(crate) fn simplify_expr(e: CExpr) -> CExpr {
    match e {
        CExpr::InConc(k, x) => CExpr::InConc(k, Box::new(simplify_expr(*x))),
        CExpr::ForceThunk(x) => match simplify_expr(*x) {
            CExpr::Triv => CExpr::Triv,
            other => CExpr::ForceThunk(Box::new(other)),
        },
        CExpr::ForceErased(x) => match simplify_expr(*x) {
            CExpr::Triv => CExpr::Triv,
            other => CExpr::ForceErased(Box::new(other)),
        },
        CExpr::DictProj(d, s) => CExpr::DictProj(Box::new(simplify_expr(*d)), s),
        CExpr::Proj(inner, t, s) => match simplify_expr(*inner) {
            CExpr::Triv => CExpr::Triv,
            CExpr::Ctor(ct, mut fields) if t.is_none_or(|want| want == ct) && usize::from(s) < fields.len() => {
                let picked = fields.remove(usize::from(s));
                simplify_expr(CExpr::Seq(fields, Box::new(picked)))
            }
            other => CExpr::Proj(Box::new(other), t, s),
        },
        CExpr::MkClos(id, xs) => CExpr::MkClos(id, xs.into_iter().map(simplify_expr).collect()),
        CExpr::MkLocalClos(id, xs) => {
            CExpr::MkLocalClos(id, xs.into_iter().map(simplify_expr).collect())
        }
        CExpr::Dict { inst, subs } => CExpr::Dict {
            inst,
            subs: subs.into_iter().map(simplify_expr).collect(),
        },
        CExpr::LocalDict(id, subs) => {
            CExpr::LocalDict(id, subs.into_iter().map(simplify_expr).collect())
        }
        CExpr::Ctor(t, xs) => CExpr::Ctor(t, xs.into_iter().map(simplify_expr).collect()),
        CExpr::CellInit(c, v) => CExpr::CellInit(c, Box::new(simplify_expr(*v))),
        CExpr::CellRead(x, d) => CExpr::CellRead(Box::new(simplify_expr(*x)), d),
        CExpr::Lam { params, body } => {
            let body = simplify_expr(*body);
            if let CExpr::App(ref head, ref args) = body {
                if params.len() == args.len()
                    && !params.is_empty()
                    && params.iter().zip(args).all(|(p, a)| matches!(a, CExpr::Var(v) if v == p))
                    && is_eta_pure_head(head)
                    && params.iter().all(|p| !free_in(head, *p))
                {
                    return (**head).clone();
                }
            }
            CExpr::Lam {
                params,
                body: Box::new(body),
            }
        }
        CExpr::App(head, args) => {
            let head = simplify_expr(*head);
            let args: Vec<CExpr> = args.into_iter().map(simplify_expr).collect();
            if args.is_empty() {
                return head;
            }
            match head {
                CExpr::Triv => simplify_expr(CExpr::Seq(args, Box::new(CExpr::Triv))),
                CExpr::App(inner_h, mut inner_args) => {
                    inner_args.extend(args);
                    simplify_expr(CExpr::App(inner_h, inner_args))
                }
                CExpr::Lam { params, body } if args.len() >= params.len() => {
                    let take = params.len();
                    let mut rest_args = args;
                    let bound: Vec<CExpr> = rest_args.drain(..take).collect();
                    let mut cur = *body;
                    for (p, a) in params.into_iter().zip(bound).rev() {
                        cur = CExpr::Let(p, Box::new(a), Box::new(cur));
                    }
                    simplify_expr(apply_excess(cur, rest_args))
                }
                other => CExpr::App(Box::new(other), args),
            }
        }
        CExpr::Seq(effects, ret) => {
            let mut flat_effects = Vec::new();
            for e in effects {
                match simplify_expr(e) {
                    CExpr::Seq(mut sub, r) => {
                        flat_effects.append(&mut sub);
                        if !is_cbv_pure_effect(&r) {
                            flat_effects.push(*r);
                        }
                    }
                    other if is_cbv_pure_effect(&other) => {}
                    other => flat_effects.push(other),
                }
            }
            let mut ret = simplify_expr(*ret);
            if let CExpr::Seq(mut more, inner_ret) = ret {
                flat_effects.append(&mut more);
                ret = *inner_ret;
            }
            if flat_effects.is_empty() {
                ret
            } else {
                CExpr::Seq(flat_effects, Box::new(ret))
            }
        }
        CExpr::Join(arms) => {
            let mut flat = Vec::new();
            for arm in arms {
                match simplify_expr(arm) {
                    CExpr::Join(mut sub) => flat.append(&mut sub),
                    other => flat.push(other),
                }
            }
            let has_non_triv = flat.iter().any(|a| *a != CExpr::Triv);
            if has_non_triv {
                flat.retain(|a| *a != CExpr::Triv);
            }
            flat.sort();
            flat.dedup();
            match flat.len() {
                0 => CExpr::Triv,
                1 => flat.pop().unwrap(),
                _ => CExpr::Join(flat),
            }
        }
        CExpr::Let(v, rhs, body) => {
            let rhs = simplify_expr(*rhs);
            let body = simplify_expr(*body);
            let (uses, under_lam_join, cell_init) = var_use_stats(&body, v, false);
            if cell_init {
                if let CExpr::Var(w) = rhs {
                    return simplify_expr(subst_var(body, v, &CExpr::Var(w)));
                }
                return CExpr::Let(v, Box::new(rhs), Box::new(body));
            }
            if rhs == CExpr::Triv || matches!(rhs, CExpr::Var(_)) {
                return simplify_expr(subst_var(body, v, &rhs));
            }
            if uses == 0 {
                return simplify_expr(CExpr::Seq(vec![rhs], Box::new(body)));
            }
            if uses == 1 && !under_lam_join && !is_effect_barrier(&rhs) && node_count(&rhs) <= 24 {
                return simplify_expr(subst_var(body, v, &rhs));
            }
            CExpr::Let(v, Box::new(rhs), Box::new(body))
        }
        CExpr::JoinPoint { id, params, body, rest } => CExpr::JoinPoint {
            id,
            params,
            body: Box::new(simplify_expr(*body)),
            rest: Box::new(simplify_expr(*rest)),
        },
        CExpr::Jump(id, args) => {
            CExpr::Jump(id, args.into_iter().map(simplify_expr).collect())
        }
        CExpr::ForeignCall(args) => {
            CExpr::ForeignCall(args.into_iter().map(simplify_expr).collect())
        }
        CExpr::Perform { label, slot, args } => CExpr::Perform {
            label,
            slot,
            args: args.into_iter().map(simplify_expr).collect(),
        },
        CExpr::Handle {
            site,
            label,
            abort_lo,
            abort_hi,
            capture_lo,
            capture_hi,
            handler,
            body,
        } => CExpr::Handle {
            site,
            label,
            abort_lo,
            abort_hi,
            capture_lo,
            capture_hi,
            handler: Box::new(simplify_expr(*handler)),
            body: Box::new(simplify_expr(*body)),
        },
        other => other,
    }
}

struct NormState {
    vars: HashMap<u32, u32>,
    joins: HashMap<u32, u32>,
    next_var: u32,
    next_join: u32,
}

impl NormState {
    fn new(arity: u16) -> Self {
        let mut vars = HashMap::new();
        for i in 0..u32::from(arity) {
            vars.insert(i, i);
        }
        Self {
            vars,
            joins: HashMap::new(),
            next_var: u32::from(arity),
            next_join: 0,
        }
    }

    fn fresh_var(&mut self) -> u32 {
        let v = self.next_var;
        self.next_var += 1;
        v
    }

    fn fresh_join(&mut self) -> u32 {
        let id = self.next_join;
        self.next_join += 1;
        id
    }
}

fn alpha_norm_expr(e: CExpr, st: &mut NormState) -> CExpr {
    match e {
        CExpr::Var(v) => CExpr::Var(*st.vars.get(&v).unwrap_or(&v)),
        CExpr::InConc(k, x) => CExpr::InConc(k, Box::new(alpha_norm_expr(*x, st))),
        CExpr::ForceThunk(x) => CExpr::ForceThunk(Box::new(alpha_norm_expr(*x, st))),
        CExpr::ForceErased(x) => CExpr::ForceErased(Box::new(alpha_norm_expr(*x, st))),
        CExpr::DictProj(d, s) => CExpr::DictProj(Box::new(alpha_norm_expr(*d, st)), s),
        CExpr::Proj(x, t, s) => CExpr::Proj(Box::new(alpha_norm_expr(*x, st)), t, s),
        CExpr::CellRead(x, d) => CExpr::CellRead(Box::new(alpha_norm_expr(*x, st)), d),
        CExpr::CellInit(c, v) => {
            let nc = *st.vars.get(&c).unwrap_or(&c);
            CExpr::CellInit(nc, Box::new(alpha_norm_expr(*v, st)))
        }
        CExpr::MkClos(id, xs) => {
            CExpr::MkClos(id, xs.into_iter().map(|x| alpha_norm_expr(x, st)).collect())
        }
        CExpr::MkLocalClos(id, xs) => {
            CExpr::MkLocalClos(id, xs.into_iter().map(|x| alpha_norm_expr(x, st)).collect())
        }
        CExpr::Dict { inst, subs } => CExpr::Dict {
            inst,
            subs: subs.into_iter().map(|x| alpha_norm_expr(x, st)).collect(),
        },
        CExpr::LocalDict(id, subs) => {
            CExpr::LocalDict(id, subs.into_iter().map(|x| alpha_norm_expr(x, st)).collect())
        }
        CExpr::Ctor(t, xs) => CExpr::Ctor(t, xs.into_iter().map(|x| alpha_norm_expr(x, st)).collect()),
        CExpr::App(h, xs) => CExpr::App(
            Box::new(alpha_norm_expr(*h, st)),
            xs.into_iter().map(|x| alpha_norm_expr(x, st)).collect(),
        ),
        CExpr::Seq(es, r) => CExpr::Seq(
            es.into_iter().map(|x| alpha_norm_expr(x, st)).collect(),
            Box::new(alpha_norm_expr(*r, st)),
        ),
        CExpr::Join(arms) => {
            let mut norm_arms: Vec<CExpr> = arms.into_iter().map(|a| alpha_norm_expr(a, st)).collect();
            norm_arms.sort();
            norm_arms.dedup();
            CExpr::Join(norm_arms)
        }
        CExpr::Lam { params, body } => {
            let mut saved = Vec::with_capacity(params.len());
            let mut new_params = Vec::with_capacity(params.len());
            for p in params {
                let np = st.fresh_var();
                saved.push((p, st.vars.insert(p, np)));
                new_params.push(np);
            }
            let nb = alpha_norm_expr(*body, st);
            for (p, prev) in saved {
                if let Some(pv) = prev {
                    st.vars.insert(p, pv);
                } else {
                    st.vars.remove(&p);
                }
            }
            CExpr::Lam {
                params: new_params,
                body: Box::new(nb),
            }
        }
        CExpr::Let(v, rhs, body) => {
            let nr = alpha_norm_expr(*rhs, st);
            let nv = st.fresh_var();
            let prev = st.vars.insert(v, nv);
            let nb = alpha_norm_expr(*body, st);
            if let Some(pv) = prev {
                st.vars.insert(v, pv);
            } else {
                st.vars.remove(&v);
            }
            CExpr::Let(nv, Box::new(nr), Box::new(nb))
        }
        CExpr::JoinPoint { id, params, body, rest } => {
            let nj = st.fresh_join();
            let prev_j = st.joins.insert(id, nj);
            let nrest = alpha_norm_expr(*rest, st);
            let mut saved = Vec::with_capacity(params.len());
            let mut new_params = Vec::with_capacity(params.len());
            for p in params {
                let np = st.fresh_var();
                saved.push((p, st.vars.insert(p, np)));
                new_params.push(np);
            }
            let nbody = alpha_norm_expr(*body, st);
            for (p, prev) in saved {
                if let Some(pv) = prev {
                    st.vars.insert(p, pv);
                } else {
                    st.vars.remove(&p);
                }
            }
            if let Some(pj) = prev_j {
                st.joins.insert(id, pj);
            } else {
                st.joins.remove(&id);
            }
            CExpr::JoinPoint {
                id: nj,
                params: new_params,
                body: Box::new(nbody),
                rest: Box::new(nrest),
            }
        }
        CExpr::Jump(id, args) => {
            let nj = *st.joins.get(&id).unwrap_or(&id);
            CExpr::Jump(nj, args.into_iter().map(|x| alpha_norm_expr(x, st)).collect())
        }
        CExpr::ForeignCall(args) => {
            CExpr::ForeignCall(args.into_iter().map(|x| alpha_norm_expr(x, st)).collect())
        }
        CExpr::Perform { label, slot, args } => CExpr::Perform {
            label,
            slot,
            args: args.into_iter().map(|x| alpha_norm_expr(x, st)).collect(),
        },
        CExpr::Handle {
            site,
            label,
            abort_lo,
            abort_hi,
            capture_lo,
            capture_hi,
            handler,
            body,
        } => CExpr::Handle {
            site,
            label,
            abort_lo,
            abort_hi,
            capture_lo,
            capture_hi,
            handler: Box::new(alpha_norm_expr(*handler, st)),
            body: Box::new(alpha_norm_expr(*body, st)),
        },
        other => other,
    }
}

fn simplify_and_normalize(arity: u16, e: CExpr) -> CExpr {
    let s1 = simplify_expr(e);
    let mut st = NormState::new(arity);
    let n1 = alpha_norm_expr(s1, &mut st);
    simplify_expr(n1)
}

fn expr_is_inert_against(e: &CExpr, inert: &HashSet<String>) -> bool {
    match e {
        CExpr::Triv => true,
        CExpr::Fn(id) => inert.contains(id.as_str()),
        CExpr::App(head, args) => {
            matches!(&**head, CExpr::Fn(id) if inert.contains(id.as_str()))
                && args.iter().all(|a| expr_is_inert_against(a, inert))
        }
        CExpr::Ctor(_, args) => args.iter().all(|a| expr_is_inert_against(a, inert)),
        CExpr::Seq(es, r) => {
            es.iter().all(|x| expr_is_inert_against(x, inert)) && expr_is_inert_against(r, inert)
        }
        CExpr::Join(arms) => arms.iter().all(|x| expr_is_inert_against(x, inert)),
        _ => false,
    }
}

pub(crate) fn compute_inert_fns(
    fns: &HashMap<String, CFn>,
    uncancellable_div: &HashSet<String>,
) -> HashSet<String> {
    let mut inert = HashSet::new();
    let mut keys: Vec<&String> = fns.keys().collect();
    keys.sort();
    loop {
        let mut changed = false;
        for &id in &keys {
            if inert.contains(id.as_str()) || uncancellable_div.contains(id.as_str()) {
                continue;
            }
            let cfn = &fns[id];
            if cfn.suspended || !cfn.locals.is_empty() {
                continue;
            }
            if expr_is_inert_against(&cfn.body, &inert) {
                inert.insert(id.clone());
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    inert
}

fn prune_inert_in_expr(e: CExpr, inert: &HashSet<String>) -> CExpr {
    match e {
        CExpr::Fn(ref id) if inert.contains(id.as_str()) => CExpr::Triv,
        CExpr::App(head, args) => {
            let head = prune_inert_in_expr(*head, inert);
            let args: Vec<CExpr> = args.into_iter().map(|a| prune_inert_in_expr(a, inert)).collect();
            if head == CExpr::Triv {
                CExpr::Seq(args, Box::new(CExpr::Triv))
            } else {
                CExpr::App(Box::new(head), args)
            }
        }
        CExpr::InConc(k, x) => CExpr::InConc(k, Box::new(prune_inert_in_expr(*x, inert))),
        CExpr::ForceThunk(x) => CExpr::ForceThunk(Box::new(prune_inert_in_expr(*x, inert))),
        CExpr::ForceErased(x) => CExpr::ForceErased(Box::new(prune_inert_in_expr(*x, inert))),
        CExpr::DictProj(d, s) => CExpr::DictProj(Box::new(prune_inert_in_expr(*d, inert)), s),
        CExpr::Proj(x, t, s) => CExpr::Proj(Box::new(prune_inert_in_expr(*x, inert)), t, s),
        CExpr::CellInit(c, v) => CExpr::CellInit(c, Box::new(prune_inert_in_expr(*v, inert))),
        CExpr::CellRead(x, d) => CExpr::CellRead(Box::new(prune_inert_in_expr(*x, inert)), d),
        CExpr::MkClos(id, xs) => {
            if inert.contains(id.as_str()) {
                CExpr::Seq(
                    xs.into_iter().map(|x| prune_inert_in_expr(x, inert)).collect(),
                    Box::new(CExpr::Triv),
                )
            } else {
                CExpr::MkClos(id, xs.into_iter().map(|x| prune_inert_in_expr(x, inert)).collect())
            }
        }
        CExpr::MkLocalClos(id, xs) => {
            CExpr::MkLocalClos(id, xs.into_iter().map(|x| prune_inert_in_expr(x, inert)).collect())
        }
        CExpr::Lam { params, body } => CExpr::Lam {
            params,
            body: Box::new(prune_inert_in_expr(*body, inert)),
        },
        CExpr::Dict { inst, subs } => CExpr::Dict {
            inst,
            subs: subs.into_iter().map(|x| prune_inert_in_expr(x, inert)).collect(),
        },
        CExpr::LocalDict(id, subs) => CExpr::LocalDict(
            id,
            subs.into_iter().map(|x| prune_inert_in_expr(x, inert)).collect(),
        ),
        CExpr::Ctor(t, xs) => {
            CExpr::Ctor(t, xs.into_iter().map(|x| prune_inert_in_expr(x, inert)).collect())
        }
        CExpr::Seq(es, r) => CExpr::Seq(
            es.into_iter().map(|x| prune_inert_in_expr(x, inert)).collect(),
            Box::new(prune_inert_in_expr(*r, inert)),
        ),
        CExpr::Join(arms) => {
            CExpr::Join(arms.into_iter().map(|x| prune_inert_in_expr(x, inert)).collect())
        }
        CExpr::Let(v, r, b) => CExpr::Let(
            v,
            Box::new(prune_inert_in_expr(*r, inert)),
            Box::new(prune_inert_in_expr(*b, inert)),
        ),
        CExpr::JoinPoint { id, params, body, rest } => CExpr::JoinPoint {
            id,
            params,
            body: Box::new(prune_inert_in_expr(*body, inert)),
            rest: Box::new(prune_inert_in_expr(*rest, inert)),
        },
        CExpr::Jump(id, args) => {
            CExpr::Jump(id, args.into_iter().map(|x| prune_inert_in_expr(x, inert)).collect())
        }
        CExpr::ForeignCall(args) => {
            CExpr::ForeignCall(args.into_iter().map(|x| prune_inert_in_expr(x, inert)).collect())
        }
        CExpr::Perform { label, slot, args } => CExpr::Perform {
            label,
            slot,
            args: args.into_iter().map(|x| prune_inert_in_expr(x, inert)).collect(),
        },
        CExpr::Handle {
            site,
            label,
            abort_lo,
            abort_hi,
            capture_lo,
            capture_hi,
            handler,
            body,
        } => CExpr::Handle {
            site,
            label,
            abort_lo,
            abort_hi,
            capture_lo,
            capture_hi,
            handler: Box::new(prune_inert_in_expr(*handler, inert)),
            body: Box::new(prune_inert_in_expr(*body, inert)),
        },
        other => other,
    }
}

fn shift_expr_vars(
    e: CExpr,
    subst_prefix: &[CExpr],
    own_base: u32,
    next_tmp: &mut u32,
) -> CExpr {
    match e {
        CExpr::Var(v) => {
            if let Some(repl) = subst_prefix.get(v as usize) {
                repl.clone()
            } else {
                CExpr::Var(v + own_base)
            }
        }
        CExpr::CellInit(c, v) => {
            let sv = shift_expr_vars(*v, subst_prefix, own_base, next_tmp);
            match subst_prefix.get(c as usize) {
                Some(CExpr::Var(nv)) => CExpr::CellInit(*nv, Box::new(sv)),
                Some(repl) => {
                    let tmp = *next_tmp;
                    *next_tmp += 1;
                    CExpr::Let(tmp, Box::new(repl.clone()), Box::new(CExpr::CellInit(tmp, Box::new(sv))))
                }
                None => CExpr::CellInit(c + own_base, Box::new(sv)),
            }
        }
        CExpr::InConc(k, x) => {
            CExpr::InConc(k, Box::new(shift_expr_vars(*x, subst_prefix, own_base, next_tmp)))
        }
        CExpr::ForceThunk(x) => {
            CExpr::ForceThunk(Box::new(shift_expr_vars(*x, subst_prefix, own_base, next_tmp)))
        }
        CExpr::ForceErased(x) => {
            CExpr::ForceErased(Box::new(shift_expr_vars(*x, subst_prefix, own_base, next_tmp)))
        }
        CExpr::DictProj(d, s) => {
            CExpr::DictProj(Box::new(shift_expr_vars(*d, subst_prefix, own_base, next_tmp)), s)
        }
        CExpr::Proj(x, t, s) => {
            CExpr::Proj(Box::new(shift_expr_vars(*x, subst_prefix, own_base, next_tmp)), t, s)
        }
        CExpr::CellRead(x, d) => {
            CExpr::CellRead(Box::new(shift_expr_vars(*x, subst_prefix, own_base, next_tmp)), d)
        }
        CExpr::MkClos(id, xs) => CExpr::MkClos(
            id,
            xs.into_iter()
                .map(|x| shift_expr_vars(x, subst_prefix, own_base, next_tmp))
                .collect(),
        ),
        CExpr::MkLocalClos(id, xs) => CExpr::MkLocalClos(
            id,
            xs.into_iter()
                .map(|x| shift_expr_vars(x, subst_prefix, own_base, next_tmp))
                .collect(),
        ),
        CExpr::Lam { params, body } => CExpr::Lam {
            params: params.into_iter().map(|p| p + own_base).collect(),
            body: Box::new(shift_expr_vars(*body, subst_prefix, own_base, next_tmp)),
        },
        CExpr::Dict { inst, subs } => CExpr::Dict {
            inst,
            subs: subs
                .into_iter()
                .map(|x| shift_expr_vars(x, subst_prefix, own_base, next_tmp))
                .collect(),
        },
        CExpr::LocalDict(id, subs) => CExpr::LocalDict(
            id,
            subs.into_iter()
                .map(|x| shift_expr_vars(x, subst_prefix, own_base, next_tmp))
                .collect(),
        ),
        CExpr::Ctor(t, xs) => CExpr::Ctor(
            t,
            xs.into_iter()
                .map(|x| shift_expr_vars(x, subst_prefix, own_base, next_tmp))
                .collect(),
        ),
        CExpr::App(h, xs) => CExpr::App(
            Box::new(shift_expr_vars(*h, subst_prefix, own_base, next_tmp)),
            xs.into_iter()
                .map(|x| shift_expr_vars(x, subst_prefix, own_base, next_tmp))
                .collect(),
        ),
        CExpr::Seq(es, r) => CExpr::Seq(
            es.into_iter()
                .map(|x| shift_expr_vars(x, subst_prefix, own_base, next_tmp))
                .collect(),
            Box::new(shift_expr_vars(*r, subst_prefix, own_base, next_tmp)),
        ),
        CExpr::Join(arms) => CExpr::Join(
            arms.into_iter()
                .map(|x| shift_expr_vars(x, subst_prefix, own_base, next_tmp))
                .collect(),
        ),
        CExpr::Let(v, r, b) => CExpr::Let(
            v + own_base,
            Box::new(shift_expr_vars(*r, subst_prefix, own_base, next_tmp)),
            Box::new(shift_expr_vars(*b, subst_prefix, own_base, next_tmp)),
        ),
        CExpr::JoinPoint { id, params, body, rest } => CExpr::JoinPoint {
            id: id + own_base,
            params: params.into_iter().map(|p| p + own_base).collect(),
            body: Box::new(shift_expr_vars(*body, subst_prefix, own_base, next_tmp)),
            rest: Box::new(shift_expr_vars(*rest, subst_prefix, own_base, next_tmp)),
        },
        CExpr::Jump(id, args) => CExpr::Jump(
            id + own_base,
            args.into_iter()
                .map(|x| shift_expr_vars(x, subst_prefix, own_base, next_tmp))
                .collect(),
        ),
        CExpr::ForeignCall(args) => CExpr::ForeignCall(
            args.into_iter()
                .map(|x| shift_expr_vars(x, subst_prefix, own_base, next_tmp))
                .collect(),
        ),
        CExpr::Perform { label, slot, args } => CExpr::Perform {
            label,
            slot,
            args: args
                .into_iter()
                .map(|x| shift_expr_vars(x, subst_prefix, own_base, next_tmp))
                .collect(),
        },
        CExpr::Handle {
            site,
            label,
            abort_lo,
            abort_hi,
            capture_lo,
            capture_hi,
            handler,
            body,
        } => CExpr::Handle {
            site,
            label,
            abort_lo,
            abort_hi,
            capture_lo,
            capture_hi,
            handler: Box::new(shift_expr_vars(*handler, subst_prefix, own_base, next_tmp)),
            body: Box::new(shift_expr_vars(*body, subst_prefix, own_base, next_tmp)),
        },
        other => other,
    }
}

fn free_vars_ordered(e: &CExpr, bound: &HashSet<u32>, out: &mut Vec<u32>) {
    match e {
        CExpr::Var(v) => {
            if !bound.contains(v) && !out.contains(v) {
                out.push(*v);
            }
        }
        CExpr::CellInit(c, v) => {
            if !bound.contains(c) && !out.contains(c) {
                out.push(*c);
            }
            free_vars_ordered(v, bound, out);
        }
        CExpr::InConc(_, x)
        | CExpr::ForceThunk(x)
        | CExpr::ForceErased(x)
        | CExpr::DictProj(x, _)
        | CExpr::Proj(x, ..)
        | CExpr::CellRead(x, _) => free_vars_ordered(x, bound, out),
        CExpr::MkClos(_, xs)
        | CExpr::MkLocalClos(_, xs)
        | CExpr::Dict { subs: xs, .. }
        | CExpr::LocalDict(_, xs)
        | CExpr::Ctor(_, xs)
        | CExpr::Join(xs)
        | CExpr::Jump(_, xs)
        | CExpr::ForeignCall(xs)
        | CExpr::Perform { args: xs, .. } => {
            for x in xs {
                free_vars_ordered(x, bound, out);
            }
        }
        CExpr::Handle { handler, body, .. } => {
            free_vars_ordered(handler, bound, out);
            free_vars_ordered(body, bound, out);
        }
        CExpr::App(h, xs) => {
            free_vars_ordered(h, bound, out);
            for x in xs {
                free_vars_ordered(x, bound, out);
            }
        }
        CExpr::Seq(es, r) => {
            for x in es {
                free_vars_ordered(x, bound, out);
            }
            free_vars_ordered(r, bound, out);
        }
        CExpr::Let(v, r, b) => {
            free_vars_ordered(r, bound, out);
            let mut nb = bound.clone();
            nb.insert(*v);
            free_vars_ordered(b, &nb, out);
        }
        CExpr::Lam { params, body } => {
            let mut nb = bound.clone();
            nb.extend(params.iter().copied());
            free_vars_ordered(body, &nb, out);
        }
        CExpr::JoinPoint { params, body, rest, .. } => {
            free_vars_ordered(rest, bound, out);
            let mut nb = bound.clone();
            nb.extend(params.iter().copied());
            free_vars_ordered(body, &nb, out);
        }
        _ => {}
    }
}

fn remap_expr_vars(e: CExpr, map: &HashMap<u32, CExpr>, own_base: u32) -> CExpr {
    match e {
        CExpr::Var(v) => map
            .get(&v)
            .cloned()
            .unwrap_or(CExpr::Var(v + own_base)),
        CExpr::CellInit(c, v) => {
            let nc = match map.get(&c) {
                Some(CExpr::Var(nv)) => *nv,
                _ => c + own_base,
            };
            CExpr::CellInit(nc, Box::new(remap_expr_vars(*v, map, own_base)))
        }
        CExpr::InConc(k, x) => {
            CExpr::InConc(k, Box::new(remap_expr_vars(*x, map, own_base)))
        }
        CExpr::ForceThunk(x) => {
            CExpr::ForceThunk(Box::new(remap_expr_vars(*x, map, own_base)))
        }
        CExpr::ForceErased(x) => {
            CExpr::ForceErased(Box::new(remap_expr_vars(*x, map, own_base)))
        }
        CExpr::DictProj(d, s) => {
            CExpr::DictProj(Box::new(remap_expr_vars(*d, map, own_base)), s)
        }
        CExpr::Proj(x, t, s) => {
            CExpr::Proj(Box::new(remap_expr_vars(*x, map, own_base)), t, s)
        }
        CExpr::CellRead(x, d) => {
            CExpr::CellRead(Box::new(remap_expr_vars(*x, map, own_base)), d)
        }
        CExpr::MkClos(id, xs) => CExpr::MkClos(
            id,
            xs.into_iter()
                .map(|x| remap_expr_vars(x, map, own_base))
                .collect(),
        ),
        CExpr::MkLocalClos(id, xs) => CExpr::MkLocalClos(
            id,
            xs.into_iter()
                .map(|x| remap_expr_vars(x, map, own_base))
                .collect(),
        ),
        CExpr::Lam { params, body } => {
            let mut inner_map = map.clone();
            let mut new_params = Vec::with_capacity(params.len());
            for p in params {
                let np = p + own_base;
                inner_map.insert(p, CExpr::Var(np));
                new_params.push(np);
            }
            CExpr::Lam {
                params: new_params,
                body: Box::new(remap_expr_vars(*body, &inner_map, own_base)),
            }
        }
        CExpr::Dict { inst, subs } => CExpr::Dict {
            inst,
            subs: subs
                .into_iter()
                .map(|x| remap_expr_vars(x, map, own_base))
                .collect(),
        },
        CExpr::LocalDict(id, subs) => CExpr::LocalDict(
            id,
            subs.into_iter()
                .map(|x| remap_expr_vars(x, map, own_base))
                .collect(),
        ),
        CExpr::Ctor(t, xs) => CExpr::Ctor(
            t,
            xs.into_iter()
                .map(|x| remap_expr_vars(x, map, own_base))
                .collect(),
        ),
        CExpr::App(h, xs) => CExpr::App(
            Box::new(remap_expr_vars(*h, map, own_base)),
            xs.into_iter()
                .map(|x| remap_expr_vars(x, map, own_base))
                .collect(),
        ),
        CExpr::Seq(es, r) => CExpr::Seq(
            es.into_iter()
                .map(|x| remap_expr_vars(x, map, own_base))
                .collect(),
            Box::new(remap_expr_vars(*r, map, own_base)),
        ),
        CExpr::Join(arms) => CExpr::Join(
            arms.into_iter()
                .map(|x| remap_expr_vars(x, map, own_base))
                .collect(),
        ),
        CExpr::Let(v, r, b) => {
            let r = remap_expr_vars(*r, map, own_base);
            let mut inner_map = map.clone();
            let nv = v + own_base;
            inner_map.insert(v, CExpr::Var(nv));
            CExpr::Let(nv, Box::new(r), Box::new(remap_expr_vars(*b, &inner_map, own_base)))
        }
        CExpr::JoinPoint { id, params, body, rest } => {
            let rest = remap_expr_vars(*rest, map, own_base);
            let mut inner_map = map.clone();
            let mut new_params = Vec::with_capacity(params.len());
            for p in params {
                let np = p + own_base;
                inner_map.insert(p, CExpr::Var(np));
                new_params.push(np);
            }
            let body = remap_expr_vars(*body, &inner_map, own_base);
            CExpr::JoinPoint {
                id,
                params: new_params,
                body: Box::new(body),
                rest: Box::new(rest),
            }
        }
        CExpr::Jump(id, args) => CExpr::Jump(
            id,
            args.into_iter()
                .map(|x| remap_expr_vars(x, map, own_base))
                .collect(),
        ),
        CExpr::ForeignCall(args) => CExpr::ForeignCall(
            args.into_iter()
                .map(|x| remap_expr_vars(x, map, own_base))
                .collect(),
        ),
        CExpr::Perform { label, slot, args } => CExpr::Perform {
            label,
            slot,
            args: args
                .into_iter()
                .map(|x| remap_expr_vars(x, map, own_base))
                .collect(),
        },
        CExpr::Handle {
            site,
            label,
            abort_lo,
            abort_hi,
            capture_lo,
            capture_hi,
            handler,
            body,
        } => CExpr::Handle {
            site,
            label,
            abort_lo,
            abort_hi,
            capture_lo,
            capture_hi,
            handler: Box::new(remap_expr_vars(*handler, map, own_base)),
            body: Box::new(remap_expr_vars(*body, map, own_base)),
        },
        other => other,
    }
}

fn lift_lams_to_locals(e: CExpr, locals: &mut Vec<CLocalFn>) -> CExpr {
    match e {
        CExpr::Lam { params, body } => {
            let lifted_body = lift_lams_to_locals(*body, locals);
            let bound: HashSet<u32> = params.iter().copied().collect();
            let mut free = Vec::new();
            free_vars_ordered(&lifted_body, &bound, &mut free);
            let env_len = free.len();
            let total_arity = env_len + params.len();
            let mut remap: HashMap<u32, CExpr> = HashMap::new();
            for (i, &fv) in free.iter().enumerate() {
                remap.insert(fv, CExpr::Var(i as u32));
            }
            for (i, &pv) in params.iter().enumerate() {
                remap.insert(pv, CExpr::Var((env_len + i) as u32));
            }
            let remapped = remap_expr_vars(lifted_body, &remap, total_arity as u32);
            let norm_body = simplify_and_normalize(total_arity as u16, remapped);
            let idx = locals.len() as u32;
            locals.push(CLocalFn {
                arity: total_arity as u16,
                suspended: false,
                body: norm_body,
            });
            CExpr::MkLocalClos(idx, free.into_iter().map(CExpr::Var).collect())
        }
        CExpr::InConc(k, x) => CExpr::InConc(k, Box::new(lift_lams_to_locals(*x, locals))),
        CExpr::ForceThunk(x) => CExpr::ForceThunk(Box::new(lift_lams_to_locals(*x, locals))),
        CExpr::ForceErased(x) => CExpr::ForceErased(Box::new(lift_lams_to_locals(*x, locals))),
        CExpr::DictProj(d, s) => CExpr::DictProj(Box::new(lift_lams_to_locals(*d, locals)), s),
        CExpr::Proj(x, t, s) => CExpr::Proj(Box::new(lift_lams_to_locals(*x, locals)), t, s),
        CExpr::CellInit(c, v) => CExpr::CellInit(c, Box::new(lift_lams_to_locals(*v, locals))),
        CExpr::CellRead(x, d) => CExpr::CellRead(Box::new(lift_lams_to_locals(*x, locals)), d),
        CExpr::MkClos(id, xs) => CExpr::MkClos(
            id,
            xs.into_iter()
                .map(|x| lift_lams_to_locals(x, locals))
                .collect(),
        ),
        CExpr::MkLocalClos(id, xs) => CExpr::MkLocalClos(
            id,
            xs.into_iter()
                .map(|x| lift_lams_to_locals(x, locals))
                .collect(),
        ),
        CExpr::Dict { inst, subs } => CExpr::Dict {
            inst,
            subs: subs
                .into_iter()
                .map(|x| lift_lams_to_locals(x, locals))
                .collect(),
        },
        CExpr::LocalDict(id, subs) => CExpr::LocalDict(
            id,
            subs.into_iter()
                .map(|x| lift_lams_to_locals(x, locals))
                .collect(),
        ),
        CExpr::Ctor(t, xs) => CExpr::Ctor(
            t,
            xs.into_iter()
                .map(|x| lift_lams_to_locals(x, locals))
                .collect(),
        ),
        CExpr::App(h, xs) => CExpr::App(
            Box::new(lift_lams_to_locals(*h, locals)),
            xs.into_iter()
                .map(|x| lift_lams_to_locals(x, locals))
                .collect(),
        ),
        CExpr::Seq(es, r) => CExpr::Seq(
            es.into_iter()
                .map(|x| lift_lams_to_locals(x, locals))
                .collect(),
            Box::new(lift_lams_to_locals(*r, locals)),
        ),
        CExpr::Join(arms) => CExpr::Join(
            arms.into_iter()
                .map(|x| lift_lams_to_locals(x, locals))
                .collect(),
        ),
        CExpr::Let(v, r, b) => CExpr::Let(
            v,
            Box::new(lift_lams_to_locals(*r, locals)),
            Box::new(lift_lams_to_locals(*b, locals)),
        ),
        CExpr::JoinPoint { id, params, body, rest } => CExpr::JoinPoint {
            id,
            params,
            body: Box::new(lift_lams_to_locals(*body, locals)),
            rest: Box::new(lift_lams_to_locals(*rest, locals)),
        },
        CExpr::Jump(id, args) => CExpr::Jump(
            id,
            args.into_iter()
                .map(|x| lift_lams_to_locals(x, locals))
                .collect(),
        ),
        CExpr::ForeignCall(args) => CExpr::ForeignCall(
            args.into_iter()
                .map(|x| lift_lams_to_locals(x, locals))
                .collect(),
        ),
        CExpr::Perform { label, slot, args } => CExpr::Perform {
            label,
            slot,
            args: args
                .into_iter()
                .map(|x| lift_lams_to_locals(x, locals))
                .collect(),
        },
        CExpr::Handle {
            site,
            label,
            abort_lo,
            abort_hi,
            capture_lo,
            capture_hi,
            handler,
            body,
        } => CExpr::Handle {
            site,
            label,
            abort_lo,
            abort_hi,
            capture_lo,
            capture_hi,
            handler: Box::new(lift_lams_to_locals(*handler, locals)),
            body: Box::new(lift_lams_to_locals(*body, locals)),
        },
        other => other,
    }
}

fn mentions_fn(e: &CExpr, target: &str) -> bool {
    match e {
        CExpr::Fn(id) | CExpr::Div(id) => id == target,
        CExpr::MkClos(id, xs) => id == target || xs.iter().any(|x| mentions_fn(x, target)),
        CExpr::InConc(_, x)
        | CExpr::ForceThunk(x)
        | CExpr::ForceErased(x)
        | CExpr::DictProj(x, _)
        | CExpr::Proj(x, ..)
        | CExpr::CellRead(x, _)
        | CExpr::CellInit(_, x)
        | CExpr::Lam { body: x, .. } => mentions_fn(x, target),
        CExpr::MkLocalClos(_, xs)
        | CExpr::Dict { subs: xs, .. }
        | CExpr::LocalDict(_, xs)
        | CExpr::Ctor(_, xs)
        | CExpr::Join(xs)
        | CExpr::Jump(_, xs)
        | CExpr::ForeignCall(xs)
        | CExpr::Perform { args: xs, .. } => xs.iter().any(|x| mentions_fn(x, target)),
        CExpr::App(h, xs) => mentions_fn(h, target) || xs.iter().any(|x| mentions_fn(x, target)),
        CExpr::Seq(es, r) => mentions_fn(r, target) || es.iter().any(|x| mentions_fn(x, target)),
        CExpr::Let(_, r, b) => mentions_fn(r, target) || mentions_fn(b, target),
        CExpr::JoinPoint { body, rest, .. } => mentions_fn(body, target) || mentions_fn(rest, target),
        CExpr::Handle { handler, body, .. } => {
            mentions_fn(handler, target) || mentions_fn(body, target)
        }
        _ => false,
    }
}

pub(crate) fn bundle_for_export(
    root_id: &str,
    fns: &HashMap<String, CFn>,
    owned_fns: &HashSet<String>,
    exported_ids: &HashSet<String>,
    uncancellable_div: &HashSet<String>,
    inert_fns: &HashSet<String>,
    local_inst_methods: &HashMap<String, Vec<String>>,
) -> Option<CFn> {
    if inert_fns.contains(root_id) {
        return None;
    }
    let root = fns.get(root_id)?;
    let mut locals: Vec<CLocalFn> = Vec::new();
    let mut bundled_map: HashMap<String, u32> = HashMap::new();
    let mut fwd_map: HashMap<String, u32> = HashMap::new();

    fn inline_small_closures(
        e: CExpr,
        fns: &HashMap<String, CFn>,
        owned_fns: &HashSet<String>,
        exported_ids: &HashSet<String>,
        uncancellable_div: &HashSet<String>,
        inert_fns: &HashSet<String>,
        inline_base: &mut u32,
        depth: usize,
    ) -> CExpr {
        if depth > 8 {
            return e;
        }
        let go = |sub: CExpr, base: &mut u32| {
            inline_small_closures(
                sub,
                fns,
                owned_fns,
                exported_ids,
                uncancellable_div,
                inert_fns,
                base,
                depth + 1,
            )
        };
        match e {
            CExpr::MkClos(id, xs) => {
                let xs: Vec<CExpr> = xs.into_iter().map(|x| go(x, inline_base)).collect();
                if owned_fns.contains(&id) && !exported_ids.contains(&id) && !uncancellable_div.contains(&id) {
                    if let Some(h) = fns.get(&id) {
                        if !h.suspended
                            && h.locals.is_empty()
                            && xs.len() <= usize::from(h.arity)
                            && node_count(&h.body) <= 32
                            && !has_cell_ops(&h.body)
                            && !mentions_fn(&h.body, &id)
                        {
                            let own_cnt = usize::from(h.arity) - xs.len();
                            let base = *inline_base;
                            let h_max = max_var_id(&h.body).max(u32::from(h.arity)) + 1;
                            let own_base = base + own_cnt as u32;
                            *inline_base = own_base + h_max + 1;
                            let mut subst = xs;
                            let mut own_params = Vec::with_capacity(own_cnt);
                            for i in 0..own_cnt {
                                let p = base + i as u32;
                                subst.push(CExpr::Var(p));
                                own_params.push(p);
                            }
                            let shifted = shift_expr_vars(
                                prune_inert_in_expr(h.body.clone(), inert_fns),
                                &subst,
                                own_base,
                                inline_base,
                            );
                            let inlined = go(shifted, inline_base);
                            return if own_params.is_empty() {
                                inlined
                            } else {
                                CExpr::Lam {
                                    params: own_params,
                                    body: Box::new(inlined),
                                }
                            };
                        }
                    }
                }
                CExpr::MkClos(id, xs)
            }
            CExpr::InConc(k, x) => CExpr::InConc(k, Box::new(go(*x, inline_base))),
            CExpr::ForceThunk(x) => CExpr::ForceThunk(Box::new(go(*x, inline_base))),
            CExpr::ForceErased(x) => CExpr::ForceErased(Box::new(go(*x, inline_base))),
            CExpr::DictProj(d, s) => CExpr::DictProj(Box::new(go(*d, inline_base)), s),
            CExpr::Proj(x, t, s) => CExpr::Proj(Box::new(go(*x, inline_base)), t, s),
            CExpr::CellInit(c, v) => CExpr::CellInit(c, Box::new(go(*v, inline_base))),
            CExpr::CellRead(x, d) => CExpr::CellRead(Box::new(go(*x, inline_base)), d),
            CExpr::MkLocalClos(id, xs) => {
                CExpr::MkLocalClos(id, xs.into_iter().map(|x| go(x, inline_base)).collect())
            }
            CExpr::Lam { params, body } => CExpr::Lam {
                params,
                body: Box::new(go(*body, inline_base)),
            },
            CExpr::Dict { inst, subs } => CExpr::Dict {
                inst,
                subs: subs.into_iter().map(|x| go(x, inline_base)).collect(),
            },
            CExpr::LocalDict(ids, subs) => {
                CExpr::LocalDict(ids, subs.into_iter().map(|x| go(x, inline_base)).collect())
            }
            CExpr::Ctor(t, xs) => {
                CExpr::Ctor(t, xs.into_iter().map(|x| go(x, inline_base)).collect())
            }
            CExpr::App(h, xs) => CExpr::App(
                Box::new(go(*h, inline_base)),
                xs.into_iter().map(|x| go(x, inline_base)).collect(),
            ),
            CExpr::Seq(es, r) => CExpr::Seq(
                es.into_iter().map(|x| go(x, inline_base)).collect(),
                Box::new(go(*r, inline_base)),
            ),
            CExpr::Join(arms) => {
                CExpr::Join(arms.into_iter().map(|x| go(x, inline_base)).collect())
            }
            CExpr::Let(v, r, b) => CExpr::Let(
                v,
                Box::new(go(*r, inline_base)),
                Box::new(go(*b, inline_base)),
            ),
            CExpr::JoinPoint { id, params, body, rest } => CExpr::JoinPoint {
                id,
                params,
                body: Box::new(go(*body, inline_base)),
                rest: Box::new(go(*rest, inline_base)),
            },
            CExpr::Jump(id, xs) => {
                CExpr::Jump(id, xs.into_iter().map(|x| go(x, inline_base)).collect())
            }
            CExpr::ForeignCall(xs) => {
                CExpr::ForeignCall(xs.into_iter().map(|x| go(x, inline_base)).collect())
            }
            CExpr::Perform { label, slot, args } => CExpr::Perform {
                label,
                slot,
                args: args.into_iter().map(|x| go(x, inline_base)).collect(),
            },
            CExpr::Handle {
                site,
                label,
                abort_lo,
                abort_hi,
                capture_lo,
                capture_hi,
                handler,
                body,
            } => CExpr::Handle {
                site,
                label,
                abort_lo,
                abort_hi,
                capture_lo,
                capture_hi,
                handler: Box::new(go(*handler, inline_base)),
                body: Box::new(go(*body, inline_base)),
            },
            other => other,
        }
    }

    fn shift_local_indices(e: CExpr, offset: u32) -> CExpr {
        if offset == 0 {
            return e;
        }
        match e {
            CExpr::LocalUnit(idx) => CExpr::LocalUnit(idx + offset),
            CExpr::MkLocalClos(idx, xs) => CExpr::MkLocalClos(
                idx + offset,
                xs.into_iter().map(|x| shift_local_indices(x, offset)).collect(),
            ),
            CExpr::InConc(k, x) => CExpr::InConc(k, Box::new(shift_local_indices(*x, offset))),
            CExpr::ForceThunk(x) => CExpr::ForceThunk(Box::new(shift_local_indices(*x, offset))),
            CExpr::ForceErased(x) => CExpr::ForceErased(Box::new(shift_local_indices(*x, offset))),
            CExpr::DictProj(d, s) => CExpr::DictProj(Box::new(shift_local_indices(*d, offset)), s),
            CExpr::Proj(x, t, s) => CExpr::Proj(Box::new(shift_local_indices(*x, offset)), t, s),
            CExpr::CellInit(c, v) => CExpr::CellInit(c, Box::new(shift_local_indices(*v, offset))),
            CExpr::CellRead(x, d) => CExpr::CellRead(Box::new(shift_local_indices(*x, offset)), d),
            CExpr::MkClos(id, xs) => CExpr::MkClos(
                id,
                xs.into_iter().map(|x| shift_local_indices(x, offset)).collect(),
            ),
            CExpr::Lam { params, body } => CExpr::Lam {
                params,
                body: Box::new(shift_local_indices(*body, offset)),
            },
            CExpr::Dict { inst, subs } => CExpr::Dict {
                inst,
                subs: subs.into_iter().map(|x| shift_local_indices(x, offset)).collect(),
            },
            CExpr::LocalDict(ids, subs) => CExpr::LocalDict(
                ids,
                subs.into_iter().map(|x| shift_local_indices(x, offset)).collect(),
            ),
            CExpr::Ctor(t, xs) => CExpr::Ctor(
                t,
                xs.into_iter().map(|x| shift_local_indices(x, offset)).collect(),
            ),
            CExpr::App(h, xs) => CExpr::App(
                Box::new(shift_local_indices(*h, offset)),
                xs.into_iter().map(|x| shift_local_indices(x, offset)).collect(),
            ),
            CExpr::Seq(es, r) => CExpr::Seq(
                es.into_iter().map(|x| shift_local_indices(x, offset)).collect(),
                Box::new(shift_local_indices(*r, offset)),
            ),
            CExpr::Join(arms) => CExpr::Join(
                arms.into_iter().map(|x| shift_local_indices(x, offset)).collect(),
            ),
            CExpr::Let(v, r, b) => CExpr::Let(
                v,
                Box::new(shift_local_indices(*r, offset)),
                Box::new(shift_local_indices(*b, offset)),
            ),
            CExpr::JoinPoint { id, params, body, rest } => CExpr::JoinPoint {
                id,
                params,
                body: Box::new(shift_local_indices(*body, offset)),
                rest: Box::new(shift_local_indices(*rest, offset)),
            },
            CExpr::Jump(id, xs) => CExpr::Jump(
                id,
                xs.into_iter().map(|x| shift_local_indices(x, offset)).collect(),
            ),
            CExpr::ForeignCall(xs) => CExpr::ForeignCall(
                xs.into_iter().map(|x| shift_local_indices(x, offset)).collect(),
            ),
            CExpr::Perform { label, slot, args } => CExpr::Perform {
                label,
                slot,
                args: args.into_iter().map(|x| shift_local_indices(x, offset)).collect(),
            },
            CExpr::Handle {
                site,
                label,
                abort_lo,
                abort_hi,
                capture_lo,
                capture_hi,
                handler,
                body,
            } => CExpr::Handle {
                site,
                label,
                abort_lo,
                abort_hi,
                capture_lo,
                capture_hi,
                handler: Box::new(shift_local_indices(*handler, offset)),
                body: Box::new(shift_local_indices(*body, offset)),
            },
            other => other,
        }
    }

    struct BundleCx<'a> {
        root_id: &'a str,
        fns: &'a HashMap<String, CFn>,
        owned_fns: &'a HashSet<String>,
        exported_ids: &'a HashSet<String>,
        uncancellable_div: &'a HashSet<String>,
        inert_fns: &'a HashSet<String>,
        local_inst_methods: &'a HashMap<String, Vec<String>>,
        locals: &'a mut Vec<CLocalFn>,
        bundled_map: &'a mut HashMap<String, u32>,
        fwd_map: &'a mut HashMap<String, u32>,
    }

    fn bundle_cfn_locals(cfn_locals: &[CLocalFn], cx: &mut BundleCx<'_>) -> u32 {
        let offset = cx.locals.len() as u32;
        for loc in cfn_locals {
            cx.locals.push(CLocalFn {
                arity: loc.arity,
                suspended: loc.suspended,
                body: CExpr::Triv,
            });
        }
        for (i, loc) in cfn_locals.iter().enumerate() {
            let shifted = shift_local_indices(loc.body.clone(), offset);
            let pruned = prune_inert_in_expr(shifted, cx.inert_fns);
            let mut local_inline_base = max_var_id(&pruned).max(u32::from(loc.arity)) + 1;
            let inlined = inline_small_closures(
                pruned,
                cx.fns,
                cx.owned_fns,
                cx.exported_ids,
                cx.uncancellable_div,
                cx.inert_fns,
                &mut local_inline_base,
                0,
            );
            let simplified = simplify_and_normalize(loc.arity, inlined);
            let rewritten = rewrite_private_refs(simplified, cx);
            let lifted = lift_lams_to_locals(rewritten, cx.locals);
            cx.locals[offset as usize + i].body = simplify_and_normalize(loc.arity, lifted);
        }
        offset
    }

    fn alloc_private_helper(id: &str, cx: &mut BundleCx<'_>) -> Option<u32> {
        if id == cx.root_id || !cx.owned_fns.contains(id) || cx.exported_ids.contains(id) {
            return None;
        }
        if let Some(&idx) = cx.bundled_map.get(id) {
            return Some(idx);
        }
        let h = cx.fns.get(id)?;
        let idx = cx.locals.len() as u32;
        cx.bundled_map.insert(id.to_string(), idx);
        cx.locals.push(CLocalFn {
            arity: h.arity,
            suspended: h.suspended,
            body: CExpr::Triv,
        });
        let local_off = if h.locals.is_empty() {
            0
        } else {
            bundle_cfn_locals(&h.locals, cx)
        };
        let body_shifted = shift_local_indices(h.body.clone(), local_off);
        let pruned = prune_inert_in_expr(body_shifted, cx.inert_fns);
        let mut local_inline_base = max_var_id(&pruned).max(u32::from(h.arity)) + 1;
        let inlined = inline_small_closures(
            pruned,
            cx.fns,
            cx.owned_fns,
            cx.exported_ids,
            cx.uncancellable_div,
            cx.inert_fns,
            &mut local_inline_base,
            0,
        );
        let mut simplified = simplify_and_normalize(h.arity, inlined);
        if cx.uncancellable_div.contains(id) {
            simplified = CExpr::Seq(
                vec![CExpr::Div(id.to_string())],
                Box::new(simplified),
            );
        }
        let rewritten = rewrite_private_refs(simplified, cx);
        let lifted = lift_lams_to_locals(rewritten, cx.locals);
        cx.locals[idx as usize].body = simplify_and_normalize(h.arity, lifted);
        Some(idx)
    }

    fn alloc_local_method(id: &str, cx: &mut BundleCx<'_>) -> Option<u32> {
        if let Some(idx) = alloc_private_helper(id, cx) {
            return Some(idx);
        }
        if let Some(&idx) = cx.fwd_map.get(id) {
            return Some(idx);
        }
        let Some(h) = cx.fns.get(id) else {
            if cx.uncancellable_div.contains(id) {
                let idx = cx.locals.len() as u32;
                cx.fwd_map.insert(id.to_string(), idx);
                cx.locals.push(CLocalFn {
                    arity: 0,
                    suspended: false,
                    body: CExpr::Div(id.to_string()),
                });
                return Some(idx);
            }
            return None;
        };
        let idx = cx.locals.len() as u32;
        cx.fwd_map.insert(id.to_string(), idx);
        let body = if h.arity == 0 {
            if h.suspended {
                CExpr::ForceThunk(Box::new(CExpr::Fn(id.to_string())))
            } else {
                CExpr::Fn(id.to_string())
            }
        } else if h.suspended {
            CExpr::ForceThunk(Box::new(CExpr::MkClos(
                id.to_string(),
                (0..u32::from(h.arity)).map(CExpr::Var).collect(),
            )))
        } else {
            CExpr::App(
                Box::new(CExpr::Fn(id.to_string())),
                (0..u32::from(h.arity)).map(CExpr::Var).collect(),
            )
        };
        cx.locals.push(CLocalFn {
            arity: h.arity,
            suspended: h.suspended,
            body,
        });
        Some(idx)
    }

    fn rewrite_private_refs(e: CExpr, cx: &mut BundleCx<'_>) -> CExpr {
        match e {
            CExpr::Fn(id) => {
                if let Some(idx) = alloc_private_helper(&id, cx) {
                    CExpr::LocalUnit(idx)
                } else if !cx.fns.contains_key(&id) && cx.uncancellable_div.contains(&id) {
                    CExpr::Div(id)
                } else {
                    CExpr::Fn(id)
                }
            }
            CExpr::MkClos(id, xs) => {
                let xs: Vec<CExpr> = xs.into_iter().map(|x| rewrite_private_refs(x, cx)).collect();
                if let Some(idx) = alloc_private_helper(&id, cx) {
                    CExpr::MkLocalClos(idx, xs)
                } else {
                    CExpr::MkClos(id, xs)
                }
            }
            CExpr::InConc(k, x) => CExpr::InConc(k, Box::new(rewrite_private_refs(*x, cx))),
            CExpr::ForceThunk(x) => CExpr::ForceThunk(Box::new(rewrite_private_refs(*x, cx))),
            CExpr::ForceErased(x) => CExpr::ForceErased(Box::new(rewrite_private_refs(*x, cx))),
            CExpr::DictProj(d, s) => CExpr::DictProj(Box::new(rewrite_private_refs(*d, cx)), s),
            CExpr::Proj(x, t, s) => CExpr::Proj(Box::new(rewrite_private_refs(*x, cx)), t, s),
            CExpr::CellInit(c, v) => CExpr::CellInit(c, Box::new(rewrite_private_refs(*v, cx))),
            CExpr::CellRead(x, d) => CExpr::CellRead(Box::new(rewrite_private_refs(*x, cx)), d),
            CExpr::MkLocalClos(id, xs) => {
                CExpr::MkLocalClos(id, xs.into_iter().map(|x| rewrite_private_refs(x, cx)).collect())
            }
            CExpr::Lam { params, body } => CExpr::Lam {
                params,
                body: Box::new(rewrite_private_refs(*body, cx)),
            },
            CExpr::Dict { inst, subs } => {
                let subs: Vec<CExpr> = subs.into_iter().map(|x| rewrite_private_refs(x, cx)).collect();
                if let Some(methods) = cx.local_inst_methods.get(&inst) {
                    let mut slots = Vec::with_capacity(methods.len());
                    let mut all_ok = !methods.is_empty();
                    for mid in methods {
                        if let Some(slot_idx) = alloc_local_method(mid, cx) {
                            slots.push(slot_idx);
                        } else {
                            all_ok = false;
                            break;
                        }
                    }
                    if all_ok {
                        return CExpr::LocalDict(slots, subs);
                    }
                }
                CExpr::Dict { inst, subs }
            }
            CExpr::LocalDict(ids, subs) => {
                CExpr::LocalDict(ids, subs.into_iter().map(|x| rewrite_private_refs(x, cx)).collect())
            }
            CExpr::Ctor(t, xs) => {
                CExpr::Ctor(t, xs.into_iter().map(|x| rewrite_private_refs(x, cx)).collect())
            }
            CExpr::App(h, xs) => {
                let h = rewrite_private_refs(*h, cx);
                let xs = xs.into_iter().map(|x| rewrite_private_refs(x, cx)).collect();
                CExpr::App(Box::new(h), xs)
            }
            CExpr::Seq(es, r) => {
                let es = es.into_iter().map(|x| rewrite_private_refs(x, cx)).collect();
                let r = rewrite_private_refs(*r, cx);
                CExpr::Seq(es, Box::new(r))
            }
            CExpr::Join(arms) => {
                CExpr::Join(arms.into_iter().map(|x| rewrite_private_refs(x, cx)).collect())
            }
            CExpr::Let(v, r, b) => {
                let r = rewrite_private_refs(*r, cx);
                let b = rewrite_private_refs(*b, cx);
                CExpr::Let(v, Box::new(r), Box::new(b))
            }
            CExpr::JoinPoint { id, params, body, rest } => {
                let rest = rewrite_private_refs(*rest, cx);
                let body = rewrite_private_refs(*body, cx);
                CExpr::JoinPoint {
                    id,
                    params,
                    body: Box::new(body),
                    rest: Box::new(rest),
                }
            }
            CExpr::Jump(id, xs) => {
                CExpr::Jump(id, xs.into_iter().map(|x| rewrite_private_refs(x, cx)).collect())
            }
            CExpr::ForeignCall(xs) => {
                CExpr::ForeignCall(xs.into_iter().map(|x| rewrite_private_refs(x, cx)).collect())
            }
            CExpr::Perform { label, slot, args } => CExpr::Perform {
                label,
                slot,
                args: args.into_iter().map(|x| rewrite_private_refs(x, cx)).collect(),
            },
            CExpr::Handle {
                site,
                label,
                abort_lo,
                abort_hi,
                capture_lo,
                capture_hi,
                handler,
                body,
            } => CExpr::Handle {
                site,
                label,
                abort_lo,
                abort_hi,
                capture_lo,
                capture_hi,
                handler: Box::new(rewrite_private_refs(*handler, cx)),
                body: Box::new(rewrite_private_refs(*body, cx)),
            },
            other => other,
        }
    }

    let pruned_root = prune_inert_in_expr(root.body.clone(), inert_fns);
    let mut inline_base = max_var_id(&pruned_root).max(u32::from(root.arity)) + 1;
    let inlined = inline_small_closures(
        pruned_root,
        fns,
        owned_fns,
        exported_ids,
        uncancellable_div,
        inert_fns,
        &mut inline_base,
        0,
    );
    let simplified = simplify_and_normalize(root.arity, inlined);
    if root.locals.is_empty()
        && locals.is_empty()
        && expr_is_inert_against(&simplified, inert_fns)
        && !root.suspended
        && !uncancellable_div.contains(root_id)
    {
        return None;
    }
    let mut cx = BundleCx {
        root_id,
        fns,
        owned_fns,
        exported_ids,
        uncancellable_div,
        inert_fns,
        local_inst_methods,
        locals: &mut locals,
        bundled_map: &mut bundled_map,
        fwd_map: &mut fwd_map,
    };
    if !root.locals.is_empty() {
        bundle_cfn_locals(&root.locals, &mut cx);
    }
    let rewritten = rewrite_private_refs(simplified, &mut cx);
    let lifted = lift_lams_to_locals(rewritten, &mut locals);
    let final_body = simplify_and_normalize(root.arity, lifted);
    Some(CFn {
        arity: root.arity,
        suspended: root.suspended,
        locals,
        body: final_body,
    })
}

// ---------------------------------------------------------------------------
// Deterministic Serialization for `.iface`
// ---------------------------------------------------------------------------

fn push_str(out: &mut String, s: &str) {
    use std::fmt::Write;
    let _ = write!(out, "{}:{s}", s.len());
}

fn push_u32(out: &mut String, n: u32) {
    use std::fmt::Write;
    let _ = write!(out, "{n},");
}

fn encode_expr(out: &mut String, e: &CExpr) {
    match e {
        CExpr::Triv => out.push('t'),
        CExpr::Var(v) => {
            out.push('v');
            push_u32(out, *v);
        }
        CExpr::Fn(s) => {
            out.push('f');
            push_str(out, s);
        }
        CExpr::LocalUnit(idx) => {
            out.push('u');
            push_u32(out, *idx);
        }
        CExpr::Div(s) => {
            out.push('d');
            push_str(out, s);
        }
        CExpr::ConcPrim(k) => {
            out.push('c');
            out.push(k.code());
        }
        CExpr::InConc(k, x) => {
            out.push('I');
            out.push(k.code());
            encode_expr(out, x);
        }
        CExpr::ForceThunk(x) => {
            out.push('F');
            encode_expr(out, x);
        }
        CExpr::ForceErased(x) => {
            out.push('E');
            encode_expr(out, x);
        }
        CExpr::MkClos(id, xs) => {
            out.push('M');
            push_str(out, id);
            push_u32(out, xs.len() as u32);
            for x in xs {
                encode_expr(out, x);
            }
        }
        CExpr::MkLocalClos(id, xs) => {
            out.push('m');
            push_u32(out, *id);
            push_u32(out, xs.len() as u32);
            for x in xs {
                encode_expr(out, x);
            }
        }
        CExpr::Lam { params, body } => {
            out.push('L');
            push_u32(out, params.len() as u32);
            for p in params {
                push_u32(out, *p);
            }
            encode_expr(out, body);
        }
        CExpr::App(h, xs) => {
            out.push('a');
            push_u32(out, xs.len() as u32);
            encode_expr(out, h);
            for x in xs {
                encode_expr(out, x);
            }
        }
        CExpr::Dict { inst, subs } => {
            out.push('D');
            push_str(out, inst);
            push_u32(out, subs.len() as u32);
            for s in subs {
                encode_expr(out, s);
            }
        }
        CExpr::LocalDict(ids, subs) => {
            out.push('w');
            push_u32(out, ids.len() as u32);
            for id in ids {
                push_u32(out, *id);
            }
            push_u32(out, subs.len() as u32);
            for s in subs {
                encode_expr(out, s);
            }
        }
        CExpr::OpaqueDict(cls) => {
            out.push('O');
            push_str(out, cls);
        }
        CExpr::DictProj(d, slot) => {
            out.push('P');
            push_u32(out, u32::from(*slot));
            encode_expr(out, d);
        }
        CExpr::CtorFn(tag, arity) => {
            out.push('K');
            push_u32(out, u32::from(*tag));
            push_u32(out, u32::from(*arity));
        }
        CExpr::Ctor(tag, xs) => {
            out.push('k');
            push_u32(out, u32::from(*tag));
            push_u32(out, xs.len() as u32);
            for x in xs {
                encode_expr(out, x);
            }
        }
        CExpr::Proj(inner, tag, slot) => {
            out.push('p');
            match tag {
                Some(t) => push_u32(out, u32::from(*t) + 1),
                None => push_u32(out, 0),
            }
            push_u32(out, u32::from(*slot));
            encode_expr(out, inner);
        }
        CExpr::Seq(es, r) => {
            out.push('s');
            push_u32(out, es.len() as u32);
            for x in es {
                encode_expr(out, x);
            }
            encode_expr(out, r);
        }
        CExpr::Join(arms) => {
            out.push('j');
            push_u32(out, arms.len() as u32);
            for x in arms {
                encode_expr(out, x);
            }
        }
        CExpr::Let(v, r, b) => {
            out.push('l');
            push_u32(out, *v);
            encode_expr(out, r);
            encode_expr(out, b);
        }
        CExpr::JoinPoint { id, params, body, rest } => {
            out.push('J');
            push_u32(out, *id);
            push_u32(out, params.len() as u32);
            for p in params {
                push_u32(out, *p);
            }
            encode_expr(out, body);
            encode_expr(out, rest);
        }
        CExpr::Jump(id, args) => {
            out.push('g');
            push_u32(out, *id);
            push_u32(out, args.len() as u32);
            for a in args {
                encode_expr(out, a);
            }
        }
        CExpr::CellAlloc(id) => {
            out.push('C');
            push_u32(out, *id);
        }
        CExpr::CellInit(id, val) => {
            out.push('B');
            push_u32(out, *id);
            encode_expr(out, val);
        }
        CExpr::CellRead(inner, is_demand) => {
            out.push(if *is_demand { 'y' } else { 'r' });
            encode_expr(out, inner);
        }
        CExpr::ForeignCall(args) => {
            out.push('x');
            push_u32(out, args.len() as u32);
            for a in args {
                encode_expr(out, a);
            }
        }
        CExpr::Handle {
            site,
            label,
            abort_lo,
            abort_hi,
            capture_lo,
            capture_hi,
            handler,
            body,
        } => {
            out.push('H');
            push_u32(out, *site);
            push_str(out, label);
            push_u32(out, *abort_lo);
            push_u32(out, *abort_hi);
            push_u32(out, *capture_lo);
            push_u32(out, *capture_hi);
            encode_expr(out, handler);
            encode_expr(out, body);
        }
        CExpr::Perform { label, slot, args } => {
            out.push('Q');
            push_str(out, label);
            push_u32(out, u32::from(*slot));
            push_u32(out, args.len() as u32);
            for a in args {
                encode_expr(out, a);
            }
        }
    }
}

pub(crate) fn encode_cfn(cfn: &CFn) -> String {
    let mut out = String::new();
    push_u32(&mut out, u32::from(cfn.arity));
    out.push(if cfn.suspended { '1' } else { '0' });
    push_u32(&mut out, cfn.locals.len() as u32);
    for loc in &cfn.locals {
        push_u32(&mut out, u32::from(loc.arity));
        out.push(if loc.suspended { '1' } else { '0' });
        encode_expr(&mut out, &loc.body);
    }
    encode_expr(&mut out, &cfn.body);
    out
}

struct Dec<'a> {
    rest: &'a str,
}

impl<'a> Dec<'a> {
    fn ch(&mut self) -> Option<char> {
        let c = self.rest.chars().next()?;
        self.rest = &self.rest[c.len_utf8()..];
        Some(c)
    }

    fn u32_val(&mut self) -> Option<u32> {
        let pos = self.rest.find(',')?;
        let n = self.rest[..pos].parse::<u32>().ok()?;
        self.rest = &self.rest[pos + 1..];
        Some(n)
    }

    fn bool_flag(&mut self) -> Option<bool> {
        match self.ch()? {
            '0' => Some(false),
            '1' => Some(true),
            _ => None,
        }
    }

    fn str_val(&mut self) -> Option<String> {
        let colon = self.rest.find(':')?;
        let len = self.rest[..colon].parse::<usize>().ok()?;
        let after = &self.rest[colon + 1..];
        if after.len() < len {
            return None;
        }
        let s = after.get(..len)?.to_string();
        self.rest = &after[len..];
        Some(s)
    }

    fn expr_vec(&mut self) -> Option<Vec<CExpr>> {
        let len = self.u32_val()? as usize;
        let mut out = Vec::with_capacity(len.min(1024));
        for _ in 0..len {
            out.push(self.expr()?);
        }
        Some(out)
    }

    fn expr(&mut self) -> Option<CExpr> {
        match self.ch()? {
            't' => Some(CExpr::Triv),
            'v' => Some(CExpr::Var(self.u32_val()?)),
            'f' => Some(CExpr::Fn(self.str_val()?)),
            'u' => Some(CExpr::LocalUnit(self.u32_val()?)),
            'd' => Some(CExpr::Div(self.str_val()?)),
            'c' => Some(CExpr::ConcPrim(ConcKind::from_code(self.ch()?)?)),
            'I' => Some(CExpr::InConc(ConcKind::from_code(self.ch()?)?, Box::new(self.expr()?))),
            'F' => Some(CExpr::ForceThunk(Box::new(self.expr()?))),
            'E' => Some(CExpr::ForceErased(Box::new(self.expr()?))),
            'M' => Some(CExpr::MkClos(self.str_val()?, self.expr_vec()?)),
            'm' => Some(CExpr::MkLocalClos(self.u32_val()?, self.expr_vec()?)),
            'L' => {
                let n = self.u32_val()? as usize;
                let mut params = Vec::with_capacity(n.min(256));
                for _ in 0..n {
                    params.push(self.u32_val()?);
                }
                Some(CExpr::Lam { params, body: Box::new(self.expr()?) })
            }
            'a' => {
                let n = self.u32_val()? as usize;
                let head = Box::new(self.expr()?);
                let mut args = Vec::with_capacity(n.min(256));
                for _ in 0..n {
                    args.push(self.expr()?);
                }
                Some(CExpr::App(head, args))
            }
            'D' => Some(CExpr::Dict { inst: self.str_val()?, subs: self.expr_vec()? }),
            'w' => {
                let n = self.u32_val()? as usize;
                let mut ids = Vec::with_capacity(n.min(256));
                for _ in 0..n {
                    ids.push(self.u32_val()?);
                }
                Some(CExpr::LocalDict(ids, self.expr_vec()?))
            }
            'O' => Some(CExpr::OpaqueDict(self.str_val()?)),
            'P' => {
                let slot = self.u32_val()? as u16;
                Some(CExpr::DictProj(Box::new(self.expr()?), slot))
            }
            'K' => Some(CExpr::CtorFn(self.u32_val()? as u16, self.u32_val()? as u16)),
            'k' => Some(CExpr::Ctor(self.u32_val()? as u16, self.expr_vec()?)),
            'p' => {
                let t = self.u32_val()?;
                let tag = if t == 0 { None } else { Some((t - 1) as u16) };
                let slot = self.u32_val()? as u16;
                Some(CExpr::Proj(Box::new(self.expr()?), tag, slot))
            }
            's' => {
                let es = self.expr_vec()?;
                Some(CExpr::Seq(es, Box::new(self.expr()?)))
            }
            'j' => Some(CExpr::Join(self.expr_vec()?)),
            'l' => Some(CExpr::Let(self.u32_val()?, Box::new(self.expr()?), Box::new(self.expr()?))),
            'J' => {
                let id = self.u32_val()?;
                let n = self.u32_val()? as usize;
                let mut params = Vec::with_capacity(n.min(256));
                for _ in 0..n {
                    params.push(self.u32_val()?);
                }
                let body = Box::new(self.expr()?);
                let rest = Box::new(self.expr()?);
                Some(CExpr::JoinPoint { id, params, body, rest })
            }
            'g' => Some(CExpr::Jump(self.u32_val()?, self.expr_vec()?)),
            'C' => Some(CExpr::CellAlloc(self.u32_val()?)),
            'B' => Some(CExpr::CellInit(self.u32_val()?, Box::new(self.expr()?))),
            'r' => Some(CExpr::CellRead(Box::new(self.expr()?), false)),
            'y' => Some(CExpr::CellRead(Box::new(self.expr()?), true)),
            'x' => Some(CExpr::ForeignCall(self.expr_vec()?)),
            'H' => Some(CExpr::Handle {
                site: self.u32_val()?,
                label: self.str_val()?,
                abort_lo: self.u32_val()?,
                abort_hi: self.u32_val()?,
                capture_lo: self.u32_val()?,
                capture_hi: self.u32_val()?,
                handler: Box::new(self.expr()?),
                body: Box::new(self.expr()?),
            }),
            'Q' => Some(CExpr::Perform {
                label: self.str_val()?,
                slot: self.u32_val()? as u16,
                args: self.expr_vec()?,
            }),
            _ => None,
        }
    }
}

pub(crate) fn decode_cfn(s: &str) -> Option<CFn> {
    let mut d = Dec { rest: s };
    let arity = d.u32_val()? as u16;
    let suspended = d.bool_flag()?;
    let n_locals = d.u32_val()? as usize;
    let mut locals = Vec::with_capacity(n_locals.min(1024));
    for _ in 0..n_locals {
        let la = d.u32_val()? as u16;
        let ls = d.bool_flag()?;
        let lb = d.expr()?;
        locals.push(CLocalFn { arity: la, suspended: ls, body: lb });
    }
    let body = d.expr()?;
    if !d.rest.is_empty() {
        return None;
    }
    Some(CFn { arity, suspended, locals, body })
}

// ---------------------------------------------------------------------------
// Bounded Polyvariant Abstract Interpreter
// ---------------------------------------------------------------------------

const MAX_VAL_DEPTH: usize = 4;
const MAX_POLY_CALLS: usize = 16;
const MAX_CLOS_PER_TARGET: usize = 8;
const MAX_FIXPOINT_ITERS: usize = 64;

pub(crate) struct CancelEnv<'a> {
    pub fns: &'a HashMap<String, CFn>,
    pub uncancellable_div: &'a HashSet<String>,
    pub inst_methods: &'a HashMap<String, Vec<String>>,
    pub class_all_methods: &'a HashMap<String, Vec<(u16, String, Vec<String>)>>,
    pub spans: &'a HashMap<String, Span>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum FnRef {
    Global(String),
    Local { owner: String, idx: u32 },
}

impl FnRef {
    fn global_name(&self) -> Option<&str> {
        match self {
            FnRef::Global(s) => Some(s.as_str()),
            FnRef::Local { .. } => None,
        }
    }

    fn span_owner(&self) -> &str {
        match self {
            FnRef::Global(s) => s.as_str(),
            FnRef::Local { owner, .. } => owner.as_str(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct VSet(Vec<AVal>);

impl VSet {
    fn empty() -> Self {
        Self(Vec::new())
    }

    fn single(v: AVal) -> Self {
        Self(vec![v])
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum DictTarget {
    Global(String),
    Local { owner: String, slots: Vec<u32> },
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum AVal {
    Div(String),
    ConcPrim(ConcKind, Vec<VSet>),
    Clos { target: FnRef, applied: Vec<VSet>, suspended: bool },
    WidenedClos { target: FnRef, applied_len: u16, suspended: bool },
    Dict { inst: DictTarget, subs: Vec<VSet> },
    WidenedDict { inst: DictTarget },
    OpaqueDict(String),
    OpaqueMethod { cls: String, slot: u16 },
    CtorFn(u16, u16, Vec<VSet>),
    WidenedCtorFn(u16, u16, u16),
    Ctor { tag: u16, fields: Vec<VSet> },
    WidenedCtor { tag: u16 },
    Cell(FnRef, u32),
    ResumeCont(FnRef, u32),
    ForeignBox,
}

impl VSet {
    fn depth(&self) -> usize {
        self.0.iter().map(AVal::depth).max().unwrap_or(0)
    }
}

impl AVal {
    fn depth(&self) -> usize {
        match self {
            AVal::ConcPrim(_, args)
            | AVal::Clos { applied: args, .. }
            | AVal::Dict { subs: args, .. }
            | AVal::CtorFn(_, _, args)
            | AVal::Ctor { fields: args, .. } => 1 + args.iter().map(VSet::depth).max().unwrap_or(0),
            _ => 1,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct HandlerFrame {
    owner: FnRef,
    site: u32,
    label: String,
    abort_mask: u64,
    capture_mask: u64,
    handler: VSet,
    widened: bool,
}

struct AbstractStores {
    store_dirty: bool,
    widened_in: BTreeMap<FnRef, (Option<ConcKind>, Vec<VSet>)>,
    widened_out: BTreeMap<FnRef, VSet>,
    widened_clos_args: HashMap<(FnRef, u16), Vec<VSet>>,
    widened_dict_subs: HashMap<DictTarget, Vec<VSet>>,
    widened_ctor_fn_args: HashMap<(u16, u16, u16), Vec<VSet>>,
    widened_ctor_fields: HashMap<u16, Vec<VSet>>,
    cell_store: HashMap<(FnRef, u32), VSet>,
    foreign_heap: VSet,
    join_in: HashMap<(FnRef, u32), (Option<ConcKind>, Vec<VSet>)>,
    join_out: HashMap<(FnRef, u32), VSet>,
    eff_resume_vals: HashMap<(FnRef, u32), VSet>,
    eff_handle_out: HashMap<(FnRef, u32), VSet>,
    eff_abort_out: HashMap<(FnRef, u32), VSet>,
    eff_resume_conc: HashMap<(FnRef, u32), Option<ConcKind>>,
    widened_handlers: HashMap<FnRef, Vec<HandlerFrame>>,
}

impl AbstractStores {
    fn new() -> Self {
        Self {
            store_dirty: false,
            widened_in: BTreeMap::new(),
            widened_out: BTreeMap::new(),
            widened_clos_args: HashMap::new(),
            widened_dict_subs: HashMap::new(),
            widened_ctor_fn_args: HashMap::new(),
            widened_ctor_fields: HashMap::new(),
            cell_store: HashMap::new(),
            foreign_heap: VSet::empty(),
            join_in: HashMap::new(),
            join_out: HashMap::new(),
            eff_resume_vals: HashMap::new(),
            eff_handle_out: HashMap::new(),
            eff_abort_out: HashMap::new(),
            eff_resume_conc: HashMap::new(),
            widened_handlers: HashMap::new(),
        }
    }

    fn join_vset_into(&mut self, dst: &mut VSet, src: &VSet) -> bool {
        let mut changed = false;
        for v in &src.0 {
            if self.insert_aval(dst, v.clone()) {
                changed = true;
            }
        }
        changed
    }

    fn insert_aval(&mut self, dst: &mut VSet, val: AVal) -> bool {
        if dst.0.contains(&val) {
            return false;
        }
        if let AVal::Clos { ref target, ref applied, suspended } = val {
            let app_len = applied.len() as u16;
            let key = (target.clone(), app_len);
            let existing_widened = dst.0.iter().position(|x| {
                matches!(
                    x,
                    AVal::WidenedClos { target: t, applied_len, .. }
                        if t == target && *applied_len == app_len
                )
            });
            if let Some(pos) = existing_widened {
                let susp_changed = match &mut dst.0[pos] {
                    AVal::WidenedClos { suspended: s, .. } => {
                        let prev = *s;
                        *s |= suspended;
                        *s != prev
                    }
                    _ => unreachable!(),
                };
                if susp_changed {
                    self.store_dirty = true;
                }
                let mut cur = self.widened_clos_args.remove(&key).unwrap_or_default();
                let args_changed = self.join_vset_vec(&mut cur, applied);
                self.widened_clos_args.insert(key, cur);
                return susp_changed || args_changed;
            }
            let same_count = dst
                .0
                .iter()
                .filter(|x| {
                    matches!(
                        x,
                        AVal::Clos { target: t, applied: app, .. }
                            if t == target && app.len() == usize::from(app_len)
                    )
                })
                .count();
            if same_count >= MAX_CLOS_PER_TARGET {
                let target = target.clone();
                let mut all_applied = vec![applied.clone()];
                let mut any_susp = suspended;
                dst.0.retain(|x| {
                    if let AVal::Clos { target: t, applied: app, suspended: s } = x {
                        if t == &target && app.len() == usize::from(app_len) {
                            any_susp |= *s;
                            all_applied.push(app.clone());
                            return false;
                        }
                    }
                    true
                });
                let mut cur = self.widened_clos_args.remove(&key).unwrap_or_default();
                if cur.len() < usize::from(app_len) {
                    cur.resize(usize::from(app_len), VSet::empty());
                }
                for apps in &all_applied {
                    self.join_vset_vec(&mut cur, apps);
                }
                self.widened_clos_args.insert(key, cur);
                self.store_dirty = true;
                let widened = AVal::WidenedClos {
                    target,
                    applied_len: app_len,
                    suspended: any_susp,
                };
                if !dst.0.contains(&widened) {
                    dst.0.push(widened);
                    dst.0.sort();
                }
                return true;
            }
        }
        dst.0.push(val);
        dst.0.sort();
        dst.0.dedup();
        true
    }

    fn join_vset_vec(&mut self, cur: &mut Vec<VSet>, incoming: &[VSet]) -> bool {
        let mut changed = false;
        if cur.len() < incoming.len() {
            cur.resize(incoming.len(), VSet::empty());
            changed = true;
        }
        for (i, a) in incoming.iter().enumerate() {
            let mut tmp = std::mem::take(&mut cur[i]);
            if self.join_vset_into(&mut tmp, a) {
                changed = true;
            }
            cur[i] = tmp;
        }
        if changed {
            self.store_dirty = true;
        }
        changed
    }

    fn vset_union(&mut self, a: &VSet, b: &VSet) -> VSet {
        let mut out = a.clone();
        self.join_vset_into(&mut out, b);
        out
    }

    fn make_clos(&mut self, target: FnRef, applied: Vec<VSet>, suspended: bool) -> AVal {
        let depth = 1 + applied.iter().map(VSet::depth).max().unwrap_or(0);
        if depth >= MAX_VAL_DEPTH {
            let applied_len = applied.len() as u16;
            let key = (target.clone(), applied_len);
            let mut cur = self.widened_clos_args.remove(&key).unwrap_or_default();
            self.join_vset_vec(&mut cur, &applied);
            self.widened_clos_args.insert(key, cur);
            AVal::WidenedClos { target, applied_len, suspended }
        } else {
            AVal::Clos { target, applied, suspended }
        }
    }

    fn make_dict(&mut self, inst: DictTarget, subs: Vec<VSet>) -> AVal {
        let depth = 1 + subs.iter().map(VSet::depth).max().unwrap_or(0);
        if depth >= MAX_VAL_DEPTH {
            let mut cur = self.widened_dict_subs.remove(&inst).unwrap_or_default();
            self.join_vset_vec(&mut cur, &subs);
            self.widened_dict_subs.insert(inst.clone(), cur);
            AVal::WidenedDict { inst }
        } else {
            AVal::Dict { inst, subs }
        }
    }

    fn make_ctor_fn(&mut self, tag: u16, arity: u16, collected: Vec<VSet>) -> AVal {
        let depth = 1 + collected.iter().map(VSet::depth).max().unwrap_or(0);
        if depth >= MAX_VAL_DEPTH {
            let app_len = collected.len() as u16;
            let key = (tag, arity, app_len);
            let mut cur = self.widened_ctor_fn_args.remove(&key).unwrap_or_default();
            self.join_vset_vec(&mut cur, &collected);
            self.widened_ctor_fn_args.insert(key, cur);
            AVal::WidenedCtorFn(tag, arity, app_len)
        } else {
            AVal::CtorFn(tag, arity, collected)
        }
    }

    fn make_ctor(&mut self, tag: u16, fields: Vec<VSet>) -> AVal {
        let depth = 1 + fields.iter().map(VSet::depth).max().unwrap_or(0);
        if depth >= MAX_VAL_DEPTH {
            let mut cur = self.widened_ctor_fields.remove(&tag).unwrap_or_default();
            self.join_vset_vec(&mut cur, &fields);
            self.widened_ctor_fields.insert(tag, cur);
            AVal::WidenedCtor { tag }
        } else {
            AVal::Ctor { tag, fields }
        }
    }

    fn widened_clos_prefix(&self, target: &FnRef, len: u16) -> Vec<VSet> {
        let len_u = usize::from(len);
        let Some(stored) = self.widened_clos_args.get(&(target.clone(), len)) else {
            return vec![VSet::empty(); len_u];
        };
        (0..len_u)
            .map(|i| stored.get(i).cloned().unwrap_or_else(VSet::empty))
            .collect()
    }

    fn absorb_into_foreign_heap(&mut self, vs: &VSet) {
        let mut worklist: Vec<AVal> = vs.0.clone();
        let mut to_insert: Vec<AVal> = Vec::new();
        let mut visited_cells: HashSet<(FnRef, u32)> = HashSet::new();
        let mut visited_ctors: HashSet<u16> = HashSet::new();
        let mut visited_clos: HashSet<(FnRef, u16)> = HashSet::new();
        let mut visited_dicts: HashSet<DictTarget> = HashSet::new();
        while let Some(av) = worklist.pop() {
            if matches!(av, AVal::ForeignBox) {
                continue;
            }
            match &av {
                AVal::ConcPrim(_, xs) | AVal::CtorFn(_, _, xs) => {
                    for v in xs {
                        worklist.extend(v.0.iter().cloned());
                    }
                }
                AVal::WidenedCtorFn(tag, arity, len) => {
                    if let Some(xs) = self.widened_ctor_fn_args.get(&(*tag, *arity, *len)) {
                        for v in xs {
                            worklist.extend(v.0.iter().cloned());
                        }
                    }
                }
                AVal::Clos { applied, .. } => {
                    for v in applied {
                        worklist.extend(v.0.iter().cloned());
                    }
                }
                AVal::WidenedClos { target, applied_len, .. } => {
                    let key = (target.clone(), *applied_len);
                    if visited_clos.insert(key.clone()) {
                        if let Some(xs) = self.widened_clos_args.get(&key) {
                            for v in xs {
                                worklist.extend(v.0.iter().cloned());
                            }
                        }
                    }
                }
                AVal::Dict { subs, .. } => {
                    for v in subs {
                        worklist.extend(v.0.iter().cloned());
                    }
                }
                AVal::WidenedDict { inst } => {
                    if visited_dicts.insert(inst.clone()) {
                        if let Some(xs) = self.widened_dict_subs.get(inst) {
                            for v in xs {
                                worklist.extend(v.0.iter().cloned());
                            }
                        }
                    }
                }
                AVal::Ctor { fields, .. } => {
                    for v in fields {
                        worklist.extend(v.0.iter().cloned());
                    }
                }
                AVal::WidenedCtor { tag } => {
                    if visited_ctors.insert(*tag) {
                        if let Some(xs) = self.widened_ctor_fields.get(tag) {
                            for v in xs {
                                worklist.extend(v.0.iter().cloned());
                            }
                        }
                    }
                }
                AVal::Cell(owner, site) => {
                    let key = (owner.clone(), *site);
                    if visited_cells.insert(key.clone()) {
                        if let Some(v) = self.cell_store.get(&key) {
                            worklist.extend(v.0.iter().cloned());
                        }
                    }
                }
                _ => {}
            }
            to_insert.push(av);
        }
        let mut fh = std::mem::take(&mut self.foreign_heap);
        for item in to_insert {
            if self.insert_aval(&mut fh, item) {
                self.store_dirty = true;
            }
        }
        self.foreign_heap = fh;
    }
}

struct Evaluator<'a> {
    env: &'a CancelEnv<'a>,
    stores: &'a mut AbstractStores,
    exact_memo: HashMap<(FnRef, Option<ConcKind>, Vec<VSet>), VSet>,
    exact_counts: HashMap<FnRef, usize>,
    call_stack: Vec<FnRef>,
    effect_handlers: Vec<HandlerFrame>,
    current_owner: String,
    root_span: Span,
    saw_conc: bool,
}

impl<'a> Evaluator<'a> {
    fn lookup_fn(&self, target: &FnRef) -> Option<(u16, bool, &'a CExpr, String)> {
        match target {
            FnRef::Global(id) => self
                .env
                .fns
                .get(id)
                .map(|c| (c.arity, c.suspended, &c.body, id.clone())),
            FnRef::Local { owner, idx } => self
                .env
                .fns
                .get(owner)
                .and_then(|c| c.locals.get(*idx as usize))
                .map(|loc| (loc.arity, loc.suspended, &loc.body, owner.clone())),
        }
    }

    fn err_span(&self, site_id: &str) -> Span {
        self.env
            .spans
            .get(site_id)
            .or_else(|| self.env.spans.get(&self.current_owner))
            .copied()
            .unwrap_or(self.root_span)
    }

    fn diverge_err(&self, callee_id: &str, kind: ConcKind) -> Error {
        if callee_id == "run-blocking" {
            return Error::at(
                self.err_span(callee_id),
                format!(
                    "`run-blocking` cannot be used inside `{}`: use `run-blocking-with-cancel` or `run-blocking-or-abandon`",
                    kind.label()
                ),
            );
        }
        Error::at(
            self.err_span(callee_id),
            format!(
                "cannot run `{callee_id}` inside `{}`: `{callee_id}` reaches uncancellable `#[diverges]`",
                kind.label()
            ),
        )
    }

    fn eval_fn_ref(&mut self, target: FnRef, conc: Option<ConcKind>) -> Result<VSet> {
        if let Some(id) = target.global_name() {
            if !self.env.fns.contains_key(id) {
                if self.env.uncancellable_div.contains(id) {
                    return Ok(VSet::single(AVal::Div(id.to_string())));
                }
                return Ok(VSet::empty());
            }
        }
        let Some((arity, suspended, _, _)) = self.lookup_fn(&target) else {
            return Ok(VSet::empty());
        };
        if arity == 0 && !suspended {
            self.eval_call(target, conc, Vec::new())
        } else {
            let clos = self.stores.make_clos(target, Vec::new(), suspended);
            Ok(VSet::single(clos))
        }
    }

    fn eval_fn_body(
        &mut self,
        target: FnRef,
        conc: Option<ConcKind>,
        mut padded_args: Vec<VSet>,
    ) -> Result<VSet> {
        if let Some(kind) = conc {
            self.saw_conc = true;
            if let Some(id) = target.global_name() {
                if self.env.uncancellable_div.contains(id) {
                    return Err(self.diverge_err(id, kind));
                }
            }
        }
        let Some((arity, _, body, owner)) = self.lookup_fn(&target) else {
            return Ok(VSet::empty());
        };
        let arity = usize::from(arity);
        if padded_args.len() < arity {
            padded_args.resize(arity, VSet::empty());
        } else if padded_args.len() > arity {
            padded_args.truncate(arity);
        }
        self.call_stack.push(target.clone());
        let prev_owner = std::mem::replace(&mut self.current_owner, owner);
        let mut lex_env: HashMap<u32, VSet> = padded_args
            .into_iter()
            .enumerate()
            .map(|(i, v)| (i as u32, v))
            .collect();
        let mut joins = HashMap::new();
        let mut active_jumps = HashSet::new();
        let res = self.eval_expr(
            body,
            &target,
            &mut lex_env,
            &mut joins,
            &mut active_jumps,
            conc,
        );
        self.current_owner = prev_owner;
        self.call_stack.pop();
        res
    }

    fn eval_call(&mut self, target: FnRef, conc: Option<ConcKind>, args: Vec<VSet>) -> Result<VSet> {
        if let Some(kind) = conc {
            self.saw_conc = true;
            if let Some(id) = target.global_name() {
                if self.env.uncancellable_div.contains(id) {
                    return Err(self.diverge_err(id, kind));
                }
            }
        }
        let Some((arity, _, _, _)) = self.lookup_fn(&target) else {
            if let Some(id) = target.global_name() {
                if self.env.uncancellable_div.contains(id) {
                    return Ok(VSet::single(AVal::Div(id.to_string())));
                }
            }
            return Ok(VSet::empty());
        };
        let arity = usize::from(arity);
        let mut padded_args = args;
        if padded_args.len() < arity {
            padded_args.resize(arity, VSet::empty());
        } else if padded_args.len() > arity {
            padded_args.truncate(arity);
        }

        let count = *self.exact_counts.get(&target).unwrap_or(&0);
        if self.call_stack.contains(&target) || count >= MAX_POLY_CALLS {
            self.widen_call(&target, conc, &padded_args);
            let mut out = self
                .stores
                .widened_out
                .get(&target)
                .cloned()
                .unwrap_or_else(VSet::empty);
            if let Some(id) = target.global_name() {
                if self.env.uncancellable_div.contains(id) {
                    self.stores.insert_aval(&mut out, AVal::Div(id.to_string()));
                }
            }
            return Ok(out);
        }

        let use_memo = self.effect_handlers.is_empty();
        let memo_key = (target.clone(), conc, padded_args.clone());
        if use_memo {
            if let Some(cached) = self.exact_memo.get(&memo_key) {
                return Ok(cached.clone());
            }
        }

        *self.exact_counts.entry(target.clone()).or_insert(0) += 1;
        let val = self.eval_fn_body(target, conc, padded_args)?;
        if use_memo {
            self.exact_memo.insert(memo_key, val.clone());
        }
        Ok(val)
    }

    fn widen_call(&mut self, target: &FnRef, conc: Option<ConcKind>, args: &[VSet]) {
        if let Some(entry) = self.stores.widened_in.get_mut(target) {
            if entry.0.is_none() && conc.is_some() {
                entry.0 = conc;
                self.stores.store_dirty = true;
            }
            if entry.1.len() < args.len() {
                entry.1.resize(args.len(), VSet::empty());
                self.stores.store_dirty = true;
            }
            let mut cur_args = std::mem::take(&mut entry.1);
            for (i, a) in args.iter().enumerate() {
                if self.stores.join_vset_into(&mut cur_args[i], a) {
                    self.stores.store_dirty = true;
                }
            }
            self.stores.widened_in.get_mut(target).unwrap().1 = cur_args;
        } else {
            self.stores
                .widened_in
                .insert(target.clone(), (conc, args.to_vec()));
            self.stores.store_dirty = true;
        }
        if !self.effect_handlers.is_empty() {
            let incoming = self.effect_handlers.clone();
            let mut frames = self
                .stores
                .widened_handlers
                .remove(target)
                .unwrap_or_default();
            for mut frame in incoming {
                frame.widened = true;
                if let Some(existing) = frames.iter_mut().find(|f| {
                    f.owner == frame.owner
                        && f.site == frame.site
                        && f.label == frame.label
                        && f.abort_mask == frame.abort_mask
                        && f.capture_mask == frame.capture_mask
                }) {
                    existing.widened = true;
                    if self.stores.join_vset_into(&mut existing.handler, &frame.handler) {
                        self.stores.store_dirty = true;
                    }
                } else {
                    frames.push(frame);
                    self.stores.store_dirty = true;
                }
            }
            self.stores.widened_handlers.insert(target.clone(), frames);
        }
    }

    fn opaque_method_entries(&self, cls: &str, slot: u16) -> Vec<(String, Vec<String>)> {
        self.env
            .class_all_methods
            .get(cls)
            .map(|ms| {
                ms.iter()
                    .filter(|(s, _, _)| *s == slot)
                    .map(|(_, m, subs)| (m.clone(), subs.clone()))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn apply_vals(&mut self, heads: VSet, args: Vec<VSet>, conc: Option<ConcKind>) -> Result<VSet> {
        if let Some(kind) = conc {
            self.saw_conc = true;
            for h in &heads.0 {
                if let AVal::Div(id) = h {
                    return Err(self.diverge_err(id, kind));
                }
            }
        }
        let mut out = VSet::empty();
        for head in heads.0 {
            let res = match head {
                AVal::Div(id) => {
                    if let Some(kind) = conc {
                        return Err(self.diverge_err(&id, kind));
                    }
                    VSet::single(AVal::Div(id))
                }
                AVal::ConcPrim(kind, mut prev) => {
                    prev.extend(args.iter().cloned());
                    if prev.len() < 2 {
                        VSet::single(AVal::ConcPrim(kind, prev))
                    } else {
                        let a0 = prev.remove(0);
                        let a1 = prev.remove(0);
                        let res = match kind {
                            ConcKind::WithBackground => {
                                let _ = self.force_thunk(a0, Some(ConcKind::WithBackground))?;
                                self.force_thunk(a1, conc)?
                            }
                            ConcKind::Spawn | ConcKind::Timeout => {
                                self.force_thunk(a1, Some(kind))?
                            }
                            ConcKind::Race => {
                                let r0 = self.force_thunk(a0, Some(ConcKind::Race))?;
                                let r1 = self.force_thunk(a1, Some(ConcKind::Race))?;
                                self.stores.vset_union(&r0, &r1)
                            }
                        };
                        if prev.is_empty() {
                            res
                        } else {
                            self.apply_vals(res, prev, conc)?
                        }
                    }
                }
                AVal::Clos { target, mut applied, suspended } => {
                    let Some((arity, _, _, _)) = self.lookup_fn(&target) else {
                        continue;
                    };
                    let arity = usize::from(arity);
                    applied.extend(args.iter().cloned());
                    if applied.len() < arity {
                        VSet::single(self.stores.make_clos(target, applied, suspended))
                    } else if applied.len() == arity {
                        if suspended {
                            VSet::single(self.stores.make_clos(target, applied, true))
                        } else {
                            self.eval_call(target, conc, applied)?
                        }
                    } else {
                        let rest = applied.split_off(arity);
                        let mid = self.eval_call(target, conc, applied)?;
                        self.apply_vals(mid, rest, conc)?
                    }
                }
                AVal::WidenedClos { target, applied_len, suspended } => {
                    let Some((arity, _, _, _)) = self.lookup_fn(&target) else {
                        continue;
                    };
                    let arity = usize::from(arity);
                    let mut prefix = self.stores.widened_clos_prefix(&target, applied_len);
                    prefix.extend(args.iter().cloned());
                    if prefix.len() < arity {
                        VSet::single(self.stores.make_clos(target, prefix, suspended))
                    } else if prefix.len() == arity {
                        if suspended {
                            VSet::single(self.stores.make_clos(target, prefix, true))
                        } else {
                            self.eval_call(target, conc, prefix)?
                        }
                    } else {
                        let rest = prefix.split_off(arity);
                        let mid = self.eval_call(target, conc, prefix)?;
                        self.apply_vals(mid, rest, conc)?
                    }
                }
                AVal::CtorFn(tag, arity, mut collected) => {
                    collected.extend(args.iter().cloned());
                    let arity_u = usize::from(arity);
                    if collected.len() < arity_u {
                        VSet::single(self.stores.make_ctor_fn(tag, arity, collected))
                    } else {
                        collected.truncate(arity_u);
                        VSet::single(self.stores.make_ctor(tag, collected))
                    }
                }
                AVal::WidenedCtorFn(tag, arity, len) => {
                    let mut collected = self
                        .stores
                        .widened_ctor_fn_args
                        .get(&(tag, arity, len))
                        .cloned()
                        .unwrap_or_default();
                    let len_u = usize::from(len);
                    if collected.len() < len_u {
                        collected.resize(len_u, VSet::empty());
                    }
                    collected.extend(args.iter().cloned());
                    let arity_u = usize::from(arity);
                    if collected.len() < arity_u {
                        VSet::single(self.stores.make_ctor_fn(tag, arity, collected))
                    } else {
                        collected.truncate(arity_u);
                        VSet::single(self.stores.make_ctor(tag, collected))
                    }
                }
                AVal::OpaqueMethod { cls, slot } => {
                    let methods = self.opaque_method_entries(&cls, slot);
                    let mut mout = VSet::empty();
                    for (method_id, sub_classes) in methods {
                        if let Some(kind) = conc {
                            if self.env.uncancellable_div.contains(&method_id) {
                                return Err(self.diverge_err(&method_id, kind));
                            }
                        }
                        if self.env.fns.contains_key(&method_id) {
                            let mut call_args: Vec<VSet> = sub_classes
                                .iter()
                                .map(|sc| VSet::single(AVal::OpaqueDict(sc.clone())))
                                .collect();
                            call_args.extend(args.iter().cloned());
                            let mhead = self.eval_fn_ref(FnRef::Global(method_id), conc)?;
                            let r = self.apply_vals(mhead, call_args, conc)?;
                            self.stores.join_vset_into(&mut mout, &r);
                        }
                    }
                    mout
                }
                AVal::ResumeCont(owner, site) => {
                    let key = (owner, site);
                    if let Some(arg0) = args.first() {
                        let mut existing = self
                            .stores
                            .eff_resume_vals
                            .get(&key)
                            .cloned()
                            .unwrap_or_else(VSet::empty);
                        if self.stores.join_vset_into(&mut existing, arg0) {
                            self.stores.store_dirty = true;
                            self.stores.eff_resume_vals.insert(key.clone(), existing);
                        }
                    }
                    if let Some(kind) = conc {
                        if self
                            .stores
                            .eff_resume_conc
                            .get(&key)
                            .copied()
                            .flatten()
                            .is_none()
                        {
                            self.stores.eff_resume_conc.insert(key.clone(), Some(kind));
                            self.stores.store_dirty = true;
                        }
                    }
                    self.stores
                        .eff_handle_out
                        .get(&key)
                        .cloned()
                        .unwrap_or_else(VSet::empty)
                }
                AVal::ForeignBox => {
                    let heap = self.stores.foreign_heap.clone();
                    if heap.0.is_empty() {
                        VSet::single(AVal::ForeignBox)
                    } else {
                        self.apply_vals(heap, args.clone(), conc)?
                    }
                }
                other => {
                    let _ = other;
                    VSet::empty()
                }
            };
            self.stores.join_vset_into(&mut out, &res);
        }
        Ok(out)
    }

    fn force_thunk(&mut self, vals: VSet, conc: Option<ConcKind>) -> Result<VSet> {
        if let Some(kind) = conc {
            self.saw_conc = true;
            for v in &vals.0 {
                if let AVal::Div(id) = v {
                    return Err(self.diverge_err(id, kind));
                }
            }
        }
        let mut out = VSet::empty();
        for v in vals.0 {
            let res = match v {
                AVal::Div(id) => {
                    if let Some(kind) = conc {
                        return Err(self.diverge_err(&id, kind));
                    }
                    VSet::single(AVal::Div(id))
                }
                AVal::Clos { target, mut applied, suspended } => {
                    let Some((arity, _, _, _)) = self.lookup_fn(&target) else {
                        continue;
                    };
                    let arity = usize::from(arity);
                    if suspended && applied.len() == arity {
                        self.eval_call(target, conc, applied)?
                    } else if !suspended && applied.len() + 1 == arity {
                        applied.push(VSet::empty());
                        self.eval_call(target, conc, applied)?
                    } else {
                        VSet::single(self.stores.make_clos(target, applied, suspended))
                    }
                }
                AVal::WidenedClos { target, applied_len, suspended } => {
                    let Some((arity, _, _, _)) = self.lookup_fn(&target) else {
                        continue;
                    };
                    let arity = usize::from(arity);
                    let mut prefix = self.stores.widened_clos_prefix(&target, applied_len);
                    if suspended && prefix.len() == arity {
                        self.eval_call(target, conc, prefix)?
                    } else if !suspended && prefix.len() + 1 == arity {
                        prefix.push(VSet::empty());
                        self.eval_call(target, conc, prefix)?
                    } else {
                        VSet::single(AVal::WidenedClos { target, applied_len, suspended })
                    }
                }
                AVal::OpaqueMethod { cls, slot } => {
                    let methods = self.opaque_method_entries(&cls, slot);
                    let mut mout = VSet::empty();
                    for (method_id, sub_classes) in methods {
                        if let Some(kind) = conc {
                            if self.env.uncancellable_div.contains(&method_id) {
                                return Err(self.diverge_err(&method_id, kind));
                            }
                        }
                        if self.env.fns.contains_key(&method_id) {
                            let sub_args: Vec<VSet> = sub_classes
                                .iter()
                                .map(|sc| VSet::single(AVal::OpaqueDict(sc.clone())))
                                .collect();
                            let mhead = self.eval_fn_ref(FnRef::Global(method_id), conc)?;
                            let applied_head = if sub_args.is_empty() {
                                mhead
                            } else {
                                self.apply_vals(mhead, sub_args, conc)?
                            };
                            let forced = self.force_thunk(applied_head, conc)?;
                            self.stores.join_vset_into(&mut mout, &forced);
                        }
                    }
                    mout
                }
                AVal::ForeignBox => {
                    let heap = self.stores.foreign_heap.clone();
                    if heap.0.is_empty() {
                        VSet::single(AVal::ForeignBox)
                    } else {
                        self.force_thunk(heap, conc)?
                    }
                }
                other => VSet::single(other),
            };
            self.stores.join_vset_into(&mut out, &res);
        }
        Ok(out)
    }

    fn force_erased(&mut self, vals: VSet, conc: Option<ConcKind>) -> Result<VSet> {
        if let Some(kind) = conc {
            self.saw_conc = true;
            for v in &vals.0 {
                if let AVal::Div(id) = v {
                    return Err(self.diverge_err(id, kind));
                }
            }
        }
        let mut out = VSet::empty();
        for v in vals.0 {
            let res = match v {
                AVal::Div(id) => {
                    if let Some(kind) = conc {
                        return Err(self.diverge_err(&id, kind));
                    }
                    VSet::single(AVal::Div(id))
                }
                AVal::Clos { target, applied, suspended: true } => {
                    let Some((arity, _, _, _)) = self.lookup_fn(&target) else {
                        continue;
                    };
                    if applied.len() == usize::from(arity) {
                        self.eval_call(target, conc, applied)?
                    } else {
                        VSet::single(self.stores.make_clos(target, applied, true))
                    }
                }
                AVal::WidenedClos { target, applied_len, suspended: true } => {
                    let Some((arity, _, _, _)) = self.lookup_fn(&target) else {
                        continue;
                    };
                    let prefix = self.stores.widened_clos_prefix(&target, applied_len);
                    if prefix.len() == usize::from(arity) {
                        self.eval_call(target, conc, prefix)?
                    } else {
                        VSet::single(AVal::WidenedClos { target, applied_len, suspended: true })
                    }
                }
                AVal::OpaqueMethod { cls, slot } => {
                    let methods = self.opaque_method_entries(&cls, slot);
                    let mut mout = VSet::empty();
                    for (method_id, sub_classes) in methods {
                        if let Some(kind) = conc {
                            if self.env.uncancellable_div.contains(&method_id) {
                                return Err(self.diverge_err(&method_id, kind));
                            }
                        }
                        if self.env.fns.contains_key(&method_id) {
                            let sub_args: Vec<VSet> = sub_classes
                                .iter()
                                .map(|sc| VSet::single(AVal::OpaqueDict(sc.clone())))
                                .collect();
                            let mhead = self.eval_fn_ref(FnRef::Global(method_id), conc)?;
                            let applied_head = if sub_args.is_empty() {
                                mhead
                            } else {
                                self.apply_vals(mhead, sub_args, conc)?
                            };
                            let forced = self.force_erased(applied_head, conc)?;
                            self.stores.join_vset_into(&mut mout, &forced);
                        }
                    }
                    mout
                }
                AVal::ForeignBox => {
                    let heap = self.stores.foreign_heap.clone();
                    if heap.0.is_empty() {
                        VSet::single(AVal::ForeignBox)
                    } else {
                        self.force_erased(heap, conc)?
                    }
                }
                other => VSet::single(other),
            };
            self.stores.join_vset_into(&mut out, &res);
        }
        Ok(out)
    }

    fn eval_dict_proj_vals(&mut self, dvs: VSet, slot: u16, conc: Option<ConcKind>) -> Result<VSet> {
        let mut out = VSet::empty();
        for dv in dvs.0 {
            let res = match dv {
                AVal::Dict { inst, subs } => {
                    let target = match inst {
                        DictTarget::Global(inst_id) => {
                            let Some(method_id) = self
                                .env
                                .inst_methods
                                .get(&inst_id)
                                .and_then(|ms| ms.get(usize::from(slot)))
                                .cloned()
                            else {
                                continue;
                            };
                            FnRef::Global(method_id)
                        }
                        DictTarget::Local { owner, slots } => {
                            let Some(&idx) = slots.get(usize::from(slot)) else {
                                continue;
                            };
                            FnRef::Local { owner, idx }
                        }
                    };
                    let mhead = self.eval_fn_ref(target, conc)?;
                    self.apply_vals(mhead, subs, conc)?
                }
                AVal::WidenedDict { inst } => {
                    let subs = self
                        .stores
                        .widened_dict_subs
                        .get(&inst)
                        .cloned()
                        .unwrap_or_default();
                    let target = match inst {
                        DictTarget::Global(inst_id) => {
                            let Some(method_id) = self
                                .env
                                .inst_methods
                                .get(&inst_id)
                                .and_then(|ms| ms.get(usize::from(slot)))
                                .cloned()
                            else {
                                continue;
                            };
                            FnRef::Global(method_id)
                        }
                        DictTarget::Local { owner, slots } => {
                            let Some(&idx) = slots.get(usize::from(slot)) else {
                                continue;
                            };
                            FnRef::Local { owner, idx }
                        }
                    };
                    let mhead = self.eval_fn_ref(target, conc)?;
                    self.apply_vals(mhead, subs, conc)?
                }
                AVal::OpaqueDict(cls) => {
                    if let Some(kind) = conc {
                        self.saw_conc = true;
                        if let Some(ms) = self.env.class_all_methods.get(&cls) {
                            for (s, m, _) in ms {
                                if *s == slot && self.env.uncancellable_div.contains(m) {
                                    return Err(self.diverge_err(m, kind));
                                }
                            }
                        }
                    }
                    VSet::single(AVal::OpaqueMethod { cls, slot })
                }
                AVal::ForeignBox => {
                    let heap = self.stores.foreign_heap.clone();
                    let mut projected = if heap.0.is_empty() {
                        VSet::empty()
                    } else {
                        self.eval_dict_proj_vals(heap, slot, conc)?
                    };
                    self.stores.insert_aval(&mut projected, AVal::ForeignBox);
                    projected
                }
                _ => VSet::empty(),
            };
            self.stores.join_vset_into(&mut out, &res);
        }
        Ok(out)
    }

    fn closure_remaining_arity(&self, av: &AVal) -> Option<usize> {
        match av {
            AVal::Clos { target, applied, .. } => {
                let (arity, _, _, _) = self.lookup_fn(target)?;
                Some(usize::from(arity).saturating_sub(applied.len()))
            }
            AVal::WidenedClos { target, applied_len, .. } => {
                let (arity, _, _, _) = self.lookup_fn(target)?;
                Some(usize::from(arity).saturating_sub(usize::from(*applied_len)))
            }
            _ => None,
        }
    }

    #[allow(clippy::type_complexity)]
    fn eval_expr(
        &mut self,
        e: &'a CExpr,
        cur_fn: &FnRef,
        lex_env: &mut HashMap<u32, VSet>,
        joins: &mut HashMap<u32, (&'a [u32], &'a CExpr, HashMap<u32, VSet>)>,
        active_jumps: &mut HashSet<u32>,
        conc: Option<ConcKind>,
    ) -> Result<VSet> {
        match e {
            CExpr::Triv => Ok(VSet::empty()),
            CExpr::Var(v) => Ok(lex_env.get(v).cloned().unwrap_or_else(VSet::empty)),
            CExpr::Fn(id) => self.eval_fn_ref(FnRef::Global(id.clone()), conc),
            CExpr::LocalUnit(idx) => {
                let target = FnRef::Local {
                    owner: cur_fn.span_owner().to_string(),
                    idx: *idx,
                };
                self.eval_fn_ref(target, conc)
            }
            CExpr::Div(id) => {
                if let Some(kind) = conc {
                    self.saw_conc = true;
                    return Err(self.diverge_err(id, kind));
                }
                Ok(VSet::single(AVal::Div(id.clone())))
            }
            CExpr::ConcPrim(kind) => Ok(VSet::single(AVal::ConcPrim(*kind, Vec::new()))),
            CExpr::InConc(kind, inner) => {
                self.saw_conc = true;
                let inner_val =
                    self.eval_expr(inner, cur_fn, lex_env, joins, active_jumps, Some(*kind))?;
                self.force_thunk(inner_val, Some(*kind))
            }
            CExpr::ForceThunk(inner) => {
                let inner_val = self.eval_expr(inner, cur_fn, lex_env, joins, active_jumps, conc)?;
                self.force_thunk(inner_val, conc)
            }
            CExpr::ForceErased(inner) => {
                let inner_val = self.eval_expr(inner, cur_fn, lex_env, joins, active_jumps, conc)?;
                self.force_erased(inner_val, conc)
            }
            CExpr::MkClos(id, env_exprs) => {
                let target = FnRef::Global(id.clone());
                let applied = env_exprs
                    .iter()
                    .map(|x| self.eval_expr(x, cur_fn, lex_env, joins, active_jumps, conc))
                    .collect::<Result<Vec<_>>>()?;
                let Some((arity, suspended, _, _)) = self.lookup_fn(&target) else {
                    if self.env.uncancellable_div.contains(id.as_str()) {
                        return Ok(VSet::single(AVal::Div(id.clone())));
                    }
                    return Ok(VSet::empty());
                };
                if applied.len() == usize::from(arity) && !suspended {
                    self.eval_call(target, conc, applied)
                } else {
                    Ok(VSet::single(self.stores.make_clos(target, applied, suspended)))
                }
            }
            CExpr::MkLocalClos(idx, env_exprs) => {
                let target = FnRef::Local {
                    owner: cur_fn.span_owner().to_string(),
                    idx: *idx,
                };
                let applied = env_exprs
                    .iter()
                    .map(|x| self.eval_expr(x, cur_fn, lex_env, joins, active_jumps, conc))
                    .collect::<Result<Vec<_>>>()?;
                let Some((arity, suspended, _, _)) = self.lookup_fn(&target) else {
                    return Ok(VSet::empty());
                };
                if applied.len() == usize::from(arity) && !suspended {
                    self.eval_call(target, conc, applied)
                } else {
                    Ok(VSet::single(self.stores.make_clos(target, applied, suspended)))
                }
            }
            CExpr::Lam { .. } => Ok(VSet::empty()),
            CExpr::App(head, args) => {
                let hv = self.eval_expr(head, cur_fn, lex_env, joins, active_jumps, conc)?;
                let avs = args
                    .iter()
                    .map(|a| self.eval_expr(a, cur_fn, lex_env, joins, active_jumps, conc))
                    .collect::<Result<Vec<_>>>()?;
                self.apply_vals(hv, avs, conc)
            }
            CExpr::Dict { inst, subs } => {
                let sub_vals = subs
                    .iter()
                    .map(|s| self.eval_expr(s, cur_fn, lex_env, joins, active_jumps, conc))
                    .collect::<Result<Vec<_>>>()?;
                Ok(VSet::single(self.stores.make_dict(DictTarget::Global(inst.clone()), sub_vals)))
            }
            CExpr::LocalDict(slots, subs) => {
                let sub_vals = subs
                    .iter()
                    .map(|s| self.eval_expr(s, cur_fn, lex_env, joins, active_jumps, conc))
                    .collect::<Result<Vec<_>>>()?;
                Ok(VSet::single(self.stores.make_dict(
                    DictTarget::Local {
                        owner: cur_fn.span_owner().to_string(),
                        slots: slots.clone(),
                    },
                    sub_vals,
                )))
            }
            CExpr::OpaqueDict(cls) => Ok(VSet::single(AVal::OpaqueDict(cls.clone()))),
            CExpr::DictProj(dict_expr, slot) => {
                let dvs = self.eval_expr(dict_expr, cur_fn, lex_env, joins, active_jumps, conc)?;
                self.eval_dict_proj_vals(dvs, *slot, conc)
            }
            CExpr::CtorFn(tag, arity) => Ok(VSet::single(AVal::CtorFn(*tag, *arity, Vec::new()))),
            CExpr::Ctor(tag, fields) => {
                let fvals = fields
                    .iter()
                    .map(|f| self.eval_expr(f, cur_fn, lex_env, joins, active_jumps, conc))
                    .collect::<Result<Vec<_>>>()?;
                Ok(VSet::single(self.stores.make_ctor(*tag, fvals)))
            }
            CExpr::Proj(inner, tag_filter, slot) => {
                let ivs = self.eval_expr(inner, cur_fn, lex_env, joins, active_jumps, conc)?;
                let mut out = VSet::empty();
                let s = usize::from(*slot);
                for v in ivs.0 {
                    match v {
                        AVal::Ctor { tag, fields }
                            if tag_filter.is_none_or(|want| want == tag) =>
                        {
                            if let Some(fv) = fields.get(s) {
                                self.stores.join_vset_into(&mut out, fv);
                            }
                        }
                        AVal::WidenedCtor { tag }
                            if tag_filter.is_none_or(|want| want == tag) =>
                        {
                            if let Some(fv) = self
                                .stores
                                .widened_ctor_fields
                                .get(&tag)
                                .and_then(|fs| fs.get(s))
                                .cloned()
                            {
                                self.stores.join_vset_into(&mut out, &fv);
                            }
                        }
                        AVal::Cell(owner, site) if tag_filter.is_none() && *slot == 0 => {
                            if let Some(stored) = self.stores.cell_store.get(&(owner, site)).cloned() {
                                self.stores.join_vset_into(&mut out, &stored);
                            }
                        }
                        AVal::ForeignBox => {
                            let heap = self.stores.foreign_heap.clone();
                            self.stores.join_vset_into(&mut out, &heap);
                            self.stores.insert_aval(&mut out, AVal::ForeignBox);
                        }
                        _ => {}
                    }
                }
                Ok(out)
            }
            CExpr::Seq(effects, ret) => {
                for eff in effects {
                    let _ = self.eval_expr(eff, cur_fn, lex_env, joins, active_jumps, conc)?;
                }
                self.eval_expr(ret, cur_fn, lex_env, joins, active_jumps, conc)
            }
            CExpr::Join(arms) => {
                let mut out = VSet::empty();
                for arm in arms {
                    let v = self.eval_expr(arm, cur_fn, lex_env, joins, active_jumps, conc)?;
                    self.stores.join_vset_into(&mut out, &v);
                }
                Ok(out)
            }
            CExpr::Let(v, rhs, body) => {
                let rv = self.eval_expr(rhs, cur_fn, lex_env, joins, active_jumps, conc)?;
                let prev = lex_env.insert(*v, rv);
                let out = self.eval_expr(body, cur_fn, lex_env, joins, active_jumps, conc);
                if let Some(p) = prev {
                    lex_env.insert(*v, p);
                } else {
                    lex_env.remove(v);
                }
                out
            }
            CExpr::JoinPoint { id, params, body, rest } => {
                let prev = joins.insert(*id, (params.as_slice(), body.as_ref(), lex_env.clone()));
                let out = self.eval_expr(rest, cur_fn, lex_env, joins, active_jumps, conc);
                if let Some(p) = prev {
                    joins.insert(*id, p);
                } else {
                    joins.remove(id);
                }
                out
            }
            CExpr::Jump(id, args) => {
                let avs = args
                    .iter()
                    .map(|a| self.eval_expr(a, cur_fn, lex_env, joins, active_jumps, conc))
                    .collect::<Result<Vec<_>>>()?;
                let key = (cur_fn.clone(), *id);
                if !active_jumps.insert(*id) {
                    if let Some((wconc, mut wargs)) = self.stores.join_in.remove(&key) {
                        let new_conc = if wconc.is_none() && conc.is_some() {
                            self.stores.store_dirty = true;
                            conc
                        } else {
                            wconc
                        };
                        if self.stores.join_vset_vec(&mut wargs, &avs) {
                            self.stores.store_dirty = true;
                        }
                        self.stores.join_in.insert(key.clone(), (new_conc, wargs));
                    } else {
                        self.stores.join_in.insert(key.clone(), (conc, avs));
                        self.stores.store_dirty = true;
                    }
                    return Ok(self
                        .stores
                        .join_out
                        .get(&key)
                        .cloned()
                        .unwrap_or_else(VSet::empty));
                }
                let res = if let Some(&(params, body, ref saved_env)) = joins.get(id) {
                    let (eff_conc, mut merged_avs) =
                        if let Some((wconc, wargs)) = self.stores.join_in.get(&key).cloned() {
                            let mut merged = avs;
                            let target_len = merged.len().max(wargs.len()).max(params.len());
                            merged.resize(target_len, VSet::empty());
                            for (i, wv) in wargs.iter().enumerate() {
                                self.stores.join_vset_into(&mut merged[i], wv);
                            }
                            (conc.or(wconc), merged)
                        } else {
                            (conc, avs)
                        };
                    if merged_avs.len() < params.len() {
                        merged_avs.resize(params.len(), VSet::empty());
                    }
                    let mut jump_env = saved_env.clone();
                    for (&p, v) in params.iter().zip(merged_avs) {
                        jump_env.insert(p, v);
                    }
                    let body_res =
                        self.eval_expr(body, cur_fn, &mut jump_env, joins, active_jumps, eff_conc)?;
                    let mut cur_out = self
                        .stores
                        .join_out
                        .get(&key)
                        .cloned()
                        .unwrap_or_else(VSet::empty);
                    if self.stores.join_vset_into(&mut cur_out, &body_res) {
                        self.stores.store_dirty = true;
                        self.stores.join_out.insert(key, cur_out.clone());
                    }
                    Ok(cur_out)
                } else {
                    Ok(VSet::empty())
                };
                active_jumps.remove(id);
                res
            }
            CExpr::CellAlloc(site) => Ok(VSet::single(AVal::Cell(cur_fn.clone(), *site))),
            CExpr::CellInit(var_id, val_expr) => {
                let val = self.eval_expr(val_expr, cur_fn, lex_env, joins, active_jumps, conc)?;
                let cells: Vec<(FnRef, u32)> = lex_env
                    .get(var_id)
                    .map(|vs| {
                        vs.0.iter()
                            .filter_map(|av| match av {
                                AVal::Cell(f, s) => Some((f.clone(), *s)),
                                _ => None,
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                for key in cells {
                    let mut existing = self
                        .stores
                        .cell_store
                        .get(&key)
                        .cloned()
                        .unwrap_or_else(VSet::empty);
                    if self.stores.join_vset_into(&mut existing, &val) {
                        self.stores.store_dirty = true;
                        self.stores.cell_store.insert(key, existing);
                    }
                }
                Ok(val)
            }
            CExpr::CellRead(cell_expr, is_demand) => {
                let cvs = self.eval_expr(cell_expr, cur_fn, lex_env, joins, active_jumps, conc)?;
                let mut out = VSet::empty();
                for av in cvs.0 {
                    match av {
                        AVal::Cell(owner, site) => {
                            let stored = self
                                .stores
                                .cell_store
                                .get(&(owner, site))
                                .cloned()
                                .unwrap_or_else(VSet::empty);
                            let val = if *is_demand {
                                self.force_thunk(stored, conc)?
                            } else {
                                stored
                            };
                            self.stores.join_vset_into(&mut out, &val);
                        }
                        AVal::ForeignBox => {
                            let heap = self.stores.foreign_heap.clone();
                            let val = if *is_demand {
                                self.force_thunk(heap, conc)?
                            } else {
                                heap
                            };
                            self.stores.join_vset_into(&mut out, &val);
                            self.stores.insert_aval(&mut out, AVal::ForeignBox);
                        }
                        _ => {}
                    }
                }
                Ok(out)
            }
            CExpr::ForeignCall(args) => {
                for a in args {
                    let av = self.eval_expr(a, cur_fn, lex_env, joins, active_jumps, conc)?;
                    self.stores.absorb_into_foreign_heap(&av);
                }
                let mut out = self.stores.foreign_heap.clone();
                self.stores.insert_aval(&mut out, AVal::ForeignBox);
                Ok(out)
            }
            CExpr::Handle {
                site,
                label,
                abort_lo,
                abort_hi,
                capture_lo,
                capture_hi,
                handler,
                body,
            } => {
                let hval = self.eval_expr(handler, cur_fn, lex_env, joins, active_jumps, conc)?;
                let key = (cur_fn.clone(), *site);
                let resume_conc = self.stores.eff_resume_conc.get(&key).copied().flatten();
                let body_conc = conc.or(resume_conc);
                let frame = HandlerFrame {
                    owner: cur_fn.clone(),
                    site: *site,
                    label: label.clone(),
                    abort_mask: u64::from(*abort_lo) | (u64::from(*abort_hi) << 32),
                    capture_mask: u64::from(*capture_lo) | (u64::from(*capture_hi) << 32),
                    handler: hval,
                    widened: false,
                };
                self.effect_handlers.push(frame);
                let body_res = self.eval_expr(body, cur_fn, lex_env, joins, active_jumps, body_conc);
                self.effect_handlers.pop();
                let body_val = body_res?;
                let mut handle_out = self
                    .stores
                    .eff_handle_out
                    .get(&key)
                    .cloned()
                    .unwrap_or_else(VSet::empty);
                if self.stores.join_vset_into(&mut handle_out, &body_val) {
                    self.stores.store_dirty = true;
                    self.stores.eff_handle_out.insert(key.clone(), handle_out);
                }
                let mut out = body_val;
                if let Some(abort_val) = self.stores.eff_abort_out.get(&key).cloned() {
                    self.stores.join_vset_into(&mut out, &abort_val);
                }
                Ok(out)
            }
            CExpr::Perform { label, slot, args } => {
                let avs = args
                    .iter()
                    .map(|a| self.eval_expr(a, cur_fn, lex_env, joins, active_jumps, conc))
                    .collect::<Result<Vec<_>>>()?;
                let perf_wild = eff_label_is_wildcard(label);
                let match_indices: Vec<usize> = self
                    .effect_handlers
                    .iter()
                    .enumerate()
                    .rev()
                    .filter(|(_, f)| eff_labels_match(&f.label, label))
                    .map(|(i, _)| i)
                    .collect();
                if match_indices.is_empty() {
                    return Ok(VSet::empty());
                }
                let mut out = VSet::empty();
                let slot_u = usize::from(*slot);
                let bit = 1u64 << (*slot).min(63);
                for idx in match_indices {
                    let saved_suffix = self.effect_handlers.split_off(idx);
                    let frame = saved_suffix[0].clone();
                    let step_res = (|| -> Result<()> {
                        let mut clauses = VSet::empty();
                        for hv in &frame.handler.0 {
                            match hv {
                                AVal::Ctor { fields, .. } => {
                                    if let Some(c) = fields.get(slot_u) {
                                        self.stores.join_vset_into(&mut clauses, c);
                                    }
                                }
                                AVal::WidenedCtor { tag } => {
                                    if let Some(c) = self
                                        .stores
                                        .widened_ctor_fields
                                        .get(tag)
                                        .and_then(|fs| fs.get(slot_u))
                                        .cloned()
                                    {
                                        self.stores.join_vset_into(&mut clauses, &c);
                                    }
                                }
                                AVal::Clos { .. } | AVal::WidenedClos { .. } if *slot == 0 => {
                                    self.stores.insert_aval(&mut clauses, hv.clone());
                                }
                                AVal::ForeignBox => {
                                    let heap = self.stores.foreign_heap.clone();
                                    self.stores.join_vset_into(&mut clauses, &heap);
                                }
                                _ => {}
                            }
                        }
                        let key = (frame.owner.clone(), frame.site);
                        let may_abort_or_capture =
                            ((frame.abort_mask | frame.capture_mask) & bit) != 0;
                        for cv in clauses.0 {
                            let rem = self.closure_remaining_arity(&cv);
                            let mut call_args = avs.clone();
                            if rem == Some(avs.len() + 1) {
                                call_args.push(VSet::single(AVal::ResumeCont(
                                    frame.owner.clone(),
                                    frame.site,
                                )));
                            }
                            let cr = self.apply_vals(VSet::single(cv), call_args, conc)?;
                            if may_abort_or_capture {
                                let mut ab = self
                                    .stores
                                    .eff_abort_out
                                    .get(&key)
                                    .cloned()
                                    .unwrap_or_else(VSet::empty);
                                if self.stores.join_vset_into(&mut ab, &cr) {
                                    self.stores.store_dirty = true;
                                    self.stores.eff_abort_out.insert(key.clone(), ab);
                                }
                            } else {
                                self.stores.join_vset_into(&mut out, &cr);
                            }
                        }
                        if let Some(resumed) = self.stores.eff_resume_vals.get(&key).cloned() {
                            self.stores.join_vset_into(&mut out, &resumed);
                        }
                        Ok(())
                    })();
                    self.effect_handlers.extend(saved_suffix);
                    step_res?;
                    if !perf_wild && !eff_label_is_wildcard(&frame.label) && !frame.widened {
                        break;
                    }
                }
                Ok(out)
            }
        }
    }
}

fn scan_expr_reach_flags(
    e: &CExpr,
    saw_conc: &mut bool,
    saw_div: &mut bool,
    refs: &mut Vec<String>,
    visited_classes: &mut HashSet<String>,
    env: &CancelEnv<'_>,
) {
    match e {
        CExpr::ConcPrim(_) => *saw_conc = true,
        CExpr::InConc(_, x) => {
            *saw_conc = true;
            scan_expr_reach_flags(x, saw_conc, saw_div, refs, visited_classes, env);
        }
        CExpr::Div(_) => *saw_div = true,
        CExpr::Fn(id) => refs.push(id.clone()),
        CExpr::MkClos(id, xs) => {
            refs.push(id.clone());
            for x in xs {
                scan_expr_reach_flags(x, saw_conc, saw_div, refs, visited_classes, env);
            }
        }
        CExpr::Dict { inst, subs } => {
            if let Some(ms) = env.inst_methods.get(inst) {
                refs.extend(ms.iter().cloned());
            }
            for s in subs {
                scan_expr_reach_flags(s, saw_conc, saw_div, refs, visited_classes, env);
            }
        }
        CExpr::OpaqueDict(cls) => {
            let mut cls_queue = vec![cls.clone()];
            while let Some(cur_cls) = cls_queue.pop() {
                if !visited_classes.insert(cur_cls.clone()) {
                    continue;
                }
                if let Some(ms) = env.class_all_methods.get(&cur_cls) {
                    for (_, m, sub_classes) in ms {
                        refs.push(m.clone());
                        for sc in sub_classes {
                            if !visited_classes.contains(sc) {
                                cls_queue.push(sc.clone());
                            }
                        }
                    }
                }
            }
        }
        CExpr::ForceThunk(x)
        | CExpr::ForceErased(x)
        | CExpr::DictProj(x, _)
        | CExpr::Proj(x, ..)
        | CExpr::CellRead(x, _)
        | CExpr::CellInit(_, x)
        | CExpr::Lam { body: x, .. } => {
            scan_expr_reach_flags(x, saw_conc, saw_div, refs, visited_classes, env)
        }
        CExpr::MkLocalClos(_, xs)
        | CExpr::LocalDict(_, xs)
        | CExpr::Ctor(_, xs)
        | CExpr::Join(xs)
        | CExpr::Jump(_, xs)
        | CExpr::ForeignCall(xs)
        | CExpr::Perform { args: xs, .. } => {
            for x in xs {
                scan_expr_reach_flags(x, saw_conc, saw_div, refs, visited_classes, env);
            }
        }
        CExpr::App(h, xs) => {
            scan_expr_reach_flags(h, saw_conc, saw_div, refs, visited_classes, env);
            for x in xs {
                scan_expr_reach_flags(x, saw_conc, saw_div, refs, visited_classes, env);
            }
        }
        CExpr::Seq(es, r) => {
            for x in es {
                scan_expr_reach_flags(x, saw_conc, saw_div, refs, visited_classes, env);
            }
            scan_expr_reach_flags(r, saw_conc, saw_div, refs, visited_classes, env);
        }
        CExpr::Let(_, r, b) => {
            scan_expr_reach_flags(r, saw_conc, saw_div, refs, visited_classes, env);
            scan_expr_reach_flags(b, saw_conc, saw_div, refs, visited_classes, env);
        }
        CExpr::JoinPoint { body, rest, .. } => {
            scan_expr_reach_flags(body, saw_conc, saw_div, refs, visited_classes, env);
            scan_expr_reach_flags(rest, saw_conc, saw_div, refs, visited_classes, env);
        }
        CExpr::Handle { handler, body, .. } => {
            scan_expr_reach_flags(handler, saw_conc, saw_div, refs, visited_classes, env);
            scan_expr_reach_flags(body, saw_conc, saw_div, refs, visited_classes, env);
        }
        _ => {}
    }
}

fn root_needs_check(root_id: &str, env: &CancelEnv<'_>) -> bool {
    let mut visited: HashSet<String> = HashSet::new();
    let mut visited_classes: HashSet<String> = HashSet::new();
    let mut stack = vec![root_id.to_string()];
    let mut saw_conc = false;
    let mut saw_div = false;
    while let Some(cur) = stack.pop() {
        if !visited.insert(cur.clone()) {
            continue;
        }
        if env.uncancellable_div.contains(&cur) {
            saw_div = true;
        }
        if let Some(cfn) = env.fns.get(&cur) {
            let mut next = Vec::new();
            scan_expr_reach_flags(
                &cfn.body,
                &mut saw_conc,
                &mut saw_div,
                &mut next,
                &mut visited_classes,
                env,
            );
            for loc in &cfn.locals {
                scan_expr_reach_flags(
                    &loc.body,
                    &mut saw_conc,
                    &mut saw_div,
                    &mut next,
                    &mut visited_classes,
                    env,
                );
            }
            if saw_conc && saw_div {
                return true;
            }
            stack.extend(next);
        }
    }
    saw_conc && saw_div
}

pub(crate) fn check_cancellable_flows(
    env: &CancelEnv<'_>,
    owned_fns: &HashSet<String>,
) -> Result<()> {
    let mut roots: Vec<&String> = owned_fns
        .iter()
        .filter(|id| env.fns.contains_key(id.as_str()))
        .collect();
    roots.sort();
    for root_id in roots {
        if !root_needs_check(root_id, env) {
            continue;
        }
        let cfn = &env.fns[root_id];
        let root_ref = FnRef::Global(root_id.clone());
        let root_span = env
            .spans
            .get(root_id)
            .copied()
            .unwrap_or_else(|| Span::new(0, 0));
        let mut stores = AbstractStores::new();
        let init_args = vec![VSet::empty(); usize::from(cfn.arity)];
        let mut converged = false;
        let mut saw_conc = false;
        for _ in 0..MAX_FIXPOINT_ITERS {
            stores.store_dirty = false;
            let mut ev = Evaluator {
                env,
                stores: &mut stores,
                exact_memo: HashMap::new(),
                exact_counts: HashMap::new(),
                call_stack: Vec::new(),
                effect_handlers: Vec::new(),
                current_owner: root_id.clone(),
                root_span,
                saw_conc: false,
            };
            let _ = ev.eval_call(root_ref.clone(), None, init_args.clone())?;
            let widened_entries: Vec<(FnRef, (Option<ConcKind>, Vec<VSet>))> = ev
                .stores
                .widened_in
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            for (target, (wconc, wargs)) in widened_entries {
                ev.effect_handlers = ev
                    .stores
                    .widened_handlers
                    .get(&target)
                    .cloned()
                    .unwrap_or_default();
                let res = ev.eval_fn_body(target.clone(), wconc, wargs);
                ev.effect_handlers.clear();
                let res = res?;
                let mut cur_out = ev
                    .stores
                    .widened_out
                    .get(&target)
                    .cloned()
                    .unwrap_or_else(VSet::empty);
                if ev.stores.join_vset_into(&mut cur_out, &res) {
                    ev.stores.store_dirty = true;
                    ev.stores.widened_out.insert(target, cur_out);
                }
            }
            saw_conc |= ev.saw_conc;
            if !stores.store_dirty {
                converged = true;
                break;
            }
        }
        if !converged && saw_conc {
            if let Some(div) = env.uncancellable_div.iter().min() {
                return Err(Error::at(
                    root_span,
                    format!(
                        "cannot run `{div}` inside `cancellable scope`: abstract flow analysis in `{root_id}` did not converge and `{div}` reaches uncancellable `#[diverges]`"
                    ),
                ));
            }
            return Err(Error::at(
                root_span,
                format!(
                    "`run-blocking` cannot be used inside `cancellable scope`: abstract flow analysis in `{root_id}` did not converge"
                ),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_decode_roundtrip_and_alpha_canonicalization() {
        let f1 = CFn {
            arity: 2,
            suspended: false,
            locals: vec![CLocalFn {
                arity: 2,
                suspended: true,
                body: CExpr::InConc(
                    ConcKind::WithBackground,
                    Box::new(CExpr::App(
                        Box::new(CExpr::DictProj(Box::new(CExpr::OpaqueDict("M.Cls".into())), 0)),
                        vec![CExpr::Var(1), CExpr::Div("M.spin".into())],
                    )),
                ),
            }],
            body: simplify_and_normalize(
                2,
                CExpr::Let(
                    99,
                    Box::new(CExpr::App(Box::new(CExpr::Var(0)), vec![CExpr::Var(1)])),
                    Box::new(CExpr::App(Box::new(CExpr::Var(0)), vec![CExpr::Var(99)])),
                ),
            ),
        };
        let enc = encode_cfn(&f1);
        let dec = decode_cfn(&enc).expect("decode must succeed");
        assert_eq!(f1, dec);
        let direct = CFn {
            arity: 2,
            suspended: false,
            locals: f1.locals.clone(),
            body: CExpr::App(
                Box::new(CExpr::Var(0)),
                vec![CExpr::App(Box::new(CExpr::Var(0)), vec![CExpr::Var(1)])],
            ),
        };
        assert_eq!(encode_cfn(&f1), encode_cfn(&direct));
    }

    #[test]
    fn loop_wrap_widening_terminates_and_separates_run_bg_from_noop() {
        let mut fns = HashMap::new();
        fns.insert(
            "M.run-bg".to_string(),
            CFn {
                arity: 1,
                suspended: false,
                locals: vec![],
                body: CExpr::InConc(ConcKind::WithBackground, Box::new(CExpr::Var(0))),
            },
        );
        fns.insert(
            "M.noop".to_string(),
            CFn {
                arity: 1,
                suspended: false,
                locals: vec![],
                body: CExpr::Triv,
            },
        );
        fns.insert(
            "M.spin".to_string(),
            CFn {
                arity: 1,
                suspended: false,
                locals: vec![],
                body: CExpr::Triv,
            },
        );
        fns.insert(
            "M.loop-wrap.lam0".to_string(),
            CFn {
                arity: 2,
                suspended: false,
                locals: vec![],
                body: CExpr::App(Box::new(CExpr::Var(0)), vec![CExpr::Var(1)]),
            },
        );
        fns.insert(
            "M.loop-wrap".to_string(),
            CFn {
                arity: 3,
                suspended: false,
                locals: vec![],
                body: CExpr::Join(vec![
                    CExpr::App(Box::new(CExpr::Var(1)), vec![CExpr::Var(2)]),
                    CExpr::App(
                        Box::new(CExpr::Fn("M.loop-wrap".to_string())),
                        vec![
                            CExpr::Triv,
                            CExpr::MkClos("M.loop-wrap.lam0".to_string(), vec![CExpr::Var(1)]),
                            CExpr::Var(2),
                        ],
                    ),
                ]),
            },
        );
        fns.insert(
            "M.main-safe".to_string(),
            CFn {
                arity: 0,
                suspended: false,
                locals: vec![],
                body: CExpr::App(
                    Box::new(CExpr::Fn("M.loop-wrap".to_string())),
                    vec![
                        CExpr::Triv,
                        CExpr::Fn("M.noop".to_string()),
                        CExpr::Fn("M.spin".to_string()),
                    ],
                ),
            },
        );
        fns.insert(
            "M.main-bad".to_string(),
            CFn {
                arity: 0,
                suspended: false,
                locals: vec![],
                body: CExpr::App(
                    Box::new(CExpr::Fn("M.loop-wrap".to_string())),
                    vec![
                        CExpr::Triv,
                        CExpr::Fn("M.run-bg".to_string()),
                        CExpr::Fn("M.spin".to_string()),
                    ],
                ),
            },
        );
        let uncancellable_div: HashSet<String> = ["M.spin".to_string()].into_iter().collect();
        let inst_methods = HashMap::new();
        let class_all_methods = HashMap::new();
        let spans = HashMap::new();
        let env = CancelEnv {
            fns: &fns,
            uncancellable_div: &uncancellable_div,
            inst_methods: &inst_methods,
            class_all_methods: &class_all_methods,
            spans: &spans,
        };
        let safe_owned: HashSet<String> = ["M.main-safe".to_string()].into_iter().collect();
        assert!(check_cancellable_flows(&env, &safe_owned).is_ok());
        let bad_owned: HashSet<String> = ["M.main-bad".to_string()].into_iter().collect();
        let err = check_cancellable_flows(&env, &bad_owned).unwrap_err();
        assert!(err.message.contains("cannot run") && err.message.contains("diverges"));
    }

    #[test]
    fn poly_budget_widening_catches_call_beyond_max_poly() {
        let mut fns = HashMap::new();
        fns.insert(
            "M.run-bg".to_string(),
            CFn {
                arity: 1,
                suspended: false,
                locals: vec![],
                body: CExpr::InConc(ConcKind::WithBackground, Box::new(CExpr::Var(0))),
            },
        );
        fns.insert(
            "M.noop".to_string(),
            CFn { arity: 1, suspended: false, locals: vec![], body: CExpr::Triv },
        );
        fns.insert(
            "M.ok-cb".to_string(),
            CFn { arity: 1, suspended: false, locals: vec![], body: CExpr::Triv },
        );
        fns.insert(
            "M.spin".to_string(),
            CFn { arity: 1, suspended: false, locals: vec![], body: CExpr::Triv },
        );
        fns.insert(
            "M.apply2".to_string(),
            CFn {
                arity: 2,
                suspended: false,
                locals: vec![],
                body: CExpr::App(Box::new(CExpr::Var(0)), vec![CExpr::Var(1)]),
            },
        );
        // 20 distinct calls via MkClos wrappers, #18 uses run-bg + spin (> MAX_POLY_CALLS=16).
        let mut effects = Vec::new();
        for i in 0..20usize {
            let wrap_id = format!("M.w{i}");
            fns.insert(
                wrap_id.clone(),
                CFn {
                    arity: 1,
                    suspended: false,
                    locals: vec![],
                    body: CExpr::App(Box::new(CExpr::Fn("M.noop".to_string())), vec![CExpr::Var(0)]),
                },
            );
            let runner = if i == 17 { "M.run-bg" } else { &wrap_id };
            let cb = if i == 17 { "M.spin" } else { "M.ok-cb" };
            effects.push(CExpr::App(
                Box::new(CExpr::Fn("M.apply2".to_string())),
                vec![CExpr::Fn(runner.to_string()), CExpr::Fn(cb.to_string())],
            ));
        }
        fns.insert(
            "M.main-poly-overflow".to_string(),
            CFn {
                arity: 0,
                suspended: false,
                locals: vec![],
                body: CExpr::Seq(effects, Box::new(CExpr::Triv)),
            },
        );
        let uncancellable_div: HashSet<String> = ["M.spin".to_string()].into_iter().collect();
        let inst_methods = HashMap::new();
        let class_all_methods = HashMap::new();
        let spans = HashMap::new();
        let env = CancelEnv {
            fns: &fns,
            uncancellable_div: &uncancellable_div,
            inst_methods: &inst_methods,
            class_all_methods: &class_all_methods,
            spans: &spans,
        };
        let owned: HashSet<String> = ["M.main-poly-overflow".to_string()].into_iter().collect();
        let err = check_cancellable_flows(&env, &owned).unwrap_err();
        assert!(err.message.contains("cannot run") && err.message.contains("diverges"));
    }

    #[test]
    fn widened_clos_converges_without_false_positive_and_preserves_applied_len() {
        // Exercises (1) fixpoint convergence on > MAX_CLOS_PER_TARGET closures
        // alongside an unrelated `M.spin` + `WithBackground` (previously risked
        // unconditional `return true` non-convergence), and (2) separate buckets
        // per `(target, applied_len)` so `len=1` and `len=2` partial closures stay sound.
        let mut fns = HashMap::new();
        fns.insert(
            "M.noop".to_string(),
            CFn { arity: 1, suspended: false, locals: vec![], body: CExpr::Triv },
        );
        fns.insert(
            "M.spin".to_string(),
            CFn { arity: 1, suspended: false, locals: vec![], body: CExpr::Triv },
        );
        fns.insert(
            "M.wrap".to_string(),
            CFn {
                arity: 2,
                suspended: false,
                locals: vec![],
                body: CExpr::App(Box::new(CExpr::Var(0)), vec![CExpr::Var(1)]),
            },
        );
        fns.insert(
            "M.loop-safe".to_string(),
            CFn {
                arity: 2,
                suspended: false,
                locals: vec![],
                body: CExpr::Join(vec![
                    CExpr::Var(1),
                    CExpr::App(
                        Box::new(CExpr::Fn("M.loop-safe".to_string())),
                        vec![
                            CExpr::Var(0),
                            CExpr::MkClos("M.wrap".to_string(), vec![CExpr::Var(1)]),
                        ],
                    ),
                ]),
            },
        );
        fns.insert(
            "M.main-safe".to_string(),
            CFn {
                arity: 0,
                suspended: false,
                locals: vec![],
                body: CExpr::Seq(
                    vec![CExpr::InConc(
                        ConcKind::WithBackground,
                        Box::new(CExpr::Fn("M.noop".to_string())),
                    )],
                    Box::new(CExpr::App(
                        Box::new(CExpr::Fn("M.loop-safe".to_string())),
                        vec![CExpr::Triv, CExpr::Fn("M.noop".to_string())],
                    )),
                ),
            },
        );
        // Partial app of M.pair3 at len=1 and len=2 joined in one VSet (> MAX_CLOS_PER_TARGET)
        fns.insert(
            "M.pair3".to_string(),
            CFn {
                arity: 3,
                suspended: false,
                locals: vec![],
                body: CExpr::App(Box::new(CExpr::Var(0)), vec![CExpr::Var(2)]),
            },
        );
        let mut arm1 = Vec::new();
        for i in 0..10usize {
            let dummy = format!("M.d{i}");
            fns.insert(
                dummy.clone(),
                CFn { arity: 1, suspended: false, locals: vec![], body: CExpr::Triv },
            );
            arm1.push(CExpr::App(
                Box::new(CExpr::MkClos(
                    "M.pair3".to_string(),
                    vec![CExpr::Fn(dummy)],
                )),
                vec![CExpr::Triv, CExpr::Fn("M.spin".to_string())],
            ));
        }
        arm1.push(CExpr::App(
            Box::new(CExpr::MkClos(
                "M.pair3".to_string(),
                vec![CExpr::Fn("M.noop".to_string()), CExpr::Triv],
            )),
            vec![CExpr::Fn("M.spin".to_string())],
        ));
        fns.insert(
            "M.main-len-split".to_string(),
            CFn {
                arity: 0,
                suspended: false,
                locals: vec![],
                body: CExpr::Join(vec![
                    CExpr::Seq(arm1, Box::new(CExpr::Triv)),
                    CExpr::InConc(
                        ConcKind::WithBackground,
                        Box::new(CExpr::Fn("M.spin".to_string())),
                    ),
                ]),
            },
        );
        let uncancellable_div: HashSet<String> = ["M.spin".to_string()].into_iter().collect();
        let inst_methods = HashMap::new();
        let class_all_methods = HashMap::new();
        let spans = HashMap::new();
        let env = CancelEnv {
            fns: &fns,
            uncancellable_div: &uncancellable_div,
            inst_methods: &inst_methods,
            class_all_methods: &class_all_methods,
            spans: &spans,
        };
        let safe: HashSet<String> = ["M.main-safe".to_string()].into_iter().collect();
        assert!(check_cancellable_flows(&env, &safe).is_ok());
        let bad: HashSet<String> = ["M.main-len-split".to_string()].into_iter().collect();
        assert!(check_cancellable_flows(&env, &bad).is_err());
    }

    #[test]
    fn ctor_fn_depth_clamping_converges() {
        let mut fns = HashMap::new();
        fns.insert(
            "M.spin".to_string(),
            CFn { arity: 1, suspended: false, locals: vec![], body: CExpr::Triv },
        );
        fns.insert(
            "M.pack-loop".to_string(),
            CFn {
                arity: 1,
                suspended: false,
                locals: vec![],
                body: CExpr::Join(vec![
                    CExpr::Var(0),
                    CExpr::App(
                        Box::new(CExpr::Fn("M.pack-loop".to_string())),
                        vec![CExpr::App(
                            Box::new(CExpr::CtorFn(0, 2)),
                            vec![CExpr::Var(0)],
                        )],
                    ),
                ]),
            },
        );
        fns.insert(
            "M.unwrap-and-run".to_string(),
            CFn {
                arity: 1,
                suspended: false,
                locals: vec![],
                body: CExpr::InConc(
                    ConcKind::WithBackground,
                    Box::new(CExpr::Proj(Box::new(CExpr::Var(0)), Some(0), 1)),
                ),
            },
        );
        fns.insert(
            "M.main-bad".to_string(),
            CFn {
                arity: 0,
                suspended: false,
                locals: vec![],
                body: CExpr::Let(
                    0,
                    Box::new(CExpr::App(
                        Box::new(CExpr::Fn("M.pack-loop".to_string())),
                        vec![CExpr::CtorFn(0, 2)],
                    )),
                    Box::new(CExpr::App(
                        Box::new(CExpr::Fn("M.unwrap-and-run".to_string())),
                        vec![CExpr::App(
                            Box::new(CExpr::Var(0)),
                            vec![CExpr::Fn("M.spin".to_string())],
                        )],
                    )),
                ),
            },
        );
        let uncancellable_div: HashSet<String> = ["M.spin".to_string()].into_iter().collect();
        let inst_methods = HashMap::new();
        let class_all_methods = HashMap::new();
        let spans = HashMap::new();
        let env = CancelEnv {
            fns: &fns,
            uncancellable_div: &uncancellable_div,
            inst_methods: &inst_methods,
            class_all_methods: &class_all_methods,
            spans: &spans,
        };
        let owned: HashSet<String> = ["M.main-bad".to_string()].into_iter().collect();
        let err = check_cancellable_flows(&env, &owned).unwrap_err();
        assert!(err.message.contains("cannot run") && err.message.contains("diverges"));
    }

    #[test]
    fn handle_perform_encode_decode_and_eval() {
        let complex = CFn {
            arity: 1,
            suspended: false,
            locals: vec![
                CLocalFn { arity: 1, suspended: false, body: CExpr::Var(0) },
                CLocalFn {
                    arity: 2,
                    suspended: false,
                    body: CExpr::App(Box::new(CExpr::Var(1)), vec![CExpr::Fn("M.spin".into())]),
                },
            ],
            body: CExpr::Handle {
                site: 0,
                label: "E".into(),
                abort_lo: 1,
                abort_hi: 0,
                capture_lo: 2,
                capture_hi: 0,
                handler: Box::new(CExpr::LocalDict(vec![0, 1], vec![CExpr::Triv])),
                body: Box::new(CExpr::ForeignCall(vec![CExpr::Perform {
                    label: "E".into(),
                    slot: 0,
                    args: vec![CExpr::Var(0)],
                }])),
            },
        };
        let enc = encode_cfn(&complex);
        let dec = decode_cfn(&enc).expect("roundtrip Handle/Perform/ForeignCall/LocalDict");
        assert_eq!(complex, dec);

        // Tail-resumptive perform returns Div, forced in WithBackground; and capturing
        // clause runs ResumeCont inside WithBackground while handled body reaches Div.
        let mut fns = HashMap::new();
        fns.insert(
            "M.spin".to_string(),
            CFn { arity: 1, suspended: false, locals: vec![], body: CExpr::Triv },
        );
        fns.insert(
            "M.noop".to_string(),
            CFn { arity: 1, suspended: false, locals: vec![], body: CExpr::Triv },
        );
        fns.insert(
            "M.main-tail-eff".to_string(),
            CFn {
                arity: 0,
                suspended: false,
                locals: vec![CLocalFn {
                    arity: 2,
                    suspended: false,
                    body: CExpr::Fn("M.spin".to_string()),
                }],
                body: CExpr::Handle {
                    site: 0,
                    label: "M.Eff".to_string(),
                    abort_lo: 0,
                    abort_hi: 0,
                    capture_lo: 0,
                    capture_hi: 0,
                    handler: Box::new(CExpr::Ctor(0, vec![CExpr::LocalUnit(0)])),
                    body: Box::new(CExpr::InConc(
                        ConcKind::WithBackground,
                        Box::new(CExpr::Perform {
                            label: "M.Eff".to_string(),
                            slot: 0,
                            args: vec![CExpr::Triv],
                        }),
                    )),
                },
            },
        );
        fns.insert(
            "M.main-capture-eff".to_string(),
            CFn {
                arity: 0,
                suspended: false,
                locals: vec![CLocalFn {
                    arity: 2,
                    suspended: false,
                    body: CExpr::InConc(
                        ConcKind::WithBackground,
                        Box::new(CExpr::App(Box::new(CExpr::Var(1)), vec![CExpr::Triv])),
                    ),
                }],
                body: CExpr::Handle {
                    site: 0,
                    label: "M.Cap".to_string(),
                    abort_lo: 0,
                    abort_hi: 0,
                    capture_lo: 1,
                    capture_hi: 0,
                    handler: Box::new(CExpr::Ctor(0, vec![CExpr::LocalUnit(0)])),
                    body: Box::new(CExpr::Seq(
                        vec![
                            CExpr::Perform {
                                label: "M.Cap".to_string(),
                                slot: 0,
                                args: vec![CExpr::Triv],
                            },
                            CExpr::App(
                                Box::new(CExpr::Fn("M.spin".to_string())),
                                vec![CExpr::Triv],
                            ),
                        ],
                        Box::new(CExpr::Triv),
                    )),
                },
            },
        );
        fns.insert(
            "M.main-eff-safe".to_string(),
            CFn {
                arity: 0,
                suspended: false,
                locals: vec![CLocalFn {
                    arity: 2,
                    suspended: false,
                    body: CExpr::Fn("M.noop".to_string()),
                }],
                body: CExpr::Handle {
                    site: 0,
                    label: "M.Eff".to_string(),
                    abort_lo: 0,
                    abort_hi: 0,
                    capture_lo: 0,
                    capture_hi: 0,
                    handler: Box::new(CExpr::Ctor(0, vec![CExpr::LocalUnit(0)])),
                    body: Box::new(CExpr::InConc(
                        ConcKind::WithBackground,
                        Box::new(CExpr::Perform {
                            label: "M.Eff".to_string(),
                            slot: 0,
                            args: vec![CExpr::Triv],
                        }),
                    )),
                },
            },
        );
        let uncancellable_div: HashSet<String> = ["M.spin".to_string()].into_iter().collect();
        let inst_methods = HashMap::new();
        let class_all_methods = HashMap::new();
        let spans = HashMap::new();
        let env = CancelEnv {
            fns: &fns,
            uncancellable_div: &uncancellable_div,
            inst_methods: &inst_methods,
            class_all_methods: &class_all_methods,
            spans: &spans,
        };
        assert!(check_cancellable_flows(&env, &["M.main-tail-eff".into()].into()).is_err());
        assert!(check_cancellable_flows(&env, &["M.main-capture-eff".into()].into()).is_err());
        assert!(check_cancellable_flows(&env, &["M.main-eff-safe".into()].into()).is_ok());
    }

    #[test]
    fn tail_recursive_join_point_widens_and_catches_diverges() {
        let mut fns = HashMap::new();
        fns.insert(
            "M.noop".to_string(),
            CFn { arity: 1, suspended: false, locals: vec![], body: CExpr::Triv },
        );
        fns.insert(
            "M.spin".to_string(),
            CFn { arity: 1, suspended: false, locals: vec![], body: CExpr::Triv },
        );
        fns.insert(
            "M.main-jpl".to_string(),
            CFn {
                arity: 0,
                suspended: false,
                locals: vec![],
                body: CExpr::InConc(
                    ConcKind::WithBackground,
                    Box::new(CExpr::JoinPoint {
                        id: 0,
                        params: vec![0],
                        body: Box::new(CExpr::Join(vec![
                            CExpr::Var(0),
                            CExpr::Jump(0, vec![CExpr::Fn("M.spin".to_string())]),
                        ])),
                        rest: Box::new(CExpr::Jump(0, vec![CExpr::Fn("M.noop".to_string())])),
                    }),
                ),
            },
        );
        let uncancellable_div: HashSet<String> = ["M.spin".to_string()].into_iter().collect();
        let inst_methods = HashMap::new();
        let class_all_methods = HashMap::new();
        let spans = HashMap::new();
        let env = CancelEnv {
            fns: &fns,
            uncancellable_div: &uncancellable_div,
            inst_methods: &inst_methods,
            class_all_methods: &class_all_methods,
            spans: &spans,
        };
        let err = check_cancellable_flows(&env, &["M.main-jpl".into()].into()).unwrap_err();
        assert!(err.message.contains("cannot run") && err.message.contains("diverges"));
    }

    #[test]
    fn capture_avoiding_subst_and_large_inline_base() {
        let mut fns = HashMap::new();
        fns.insert(
            "M.spin".to_string(),
            CFn { arity: 1, suspended: false, locals: vec![], body: CExpr::Triv },
        );
        // Private helper with high var id (5000) + inner Let(0, ...) shadowing param 0
        fns.insert(
            "M.priv-lam".to_string(),
            CFn {
                arity: 2,
                suspended: false,
                locals: vec![],
                body: CExpr::Let(
                    5000,
                    Box::new(CExpr::Var(0)),
                    Box::new(CExpr::Let(
                        0,
                        Box::new(CExpr::Triv),
                        Box::new(CExpr::App(
                            Box::new(CExpr::Var(5000)),
                            vec![CExpr::Var(1), CExpr::Triv],
                        )),
                    )),
                ),
            },
        );
        fns.insert(
            "M.root-export".to_string(),
            CFn {
                arity: 1,
                suspended: false,
                locals: vec![],
                body: CExpr::Let(
                    5000,
                    Box::new(CExpr::Var(0)),
                    Box::new(CExpr::App(
                        Box::new(CExpr::MkClos("M.priv-lam".to_string(), vec![CExpr::Var(5000)])),
                        vec![CExpr::Fn("M.spin".to_string())],
                    )),
                ),
            },
        );
        let owned: HashSet<String> = ["M.priv-lam".into(), "M.root-export".into()].into();
        let exported: HashSet<String> = ["M.root-export".into()].into();
        let uncancellable_div: HashSet<String> = ["M.spin".into()].into();
        let inert = HashSet::new();
        let local_inst = HashMap::new();
        let bundled = bundle_for_export(
            "M.root-export",
            &fns,
            &owned,
            &exported,
            &uncancellable_div,
            &inert,
            &local_inst,
        )
        .expect("root-export must bundle");

        let mut check_fns = HashMap::new();
        check_fns.insert("M.spin".to_string(), fns["M.spin"].clone());
        check_fns.insert("M.root-export".to_string(), bundled);
        check_fns.insert(
            "M.caller".to_string(),
            CFn {
                arity: 0,
                suspended: false,
                locals: vec![],
                body: CExpr::App(
                    Box::new(CExpr::Fn("M.root-export".to_string())),
                    vec![CExpr::ConcPrim(ConcKind::WithBackground)],
                ),
            },
        );
        let inst_methods = HashMap::new();
        let class_all_methods = HashMap::new();
        let spans = HashMap::new();
        let env = CancelEnv {
            fns: &check_fns,
            uncancellable_div: &uncancellable_div,
            inst_methods: &inst_methods,
            class_all_methods: &class_all_methods,
            spans: &spans,
        };
        let err = check_cancellable_flows(&env, &["M.caller".into()].into()).unwrap_err();
        assert!(err.message.contains("cannot run") && err.message.contains("diverges"));
    }

    #[test]
    fn finding1_cell_init_inline_non_var_preserved() {
        let mut next_tmp = 100u32;
        let shifted = shift_expr_vars(
            CExpr::Seq(
                vec![CExpr::CellInit(0, Box::new(CExpr::Var(1)))],
                Box::new(CExpr::CellRead(Box::new(CExpr::Triv), false)),
            ),
            &[CExpr::CellAlloc(7), CExpr::Fn("M.spin".to_string())],
            50,
            &mut next_tmp,
        );
        assert_eq!(next_tmp, 101);
        assert!(matches!(
            shifted,
            CExpr::Seq(ref es, _) if matches!(&es[0], CExpr::Let(100, box_alloc, box_init) if matches!(&**box_alloc, CExpr::CellAlloc(7)) && matches!(&**box_init, CExpr::CellInit(100, _)))
        ));

        let mut fns = HashMap::new();
        fns.insert(
            "M.spin".to_string(),
            CFn { arity: 1, suspended: false, locals: vec![], body: CExpr::Triv },
        );
        fns.insert(
            "M.cell-helper".to_string(),
            CFn {
                arity: 2,
                suspended: false,
                locals: vec![],
                body: CExpr::Seq(
                    vec![CExpr::CellInit(0, Box::new(CExpr::Var(1)))],
                    Box::new(CExpr::CellRead(Box::new(CExpr::Var(0)), false)),
                ),
            },
        );
        fns.insert(
            "M.root".to_string(),
            CFn {
                arity: 1,
                suspended: false,
                locals: vec![],
                body: CExpr::Let(
                    0,
                    Box::new(CExpr::CellAlloc(0)),
                    Box::new(CExpr::InConc(
                        ConcKind::Spawn,
                        Box::new(CExpr::App(
                            Box::new(CExpr::App(
                                Box::new(CExpr::MkClos(
                                    "M.cell-helper".to_string(),
                                    vec![CExpr::Var(0)],
                                )),
                                vec![CExpr::Fn("M.spin".to_string())],
                            )),
                            vec![CExpr::Triv],
                        )),
                    )),
                ),
            },
        );
        let owned: HashSet<String> = ["M.cell-helper".into(), "M.root".into()].into();
        let exported: HashSet<String> = ["M.root".into()].into();
        let uncancellable_div: HashSet<String> = ["M.spin".into()].into();
        let bundled = bundle_for_export(
            "M.root",
            &fns,
            &owned,
            &exported,
            &uncancellable_div,
            &HashSet::new(),
            &HashMap::new(),
        )
        .expect("M.root must bundle");
        assert!(
            !bundled.locals.is_empty(),
            "cell-mutating helper must not inline away cell identity"
        );
        let mut check_fns = HashMap::new();
        check_fns.insert("M.spin".to_string(), fns["M.spin"].clone());
        check_fns.insert("M.root".to_string(), bundled);
        let inst_methods = HashMap::new();
        let class_all_methods = HashMap::new();
        let spans = HashMap::new();
        let env = CancelEnv {
            fns: &check_fns,
            uncancellable_div: &uncancellable_div,
            inst_methods: &inst_methods,
            class_all_methods: &class_all_methods,
            spans: &spans,
        };
        let err = check_cancellable_flows(&env, &["M.root".into()].into()).unwrap_err();
        assert!(err.message.contains("cannot run") && err.message.contains("diverges"));
    }

    #[test]
    fn finding2_let_perform_not_pushed_into_inner_handle() {
        let expr = CExpr::Handle {
            site: 0,
            label: "M.Ask".to_string(),
            abort_lo: 0,
            abort_hi: 0,
            capture_lo: 0,
            capture_hi: 0,
            handler: Box::new(CExpr::Ctor(
                0,
                vec![CExpr::Lam {
                    params: vec![10],
                    body: Box::new(CExpr::Fn("M.spin".to_string())),
                }],
            )),
            body: Box::new(CExpr::Let(
                0,
                Box::new(CExpr::Perform {
                    label: "M.Ask".to_string(),
                    slot: 0,
                    args: vec![CExpr::Triv],
                }),
                Box::new(CExpr::Handle {
                    site: 1,
                    label: "M.Ask".to_string(),
                    abort_lo: 0,
                    abort_hi: 0,
                    capture_lo: 0,
                    capture_hi: 0,
                    handler: Box::new(CExpr::Ctor(
                        0,
                        vec![CExpr::Lam {
                            params: vec![11],
                            body: Box::new(CExpr::Triv),
                        }],
                    )),
                    body: Box::new(CExpr::InConc(
                        ConcKind::Spawn,
                        Box::new(CExpr::App(Box::new(CExpr::Var(0)), vec![CExpr::Triv])),
                    )),
                }),
            )),
        };
        let simplified = simplify_and_normalize(0, expr);
        assert!(
            matches!(simplified, CExpr::Handle { ref body, .. } if matches!(&**body, CExpr::Let(_, _, _))),
            "Perform RHS must stay outside inner Handle: {simplified:?}"
        );
        let mut locals = Vec::new();
        let lifted = lift_lams_to_locals(simplified, &mut locals);
        let mut fns = HashMap::new();
        fns.insert(
            "M.spin".to_string(),
            CFn { arity: 1, suspended: false, locals: vec![], body: CExpr::Triv },
        );
        fns.insert(
            "M.main".to_string(),
            CFn { arity: 0, suspended: false, locals, body: lifted },
        );
        let uncancellable_div: HashSet<String> = ["M.spin".into()].into();
        let inst_methods = HashMap::new();
        let class_all_methods = HashMap::new();
        let spans = HashMap::new();
        let env = CancelEnv {
            fns: &fns,
            uncancellable_div: &uncancellable_div,
            inst_methods: &inst_methods,
            class_all_methods: &class_all_methods,
            spans: &spans,
        };
        let err = check_cancellable_flows(&env, &["M.main".into()].into()).unwrap_err();
        assert!(err.message.contains("cannot run") && err.message.contains("diverges"));
    }

    #[test]
    fn finding5_6_eff_ty_arg_and_outer_handler_reperform() {
        let lbl_int = EffLabel::with_ty("M.Ask", Ty::Int);
        let lbl_fn = EffLabel::with_ty("M.Ask", Ty::fun(Ty::Unit, Ty::Unit));
        let lbl_flex = EffLabel::with_ty(
            "M.Ask",
            Ty::Fun(Box::new(Ty::Unit), Mult::Flex, EffRow::pure(), Box::new(Ty::Unit)),
        );
        let lbl_poly = EffLabel::with_ty("M.Ask", Ty::Param("a".into()));
        let id_zonk = |t: &Ty| t.clone();
        let k_int = eff_label_key(&lbl_int, &id_zonk);
        let k_fn = eff_label_key(&lbl_fn, &id_zonk);
        let k_flex = eff_label_key(&lbl_flex, &id_zonk);
        let k_poly = eff_label_key(&lbl_poly, &id_zonk);
        assert_ne!(k_int, k_fn);
        assert!(k_flex.ends_with("@*"));
        assert!(k_poly.ends_with("@*"));
        assert!(!eff_labels_match(&k_int, &k_fn));
        assert!(eff_labels_match(&k_fn, &k_flex));
        assert!(eff_labels_match(&k_fn, &k_poly));
        assert_eq!(
            effect_label_hash("Ask", Some(lbl_fn.ty_arg.as_deref().unwrap())),
            effect_label_hash("Ask", Some(lbl_flex.ty_arg.as_deref().unwrap()))
        );

        let mut fns = HashMap::new();
        fns.insert(
            "M.spin".to_string(),
            CFn { arity: 1, suspended: false, locals: vec![], body: CExpr::Triv },
        );
        // Inner clause itself performs M.Ask#fn, expecting outer handler!
        fns.insert(
            "M.main".to_string(),
            CFn {
                arity: 0,
                suspended: false,
                locals: vec![
                    CLocalFn { arity: 1, suspended: false, body: CExpr::Fn("M.spin".to_string()) },
                    CLocalFn {
                        arity: 1,
                        suspended: false,
                        body: CExpr::Perform {
                            label: k_fn.clone(),
                            slot: 0,
                            args: vec![CExpr::Triv],
                        },
                    },
                ],
                body: CExpr::Handle {
                    site: 0,
                    label: k_fn.clone(),
                    abort_lo: 0,
                    abort_hi: 0,
                    capture_lo: 0,
                    capture_hi: 0,
                    handler: Box::new(CExpr::Ctor(0, vec![CExpr::LocalUnit(0)])),
                    body: Box::new(CExpr::Handle {
                        site: 1,
                        label: k_fn.clone(),
                        abort_lo: 0,
                        abort_hi: 0,
                        capture_lo: 0,
                        capture_hi: 0,
                        handler: Box::new(CExpr::Ctor(0, vec![CExpr::LocalUnit(1)])),
                        body: Box::new(CExpr::InConc(
                            ConcKind::Spawn,
                            Box::new(CExpr::App(
                                Box::new(CExpr::Perform {
                                    label: k_fn,
                                    slot: 0,
                                    args: vec![CExpr::Triv],
                                }),
                                vec![CExpr::Triv],
                            )),
                        )),
                    }),
                },
            },
        );
        let uncancellable_div: HashSet<String> = ["M.spin".into()].into();
        let inst_methods = HashMap::new();
        let class_all_methods = HashMap::new();
        let spans = HashMap::new();
        let env = CancelEnv {
            fns: &fns,
            uncancellable_div: &uncancellable_div,
            inst_methods: &inst_methods,
            class_all_methods: &class_all_methods,
            spans: &spans,
        };
        let err = check_cancellable_flows(&env, &["M.main".into()].into()).unwrap_err();
        assert!(err.message.contains("cannot run") && err.message.contains("diverges"));
    }

    #[test]
    fn finding9_dict_proj_not_eta_reduced_out_of_lam() {
        let eta_lam = CExpr::Lam {
            params: vec![1],
            body: Box::new(CExpr::App(
                Box::new(CExpr::DictProj(Box::new(CExpr::Var(0)), 0)),
                vec![CExpr::Var(1)],
            )),
        };
        let simplified = simplify_and_normalize(1, eta_lam);
        assert!(
            matches!(simplified, CExpr::Lam { .. }),
            "DictProj inside Lam must not eta-reduce: {simplified:?}"
        );
    }

    #[test]
    fn round14_finding3_join_point_id_collision_on_inline_and_alpha_norm() {
        let mut fns = HashMap::new();
        fns.insert(
            "M.spin".to_string(),
            CFn { arity: 1, suspended: false, locals: vec![], body: CExpr::Triv },
        );
        // Helper with arity=1, locals=empty, JoinPoint id=1 returning M.spin.
        fns.insert(
            "M.priv-jp".to_string(),
            CFn {
                arity: 1,
                suspended: false,
                locals: vec![],
                body: CExpr::JoinPoint {
                    id: 1,
                    params: vec![],
                    body: Box::new(CExpr::Fn("M.spin".to_string())),
                    rest: Box::new(CExpr::Jump(1, vec![])),
                },
            },
        );
        // Caller has arity=0, empty-param JoinPoints 0, 1, 2 (max_var_id previously 0).
        fns.insert(
            "M.root".to_string(),
            CFn {
                arity: 0,
                suspended: false,
                locals: vec![],
                body: CExpr::JoinPoint {
                    id: 2,
                    params: vec![],
                    body: Box::new(CExpr::InConc(
                        ConcKind::Spawn,
                        Box::new(CExpr::App(
                            Box::new(CExpr::App(
                                Box::new(CExpr::MkClos("M.priv-jp".to_string(), vec![])),
                                vec![CExpr::Triv],
                            )),
                            vec![CExpr::Triv],
                        )),
                    )),
                    rest: Box::new(CExpr::Jump(2, vec![])),
                },
            },
        );
        let owned: HashSet<String> = ["M.priv-jp".into(), "M.root".into()].into();
        let exported: HashSet<String> = ["M.root".into()].into();
        let uncancellable_div: HashSet<String> = ["M.spin".into()].into();
        let bundled = bundle_for_export(
            "M.root",
            &fns,
            &owned,
            &exported,
            &uncancellable_div,
            &HashSet::new(),
            &HashMap::new(),
        )
        .expect("M.root must bundle");

        let mut check_fns = HashMap::new();
        check_fns.insert("M.spin".to_string(), fns["M.spin"].clone());
        check_fns.insert("M.root".to_string(), bundled);
        let inst_methods = HashMap::new();
        let class_all_methods = HashMap::new();
        let spans = HashMap::new();
        let env = CancelEnv {
            fns: &check_fns,
            uncancellable_div: &uncancellable_div,
            inst_methods: &inst_methods,
            class_all_methods: &class_all_methods,
            spans: &spans,
        };
        let err = check_cancellable_flows(&env, &["M.root".into()].into()).unwrap_err();
        assert!(err.message.contains("cannot run") && err.message.contains("diverges"));
    }

    #[test]
    fn round14_finding4_widened_handlers_do_not_shadow_earlier_diverging_handler() {
        let mut fns = HashMap::new();
        fns.insert(
            "M.spin".to_string(),
            CFn { arity: 1, suspended: false, locals: vec![], body: CExpr::Triv },
        );
        let eff_key = eff_label_key(&EffLabel::with_ty("M.Throw", Ty::Int), &|t| t.clone());
        // Recursive function (widens on self-call) that performs M.Throw#Int and invokes result inside Spawn.
        fns.insert(
            "M.hot".to_string(),
            CFn {
                arity: 1,
                suspended: false,
                locals: vec![],
                body: CExpr::InConc(
                    ConcKind::Spawn,
                    Box::new(CExpr::Join(vec![
                        CExpr::App(
                            Box::new(CExpr::Perform {
                                label: eff_key.clone(),
                                slot: 0,
                                args: vec![CExpr::Triv],
                            }),
                            vec![CExpr::Triv],
                        ),
                        CExpr::App(
                            Box::new(CExpr::Fn("M.hot".to_string())),
                            vec![CExpr::Var(0)],
                        ),
                    ])),
                ),
            },
        );
        // Main calls M.hot first under diverging H_div, then under safe H_ok.
        fns.insert(
            "M.main".to_string(),
            CFn {
                arity: 0,
                suspended: false,
                locals: vec![
                    CLocalFn { arity: 1, suspended: false, body: CExpr::Fn("M.spin".to_string()) },
                    CLocalFn { arity: 1, suspended: false, body: CExpr::Triv },
                ],
                body: CExpr::Seq(
                    vec![CExpr::Handle {
                        site: 0,
                        label: eff_key.clone(),
                        abort_lo: 0,
                        abort_hi: 0,
                        capture_lo: 0,
                        capture_hi: 0,
                        handler: Box::new(CExpr::Ctor(0, vec![CExpr::LocalUnit(0)])),
                        body: Box::new(CExpr::App(
                            Box::new(CExpr::Fn("M.hot".to_string())),
                            vec![CExpr::Triv],
                        )),
                    }],
                    Box::new(CExpr::Handle {
                        site: 1,
                        label: eff_key,
                        abort_lo: 0,
                        abort_hi: 0,
                        capture_lo: 0,
                        capture_hi: 0,
                        handler: Box::new(CExpr::Ctor(0, vec![CExpr::LocalUnit(1)])),
                        body: Box::new(CExpr::App(
                            Box::new(CExpr::Fn("M.hot".to_string())),
                            vec![CExpr::Triv],
                        )),
                    }),
                ),
            },
        );
        let uncancellable_div: HashSet<String> = ["M.spin".into()].into();
        let inst_methods = HashMap::new();
        let class_all_methods = HashMap::new();
        let spans = HashMap::new();
        let env = CancelEnv {
            fns: &fns,
            uncancellable_div: &uncancellable_div,
            inst_methods: &inst_methods,
            class_all_methods: &class_all_methods,
            spans: &spans,
        };
        let err = check_cancellable_flows(&env, &["M.main".into()].into()).unwrap_err();
        assert!(err.message.contains("cannot run") && err.message.contains("diverges"));
    }

    #[test]
    fn round14_finding5_canon_ty_mult_flex_nested_and_idx_prp_ungrounded() {
        let fn_many = Ty::fun(Ty::Unit, Ty::Unit);
        let fn_flex = Ty::Fun(Box::new(Ty::Unit), Mult::Flex, EffRow::pure(), Box::new(Ty::Unit));
        let thunk_many = Ty::Thunk { eff: EffRow::pure(), inner: Box::new(fn_many.clone()) };
        let thunk_flex = Ty::Thunk { eff: EffRow::pure(), inner: Box::new(fn_flex.clone()) };
        assert_eq!(
            effect_label_hash("E", Some(&thunk_many)),
            effect_label_hash("E", Some(&thunk_flex))
        );
        let app_many = Ty::Adt("Box".into(), vec![thunk_many]);
        let app_flex = Ty::Adt("Box".into(), vec![thunk_flex]);
        assert_eq!(
            effect_label_hash("E", Some(&app_many)),
            effect_label_hash("E", Some(&app_flex))
        );
        let pi_many = Ty::Pi {
            var: "x".into(),
            dom: Box::new(Ty::Int),
            mult: Mult::Many,
            eff: EffRow::pure(),
            cod: Box::new(Ty::Unit),
        };
        let pi_flex = Ty::Pi {
            var: "x".into(),
            dom: Box::new(Ty::Int),
            mult: Mult::Flex,
            eff: EffRow::pure(),
            cod: Box::new(Ty::Unit),
        };
        assert_eq!(
            effect_label_hash("E", Some(&pi_many)),
            effect_label_hash("E", Some(&pi_flex))
        );

        let id_zonk = |t: &Ty| t.clone();
        let lbl_idx = EffLabel::with_ty("E", Ty::Idx(Box::new(crate::types::ITerm::Var("n".into()))));
        let lbl_prp = EffLabel::with_ty("E", Ty::Prp(Box::new(crate::types::PTerm::App("P".into(), vec![]))));
        let lbl_lazy = EffLabel::with_ty(
            "E",
            Ty::Lazy { eff: EffRow::pure(), region: "r".into(), inner: Box::new(Ty::Int) },
        );
        assert!(eff_label_key(&lbl_idx, &id_zonk).ends_with("@*"));
        assert!(eff_label_key(&lbl_prp, &id_zonk).ends_with("@*"));
        assert!(eff_label_key(&lbl_lazy, &id_zonk).ends_with("@*"));
    }

    #[test]
    fn round15_finding_d_var_prefers_resolved_let_dict_over_supplied_unknown() {
        let d_id = LocalId(0);
        let opq_param = LocalId(1);
        let body = ECore::Let(
            d_id,
            Box::new(ECore::InstDict(
                crate::core::GlobalId::new("M.Inst"),
                vec![ECore::Var(opq_param)],
                vec![],
                false,
            )),
            Box::new(ECore::App(
                Box::new(ECore::Ctor(crate::core::GlobalId::new("Pair"), vec![])),
                vec![ECore::Var(d_id), ECore::Var(opq_param)],
            )),
        );
        let mut supplied = HashMap::new();
        supplied.insert(
            d_id,
            DictActual::Instance(
                crate::core::GlobalId::new("M.Inst"),
                vec![DictActual::Unknown],
            ),
        );
        supplied.insert(opq_param, DictActual::Opaque("M.Cls".into()));
        let ctor_repr_of = |name: &str| {
            if name == "Pair" {
                CtorFlowRepr::Normal { tag: 0, arity: 2 }
            } else {
                CtorFlowRepr::Unknown
            }
        };
        let zonk_ty = |t: &Ty| t.clone();
        let cfn = lower_ecore_fn(&[opq_param], false, &body, &supplied, &ctor_repr_of, &zonk_ty);
        assert!(
            matches!(
                &cfn.body,
                CExpr::Ctor(0, xs)
                    if matches!(&xs[0], CExpr::Dict { inst, subs } if inst == "M.Inst" && matches!(subs.as_slice(), [CExpr::Join(_)]))
                        && matches!(&xs[1], CExpr::Join(_))
            ),
            "resolved Let dict must retain OpaqueDict-backed sub-dictionary instead of Unknown->Triv: {:?}",
            cfn.body
        );
    }

    #[test]
    fn round15_finding_a_run_blocking_outside_conc_not_pushed_into_inconc() {
        let mut st = LowerState::new(&[]);
        let rb_call = lower_prim_app(
            &PrimOp::Conc(ConcOp::RunBlocking),
            vec![CExpr::Lam { params: vec![0], body: Box::new(CExpr::Triv) }],
            &mut st,
        );
        let mut fns = HashMap::new();
        fns.insert(
            "M.rb".to_string(),
            CFn { arity: 1, suspended: false, locals: vec![], body: rb_call },
        );
        fns.insert(
            "M.safe".to_string(),
            CFn {
                arity: 0,
                suspended: false,
                locals: vec![],
                body: simplify_and_normalize(
                    0,
                    CExpr::Let(
                        10,
                        Box::new(CExpr::App(Box::new(CExpr::Fn("M.rb".to_string())), vec![CExpr::Triv])),
                        Box::new(CExpr::InConc(ConcKind::WithBackground, Box::new(CExpr::Var(10)))),
                    ),
                ),
            },
        );
        fns.insert(
            "M.bad".to_string(),
            CFn {
                arity: 0,
                suspended: false,
                locals: vec![],
                body: simplify_and_normalize(
                    0,
                    CExpr::InConc(
                        ConcKind::Timeout,
                        Box::new(CExpr::App(Box::new(CExpr::Fn("M.rb".to_string())), vec![CExpr::Triv])),
                    ),
                ),
            },
        );
        let uncancellable_div = HashSet::new();
        let inst_methods = HashMap::new();
        let class_all_methods = HashMap::new();
        let spans = HashMap::new();
        let env = CancelEnv {
            fns: &fns,
            uncancellable_div: &uncancellable_div,
            inst_methods: &inst_methods,
            class_all_methods: &class_all_methods,
            spans: &spans,
        };
        assert!(
            check_cancellable_flows(&env, &["M.safe".into()].into()).is_ok(),
            "run-blocking outside cancellable scope must not be pushed into InConc"
        );
        let err = check_cancellable_flows(&env, &["M.bad".into()].into()).unwrap_err();
        assert!(
            err.message.contains("run-blocking") && err.message.contains("timeout"),
            "unexpected error for run-blocking inside timeout: {}",
            err.message
        );
    }
}
