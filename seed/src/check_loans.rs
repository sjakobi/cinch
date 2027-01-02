// Region-elided `Ref T` / `Mut T` signature desugaring, call-site non-consuming
// auto-borrowing & `Mut -> Ref` reborrowing, and path-sensitive loan & liveness
// verification (`Live -> Borrowed -> Consumed`).

pub(crate) const LOAN_SENTINEL: LocalId = LocalId(usize::MAX);

pub(crate) const ELIDED_BORROW_RETURN_ERR: &str =
    "region-elided `Ref` / `Mut` is only allowed in function input parameter positions; specify an explicit region variable in return or data types (e.g. `Ref r T`)";

#[derive(crate::StackClone, Debug, PartialEq, Eq)]
pub(crate) enum CallArgAccessKind {
    SharedBorrow,
    ExclusiveBorrow,
    Consume,
}

#[derive(crate::StackClone, Debug)]
pub(crate) struct CallArgAccess {
    pub(crate) local: LocalId,
    pub(crate) path: Vec<String>,
    pub(crate) kind: CallArgAccessKind,
    pub(crate) span: ast::Span,
}

#[derive(crate::StackClone, Debug)]
pub(crate) enum LoanNode {
    /// Consuming or reading use of an obligation-tracked local (recorded by `note_use`).
    Use {
        local: LocalId,
        path: Vec<String>,
        span: ast::Span,
    },
    /// Non-consuming borrow (`Ref` or `Mut`) of `local` (or `local.path`).
    Borrow {
        local: LocalId,
        path: Vec<String>,
        is_mut: bool,
        region: String,
        escapes: bool,
        span: ast::Span,
    },
    /// Structured function call capturing callee events, per-argument events,
    /// direct argument accesses for same-call exclusivity, and any regions
    /// retained by a returned view/closure/thunk.
    Call {
        head_events: Vec<LoanNode>,
        arg_events: Vec<Vec<LoanNode>>,
        direct_accesses: Vec<CallArgAccess>,
        retained_regions: Vec<String>,
        diverges: bool,
        span: ast::Span,
    },
    /// Associates hidden retained regions (e.g. from a partial application or
    /// auto-thunked computation) with the local binder that receives the value.
    BindRetained {
        local: LocalId,
        regions: Vec<String>,
    },
    /// Control-flow split (`if`, `case`, short-circuit `&&`/`||`, pattern guards).
    Branch {
        arms: Vec<Vec<LoanNode>>,
    },
}

#[derive(Clone, Debug)]
enum LocalLiveState {
    Live,
    Consumed(ast::Span),
    PossiblyConsumed(ast::Span),
    PartialFields(Vec<(Vec<String>, ast::Span)>),
}

#[derive(Clone, Debug)]
struct ActiveLoan {
    local: LocalId,
    path: Vec<String>,
    is_mut: bool,
    region: String,
    _span: ast::Span,
}

fn paths_overlap(a: &[String], b: &[String]) -> bool {
    let n = a.len().min(b.len());
    a[..n] == b[..n]
}

fn format_place(name: &str, path: &[String]) -> String {
    if path.is_empty() {
        name.to_string()
    } else {
        format!("{name}.{}", path.join("."))
    }
}

fn collect_ast_type_names(ty: &ast::Type, out: &mut HashSet<String>) {
    match ty {
        ast::Type::Var(n, _) => {
            out.insert(n.text.clone());
        }
        ast::Type::Con(p, _) => {
            for part in p.parts() {
                out.insert(part.to_string());
            }
        }
        ast::Type::App(f, a, _) | ast::Type::IndexAnnotated(f, a, _) => {
            collect_ast_type_names(f, out);
            collect_ast_type_names(a, out);
        }
        ast::Type::Fun { arg, mult, res, .. } => {
            if let Some(m) = mult {
                out.insert(m.text.clone());
            }
            collect_ast_type_names(arg, out);
            collect_ast_type_names(res, out);
        }
        ast::Type::DepFun(b, arg, mult, res, _) => {
            out.insert(b.text.clone());
            if let Some(m) = mult {
                out.insert(m.text.clone());
            }
            collect_ast_type_names(arg, out);
            collect_ast_type_names(res, out);
        }
        ast::Type::Sigma(b, arg, res, _) | ast::Type::Exists(b, arg, res, _) => {
            out.insert(b.text.clone());
            collect_ast_type_names(arg, out);
            collect_ast_type_names(res, out);
        }
        ast::Type::Lam(b, body, _) => {
            out.insert(b.text.clone());
            collect_ast_type_names(body, out);
        }
        ast::Type::Forall(bs, body, _) => {
            for b in bs {
                out.insert(b.name.text.clone());
                if let Some(ann) = &b.ann {
                    collect_ast_type_names(ann, out);
                }
            }
            collect_ast_type_names(body, out);
        }
        ast::Type::Constraint(cs, body, _) => {
            for c in cs {
                if let ast::Oblig::Class(cl) = c {
                    for a in &cl.args {
                        collect_ast_type_names(a, out);
                    }
                }
            }
            collect_ast_type_names(body, out);
        }
        ast::Type::Comp(row, inner, _) => {
            collect_ast_eff_names(row, out);
            collect_ast_type_names(inner, out);
        }
        ast::Type::Tuple(items, _) | ast::Type::List(items, _) | ast::Type::Infix(items, _, _) => {
            for item in items {
                collect_ast_type_names(item, out);
            }
        }
        ast::Type::Via(inner, _, _) | ast::Type::Proj(inner, _, _) => {
            collect_ast_type_names(inner, out);
        }
        ast::Type::Refine { binder, base, pred, .. } => {
            out.insert(binder.text.clone());
            collect_ast_type_names(base, out);
            collect_ast_type_names(pred, out);
        }
        _ => {}
    }
}

fn collect_ast_eff_names(row: &ast::EffectRow, out: &mut HashSet<String>) {
    for (_, args) in &row.labels {
        for a in args {
            out.insert(a.text.clone());
        }
    }
    for tail in &row.tails {
        out.insert(tail.text.clone());
    }
}

fn fresh_elided_region_name(used: &mut HashSet<String>, counter: &mut usize) -> String {
    loop {
        let cand = if *counter == 0 {
            "s".to_string()
        } else {
            format!("s{}", *counter)
        };
        *counter += 1;
        if used.insert(cand.clone()) {
            return cand;
        }
    }
}

fn is_borrow_head_con(ty: &ast::Type) -> Option<(bool, ast::Span)> {
    match ty {
        ast::Type::Con(path, sp) => match path.parts().as_slice() {
            [head] if *head == "Ref" => Some((false, *sp)),
            [head] if *head == "Mut" => Some((true, *sp)),
            _ => None,
        },
        _ => None,
    }
}

fn make_inferred_region_binder(name: String, span: ast::Span) -> ast::TypeBinder {
    ast::TypeBinder {
        slot: None,
        name: ast::Name::new(name, span),
        ann: Some(ast::Type::Con(
            ast::ConPath {
                segments: vec![ast::Name::new("Region", span)],
            },
            span,
        )),
        specificity: ast::Specificity::Inferred,
    }
}

/// Rewrite a signature spine (`Forall` / `Constraint` / `Fun` / `DepFun`),
/// introducing fresh `{s: Region}` binders for 1-arg `Ref T` / `Mut T` in
/// function input parameter positions and rejecting 1-arg `Ref T` / `Mut T`
/// in return positions.
fn rewrite_elided_spine(
    ty: &ast::Type,
    out_binders: &mut Vec<ast::TypeBinder>,
    used: &mut HashSet<String>,
    counter: &mut usize,
) -> Result<ast::Type> {
    match ty {
        ast::Type::Forall(bs, body, sp) => {
            let body2 = rewrite_elided_spine(body, out_binders, used, counter)?;
            Ok(ast::Type::Forall(bs.clone(), Box::new(body2), *sp))
        }
        ast::Type::Constraint(cs, body, sp) => {
            let body2 = rewrite_elided_spine(body, out_binders, used, counter)?;
            Ok(ast::Type::Constraint(cs.clone(), Box::new(body2), *sp))
        }
        ast::Type::Fun { arg, mult, res, span } => {
            let arg2 = rewrite_elided_type(arg, true, out_binders, used, counter)?;
            let res2 = rewrite_elided_res(res, out_binders, used, counter)?;
            Ok(ast::Type::Fun {
                arg: Box::new(arg2),
                mult: mult.clone(),
                res: Box::new(res2),
                span: *span,
            })
        }
        ast::Type::DepFun(b, arg, mult, res, sp) => {
            let arg2 = rewrite_elided_type(arg, true, out_binders, used, counter)?;
            let res2 = rewrite_elided_res(res, out_binders, used, counter)?;
            Ok(ast::Type::DepFun(
                b.clone(),
                Box::new(arg2),
                mult.clone(),
                Box::new(res2),
                *sp,
            ))
        }
        other => rewrite_elided_type(other, false, out_binders, used, counter),
    }
}

fn rewrite_elided_res(
    res: &ast::Type,
    out_binders: &mut Vec<ast::TypeBinder>,
    used: &mut HashSet<String>,
    counter: &mut usize,
) -> Result<ast::Type> {
    match res {
        ast::Type::Fun { .. } | ast::Type::DepFun(..) => {
            rewrite_elided_spine(res, out_binders, used, counter)
        }
        ast::Type::Comp(row, inner, sp) => {
            let inner2 = rewrite_elided_type(inner, false, out_binders, used, counter)?;
            Ok(ast::Type::Comp(row.clone(), Box::new(inner2), *sp))
        }
        other => rewrite_elided_type(other, false, out_binders, used, counter),
    }
}

fn rewrite_elided_type(
    ty: &ast::Type,
    allow_elision: bool,
    out_binders: &mut Vec<ast::TypeBinder>,
    used: &mut HashSet<String>,
    counter: &mut usize,
) -> Result<ast::Type> {
    match ty {
        ast::Type::Forall(bs, body, sp) => {
            let mut inner_elided = Vec::new();
            let body2 = rewrite_elided_spine(body, &mut inner_elided, used, counter)?;
            let mut bs2 = bs.clone();
            bs2.extend(inner_elided);
            Ok(ast::Type::Forall(bs2, Box::new(body2), *sp))
        }
        ast::Type::Constraint(cs, body, sp) => {
            let body2 = if allow_elision {
                rewrite_elided_spine(body, out_binders, used, counter)?
            } else {
                rewrite_elided_type(body, false, out_binders, used, counter)?
            };
            Ok(ast::Type::Constraint(cs.clone(), Box::new(body2), *sp))
        }
        ast::Type::App(head, arg, sp) => {
            // 2-arg `Ref r a` / `Mut r a`: keep `r` intact and rewrite `a`.
            if let ast::Type::App(h0, r_arg, hsp) = &**head {
                if is_borrow_head_con(h0).is_some() {
                    let arg2 = rewrite_elided_type(arg, allow_elision, out_binders, used, counter)?;
                    return Ok(ast::Type::App(
                        Box::new(ast::Type::App(h0.clone(), r_arg.clone(), *hsp)),
                        Box::new(arg2),
                        *sp,
                    ));
                }
            }
            // 1-arg `Ref a` / `Mut a`: elided region borrow!
            if let Some((_, hsp)) = is_borrow_head_con(head) {
                if !allow_elision {
                    return Err(Error::at(*sp, ELIDED_BORROW_RETURN_ERR));
                }
                let reg = fresh_elided_region_name(used, counter);
                out_binders.push(make_inferred_region_binder(reg.clone(), hsp));
                let arg2 = rewrite_elided_type(arg, true, out_binders, used, counter)?;
                let reg_var = ast::Type::Var(ast::Name::new(reg, hsp), hsp);
                return Ok(ast::Type::App(
                    Box::new(ast::Type::App(head.clone(), Box::new(reg_var), hsp)),
                    Box::new(arg2),
                    *sp,
                ));
            }
            let head2 = rewrite_elided_type(head, allow_elision, out_binders, used, counter)?;
            let arg2 = rewrite_elided_type(arg, allow_elision, out_binders, used, counter)?;
            Ok(ast::Type::App(Box::new(head2), Box::new(arg2), *sp))
        }
        ast::Type::Fun { span, .. } | ast::Type::DepFun(_, _, _, _, span) => {
            let mut inner_elided = Vec::new();
            let fun2 = rewrite_elided_spine(ty, &mut inner_elided, used, counter)?;
            if inner_elided.is_empty() {
                Ok(fun2)
            } else {
                Ok(ast::Type::Forall(inner_elided, Box::new(fun2), *span))
            }
        }
        ast::Type::Sigma(b, arg, res, sp) => {
            let arg2 = rewrite_elided_type(arg, allow_elision, out_binders, used, counter)?;
            let res2 = rewrite_elided_type(res, allow_elision, out_binders, used, counter)?;
            Ok(ast::Type::Sigma(b.clone(), Box::new(arg2), Box::new(res2), *sp))
        }
        ast::Type::Comp(row, inner, sp) => {
            let inner2 = rewrite_elided_type(inner, false, out_binders, used, counter)?;
            Ok(ast::Type::Comp(row.clone(), Box::new(inner2), *sp))
        }
        ast::Type::Tuple(items, sp) => {
            let mut items2 = Vec::with_capacity(items.len());
            for item in items {
                items2.push(rewrite_elided_type(item, allow_elision, out_binders, used, counter)?);
            }
            Ok(ast::Type::Tuple(items2, *sp))
        }
        ast::Type::Refine { binder, base, pred, span } => {
            let base2 = rewrite_elided_type(base, allow_elision, out_binders, used, counter)?;
            Ok(ast::Type::Refine {
                binder: binder.clone(),
                base: Box::new(base2),
                pred: pred.clone(),
                span: *span,
            })
        }
        ast::Type::IndexAnnotated(inner, ann, sp) => {
            let inner2 = rewrite_elided_type(inner, allow_elision, out_binders, used, counter)?;
            let ann2 = rewrite_elided_type(ann, allow_elision, out_binders, used, counter)?;
            Ok(ast::Type::IndexAnnotated(Box::new(inner2), Box::new(ann2), *sp))
        }
        ast::Type::Via(inner, v, sp) => {
            let inner2 = rewrite_elided_type(inner, allow_elision, out_binders, used, counter)?;
            Ok(ast::Type::Via(Box::new(inner2), v.clone(), *sp))
        }
        ast::Type::Proj(inner, n, sp) => {
            let inner2 = rewrite_elided_type(inner, allow_elision, out_binders, used, counter)?;
            Ok(ast::Type::Proj(Box::new(inner2), n.clone(), *sp))
        }
        other => Ok(other.clone()),
    }
}

fn append_binders_to_top_forall(ty: ast::Type, extra: Vec<ast::TypeBinder>) -> ast::Type {
    if extra.is_empty() {
        return ty;
    }
    match ty {
        ast::Type::Forall(mut bs, body, sp) => {
            bs.extend(extra);
            ast::Type::Forall(bs, body, sp)
        }
        other => other,
    }
}

impl Checker {
    /// Desugar 1-arg `Ref T` / `Mut T` in a signature's function input positions.
    ///
    /// If `ty` already carries an explicit top-level `forall`, synthesized
    /// `{s: Region}` binders are appended directly to that `Forall` and the
    /// returned extra binder list is empty. Otherwise `ty` is left without a
    /// synthetic `Forall` wrapper (preserving implicit effect-row & type-var
    /// handling in `conv_scheme_scoped` and `remember_source_scheme`) and the
    /// synthesized `{s: Region}` binders are returned alongside the rewritten AST.
    pub(crate) fn desugar_elided_borrows_sig(
        &self,
        ty: &ast::Type,
        inherited: &[String],
    ) -> Result<(ast::Type, Vec<ast::TypeBinder>)> {
        let mut used: HashSet<String> = inherited.iter().cloned().collect();
        collect_ast_type_names(ty, &mut used);
        let mut counter = 0usize;
        let mut elided = Vec::new();
        let rewritten = rewrite_elided_spine(ty, &mut elided, &mut used, &mut counter)?;
        if !elided.is_empty() && Self::has_explicit_top_forall(&rewritten) {
            Ok((append_binders_to_top_forall(rewritten, elided), Vec::new()))
        } else {
            Ok((rewritten, elided))
        }
    }

    pub(crate) fn desugar_elided_borrows_nested_forall(
        &self,
        binders: &[ast::TypeBinder],
        body: &ast::Type,
        vars: &[String],
    ) -> Result<(Vec<ast::TypeBinder>, ast::Type)> {
        let mut used: HashSet<String> = vars.iter().cloned().collect();
        for b in binders {
            used.insert(b.name.text.clone());
        }
        collect_ast_type_names(body, &mut used);
        let mut counter = 0usize;
        let mut elided = Vec::new();
        let body2 = rewrite_elided_spine(body, &mut elided, &mut used, &mut counter)?;
        let mut bs2 = binders.to_vec();
        bs2.extend(elided);
        Ok((bs2, body2))
    }

    pub(crate) fn current_loans_len(&self) -> usize {
        self.uses
            .get(&LOAN_SENTINEL)
            .and_then(|u| u.loans.as_ref())
            .map_or(0, |v| v.len())
    }

    pub(crate) fn push_loan_node(&mut self, node: LoanNode) {
        if self.ev_erased_depth > 0 || self.compile_time {
            return;
        }
        let entry = self.uses.entry(LOAN_SENTINEL).or_default();
        entry.loans.get_or_insert_with(Default::default).push(node);
    }

    pub(crate) fn drain_loans_from(&mut self, start: usize) -> Vec<LoanNode> {
        let Some(entry) = self.uses.get_mut(&LOAN_SENTINEL) else {
            return Vec::new();
        };
        let Some(loans) = entry.loans.as_mut() else {
            return Vec::new();
        };
        if start >= loans.len() {
            return Vec::new();
        }
        loans.drain(start..).collect()
    }

    pub(crate) fn last_loan_retained_regions(&self) -> Vec<String> {
        self.uses
            .get(&LOAN_SENTINEL)
            .and_then(|u| u.loans.as_ref())
            .and_then(|v| v.last())
            .and_then(|n| match n {
                LoanNode::Call { retained_regions, .. } if !retained_regions.is_empty() => {
                    Some(retained_regions.clone())
                }
                _ => None,
            })
            .unwrap_or_default()
    }

    /// A call cannot return an uninhabited type or a universally quantified
    /// result absent from the arguments, effects, and constraints.
    pub(crate) fn callee_scheme_diverges(&self, callee_ty_before_args: &Ty, arity_applied: usize) -> bool {
        if arity_applied == 0 {
            return false;
        }
        let mut cur = self.uni.zonk(callee_ty_before_args);
        let mut inputs = Vec::new();
        for _ in 0..arity_applied {
            match cur {
                Ty::Fun(dom, _, eff, cod) | Ty::Pi { dom, eff, cod, .. } => {
                    inputs.push((dom, eff));
                    cur = self.uni.zonk(&cod);
                }
                _ => return false,
            }
        }
        match &cur {
            Ty::Meta(mid) => {
                // A handler can supply the result of forall a. Unit -> [Ask a] a.
                // Check the type variables in the effect rows as well as the
                // domains. Both have already been zonked with the callee.
                let result = EitherMeta::Type(*mid);
                let mut metas = Vec::new();
                for (dom, eff) in inputs {
                    dom.free_metas(&mut metas);
                    eff.free_metas(&mut metas);
                }
                !metas.contains(&result)
                    && !self.wants.iter().any(|w| {
                        w.class.args.iter().any(|a| self.uni.free_metas(a).contains(&result))
                    })
            }
            Ty::Adt(name, _) => self
                .lookup_known_type(name)
                .ok()
                .is_some_and(|info| !info.opaque && info.data_family && info.ctors.is_empty()),
            _ => false,
        }
    }

    pub(crate) fn ty_may_retain_borrow_closure(&self, ty: &Ty) -> bool {
        self.ty_may_retain_borrow_closure_with(ty, true)
    }

    /// Region-retention test for a call whose callee type freshly instantiated
    /// a higher-rank region parameter. Rigid outer type parameters cannot be
    /// instantiated with a type naming that fresh region, so they do not force
    /// the borrow to stay live past the call.
    pub(crate) fn ty_may_retain_borrow_closure_with(
        &self,
        ty: &Ty,
        rigid_param_hides: bool,
    ) -> bool {
        let z = self.uni.zonk(ty);
        matches!(
            z,
            Ty::Fun(..)
                | Ty::Pi { .. }
                | Ty::Thunk { .. }
                | Ty::Lazy { .. }
                | Ty::Forall(..)
                | Ty::Qual(..)
        ) || self.value_may_hide_scope_with(&z, &mut Vec::new(), 32, rigid_param_hides)
    }

    /// Extract `(root_local, root_scheme_ty, field_names, field_ast_names)` when `term`
    /// is an unqualified local variable `x` or projection chain `x.f1.f2`.
    pub(crate) fn inspect_local_place(
        &self,
        env: &Env,
        term: &ast::Term,
    ) -> Option<(LocalId, Ty, Vec<String>, Vec<ast::Name>)> {
        let mut fields = Vec::new();
        let mut cur = term;
        while let ast::Term::Proj(base, field, _) = cur {
            fields.push(field.clone());
            cur = base;
        }
        fields.reverse();
        let ast::Term::Var(p) = cur else {
            return None;
        };
        if !p.quals.is_empty() {
            return None;
        }
        let (local, scheme) = env.lookup_name(&p.name)?;
        if !scheme.params.is_empty()
            || !scheme.region_params.is_empty()
            || !scheme.row_params.is_empty()
            || !scheme.ctx.is_empty()
        {
            return None;
        }
        let path: Vec<String> = fields.iter().map(|f| f.text.clone()).collect();
        Some((local, self.uni.zonk(&scheme.ty), path, fields))
    }

    /// Validate region-escape and lambda/task/parallel capture discipline when
    /// auto-borrowing an owned local `local` as `Ref region inner` or `Mut region inner`.
    fn validate_owned_auto_borrow(
        &mut self,
        env: &Env,
        local: LocalId,
        local_ty: &Ty,
        is_mut: bool,
        region: &str,
        span: ast::Span,
    ) -> Result<()> {
        let resolved = self.uni.resolve_region(region);
        if let Some(caller) = self
            .caller_regions
            .iter()
            .find(|r| self.uni.resolve_region(r.as_str()) == resolved)
        {
            let shown = self.source_region_name(caller).unwrap_or_else(|| caller.clone());
            let name = self
                .obligations
                .get(&local)
                .map(|o| o.name.as_str())
                .unwrap_or("<local>");
            return Err(Error::at(
                span,
                format!(
                    "region escape: cannot auto-borrow local `{name}` at signature region `{shown}` because `{name}` does not outlive the function body"
                ),
            ));
        }

        let Some(ob) = self.obligations.get(&local) else {
            return Ok(());
        };
        let ob_name = ob.name.clone();
        let ob_lam = ob.lam;
        if is_mut
            && !matches!(
                self.effective_mult(local)
                    .unwrap_or_else(|| self.type_mult(local_ty)),
                Mult::One | Mult::Aff
            )
        {
            return Err(Error::at(
                span,
                format!(
                    "cannot auto-borrow shared (`%many`) binding `{ob_name}` as `Mut` — only uniquely-owned (`%1` or `%aff`) resources or `Mut` locations (`withLocal` / `mutBorrow`) can be borrowed mutably"
                ),
            ));
        }
        if self.lam_depth > ob_lam {
            let crosses_task_or_par = self
                .oneshot_frames
                .iter()
                .any(|f| (f.task || f.parallel) && f.lam > ob_lam && f.lam <= self.lam_depth);
            if crosses_task_or_par {
                if is_mut {
                    return Err(Error::at(
                        span,
                        format!(
                            "cannot borrow `{ob_name}` as `Mut` across a concurrent task or parallel boundary"
                        ),
                    ));
                }
                let crossed_tasks: Vec<(String, Vec<String>)> = self
                    .oneshot_frames
                    .iter()
                    .filter(|f| f.task && f.lam > ob_lam && f.lam <= self.lam_depth)
                    .map(|f| (f.scope.clone(), f.outer.clone()))
                    .collect();
                if !crossed_tasks.is_empty() {
                    let scopes: Vec<String> =
                        self.scope_frames.iter().map(|f| f.region.clone()).collect();
                    for (scope, outer) in crossed_tasks {
                        self.task_captures.push(TaskCapture {
                            binder: local,
                            name: ob_name.clone(),
                            ty: local_ty.clone(),
                            span,
                            dicts: env.dicts.clone(),
                            scope,
                            scopes: scopes.clone(),
                            active: self.active_regions.clone(),
                            outer,
                            transfer_allowed: false,
                        });
                    }
                }
                if self
                    .oneshot_frames
                    .iter()
                    .any(|f| f.parallel && f.lam > ob_lam && f.lam <= self.lam_depth)
                {
                    let oneshot = (ob_lam + 1..=self.lam_depth)
                        .all(|d| self.oneshot_frames.iter().any(|f| f.lam == d));
                    self.par_captures.push(ParCapture {
                        binder: local,
                        name: ob_name.clone(),
                        ty: local_ty.clone(),
                        span,
                        dicts: env.dicts.clone(),
                        many_shot: !oneshot,
                        op: "parallel callback",
                    });
                }
            }
            let oneshot = (ob_lam + 1..=self.lam_depth)
                .all(|d| self.oneshot_frames.iter().any(|f| f.lam == d));
            if !oneshot && matches!(self.effective_mult(local), Some(Mult::One | Mult::Aff)) {
                return Err(Error::at(
                    span,
                    format!(
                        "cannot capture linear or affine resource `{ob_name}` by borrow inside an escaping or multi-shot closure"
                    ),
                ));
            }
        }
        Ok(())
    }

    /// Attempt non-consuming auto-borrow (`T -> Ref r T` / `T -> Mut r T`),
    /// `Mut r T -> Ref r T` reborrowing (without requiring `Copy T`), or
    /// `#[repr(value)]` interior place sub-borrowing (`x.f -> Ref/Mut`).
    #[crate::grows_stack]
    pub(crate) fn try_auto_borrow_place(
        &mut self,
        env: &mut Env,
        term: &ast::Term,
        expected: &Ty,
        escapes_call: bool,
    ) -> Result<Option<(ECore, Option<LocalId>, CallArgAccess)>> {
        let want = self.uni.zonk(expected);
        let (is_mut, exp_region, exp_inner) = match &want {
            Ty::Ref(r, inner) => (false, r.to_string(), self.uni.zonk(inner)),
            Ty::Mut(r, inner) => (true, r.to_string(), self.uni.zonk(inner)),
            _ => return Ok(None),
        };
        // A written shared borrow of a place needs the same call lifetime and
        // overlap checks as an implicit loan. Never unwrap a shadowing function
        // or mutBorrow, which constructs a mutable cell.
        let (term, explicit) = match term {
            ast::Term::App(head, args, _) if !is_mut && args.len() == 1
                && matches!(&**head, ast::Term::Var(p) if p.quals.is_empty()
                    && p.name.source_spelling() == "borrow"
                    && self.is_builtin_form(env, &p.name)) => (&args[0], true),
            _ => (term, false),
        };
        let Some((local, root_ty, path, field_names)) = self.inspect_local_place(env, term) else {
            return Ok(None);
        };
        // Passing an existing Ref can be an identity operation. Explicitly
        // borrowing the Ref itself still needs the ordinary carrier check.
        if explicit && field_names.is_empty() && matches!(root_ty, Ty::Ref(..)) {
            return Ok(None);
        }
        let span = term.span();
        let access_kind = if is_mut {
            CallArgAccessKind::ExclusiveBorrow
        } else {
            CallArgAccessKind::SharedBorrow
        };

        // Case 1: Root local is already `Mut(src_r, src_inner)`.
        if let Ty::Mut(src_r, src_inner) = &root_ty {
            let src_inner = self.uni.zonk(src_inner);
            if !field_names.is_empty() || (!is_mut && self.is_unboxed_value_ty(&src_inner)) {
                if let Some((core, inferred_ty)) =
                    self.infer_place_subborrow(env, term, is_mut, span)?
                {
                    self.uni.unify(&inferred_ty, expected).map_err(|m| Error::at(span, m))?;
                    self.push_loan_node(LoanNode::Borrow {
                        local,
                        path: path.clone(),
                        is_mut,
                        region: exp_region,
                        escapes: escapes_call,
                        span,
                    });
                    return Ok(Some((
                        core,
                        None,
                        CallArgAccess { local, path, kind: access_kind, span },
                    )));
                }
            }
            if !is_mut && field_names.is_empty() && !self.is_unboxed_value_ty(&src_inner) {
                // Reborrow uniform-word `m: Mut src_r T` -> `Ref exp_r T` without requiring `Copy T`.
                let trial = self.uni.snapshot();
                if self.uni.unify(&src_inner, &exp_inner).is_ok()
                    && self
                        .uni
                        .unify(
                            &Ty::Ref(src_r.clone(), Box::new(exp_inner.clone())),
                            &Ty::Ref(exp_region.as_str().into(), Box::new(exp_inner.clone())),
                        )
                        .is_ok()
                {
                    self.uni.commit(trial);
                    self.note_use(local, span, &[], &env.dicts)?;
                    self.push_loan_node(LoanNode::Borrow {
                        local,
                        path: Vec::new(),
                        is_mut: false,
                        region: exp_region,
                        escapes: escapes_call,
                        span,
                    });
                    let deref = Self::read_mutable_cell(ECore::Var(local), &exp_inner);
                    return Ok(Some((
                        deref,
                        None,
                        CallArgAccess {
                            local,
                            path: Vec::new(),
                            kind: CallArgAccessKind::SharedBorrow,
                            span,
                        },
                    )));
                }
                self.uni.rollback_to(trial);
                return Ok(None);
            }
            if is_mut && field_names.is_empty() {
                let trial = self.uni.snapshot();
                if self.uni.unify(&root_ty, &want).is_ok() {
                    self.uni.commit(trial);
                    self.note_use(local, span, &[], &env.dicts)?;
                    self.push_loan_node(LoanNode::Borrow {
                        local,
                        path: Vec::new(),
                        is_mut: true,
                        region: exp_region,
                        escapes: escapes_call,
                        span,
                    });
                    return Ok(Some((
                        ECore::Var(local),
                        None,
                        CallArgAccess {
                            local,
                            path: Vec::new(),
                            kind: CallArgAccessKind::ExclusiveBorrow,
                            span,
                        },
                    )));
                }
                self.uni.rollback_to(trial);
            }
            return Ok(None);
        }

        // Case 2: Root local is already `Ref(src_r, src_inner)`.
        if let Ty::Ref(_, src_inner) = &root_ty {
            if is_mut {
                return Ok(None);
            }
            let src_inner = self.uni.zonk(src_inner);
            if !field_names.is_empty() && self.is_unboxed_value_ty(&src_inner) {
                if let Some((core, inferred_ty)) =
                    self.infer_place_subborrow(env, term, false, span)?
                {
                    self.uni.unify(&inferred_ty, expected).map_err(|m| Error::at(span, m))?;
                    self.push_loan_node(LoanNode::Borrow {
                        local,
                        path: path.clone(),
                        is_mut: false,
                        region: exp_region,
                        escapes: escapes_call,
                        span,
                    });
                    return Ok(Some((
                        core,
                        None,
                        CallArgAccess {
                            local,
                            path,
                            kind: CallArgAccessKind::SharedBorrow,
                            span,
                        },
                    )));
                }
            }
            if field_names.is_empty() {
                let trial = self.uni.snapshot();
                if self.uni.unify(&root_ty, &want).is_ok() {
                    self.uni.commit(trial);
                    self.note_use(local, span, &[], &env.dicts)?;
                    self.push_loan_node(LoanNode::Borrow {
                        local,
                        path: Vec::new(),
                        is_mut: false,
                        region: exp_region,
                        escapes: escapes_call,
                        span,
                    });
                    return Ok(Some((
                        ECore::Var(local),
                        None,
                        CallArgAccess {
                            local,
                            path: Vec::new(),
                            kind: CallArgAccessKind::SharedBorrow,
                            span,
                        },
                    )));
                }
                self.uni.rollback_to(trial);
            }
            return Ok(None);
        }

        // Case 3: Owned local `x: T` (or `x.f1.f2`) auto-borrowed as `Ref` or `Mut`!
        if field_names.is_empty() {
            let trial = self.uni.snapshot();
            if self.uni.unify(&root_ty, &exp_inner).is_err() {
                self.uni.rollback_to(trial);
                return Ok(None);
            }
            self.uni.commit(trial);
            self.validate_owned_auto_borrow(env, local, &root_ty, is_mut, &exp_region, span)?;
            self.check_misaligned_place(env, term, is_mut)?;
            let target_ty = self.uni.zonk(&exp_inner);
            self.push_loan_node(LoanNode::Borrow {
                local,
                path: Vec::new(),
                is_mut,
                region: exp_region,
                escapes: escapes_call,
                span,
            });
            let (core, keep_alive) = if let Some(lid) = self
                .intern_pod_layout(&target_ty)
                .filter(|_| self.is_unboxed_value_ty(&target_ty))
            {
                (
                    app_spine(
                        ECore::Prim(PrimOp::Value(crate::core::ValOp::ValBorrowPtr {
                            layout: lid,
                            is_mut,
                        })),
                        vec![ECore::Var(local)],
                    ),
                    None,
                )
            } else if !is_mut {
                (ECore::Var(local), None)
            } else if !escapes_call {
                (
                    app_spine(
                        ECore::Prim(PrimOp::Value(crate::core::ValOp::StackBorrowMut)),
                        vec![ECore::Var(local)],
                    ),
                    Some(local),
                )
            } else {
                (
                    app_spine(
                        ECore::Prim(PrimOp::Value(crate::core::ValOp::RawCellBorrowMut)),
                        vec![ECore::Var(local)],
                    ),
                    None,
                )
            };
            return Ok(Some((
                core,
                keep_alive,
                CallArgAccess { local, path: Vec::new(), kind: access_kind, span },
            )));
        }

        // Sub-place projection `x.f1.f2` on an owned `#[repr(value)]` struct `x`.
        if self.is_unboxed_value_ty(&root_ty) {
            let Some(root_lid) = self.intern_pod_layout(&root_ty) else {
                return Ok(None);
            };
            let mut cur_ty = root_ty.clone();
            let mut offset: u64 = 0;
            let mut base_align: u64 = u64::MAX;
            for f in &field_names {
                let Ty::Adt(ref rec_name, _) = cur_ty else {
                    return Ok(None);
                };
                let Ok(info) = self.lookup_known_type(rec_name) else {
                    return Ok(None);
                };
                let Some(&lid) = self.value_records.get(&(info.module.clone(), info.name.clone()))
                else {
                    return Ok(None);
                };
                let Some(fields) = info.fields.as_ref() else {
                    return Ok(None);
                };
                let Some(idx) = fields.iter().position(|n| n == &f.text) else {
                    return Ok(None);
                };
                let runtime_idx = info.field_erased[..idx].iter().filter(|e| !**e).count();
                let vlayout = self.value_layouts[lid as usize].clone();
                base_align = base_align.min(vlayout.align.max(1));
                let crate::core::ValueLayoutKind::Struct { fields: vfields } = &vlayout.kind else {
                    return Ok(None);
                };
                let vf = &vfields[runtime_idx];
                offset += vf.offset;
                let nat_align = vf.layout.align.max(1);
                if nat_align > 1 && (offset % nat_align != 0 || base_align < nat_align) {
                    return Err(Error::at(
                        f.span,
                        format!(
                            "cannot borrow misaligned packed field `{}` (offset {}, natural alignment {})",
                            f.text, offset, nat_align
                        ),
                    ));
                }
                let Some(v) = self.qualified.get(&(info.module.clone(), info.name.clone())) else {
                    return Ok(None);
                };
                cur_ty = match &v.kind {
                    ValueKind::Ctor { field_tys, .. } => self.uni.zonk(&field_tys[idx]),
                    _ => return Ok(None),
                };
            }
            if is_mut && !self.is_unboxed_value_ty(&cur_ty) {
                return Ok(None);
            }
            let trial = self.uni.snapshot();
            if self.uni.unify(&cur_ty, &exp_inner).is_err() {
                self.uni.rollback_to(trial);
                return Ok(None);
            }
            self.uni.commit(trial);
            self.validate_owned_auto_borrow(env, local, &root_ty, is_mut, &exp_region, span)?;
            self.push_loan_node(LoanNode::Borrow {
                local,
                path: path.clone(),
                is_mut,
                region: exp_region,
                escapes: escapes_call,
                span,
            });
            let base_ptr = app_spine(
                ECore::Prim(PrimOp::Value(crate::core::ValOp::ValBorrowPtr {
                    layout: root_lid,
                    is_mut,
                })),
                vec![ECore::Var(local)],
            );
            let core = if self.is_unboxed_value_ty(&cur_ty) {
                if offset == 0 {
                    base_ptr
                } else {
                    app_spine(
                        ECore::Prim(PrimOp::Value(crate::core::ValOp::PlaceGep { offset })),
                        vec![base_ptr],
                    )
                }
            } else {
                let flid = self.intern_pod_layout(&cur_ty).ok_or_else(|| {
                    Error::at(span, crate::diagnostic!("cannot borrow non-POD field {}", cur_ty))
                })?;
                app_spine(
                    ECore::Prim(PrimOp::Value(crate::core::ValOp::PlaceLoad {
                        layout: flid,
                        offset,
                    })),
                    vec![base_ptr],
                )
            };
            return Ok(Some((
                core,
                None,
                CallArgAccess { local, path, kind: access_kind, span },
            )));
        }

        Ok(None)
    }

    fn resolved_regions_in_ty(&self, ty: &Ty, out: &mut HashSet<String>) {
        let z = self.uni.zonk(ty);
        let mut raw = Vec::new();
        all_regions(&z, &mut raw);
        for r in raw {
            out.insert(self.uni.resolve_region(&r).to_string());
        }
    }

    fn local_is_linear_or_affine(&self, l: LocalId) -> bool {
        let Some(ob) = self.obligations.get(&l) else {
            return false;
        };
        if ob.mult == Some(Mult::Zero) {
            return false;
        }
        let t = self.uni.zonk(&ob.ty);
        if crate::types::mentions_task(&t) {
            return true;
        }
        let intrinsic = self.type_mult(&t);
        let m = match ob.mult {
            Some(explicit) if explicit != Mult::Flex => explicit.join_runtime(intrinsic),
            _ => default_mult(&t).join_runtime(intrinsic),
        };
        matches!(m, Mult::One | Mult::Aff)
    }

    fn local_display_name(&self, l: LocalId) -> String {
        self.obligations
            .get(&l)
            .map(|o| o.name.clone())
            .unwrap_or_else(|| format!("local#{}", l.0))
    }

    /// Run path-sensitive loan & liveness verification over the current definition's
    /// recorded `LoanNode` sequence (Proposal §4.3).
    pub(crate) fn check_loans(&self) -> Result<()> {
        let Some(root_nodes) = self
            .uses
            .get(&LOAN_SENTINEL)
            .and_then(|u| u.loans.as_ref())
        else {
            return Ok(());
        };
        if root_nodes.is_empty() {
            return Ok(());
        }
        fn nodes_have_borrow(nodes: &[LoanNode]) -> bool {
            nodes.iter().any(|n| match n {
                LoanNode::Borrow { .. } => true,
                LoanNode::Call { head_events, arg_events, .. } => {
                    nodes_have_borrow(head_events)
                        || arg_events.iter().any(|a| nodes_have_borrow(a))
                }
                LoanNode::Branch { arms } => arms.iter().any(|a| nodes_have_borrow(a)),
                _ => false,
            })
        }
        if !nodes_have_borrow(root_nodes)
            && !self
                .obligations
                .keys()
                .any(|&l| self.local_is_linear_or_affine(l))
        {
            return Ok(());
        }

        let mut local_regions: HashMap<LocalId, HashSet<String>> = HashMap::new();
        for (&l, ob) in &self.obligations {
            let mut regs = HashSet::new();
            self.resolved_regions_in_ty(&ob.ty, &mut regs);
            if !regs.is_empty() {
                local_regions.insert(l, regs);
            }
        }
        fn collect_bound_retained(
            checker: &Checker,
            nodes: &[LoanNode],
            map: &mut HashMap<LocalId, HashSet<String>>,
        ) {
            for n in nodes {
                match n {
                    LoanNode::BindRetained { local, regions } => {
                        let entry = map.entry(*local).or_default();
                        for r in regions {
                            entry.insert(checker.uni.resolve_region(r).to_string());
                        }
                    }
                    LoanNode::Call { head_events, arg_events, .. } => {
                        collect_bound_retained(checker, head_events, map);
                        for a in arg_events {
                            collect_bound_retained(checker, a, map);
                        }
                    }
                    LoanNode::Branch { arms } => {
                        for arm in arms {
                            collect_bound_retained(checker, arm, map);
                        }
                    }
                    _ => {}
                }
            }
        }
        collect_bound_retained(self, root_nodes, &mut local_regions);

        let mut exit_regions: HashSet<String> = HashSet::new();
        for r in &self.caller_regions {
            exit_regions.insert(self.uni.resolve_region(r).to_string());
        }

        let mut states: HashMap<LocalId, LocalLiveState> = HashMap::new();
        let mut active_loans: Vec<ActiveLoan> = Vec::new();
        let empty_pinned = HashSet::new();
        let mut cont_stack: Vec<&[LoanNode]> = Vec::new();
        let _ = self.walk_loan_seq(
            root_nodes,
            &mut cont_stack,
            &exit_regions,
            &empty_pinned,
            &local_regions,
            &mut states,
            &mut active_loans,
        )?;
        Ok(())
    }

    /// Compute whether `loan` is still kept alive by any consumer `y != loan.local`
    /// in `nodes` (or by `exit_regions` when `loan.local` is not itself a caller-region parameter).
    fn active_loan_live_in_seq(
        &self,
        loan: &ActiveLoan,
        nodes: &[LoanNode],
        exit_regions: &HashSet<String>,
        local_regions: &HashMap<LocalId, HashSet<String>>,
    ) -> bool {
        let root_has_region = local_regions
            .get(&loan.local)
            .is_some_and(|rs| rs.contains(&loan.region));
        if !root_has_region && exit_regions.contains(&loan.region) {
            return true;
        }
        fn used_by_other(
            root: LocalId,
            reg: &str,
            nodes: &[LoanNode],
            local_regions: &HashMap<LocalId, HashSet<String>>,
        ) -> bool {
            for n in nodes {
                match n {
                    LoanNode::Use { local, .. } | LoanNode::Borrow { local, .. } => {
                        if *local != root
                            && local_regions.get(local).is_some_and(|rs| rs.contains(reg))
                        {
                            return true;
                        }
                    }
                    LoanNode::Call { head_events, arg_events, .. } => {
                        if used_by_other(root, reg, head_events, local_regions)
                            || arg_events
                                .iter()
                                .any(|a| used_by_other(root, reg, a, local_regions))
                        {
                            return true;
                        }
                    }
                    LoanNode::Branch { arms } => {
                        if arms
                            .iter()
                            .any(|arm| used_by_other(root, reg, arm, local_regions))
                        {
                            return true;
                        }
                    }
                    LoanNode::BindRetained { .. } => {}
                }
            }
            false
        }
        used_by_other(loan.local, &loan.region, nodes, local_regions)
    }

    fn check_not_consumed(
        &self,
        states: &HashMap<LocalId, LocalLiveState>,
        local: LocalId,
        path: &[String],
        action: &str,
        span: ast::Span,
    ) -> Result<()> {
        let Some(st) = states.get(&local) else {
            return Ok(());
        };
        let name = self.local_display_name(local);
        let place = format_place(&name, path);
        match st {
            LocalLiveState::Live => Ok(()),
            LocalLiveState::Consumed(_) => Err(Error::at(
                span,
                format!("use of consumed value `{place}`: cannot {action} `{place}` after it was consumed"),
            )),
            LocalLiveState::PossiblyConsumed(_) => Err(Error::at(
                span,
                format!(
                    "use of potentially consumed value `{place}`: `{place}` may have been consumed in an earlier branch and cannot be {action} here"
                ),
            )),
            LocalLiveState::PartialFields(consumed_paths) => {
                if consumed_paths.iter().any(|(cp, _)| paths_overlap(cp, path)) {
                    Err(Error::at(
                        span,
                        format!(
                            "use of consumed value `{place}`: cannot {action} `{place}` after an overlapping field was consumed"
                        ),
                    ))
                } else {
                    Ok(())
                }
            }
        }
    }

    fn check_no_conflicting_active_loan(
        &self,
        active_loans: &[ActiveLoan],
        local: LocalId,
        path: &[String],
        access: &CallArgAccessKind,
        span: ast::Span,
    ) -> Result<()> {
        for loan in active_loans {
            if loan.local != local || !paths_overlap(&loan.path, path) {
                continue;
            }
            let conflicts = match access {
                CallArgAccessKind::Consume => true,
                CallArgAccessKind::ExclusiveBorrow => true,
                CallArgAccessKind::SharedBorrow => loan.is_mut,
            };
            if conflicts {
                let name = self.local_display_name(local);
                let place = format_place(&name, path);
                let msg = match access {
                    CallArgAccessKind::Consume => format!(
                        "cannot consume `{place}` while it is still borrowed (active {} borrow in region `{}`)",
                        if loan.is_mut { "`Mut`" } else { "`Ref`" },
                        loan.region
                    ),
                    CallArgAccessKind::ExclusiveBorrow => format!(
                        "conflicting borrow of `{place}`: cannot borrow `{place}` as `Mut` while an active {} borrow is still live",
                        if loan.is_mut { "`Mut`" } else { "`Ref`" }
                    ),
                    CallArgAccessKind::SharedBorrow => format!(
                        "conflicting borrow of `{place}`: cannot borrow `{place}` as `Ref` while an active `Mut` borrow is still live"
                    ),
                };
                return Err(Error::at(span, msg));
            }
        }
        Ok(())
    }

    #[crate::grows_stack]
    fn walk_loan_seq<'a>(
        &self,
        nodes: &'a [LoanNode],
        cont_stack: &mut Vec<&'a [LoanNode]>,
        exit_regions: &HashSet<String>,
        pinned_regions: &HashSet<String>,
        local_regions: &HashMap<LocalId, HashSet<String>>,
        states: &mut HashMap<LocalId, LocalLiveState>,
        active_loans: &mut Vec<ActiveLoan>,
    ) -> Result<bool> {
        let mut diverges = false;
        for (idx, node) in nodes.iter().enumerate() {
            if !active_loans.is_empty() {
                active_loans.retain(|loan| {
                    pinned_regions.contains(&loan.region)
                        || self.active_loan_live_in_seq(loan, &nodes[idx..], exit_regions, local_regions)
                        || cont_stack.iter().any(|seg| {
                            self.active_loan_live_in_seq(loan, seg, exit_regions, local_regions)
                        })
                });
            }

            match node {
                LoanNode::Use { local, path, span } => {
                    if self.local_is_linear_or_affine(*local) {
                        self.check_not_consumed(states, *local, path, "use", *span)?;
                        self.check_no_conflicting_active_loan(
                            active_loans,
                            *local,
                            path,
                            &CallArgAccessKind::Consume,
                            *span,
                        )?;
                        if path.is_empty() {
                            states.insert(*local, LocalLiveState::Consumed(*span));
                        } else {
                            match states.get_mut(local) {
                                Some(LocalLiveState::PartialFields(existing)) => {
                                    existing.push((path.clone(), *span));
                                }
                                _ => {
                                    states.insert(
                                        *local,
                                        LocalLiveState::PartialFields(vec![(path.clone(), *span)]),
                                    );
                                }
                            }
                        }
                    } else {
                        self.check_no_conflicting_active_loan(
                            active_loans,
                            *local,
                            path,
                            &CallArgAccessKind::SharedBorrow,
                            *span,
                        )?;
                    }
                }
                LoanNode::Borrow { local, path, is_mut, region, escapes, span } => {
                    let resolved_reg = self.uni.resolve_region(region).to_string();
                    let root_has_reg = local_regions
                        .get(local)
                        .is_some_and(|rs| rs.contains(&resolved_reg));
                    if !root_has_reg && exit_regions.contains(&resolved_reg) {
                        let name = self.local_display_name(*local);
                        return Err(Error::at(
                            *span,
                            format!(
                                "region escape: cannot auto-borrow local `{name}` at signature region `{resolved_reg}` because `{name}` does not outlive the function body"
                            ),
                        ));
                    }
                    let kind = if *is_mut {
                        CallArgAccessKind::ExclusiveBorrow
                    } else {
                        CallArgAccessKind::SharedBorrow
                    };
                    self.check_not_consumed(states, *local, path, "borrow", *span)?;
                    self.check_no_conflicting_active_loan(active_loans, *local, path, &kind, *span)?;
                    if *escapes {
                        active_loans.push(ActiveLoan {
                            local: *local,
                            path: path.clone(),
                            is_mut: *is_mut,
                            region: resolved_reg,
                            _span: *span,
                        });
                    }
                }
                LoanNode::Call {
                    head_events,
                    arg_events,
                    direct_accesses,
                    retained_regions,
                    diverges: call_diverges,
                    span: _,
                } => {
                    let mut call_pinned = pinned_regions.clone();
                    for r in retained_regions {
                        call_pinned.insert(self.uni.resolve_region(r).to_string());
                    }
                    let saved_cont = cont_stack.len();
                    let rest_slice = &nodes[idx + 1..];
                    if !rest_slice.is_empty() {
                        cont_stack.push(rest_slice);
                    }
                    for a in arg_events.iter().rev() {
                        if !a.is_empty() {
                            cont_stack.push(a.as_slice());
                        }
                    }
                    let head_res = self.walk_loan_seq(
                        head_events,
                        cont_stack,
                        exit_regions,
                        &call_pinned,
                        local_regions,
                        states,
                        active_loans,
                    );
                    cont_stack.truncate(saved_cont);
                    if head_res? {
                        diverges = true;
                    }
                    for (ai, arg_seq) in arg_events.iter().enumerate() {
                        if !rest_slice.is_empty() {
                            cont_stack.push(rest_slice);
                        }
                        for later_arg in arg_events[ai + 1..].iter().rev() {
                            if !later_arg.is_empty() {
                                cont_stack.push(later_arg.as_slice());
                            }
                        }
                        let arg_res = self.walk_loan_seq(
                            arg_seq,
                            cont_stack,
                            exit_regions,
                            &call_pinned,
                            local_regions,
                            states,
                            active_loans,
                        );
                        cont_stack.truncate(saved_cont);
                        if arg_res? {
                            diverges = true;
                        }
                    }

                    for i in 0..direct_accesses.len() {
                        for j in (i + 1)..direct_accesses.len() {
                            let a = &direct_accesses[i];
                            let b = &direct_accesses[j];
                            if a.local != b.local || !paths_overlap(&a.path, &b.path) {
                                continue;
                            }
                            let conflict = match (&a.kind, &b.kind) {
                                (CallArgAccessKind::SharedBorrow, CallArgAccessKind::SharedBorrow) => {
                                    false
                                }
                                (CallArgAccessKind::Consume, CallArgAccessKind::Consume) => false,
                                (CallArgAccessKind::Consume, CallArgAccessKind::SharedBorrow)
                                | (CallArgAccessKind::SharedBorrow, CallArgAccessKind::Consume) => {
                                    self.local_is_linear_or_affine(a.local)
                                }
                                _ => true,
                            };
                            if conflict {
                                let name = self.local_display_name(a.local);
                                let place = format_place(&name, &b.path);
                                let msg = match (&a.kind, &b.kind) {
                                    (
                                        CallArgAccessKind::ExclusiveBorrow,
                                        CallArgAccessKind::ExclusiveBorrow,
                                    ) => format!(
                                        "conflicting borrow of `{place}`: cannot borrow `{place}` as `Mut` more than once in the same call"
                                    ),
                                    (CallArgAccessKind::Consume, _)
                                    | (_, CallArgAccessKind::Consume) => format!(
                                        "conflicting use of `{place}`: cannot pass `{place}` by value and borrow it in the same call"
                                    ),
                                    _ => format!(
                                        "conflicting borrow of `{place}`: cannot borrow `{place}` as both `Mut` and `Ref` in the same call"
                                    ),
                                };
                                return Err(Error::at(b.span, msg));
                            }
                        }
                    }

                    if *call_diverges {
                        diverges = true;
                    }
                }
                LoanNode::BindRetained { .. } => {}
                LoanNode::Branch { arms } => {
                    let saved_cont = cont_stack.len();
                    let rest_slice = &nodes[idx + 1..];
                    if !rest_slice.is_empty() {
                        cont_stack.push(rest_slice);
                    }
                    let mut continuing_states: Vec<HashMap<LocalId, LocalLiveState>> = Vec::new();
                    let mut continuing_loans: Vec<Vec<ActiveLoan>> = Vec::new();
                    let branch_res: Result<()> = (|| {
                        for arm in arms {
                            let mut arm_states = states.clone();
                            let mut arm_loans = active_loans.clone();
                            let arm_diverges = self.walk_loan_seq(
                                arm,
                                cont_stack,
                                exit_regions,
                                pinned_regions,
                                local_regions,
                                &mut arm_states,
                                &mut arm_loans,
                            )?;
                            if !arm_diverges {
                                continuing_states.push(arm_states);
                                continuing_loans.push(arm_loans);
                            }
                        }
                        Ok(())
                    })();
                    cont_stack.truncate(saved_cont);
                    branch_res?;
                    if continuing_states.is_empty() {
                        diverges = true;
                    } else {
                        let mut all_locals: HashSet<LocalId> = states.keys().copied().collect();
                        for st_map in &continuing_states {
                            all_locals.extend(st_map.keys().copied());
                        }
                        let mut joined_states: HashMap<LocalId, LocalLiveState> = HashMap::new();
                        for l in all_locals {
                            let mut any_live = false;
                            let mut consumed_span: Option<ast::Span> = None;
                            let mut all_consumed = true;
                            let mut partial: Vec<(Vec<String>, ast::Span)> = Vec::new();
                            for st_map in &continuing_states {
                                match st_map.get(&l).unwrap_or(&LocalLiveState::Live) {
                                    LocalLiveState::Live => {
                                        any_live = true;
                                        all_consumed = false;
                                    }
                                    LocalLiveState::Consumed(sp) => {
                                        consumed_span.get_or_insert(*sp);
                                    }
                                    LocalLiveState::PossiblyConsumed(sp) => {
                                        any_live = true;
                                        all_consumed = false;
                                        consumed_span.get_or_insert(*sp);
                                    }
                                    LocalLiveState::PartialFields(ps) => {
                                        all_consumed = false;
                                        for p in ps {
                                            if !partial.iter().any(|(ep, _)| ep == &p.0) {
                                                partial.push(p.clone());
                                            }
                                        }
                                    }
                                }
                            }
                            if all_consumed {
                                if let Some(sp) = consumed_span {
                                    joined_states.insert(l, LocalLiveState::Consumed(sp));
                                }
                            } else if let Some(sp) = consumed_span {
                                if any_live || !partial.is_empty() {
                                    joined_states.insert(l, LocalLiveState::PossiblyConsumed(sp));
                                }
                            } else if !partial.is_empty() {
                                joined_states.insert(l, LocalLiveState::PartialFields(partial));
                            }
                        }
                        *states = joined_states;

                        let mut joined_loans: Vec<ActiveLoan> = Vec::new();
                        for arm_l in continuing_loans {
                            for loan in arm_l {
                                if !joined_loans.iter().any(|e| {
                                    e.local == loan.local
                                        && e.path == loan.path
                                        && e.is_mut == loan.is_mut
                                        && e.region == loan.region
                                }) {
                                    joined_loans.push(loan);
                                }
                            }
                        }
                        *active_loans = joined_loans;
                    }
                }
            }

            if !active_loans.is_empty() {
                active_loans.retain(|loan| {
                    pinned_regions.contains(&loan.region)
                        || self.active_loan_live_in_seq(loan, &nodes[idx + 1..], exit_regions, local_regions)
                        || cont_stack.iter().any(|seg| {
                            self.active_loan_live_in_seq(loan, seg, exit_regions, local_regions)
                        })
                });
            }
        }
        Ok(diverges)
    }
}
