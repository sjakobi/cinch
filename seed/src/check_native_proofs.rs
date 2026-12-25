// Included in check.rs. This journal carries proof obligations and source
// identities only. Checked bodies remain owned by the one actual Program.

#[derive(Default)]
pub(crate) struct NativeSourceProofs {
    pub requests: Vec<PendingNativeSourceProof>,
    pub erased_roots: HashSet<LocalId>,
}

pub(crate) struct PendingNativeSourceProof {
    pub request: crate::prim_verify::translate_val::CoreProofSiteRequest,
    pub dependencies: Vec<usize>,
    pub span: ast::Span,
}

const NATIVE_PENDING_BYTE_PREFIX: &str = "$pending-byte-content:";

enum NativeByteObservation {
    Immutable,
    Observes,
    Deferred(GlobalId),
}

struct NativeEffectPath<'a> {
    unit: &'a GlobalId,
    arity: usize,
    parent: Option<&'a NativeEffectPath<'a>>,
    only_module_bodies: Option<&'a str>,
    extra_byte_free: Option<&'a HashMap<GlobalId, usize>>,
}

/// An obligation, not a readonly fact. The final source boundary must close
/// the entire original typed call graph before any checked authority escapes.
struct NativeNoByteDebt {
    owner: GlobalId,
    callee: GlobalId,
    span: ast::Span,
    scope: Vec<LocalId>,
}

/// The data types of `fields_of` all of whose fields are free of evidence
/// and closures, or of closures alone when `proofs_allowed`. A type
/// parameter field is free here: the type's arguments are judged where it
/// is used. A greatest fixpoint, so recursive types qualify.
fn free_data_types(fields_of: &HashMap<String, Vec<Ty>>, proofs_allowed: bool) -> HashSet<String> {
    #[crate::grows_stack]
    fn field_free(ty: &Ty, free: &HashSet<String>, proofs_allowed: bool) -> bool {
        match ty {
            Ty::Int | Ty::Nat | Ty::Bool | Ty::Unit | Ty::Bytes | Ty::Sym | Ty::Prim(_) | Ty::Idx(_) | Ty::Param(_) => true,
            Ty::Prp(_) => proofs_allowed,
            Ty::Tuple(items) => items.iter().all(|item| field_free(item, free, proofs_allowed)),
            Ty::Adt(head, arguments) => free.contains(head.as_str())
                && arguments.iter().all(|argument| field_free(argument, free, proofs_allowed)),
            _ => false,
        }
    }
    let mut free: HashSet<String> = fields_of.keys().cloned().collect();
    loop {
        let next: HashSet<String> = free.iter()
            .filter(|identity| fields_of[*identity].iter().all(|field| field_free(field, &free, proofs_allowed)))
            .cloned()
            .collect();
        if next.len() == free.len() { return free; }
        free = next;
    }
}

impl Checker {
    fn retains_native_source_unit(&self, id: &GlobalId) -> bool {
        self.retain_source_context || self.native_source_cohort.contains(id)
    }

    #[crate::grows_stack]
    fn native_type_carries_byte_evidence(&self, ty: &Ty) -> bool {
        match ty {
            Ty::Prp(prop) => self.ev_prop_observes_bytes(prop, &Env::default()),
            // An index that reads a buffer can be what a proof field of
            // the type is about (`Pkg (rd0 b)` holding `rd0 b <= 3`), or a
            // refinement synonym whose predicate observes a buffer.
            Ty::Adt(head, arguments) => {
                if let Some(RefineView { base, pred, .. }) = self.refine_view(ty) {
                    if self.ev_prop_observes_bytes(&pred, &Env::default()) {
                        return true;
                    }
                    return base.is_some_and(|b| self.native_type_carries_byte_evidence(&self.uni.zonk(&b)));
                }
                self.native_live_evidence_types.contains(head.as_str())
                    || arguments.iter().any(|ty| match ty {
                        Ty::Idx(term) => self.ev_index_observes_bytes(term, &Env::default()),
                        ty => self.native_type_carries_byte_evidence(ty),
                    })
            }
            Ty::App(head, arguments) => self.native_type_carries_byte_evidence(head)
                || arguments.iter().any(|ty| match ty {
                    Ty::Idx(term) => self.ev_index_observes_bytes(term, &Env::default()),
                    ty => self.native_type_carries_byte_evidence(ty),
                }),
            Ty::Tuple(fields) => fields.iter().any(|ty| self.native_type_carries_byte_evidence(ty)),
            Ty::Sigma { dom, cod, .. } => {
                self.native_type_carries_byte_evidence(dom) || self.native_type_carries_byte_evidence(cod)
            }
            Ty::Ref(_, inner) | Ty::Mut(_, inner) | Ty::Via(inner, _) => {
                self.native_type_carries_byte_evidence(inner)
            }
            Ty::Forall(scheme) => self.native_type_carries_byte_evidence(&scheme.ty),
            Ty::Qual(_, body) => self.native_type_carries_byte_evidence(body),
            // Deferred code hands over what it holds when it runs.
            Ty::Later { inner, .. } | Ty::Thunk { inner, .. } | Ty::Lazy { inner, .. } =>
                self.native_type_carries_byte_evidence(inner),
            Ty::Fun(_, _, _, result) | Ty::Pi { cod: result, .. } =>
                self.native_type_carries_byte_evidence(result),
            _ => false,
        }
    }

    /// The ordinary primitive checker produced this fact from the actual
    /// selected LLVM bodies. Missing, deferred, imported or trusted payloads
    /// cannot establish an immutable observation.
    fn checked_primitive_numeric_memory_free(&self, unit: &str, arity: usize) -> bool {
        let Some(plan) = self.lookup_prim(unit) else {
            return false;
        };
        let clean = |index| plan.bodies.get(index).is_some_and(|body: &crate::core::PrimBodyPlan|
            body.guard_memory_free && !body.trusted && body.family == "llvm");
        plan.arity == arity && plan.args.len() == arity
            && !matches!(plan.res, crate::core::PrimAbiTy::Ptr)
            && plan.args.iter().all(|arg| !matches!(arg, crate::core::PrimAbiTy::Ptr))
            && clean(plan.selected)
            && plan.runtime_variants.iter().all(|variant| clean(variant.body_index))
    }

    fn native_primitive_observes_bytes(operation: PrimOp) -> bool {
        match operation {
            PrimOp::Bytes(BytesOp::Len | BytesOp::LenI64 | BytesOp::Data | BytesOp::New) => false,
            other => !other.is_pure_arith(),
        }
    }

    fn native_known_leaf_observes_bytes(&self, name: &str) -> Option<bool> {
        if matches!(name, BYTE_LENGTH_INDEX | "<builtin>.length" | "<builtin>.toNat") {
            return Some(false);
        }
        if let Some(plan) = self.lookup_prim(name) {
            return Some(!self.checked_primitive_numeric_memory_free(&plan.unit, plan.arity));
        }
        let value = self
            .lookup_qualified_by_head(name)
            .or_else(|| self.lookup_qualified_by_prim_unit(name))?;
        if STRING_COUNTS.iter().any(|id| crate::known::is_definition(id, &value.module, &value.name)) {
            return Some(false);
        }
        match &value.kind {
            ValueKind::Prim(operation) => Some(Self::native_primitive_observes_bytes(*operation)),
            ValueKind::PrimDecl { unit, arity, .. } => self.prims_by_unit
                .contains_key(unit)
                .then(|| !self.checked_primitive_numeric_memory_free(unit, *arity)),
            ValueKind::TopFn => None,
            _ => Some(true),
        }
    }

    /// Deferred is kept live like a byte observation everywhere except the
    /// footprint itself. Only a genuinely used footprint crossing a write
    /// becomes a debt; failed proof alternatives cannot leak journal entries.
    fn native_callable_byte_observation(&self, name: &str) -> NativeByteObservation {
        if let Some(observes) = self.native_known_leaf_observes_bytes(name) {
            return if observes { NativeByteObservation::Observes } else { NativeByteObservation::Immutable };
        }
        let Some(value) = self
            .lookup_qualified_by_head(name)
            .or_else(|| self.lookup_qualified_by_prim_unit(name)) else {
            return NativeByteObservation::Observes;
        };
        if self.checking_definitions.is_empty() { return NativeByteObservation::Observes; }
        let callee = match &value.kind {
            ValueKind::TopFn => fn_id(&value.module, &value.name),
            ValueKind::PrimDecl { unit, .. } => GlobalId::from_interned(unit.clone().into()),
            _ => return NativeByteObservation::Observes,
        };
        let mut missing = false;
        if self.native_callable_effect(&callee, None, &mut missing, true) {
            return NativeByteObservation::Observes;
        }
        if !missing { return NativeByteObservation::Immutable; }
        NativeByteObservation::Deferred(callee)
    }

    fn record_native_no_byte_debt(&mut self, local: LocalId, location: &str, span: ast::Span) -> Result<()> {
        let Some(name) = location.strip_prefix(NATIVE_PENDING_BYTE_PREFIX) else { return Ok(()) };
        let callee = GlobalId::from_interned(name.to_owned().into());
        let has_top_fn = self.qualified_by_head.get(name).is_some_and(|keys| {
            keys.iter()
                .any(|k| self.qualified.get(k).is_some_and(|v| matches!(v.kind, ValueKind::TopFn)))
        });
        if !has_top_fn && self.lookup_qualified_by_prim_unit(name).is_none() {
            return Err(Error::at(span, "a deferred byte footprint has no actual checked producer identity"));
        }
        let Some(owner) = self.checking_definitions.last() else {
            return Err(Error::at(span, "a deferred byte footprint has no actual source declaration"));
        };
        let scope = self.proof_value_scopes.get(&local)
            .map(|scope| scope.values().copied().collect()).unwrap_or_else(|| vec![local]);
        let debts = self.native_no_byte_debts.get_mut();
        if !debts.iter().any(|debt| debt.owner == *owner && debt.callee == callee
            && debt.span == span && debt.scope == scope) {
            debts.push(NativeNoByteDebt { owner: owner.clone(), callee, span, scope });
        }
        Ok(())
    }

    /// Scan only owning, actually checked bodies and primitive plans. The
    /// byte-footprint answer is not consumed by an ECore branch producer:
    /// it changes evidence tracking/acceptance and Unit markers only.
    /// Thus these retained branches do not self-certify a deferred answer.
    fn may_read_erasure_body(id: &GlobalId, visiting: Option<&NativeEffectPath<'_>>) -> bool {
        visiting
            .and_then(|p| p.only_module_bodies)
            .is_none_or(|m| id.as_str().strip_prefix(m).is_some_and(|r| r.starts_with('.')))
    }

    #[crate::grows_stack]
    fn native_callable_effect(&self, id: &GlobalId,
        visiting: Option<&NativeEffectPath<'_>>, missing: &mut bool, defer_missing: bool) -> bool {
        if let Some(observes) = self.native_known_leaf_observes_bytes(&id.symbol()) { return observes; }
        let mut ancestor = visiting;
        while let Some(entry) = ancestor {
            if entry.unit == id { return false; }
            ancestor = entry.parent;
        }
        if !Self::may_read_erasure_body(id, visiting) {
            let known = self.byte_free_units.contains_key(id)
                || visiting
                    .and_then(|p| p.extra_byte_free)
                    .is_some_and(|m| m.contains_key(id));
            return !known;
        }
        let Some((params, body)) = self.erasure_bodies.get(id) else {
            let known = self.byte_free_units.contains_key(id)
                || visiting
                    .and_then(|p| p.extra_byte_free)
                    .is_some_and(|m| m.contains_key(id));
            if known { return false; }
            let ordinary_forward = !self.fns.iter().any(|unit| unit.id == *id)
                && self.qualified_by_head.get(id.as_str()).is_some_and(|keys| {
                    keys.iter().any(|k| self.qualified.get(k).is_some_and(|v| matches!(v.kind, ValueKind::TopFn)))
                });
            let primitive_forward = self.lookup_qualified_by_prim_unit(&id.symbol()).is_some();
            if defer_missing && (ordinary_forward || primitive_forward) {
                *missing = true;
                return false;
            }
            return true;
        };
        let path = NativeEffectPath {
            unit: id,
            arity: params.len(),
            parent: visiting,
            only_module_bodies: visiting.and_then(|p| p.only_module_bodies),
            extra_byte_free: visiting.and_then(|p| p.extra_byte_free),
        };
        self.native_core_effect(body, Some(&path), missing, defer_missing)
    }

    fn native_unit_arity_in(&self, id: &GlobalId, visiting: Option<&NativeEffectPath<'_>>) -> Option<usize> {
        let extra = visiting.and_then(|p| p.extra_byte_free).and_then(|m| m.get(id).copied());
        if Self::may_read_erasure_body(id, visiting) {
            self.erasure_bodies
                .get(id)
                .map(|(params, _)| params.len())
                .or_else(|| self.byte_free_units.get(id).copied())
                .or(extra)
        } else {
            self.byte_free_units.get(id).copied().or(extra)
        }
    }

    /// The runtime parameter count of a scanned unit: a call that supplies
    /// more arguments applies the function value the unit returns, which
    /// the unit's own scan never saw (`ap f = f` makes `ap rd 0` a call of
    /// `rd`).
    fn native_unit_arity(&self, id: &GlobalId) -> Option<usize> {
        self.erasure_bodies.get(id).map(|(params, _)| params.len())
            .or_else(|| self.byte_free_units.get(id).copied())
    }

    /// Whether an argument passed to `callee` (a lambda written in place or
    /// a local bound to one, applied to fewer arguments than it has
    /// parameters) lands in that lambda's own body, which the byte scan
    /// found writes nothing. An argument past its parameters goes to the
    /// function the body returns, which no scan saw.
    fn unwrap_call_spine(mut head: &ECore) -> (&ECore, usize) {
        let mut supplied = 0;
        loop {
            match head {
                ECore::EffCheck(inner, _) | ECore::At(_, inner) => head = inner,
                ECore::App(inner, arguments) => {
                    supplied += arguments.len();
                    head = inner;
                }
                ECore::Let(_, value, body) if matches!(**value, ECore::Unit) => head = body,
                _ => break,
            }
        }
        (head, supplied)
    }

    fn callee_runs_clean(&self, callee: &ECore) -> bool {
        let (head, supplied) = Self::unwrap_call_spine(callee);
        match head {
            ECore::Lam { params, body } => {
                let mut missing = false;
                supplied < params.len() && !self.native_core_effect(body, None, &mut missing, true) && !missing
            }
            ECore::Var(local) => {
                let local = self.value_aliases.get(local).unwrap_or(local);
                self.byte_free_closures.get(local).is_some_and(|arity| supplied < *arity)
            }
            _ => false,
        }
    }

    /// A saturated call of a checked unit whose actual body, with every
    /// body it calls, observes no byte content (the scan footprints trust)
    /// cannot write a buffer either, so it advances no byte epoch. Any
    /// other head, an over-application (it runs the function the unit
    /// returns), a callee not checked yet and a body the scan cannot close
    /// all stay barriers. Arguments already recorded their own writes.
    fn checked_call_leaves_bytes(&self, call: &ECore) -> bool {
        let (head, supplied) = Self::unwrap_call_spine(call);
        // A lambda whose body touches no buffer, written in place or bound
        // to a local, applied to exactly its parameters (an over-application
        // runs what it returns).
        let mut missing = false;
        match head {
            ECore::Lam { params, body } => {
                return supplied == params.len() && !self.native_core_effect(body, None, &mut missing, true) && !missing;
            }
            ECore::Var(local) => {
                let local = self.value_aliases.get(local).unwrap_or(local);
                return self.byte_free_closures.get(local).is_some_and(|arity| supplied == *arity);
            }
            ECore::DictProj(dictionary, slot, _, _) => {
                return !self.dict_proj_observes_bytes(dictionary, *slot, Some(supplied), None, &mut missing, true)
                    && !missing;
            }
            _ => {}
        }
        let ECore::Global(global_id, _) = head else { return false };
        if let Some(observes) = self.native_known_leaf_observes_bytes(&global_id.symbol()) {
            return !observes;
        }
        if self.native_unit_arity(global_id).is_some_and(|arity| supplied > 0 && supplied < arity) {
            return true;
        }
        if !self.native_unit_arity(global_id).is_some_and(|arity| supplied <= arity) {
            return false;
        }
        !self.native_callable_effect(global_id, None, &mut missing, true) && !missing
    }

    fn dict_proj_observes_bytes(&self, dictionary: &ECore, slot: usize, supplied: Option<usize>,
        visiting: Option<&NativeEffectPath<'_>>, missing: &mut bool, defer_missing: bool) -> bool {
        let resolved: GlobalId;
        let instance_id = match dictionary {
            ECore::InstDict(instance, contexts, _types, _) => {
                if !contexts.is_empty() { return true; }
                instance
            }
            ECore::Hole(id) => {
                let Some(want) = self.wants.iter().find(|want| want.id == *id) else { return true };
                let wanted = self.uni.zonk_class(&want.class);
                if wanted.args.iter().any(|ty| !self.uni.free_metas(ty).is_empty()) { return true; }
                if let Some(selected) = &want.solved {
                    let DictExpr::Instance(instance, contexts, _types) = selected else { return true };
                    if !contexts.is_empty() { return true; }
                    instance
                } else {
                    let (_, _guard) = self.uni.enter_snapshot();
                    let mut resolver = DictionaryResolver::new(self, ResolverUni::Shared(&self.uni));
                    let Ok(Solved(DictExpr::Instance(instance, contexts, _types))) =
                        resolver.solve(&wanted, &want.scope, 0, want.span)
                    else { return true };
                    if !contexts.is_empty()
                        || resolver.transfers.iter().any(|t| !t.obligs.is_empty() || t.container.is_some() || !t.subdicts.is_empty())
                    {
                        return true;
                    }
                    resolved = instance;
                    &resolved
                }
            }
            _ => return true,
        };
        let Some(def) = self.instance_defs.iter().find(|def| def.id == *instance_id) else { return true };
        if def.subdict_count != 0 || def.own.get(slot) != Some(&0) { return true; }
        let Some(method) = def.methods.get(slot) else { return true };
        if let Some(supplied) = supplied {
            if let Some(observes) = self.native_known_leaf_observes_bytes(&method.symbol()) {
                return observes;
            }
            if let Some(arity) = self.native_unit_arity_in(method, visiting) {
                if supplied > arity {
                    return true;
                }
            }
        }
        self.native_callable_effect(method, visiting, missing, defer_missing)
    }

    /// The visible parameters among a unit's `runtime` ones. A definition's
    /// leading runtime parameters are its module's parameters, its class
    /// dictionaries and its implicit values, none of which a source
    /// application spells: `ap2: forall a. (eq: Eq a) => (a -> Nat) -> a
    /// -> Nat` with `ap2 f = f` takes two runtime parameters and one
    /// visible one. `None` for a unit that is no checked global definition.
    fn native_visible_arity(&self, id: &GlobalId, runtime: usize) -> Option<usize> {
        let value = self.lookup_qualified_by_head(&id.symbol())?;
        if !matches!(value.kind, ValueKind::TopFn) { return None; }
        let implicit = self.module_params.get(&value.module).map_or(0, Vec::len)
            + value.scheme.ctx.len() + value.scheme.val_params.len();
        runtime.checked_sub(implicit)
    }

    /// A checked pure unit whose body is released keeps the verdict of the
    /// scan a retained body would get. Only a complete scan counts: a
    /// callee not yet checked leaves the unit unrecorded, so it stays an
    /// observer exactly as before. A recursive call is a backedge. A unit
    /// that returns a function, a suspended computation (`Later`, `Thunk`,
    /// `Lazy`) or a value of a type variable (which may be either) is never
    /// recorded: what its result does when applied or forced is not in its
    /// body (`pass t = t`). Its result is what remains of its type after
    /// its visible parameters and the proof and type binders among and
    /// after them, which take no runtime word; `arity` counts its runtime
    /// ones.
    pub(crate) fn unit_is_byte_free(
        &self,
        id: &GlobalId,
        arity: usize,
        body: &ECore,
        defer_missing: bool,
        only_module_bodies: Option<&str>,
        extra_byte_free: Option<&HashMap<GlobalId, usize>>,
    ) -> bool {
        let (visible, scheme_ty) = match (self.native_visible_arity(id, arity), self.lookup_qualified_by_head(&id.symbol())) {
            (Some(visible), Some(value)) => (visible, &value.scheme.ty),
            _ => {
                let Some(scheme) = self.interface_method_schemes.get(id) else { return false };
                if !scheme.ctx.is_empty() { return false; }
                let module_params = id.as_str().split('.').next().and_then(|m| self.module_params.get(m)).map_or(0, Vec::len);
                let implicit = module_params + scheme.ctx.len() + scheme.val_params.len();
                let Some(visible) = arity.checked_sub(implicit) else { return false };
                (visible, &scheme.ty)
            }
        };
        let transparent = |ty: &Ty| matches!(ty, Ty::Fun(domain, ..) | Ty::Pi { dom: domain, .. }
            if matches!(self.uni.zonk(domain), Ty::Prp(_) | Ty::Sort(_)));
        let mut result = scheme_ty;
        for position in 0..=visible {
            while transparent(result) {
                let (Ty::Fun(_, _, _, cod) | Ty::Pi { cod, .. }) = result else { return false };
                result = cod;
            }
            if position == visible { break; }
            match result {
                Ty::Fun(_, _, _, cod) | Ty::Pi { cod, .. } => result = cod,
                _ => return false,
            }
        }
        if matches!(self.uni.zonk(result), Ty::Fun(..) | Ty::Pi { .. } | Ty::Later { .. } | Ty::Thunk { .. }
            | Ty::Lazy { .. } | Ty::Param(_) | Ty::Meta(_) | Ty::App(..) | Ty::Forall(_) | Ty::Qual(..)) { return false; }
        let path = NativeEffectPath {
            unit: id,
            arity,
            parent: None,
            only_module_bodies,
            extra_byte_free,
        };
        let mut missing = false;
        !self.native_core_effect(body, Some(&path), &mut missing, defer_missing) && !missing
    }

    fn note_released_byte_free(&mut self, id: &GlobalId, arity: usize, body: &ECore) {
        if self.unit_is_byte_free(id, arity, body, true, Some(&self.current_module), None) {
            self.byte_free_units.insert(id.clone(), arity);
        }
    }

    #[crate::grows_stack]
    fn native_core_effect(&self, core: &ECore,
        visiting: Option<&NativeEffectPath<'_>>, missing: &mut bool, defer_missing: bool) -> bool {
        match core {
            ECore::Prim(operation) => Self::native_primitive_observes_bytes(*operation),
            ECore::Global(id, _) => self.native_callable_effect(id, visiting, missing, defer_missing),
            ECore::App(head, arguments) => match &**head {
                // Only a known callee's own scan covers the call, and only
                // up to its parameter count: a local, a chosen (`if`/`case`)
                // or computed function, and an over-application all run
                // code no scan saw.
                ECore::Global(id, _) => {
                    let over_applied = match self.native_known_leaf_observes_bytes(&id.symbol()) {
                        Some(_) => false,
                        None => match self.native_unit_arity_in(id, visiting).or_else(|| {
                            let mut ancestor = visiting;
                            while let Some(entry) = ancestor {
                                if entry.unit == id { return Some(entry.arity); }
                                ancestor = entry.parent;
                            }
                            None
                        }) {
                            Some(arity) => arguments.len() > arity,
                            None if defer_missing => { *missing = true; false }
                            None => true,
                        },
                    };
                    over_applied
                        || self.native_core_effect(head, visiting, missing, defer_missing)
                        || arguments.iter().any(|argument| self.native_core_effect(argument, visiting, missing, defer_missing))
                }
                ECore::DictProj(dictionary, slot, _, _) =>
                    self.dict_proj_observes_bytes(dictionary, *slot, Some(arguments.len()), visiting, missing, defer_missing)
                        || arguments.iter().any(|argument| self.native_core_effect(argument, visiting, missing, defer_missing)),
                ECore::Prim(_) | ECore::Ctor(..) =>
                    self.native_core_effect(head, visiting, missing, defer_missing)
                        || arguments.iter().any(|argument| self.native_core_effect(argument, visiting, missing, defer_missing)),
                _ => true,
            },
            ECore::Let(_, value, body) | ECore::Join { body: value, rest: body, .. } =>
                self.native_core_effect(value, visiting, missing, defer_missing)
                    || self.native_core_effect(body, visiting, missing, defer_missing),
            ECore::Jump { args, .. } => args.iter()
                .any(|argument| self.native_core_effect(argument, visiting, missing, defer_missing)),
            ECore::If(condition, yes, no) => self.native_core_effect(condition, visiting, missing, defer_missing)
                || self.native_core_effect(&yes.body, visiting, missing, defer_missing)
                || self.native_core_effect(&no.body, visiting, missing, defer_missing),
            ECore::Case { scrut, alts } => self.native_core_effect(scrut, visiting, missing, defer_missing)
                || alts.iter().any(|alt| self.native_core_effect(&alt.body, visiting, missing, defer_missing)),
            // A record field read touches no buffer (a codata observation
            // applies the closure it reads, an application scanned above).
            ECore::Proj(base, ..) => self.native_core_effect(base, visiting, missing, defer_missing),
            // Source positions (meta lints, `#[materialize]`) and effect
            // checks wrap a term without running anything of their own.
            ECore::At(_, inner) | ECore::EffCheck(inner, _) =>
                self.native_core_effect(inner, visiting, missing, defer_missing),
            ECore::DictProj(dictionary, slot, _, _) =>
                self.dict_proj_observes_bytes(dictionary, *slot, None, visiting, missing, defer_missing),
            // A pending literal (`Lit`) resolves to one of these constants.
            ECore::Int(_) | ECore::Wide(_) | ECore::ConstBig { .. } | ECore::ConstBytes(_)
                | ECore::ConstString { .. } | ECore::ConstSym(_) | ECore::Bool(_) | ECore::Lit(_)
                | ECore::Unit | ECore::Var(_) | ECore::Ctor(..) | ECore::StrLit(_) => false,
            _ => true,
        }
    }

    fn check_native_no_byte_debts(&self) -> Result<()> {
        for debt in self.native_no_byte_debts.borrow().iter() {
            // No journal or partial SCC result participates in this scan.
            // A backedge terminates traversal only: the ancestor still
            // inspects every remaining branch and callee before success.
            if self.native_callable_effect(&debt.callee, None, &mut false, false) {
                return Err(Error::at(debt.span, format!(
                    "deferred byte footprint for `{}` in `{}` did not discharge: the actual retained all-branch body is missing, unsupported or observes memory",
                    debt.callee.symbol(), debt.owner.symbol())));
            }
        }
        Ok(())
    }

    fn record_ev_carrier_use(&self, local: LocalId, span: ast::Span) {
        self.record_formal_read(local);
        if self.ev_derivs.contains_key(&local) {
            self.note_pattern_scope_read();
            // The footprint the carrier's evidence is about: the regions a
            // `Dec (copyOut m < 5)` or a refined value observes, else the
            // byte-content epoch. A region write then invalidates it.
            let mut footprint = self.ev_footprints.get(&local).cloned().unwrap_or_default();
            if footprint.is_empty() {
                footprint.push(BYTE_CONTENT_EPOCH.to_owned());
            }
            self.ev_uses.borrow_mut().push((local, footprint, self.ev_writes.len(), span));
        }
    }

    /// A value handed on (an argument, a constructor field, a literal
    /// element, a definition's result) is taken as fresh where it lands, so
    /// handing it on is a use of the oldest evidence it holds or captures,
    /// however it is spelled. Only a type that cannot hold evidence at all
    /// exempts it.
    fn record_ev_value_use(&self, value: &ECore, ty: &Ty, span: ast::Span) {
        if !self.ty_may_hold_evidence(&self.uni.zonk(ty)) {
            return;
        }
        if let Some(local) = self.ev_carrier_local(value) {
            self.record_ev_carrier_use(local, span);
        }
    }

    /// A definition's result goes to its caller, who takes it as made at
    /// the call: returning it is a use, after every write the body made.
    fn record_ev_result_use(&self, body: &ECore, result: &Ty, span: ast::Span) {
        self.record_ev_value_use(body, result, span);
    }

    fn ev_callee_carrier(&self, core: &ECore) -> Option<LocalId> {
        self.ev_carrier_local(core)
    }

    /// The oldest evidence a deferred body checked from `uses_start` and
    /// `locals_start` uses from outside it: a local bound before the body
    /// (a parameter, a `case`-bound proof) or one that inherited the
    /// derivation of a local in scope there. What the body derives itself
    /// is checked each time it runs, not where it is made.
    fn captured_ev_derivation(&self, env: &Env, uses_start: usize, locals_start: LocalId) -> Option<(usize, ast::Span)> {
        let uses = self.ev_uses.borrow();
        uses[uses_start.min(uses.len())..].iter()
            .filter_map(|(local, _, _, _)| {
                let derivation = *self.ev_derivs.get(local)?;
                let resolved = self.value_aliases.get(local).unwrap_or(local);
                let outer = local.0 < locals_start.0 || resolved.0 < locals_start.0
                    || env.locals.iter().any(|(_, scoped, _)| self.ev_derivs.get(scoped) == Some(&derivation));
                outer.then_some(derivation)
            })
            .min_by_key(|(epoch, _)| *epoch)
    }

    /// A closure is as old as the evidence its body uses from outside:
    /// that evidence is used again whenever the closure runs.
    /// The union of the footprints of the uses captured since `uses_start`
    /// from outside the deferred body: what a closure or memo cell is about,
    /// regions included (a `Dec (copyOut m < 5)` captured by a closure makes
    /// the closure as old as that region evidence).
    fn captured_footprint(&self, env: &Env, uses_start: usize, locals_start: LocalId) -> Vec<String> {
        let uses = self.ev_uses.borrow();
        let mut out: Vec<String> = Vec::new();
        for (local, footprint, _, _) in uses[uses_start.min(uses.len())..].iter() {
            let Some(derivation) = self.ev_derivs.get(local) else { continue };
            let resolved = self.value_aliases.get(local).unwrap_or(local);
            let outer = local.0 < locals_start.0 || resolved.0 < locals_start.0
                || env.locals.iter().any(|(_, scoped, _)| self.ev_derivs.get(scoped) == Some(derivation));
            if !outer { continue; }
            for f in footprint {
                if !out.contains(f) { out.push(f.clone()); }
            }
        }
        out
    }

    fn capture_ev_closure(&mut self, core: ECore, env: &Env, uses_start: usize, locals_start: LocalId) -> ECore {
        let Some(derivation) = self.captured_ev_derivation(env, uses_start, locals_start) else { return core };
        let footprint = self.captured_footprint(env, uses_start, locals_start);
        let origin = self.fresh_local();
        self.note_local_ty(origin, &Ty::Unit);
        self.ev_derivs.insert(origin, derivation);
        if !footprint.is_empty() { self.ev_footprints.insert(origin, footprint); }
        ECore::Let(origin, Box::new(ECore::Unit), Box::new(core))
    }

    /// Only specifications in the defining package can make an ordinary body
    /// part of the package contract. A consumer's proof must never change
    /// the defining module's public hash.
    fn specification_helpers(&self) -> HashMap<String, std::collections::BTreeSet<String>> {
        let mut helpers = HashMap::<String, std::collections::BTreeSet<String>>::new();
        let mut pending: Vec<_> = self.specification_functions.iter()
            .filter_map(|key| Some((&key.0, self.logical_refs.get(key)?)))
            .filter(|(module, _)| !self.imported_modules.contains(*module)).collect();
        while let Some((module, refs)) = pending.pop() {
            for target in refs {
                if self.logical.contains(target) || self.staging.contains(target)
                    || self.imported_modules.contains(&target.0)
                    || (&target.0 != module && (self.embedded_modules.contains(module) != self.embedded_modules.contains(&target.0)
                        || !self.same_owning_package(self.fold_scx.as_deref(), module, &target.0)))
                {
                    continue;
                }
                if helpers.entry(target.0.clone()).or_default().insert(target.1.clone()) {
                    if let Some(edges) = self.logical_refs.get(target) { pending.push((&target.0, edges)); }
                }
            }
        }
        helpers
    }

    /// A memo cell is as old as the oldest evidence its body holds or uses
    /// from outside: forcing it hands that over.
    fn note_deferred_age(&mut self, cell: LocalId, body: &ECore, env: &Env, uses_start: usize, locals_start: LocalId) {
        let held = self.ev_carrier_below(body, locals_start).map(|local| self.ev_derivs[&local]);
        let used = self.captured_ev_derivation(env, uses_start, locals_start);
        if let Some(derivation) = held.into_iter().chain(used).min_by_key(|(epoch, _)| *epoch) {
            let footprint = self.captured_footprint(env, uses_start, locals_start);
            self.ev_derivs.insert(cell, derivation);
            if !footprint.is_empty() { self.ev_footprints.insert(cell, footprint); }
            return;
        }
        // The body derives its own byte or region evidence (a `decide` or a
        // call) and runs once, at the first demand. The value it hands over
        // is dated there; every later demand reuses that age.
        let carries = self.local_tys.get(&cell).is_none_or(|ty| {
            let ty = self.uni.zonk(ty);
            self.native_type_carries_byte_evidence(&ty) || !self.ty_evidence_footprint(&ty, env).is_empty()
        });
        if carries {
            self.memo_cells.insert(cell);
        }
    }

    /// A memo cell's cached value is dated at its first demand: the body
    /// ran then, so evidence it derived is that old at every later demand.
    fn note_memo_demand(&mut self, cell: LocalId, span: ast::Span) {
        if self.memo_cells.remove(&cell) {
            self.ev_derivs.insert(cell, (self.ev_writes.len(), span));
            let footprint = self.local_tys.get(&cell).map(|ty| {
                let ty = self.uni.zonk(ty);
                self.ty_evidence_footprint(&ty, &Env::default())
            }).unwrap_or_default();
            if !footprint.is_empty() {
                self.ev_footprints.insert(cell, footprint);
            }
        }
    }
    /// Run after ordinary global headers/layouts exist, before any body is
    /// finalized. Syntax references select necessary temporary retention;
    /// they never supply an equation, readonly fact, or proof authority.
    fn prepare_native_source_proofs(&mut self) -> Result<()> {
        // Classify only checked constructor fields, including transparent
        // type aliases already resolved by ordinary header conversion.
        loop {
            let mut changed = false;
            for value in self.qualified.values() {
                let ValueKind::Ctor { field_tys, .. } = &value.kind else { continue };
                if !field_tys.iter().any(|ty| self.native_type_carries_byte_evidence(ty)) { continue; }
                let mut result = &value.scheme.ty;
                while let Ty::Fun(_, _, _, next) | Ty::Pi { cod: next, .. } = result { result = next; }
                if let Ty::Adt(identity, _) = result {
                    changed |= self.native_live_evidence_types.insert(identity.to_string());
                }
            }
            if !changed { break; }
        }
        // Data types no field of which can hold evidence (or, for the second
        // set, a closure), their type arguments aside: those are judged where
        // the type is used. A greatest fixpoint, so `List` qualifies.
        let mut fields_of: HashMap<String, Vec<Ty>> = HashMap::new();
        for value in self.qualified.values() {
            let ValueKind::Ctor { field_tys, .. } = &value.kind else { continue };
            let mut result = &value.scheme.ty;
            while let Ty::Fun(_, _, _, next) | Ty::Pi { cod: next, .. } = result { result = next; }
            if let Ty::Adt(identity, _) = result {
                fields_of.entry(identity.to_string()).or_default().extend(field_tys.iter().cloned());
            }
        }
        for (module, name) in &self.codata_types {
            fields_of.remove(&format!("{module}.{name}"));
        }
        self.evidence_free_types = free_data_types(&fields_of, false);
        self.closure_free_types = free_data_types(&fields_of, true);
        #[crate::grows_stack]
        fn prop_heads(prop: &PTerm, heads: &mut Vec<(String, usize)>) {
            match prop {
                PTerm::Eq(a, b) | PTerm::Cmp(_, a, b) => {
                    index_term_heads(a, heads); index_term_heads(b, heads);
                }
                PTerm::And(a, b) | PTerm::Or(a, b) => { prop_heads(a, heads); prop_heads(b, heads); }
                PTerm::Not(p) => prop_heads(p, heads),
                PTerm::Pred(_, value) => index_term_heads(value, heads),
                _ => {}
            }
        }
        #[crate::grows_stack]
        fn goal_heads(ty: &Ty, heads: &mut Vec<(String, usize)>) {
            match ty {
                Ty::Fun(domain, _, _, result) | Ty::Pi { dom: domain, cod: result, .. } => {
                    goal_heads(domain, heads);
                    goal_heads(result, heads);
                }
                Ty::Prp(prop) => prop_heads(prop, heads),
                _ => {}
            }
        }
        let mut work = Vec::new();
        for key in &self.logical {
            let Some(scheme) = self.top_schemes.get(key) else { continue };
            let mut heads = Vec::new();
            goal_heads(&self.uni.zonk(&scheme.ty), &mut heads);
            for obligation in &scheme.obligs {
                if let PropOblig::Pred(predicate) = obligation { prop_heads(predicate, &mut heads); }
            }
            let mut selected = false;
            for (head, _) in heads {
                if let Some(value) = self.lookup_qualified_by_head(&head) {
                    let id = fn_id(&value.module, &value.name);
                    if !self.native_source_cohort.contains(&id) { work.push(id); }
                    selected = true;
                }
            }
            if selected { self.native_source_cohort.insert(fn_id(&key.0, &key.1)); }
        }
        while let Some(id) = work.pop() {
            if !self.native_source_cohort.insert(id) { continue; }
            let Some((module, name)) = id.parts() else { continue };
            if self.imported_modules.contains(module) {
                if self.top_equation_indices(module, name).is_empty() {
                    let iface = self.fold_scx.as_ref().and_then(|cx| cx.imported.get(module))
                        .ok_or_else(|| Error::plain(format!("missing interface for {module}")))?;
                    if let Some(clauses) = crate::native_wire::transparent_equations(iface, name).map_err(Error::plain)? {
                        self.register_equations(module, clauses.into_iter().map(|eq| (name.to_owned(), Arc::new(eq))));
                    }
                }
                // The codec has already resolved global names. Lexical
                // names must not be looked up again in an import view.
                for equation in self.top_equations(module, name) {
                    let mut visit = |t: &ast::Term| {
                        let names = match t {
                            ast::Term::Var(path) => std::slice::from_ref(&path.name),
                            ast::Term::Infix(_, operators, _) => operators.as_slice(),
                            _ => return,
                        };
                        for name in names {
                            let Some(binding) = name.resolved_binding() else { continue };
                            work.push(fn_id(binding.module(), binding.name()));
                        }
                    };
                    for t in equation.terms() { for_each_subterm(t, &mut visit); }
                    for decl in &equation.locals {
                        match decl {
                            ast::LocalDecl::Eq { body, .. } | ast::LocalDecl::Bind { body, .. }
                            | ast::LocalDecl::Lazy { body, .. } => for_each_subterm(body, &mut visit),
                            ast::LocalDecl::Sig { .. } => {}
                        }
                    }
                }
                continue;
            }
            let mut references = Vec::new();
            for equation in self.top_equations(module, name) {
                ast::collect_term_refs(&equation.body, &mut references);
                if let Some(guard) = &equation.guard { ast::collect_term_refs(guard, &mut references); }
                for declaration in &equation.locals {
                    match declaration {
                        ast::LocalDecl::Eq { body, .. } | ast::LocalDecl::Bind { body, .. }
                            | ast::LocalDecl::Lazy { body, .. } => ast::collect_term_refs(body, &mut references),
                        ast::LocalDecl::Sig { .. } => {}
                    }
                }
            }
            for reference in references {
                let Some((module, name)) = self.resolve_top(module, &reference) else { continue };
                let Some(value) = self.qualified.get(&(module, name)) else { continue };
                if matches!(value.kind, ValueKind::TopFn | ValueKind::Prim(_) | ValueKind::PrimDecl { .. }) {
                    let dependency = fn_id(&value.module, &value.name);
                    work.push(dependency);
                }
            }
        }
        Ok(())
    }

    #[crate::grows_stack]
    fn native_proof_marker_ids(&self, core: &ECore, out: &mut Vec<LocalId>) {
        match core {
            ECore::Let(local, rhs, body) => {
                if self.native_source_proofs.requests.iter().any(|proof| proof.request.original_marker == *local) {
                    out.push(*local);
                }
                self.native_proof_marker_ids(rhs, out);
                self.native_proof_marker_ids(body, out);
            }
            ECore::App(head, args) => {
                self.native_proof_marker_ids(head, out);
                for arg in args { self.native_proof_marker_ids(arg, out); }
            }
            ECore::If(condition, yes, no) => {
                self.native_proof_marker_ids(condition, out);
                self.native_proof_marker_ids(&yes.body, out);
                self.native_proof_marker_ids(&no.body, out);
            }
            ECore::Case { scrut, alts } => {
                self.native_proof_marker_ids(scrut, out);
                for alt in alts { self.native_proof_marker_ids(&alt.body, out); }
            }
            ECore::Lam { body, .. } | ECore::PolyIntro { body, .. }
                | ECore::LitFold { body, .. } => self.native_proof_marker_ids(body, out),
            ECore::DictProj(value, ..) | ECore::Proj(value, ..) | ECore::Demand(value, _)
                | ECore::LazyInit(_, value) | ECore::BoxInit(_, value, _)
                | ECore::BoxGet(value, _) | ECore::BoxClear(value, _)
                | ECore::RefSet(_, value, _) => self.native_proof_marker_ids(value, out),
            ECore::MkClos { env, .. } | ECore::InstDict(_, env, _, _)
                | ECore::DeclsQuote { holes: env, .. } =>
                for value in env { self.native_proof_marker_ids(value, out); },
            ECore::Quote { holes, body, .. } => {
                for hole in holes { self.native_proof_marker_ids(hole, out); }
                self.native_proof_marker_ids(body, out);
            }
            ECore::HandleEvidence { handler, body, .. } => {
                self.native_proof_marker_ids(handler, out);
                self.native_proof_marker_ids(body, out);
            }
            ECore::Join { body, rest, .. } => {
                self.native_proof_marker_ids(body, out);
                self.native_proof_marker_ids(rest, out);
            }
            ECore::Jump { args, .. } =>
                for argument in args { self.native_proof_marker_ids(argument, out); },
            _ => {}
        }
    }

    fn defer_native_source_proof(&mut self, env: &Env, prop: &PTerm, span: ast::Span) -> Result<Option<ECore>> {
        let Some(owner) = self.checking_definitions.last().cloned() else { return Ok(None) };
        if !self.retains_native_source_unit(&owner) { return Ok(None); }
        let source: HashMap<_, _> = env.locals.iter().map(|(name, local, _)| (name.clone(), *local)).collect();
        let goal = self.proof_values_in_scope(prop, &source, &Env::default());
        let evidence = self.evidence_in(env);
        let mut dependencies = Vec::new();
        let mut hypotheses = Vec::new();
        let mut used = Vec::new();
        for item in &evidence.items {
            let (_, proposition, local, _) = item;
            if let Some(dependency) = self.native_pending_locals.get(local).copied() {
                if dependency == usize::MAX { return Err(Error::at(span, "cyclic pending source proof cannot be its own evidence")); }
                if !dependencies.contains(&dependency) { dependencies.push(dependency); }
            }
            hypotheses.push(self.proof_values_in_scope(proposition, &source, &Env::default()));
            used.push(item);
        }
        self.note_ev_used(&used, span, evidence.at);
        let mut locals = Vec::new();
        for (_, local, scheme) in &env.locals {
            let local = self.value_aliases.get(local).copied().unwrap_or(*local);
            let ty = self.uni.zonk(&scheme.ty);
            if !matches!(ty, Ty::Prp(_) | Ty::Sort(_)) && !locals.iter().any(|(old, _)| *old == local) {
                locals.push((local, ty));
            }
        }
        let marker = self.fresh_local();
        self.note_local_ty(marker, &Ty::Unit);
        let request = crate::prim_verify::translate_val::CoreProofSiteRequest {
            owner, original_marker: marker, goal, locals, evidence: hypotheses,
            erased_roots: Vec::new(), logical: self.current_logical.as_ref()
                .is_some_and(|key| self.logical.contains(key)),
        };
        self.native_source_proofs.requests.push(PendingNativeSourceProof { request, dependencies, span });
        // This provisional node is not evidence authority. The original body
        // and all its proof dependencies must pass the final seal first.
        Ok(Some(ECore::Let(marker, Box::new(ECore::Unit), Box::new(ECore::Unit))))
    }

    fn note_native_pending_local(&mut self, local: LocalId, core: &ECore) {
        let mut markers = Vec::new();
        self.native_proof_marker_ids(core, &mut markers);
        if let Some(marker) = markers.last() {
            if let Some(index) = self.native_source_proofs.requests.iter()
                .position(|proof| proof.request.original_marker == *marker) {
                self.native_pending_locals.insert(local, index);
            }
        }
    }

    fn mark_native_proof_root(&mut self, root: LocalId, core: &ECore) {
        let mut markers = Vec::new();
        self.native_proof_marker_ids(core, &mut markers);
        if markers.is_empty() { return; }
        self.native_source_proofs.erased_roots.insert(root);
        for request in &mut self.native_source_proofs.requests {
            if markers.contains(&request.request.original_marker)
                && !request.request.erased_roots.contains(&root) {
                request.request.erased_roots.push(root);
            }
        }
    }

    /// Move an erased proof computation into the actual checked body at its
    /// strict argument position. Its entire RHS is erased only after seal.
    fn retain_native_proof_argument(&mut self, core: ECore, bindings: &mut Vec<(LocalId, ECore)>) -> ECore {
        let mut markers = Vec::new();
        self.native_proof_marker_ids(&core, &mut markers);
        if markers.is_empty() { return core; }
        let root = self.fresh_local();
        self.note_local_ty(root, &Ty::Unit);
        self.mark_native_proof_root(root, &core);
        bindings.push((root, core));
        ECore::Unit
    }

    fn retain_native_call_proof(&mut self, checked: ECore, prefix: &mut ECore,
        prior: &[(Option<ITerm>, Ty, ast::Span)], bindings: &mut Vec<(LocalId, ECore)>,
        span: ast::Span) -> Result<ECore> {
        let mut markers = Vec::new();
        self.native_proof_marker_ids(&checked, &mut markers);
        if markers.is_empty() { return Ok(checked); }
        if let ECore::App(head, arguments) = prefix {
            if !matches!(&**head, ECore::Global(..) | ECore::Prim(_) | ECore::Ctor(..) | ECore::Var(_)) {
                return Err(Error::at(span, "a source proof checkpoint needs its actual strict callable prefix"));
            }
            let carriers: Vec<_> = prior.iter().filter_map(|(_, ty, _)|
                (!matches!(self.uni.zonk(ty), Ty::Prp(_) | Ty::Sort(_))).then_some(ty)).collect();
            if carriers.len() != arguments.len() {
                return Err(Error::at(span, "a source proof checkpoint cannot reconstruct an erased callable stage"));
            }
            for (argument, carrier) in arguments.iter_mut().zip(carriers) {
                let local = self.fresh_local();
                self.note_local_ty(local, carrier);
                let value = std::mem::replace(argument, ECore::Var(local));
                self.note_ev_carrier(local, &value);
                bindings.push((local, value));
            }
        }
        Ok(self.retain_native_proof_argument(checked, bindings))
    }
}
