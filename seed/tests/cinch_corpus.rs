//! Runs every program in `tests/cinch/` that has an `-- expect:` line:
//!
//! - `-- expect: check` must check.
//! - `-- expect: refuse "a" "b"` must be refused, with each quoted string in
//!   the diagnostics.
//! - `-- expect: run 3` must build, run and exit with 3. To import other files
//!   of its suite, list a path for each: `-- modules: data/a.cinch b.cinch`
//!   provides the suite's `a.cinch` as module `data/a`, and `b.cinch` as `b`.
//!
//! If a case fails on Stage 3 or on the seed and you cannot fix that now, add
//! `-- expect-broken: stage3` or `-- expect-broken: seed`, with a comment above
//! it that says why. The case still runs, but cannot fail the test on that
//! compiler. Each run lists the marked cases that pass, so that someone can
//! remove their marks.
//!
//! The Rust seed is the default. For Stage 3, use
//! `tooling/run-stage-targets.sh --stage 3 --out DIR cinch_corpus`, which
//! writes the results to `DIR/cinch_corpus.log`. To run a single case, set
//! `CORPUS_CASE` to its absolute path. The test then fails if the case does,
//! even if it is marked.

mod common;
#[path = "common/corpus_expect.rs"]
mod corpus_expect;

use common::external_frontend;
use common::source_frontend::{check_sources, run_source};
use corpus_expect::{cases, parse_case, Expect};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Mutex;

/// Has no `CINCH_` prefix because the seed keys its base-library cache on every
/// `CINCH_*` variable, and would rebuild the base for each case.
const CASE_ENV: &str = "CORPUS_CASE";
const CORPUS_TEST: &str = "corpus_cases_hold_under_the_selected_frontend";

fn judge(expect: &Expect, text: &str, suite: &str) -> Result<(), String> {
    match expect {
        Expect::Check => check_sources(text, "Main.cinch").map_err(|e| format!("refused: {e}")),
        Expect::Run(code) => match run_case(suite, text) {
            Ok(got) if got == *code => Ok(()),
            Ok(got) => Err(format!("ran and exited with {got}")),
            Err(e) => Err(format!("refused: {e}")),
        },
        Expect::Refuse(needles) => match check_sources(text, "Main.cinch") {
            Ok(()) => Err("checked instead of being refused".into()),
            Err(message) => match needles.iter().find(|needle| !message.contains(needle.as_str())) {
                Some(missing) => Err(format!("diagnostics lack {missing:?}: {message}")),
                None => Ok(()),
            },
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

/// Runs a case in a child process, so that a stack overflow of the seed ends
/// only that case. Returns what went wrong, if anything.
fn run_isolated(exe: &Path, path: &Path) -> Option<String> {
    let output = Command::new(exe)
        .args(["--exact", CORPUS_TEST, "--nocapture", "--test-threads=1"])
        .env(CASE_ENV, path)
        .stdin(Stdio::null())
        .output()
        .unwrap_or_else(|e| panic!("spawn corpus case {}: {e}", path.display()));
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    // If no test is named `CORPUS_TEST`, the child runs nothing and succeeds.
    if output.status.success() && stdout.contains("1 passed") {
        return None;
    }
    if output.status.code().is_none() {
        return Some(format!("ended by {}: {}", output.status, stderr.trim()));
    }
    // The child panics with the reason.
    let reason = stderr
        .rsplit_once(" panicked at ")
        .and_then(|(_, panic)| panic.split_once('\n'))
        .map(|(_, message)| message.split("\nnote: run with").next().unwrap_or(message))
        .unwrap_or(&stderr);
    Some(reason.trim().replace('\n', "\n    "))
}

#[test]
fn corpus_cases_hold_under_the_selected_frontend() {
    if let Some(case) = std::env::var_os(CASE_ENV) {
        return run_one_case(Path::new(&case));
    }
    let compiler = match external_frontend::configured().expect("selected compiler") {
        Some(_) => "stage3",
        None => "seed",
    };
    let root = common::cinch_corpus::root();
    let mut selected = Vec::new();
    let mut failures = Vec::new();
    for path in cases(&root) {
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        match parse_case(&text) {
            Ok(Some(case)) => selected.push((path, case.broken_on.iter().any(|name| name == compiler))),
            Ok(None) => {}
            Err(e) => failures.push(format!("{}: {e}", case_name(&root, &path))),
        }
    }
    let total = selected.len() + failures.len();
    let marked = selected.iter().filter(|(_, broken)| *broken).count();
    assert!(!selected.is_empty(), "no `-- expect:` cases under {}", root.display());

    let exe = std::env::current_exe().expect("corpus test binary");
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get()).min(8);
    let next = Mutex::new(selected.iter());
    let failures = Mutex::new(failures);
    let repaired = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| loop {
                let Some((path, broken)) = next.lock().expect("case queue").next() else { break };
                let name = case_name(&root, path);
                match (run_isolated(&exe, path), broken) {
                    (Some(reason), false) => failures.lock().expect("failures").push(format!("{name}: {reason}")),
                    (None, true) => repaired.lock().expect("repaired cases").push(name),
                    _ => {}
                }
            });
        }
    });

    let mut repaired = repaired.into_inner().expect("repaired cases");
    repaired.sort();
    let mut summary = format!("\n{marked} of {total} corpus cases are marked as broken on {compiler}.\n");
    if !repaired.is_empty() {
        summary += &format!(
            "These pass now, so you can remove their `-- expect-broken: {compiler}` line and its comment:\n{}\n",
            repaired.join("\n")
        );
    }
    // The test harness hides the output of `eprint!` if the test passes.
    std::io::stderr().write_all(summary.as_bytes()).expect("print the summary");

    let mut failures = failures.into_inner().expect("failures");
    failures.sort();
    assert!(
        failures.is_empty(),
        "{} of {total} corpus cases failed on {compiler}:\n{}\n\
         Fix them, or add `-- expect-broken: {compiler}` below the `-- expect:` line, \
         with a comment above it that says why.",
        failures.len(),
        failures.join("\n")
    );
}

fn case_name(root: &Path, path: &Path) -> String {
    path.strip_prefix(root).unwrap_or(path).display().to_string()
}

fn run_one_case(path: &Path) {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let case = parse_case(&text)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .unwrap_or_else(|| panic!("{}: no `-- expect:` line", path.display()));
    let suite = path.parent().unwrap().file_name().unwrap().to_str().unwrap();
    if let Err(e) = judge(&case.expect, &text, suite) {
        panic!("{e}");
    }
}
