//! Parses the `-- expect:` and `-- expect-broken:` lines of the Cinch corpus,
//! which `cinch_corpus.rs` explains. Two tests share this parser:
//! `cinch_corpus.rs` runs the programs, and `stage_targets_tests.rs` in
//! `tools/cinch-bootstrap`, which CI runs, rejects malformed lines.

use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq)]
pub enum Expect {
    Check,
    Refuse(Vec<String>),
    Run(i32),
}

#[derive(Debug, PartialEq)]
pub struct Case {
    pub expect: Expect,
    /// The compilers that the case is known to fail on.
    pub broken_on: Vec<String>,
}

pub fn parse_case(text: &str) -> Result<Option<Case>, String> {
    let broken_on = directives(text, "expect-broken:");
    let expect = match directives(text, "expect:").as_slice() {
        [] if broken_on.is_empty() => return Ok(None),
        [] => return Err("`-- expect-broken:` needs an `-- expect:` line".into()),
        [one] => parse_expect(one)?,
        _ => return Err("more than one `-- expect:` line".into()),
    };
    if has_placeholder(text) {
        return Err("a file with `{{name}}` placeholders cannot have an `-- expect:` line".into());
    }
    if let Some(other) = broken_on.iter().find(|name| !["seed", "stage3"].contains(name)) {
        return Err(format!("`-- expect-broken: {other}`: write only `seed` or `stage3`, and the reason in a comment above"));
    }
    Ok(Some(Case { expect, broken_on: broken_on.into_iter().map(String::from).collect() }))
}

fn directives<'a>(text: &'a str, name: &str) -> Vec<&'a str> {
    text.lines()
        .filter_map(|line| line.trim_start().strip_prefix("--")?.trim_start().strip_prefix(name))
        .map(str::trim)
        .collect()
}

fn parse_expect(line: &str) -> Result<Expect, String> {
    match line.split_once(' ').unwrap_or((line, "")) {
        ("check", "") => Ok(Expect::Check),
        ("refuse", needles) => Ok(Expect::Refuse(quoted(needles)?)),
        ("run", code) => {
            Ok(Expect::Run(code.trim().parse().map_err(|e| format!("run exit code {code:?}: {e}"))?))
        }
        _ => Err(format!("unknown expectation {line:?}")),
    }
}

/// Parses one or more non-empty quoted strings.
fn quoted(text: &str) -> Result<Vec<String>, String> {
    let mut strings = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() || strings.is_empty() {
        let parsed = rest.strip_prefix('"').and_then(|text| text.split_once('"'));
        let Some((string, tail)) = parsed.filter(|(string, _)| !string.is_empty()) else {
            return Err(format!("expected non-empty quoted strings, found {rest:?}"));
        };
        strings.push(string.to_owned());
        rest = tail.trim_start();
    }
    Ok(strings)
}

fn has_placeholder(text: &str) -> bool {
    text.split("{{").skip(1).any(|rest| {
        rest.split_once("}}").is_some_and(|(name, _)| {
            !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        })
    })
}

pub fn cases(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for suite in std::fs::read_dir(root).expect("corpus root").flatten() {
        if !suite.path().is_dir() {
            continue;
        }
        for case in std::fs::read_dir(suite.path()).expect("suite directory").flatten() {
            let path = case.path();
            if path.extension().is_some_and(|ext| ext == "cinch") {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expect(text: &str) -> Option<Expect> {
        parse_case(text).unwrap().map(|case| case.expect)
    }

    #[test]
    fn expectations_parse() {
        assert_eq!(expect("main = 0\n"), None);
        assert_eq!(expect("main = {{value}}\n"), None);
        assert_eq!(expect("-- expect: check\n"), Some(Expect::Check));
        assert_eq!(expect("-- expect: run 3\n"), Some(Expect::Run(3)));
        assert_eq!(
            expect("-- expect: refuse \"a b\" \"c\"\n"),
            Some(Expect::Refuse(vec!["a b".into(), "c".into()]))
        );
        for line in ["skip", "run x", "check 1", "refuse", "refuse \"\"", "refuse \"a", "refuse a", "refused \"a\""] {
            assert!(parse_case(&format!("-- expect: {line}\n")).is_err(), "{line}");
        }
        assert!(parse_case("--expect: skip\n").is_err());
        assert!(parse_case("-- expect: check\n-- expect: run 0\n").is_err());
        assert!(parse_case("-- expect: run 0\nmain = {{value}}\n").is_err());
    }

    #[test]
    fn known_failures_parse() {
        let case = parse_case("-- expect: run 0\n-- expect-broken: stage3\n-- expect-broken: seed\n");
        assert_eq!(case.unwrap().unwrap().broken_on, ["stage3", "seed"]);
        for line in ["", "stage2", "stage3 run 1"] {
            assert!(parse_case(&format!("-- expect: run 0\n-- expect-broken: {line}\n")).is_err(), "{line}");
        }
        assert!(parse_case("-- expect-broken: stage3\n").is_err());
    }
}
