// Structural postconditions for a checked local helper. The seed retains
// formal positions, never the transient local IDs of an earlier definition.
type FieldOrigin = Option<(usize, bool)>;

#[derive(Clone)]
enum ResultFacts {
    Nullary,
    Fields(usize, Vec<FieldOrigin>),
    Elements(FieldOrigin),
}

fn common_field(a: FieldOrigin, b: FieldOrigin) -> FieldOrigin {
    match (a, b) {
        (Some((i, s)), Some((j, t))) if i == j => Some((i, s && t)),
        _ => None,
    }
}

impl ResultFacts {
    fn meet(self, other: Self) -> Option<Self> {
        match (self, other) {
            (Self::Nullary, r) | (r, Self::Nullary) => Some(r),
            (Self::Fields(a, xs), Self::Fields(b, ys)) if a == b && xs.len() == ys.len() => {
                let fields = xs.into_iter().zip(ys).map(|(x, y)| common_field(x, y));
                Some(Self::Fields(a, fields.collect()))
            }
            (Self::Elements(x), Self::Elements(y)) => Some(Self::Elements(common_field(x, y))),
            _ => None,
        }
    }
}

fn result_term(mut term: &ECore) -> &ECore {
    loop {
        term = match term {
            ECore::At(_, inner) | ECore::WithRepr { body: inner, .. } | ECore::LitFold { body: inner, .. } => inner,
            // Elaboration can name an application result even in an argument
            // or scrutinee. Only the exact identity let preserves that result.
            // Keep the entire RHS, including any calls that need checking.
            ECore::Let(id, rhs, body) if matches!(&**body, ECore::Var(v) if v == id) => rhs,
            _ => return term,
        };
    }
}

fn result_var(term: &ECore) -> Option<LocalId> {
    match result_term(term) {
        ECore::Var(id) => Some(*id),
        _ => None,
    }
}

fn result_head(mut term: &ECore) -> (&ECore, Vec<&ECore>) {
    let mut args = Vec::new();
    while let ECore::App(f, xs) = result_term(term) {
        args.extend(xs.iter().rev());
        term = f;
    }
    args.reverse();
    (result_term(term), args)
}

impl Checker {
    // A literal can use a user-defined conversion. Only the standard
    // identity instance preserves facts about the raw list's elements.
    fn list_identity(&self, head: &ECore) -> bool {
        let ECore::DictProj(dict, 0, ..) = head else { return false };
        let instance = match result_term(dict) {
            ECore::InstDict(id, ..) => Some(*id),
            ECore::Hole(id) => self.wants.iter().find(|w| w.id == *id)
                .and_then(|want| self.live_dispatch(want)).map(|dispatch| dispatch.base_id),
            _ => None,
        };
        instance.is_some_and(|id| matches!(id.as_str(), "data/list.FromList_List" | "data/from-list.FromList_List"))
    }

    // A hypothesis is local to one pass over the helper. It asserts a
    // postcondition only for calls that return. Each iteration loses a
    // strict or weak qualifier, or proves the current conjunction inductive.
    fn infer_result(&self, id: &GlobalId, params: &[LocalId], body: &ECore) -> Option<ResultFacts> {
        let locals = ResultLocals {
            origins: params.iter().enumerate().map(|(i, v)| (*v, (i, false))).collect(),
            ..Default::default()
        };
        let initial = self.result_facts(body, &locals, None)?;
        let ResultFacts::Fields(tag, fields) = initial else { return Some(initial) };
        let mut proven = fields.clone();
        if fields.iter().all(Option::is_some) { return Some(ResultFacts::Fields(tag, proven)) }
        let mut recursive = false;
        ecore_walk(body, &mut |node| {
            if matches!(node, ESeen::Node(ECore::Global(g, _)) if g == id) { recursive = true; }
        });
        if !recursive { return Some(ResultFacts::Fields(tag, proven)); }
        for i in 0..params.len() {
            let mut guess = vec![Some((i, true)); fields.len()];
            loop {
                let fact = ResultHypothesis { id, arity: params.len(), tag, fields: &guess };
                let Some(ResultFacts::Fields(t, observed)) = self.result_facts(body, &locals, Some(&fact))
                    else { break };
                if tag != t || observed.len() != guess.len() { break }
                let next: Vec<_> = guess.iter().zip(observed).map(|(&x, y)| common_field(x, y)).collect();
                if next == guess {
                    for (dst, src) in proven.iter_mut().zip(next) {
                        if dst.is_none() { *dst = src; }
                    }
                    break;
                }
                if next.iter().all(Option::is_none) { break }
                guess = next;
            }
        }
        Some(ResultFacts::Fields(tag, proven))
    }

    #[crate::grows_stack]
    fn result_facts(&self, body: &ECore, locals: &ResultLocals, hyp: Option<&ResultHypothesis<'_>>) -> Option<ResultFacts> {
        let origin = |t: &ECore| locals.origin(t);
        match result_term(body) {
            ECore::Let(id, rhs, body) => {
                let mut next = locals.clone();
                if let Some(o) = origin(rhs) { next.origins.insert(*id, o); }
                if let Some(fields) = locals.instantiate(rhs, hyp) { next.slots.insert(*id, fields); }
                self.result_facts(body, &next, hyp)
            }
            ECore::If(_, yes, no) => self.result_facts(&yes.body, locals, hyp)?.meet(self.result_facts(&no.body, locals, hyp)?),
            ECore::Case { scrut, alts } => {
                let parent = origin(scrut);
                let slot = locals.instantiate(scrut, hyp);
                let mut facts = ResultFacts::Nullary;
                for alt in alts {
                    let mut next = locals.clone();
                    match (&alt.pat, parent) {
                        (CPat::Con { tag, fields, .. }, Some((i, strict))) => {
                            if fields.is_empty() && *tag == 0 { next.leaf = Some((i, strict)); }
                            next.origins.extend(fields.iter().map(|field| (*field, (i, true))));
                        }
                        (CPat::Var(id, _), Some(o)) => { next.origins.insert(*id, o); }
                        _ => {}
                    }
                    if let (CPat::Con { tag, fields, .. }, Some((t, os))) = (&alt.pat, &slot) {
                        if tag == t && fields.len() == os.len() {
                            for (field, o) in fields.iter().zip(os) {
                                if let Some(fact) = o { next.origins.insert(*field, *fact); }
                            }
                        }
                    }
                    facts = facts.meet(self.result_facts(&alt.body, &next, hyp)?)?;
                }
                Some(facts)
            }
            term => {
                let (head, args) = result_head(term);
                if args.len() == 1 && self.list_identity(head) {
                    return self.result_facts(args[0], locals, hyp);
                }
                let ECore::Ctor(gid, _) = head else { return None };
                if let Some(n) = gid.as_str().strip_prefix("Tuple.").and_then(|n| n.parse::<usize>().ok()) {
                    return (args.len() == n).then(|| ResultFacts::Fields(0, args.iter().map(|t| origin(t)).collect()));
                }
                let (module, ctor) = gid.parts()?;
                let value = self.qualified.get(&(module.to_owned(), ctor.to_owned()))?;
                let ValueKind::Ctor { tag, runtime_arity, .. } = &value.kind else { return None };
                let fields = args.get(args.len().checked_sub(*runtime_arity)?..)?;
                match fields {
                    [] => Some(ResultFacts::Nullary),
                    [x, xs] if gid.symbol() == "data/core.Cons" =>
                        ResultFacts::Elements(origin(x)).meet(self.result_facts(xs, locals, hyp)?),
                    _ => Some(ResultFacts::Fields(*tag, fields.iter().map(|arg| origin(arg)).collect())),
                }
            }
        }
    }

    fn result_application<'a>(&self, term: &'a ECore) -> Option<(&ResultFacts, Vec<&'a ECore>)> {
        let (head, args) = result_head(term);
        let ECore::Global(id, _) = head else { return None };
        if id.parts()?.0 != self.current_module.as_str() {
            return None;
        }
        let (arity, summary) = self.structural_results.get(id)?;
        (args.len() == *arity).then_some((summary, args))
    }
}

#[derive(Default, Clone)]
struct ResultLocals {
    origins: HashMap<LocalId, (usize, bool)>,
    slots: HashMap<LocalId, (usize, Vec<FieldOrigin>)>,
    leaf: FieldOrigin,
}

struct ResultHypothesis<'a> {
    id: &'a GlobalId,
    arity: usize,
    tag: usize,
    fields: &'a [FieldOrigin],
}

impl ResultLocals {
    fn origin(&self, term: &ECore) -> FieldOrigin {
        // A nullary node and Nil both have structural height zero.
        if matches!(result_head(term), (ECore::Ctor(g, _), args) if g.symbol() == "data/core.Nil" && args.is_empty()) {
            return self.leaf;
        }
        self.origins.get(&result_var(term)?).copied()
    }

    fn instantiate(&self, t: &ECore, hyp: Option<&ResultHypothesis<'_>>) -> Option<(usize, Vec<FieldOrigin>)> {
        let h = hyp?;
        if let Some(id) = result_var(t) { return self.slots.get(&id).cloned() }
        let (head, args) = result_head(t);
        if !matches!(head, ECore::Global(id, _) if id == h.id) || args.len() != h.arity { return None }
        Some((h.tag, h.fields.iter().map(|&field| {
            let (col, strict) = field?;
            let (i, actual) = self.origin(args.get(col)?)?;
            Some((i, strict || actual))
        }).collect()))
    }
}
