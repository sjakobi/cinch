// A successful predicate may imply a bound without being equivalent to
// it. Keep this separate from term_to_pterm, whose result can be negated.
// Each layer projects its formals back to the caller's *actual* variables.
struct GuardCall<'a> {
    body: &'a ast::Term,
    formals: [&'a str; 2],
    returns_nat: bool,
}

impl GuardCall<'_> {
    fn slot(&self, t: &ast::Term) -> Option<usize> {
        let ast::Term::Var(p) = t else { return None };
        if !p.quals.is_empty() {
            return None;
        }
        self.formals.iter().position(|&n| n == p.name.text)
    }
}

impl Checker {
    fn guard_call<'a, 'b>(
        &'a self,
        module: &str,
        t: &'b ast::Term,
        shadowed: impl Fn(&str) -> bool,
    ) -> Option<(GuardCall<'a>, &'b [ast::Term])> {
        let ast::Term::App(head, args, _) = t else {
            return None;
        };
        if args.len() != 2 {
            return None;
        }
        let ast::Term::Var(p) = head.as_ref() else {
            return None;
        };
        if p.quals.is_empty() && shadowed(&p.name.text) {
            return None;
        }
        let v = self.resolve_call_head(module, &p.quals, &p.name)?;
        if v.module != module || !matches!(v.kind, ValueKind::TopFn) {
            return None;
        }
        let defs = self.top_eqs_by_module.get(module)?;
        let [pos] = defs.groups.get(*defs.by_name.get(&v.name)?)?.as_slice() else {
            return None;
        };
        let eq = &self.top_eqs[*pos].2;
        let [ast::Pat::Var(x, _), ast::Pat::Var(y, _)] = eq.pats.as_slice() else {
            return None;
        };
        if eq.guard.is_some() || !eq.locals.is_empty() || x.text == y.text {
            return None;
        }
        let mut ty = &v.scheme.ty;
        while let Ty::Fun(_, _, _, cod) | Ty::Pi { cod, .. } = ty {
            ty = cod;
        }
        Some((
            GuardCall {
                body: &eq.body,
                formals: [&x.text, &y.text],
                returns_nat: matches!(ty, Ty::Nat),
            },
            args,
        ))
    }

    /// Return (buffer, cursor) when a true result entails cursor < len buffer.
    /// No recursive unfolding. In the accessor's out-of-bounds arm the
    /// comparison must be false, independently of its in-bounds behavior.
    fn necessary_cursor<'a>(
        &self,
        module: &str,
        t: &'a ast::Term,
        locals: &HashSet<String>,
    ) -> Option<(&'a ast::Term, &'a ast::Term)> {
        let ast::Term::App(_, args, _) = t else {
            return None;
        };
        if args.len() != 2
            || !args.iter().all(|arg| {
                matches!(arg,
            ast::Term::Var(p) if p.quals.is_empty() && locals.contains(&p.name.text))
            })
        {
            return None;
        }
        let (predicate, args) = self.guard_call(module, t, |name| locals.contains(name))?;
        // Fixity resolution has already lowered infix comparisons to applications.
        let vocab = |head: &ast::Term, scope: &GuardCall<'_>| {
            let ast::Term::Var(p) = head else { return None };
            if p.quals.is_empty() && scope.formals.contains(&p.name.text.as_str()) {
                return None;
            }
            self.termination_vocab(module, &p.quals, &p.name, Some(p.span()))
        };
        let comparison = |term: &ast::Term| {
            let ast::Term::App(op, terms, _) = term else {
                return None;
            };
            let [call, ast::Term::Int(limit, _)] = terms.as_slice() else {
                return None;
            };
            let (accessor, actuals) =
                self.guard_call(module, call, |n| predicate.formals.contains(&n))?;
            if !accessor.returns_nat {
                return None;
            }
            let ast::Term::If { cond, els, .. } = accessor.body else {
                return None;
            };
            let ast::Term::Int(default, _) = els.as_ref() else {
                return None;
            };
            let (x, y) = (default.parse::<i64>().ok()?, limit.parse::<i64>().ok()?);
            let possible = match vocab(op, &predicate)? {
                "<" => x < y,
                "<=" => x <= y,
                ">" => x > y,
                ">=" => x >= y,
                "==" => x == y,
                "/=" => x != y,
                _ => return None,
            };
            if possible {
                return None;
            }
            let ast::Term::App(lt, sides, _) = cond.as_ref() else {
                return None;
            };
            let [i, ast::Term::App(len, bs, _)] = sides.as_slice() else {
                return None;
            };
            let [b] = bs.as_slice() else { return None };
            if vocab(lt, &accessor)? != "<" || vocab(len, &accessor)? != "data/bytes.len" {
                return None;
            }
            let project = |arg| predicate.slot(&actuals[accessor.slot(arg)?]);
            Some((&args[project(b)?], &args[project(i)?]))
        };
        let mut pending = vec![predicate.body];
        while let Some(term) = pending.pop() {
            if let ast::Term::If {
                cond, then, els, ..
            } = term
            {
                // Short-circuit conjunction. A true disjunction says nothing
                // about either operand in isolation.
                if matches!(els.as_ref(), ast::Term::Con(c) if c.segments.last().is_some_and(|s| s.text == "False"))
                {
                    pending.push(then);
                    pending.push(cond);
                }
            } else if let Some(pair) = comparison(term) {
                return Some(pair);
            }
        }
        None
    }
}
