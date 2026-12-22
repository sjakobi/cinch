//! Parses the `-- expect:` lines of the Cinch corpus. Two tests share this:
//! `cinch_corpus.rs` runs the programs, and `stage_targets_tests.rs` in
//! `tools/cinch-bootstrap`, which CI runs, rejects malformed lines.

use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq)]
pub enum Expect {
    Check,
    Refuse(Vec<String>),
    Run(i32),
}

pub fn parse_expect(text: &str) -> Result<Option<Expect>, String> {
    let directives: Vec<&str> = text
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("--")?.trim_start().strip_prefix("expect:"))
        .collect();
    let line = match directives.as_slice() {
        [] => return Ok(None),
        [one] => one.trim(),
        _ => return Err("more than one `-- expect:` line".into()),
    };
    if has_placeholder(text) {
        return Err("a file with `{{name}}` placeholders cannot have an `-- expect:` line".into());
    }
    if line == "check" {
        return Ok(Some(Expect::Check));
    }
    if let Some(rest) = line.strip_prefix("run ") {
        let code = rest.trim().parse().map_err(|e| format!("run exit code {rest:?}: {e}"))?;
        return Ok(Some(Expect::Run(code)));
    }
    if let Some(rest) = line.strip_prefix("refuse ") {
        let mut needles = Vec::new();
        let mut rest = rest.trim();
        while !rest.is_empty() {
            let quoted = rest.strip_prefix('"').and_then(|text| text.split_once('"'));
            let Some((needle, tail)) = quoted.filter(|(needle, _)| !needle.is_empty()) else {
                return Err("`refuse` takes one or more non-empty quoted strings".into());
            };
            needles.push(needle.to_owned());
            rest = tail.trim_start();
        }
        return Ok(Some(Expect::Refuse(needles)));
    }
    Err(format!("unknown expectation {line:?}"))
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

    #[test]
    fn directives_parse() {
        assert_eq!(parse_expect("main = 0\n").unwrap(), None);
        assert_eq!(parse_expect("-- expect: check\n").unwrap(), Some(Expect::Check));
        assert_eq!(parse_expect("-- expect: run 3\n").unwrap(), Some(Expect::Run(3)));
        assert_eq!(
            parse_expect("-- expect: refuse \"a b\" \"c\"\n").unwrap(),
            Some(Expect::Refuse(vec!["a b".into(), "c".into()]))
        );
        assert_eq!(parse_expect("main = {{value}}\n").unwrap(), None);
        assert!(parse_expect("-- expect: skip\n").is_err());
        assert!(parse_expect("-- expect: run x\n").is_err());
        assert!(parse_expect("--expect: skip\n").is_err());
        for refuse in ["refuse", "refuse \"\"", "refuse \"a", "refuse a", "refused \"a\""] {
            assert!(parse_expect(&format!("-- expect: {refuse}\n")).is_err(), "{refuse}");
        }
        assert!(parse_expect("-- expect: check\n-- expect: run 0\n").is_err());
        assert!(parse_expect("-- expect: run 0\nmain = {{value}}\n").is_err());
    }
}
