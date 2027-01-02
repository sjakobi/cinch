// The same two control modes as cinch/infer/effects/progress. Polling a
// sibling is not observable here. PollCancel always reads the current
// fiber. A read before delivery is allowed to be false.
#[derive(Clone, Default)]
struct RequestPath {
    pending: bool,
    children: HashMap<LocalId, (LocalId, TaskCompletion)>,
    observed: HashSet<LocalId>,
}

fn reads_request(t: &ECore, path: &RequestPath) -> bool {
    use crate::core::ConcOp;
    match result_head(action_term(t)) {
        (ECore::Prim(PrimOp::Conc(ConcOp::PollCancel)), args) => args.len() == 1,
        (ECore::Var(id), args) if args.is_empty() => path.observed.contains(id),
        _ => false,
    }
}

struct Progress<'a> {
    checker: &'a Checker,
    may: &'a HashSet<String>,
    waits: HashSet<String>,
    members: HashMap<GlobalId, &'a ECore>,
    closures: HashMap<LocalId, &'a ECore>,
}

#[derive(Clone, Copy)]
enum TaskCompletion {
    Unknown,
    Finishes,
    Fails,
}

fn closed_task_value(t: &ECore) -> bool {
    match action_term(t) {
        ECore::Int(_) | ECore::ConstBig { .. } | ECore::Bool(_) | ECore::Unit | ECore::Ctor(..) => {
            true
        }
        ECore::App(f, args) => closed_task_value(f) && args.iter().all(closed_task_value),
        _ => false,
    }
}

fn task_closure(t: &ECore) -> &ECore {
    match action_term(t) {
        ECore::App(f, args)
            if matches!(action_term(f), ECore::Prim(PrimOp::Delay)) && args.len() == 1 =>
        {
            action_term(&args[0])
        }
        other => other,
    }
}

fn task_completion(t: &ECore) -> TaskCompletion {
    let t = task_closure(t);
    let ECore::Lam { body, .. } = t else {
        return TaskCompletion::Unknown;
    };
    if !closed_task_value(body) {
        return TaskCompletion::Unknown;
    }
    match result_head(action_term(body)) {
        (ECore::Ctor(g, _), args) if g.as_str() == "data/core.Err" && args.len() == 1 => {
            TaskCompletion::Fails
        }
        _ => TaskCompletion::Finishes,
    }
}

// A parent's request alone does not cancel the members of a join.
// The runtime forwards cancellation only after one of them fails.
fn join_completes(args: &[ECore], path: &RequestPath, n: usize) -> bool {
    let Some((scope, handles)) = args.split_first() else {
        return false;
    };
    let ECore::Var(scope) = action_term(scope) else {
        return false;
    };
    let mut all_done = true;
    let mut failure = false;
    for arg in handles {
        let ECore::Var(id) = action_term(arg) else {
            return false;
        };
        let Some((owner, completion)) = path.children.get(id) else {
            return false;
        };
        if owner != scope {
            return false;
        }
        match completion {
            TaskCompletion::Fails => failure = true,
            TaskCompletion::Finishes => {}
            TaskCompletion::Unknown => all_done = false,
        }
    }
    handles.len() == n && (failure || all_done)
}

fn spawned_child(rhs: &ECore) -> Option<(LocalId, &ECore)> {
    let (head, args) = result_head(action_term(rhs));
    if let (ECore::Prim(PrimOp::Conc(crate::core::ConcOp::Spawn)), [scope, task]) =
        (head, args.as_slice())
    {
        if let ECore::Var(scope) = action_term(scope) {
            return Some((*scope, *task));
        }
    }
    None
}

impl Progress<'_> {
    fn reference(&self, id: &GlobalId, calls: &mut Vec<GlobalId>) -> bool {
        if self.members.contains_key(id) || self.may.contains(id.as_str()) {
            calls.push(*id);
            false
        } else {
            self.waits.contains(id.as_str())
        }
    }

    // Collect only direct dependencies. The reachability walk below
    // expands a shared helper once, even in a diamond-shaped call graph.
    #[crate::grows_stack]
    fn blocked(&self, t: &ECore, path: &RequestPath, calls: &mut Vec<GlobalId>) -> bool {
        use crate::core::ConcOp;
        let mut visit = |v| self.blocked(v, path, calls);
        match action_term(t) {
            ECore::Let(id, rhs, body) => {
                if visit(rhs) {
                    return true;
                }
                let child = spawned_child(rhs);
                let read = path.pending && reads_request(rhs, path);
                if child.is_none() && !read {
                    return visit(body);
                }
                let mut next = path.clone();
                if let Some((scope, task)) = child {
                    next.children.insert(*id, (scope, task_completion(task)));
                }
                if read {
                    next.observed.insert(*id);
                }
                self.blocked(body, &next, calls)
            }
            ECore::If(test, yes, no) => {
                visit(test)
                    || visit(&yes.body)
                    || (!(path.pending && reads_request(test, path)) && visit(&no.body))
            }
            ECore::Case { scrut, alts } if path.pending && reads_request(scrut, path) => {
                visit(scrut)
                    || alts
                        .iter()
                        .any(|a| !matches!(&a.pat, CPat::Con { tag: 0, .. }) && visit(&a.body))
            }
            ECore::Global(id, _) => self.reference(id, calls),
            ECore::MkClos { fn_id, env } => env.iter().any(visit) || self.reference(fn_id, calls),
            ECore::Var(id) => match self.closures.get(id) {
                Some(ECore::MkClos { fn_id, .. }) => self.reference(fn_id, calls),
                Some(value) => visit(value),
                None => false,
            },
            ECore::App(f, args)
                if matches!(action_term(f), ECore::Prim(PrimOp::Conc(ConcOp::JoinN(_)))) =>
            {
                let ECore::Prim(PrimOp::Conc(ConcOp::JoinN(n))) = action_term(f) else {
                    return true;
                };
                !join_completes(args, path, *n)
            }
            // On cancellation the runtime abandons this detached worker
            // without joining it. Only skip the body of a literal thunk.
            // Computing an arbitrary thunk can still block the caller.
            ECore::App(f, args)
                if matches!(action_term(f), ECore::Prim(PrimOp::Conc(ConcOp::RunBlockingOrAbandon)))
                    && matches!(args.as_slice(), [work] if matches!(task_closure(work), ECore::Lam { .. })) =>
            {
                false
            }
            // The blocking hook and the work run on dedicated threads.
            // Neither can rely on a poll of the waiting caller's request.
            ECore::App(f, args)
                if matches!(
                    action_term(f),
                    ECore::Prim(PrimOp::Conc(ConcOp::RunBlockingWithCancel))
                ) =>
            {
                let mut offload = Vec::new();
                args.iter()
                    .any(|arg| self.blocked(arg, &RequestPath::default(), &mut offload))
                    || !offload.is_empty()
            }
            ECore::Foreign(_)
            | ECore::HandleEvidence { .. }
            | ECore::Prim(PrimOp::Conc(ConcOp::RunBlocking | ConcOp::JoinN(_))) => true,
            other => {
                let mut blocked = false;
                ecore_each_child(other, &mut |child| blocked = blocked || visit(child));
                blocked
            }
        }
    }

    // A pending back edge is fatal. Normal edges are separate entries,
    // because delivery can follow any poll that previously read false.
    #[crate::grows_stack]
    fn pending_cycle(
        &self,
        id: GlobalId,
        active: &mut HashSet<GlobalId>,
        done: &mut HashSet<GlobalId>,
        entries: &mut Vec<GlobalId>,
    ) -> bool {
        if done.contains(&id) {
            return false;
        }
        if !active.insert(id) {
            return true;
        }
        let Some(term) = self
            .members
            .get(&id)
            .copied()
            .or_else(|| self.checker.effect_bodies.get(id.as_str()).map(|d| &d.term))
        else {
            return true;
        };
        let mut pending = Vec::new();
        if self.blocked(
            term,
            &RequestPath {
                pending: true,
                ..Default::default()
            },
            &mut pending,
        ) || self.blocked(term, &RequestPath::default(), entries)
            || pending
                .into_iter()
                .any(|next| self.pending_cycle(next, active, done, entries))
        {
            return true;
        }
        active.remove(&id);
        done.insert(id);
        false
    }

    fn task(&self, t: &ECore) -> bool {
        let mut entries = Vec::new();
        if self.blocked(t, &RequestPath::default(), &mut entries)
            || self.blocked(
                t,
                &RequestPath {
                    pending: true,
                    ..Default::default()
                },
                &mut entries,
            )
        {
            return true;
        }
        let mut active = HashSet::new();
        let mut done = HashSet::new();
        while let Some(id) = entries.pop() {
            if self.pending_cycle(id, &mut active, &mut done, &mut entries) {
                return true;
            }
        }
        false
    }
}

// Elaboration names each spawn, its result and its scope separately.
// Follow only local identity aliases. A nested let returns its last body,
// while the regular walk still visits all intermediate computations.
fn returned_local(mut term: &ECore) -> Option<LocalId> {
    loop {
        term = match term {
            ECore::Var(id) => return Some(*id),
            ECore::Let(_, _, body) | ECore::At(_, body) | ECore::EffCheck(body, _) => body,
            _ => return None,
        };
    }
}

// A finite scope may wait for tasks it just created. Each of those
// children has its own shutdown check. A borrowed or opaque handle
// provides no such evidence and could introduce a dependency cycle.
fn joins_children(
    t: &ECore,
    children: &HashMap<LocalId, LocalId>,
    aliases: &HashMap<LocalId, LocalId>,
) -> bool {
    // Let bindings are nonrecursive and LocalIds are unique within the term.
    let origin = |mut id| {
        while let Some(&next) = aliases.get(&id) {
            id = next;
        }
        id
    };
    let ECore::App(f, args) = t else { return false };
    let ECore::Prim(PrimOp::Conc(crate::core::ConcOp::JoinN(n))) = action_term(f) else {
        return false;
    };
    let Some((scope, handles)) = args.split_first() else {
        return false;
    };
    let ECore::Var(scope) = action_term(scope) else {
        return false;
    };
    handles.len() == *n && handles.iter().all(|arg| {
        matches!(action_term(arg), ECore::Var(handle) if children.get(&origin(*handle)).is_some_and(|&owner| origin(owner) == origin(*scope)))
    })
}

impl Checker {
    fn check_task_shutdown(&self) -> Result<()> {
        use crate::core::ConcOp;
        let (edges, may) = self.may_diverge();
        let mut progress = Progress {
            checker: self,
            may: &may,
            waits: HashSet::new(),
            members: HashMap::new(),
            closures: HashMap::new(),
        };
        let mut launches = Vec::new();
        for (name, d) in &self.effect_bodies {
            launches.extend(d.forwarded.iter().map(|task| (name, task)));
            for (id, body) in &d.members {
                progress.members.insert(id.clone(), body);
            }
            for term in std::iter::once(&d.term).chain(d.members.iter().map(|(_, t)| t)) {
                let mut children = HashMap::new();
                let mut aliases = HashMap::new();
                let mut joins = 0usize;
                let mut verified = 0usize;
                ecore_walk(term, &mut |node| {
                    let ESeen::Node(t) = node else { return };
                    match t {
                        ECore::Let(id, rhs, _) => {
                            let (head, _) = result_head(action_term(rhs));
                            if let Some((scope, _)) = spawned_child(rhs) {
                                children.insert(*id, scope);
                            } else if let Some(other) = returned_local(rhs) {
                                aliases.insert(*id, other);
                            }
                            // A closure created before the launch executes
                            // in the child. Never carry the parent's poll
                            // result across that boundary.
                            let value = action_term(rhs);
                            let closure = match value {
                                ECore::Global(..) | ECore::MkClos { .. } | ECore::Lam { .. } => {
                                    Some(value)
                                }
                                ECore::Var(v) => progress.closures.get(v).copied(),
                                ECore::App(..) if matches!(head, ECore::Prim(PrimOp::Delay)) => {
                                    Some(value)
                                }
                                _ => None,
                            };
                            if let Some(closure) = closure {
                                progress.closures.insert(*id, closure);
                            }
                        }
                        ECore::Prim(PrimOp::Conc(ConcOp::JoinN(_))) => joins += 1,
                        ECore::App(..) if joins_children(t, &children, &aliases) => verified += 1,
                        ECore::Foreign(_) | ECore::Prim(PrimOp::Conc(ConcOp::RunBlocking)) => {
                            progress.waits.insert(name.clone());
                        }
                        ECore::App(..) => {
                            let (head, args) = result_head(t);
                            let mut launch = |task| launches.push((name, task));
                            match (head, args.as_slice()) {
                                (ECore::Prim(PrimOp::Conc(ConcOp::WithBackground)), [task, _])
                                | (
                                    ECore::Prim(PrimOp::Conc(ConcOp::Spawn | ConcOp::Timeout)),
                                    [_, task],
                                ) => {
                                    launch(*task);
                                }
                                (ECore::Prim(PrimOp::Conc(ConcOp::Race)), [a, b]) => {
                                    launch(*a);
                                    launch(*b);
                                }
                                _ => {}
                            }
                        }
                        _ => {}
                    }
                });
                if verified != joins {
                    progress.waits.insert(name.clone());
                }
            }
        }
        if launches.is_empty() {
            return Ok(());
        }
        // A descent proof says nothing about wakeup of a foreign wait.
        let mut callers = HashMap::<&str, Vec<&str>>::new();
        for (_, caller, callees) in &edges {
            for callee in callees {
                callers.entry(callee).or_default().push(caller);
            }
        }
        let mut pending: Vec<_> = progress.waits.iter().cloned().collect();
        while let Some(callee) = pending.pop() {
            for &caller in callers.get(callee.as_str()).into_iter().flatten() {
                if progress.waits.insert(caller.to_owned()) {
                    pending.push(caller.to_owned());
                }
            }
        }
        let bad = launches
            .into_iter()
            .filter_map(|(name, term)| progress.task(term).then_some(name));
        if let Some(name) = bad.min() {
            return Err(Error::plain(format!(
                "E-TASK-SHUTDOWN: cannot prove task shutdown in cancellable scope in `{name}`. A pending request may reach a cycle, blocking call or join without a completion witness. Return or finish cleanup when this task's poll-cancel returns true. Discarding the result only yields control."
            )));
        }
        Ok(())
    }
}
