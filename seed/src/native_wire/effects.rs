// Canonical replay over the exact exported declaration.
// Changing spans or local names does not change the public contract.
use super::{array, parts, raw, text, J};
use crate::interface::ValueExport;
use std::collections::BTreeMap;

const LEGACY: &str = "cinch/invocation/1";

fn var(t: &J) -> Option<&str> {
    let ("EVar", [v]) = parts(t).ok()? else {
        return None;
    };
    text(v).ok()
}

fn rule(decl: &J) -> Option<(String, String)> {
    let ("DFun", [name, clauses]) = parts(decl).ok()? else {
        return None;
    };
    let symbol = raw(text(name).ok()?).ok()?;
    let [clause] = array(clauses).ok()? else {
        return None;
    };
    let [pats, body] = array(clause).ok()? else {
        return None;
    };
    let [a, b] = array(pats).ok()? else {
        return None;
    };
    let ("PVar", [J::Str(f)]) = parts(a).ok()? else {
        return None;
    };
    let ("PVar", [J::Str(xs)]) = parts(b).ok()? else {
        return None;
    };
    if f == xs || f.is_empty() || xs.is_empty() {
        return None;
    }
    if var(body) == Some(xs) {
        return Some((symbol, "unused".into()));
    }
    Some((symbol, forwarding(body, f, xs)?))
}

fn forwarding(body: &J, f: &str, xs: &str) -> Option<String> {
    let ("EApp", [partial, last]) = parts(body).ok()? else {
        return None;
    };
    if var(last)? != xs {
        return None;
    }
    let ("EApp", [start, seed]) = parts(partial).ok()? else {
        return None;
    };
    if let Some(head) = var(start) {
        if var(seed)? == f && head != f && head != xs {
            return raw(head).ok();
        }
        return None;
    }
    let ("EApp", [head, cb]) = parts(start).ok()? else {
        return None;
    };
    let ("ELitInt", [J::Str(lit)]) = parts(seed).ok()? else {
        return None;
    };
    (lit == "0" && var(cb)? == f && raw(var(head)?).ok()? == "data/list.foldl")
        .then(|| "foldl".into())
}

fn legacy_section(native: &J, values: &[ValueExport]) -> Option<J> {
    let J::Obj(fields) = native else { return None };
    let defs: BTreeMap<_, _> = array(fields.get("declarations")?)
        .ok()?
        .iter()
        .filter_map(rule)
        .collect();
    let mut rows = vec![J::Str(LEGACY.into())];
    let mut sorted: Vec<_> = values.iter().collect();
    sorted.sort_by_key(|v| &v.name);
    for v in sorted {
        if v.arity != 2 || v.resolved.is_none() {
            continue;
        }
        if let Some(claim) = defs.get(&v.symbol).filter(|claim| **claim != v.symbol) {
            rows.push(J::Arr(vec![
                J::Str(v.symbol.clone()),
                J::Str(claim.clone()),
            ]));
        }
    }
    (rows.len() > 1).then_some(J::Arr(rows))
}

const VERSION: &str = "cinch/invocation/2";
const LIMIT: usize = 16;

fn arg(pos: usize) -> J {
    J::Arr(vec!["arg".into(), J::Num(pos as u64)])
}

fn apply(tag: &str, head: J, args: Vec<J>) -> J {
    J::Arr(vec![tag.into(), head, J::Arr(args)])
}

fn boolean_arms(arms: &J) -> Option<(&J, &J)> {
    // Stage 3 uses a linked EAlt spine and the seed an array of arms.
    let (a, x, b, y) = if let Ok(("EAlt", [a, x, more])) = parts(arms) {
        let ("EAlt", [b, y, end]) = parts(more).ok()? else {
            return None;
        };
        let ("EAltsEnd", []) = parts(end).ok()? else {
            return None;
        };
        (a, x, b, y)
    } else {
        let [first, second] = array(arms).ok()? else {
            return None;
        };
        let ("EAlt", [a, x]) = parts(first).ok()? else {
            return None;
        };
        let ("EAlt", [b, y]) = parts(second).ok()? else {
            return None;
        };
        (a, x, b, y)
    };
    fn boolean(pat: &J) -> Option<&str> {
        let ("PCon", [name, args]) = parts(pat).ok()? else {
            return None;
        };
        let ("PArgsEnd", []) = parts(args).ok()? else {
            return None;
        };
        text(name).ok()
    }
    match (boolean(a)?, boolean(b)?) {
        ("True", "False") => Some((x, y)),
        ("False", "True") => Some((y, x)),
        _ => None,
    }
}

// Use the same curried application depth as cinch/effect-contract.
// An unknown subexpression rejects the entire rule. In particular
// never drop a strict argument because it is hard to summarize.
fn expression(env: &[Option<&str>], mut term: &J, mut remaining: usize) -> Option<J> {
    let mut args = Vec::new();
    while let ("EApp", [f, x]) = parts(term).ok()? {
        remaining = remaining.checked_sub(1)?;
        args.push(expression(env, x, remaining)?);
        term = f;
    }
    remaining = remaining.checked_sub(1)?;
    args.reverse();
    if let Some(name) = var(term) {
        if let Some(pos) = env.iter().position(|&x| x == Some(name)) {
            return Some(if args.is_empty() {
                arg(pos)
            } else {
                apply("call", J::Num(pos as u64), args)
            });
        }
        if !args.is_empty() {
            return Some(apply("global", J::Str(raw(name).ok()?), args));
        }
    }
    if !args.is_empty() {
        return None;
    }
    let branch = |c: &J, t: &J, e: &J| {
        Some(J::Arr(vec![
            "if".into(),
            expression(env, c, remaining)?,
            expression(env, t, remaining)?,
            expression(env, e, remaining)?,
        ]))
    };
    match parts(term).ok()? {
        ("ELitInt", [J::Str(n)]) => Some(J::Arr(vec!["int".into(), n.as_str().into()])),
        ("ECon", [J::Str(c), rest])
            if matches!(c.as_str(), "True" | "False")
                && matches!(parts(rest), Ok(("EArgsEnd", []))) =>
        {
            Some(J::Arr(vec!["ctor".into(), c.as_str().into()]))
        }
        ("EIf", [c, t, e]) => branch(c, t, e),
        ("ECase", [c, arms]) => {
            let (t, e) = boolean_arms(arms)?;
            branch(c, t, e)
        }
        _ => None,
    }
}

fn contract(arity: usize, clause: &J) -> Option<J> {
    let [pats, body] = array(clause).ok()? else {
        return None;
    };
    let pats = array(pats).ok()?;
    if pats.len() != arity || !(1..=LIMIT).contains(&arity) {
        return None;
    }
    let mut env = Vec::with_capacity(arity);
    for pat in pats {
        if matches!(parts(pat), Ok(("PWild", []))) {
            env.push(None);
            continue;
        }
        let ("PVar", [name]) = parts(pat).ok()? else {
            return None;
        };
        let name = text(name).ok()?;
        if name.is_empty() || env.contains(&Some(name)) {
            return None;
        }
        env.push(Some(name));
    }
    Some(J::Arr(vec![
        J::Num(arity as u64),
        expression(&env, body, LIMIT)?,
    ]))
}

pub(crate) fn section(native: &J, values: &[ValueExport]) -> Option<J> {
    let J::Obj(fields) = native else { return None };
    let defs: BTreeMap<_, _> = array(fields.get("declarations")?)
        .ok()?
        .iter()
        .filter_map(|row| {
            let ("DFun", [name, clauses]) = parts(row).ok()? else {
                return None;
            };
            let [clause] = array(clauses).ok()? else {
                return None;
            };
            Some((text(name).ok()?, clause))
        })
        .collect();
    let mut rows = vec![J::Str(VERSION.into())];
    let mut sorted: Vec<_> = values.iter().collect();
    sorted.sort_by_key(|v| &v.name);
    for v in sorted {
        if v.resolved.is_none() || !(1..=LIMIT as u64).contains(&v.arity) {
            continue;
        }
        let name = crate::interface::interface_global(&v.symbol);
        if let Some(claim) = defs
            .get(name.as_str())
            .and_then(|clause| contract(v.arity as usize, clause))
        {
            rows.push(J::Arr(vec![J::Str(v.symbol.clone()), claim]));
        }
    }
    (rows.len() > 1).then_some(J::Arr(rows))
}

// Legacy claims were checked under the original grammar. Translate
// exactly what was certified, never the stronger v2 interpretation.
fn convert_rule(claim: &str) -> J {
    let expr = match claim {
        "unused" => arg(1),
        "foldl" => apply(
            "global",
            "data/list.foldl".into(),
            vec![arg(0), J::Arr(vec!["int".into(), "0".into()]), arg(1)],
        ),
        _ => apply("global", claim.into(), vec![arg(0), arg(1)]),
    };
    J::Arr(vec![J::Num(2), expr])
}

pub(crate) fn replay(
    exports: &BTreeMap<String, J>,
    values: &[ValueExport],
) -> Option<BTreeMap<String, J>> {
    let Some(doc) = exports.get("effect_refinements") else {
        return Some(BTreeMap::new());
    };
    let (version, claims) = array(doc).ok()?.split_first()?;
    let tag = text(version).ok()?;
    let expected = match tag {
        VERSION => section(exports.get("native_module")?, values)?,
        LEGACY => legacy_section(exports.get("native_module")?, values)?,
        _ => return Some(BTreeMap::new()),
    };
    if &expected != doc {
        return None;
    }
    claims
        .iter()
        .map(|row| {
            let [J::Str(name), claim] = array(row).ok()? else {
                return None;
            };
            Some((
                name.clone(),
                if tag == LEGACY {
                    convert_rule(text(claim).ok()?)
                } else {
                    claim.clone()
                },
            ))
        })
        .collect()
}
