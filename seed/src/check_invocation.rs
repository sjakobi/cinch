// Projection of checked ECore for runtime effects. Keep the unfiltered
// reference graph for logical opacity, SCCs and termination obligations.
#[derive(Clone)]
struct EffectBody {
    params: Vec<LocalId>,
    term: ECore,
    members: Vec<(GlobalId, ECore)>,
    forwarded: Vec<ECore>,
}

#[derive(Clone, Copy)]
enum Demand<'a> {
    Binding(&'a str),
    Alias(LocalId, &'a CallbackProbe<'a>, bool),
}

impl Demand<'_> {
    fn can_fallback(self) -> bool {
        !matches!(self, Self::Alias(_, _, false))
    }
}

type Shapes = HashMap<LocalId, usize>;

fn action_term(mut t: &ECore) -> &ECore {
    loop {
        t = match result_term(t) {
            ECore::EffCheck(value, _) => value,
            // Nullary constructors have two elaborations. A zero-argument
            // application of a function, however, can still perform work.
            ECore::App(f, args) if args.is_empty() && matches!(result_term(f), ECore::Ctor(..)) => {
                f
            }
            other => return other,
        };
    }
}

impl Checker {
    // Resolve evidence while want IDs and supplied dictionaries still
    // refer to this body. Never mutate the tree used for code generation.
    fn effect_body(
        &self,
        params: &[LocalId],
        term: &ECore,
        members: &[(GlobalId, ECore)],
        forwarded: Vec<ECore>,
    ) -> EffectBody {
        let mut term = term.clone();
        let mut pending = vec![&mut term];
        while let Some(node) = pending.pop() {
            if let ECore::DictProj(dict, slot, ..) = node {
                if matches!(
                    action_term(dict),
                    ECore::InstDict(..) | ECore::Var(_) | ECore::Hole(_)
                ) {
                    if let Some(unit) = selected_concrete_method_unit(self, dict, *slot) {
                        *node = ECore::Global(unit, Vec::new());
                    }
                }
            }
            push_ecore_children(node, &mut pending);
        }
        EffectBody {
            params: params.to_vec(),
            term,
            members: members.to_vec(),
            forwarded,
        }
    }

    fn action_shape(&self, env: &Shapes, value: &ECore) -> Option<usize> {
        match action_term(value) {
            ECore::Var(id) => env.get(id).copied(),
            ECore::Bool(b) => Some(usize::from(*b)),
            ECore::App(..) => {
                let (ECore::Ctor(g, _), args) = result_head(action_term(value)) else {
                    return None;
                };
                match (g.as_str(), args.len()) {
                    ("data/core.Err" | "category/foldable.More", 1) => Some(0),
                    ("data/core.Ok" | "category/foldable.Halt" | "data/core.Some", 1) => Some(1),
                    _ => None,
                }
            }
            ECore::Ctor(id, _) if matches!(id.as_str(), "data/core.Nil" | "data/core.None") => {
                Some(0)
            }
            ECore::Ctor(id, _) => {
                let (m, n) = id.parts()?;
                let v = self.qualified.get(&(m.to_owned(), n.to_owned()))?;
                match &v.kind {
                    ValueKind::Ctor {
                        tag,
                        runtime_arity: 0,
                        ..
                    } => Some(*tag),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn latent_value(&self, value: &ECore) -> bool {
        match action_term(value) {
            ECore::Lam { .. } | ECore::Var(_) => true,
            ECore::Global(id, _) => match self.effect_bodies.get(id.as_str()) {
                Some(d) => !d.params.is_empty(),
                None => {
                    use crate::interface::JsonValue::{Arr, Num};
                    matches!(self.imported_invocations.get(id.as_str()),
                        Some(Arr(row)) if matches!(row.first(), Some(Num(n)) if *n > 0))
                }
            },
            _ => false,
        }
    }

    fn invokes(&self, caller: &str, callee: &str) -> bool {
        let Some(d) = self.effect_bodies.get(caller) else {
            return true;
        };

        let mut found = false;
        let mut opaque = false;
        let mut record = |node| {
            if let ESeen::Node(ECore::Global(g, _)) = node {
                found |= g.as_str() == callee;
            }
        };
        ecore_walk(&d.term, &mut record);
        for (_, member) in &d.members {
            ecore_walk(member, &mut |node| {
                opaque |= matches!(node, ESeen::Node(ECore::Global(g, _)) if g.as_str() == callee);
            });
        }
        // An edge contributed by evidence or by a lifted unit outside
        // this projection is never discharged by absence.
        opaque
            || !found
            || self.needs_value(&d.term, Demand::Binding(callee), &Shapes::new(), &[caller])
    }

    // Child execution is checked separately by check_task_shutdown.
    // Never discharge evaluation of an expression that constructs a task.
    fn joined_child(head: &ECore, args: &[&ECore], i: usize) -> bool {
        use crate::core::ConcOp;
        fn fresh(t: &ECore) -> Option<&ECore> {
            let t = match action_term(t) {
                ECore::App(f, args)
                    if matches!(action_term(f), ECore::Prim(PrimOp::Delay)) && args.len() == 1 =>
                {
                    action_term(&args[0])
                }
                other => other,
            };
            match t {
                ECore::Lam { body, .. } => Some(action_term(body)),
                _ => None,
            }
        }
        let [a, b] = args else { return false };
        match head {
            ECore::Prim(PrimOp::Conc(ConcOp::WithBackground)) => i == 0 && fresh(a).is_some(),
            ECore::Prim(PrimOp::Conc(ConcOp::Timeout)) => i == 1 && fresh(b).is_some(),
            ECore::Prim(PrimOp::Conc(ConcOp::Race)) => {
                let (Some(left), Some(right)) = (fresh(a), fresh(b)) else {
                    return false;
                };
                [left, right]
                    .iter()
                    .any(|v| matches!(v, ECore::Lit(_) | ECore::Unit | ECore::ConstBig { .. }))
            }
            _ => false,
        }
    }

    #[crate::grows_stack]
    fn needs_value(&self, t: &ECore, target: Demand<'_>, env: &Shapes, active: &[&str]) -> bool {
        let visit = |v| self.needs_value(v, target, env, active);
        match action_term(t) {
            ECore::Global(id, _) => matches!(target, Demand::Binding(name) if id.as_str() == name),
            ECore::Var(id) => {
                matches!(target, Demand::Alias(key, _, _) if *id == key)
            }
            ECore::Let(id, rhs, body) => {
                let mut next = env.clone();
                if let Some(tag) = self.action_shape(env, rhs) {
                    next.insert(*id, tag);
                }
                self.needs_value(body, target, &next, active)
                    || (visit(rhs)
                        && (!self.latent_value(rhs)
                            || self.needs_value(
                                body,
                                Demand::Alias(
                                    *id,
                                    &|tags| self.callback_use(rhs, tags, target, env, active),
                                    target.can_fallback(),
                                ),
                                &next,
                                active,
                            )))
            }
            ECore::If(test, yes, no) => {
                visit(test)
                    || match self.action_shape(env, test) {
                        Some(1) => visit(&yes.body),
                        Some(0) => visit(&no.body),
                        _ => visit(&yes.body) || visit(&no.body),
                    }
            }
            ECore::Case { scrut, alts } => {
                let known = self.action_shape(env, scrut);
                visit(scrut)
                    || alts.iter().any(|alt| {
                        let mut next = env.clone();
                        match (&alt.pat, known) {
                            (CPat::Con { tag, .. }, Some(i)) if *tag != i => return false,
                            (CPat::Var(id, _), Some(i)) => {
                                next.insert(*id, i);
                            }
                            _ => {}
                        }
                        self.needs_value(&alt.body, target, &next, active)
                    })
            }
            ECore::App(..) => {
                let (head, args) = result_head(action_term(t));
                // A direct beta-redex and the same call behind an
                // apply wrapper must see identical argument predicates.
                let head_used = match action_term(head) {
                    ECore::Lam { .. } | ECore::Global(..) | ECore::Var(_)
                        if !args.is_empty()
                            && (matches!(action_term(head), ECore::Lam { .. }) || visit(head)) =>
                    {
                        let tags: Vec<_> =
                            args.iter().map(|arg| self.action_shape(env, arg)).collect();
                        self.callback_use(head, &tags, target, env, active).0
                    }
                    _ => visit(head),
                };
                (head_used && self.finite_steps(head, &args).is_none())
                    || args.iter().enumerate().any(|(i, a)| {
                        !Self::joined_child(head, &args, i)
                            && !(i == 0 && self.checked_fold(head, &args, target, env, active))
                            && visit(a)
                            && (!self.latent_value(a)
                                || self.formal_used(head, &args, i, env, active, target))
                    })
            }
            other => {
                let mut found = false;
                ecore_each_child(other, &mut |c| found = found || visit(c));
                found
            }
        }
    }

    fn result_case(&self, env: &Shapes, value: &ECore) -> Option<usize> {
        match action_term(value) {
            ECore::If(test, yes, no) => {
                let branch = if self.action_shape(env, test)? == 1 {
                    yes
                } else {
                    no
                };
                self.result_case(env, &branch.body)
            }
            ECore::Let(id, rhs, body) => {
                let mut next = env.clone();
                if let Some(tag) = self.action_shape(env, rhs) {
                    next.insert(*id, tag);
                }
                self.result_case(&next, body)
            }
            _ => self.action_shape(env, value),
        }
    }

    // Evaluate the finite constructor spine abstractly. The result case
    // is a postcondition only. Check every reachable callback first.
    fn checked_fold(
        &self,
        head: &ECore,
        args: &[&ECore],
        target: Demand<'_>,
        env: &Shapes,
        active: &[&str],
    ) -> bool {
        let ECore::Global(id, _) = action_term(head) else {
            return false;
        };
        let until = match id.as_str() {
            "data/list.foldl" | "data/list.Foldable_List.foldl" => false,
            "data/list.Foldable_List.fold-until" => true,
            _ => return false,
        };
        let [cb, seed, xs] = args else { return false };
        let ECore::Lam { params, body } = action_term(cb) else {
            return false;
        };
        let (acc, item, body) = match params.as_slice() {
            [a, b] => (*a, *b, body.as_ref()),
            [a] => {
                let ECore::Lam { params, body } = action_term(body) else {
                    return false;
                };
                let [b] = params.as_slice() else { return false };
                (*a, *b, body.as_ref())
            }
            _ => return false,
        };
        let mut invariant = self.action_shape(env, seed);
        let mut rest = *xs;
        loop {
            let (head, fields) = result_head(action_term(rest));
            match (head, fields.as_slice()) {
                (ECore::Ctor(id, _), [x, tail]) if id.as_str() == "data/core.Cons" => {
                    let mut next = env.clone();
                    if let Some(tag) = invariant {
                        next.insert(acc, tag);
                    }
                    if let Some(tag) = self.action_shape(env, x) {
                        next.insert(item, tag);
                    }
                    if self.needs_value(body, target, &next, active) {
                        return false;
                    }
                    let result = self.result_case(&next, body);
                    if until && result == Some(1) {
                        return true;
                    }
                    invariant = if until { None } else { result };
                    rest = tail;
                }
                _ => return self.action_shape(env, rest) == Some(0),
            }
        }
    }

    fn formal_used(
        &self,
        head: &ECore,
        args: &[&ECore],
        i: usize,
        env: &Shapes,
        active: &[&str],
        target: Demand<'_>,
    ) -> bool {
        if matches!(action_term(head), ECore::Lam { .. }) {
            // Bind every supplied sibling, including those after the
            // tracked callback. Keep the caller environment for its probe.
            let mut body = head;
            let mut known = env.clone();
            let mut selected = None;
            let mut offset = 0;
            while let ECore::Lam {
                params,
                body: inner,
            } = action_term(body)
            {
                if params.is_empty() || offset + params.len() > args.len() {
                    break;
                }
                for id in params {
                    if offset == i {
                        selected = Some(*id);
                    }
                    if let Some(tag) = self.action_shape(env, args[offset]) {
                        known.insert(*id, tag);
                    } else {
                        known.remove(id);
                    }
                    offset += 1;
                }
                body = inner;
            }
            return selected.is_none_or(|id| {
                self.needs_value(
                    body,
                    Demand::Alias(
                        id,
                        &|tags| self.callback_use(args[i], tags, target, env, active),
                        target.can_fallback(),
                    ),
                    &known,
                    active,
                )
            });
        }
        let ECore::Global(id, _) = action_term(head) else {
            return true;
        };
        let name = id.as_str();
        if matches!(
            name,
            "data/option.Monad_Option.>>="
                | "data/result.Monad_Result.>>="
                | "data/option.SeqOption.bind"
                | "data/result.SeqResult.bind"
        ) && i == 1
            && args.len() == 2
            && self.action_shape(env, args[0]) == Some(0)
        {
            return false;
        }
        if matches!(
            name,
            "data/list.foldl"
                | "data/list.foldr"
                | "data/list.list-until"
                | "data/list.Foldable_List.foldl"
                | "data/list.Foldable_List.foldr"
                | "data/list.Foldable_List.fold-until"
        ) && i == 0
            && args.len() == 3
            && self.action_shape(env, args[2]) == Some(0)
        {
            return false;
        }
        let probe = |pos: usize, tags: &[Option<usize>]| match args.get(pos) {
            Some(value) => self.callback_use(value, tags, target, env, active),
            None => (true, None),
        };
        if active.contains(&name) {
            return true;
        }
        let mut query = InvocationQuery {
            fallback: target.can_fallback(),
            counts: HashMap::new(),
            checker: self,
            tracked: i,
            apply: &probe,
            active: HashSet::new(),
            memo: HashMap::new(),
        };
        let facts = args
            .iter()
            .enumerate()
            .map(|(pos, arg)| (Some(pos), self.action_shape(env, arg)))
            .collect();
        match query.invoke(name, facts) {
            Ok(answer) => query.escapes(answer),
            Err(_) => true,
        }
    }
}

fn selected_concrete_method_unit(checker: &Checker, dict: &ECore, slot: usize) -> Option<GlobalId> {
    let instance = match identity_let_value(dict) {
        ECore::InstDict(id, ..) => id.clone(),
        ECore::Var(local) => checker.supplied_dicts.get(local)?.instance()?.clone(),
        ECore::Hole(want_id) => {
            let want = checker.wants.iter().find(|w| w.id == *want_id)?.clone();
            if let Some(DictExpr::Binder(local)) = &want.solved {
                return checker
                    .supplied_dicts
                    .get(local)
                    .and_then(|a| a.instance())
                    .and_then(|inst| {
                        let info = checker.instance_header(inst)?;
                        let class = info.target.class.rsplit_once('.')?;
                        let sig = checker
                            .qualified_sigs
                            .get(&(class.0.to_string(), class.1.to_string()))?;
                        let (method, _) = sig.methods.get(slot)?;
                        Some(GlobalId::from_interned(
                            format!("{}.{}.{method}", info.module, info.name).into(),
                        ))
                    });
            }
            checker.live_dispatch(&want)?.base_id.clone()
        }
        _ => return None,
    };
    let info = checker.instance_header(&instance)?;
    let class = info.target.class.rsplit_once('.')?;
    let sig = checker
        .qualified_sigs
        .get(&(class.0.to_string(), class.1.to_string()))?;
    let (method, _) = sig.methods.get(slot)?;
    Some(GlobalId::from_interned(
        format!("{}.{}.{method}", info.module, info.name).into(),
    ))
}

impl Checker {
    // Refine only edges already known to reach a divergence root. Leave
    // conservative interface assertions and logical opacity intact.
    #[allow(clippy::type_complexity)]
    fn invocation_divergence(
        &self,
    ) -> (
        Vec<(&(String, String), String, Vec<String>)>,
        HashSet<String>,
    ) {
        let (mut edges, possible) = self.may_diverge();
        let mut may = possible.clone();
        for (_, caller, callees) in &mut edges {
            if !self.diverges_defs.contains(caller) && self.effect_bodies.contains_key(caller) {
                may.remove(caller);
            }
            callees.retain(|c| possible.contains(c) && self.invokes(caller, c));
        }
        loop {
            let before = may.len();
            for (_, caller, callees) in &edges {
                if !may.contains(caller) && callees.iter().any(|c| may.contains(c)) {
                    may.insert(caller.clone());
                }
            }
            if may.len() == before {
                break;
            }
        }
        (edges, may)
    }
}
