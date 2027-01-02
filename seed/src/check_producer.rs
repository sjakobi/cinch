// Specialize a checked Step loop only when the producer hands the
// consumer the current list element and continues with the tail.
fn step_arm(alts: &[CAlt<ECore>], index: usize) -> Option<(&[LocalId], &ECore)> {
    let a = alts
        .iter()
        .find(|a| matches!(a.pat, CPat::Con { tag, .. } if tag == index))?;
    let CPat::Con { fields, .. } = &a.pat else {
        return None;
    };
    Some((fields.as_slice(), action_term(&a.body)))
}

fn step_variable(t: &ECore, id: LocalId) -> bool {
    matches!(action_term(t), ECore::Var(v) if *v == id)
}

// Pattern compilation may name the scrutinee before matching it.
// Recover only that exact binding and check the entire RHS as the
// input to the case. Never skip an intervening strict let.
fn step_case(t: &ECore) -> Option<(&ECore, &[CAlt<ECore>])> {
    match action_term(t) {
        ECore::Case { scrut, alts } => Some((scrut, alts)),
        ECore::Let(id, rhs, body) => match action_term(body) {
            ECore::Case { scrut, alts } if step_variable(scrut, *id) => Some((rhs, alts)),
            _ => None,
        },
        _ => None,
    }
}

fn list_producer(d: &EffectBody) -> Option<()> {
    let [xs] = d.params.as_slice() else {
        return None;
    };
    let (scrut, alts) = step_case(&d.term)?;
    if alts.len() != 2 || !step_variable(scrut, *xs) || !d.members.is_empty() {
        return None;
    }
    let ([], ECore::Ctor(done, _)) = step_arm(alts, 0)? else {
        return None;
    };
    let ([x, tail], body) = step_arm(alts, 1)? else {
        return None;
    };
    let (ECore::Ctor(yielded, _), fields) = result_head(body) else {
        return None;
    };
    let [item, rest] = fields.as_slice() else {
        return None;
    };
    (done.as_str() == "data/producer.Done"
        && yielded.as_str() == "data/producer.Yield"
        && step_variable(item, *x)
        && step_variable(rest, *tail))
    .then_some(())
}

fn stream_driver(id: &GlobalId, d: &EffectBody) -> Option<()> {
    let [prefix @ .., next, visit, acc, state] = d.params.as_slice() else {
        return None;
    };
    if prefix.len() > 1 || !d.members.is_empty() {
        return None;
    }
    let recur = |term: &ECore, z: LocalId, s: LocalId| {
        let (head, args) = result_head(term);
        let [evidence @ .., p, f, a, r] = args.as_slice() else {
            return false;
        };
        matches!(head, ECore::Global(g, _) if g == id)
            && evidence.iter().all(|arg| {
                matches!(action_term(arg), ECore::Hole(_))
                    || prefix.iter().any(|key| step_variable(arg, *key))
            })
            && step_variable(p, *next)
            && step_variable(f, *visit)
            && step_variable(a, z)
            && step_variable(r, s)
    };
    let (scrut, alts) = step_case(&d.term)?;
    let (p, args) = result_head(action_term(scrut));
    let [s] = args.as_slice() else { return None };
    if alts.len() != 3 || !step_variable(p, *next) || !step_variable(s, *state) {
        return None;
    }
    let ([], result) = step_arm(alts, 0)? else {
        return None;
    };
    let ([rest], again) = step_arm(alts, 1)? else {
        return None;
    };
    let ([x, tail], branch) = step_arm(alts, 2)? else {
        return None;
    };
    let (scrut, alts) = step_case(branch)?;
    if !step_variable(result, *acc) || !recur(again, *acc, *rest) || alts.len() != 2 {
        return None;
    }
    let (f, args) = result_head(action_term(scrut));
    let [a, item] = args.as_slice() else {
        return None;
    };
    let ([z], more) = step_arm(alts, 0)? else {
        return None;
    };
    let ([done], halt) = step_arm(alts, 1)? else {
        return None;
    };
    (step_variable(f, *visit)
        && step_variable(a, *acc)
        && step_variable(item, *x)
        && step_variable(halt, *done)
        && recur(more, *z, *tail))
    .then_some(())
}

impl Checker {
    fn finite_steps(&self, head: &ECore, args: &[&ECore]) -> Option<()> {
        let ECore::Global(driver, _) = head else {
            return None;
        };
        let [prefix @ .., next, _, _, _] = args else {
            return None;
        };
        if !prefix
            .iter()
            .all(|arg| matches!(action_term(arg), ECore::Hole(_) | ECore::InstDict(..)))
        {
            return None;
        }
        let ECore::Global(source, _) = action_term(next) else {
            return None;
        };
        let d = self.effect_bodies.get(driver.as_str())?;
        if d.params.len() != args.len() {
            return None;
        }
        list_producer(self.effect_bodies.get(source.as_str())?)?;
        stream_driver(driver, d)
    }
}
