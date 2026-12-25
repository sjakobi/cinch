// ============ Definition-recursion recurrence (core specification section 10) ============
//
// `#[recurrence(f)]` on a predicate function is the attribute form of the
// retired `contract recurrence <name> for f where recur = (P)`
// (design/relational-metaprogramming-proposal.md section 14.1). The predicate
// is the annotated function's own body, read over `f`'s parameters
// positionally; `f` is the recursive definition whose cycles must
// re-establish it.
//
// The check is the retired one: the bound is `f`'s structural recursion (the
// structural depth proof, or its size-change generalisation), and the witness
// is a step that re-establishes P on every cycle, found by a walk along
// evaluation order. A recursion with no structural bound is refused by name;
// an unwitnessed cycle is rejected naming the recursive call.

impl Checker {
    /// Record the `#[recurrence(f)]` attributes on one function declaration.
    /// A signature and its equation each carry the declaration's attributes,
    /// so the same attachment arrives twice and is kept once.
    fn record_recurrences(
        &mut self,
        module: &str,
        function: &str,
        decl_attrs: &[crate::ast::Attribute],
    ) -> Result<()> {
        for a in decl_attrs.iter().filter(|a| a.name() == "recurrence") {
            let target = arg_text(a.args.as_deref().unwrap_or(""));
            if target.is_empty()
                || !target.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '\'' | '.' | '/'))
            {
                return Err(Error::at(
                    a.span,
                    format!("`#[recurrence(f)]` names one recursive definition; `{target}` is not a definition name"),
                ));
            }
            if !self.pending_recurrences.iter().any(|p| {
                p.module == module && p.function == function && p.target == target
            }) {
                self.pending_recurrences.push(PendingRecurrence {
                    module: module.to_string(),
                    function: function.to_string(),
                    target: target.to_string(),
                    span: a.span,
                });
            }
        }
        Ok(())
    }

    /// A claim no checked definition consumed names nothing in this build.
    fn refuse_unclaimed_recurrences(&self) -> Result<()> {
        match self.pending_recurrences.first() {
            None => Ok(()),
            Some(rec) => Err(Error::at(
                rec.span,
                format!(
                    "E-RECURRENCE-NOT-FOUND: `#[recurrence({})]` on `{}.{}` names no recursive definition checked in this build",
                    rec.target, rec.module, rec.function
                ),
            )),
        }
    }

    /// Prepare the `#[recurrence(f)]` claims on the definition being
    /// elaborated, before its body checks. The predicate's own parameter
    /// names are bound at `f`'s parameter domains, so the predicate body reads
    /// against the definition's state (its `Mut` regions are `f`'s). The
    /// claim is consumed here; [`Checker::refuse_unclaimed_recurrences`]
    /// reports the ones no definition consumes.
    fn prepare_definition_recurrences(
        &mut self,
        module: &str,
        name: &str,
        eqs: &[&ast::Equation],
        doms: &[Ty],
        def_span: ast::Span,
    ) -> Result<()> {
        self.cur_definition_recurrences.clear();
        let (claims, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.pending_recurrences)
            .into_iter()
            .partition(|rec| definition_recurrence_target_matches(rec, module, name));
        self.pending_recurrences = rest;
        if claims.is_empty() {
            return Ok(());
        }
        let display = format!("{module}.{name}");
        // `f`'s parameter names, positionally. A position that is not a
        // consistently named variable in every equation is still a parameter
        // with a domain (the write log's subject resolution reads the domain
        // type); it just has no source spelling the predicate could name.
        let param_names: Vec<String> = (0..doms.len())
            .map(|i| match eqs.first().and_then(|e| e.pats.get(i)) {
                Some(ast::Pat::Var(n, _))
                    if eqs.iter().all(|e| matches!(e.pats.get(i), Some(ast::Pat::Var(m, _)) if m.text == n.text)) =>
                {
                    n.text.clone()
                }
                _ => format!("$dep{i}"),
            })
            .collect();
        for rec in claims {
            if rec.function == name {
                return Err(Error::at(
                    rec.span,
                    format!(
                        "`#[recurrence({name})]` on `{display}` contracts the definition with itself: the predicate is a separate ordinary typed function (the retired form's `recur = (P)` formula), so its body can state the property `{name}`'s cycles must re-establish"
                    ),
                ));
            }
            let pred: Vec<Arc<ast::Equation>> =
                self.top_equations(&rec.module, &rec.function).cloned().collect();
            let pred_eq = match pred.as_slice() {
                [one] => (**one).clone(),
                [] => {
                    return Err(Error::at(
                        rec.span,
                        format!(
                            "`#[recurrence({name})]` names `{}` as its predicate, which is not a definition in this build",
                            rec.function
                        ),
                    ))
                }
                _ => {
                    return Err(Error::at(
                        rec.span,
                        format!(
                            "`#[recurrence({name})]`'s predicate `{}` has several equations: a recurrence predicate is one equation over the definition's parameters (positionally), so it cannot pattern-match them",
                            rec.function
                        ),
                    ))
                }
            };
            if pred_eq.pats.len() != doms.len() {
                return Err(Error::at(
                    rec.span,
                    format!(
                        "`#[recurrence({name})]`'s predicate `{}` takes {} parameter(s), but `{display}` takes {}: a recurrence predicate is read over the definition's parameters, positionally (core specification section 10)",
                        rec.function,
                        pred_eq.pats.len(),
                        doms.len()
                    ),
                ));
            }
            for pat in pred_eq.pats.iter() {
                if !matches!(pat, ast::Pat::Var(..)) {
                    return Err(Error::at(
                        pat.span(),
                        format!(
                            "`#[recurrence({name})]`'s predicate `{}` must name its parameters with plain variables: the predicate is read at `{display}`'s parameter domains, positionally",
                            rec.function
                        ),
                    ));
                }
            }
            let params: Vec<(String, Ty)> =
                param_names.iter().cloned().zip(doms.iter().cloned()).collect();
            self.cur_definition_recurrences.push(DefinitionRecurrenceClaim {
                predicate: rec.function.clone(),
                span: rec.span,
                display: display.clone(),
                param_names: param_names.clone(),
                params,
                eqs: eqs.iter().map(|e| (*e).clone()).collect(),
                pred: pred_eq,
                def_span,
            });
        }
        Ok(())
    }

    /// Verify the definition-recursion claims prepared on the definition just
    /// elaborated, now that the per-step write log's regions have resolved.
    fn check_definition_recurrences(&mut self, id: &GlobalId) -> Result<()> {
        let claims = std::mem::take(&mut self.cur_definition_recurrences);
        for claim in &claims {
            self.check_one_definition_recurrence(id, claim)?;
        }
        Ok(())
    }

    /// One `#[recurrence(f)]` claim: the formula's index reading over the
    /// predicate's parameters, then the cycle walk.
    fn check_one_definition_recurrence(
        &mut self,
        id: &GlobalId,
        claim: &DefinitionRecurrenceClaim,
    ) -> Result<()> {
        // The predicate's scope: its own parameter names, bound at `f`'s
        // domains (the same name at the same position; the predicate is a
        // separate function, so position is the correspondence).
        let mut env = Env::default();
        for (i, (_, ty)) in claim.params.iter().enumerate() {
            let Some(ast::Pat::Var(syntax, _)) = claim.pred.pats.get(i) else {
                unreachable!("prepare refuses a non-variable predicate parameter")
            };
            let local = self.fresh_local();
            self.bind_syntax_local(
                &mut env,
                syntax,
                local,
                Scheme::mono(ty.clone()),
                None,
                claim.span,
            )?;
        }
        let prop = self.recurrence_prop(&env, &claim.pred.body, claim)?;
        let (muts, _refs) = self.temporal_footprint(&prop, &env);
        if muts.is_empty() {
            return Err(Error::at(
                claim.span,
                format!(
                    "temporal recurrence: the predicate `{}` on `{}` reads no mutable state: a recurrence claim is over a `Mut` location its cycles re-establish (core specification section 10)",
                    claim.predicate, claim.display
                ),
            ));
        }
        // The claim's proposition, renamed from the predicate's parameter
        // spellings into the definition's: the write log's values and the
        // subject regions speak the definition's names.
        let from: Vec<String> = claim
            .pred
            .pats
            .iter()
            .map(|p| match p {
                ast::Pat::Var(n, _) => n.text.clone(),
                _ => String::new(),
            })
            .collect();
        let prop = rename_prop(&prop, &from, &claim.param_names);
        let formula = format!("recur ({})", render_formula_term(&claim.pred.body));

        let eq_refs: Vec<&ast::Equation> = claim.eqs.iter().collect();
        let doms: Vec<Ty> = claim.params.iter().map(|(_, t)| t.clone()).collect();
        let module = self.current_module.clone();
        let facts = collect_termination_facts(
            &module,
            id.parts().map(|(_, n)| n).unwrap_or(&id.symbol()),
            &eq_refs,
            &|quals, head, site| self.termination_vocab(&module, quals, head, Some(site)),
        );
        if facts.self_calls.is_empty() {
            return Err(Error::at(
                claim.span,
                format!(
                    "temporal recurrence: the predicate `{}` on `{}` has no cycle: the definition does not recurse (core specification section 10: a recurrence claim is over the cycles of a recursion)",
                    claim.predicate, claim.display
                ),
            ));
        }
        let report = match structural_proof_for(&eq_refs, &doms, &facts, claim.def_span) {
            Some((r, _)) => r,
            None => match sct_termination_proof_for(&eq_refs, &doms, &facts, &claim.display) {
                Ok(r) => r,
                Err(reason) => {
                    return Err(Error::at(
                        claim.span,
                        format!(
                            "temporal recurrence: refused: the recursion of `{}` has no structural depth bound ({reason}), and a recurrence claim's bound comes from structural recursion (core specifications sections 8 and 10): refused, never trusted",
                            claim.display
                        ),
                    ));
                }
            },
        };
        // The steps that re-establish the claim's state: a write to the
        // footprint whose post-state is P (decided or restored).
        let mut establishes: Vec<ast::Span> = Vec::new();
        for w in &self.ev_writes {
            let Some(loc) = &w.loc else { continue };
            let rr = self.uni.resolve_region(loc);
            if !muts.iter().any(|m| self.uni.resolve_region(m) == rr) {
                continue;
            }
            let (Some(v), Some(subj)) = (&w.value, self.recurrence_subject(&claim.params, loc))
            else {
                continue;
            };
            let q = prop.subst(&subj, v);
            if PTerm::eq(&q, &prop) || self.static_obligation(&q)? == ObligStatus::Checked {
                establishes.push(w.span);
            }
        }
        let calls: Vec<ast::Span> = facts.self_calls.iter().map(|c| c.span).collect();
        for e in &claim.eqs {
            for term in e.terms() {
                self.recur_walk(
                    term,
                    false,
                    &calls,
                    &establishes,
                    &claim.predicate,
                    &formula,
                    &claim.display,
                )?;
            }
        }
        let result = format!(
            "verified (the state recurs at every cycle of the structural recursion: {report})"
        );
        self.record_definition_temporal_fact(id, claim, formula, result);
        Ok(())
    }

    /// The parameter name a written region is the borrow of (P5 exclusivity
    /// gives at most one).
    fn recurrence_subject(&self, params: &[(String, Ty)], region: &str) -> Option<String> {
        let r = self.uni.resolve_region(region);
        for (n, t) in params {
            if let Ty::Mut(pr, _) = self.uni.zonk(t) {
                if self.uni.resolve_region(&pr) == r {
                    return Some(n.clone());
                }
            }
        }
        None
    }

    /// A temporal formula's index reading (core specification section 10):
    /// the proposition `P` of `recur (P)` and friends, over the definition's
    /// parameters.
    fn recurrence_prop(
        &self,
        env: &Env,
        term: &ast::Term,
        claim: &DefinitionRecurrenceClaim,
    ) -> Result<PTerm> {
        let wrap = |e: Error| {
            Error::at(
                term.span(),
                format!(
                    "temporal recurrence: the predicate `{}` on `{}` states a comparison proposition (`a < b`, `Eq a b`, ...): {}",
                    claim.predicate, claim.display, e.message
                ),
            )
        };
        let is_eq = matches!(term, ast::Term::App(f, _, _)
            if matches!(&**f, ast::Term::Con(p) if p.parts() == ["Eq"]));
        let (cmp, lhs, rhs) = self.decide_shape(term).map_err(wrap)?;
        let li = self.idx_of_term(&lhs, env).map_err(wrap)?;
        let ri = self.idx_of_term(&rhs, env).map_err(wrap)?;
        Ok(if is_eq {
            PTerm::Eq(Box::new(li), Box::new(ri))
        } else {
            PTerm::Cmp(cmp, Box::new(li), Box::new(ri))
        })
    }

    /// The state locations a temporal formula reads (the footprint of
    /// evidence invalidation over mutable state): `Mut`-sourced facts need the
    /// write discipline, `Ref`-sourced facts survive every transition by
    /// borrow exclusivity (core specification section 5). Regions resolve at
    /// check time.
    fn temporal_footprint(&self, prop: &PTerm, env: &Env) -> (Vec<String>, Vec<String>) {
        let (muts, refs) = self.ev_footprint(prop, env);
        let resolve = |rs: Vec<String>| {
            let mut out: Vec<String> = rs
                .iter()
                .map(|r| self.uni.resolve_region(r).to_string())
                .collect::<Vec<_>>();
            out.sort();
            out.dedup();
            out
        };
        (resolve(muts), resolve(refs))
    }

    /// Record one verified definition recurrence as its interface fact and
    /// manifest row (the P20 contract-facts precedent).
    fn record_definition_temporal_fact(
        &mut self,
        id: &GlobalId,
        claim: &DefinitionRecurrenceClaim,
        formula: String,
        result: String,
    ) {
        let assumptions: Vec<String> = Vec::new();
        self.contract_facts
            .entry(id.to_string())
            .or_default()
            .push(crate::interface::ContractFact {
                name: claim.display.clone(),
                kind: "Recurrence".to_string(),
                formula: formula.clone(),
                assumptions: assumptions.clone(),
            });
        self.temporal_rows.push(TemporalRow {
            definition: claim.display.clone(),
            contract: claim.predicate.clone(),
            kind: "Recurrence".to_string(),
            formula,
            result,
            assumptions,
        });
    }

    /// The recurrence claim's cycle walk (core specification section 10):
    /// every recursive call closes a cycle on which the claim's state must be
    /// re-established. The walk threads `established` in evaluation order
    /// (call by value); a branch joins its arms conservatively (a call after
    /// the branch needs the witness on every path), a lambda or local function
    /// body starts fresh (its calls run on their own cycles), and a recursive
    /// call resets the flag (each segment between calls re-establishes the
    /// state).
    #[crate::grows_stack]
    fn recur_walk(
        &self,
        t: &ast::Term,
        established: bool,
        calls: &[ast::Span],
        establishes: &[ast::Span],
        predicate: &str,
        formula: &str,
        display: &str,
    ) -> Result<bool> {
        let mut flag = established;
        match t {
            ast::Term::Int(..)
            | ast::Term::Float(..)
            | ast::Term::Str(..)
            | ast::Term::Char(..)
            | ast::Term::Sym(..)
            | ast::Term::Unit(_)
            | ast::Term::Hole(_)
            | ast::Term::SpliceHole { .. }
            | ast::Term::SeqOp(..)
            | ast::Term::Var(_)
            | ast::Term::Con(_) => {}
            ast::Term::Neg(e, _) | ast::Term::Ann(e, _, _) | ast::Term::Proj(e, _, _) => {
                flag = self.recur_walk(e, flag, calls, establishes, predicate, formula, display)?;
            }
            ast::Term::ProjSplice { base, field_expr, .. } => {
                flag = self.recur_walk(base, flag, calls, establishes, predicate, formula, display)?;
                flag = self.recur_walk(field_expr, flag, calls, establishes, predicate, formula, display)?;
            }
            ast::Term::Optic(segs, _) => {
                for seg in segs {
                    if let ast::OpticSeg::Ix(idx, _) = seg {
                        flag = self.recur_walk(idx, flag, calls, establishes, predicate, formula, display)?;
                    }
                }
            }
            ast::Term::Forget { value, .. } => {
                flag = self.recur_walk(value, flag, calls, establishes, predicate, formula, display)?;
            }
            ast::Term::Narrow { value, witness, .. } => {
                flag = self.recur_walk(value, flag, calls, establishes, predicate, formula, display)?;
                flag = self.recur_walk(witness, flag, calls, establishes, predicate, formula, display)?;
            }
            ast::Term::App(f, args, _) => {
                flag = self.recur_walk(f, flag, calls, establishes, predicate, formula, display)?;
                for a in args {
                    flag = self.recur_walk(a, flag, calls, establishes, predicate, formula, display)?;
                }
                if let ast::Term::Var(p) = &**f {
                    if calls.contains(&p.span()) {
                        if !flag {
                            return Err(Error::at(
                                p.span(),
                                format!(
                                    "temporal recurrence: the predicate `{predicate}` on `{display}` is not witnessed at the recursive call at {}: no step of the cycle re-establishes `{formula}` (core specification section 10: a state recurs at every cycle)",
                                    p.span()
                                ),
                            ));
                        }
                        flag = false;
                    }
                }
            }
            ast::Term::Infix(ts, _, _) | ast::Term::Tuple(ts, _) | ast::Term::List(ts, _) => {
                for x in ts {
                    flag = self.recur_walk(x, flag, calls, establishes, predicate, formula, display)?;
                }
            }
            ast::Term::Map(kvs, _) => {
                for (k, v) in kvs {
                    flag = self.recur_walk(k, flag, calls, establishes, predicate, formula, display)?;
                    flag = self.recur_walk(v, flag, calls, establishes, predicate, formula, display)?;
                }
            }
            ast::Term::Range(start, step, end, _) => {
                flag = self.recur_walk(start, flag, calls, establishes, predicate, formula, display)?;
                if let Some(x) = step {
                    flag = self.recur_walk(x, flag, calls, establishes, predicate, formula, display)?;
                }
                flag = self.recur_walk(end, flag, calls, establishes, predicate, formula, display)?;
            }
            ast::Term::Record { con, spread, fields, .. } => {
                if let Some(c) = con {
                    let _ = c;
                }
                if let Some(sp) = spread {
                    flag = self.recur_walk(sp, flag, calls, establishes, predicate, formula, display)?;
                }
                for fi in fields {
                    match fi {
                        ast::RecordFieldInit::Field { value: Some(v), .. } => {
                            flag = self.recur_walk(v, flag, calls, establishes, predicate, formula, display)?;
                        }
                        ast::RecordFieldInit::Field { value: None, .. } => {}
                        ast::RecordFieldInit::Splice(tm, _) => {
                            flag = self.recur_walk(tm, flag, calls, establishes, predicate, formula, display)?;
                        }
                    }
                }
            }
            ast::Term::If { cond, then, els, .. } => {
                flag = self.recur_walk(cond, flag, calls, establishes, predicate, formula, display)?;
                let a = self.recur_walk(then, flag, calls, establishes, predicate, formula, display)?;
                let b = self.recur_walk(els, flag, calls, establishes, predicate, formula, display)?;
                flag = a && b;
            }
            ast::Term::Case(s, alts, _) => {
                flag = self.recur_walk(s, flag, calls, establishes, predicate, formula, display)?;
                let mut join = true;
                for alt in alts {
                    match alt {
                        ast::Alt::Arm(arm) => {
                            let mut arm_flag = flag;
                            if let Some(g) = &arm.guard {
                                arm_flag = self.recur_walk(g, arm_flag, calls, establishes, predicate, formula, display)?;
                            }
                            arm_flag = self.recur_walk(&arm.body, arm_flag, calls, establishes, predicate, formula, display)?;
                            join = join && arm_flag;
                        }
                        ast::Alt::Splice(tm, _) => {
                            // A spliced alternative list is not ordinary
                            // control flow: a recursive call under it is
                            // refused rather than trusted.
                            if self.term_has_span_in(tm, calls) {
                                return Err(Error::at(
                                    tm.span(),
                                    format!(
                                        "temporal recurrence: refused: a recursive call of `{display}` sits inside a staging construct, where the cycle walk does not reach: refused, never trusted (core specification section 10)"
                                    ),
                                ));
                            }
                        }
                    }
                }
                flag = join;
            }
            ast::Term::TryCatch { body, arms, .. } => {
                flag = self.recur_walk(body, flag, calls, establishes, predicate, formula, display)?;
                let mut join = true;
                for arm in arms {
                    let mut arm_flag = flag;
                    if let Some(guard) = &arm.guard {
                        arm_flag = self.recur_walk(guard, arm_flag, calls, establishes, predicate, formula, display)?;
                    }
                    arm_flag = self.recur_walk(&arm.body, arm_flag, calls, establishes, predicate, formula, display)?;
                    join = join && arm_flag;
                }
                flag = join;
            }
            ast::Term::Lam(_, body, _) => {
                // The body runs on its own cycles: a fresh segment.
                let _ = self.recur_walk(body, false, calls, establishes, predicate, formula, display)?;
            }
            ast::Term::Let(decls, body, _) => {
                for d in decls {
                    flag = self.recur_walk_local(d, flag, calls, establishes, predicate, formula, display)?;
                }
                flag = self.recur_walk(body, flag, calls, establishes, predicate, formula, display)?;
            }
            ast::Term::Letrec(decls, body, _) => {
                for d in decls {
                    // Fixpoint boxes evaluate when forced or called: their
                    // bodies run on their own cycles.
                    if let ast::LocalDecl::Eq { body, .. }
                    | ast::LocalDecl::Bind { body, .. }
                    | ast::LocalDecl::Lazy { body, .. } = d
                    {
                        let _ = self.recur_walk(body, false, calls, establishes, predicate, formula, display)?;
                    }
                }
                flag = self.recur_walk(body, flag, calls, establishes, predicate, formula, display)?;
            }
            ast::Term::Do { stmts, .. } => {
                for s in stmts {
                    match s {
                        ast::DoStmt::Bind { term, .. }
                        | ast::DoStmt::Expr { term, .. }
                        | ast::DoStmt::Splice { body: term, .. } => {
                            flag = self.recur_walk(term, flag, calls, establishes, predicate, formula, display)?;
                        }
                        ast::DoStmt::Using { term, close, .. } => {
                            flag = self.recur_walk(term, flag, calls, establishes, predicate, formula, display)?;
                            if let Some(close) = close {
                                flag = self.recur_walk(close, flag, calls, establishes, predicate, formula, display)?;
                            }
                        }
                        ast::DoStmt::Let { decls, .. } => {
                            for decl in decls {
                                flag = self.recur_walk_local(decl, flag, calls, establishes, predicate, formula, display)?;
                            }
                        }
                    }
                }
            }
            ast::Term::Handle(e, h, _) => {
                flag = self.recur_walk(e, flag, calls, establishes, predicate, formula, display)?;
                // The handler value is a construct, not this cycle's control
                // flow: its clause bodies run on their own.
                let _ = self.recur_walk(h, false, calls, establishes, predicate, formula, display)?;
            }
            ast::Term::Handler(h) => {
                if let Some((_, ret_body)) = &h.ret_clause {
                    let _ = self.recur_walk(ret_body, false, calls, establishes, predicate, formula, display)?;
                }
                for c in &h.clauses {
                    let _ = self.recur_walk(&c.body, false, calls, establishes, predicate, formula, display)?;
                }
            }
            ast::Term::With { value, body, .. } => {
                flag = self.recur_walk(value, flag, calls, establishes, predicate, formula, display)?;
                flag = self.recur_walk(body, flag, calls, establishes, predicate, formula, display)?;
            }
            ast::Term::WithRepr { body, .. } => {
                flag = self.recur_walk(body, flag, calls, establishes, predicate, formula, display)?;
            }
            ast::Term::TypeApp(head, _, _) => {
                flag = self.recur_walk(head, flag, calls, establishes, predicate, formula, display)?;
            }
            ast::Term::CapApply { head, supplies, .. } => {
                flag = self.recur_walk(head, flag, calls, establishes, predicate, formula, display)?;
                for (_, e) in supplies {
                    if let Some(t) = e.as_term() {
                        flag = self.recur_walk(t, flag, calls, establishes, predicate, formula, display)?;
                    }
                }
            }
            ast::Term::CpsWrap(e, _) => {
                flag = self.recur_walk(e, flag, calls, establishes, predicate, formula, display)?;
            }
            // Staging forms are not ordinary control flow: a recursive call
            // under one is refused rather than trusted.
            ast::Term::Quote { span, .. }
            | ast::Term::QuoteBlock { span, .. }
            | ast::Term::Splice { span, .. }
            | ast::Term::MacroCall { span, .. }
            | ast::Term::TableQuery { span, .. } => {
                if self.term_has_span_in(t, calls) {
                    return Err(Error::at(
                        *span,
                        format!(
                            "temporal recurrence: refused: a recursive call of `{display}` sits inside a staging construct, where the cycle walk does not reach: refused, never trusted (core specification section 10)"
                        ),
                    ));
                }
            }
        }
        if establishes.contains(&t.span()) {
            flag = true;
        }
        Ok(flag)
    }

    /// The recurrence walk over one `let` binding: an eager binding runs in
    /// sequence, a lazy or function binding on its own cycles.
    fn recur_walk_local(
        &self,
        d: &ast::LocalDecl,
        established: bool,
        calls: &[ast::Span],
        establishes: &[ast::Span],
        predicate: &str,
        formula: &str,
        display: &str,
    ) -> Result<bool> {
        match d {
            ast::LocalDecl::Bind { body, .. } => self.recur_walk(
                body, established, calls, establishes, predicate, formula, display,
            ),
            ast::LocalDecl::Eq { pats, body, .. } if pats.is_empty() => {
                // A value binding: the body runs now.
                self.recur_walk(body, established, calls, establishes, predicate, formula, display)
            }
            ast::LocalDecl::Eq { body, .. } | ast::LocalDecl::Lazy { body, .. } => {
                let _ = self.recur_walk(body, false, calls, establishes, predicate, formula, display)?;
                Ok(established)
            }
            ast::LocalDecl::Sig { .. } => Ok(established),
        }
    }
}

/// Does a `#[recurrence(T)]` record name the definition `module.name`?
fn definition_recurrence_target_matches(
    rec: &PendingRecurrence,
    module: &str,
    name: &str,
) -> bool {
    rec.target == format!("{module}.{name}")
        || rec.target == format!("{module}/{name}")
        || (rec.module == module && rec.target == name)
}

/// Rename a proposition's free index variables from one parameter spelling
/// set to another, positionally. The rename runs through fresh `#recur<i>`
/// names so a permutation of the two sets cannot collide.
#[crate::grows_stack]
fn rename_prop(prop: &PTerm, from: &[String], to: &[String]) -> PTerm {
    let mut p = prop.clone();
    for (i, name) in from.iter().enumerate() {
        if name.is_empty() {
            continue;
        }
        p = p.subst(name, &ITerm::Var(format!("#recur{i}").into()));
    }
    for (i, name) in to.iter().enumerate() {
        if name.is_empty() {
            continue;
        }
        p = p.subst(&format!("#recur{i}"), &ITerm::Var(name.clone().into()));
    }
    p
}
