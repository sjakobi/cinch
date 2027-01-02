//! Exact arity inside an open callback set.
mod common;

use common::cinch_corpus::{project_files, source};
use std::process::Command;

#[path = "common/separate_provider.rs"]
mod separate_provider;

fn run(case: &str, renamed: bool, output: &[u8]) -> (String, usize) {
    let files = project_files("arity_dispatch", source("arity_dispatch", case));
    let inputs: Vec<_> = files
        .iter()
        .map(|(name, text)| {
            let code = if renamed {
                text.replace("binary", "append-digit")
                    .replace("factory", "make-step")
                    .replace("through", "invoke")
                    .replace("trial", "evaluate")
            } else {
                text.to_string()
            };
            (*name, code)
        })
        .collect();
    let refs: Vec<_> = inputs.iter().map(|(p, s)| (*p, s.as_str())).collect();
    let dir = common::project("arity_dispatch", &refs);
    let exe = dir.join("program");
    separate_provider::build(&dir, "fixture/bridge.cinch");
    let out = Command::new(&exe)
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_RC_DEBUG", "1")
        .env("CINCH_ALLOC_STATS", "1")
        .output()
        .unwrap();
    let log = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success() && log.contains("leaked=0"),
        "{case}: {log}"
    );
    assert_eq!(out.stdout, output, "{case}");
    let count = log
        .split_once("header-blocks=")
        .unwrap()
        .1
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap();
    let ir = std::fs::read_to_string(exe.with_extension("ll")).unwrap();
    common::cleanup(&dir);
    (ir, count)
}

fn worker<'a>(ir: &'a str, name: &str) -> &'a str {
    ir.split("\ndefine ")
        .skip(1)
        .find(|body| body.lines().next().unwrap().contains(name))
        .unwrap_or_else(|| panic!("missing {name}"))
        .split_once("\n}")
        .unwrap()
        .0
}

#[test]
fn guarded_binary() {
    for renamed in [false, true] {
        let (actual, blocks) = run("dispatch", renamed, b"abcabc");
        let (manual, expected) = run("manual", renamed, b"abcabc");
        eprintln!("renamed={renamed} blocks={blocks} manual={expected}");
        if common::external_frontend::configured().unwrap().is_none() {
            continue;
        }
        let name = if renamed { ".evaluate\"" } else { ".trial\"" };
        let body = worker(&actual, name);
        let reference = worker(&manual, name);
        assert!(body.contains("%cloeq") && body.contains("%clonf"), "{body}");
        assert_eq!(body.matches("@__apply").count(), 1, "{body}");
        assert_eq!(reference.matches("@__apply").count(), 1, "{reference}");
        let guard = body.split_once("%clob").unwrap().1;
        let miss_label = guard
            .lines()
            .find(|line| line.contains("br i1"))
            .unwrap()
            .rsplit_once("label %")
            .unwrap()
            .1
            .split(',')
            .next()
            .unwrap();
        let (hit, miss) = body.split_once(&format!("\n{miss_label}:")).unwrap();
        let entry = if renamed {
            ".append$2ddigit"
        } else {
            ".binary"
        };
        assert!(
            hit.lines().any(|line| {
                (line.contains("call i64") || line.contains("call fastcc i64"))
                    && line.contains(entry)
            }) || hit.contains("@cinch_nat_mul"),
            "{hit}"
        );
        assert!(!hit.contains("%argv") && !hit.contains("@__apply"), "{hit}");
        assert!(miss.contains("@__apply"), "{miss}");
        assert_eq!(blocks, expected);
    }
}

#[test]
fn partial_application_through_a_returned_parameter() {
    let provider = source("arity_dispatch", "relay");
    let client = source("arity_dispatch", "returned_parameter");
    assert_eq!(common::run_package_client("relay", provider, client), 42);
}
