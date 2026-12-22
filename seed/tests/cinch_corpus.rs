//! Runs every program in `tests/cinch/` that has an `-- expect:` line:
//!
//! - `-- expect: check` must check.
//! - `-- expect: refuse "a" "b"` must be refused, with each quoted string in
//!   the diagnostics.
//! - `-- expect: run 3` must build, run and exit with 3. To import other files
//!   of its suite, list a path for each: `-- modules: data/a.cinch b.cinch`
//!   provides the suite's `a.cinch` as module `data/a`, and `b.cinch` as `b`.
//!
//! The Rust seed is the default. For Stage 3, use
//! `tooling/run-stage-targets.sh --stage 3 --out DIR cinch_corpus`, which
//! lists the failures in `DIR/cinch_corpus.log`. To run a single case, set
//! `CORPUS_CASE` to its absolute path.

mod common;
#[path = "common/corpus_expect.rs"]
mod corpus_expect;

use common::source_frontend::{check_sources, run_source};
use corpus_expect::{cases, parse_expect, Expect};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Mutex;

/// Has no `CINCH_` prefix because the seed keys its base-library cache on every
/// `CINCH_*` variable, and would rebuild the base for each case.
const CASE_ENV: &str = "CORPUS_CASE";
const CORPUS_TEST: &str = "corpus_cases_hold_under_the_selected_frontend";

fn judge(expect: &Expect, text: &str, suite: &str) -> Result<(), String> {
    match expect {
        Expect::Check => check_sources(text, "Main.cinch")
            .map_err(|e| format!("expected to check: {e}")),
        Expect::Refuse(needles) => match check_sources(text, "Main.cinch") {
            Ok(()) => Err("expected a refusal, but it checked".into()),
            Err(message) => match needles.iter().find(|n| !message.contains(n.as_str())) {
                Some(missing) => Err(format!("diagnostics {message:?} lack {missing:?}")),
                None => Ok(()),
            },
        },
        Expect::Run(code) => match run_case(suite, text) {
            Ok(got) if got == *code => Ok(()),
            Ok(got) => Err(format!("exit {got}, expected {code}")),
            Err(e) => Err(format!("expected to run: {e}")),
        },
    }
}

fn run_case(suite: &str, text: &str) -> Result<i32, String> {
    let files = common::cinch_corpus::project_files(suite, text);
    if files.len() == 1 {
        return run_source(text);
    }
    common::source_frontend::run_project_ir_at_scope(&files, true).map(|(exit, _, _)| exit)
}

/// Runs a case in a child process, so that a compiler abort ends only that
/// case. Returns what went wrong, if anything.
fn run_isolated(exe: &Path, case: &Path) -> Option<String> {
    let output = Command::new(exe)
        .args(["--exact", CORPUS_TEST, "--nocapture", "--test-threads=1"])
        .env(CASE_ENV, case)
        .stdin(Stdio::null())
        .output()
        .unwrap_or_else(|e| panic!("spawn corpus case {}: {e}", case.display()));
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    // If no test is named `CORPUS_TEST`, the child runs nothing and succeeds.
    if output.status.success() && stdout.contains("1 passed") {
        return None;
    }
    let Some(code) = output.status.code() else {
        return Some(format!("aborted: {}", output.status));
    };
    let reason = stdout
        .lines()
        .chain(stderr.lines())
        .rev()
        .find(|line| !line.trim().is_empty() && !line.contains("note: run with"))
        .unwrap_or("no output");
    Some(format!("exit {code}: {reason}"))
}

#[test]
fn corpus_cases_hold_under_the_selected_frontend() {
    if let Some(case) = std::env::var_os(CASE_ENV) {
        return run_one_case(Path::new(&case));
    }
    let root = common::cinch_corpus::root();
    let mut selected = Vec::new();
    let mut failures = Vec::new();
    for path in cases(&root) {
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        match parse_expect(&text) {
            Ok(Some(_)) => selected.push(path),
            Ok(None) => {}
            Err(e) => failures.push(format!("{}: {e}", case_name(&root, &path))),
        }
    }
    let total = selected.len() + failures.len();
    assert!(!selected.is_empty(), "no `-- expect:` cases under {}", root.display());

    let exe = std::env::current_exe().expect("corpus test binary");
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get()).min(8);
    let next = Mutex::new(selected.iter());
    let failures = Mutex::new(failures);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| loop {
                let Some(path) = next.lock().expect("case queue").next() else { break };
                if let Some(outcome) = run_isolated(&exe, path) {
                    let name = case_name(&root, path);
                    failures.lock().expect("failures").push(format!("{name}: {outcome}"));
                }
            });
        }
    });
    let mut failures = failures.into_inner().expect("failures");
    failures.sort();
    assert!(
        failures.is_empty(),
        "{} of {} corpus cases failed:\n{}",
        failures.len(),
        total,
        failures.join("\n")
    );
}

fn case_name(root: &Path, path: &Path) -> String {
    path.strip_prefix(root).unwrap_or(path).display().to_string()
}

fn run_one_case(path: &Path) {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let expect = parse_expect(&text)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .unwrap_or_else(|| panic!("{}: no `-- expect:` line", path.display()));
    let suite = path.parent().unwrap().file_name().unwrap().to_str().unwrap();
    if let Err(e) = judge(&expect, &text, suite) {
        panic!("{e}");
    }
}
