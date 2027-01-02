// Interpret a replayed invocation expression, or the equivalent fragment
// of checked ECore. Origin is an index in the outermost actual vector.
// The tag is conditional on a normal return and never erases a strict call.
type CallFact = (Option<usize>, Option<usize>);
type CallbackResult = (bool, Option<usize>);
type CallbackProbe<'a> = dyn Fn(&[Option<usize>]) -> CallbackResult + 'a;

#[derive(Clone, Copy)]
enum InvocationFailure {
    Used,
    Opaque,
}

type InvocationResult = std::result::Result<CallFact, InvocationFailure>;

struct InvocationQuery<'a> {
    checker: &'a Checker,
    tracked: usize,
    apply: &'a dyn Fn(usize, &[Option<usize>]) -> CallbackResult,
    active: HashSet<String>,
    fallback: bool,
    counts: HashMap<String, usize>,
    memo: HashMap<(String, Vec<CallFact>), InvocationResult>,
}

impl InvocationQuery<'_> {
    fn escapes(&self, v: CallFact) -> bool {
        v.0 == Some(self.tracked)
    }

    fn unknown(&self, args: &[CallFact]) -> InvocationResult {
        if args.iter().any(|a| self.escapes(*a)) {
            Err(InvocationFailure::Opaque)
        } else {
            Ok((None, None))
        }
    }

    fn call(&self, callback: CallFact, args: &[CallFact]) -> InvocationResult {
        self.unknown(args)?;
        let source = callback.0.ok_or(InvocationFailure::Opaque)?;
        let tags: Vec<_> = args.iter().map(|arg| arg.1).collect();
        let (used, result) = (self.apply)(source, &tags);
        if used {
            Err(InvocationFailure::Used)
        } else {
            Ok((None, result))
        }
    }

    fn branch(
        &mut self,
        test: CallFact,
        eval: impl Fn(&mut Self, bool) -> InvocationResult,
    ) -> InvocationResult {
        if self.escapes(test) {
            return Err(InvocationFailure::Used);
        }
        match test.1 {
            Some(1) => eval(self, true),
            Some(0) => eval(self, false),
            _ => {
                let left = eval(self, true)?;
                let right = eval(self, false)?;
                if left.0 != right.0 && (self.escapes(left) || self.escapes(right)) {
                    return Err(InvocationFailure::Used);
                }
                Ok((
                    if left.0 == right.0 { left.0 } else { None },
                    if left.1 == right.1 { left.1 } else { None },
                ))
            }
        }
    }

    #[crate::grows_stack]
    fn wire(&mut self, expr: &crate::interface::JsonValue, env: &[CallFact]) -> InvocationResult {
        use crate::interface::JsonValue::{Arr, Num, Str};
        use InvocationFailure::Opaque;
        let Arr(row) = expr else { return Err(Opaque) };
        let Some((Str(op), fields)) = row.split_first() else {
            return Err(Opaque);
        };
        let argument = |i: u64| {
            env.get(usize::try_from(i).map_err(|_| Opaque)?)
                .copied()
                .ok_or(Opaque)
        };
        match (op.as_str(), fields) {
            ("arg", [Num(i)]) => argument(*i),
            ("int", [_]) => Ok((None, None)),
            ("ctor", [Str(name)]) => Ok((
                None,
                match name.as_str() {
                    "True" => Some(1),
                    "False" | "data/core.Nil" => Some(0),
                    _ => None,
                },
            )),
            ("if", [test, yes, no]) => {
                let condition = self.wire(test, env)?;
                self.branch(condition, |q, b| q.wire(if b { yes } else { no }, env))
            }
            (_, [head, Arr(args)]) => {
                let actuals = args
                    .iter()
                    .map(|arg| self.wire(arg, env))
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                match (op.as_str(), head) {
                    ("call", Num(i)) => self.call(argument(*i)?, &actuals),
                    ("global", Str(name)) => self.invoke(name, actuals),
                    _ => Err(Opaque),
                }
            }
            _ => Err(Opaque),
        }
    }

    #[crate::grows_stack]
    fn local(&mut self, term: &ECore, env: &HashMap<LocalId, CallFact>) -> InvocationResult {
        use InvocationFailure::Opaque;
        let formal = |id: &LocalId| env.get(id).copied().ok_or(Opaque);
        match action_term(term) {
            ECore::Var(id) => formal(id),
            ECore::If(test, yes, no) => {
                let condition = self.local(test, env)?;
                self.branch(condition, |q, b| {
                    q.local(if b { &yes.body } else { &no.body }, env)
                })
            }
            ECore::Case { scrut, alts } if alts.len() == 2 => {
                // Both alternatives must be the two distinct nullary tags.
                let find = |tag| {
                    alts.iter().find(|alt| matches!(&alt.pat, CPat::Con{tag: n,fields,..} if *n == tag && fields.is_empty())).ok_or(Opaque)
                };
                let (yes, no) = (find(1)?, find(0)?);
                let condition = self.local(scrut, env)?;
                self.branch(condition, |q, b| {
                    q.local(if b { &yes.body } else { &no.body }, env)
                })
            }
            ECore::Let(id, rhs, body) => {
                let mut next = env.clone();
                next.insert(*id, self.local(rhs, env)?);
                self.local(body, &next)
            }
            ECore::App(..) => {
                let (head, args) = result_head(action_term(term));
                let actuals = args
                    .iter()
                    .map(|arg| self.local(arg, env))
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                match action_term(head) {
                    ECore::Var(id) => self.call(formal(id)?, &actuals),
                    ECore::Global(id, _) => self.invoke(id.as_str(), actuals),
                    _ => Err(Opaque),
                }
            }
            ECore::Bool(_)
            | ECore::Ctor(..)
            | ECore::Unit
            | ECore::Lit(_)
            | ECore::ConstBig { .. } => Ok((None, self.checker.action_shape(&Shapes::new(), term))),
            _ => Err(Opaque),
        }
    }

    #[crate::grows_stack]
    fn invoke(&mut self, name: &str, mut args: Vec<CallFact>) -> InvocationResult {
        use crate::interface::JsonValue::{Arr, Num};
        use InvocationFailure::Opaque;
        if self.active.contains(name) {
            return Err(Opaque);
        }
        // Same widening as infer/effects/summary. Forget conditional
        // results first. Never conflate two origins when saturating.
        let count = self.counts.get(name).copied().unwrap_or(0);
        if count >= 32 {
            for arg in &mut args {
                arg.1 = None;
            }
        }
        let key = (name.to_owned(), args);
        if let Some(result) = self.memo.get(&key) {
            return *result;
        }
        if count >= 64 {
            return Err(InvocationFailure::Used);
        }
        self.active.insert(name.to_owned());
        let args = &key.1;
        let checker = self.checker;
        let result = if name == "data/list.foldl" && args.len() == 3 && args[2].1 == Some(0) {
            Ok(args[1])
        } else if let Some(d) = checker.effect_bodies.get(name) {
            if d.params.len() != args.len() || !d.members.is_empty() {
                Err(Opaque)
            } else {
                let env = d.params.iter().copied().zip(args.iter().copied()).collect();
                match self.local(&d.term, &env) {
                    // Resolve unsupported terms once per memo entry. Only
                    // one fallback traversal is permitted on any path.
                    Err(Opaque) => {
                        let tags = d
                            .params
                            .iter()
                            .zip(args)
                            .filter_map(|(id, arg)| Some((*id, arg.1?)))
                            .collect();
                        let used = d.params.iter().zip(args).any(|(id, arg)| {
                            self.escapes(*arg)
                                && (!self.fallback
                                    || checker.needs_value(
                                        &d.term,
                                        Demand::Alias(
                                            *id,
                                            &|tags| (self.apply)(self.tracked, tags),
                                            false,
                                        ),
                                        &tags,
                                        &[name],
                                    ))
                        });
                        if used {
                            Err(InvocationFailure::Used)
                        } else {
                            Ok((None, None))
                        }
                    }
                    answer => answer,
                }
            }
        } else if let Some(Arr(row)) = checker.imported_invocations.get(name) {
            match row.as_slice() {
                [Num(arity), expr] if *arity == args.len() as u64 => self.wire(expr, args),
                _ => Err(Opaque),
            }
        } else {
            self.unknown(args)
        };
        self.active.remove(name);
        self.counts.insert(name.to_owned(), count + 1);
        self.memo.insert(key, result);
        result
    }
}

impl Checker {
    fn immediate_callback_result(
        &self,
        params: &[LocalId],
        env: &Shapes,
        value: &ECore,
    ) -> Option<Option<usize>> {
        match action_term(value) {
            ECore::If(test, yes, no) => {
                let known = self.immediate_callback_result(params, env, test)??;
                self.immediate_callback_result(
                    params,
                    env,
                    if known == 1 { &yes.body } else { &no.body },
                )
            }
            ECore::Var(id) if params.contains(id) => Some(env.get(id).copied()),
            ECore::Bool(_)
            | ECore::Unit
            | ECore::Lit(_)
            | ECore::ConstBig { .. }
            | ECore::Ctor(..) => Some(self.action_shape(env, value)),
            _ => None,
        }
    }

    fn callback_use(
        &self,
        value: &ECore,
        tags: &[Option<usize>],
        target: Demand<'_>,
        env: &Shapes,
        active: &[&str],
    ) -> CallbackResult {
        match (action_term(value), target) {
            (ECore::Var(id), Demand::Alias(key, apply, _)) if *id == key => return apply(tags),
            (ECore::Global(g, _), _) => {
                if let Some(d) = self.effect_bodies.get(g.as_str()) {
                    if d.params.len() == tags.len() && d.members.is_empty() {
                        let given = d
                            .params
                            .iter()
                            .zip(tags)
                            .filter_map(|(id, tag)| Some((*id, (*tag)?)))
                            .collect();
                        if let Some(result) =
                            self.immediate_callback_result(&d.params, &given, &d.term)
                        {
                            return (false, result);
                        }
                    }
                }
            }
            (ECore::Lam { .. }, _) => {
                let mut known = env.clone();
                let mut body = value;
                let mut rest = tags;
                while !rest.is_empty() {
                    let ECore::Lam {
                        params,
                        body: inner,
                    } = action_term(body)
                    else {
                        break;
                    };
                    if params.is_empty() || rest.len() < params.len() {
                        break;
                    }
                    for (id, tag) in params.iter().zip(rest) {
                        if let Some(t) = tag {
                            known.insert(*id, *t);
                        } else {
                            known.remove(id);
                        }
                    }
                    rest = &rest[params.len()..];
                    body = inner;
                }
                if rest.is_empty() {
                    return (
                        self.needs_value(body, target, &known, active),
                        self.result_case(&known, body),
                    );
                }
            }
            _ => {}
        }
        (self.needs_value(value, target, env, active), None)
    }
}
