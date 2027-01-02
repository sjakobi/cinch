// Lexical, source-ordered pattern fallthroughs. These are decision-graph
// continuations, not runtime closures or a cache across checker contexts.

#[derive(crate::StackClone)]
enum RowBody<'a> {
    Source(std::borrow::Cow<'a, ast::Term>),
    Fallthrough {
        frame: std::rc::Rc<RefCell<MatrixFallback<'a>>>,
        facts: Vec<MatrixFallbackFact>,
        effects_dirty: bool,
    },
    DoRest {
        mode: DoMode,
        stmts: Vec<ast::DoStmt>,
        ret_ty: Ty,
        kv: Option<Cont>,
        span: ast::Span,
    },
    EarlyReturn {
        ctor_gid: crate::core::GlobalId,
        type_args: Vec<Ty>,
        payload_var: Option<ast::Name>,
        ret_ty: Ty,
        kv: Option<Cont>,
        span: ast::Span,
    },
    /// Synthetic fallback row used only when elaborating an unreachable arm
    /// in isolation so non-matching branches short-circuit without checking.
    Skip,
}

#[derive(crate::StackClone)]
enum MatrixFallbackFact {
    Column { column: ECore, key: BranchKey, span: ast::Span },
    Guard { facts: Vec<Fact>, end: usize, span: ast::Span },
}

struct MatrixFallback<'a> {
    id: crate::core::JoinId,
    rows: Vec<Row<'a>>,
    cols: Vec<ECore>,
    types: Vec<Ty>,
    expected: Ty,
    type_key: Vec<Ty>,
    outer: HashSet<LocalId>,
    usage_boundary: usize,
    writes: usize,
    target: Option<MatrixFallbackTarget>,
}

struct MatrixFallbackTarget {
    body: ECore,
    outer_uses: HashMap<LocalId, UseNode>,
    inner_uses: HashMap<LocalId, UseNode>,
}

impl Checker {
    /// Select only a closed, obligation-free method dictionary at its
    /// existing typed producer. Actual deferred wants remain holes.
    fn settle_closed_method_dictionary(
        &mut self, method: &mut ECore,
        producer: Option<(&Ty, &[std::ops::Range<usize>], &crate::types::Snapshot)>,
    ) {
        fn closed(ty: &Ty) -> bool {
            match ty {
                Ty::Int | Ty::Nat | Ty::Bool | Ty::Unit | Ty::Bytes | Ty::Sym | Ty::Prim(_) => true,
                Ty::Adt(_, args) | Ty::Tuple(args) => args.iter().all(closed),
                _ => false,
            }
        }
        #[crate::grows_stack]
        fn owned_argument(ty: &Ty, uni: &Unifier, owned: &[std::ops::Range<usize>]) -> bool {
            match ty {
                Ty::Meta(id) => uni.type_meta_is_owned(*id, owned),
                Ty::Adt(_, args) | Ty::Tuple(args) => args.iter().all(|arg| owned_argument(arg, uni, owned)),
                _ => closed(ty),
            }
        }
        #[crate::grows_stack]
        fn selected_closed(selected: &DictExpr, uni: &ResolverUni<'_>) -> bool {
            match selected {
                DictExpr::Instance(_, dictionaries, types) => types.iter().all(|ty| closed(&uni.zonk(ty)))
                    && dictionaries.iter().all(|dictionary| selected_closed(dictionary, uni)),
                DictExpr::Binder(_) | DictExpr::Marker | DictExpr::Field(..) | DictExpr::Getter(_) => false,
            }
        }
        if self.collecting_declarations || self.provisional_declarations
            || self.declaration_seed.is_some() || self.self_instance.is_some() { return; }
        let ECore::DictProj(dictionary, ..) = method else { return; };
        let ECore::Hole(id) = dictionary.as_ref() else { return; };
        let Some(position) = self.wants.iter().position(|want| want.id == *id) else { return; };
        let want = &self.wants[position];
        if let Some(selected) = &want.solved { **dictionary = dict_expr_ecore(selected); return; }
        let wanted = self.uni.zonk_class(&want.class);
        if !want.scope.is_empty() { return; }
        let evidence_index = match &want.evidence_index {
            Some(index @ ITerm::MVar(id)) if self.uni.resolve_idx(index) == *index => Some(*id),
            Some(_) => return,
            None => None,
        };
        let solver_types = self.uni.type_meta_watermark();
        let needs_owned = !wanted.args.iter().all(closed);
        if needs_owned {
            let Some((container, owned, origin)) = producer else { return; };
            let uni_ref = self.uni.borrow();
            if !closed(&uni_ref.zonk(container))
                || !wanted.args.iter().all(|arg| owned_argument(arg, &uni_ref, owned))
                || !uni_ref.snapshot_changes_confined(origin, owned, solver_types, evidence_index) { return; }
        }
        // All ordinary headers and method obligations were registered
        // before body elaboration. Use the same selection and coherence
        // algorithm, with its real inference store moved, not copied.
        let mut uni = self.uni.take();
        let checkpoint = uni.snapshot();
        let want = &self.wants[position];
        let mut resolver = DictionaryResolver::new(self, ResolverUni::Owned(uni));
        let result = resolver.solve(&want.class, &want.scope, 0, want.span);
        let eligible = resolver.transfers.iter().all(|transfer| {
            let instance = &self.resolution_instances()[transfer.instance];
            !instance.base && instance.closed_declaration_header()
                && instance.method_obligs.is_empty()
                && instance.method_contracts.iter().all(|(_, _, scheme)| scheme.obligs.is_empty())
                && instance.ctx.iter().all(|item| matches!(item, InstCtx::Dict(..)))
                && transfer.obligs.is_empty() && transfer.container.is_none()
                && transfer.wanted.args.iter().all(|arg| {
                    let arg = resolver.uni.zonk(arg);
                    closed(&arg) && self.refine_view(&arg).is_none()
                })
        });
        let selected = match result {
            Ok(Solved(selected @ DictExpr::Instance(..))) if eligible
                && want.class.args.iter().all(|ty| closed(&resolver.uni.zonk(ty)))
                && selected_closed(&selected, &resolver.uni) => {
                let index_ok = want.evidence_index.as_ref().is_none_or(|index| {
                    let actual = resolver.uni.with_ref(|u| selected.index_with(u, &|local| IndexDictionaryBinding::from(*local).0));
                    resolver.uni.unify_idx(index, &actual).is_ok()
                });
                let confined = !needs_owned || producer.is_some_and(|(_, owned, origin)|
                    resolver.uni.with_ref(|u| u.snapshot_changes_confined(origin, owned, solver_types, evidence_index)));
                (index_ok && confined).then_some(selected)
            }
            _ => None,
        };
        // Admitted transfers are obligation-free and unrefined, so the
        // ordinary transfer recorder has no proof work. Failed trials
        // publish neither fresh inference variables nor index facts.
        if selected.is_some() { resolver.uni.commit(checkpoint); }
        else { resolver.uni.rollback_to(checkpoint); }
        let DictionaryResolver { uni, .. } = resolver;
        self.uni.set(uni.into_owned());
        if let Some(selected) = selected {
            **dictionary = dict_expr_ecore(&selected);
            self.wants[position].solved = Some(selected);
        }
    }

    #[crate::grows_stack]
    fn compile_rows<'a>(
        &mut self, mut rows: Vec<Row<'a>>, cols: Vec<ECore>, types: Vec<Ty>,
        expected: &Ty, span: ast::Span, uncovered: &CoveragePath<'_>,
    ) -> Result<ECore> {
        for row in &rows {
            if row.pats.len() != types.len() || cols.len() != types.len() {
                return Err(Error::at(span, "pattern matrix row has the wrong number of columns"));
            }
            check_row_binders(&row.pats)?;
        }
        if types.is_empty() || !self.param_facts.is_empty()
            || rows.iter().any(|row| row.proof.is_some() || row.weight.is_some())
            || matches!(self.uni.zonk(expected), Ty::Prp(_))
        {
            return self.compile_rows_matrix(rows, cols, types, expected, span, uncovered);
        }
        let Some(split) = self.matrix_fallback_split(&rows, &cols, &types) else {
            return self.compile_rows_matrix(rows, cols, types, expected, span, uncovered);
        };
        // A genuine guard checks its false continuation, even when its
        // pattern matched. Without one, only fully irrefutable suffixes can
        // be hidden behind a jump: remaining explicit patterns must retain
        // the original matrix's validation order, even after shadowing.
        let irrefutable_suffix = rows[split..].iter().all(|row| row.pats.iter()
            .all(|pattern| matches!(pattern, ast::Pat::Var(..) | ast::Pat::Wild(_))));
        if !irrefutable_suffix
            && !rows[..split].iter().all(|row| row.guard.is_some_and(|guard| !guard_always_true(guard)))
        {
            return self.compile_rows_matrix(rows, cols, types, expected, span, uncovered);
        }
        let mut suffix = rows.split_off(split);
        self.bind_pattern_columns(&mut suffix, &cols[..1], &types[..1])?;
        let mut outer = HashSet::new();
        for row in &suffix {
            outer.extend(row.env.locals.iter().map(|(_, local, _)| *local));
            outer.extend(row.env.dicts.iter().map(|(local, _)| *local));
        }
        for column in &cols {
            let mut free = Vec::new();
            free_locals(column, &mut Vec::new(), &mut free);
            outer.extend(free);
        }
        let type_key = self.matrix_fallback_types(&suffix, &types[1..], expected)
            .map(|ty| self.uni.zonk(ty)).collect();
        let env = suffix[0].env.clone();
        let index = suffix[0].idx;
        let usage_boundary = self.next_local;
        let frame = std::rc::Rc::new(RefCell::new(MatrixFallback {
            id: crate::core::JoinId(self.fresh_local().0), rows: suffix,
            cols: cols[1..].to_vec(), types: types[1..].to_vec(),
            expected: expected.clone(), type_key, outer, usage_boundary,
            writes: self.ev_writes.len(), target: None,
        }));
        rows.push(Row {
            proof: None, pats: vec![ast::Pat::Wild(span); cols.len()],
            guard: None, guard_locals: &[],
            body: RowBody::Fallthrough { frame: frame.clone(), facts: Vec::new(), effects_dirty: false },
            env, idx: index, consumed: Vec::new(), weight: None, guard_weight: None,
        });
        let rest = self.compile_rows_matrix(rows, cols, types, expected, span, uncovered)?;
        let mut frame = frame.borrow_mut();
        let Some(target) = frame.target.take() else { return Ok(rest); };
        // Locals born inside the continuation exist only when it executes.
        // Their counts are checked once in that lexical body, not zero-joined
        // against arms which do not enter it or replayed at every jump.
        for (local, usage) in target.inner_uses {
            self.uses.entry(local).or_default().seq_add(&usage);
        }
        Ok(ECore::Join {
            id: frame.id, params: Vec::new(), body: Box::new(target.body), rest: Box::new(rest),
        })
    }

    // A shared suffix is checked once over its original columns. Keep every
    // row that retests a prefix column in the same decision tree: after a
    // failed guard on (True, True), (_, False) cannot consume a guard capture,
    // even if both columns themselves are unrestricted. Extend the prefix
    // transitively, retaining the earliest independent suffix for sharing.
    fn matrix_fallback_split(&self, rows: &[Row], cols: &[ECore], types: &[Ty]) -> Option<usize> {
        let tests = |pat: &ast::Pat| !matches!(pat, ast::Pat::Var(..) | ast::Pat::Wild(_));
        let mut split = rows.iter().rposition(|row| row.pats.first().is_some_and(tests))? + 1;
        if split == rows.len() {
            return None;
        }
        let prefix = &rows[..split];
        let mut last = vec![0; types.len()];
        for (index, row) in rows.iter().enumerate().skip(split) {
            for (end, pat) in last.iter_mut().zip(&row.pats).skip(1) {
                if tests(pat) {
                    *end = index + 1;
                }
            }
        }
        for (index, row) in rows.iter().enumerate() {
            if index == split {
                break;
            }
            for (&end, pat) in last.iter().zip(&row.pats).skip(1) {
                if tests(pat) {
                    split = split.max(end);
                }
            }
        }
        if split != prefix.len() && prefix.iter().all(|row| self.matrix_preserves_ownership(row, cols, types)) {
            return Some(prefix.len());
        }
        (split < rows.len()).then_some(split)
    }

    // Retain sharing across overlapping columns for simple reads. Only
    // inspect declared modes of pure top-level predicates. Unknown names,
    // local calls, nested expressions and payload patterns stay in the
    // matrix. The ordinary checker still verifies every guard and loan.
    fn matrix_preserves_ownership(&self, row: &Row, cols: &[ECore], types: &[Ty]) -> bool {
        let Some(guard) = row.guard else { return false };
        let unrestricted = |local| self.effective_mult(local) == Some(Mult::Many);
        if !row.guard_locals.is_empty() || self.record_quote_bindings
            || !row.consumed.iter().copied().all(unrestricted)
        {
            return false;
        }
        for ((pat, col), ty) in row.pats.iter().zip(cols).zip(types) {
            match pat {
                ast::Pat::Wild(_) | ast::Pat::Var(..) => continue,
                ast::Pat::Con(_, args, _) if args.is_empty() => {}
                ast::Pat::Unit(_) | ast::Pat::Int(..) | ast::Pat::Str(..) | ast::Pat::Sym(..) => {}
                _ => return false,
            }
            if ty.has_meta() || !matches!(col, ECore::Var(l) if unrestricted(*l)) { return false; }
        }
        let column = |name: &ast::Name| row.pats.iter().position(|pat|
            matches!(pat, ast::Pat::Var(n, _) if n.text == name.text));
        let read = |term: &ast::Term, domain: &Ty| {
            let ast::Term::Var(path) = term else { return false };
            let name = &path.name;
            if !path.quals.is_empty() || name.local_binding().is_some() || name.resolved_binding().is_some()
                || name.scoped_reference().is_some() || name.declaration_binding().is_some() { return false; }
            let (local, ty) = if let Some(i) = column(name) {
                let (Some(ECore::Var(local)), Some(ty)) = (cols.get(i), types.get(i)) else { return false };
                (*local, self.uni.zonk(ty))
            } else if let Some((local, scheme)) = row.env.lookup_name(name) {
                (local, self.uni.zonk(&scheme.ty))
            } else { return false };
            if ty.has_meta() || matches!(ty, Ty::Ref(..) | Ty::Mut(..)) { return false; }
            match domain {
                Ty::Ref(_, inner) => **inner == ty,
                _ => *domain == ty && unrestricted(local),
            }
        };
        let ast::Term::App(head, args, _) = guard else { return read(guard, &Ty::Bool) };
        let ast::Term::Var(path) = &**head else { return false };
        if row.env.lookup_name(&path.name).is_some() || column(&path.name).is_some() { return false; }
        let Ok(global) = self.resolve_var(path, path.span()) else { return false };
        if !matches!(global.kind, ValueKind::TopFn) || !global.scheme.ctx.is_empty()
            || !global.scheme.val_params.is_empty() || !global.scheme.obligs.is_empty() { return false; }
        let mut ty = &global.scheme.ty;
        for arg in args {
            let Ty::Fun(dom, _, effects, result) = ty else { return false };
            if !effects.is_pure() || !read(arg, dom) { return false; }
            ty = result;
        }
        matches!(ty, Ty::Bool)
    }

    fn matrix_fallback_types<'b, 'a: 'b>(
        &self, rows: &'b [Row<'a>], types: &'b [Ty], expected: &'b Ty,
    ) -> impl Iterator<Item = &'b Ty> + use<'b, 'a> {
        std::iter::once(expected).chain(types).chain(rows.iter().flat_map(|row| {
            row.env.locals.iter().map(|(_, _, scheme)| &scheme.ty)
                .chain(row.env.dicts.iter().flat_map(|(_, class)| class.args.iter()))
        }))
    }

    fn matrix_fallback_scope_matches(&self, frame: &MatrixFallback, expected: &Ty) -> bool {
        self.uni.zonk(expected) == frame.type_key[0]
            && self.matrix_fallback_types(&frame.rows, &frame.types, &frame.expected)
                .zip(&frame.type_key).all(|(now, previous)| self.uni.zonk(now) == *previous)
    }

    fn bind_row_guard_facts(&mut self, row: &mut Row, facts: &[Fact], end: usize, span: ast::Span) -> Result<()> {
        if let RowBody::Fallthrough { facts: pending, .. } = &mut row.body {
            if !facts.is_empty() {
                pending.push(MatrixFallbackFact::Guard { facts: facts.to_vec(), end, span });
            }
            Ok(())
        } else {
            self.bind_facts(&mut row.env, facts, end, span)
        }
    }

    #[crate::grows_stack]
    fn compile_matrix_fallback(
        &mut self, frame: &std::rc::Rc<RefCell<MatrixFallback<'_>>>,
        facts: &[MatrixFallbackFact], effects_dirty: bool,
        expected: &Ty, span: ast::Span, uncovered: &CoveragePath<'_>,
    ) -> Result<ECore> {
        {
            let frame = frame.borrow();
            if !effects_dirty && self.ev_writes.len() == frame.writes && self.matrix_fallback_scope_matches(&frame, expected) {
                if let Some(target) = &frame.target {
                    // A stored target was checked without reading ambient
                    // evidence. New path facts cannot change its proof or
                    // ownership authority, and its free locals stay in-frame.
                    for (local, usage) in &target.outer_uses {
                        self.uses.entry(*local).or_default().seq_add(usage);
                    }
                    return Ok(ECore::Jump { id: frame.id, args: Vec::new() });
                }
            }
        }
        let (mut rows, cols, types, target_expected, candidate) = {
            let frame = frame.borrow();
            (frame.rows.clone(), frame.cols.clone(), frame.types.clone(), frame.expected.clone(),
                !effects_dirty && frame.target.is_none() && self.ev_writes.len() == frame.writes && self.matrix_fallback_scope_matches(&frame, expected))
        };
        // Replay the actual branch operations over every original row, with
        // their own aliases and the original evidence epochs. The generated
        // catch-all row is never a substitute source/proof environment.
        for fact in facts {
            match fact {
                MatrixFallbackFact::Column { column, key, span } => self.bind_column_facts(&mut rows, column, key, *span)?,
                MatrixFallbackFact::Guard { facts, end, span } => {
                    for row in &mut rows { self.bind_row_guard_facts(row, facts, *end, *span)?; }
                }
            }
        }
        let writes = self.ev_writes.len();
        self.pattern_scope_reads.borrow_mut().push(false);
        let checked = self.isolate(|checker| {
            checker.compile_rows(rows, cols, types, &target_expected, span, uncovered)
        });
        let scope_read = self.pattern_scope_reads.borrow_mut().pop().expect("fallback observation scope");
        let (body, uses) = checked?;
        let mut free = Vec::new();
        free_locals(&body, &mut Vec::new(), &mut free);
        let mut frame = frame.borrow_mut();
        let scope_matches = self.matrix_fallback_scope_matches(&frame, expected);
        let free_ok = free.iter().all(|local| frame.outer.contains(local));
        let settled = self.matrix_body_is_settled(&body, &frame.outer, frame.usage_boundary);
        if candidate && !scope_read && scope_matches && free_ok && settled && self.ev_writes.len() == writes {
            let (outer_uses, inner_uses): (HashMap<_, _>, HashMap<_, _>) = uses.into_iter()
                .partition(|(local, _)| *local == LOAN_SENTINEL || local.0 < frame.usage_boundary);
            for (local, usage) in &outer_uses {
                self.uses.entry(*local).or_default().seq_add(usage);
            }
            frame.target = Some(MatrixFallbackTarget { body, outer_uses, inner_uses });
            Ok(ECore::Jump { id: frame.id, args: Vec::new() })
        } else {
            for (local, usage) in uses { self.uses.entry(local).or_default().seq_add(&usage); }
            Ok(body)
        }
    }

    // Deferred proof dictionaries and quotation authority must not be decided
    // after the observation scope has closed. Ordinary dictionary holes whose
    // scope is confined to outer or fallback-local binders (with no evidence
    // index) resolve identically from every branch and can share one Join.
    #[crate::grows_stack]
    fn matrix_body_is_settled(&self, body: &ECore, outer: &HashSet<LocalId>, usage_boundary: usize) -> bool {
        match body {
            ECore::Int(_) | ECore::Wide(_) | ECore::ConstBig { .. } | ECore::ConstBytes(_)
            | ECore::ConstString { .. } | ECore::ConstSym(_) | ECore::Lit(_) | ECore::Bool(_)
            | ECore::Unit | ECore::Var(_) | ECore::Global(..) | ECore::Ctor(..) | ECore::Prim(_)
            | ECore::Fault | ECore::LazyAlloc | ECore::BoxAlloc => true,
            ECore::Hole(id) => self.wants.iter().find(|w| w.id == *id).is_some_and(|w| {
                w.evidence_index.is_none()
                    && w.scope.iter().all(|(local, _)| outer.contains(local) || local.0 >= usage_boundary)
            }),
            ECore::Lam { body, .. } => self.matrix_body_is_settled(body, outer, usage_boundary),
            ECore::Let(_, value, rest) => {
                self.matrix_body_is_settled(value, outer, usage_boundary)
                    && self.matrix_body_is_settled(rest, outer, usage_boundary)
            }
            ECore::LitFold { body, .. } => self.matrix_body_is_settled(body, outer, usage_boundary),
            ECore::App(head, args) => {
                self.matrix_body_is_settled(head, outer, usage_boundary)
                    && args.iter().all(|a| self.matrix_body_is_settled(a, outer, usage_boundary))
            }
            ECore::InstDict(_, args, _, _) => {
                args.iter().all(|a| self.matrix_body_is_settled(a, outer, usage_boundary))
            }
            ECore::DictProj(value, ..) | ECore::Proj(value, ..)
            | ECore::Demand(value, _) | ECore::LazyInit(_, value) | ECore::BoxInit(_, value, _)
            | ECore::BoxGet(value, _) | ECore::BoxClear(value, _) | ECore::RefSet(_, value, _) => {
                self.matrix_body_is_settled(value, outer, usage_boundary)
            }
            ECore::If(test, yes, no) => {
                self.matrix_body_is_settled(test, outer, usage_boundary)
                    && self.matrix_body_is_settled(&yes.body, outer, usage_boundary)
                    && self.matrix_body_is_settled(&no.body, outer, usage_boundary)
            }
            ECore::Case { scrut, alts } => {
                self.matrix_body_is_settled(scrut, outer, usage_boundary)
                    && alts.iter().all(|alt| self.matrix_body_is_settled(&alt.body, outer, usage_boundary))
            }
            ECore::Join { body, rest, .. } => {
                self.matrix_body_is_settled(body, outer, usage_boundary)
                    && self.matrix_body_is_settled(rest, outer, usage_boundary)
            }
            ECore::Jump { args, .. } => {
                args.iter().all(|a| self.matrix_body_is_settled(a, outer, usage_boundary))
            }
            _ => false,
        }
    }
}

// Unknown calls in guards can observe or mutate state even when their result
// supplies no proposition. Never carry a clean continuation across one.
#[crate::grows_stack]
fn matrix_guard_may_observe_write(body: &ECore) -> bool {
    match body {
        ECore::Var(_) | ECore::Bool(_) | ECore::Unit | ECore::Int(_) | ECore::Wide(_)
        | ECore::ConstBig { .. } | ECore::ConstBytes(_) | ECore::ConstString { .. }
        | ECore::ConstSym(_) | ECore::Lit(_) | ECore::Global(..) | ECore::Ctor(..) | ECore::Prim(_) => false,
        ECore::Let(_, value, rest) => matrix_guard_may_observe_write(value) || matrix_guard_may_observe_write(rest),
        ECore::If(test, yes, no) => matrix_guard_may_observe_write(test)
            || matrix_guard_may_observe_write(&yes.body) || matrix_guard_may_observe_write(&no.body),
        ECore::Case { scrut, alts } => matrix_guard_may_observe_write(scrut)
            || alts.iter().any(|alt| matrix_guard_may_observe_write(&alt.body)),
        _ => true,
    }
}

#[cfg(test)]
mod pattern_fallback_join_tests {
    use super::*;

    #[test]
    fn recursive_slot_flow_follows_actual_join_targets_and_rejects_escape() {
        let checker = Checker::new();
        let slot = LocalId(0);
        let roots = vec![KnotSlot { local: slot, name: "recursive-slot".into(), ty: Ty::Bytes }];
        let functions = HashMap::new();
        let target = crate::core::JoinId(1);
        let entered = ECore::Join {
            id: target, params: Vec::new(), body: Box::new(ECore::Var(slot)),
            rest: Box::new(ECore::Jump { id: target, args: Vec::new() }),
        };
        let unentered = ECore::Join {
            id: target, params: Vec::new(), body: Box::new(ECore::Var(slot)), rest: Box::new(ECore::Unit),
        };
        let escaped = ECore::Jump { id: target, args: Vec::new() };
        let mut flow = KnotFlow {
            checker: &checker, roots: &roots, functions: &functions,
            locals: HashMap::from([(slot, 0)]), visiting: HashSet::new(),
            initialized: HashSet::new(), joins: Vec::new(), suspended: false, span: ast::Span::new(1, 1),
        };
        let captured = flow.value(&entered).expect("a scoped zero-argument target executes");
        assert!(flow.reject(captured).unwrap_err().to_string().contains("region escape"));
        assert_eq!(flow.value(&unentered).unwrap(), None, "a definition is not executed when its rest does not jump");
        assert!(flow.value(&escaped).unwrap_err().to_string().contains("lexical join"));
    }

    #[test]
    fn joins_preserve_tail_resumption_analysis_and_actual_stripping() {
        let resume = LocalId(0);
        let target = crate::core::JoinId(1);
        let invoke = || ECore::App(Box::new(ECore::Var(resume)), vec![ECore::Int(7)]);
        let body = ECore::Join {
            id: target, params: Vec::new(), body: Box::new(invoke()),
            rest: Box::new(ECore::If(Box::new(ECore::Bool(true)),
                CBranch::new(ECore::Jump { id: target, args: Vec::new() }), CBranch::new(invoke()))),
        };
        assert!(ecore_is_tail_resumptive(&body, resume));
        let stripped = strip_tail_resumption(&body, resume);
        assert!(!ecore_mentions_local(&stripped, resume), "the direct resumption disappears in both target and rest");
        let leaked = ECore::Join {
            id: target, params: vec![(LocalId(2), Ty::Unit)], body: Box::new(invoke()),
            rest: Box::new(ECore::Jump { id: target, args: vec![ECore::Var(resume)] }),
        };
        assert!(!ecore_is_tail_resumptive(&leaked, resume), "a jump argument cannot retain the resumption");
    }

    #[test]
    fn index_projection_uses_definition_scope_not_the_jumping_scope() {
        let checker = Checker::new();
        let outer = crate::core::JoinId(1);
        let inner = crate::core::JoinId(2);
        let seven = || ECore::ConstBig { nat: false, digits: "7".into() };
        let jump = |id| ECore::Jump { id, args: Vec::new() };
        let valid = ECore::Join {
            id: outer, params: Vec::new(), body: Box::new(seven()),
            rest: Box::new(ECore::Join {
                id: inner, params: Vec::new(), body: Box::new(jump(outer)), rest: Box::new(jump(inner)),
            }),
        };
        let locals = HashMap::new();
        let types = HashMap::new();
        assert_eq!(checker.project_index_core(&valid, &locals, &types, true, 32).unwrap().to_string(), "7");
        let escaping = ECore::Join {
            id: outer, params: Vec::new(), body: Box::new(jump(inner)),
            rest: Box::new(ECore::Join {
                id: inner, params: Vec::new(), body: Box::new(seven()), rest: Box::new(jump(outer)),
            }),
        };
        assert!(checker.project_index_core(&escaping, &locals, &types, true, 32).is_none());
    }
}
