// List metrics are independent of structural size. Replaying a helper
// contract uses the same rank for every call of the enclosing definition.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ListRank {
    Spine,
    Rows,
}

#[derive(Clone, Copy)]
enum ListContract {
    Shrinks(ListRank, usize),
    Peel,
    Split,
    Halves,
}

#[derive(Clone, Debug, Default)]
enum ListFact {
    #[default]
    Opaque,
    Suffix(usize),
    Row(usize),
    Tail(usize),
    Bound(usize, bool),
    Empty,
    Pair(Box<(ListFact, ListFact)>),
    Present(Box<ListFact>),
    Absent,
    Prefix,
    Remainder,
    Count,
    ZeroTest,
}

impl ListFact {
    fn pair(a: Self, b: Self) -> Self {
        Self::Pair(Box::new((a, b)))
    }
    fn at_most(&self, offset: usize) -> bool {
        match self {
            Self::Empty => true,
            Self::Suffix(i) | Self::Bound(i, _) => *i >= offset,
            _ => false,
        }
    }
    fn strict(&self, lower: usize) -> bool {
        match self {
            Self::Empty => lower > 0,
            Self::Suffix(i) => *i > 0,
            Self::Bound(i, strict) => *i > 0 || *strict,
            _ => false,
        }
    }
}

#[derive(Clone, Default)]
struct ListPath {
    vars: HashMap<LocalId, ListFact>,
    lower: usize,
    exact: Option<usize>,
    zero: Option<bool>,
}

impl ListPath {
    fn new(input: LocalId, lower: usize) -> Self {
        Self {
            vars: HashMap::from([(input, ListFact::Suffix(0))]),
            lower,
            ..Self::default()
        }
    }

    fn local(&self, value: &ECore) -> ListFact {
        result_var(value)
            .and_then(|id| self.vars.get(&id))
            .cloned()
            .unwrap_or_default()
    }

    // Only list-typed formals can start a trial. A nested row match
    // needs a List (List a) formal. The tags are those of data/core.
    fn assume(&self, value: &ListFact, pat: &CPat) -> Self {
        use ListFact::*;
        let mut next = self.clone();
        if let CPat::Var(id, _) = pat {
            next.vars.insert(*id, value.clone());
        }
        let CPat::Con { tag, fields, .. } = pat else {
            return next;
        };
        match (value, *tag, fields.as_slice()) {
            (Suffix(i), 0, []) => next.exact = Some(*i),
            (Suffix(i), 1, [head, tail]) => {
                next.lower = next.lower.max(i + 1);
                next.vars.insert(*head, Row(*i));
                next.vars.insert(*tail, Suffix(i + 1));
            }
            (Row(i), 1, [_, tail]) => {
                next.vars.insert(*tail, Tail(*i));
            }
            (Pair(pair), 0, [a, b]) => {
                next.vars.insert(*a, pair.0.clone());
                next.vars.insert(*b, pair.1.clone());
            }
            (Present(x), 1, [inner]) => {
                next.vars.insert(*inner, *x.clone());
            }
            _ => {}
        }
        next
    }
}

struct ListTrial<'a> {
    checker: &'a Checker,
    target: &'a GlobalId,
    arity: usize,
    metric: ListRank,
    contract: Option<ListContract>,
}

impl ListTrial<'_> {
    fn number(&self, x: &ECore) -> Option<usize> {
        match result_term(x) {
            ECore::ConstBig { digits, nat: true } => digits.parse().ok(),
            ECore::Lit(i) => self.checker.literal_pends.get(*i)?.value.parse().ok(),
            _ => None,
        }
    }

    fn arithmetic(&self, head: &ECore) -> Option<&'static str> {
        match head {
            ECore::Prim(PrimOp::Nat(NatOp::Sub)) => Some("-"),
            ECore::Prim(PrimOp::Nat(NatOp::Div)) => Some("/"),
            ECore::Global(id, _) => match id.as_str() {
                "data/nat.sub" | "data/nat.Sub_Nat.-" => Some("-"),
                "data/nat.div" | "data/nat.Div_Nat./" => Some("/"),
                "data/nat.Eq_Nat.==" => Some("=="),
                _ => None,
            },
            ECore::DictProj(dict, 0, ..) => {
                let id = match result_term(dict) {
                    ECore::InstDict(id, ..) => id.clone(),
                    ECore::Hole(i) => {
                        let want = self.checker.wants.iter().find(|w| w.id == *i)?;
                        if matches!(want.solved, Some(DictExpr::Binder(_))) {
                            return None;
                        }
                        self.checker.live_dispatch(want)?.base_id.clone()
                    }
                    _ => return None,
                };
                match id.as_str() {
                    "data/nat.Sub_Nat" => Some("-"),
                    "data/nat.Div_Nat" => Some("/"),
                    "data/nat.Eq_Nat" => Some("=="),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn midpoint(&self, path: &ListPath, x: &ECore) -> bool {
        let (op, args) = result_head(x);
        let [size, divisor] = args.as_slice() else {
            return false;
        };
        if self.arithmetic(op) != Some("/") || self.number(divisor) != Some(2) {
            return false;
        }
        let (len, args) = result_head(size);
        matches!((len, args.as_slice()), (ECore::Global(g, _), [a])
            if g.as_str() == "data/list.length-nat" && matches!(path.local(a), ListFact::Suffix(0)))
    }

    // Only the helper's own returning calls get the induction hypothesis.
    // Previously checked summaries can be applied in the caller's scope.
    fn apply(&self, path: &ListPath, id: &GlobalId, args: &[&ECore]) -> ListFact {
        use ListContract::*;
        use ListFact::*;
        let Some(xs) = args.last() else { return Opaque };
        let Suffix(i) = path.local(xs) else {
            return Opaque;
        };
        if id == self.target && args.len() == self.arity {
            return match self.contract {
                Some(Shrinks(..)) => Bound(i, false),
                Some(Peel) => Present(Box::new(ListFact::pair(Opaque, Bound(i, true)))),
                Some(Split) if i == 1 && path.zero == Some(false) => {
                    let (op, step) = result_head(args[0]);
                    match step.as_slice() {
                        [n, one]
                            if self.arithmetic(op) == Some("-")
                                && matches!(path.local(n), Count)
                                && self.number(one) == Some(1) =>
                        {
                            ListFact::pair(Prefix, Remainder)
                        }
                        _ => Opaque,
                    }
                }
                _ => Opaque,
            };
        }
        if i != 0 || id.parts().map(|p| p.0) != self.target.parts().map(|p| p.0) {
            return Opaque;
        }
        let Some(&(arity, summary)) = self.checker.list_contracts.get(id) else {
            return Opaque;
        };
        if arity != args.len() {
            return Opaque;
        }
        match summary {
            Shrinks(rank, lower) if self.metric == rank && path.lower >= lower => Bound(0, true),
            Peel if self.metric == ListRank::Rows => {
                Present(Box::new(ListFact::pair(Opaque, Bound(0, true))))
            }
            Split | Halves
                if self.metric == ListRank::Spine
                    && path.lower >= 2
                    && (matches!(summary, Halves) || self.midpoint(path, args[0])) =>
            {
                ListFact::pair(Bound(0, true), Bound(0, true))
            }
            _ => Opaque,
        }
    }

    #[crate::grows_stack]
    fn read(&self, path: &ListPath, t: &ECore) -> ListFact {
        use ListFact::*;
        let (head, args) = result_head(t);
        let read = |x| self.read(path, x);
        match (head, args.as_slice()) {
            (ECore::Var(_), []) => path.local(t),
            (ECore::Global(id, _), _) => self.apply(path, id, &args),
            (ECore::Ctor(id, _), []) if id.as_str() == "data/core.Nil" => Empty,
            (ECore::Ctor(id, _), []) if id.as_str() == "data/core.None" => Absent,
            (ECore::Ctor(id, _), [x]) if id.as_str() == "data/core.Some" => {
                Present(Box::new(read(x)))
            }
            (ECore::Ctor(id, _), [a, b]) if id.as_str() == "Tuple.2" => {
                ListFact::pair(read(a), read(b))
            }
            (ECore::Ctor(id, _), [x, xs]) if id.as_str() == "data/core.Cons" => {
                let t = read(xs);
                match (self.metric, t) {
                    (ListRank::Spine, Empty) if path.lower > 0 => Bound(0, path.lower > 1),
                    (ListRank::Spine, Suffix(i)) if i > 0 => Bound(i - 1, false),
                    (ListRank::Spine, Bound(i, strict)) if i > 0 => Bound(i - 1, strict),
                    (ListRank::Rows, t) => match read(x) {
                        Tail(i) if t.at_most(i + 1) => Bound(i, true),
                        Row(i) if t.at_most(i + 1) => Bound(i, false),
                        _ => Opaque,
                    },
                    _ => Opaque,
                }
            }
            (_, [n, zero])
                if self.arithmetic(head) == Some("==")
                    && matches!(path.local(n), Count)
                    && self.number(zero) == Some(0) =>
            {
                ZeroTest
            }
            _ => Opaque,
        }
    }

    fn post(&self, path: &ListPath, result: &ECore, goal: ListContract) -> bool {
        use ListFact::*;
        match goal {
            ListContract::Shrinks(_, 0) => self.read(path, result).at_most(0),
            ListContract::Shrinks(..) => self.read(path, result).strict(path.lower),
            ListContract::Peel => match self.read(path, result) {
                Absent => true,
                Present(x) => matches!(*x, Pair(p) if p.1.strict(path.lower)),
                _ => false,
            },
            ListContract::Split => {
                let (head, args) = result_head(result);
                let (ECore::Ctor(id, _), [a, b]) = (head, args.as_slice()) else {
                    return false;
                };
                if id.as_str() != "Tuple.2" {
                    return false;
                }
                match (self.read(path, a), self.read(path, b)) {
                    (Empty, Empty) => path.exact == Some(0),
                    (Empty, Suffix(0)) => path.zero == Some(true),
                    (_, Remainder) => {
                        let (op, fields) = result_head(a);
                        matches!((op, fields.as_slice()), (ECore::Ctor(g, _), [_, rest])
                            if g.as_str() == "data/core.Cons" && matches!(path.local(rest), Prefix))
                    }
                    _ => false,
                }
            }
            ListContract::Halves => false,
        }
    }

    // In inference mode verify each return. In descent mode inspect all
    // uses, including nested actuals. An opaque use fails the entire trial.
    #[crate::grows_stack]
    fn check(&self, path: &ListPath, t: &ECore) -> bool {
        use ListFact::*;
        if path.exact.is_some_and(|n| n < path.lower) {
            return true;
        }
        let inspect = |t| self.contract.is_some() || self.check(path, t);
        match result_term(t) {
            ECore::Let(id, rhs, body) => {
                let mut next = path.clone();
                next.vars.insert(*id, self.read(path, rhs));
                inspect(rhs) && self.check(&next, body)
            }
            ECore::Case { scrut, alts } => {
                let v = self.read(path, scrut);
                inspect(scrut)
                    && alts
                        .iter()
                        .all(|a| self.check(&path.assume(&v, &a.pat), &a.body))
            }
            ECore::If(test, yes, no) => {
                let arm = |positive, body| {
                    let mut next = path.clone();
                    if matches!(self.read(path, test), ZeroTest) {
                        next.zero = Some(positive);
                    }
                    self.check(&next, body)
                };
                inspect(test) && arm(true, &yes.body) && arm(false, &no.body)
            }
            other => {
                if let Some(goal) = self.contract {
                    return self.post(path, other, goal);
                }
                let (head, args) = result_head(other);
                if !args.iter().all(|a| self.check(path, a)) {
                    return false;
                }
                if matches!(head, ECore::Global(g, _) if g == self.target) {
                    return args.len() == self.arity
                        && args
                            .last()
                            .is_some_and(|arg| self.read(path, arg).strict(path.lower));
                }
                let mut hidden = false;
                ecore_walk(head, &mut |node| {
                    if matches!(node, ESeen::Node(ECore::Global(g, _)) if g == self.target) {
                        hidden = true;
                    }
                });
                !hidden
            }
        }
    }
}

fn list_depth(ty: &Ty) -> usize {
    let mut t = ty;
    let mut depth = 0;
    while let Ty::Adt(name, fields) = t {
        if &**name != crate::known::LIST || fields.len() != 1 {
            break;
        }
        depth += 1;
        t = &fields[0];
    }
    depth
}

impl Checker {
    fn list_descent(
        &self,
        id: &GlobalId,
        params: &[LocalId],
        domains: &[Ty],
        body: &ECore,
    ) -> bool {
        let (Some(input), Some(t)) = (params.last(), domains.last()) else {
            return false;
        };
        let depth = list_depth(&self.uni.zonk(t));
        if depth == 0 {
            return false;
        }
        // An unsuccessful check can concern a local cycle or an indirect
        // reference. Only retry a definition with an actual self reference.
        let mut direct = false;
        ecore_walk(body, &mut |node| {
            if matches!(node, ESeen::Node(ECore::Global(g, _)) if g == id) {
                direct = true;
            }
        });
        if !direct {
            return false;
        }
        let check = |metric| {
            ListTrial {
                checker: self,
                target: id,
                arity: params.len(),
                metric,
                contract: None,
            }
            .check(&ListPath::new(*input, 0), body)
        };
        check(ListRank::Spine) || (depth >= 2 && check(ListRank::Rows))
    }

    fn list_summary(
        &self,
        id: &GlobalId,
        params: &[LocalId],
        domains: &[Ty],
        body: &ECore,
    ) -> Option<ListContract> {
        use ListContract::*;
        use ListRank::*;
        let depth = list_depth(&self.uni.zonk(domains.last()?));
        if depth == 0 {
            return None;
        }
        let input = *params.last()?;
        let trial = |metric, contract| ListTrial {
            checker: self,
            target: id,
            arity: params.len(),
            metric,
            contract: Some(contract),
        };
        let path = ListPath::new(input, 0);
        if matches!(domains, [Ty::Nat, _]) && params.len() == 2 {
            let mut env = path;
            env.vars.insert(params[0], ListFact::Count);
            return trial(Spine, Split).check(&env, body).then_some(Split);
        }
        if domains.len() != 1 {
            return None;
        }
        let (head, args) = result_head(body);
        if let (ECore::Global(g, _), [n, xs]) = (head, args.as_slice()) {
            if g.parts()?.0 == self.current_module.as_str()
                && matches!(self.list_contracts.get(g), Some((2, Split)))
                && result_var(xs) == Some(input)
                && trial(Spine, Halves).midpoint(&path, n)
            {
                return Some(Halves);
            }
        }
        for rank in [Spine, Rows].into_iter().take(depth.min(2)) {
            if !trial(rank, Shrinks(rank, 0)).check(&path, body) {
                continue;
            }
            for lower in [1, 2] {
                let goal = Shrinks(rank, lower);
                if trial(rank, goal).check(&ListPath::new(input, lower), body) {
                    return Some(goal);
                }
            }
        }
        (depth >= 2 && trial(Rows, Peel).check(&path, body)).then_some(Peel)
    }
}
