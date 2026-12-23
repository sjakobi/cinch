//! P21 acceptance: the REPL driven through its API (not a pty):
//! definitions and expressions with session state across inputs, the
//! session commands, `:load`/`:reload` of a multi-file project,
//! multi-line continuation, spanned errors, and completion over the
//! session's and the prelude's names.

use common::stage3_cli::stage3_compiler;
use std::io::{BufRead, BufReader, Cursor, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

#[derive(Clone, Debug, PartialEq, Eq)]
enum ReplOutcome {
    Output(String),
    Incomplete,
    Quit,
}

struct Repl {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl Repl {
    fn with_root(root: impl Into<PathBuf>) -> Self {
        let mut child = Command::new(stage3_compiler())
            .args(["repl", "--protocol"])
            .current_dir(root.into())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn stage3 repl --protocol");
        let stdin = child.stdin.take().expect("repl stdin");
        let stdout = BufReader::new(child.stdout.take().expect("repl stdout"));
        Self { child, stdin, stdout }
    }

    fn with_compiler(root: impl Into<PathBuf>, compiler: PathBuf) -> Self {
        let mut child = Command::new(stage3_compiler())
            .args(["repl", "--protocol", "--compiler"])
            .arg(&compiler)
            .current_dir(root.into())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn stage3 repl --protocol --compiler");
        let stdin = child.stdin.take().expect("repl stdin");
        let stdout = BufReader::new(child.stdout.take().expect("repl stdout"));
        Self { child, stdin, stdout }
    }

    fn rpc(&mut self, req: cinch::json_util::Json) -> cinch::json_util::Json {
        let payload = req.to_text();
        writeln!(self.stdin, "{payload}").expect("write repl protocol line");
        self.stdin.flush().expect("flush repl protocol line");
        let mut out = String::new();
        let n = self.stdout.read_line(&mut out).expect("read repl protocol line");
        assert!(n > 0, "repl protocol closed unexpectedly for {payload}");
        cinch::json_util::parse_json(out.trim_end_matches(['\r', '\n']))
            .unwrap_or_else(|e| panic!("bad repl protocol JSON `{out}`: {e}"))
    }

    fn eval(&mut self, line: &str) -> ReplOutcome {
        use cinch::json_util::Json;
        let resp = self.rpc(Json::obj(vec![
            ("op", Json::Str("eval".to_string())),
            ("line", Json::Str(line.to_string())),
        ]));
        match resp.get("kind").and_then(Json::as_str) {
            Some("quit") => ReplOutcome::Quit,
            Some("incomplete") => ReplOutcome::Incomplete,
            Some("output") => ReplOutcome::Output(
                resp.get("text").and_then(Json::as_str).unwrap_or("").to_string(),
            ),
            other => panic!("unexpected repl protocol kind {other:?}: {resp:?}"),
        }
    }

    fn complete(&mut self, prefix: &str) -> Vec<String> {
        use cinch::json_util::Json;
        let resp = self.rpc(Json::obj(vec![
            ("op", Json::Str("complete".to_string())),
            ("prefix", Json::Str(prefix.to_string())),
        ]));
        resp.get("items")
            .and_then(|v| match v {
                Json::Arr(xs) => Some(
                    xs.iter()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect(),
                ),
                _ => None,
            })
            .unwrap_or_default()
    }

    fn history(&mut self) -> Vec<String> {
        use cinch::json_util::Json;
        let resp = self.rpc(Json::obj(vec![("op", Json::Str("history".to_string()))]));
        resp.get("items")
            .and_then(|v| match v {
                Json::Arr(xs) => Some(
                    xs.iter()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect(),
                ),
                _ => None,
            })
            .unwrap_or_default()
    }
}

impl Drop for Repl {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn run_with_root(
    root: impl Into<PathBuf>,
    input: &mut dyn std::io::Read,
    output: &mut dyn Write,
    _interactive: bool,
) -> std::io::Result<()> {
    let mut text = String::new();
    input.read_to_string(&mut text)?;
    let mut child = Command::new(stage3_compiler())
        .args(["repl", "--plain"])
        .current_dir(root.into())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(text.as_bytes())?;
    }
    let out = child.wait_with_output()?;
    output.write_all(&out.stdout)?;
    Ok(())
}

fn out(r: ReplOutcome) -> String {
    match r {
        ReplOutcome::Output(s) => s,
        ReplOutcome::Incomplete => panic!("the input was unexpectedly incomplete"),
        ReplOutcome::Quit => panic!("the input unexpectedly quit"),
    }
}

mod common;

#[test]
fn definition_and_expression_evaluation_persist_across_inputs() {
    let mut repl = Repl::with_root(std::env::temp_dir());
    // A signature waits for its defining equation.
    let noted = out(repl.eval("x: Int"));
    assert!(noted.contains("noted x"), "{noted}");
    let defined = out(repl.eval("x = 5"));
    assert!(defined.contains("defined x"), "{defined}");
    assert!(defined.contains("Int"), "{defined}");
    // The session state persists: x is visible in later inputs.
    let sum = out(repl.eval("x + 2"));
    assert!(sum.contains("7"), "{sum}");
    assert!(sum.contains("Int"), "{sum}");
    // A second definition reads the first, and both persist.
    let d2 = out(repl.eval("y = x * 2"));
    assert!(d2.contains("defined y"), "{d2}");
    let both = out(repl.eval("y + x"));
    assert!(both.contains("15"), "{both}");
    // Definitions can also state their type in one block.
    let one = out(repl.eval(common::cinch_corpus::source("repl", "definition_and_expression_evaluation_persist_across_inputs")));
    assert!(one.contains("defined z"), "{one}");
    assert!(out(repl.eval("z * y")).contains("30"));
}

#[test]
fn type_kind_and_browse_outputs() {
    let mut repl = Repl::with_root(std::env::temp_dir());
    repl.eval("x: Int");
    repl.eval("x = 7");
    // `:type` reports the inferred scheme of an expression.
    let t = out(repl.eval(":type x"));
    assert_eq!(t, "Int");
    let t2 = out(repl.eval(":type x + 1"));
    assert!(t2.contains("Int"), "{t2}");
    // `:kind` reports a type constructor's kind.
    let k = out(repl.eval(":kind List"));
    assert!(k.contains("List"), "{k}");
    assert!(k.contains("Type -> Type"), "{k}");
    // `:browse` lists the session's names with their schemes.
    let b = out(repl.eval(":browse"));
    assert!(b.contains("x: Int"), "{b}");
}

#[test]
fn load_and_reload_a_multi_file_project() {
    let dir = std::env::temp_dir().join(format!("cinch-repl-load-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    std::fs::write(
        dir.join("Util.cinch"),
        common::cinch_corpus::source("repl", "load_and_reload_a_multi_file_project"),
    )
    .expect("Util.cinch");
    std::fs::write(
        dir.join("Main.cinch"),
        common::cinch_corpus::source("repl", "load_and_reload_a_multi_file_project_2"),
    )
    .expect("Main.cinch");
    let mut repl = Repl::with_root(std::env::temp_dir());
    let loaded = out(repl.eval(&format!(":load {}", dir.join("Main.cinch").display())));
    assert!(loaded.contains("loaded"), "{loaded}");
    assert!(loaded.contains("rechecked Util"), "{loaded}");
    assert!(loaded.contains("rechecked Main"), "{loaded}");
    // No absolute path ever reaches the output.
    if let Some(abs) = dir.to_str() {
        assert!(!loaded.contains(abs), "{loaded}");
    }
    // The project's names resolve inside the session.
    let e = out(repl.eval("quad 21"));
    assert!(e.contains("84"), "{e}");
    assert!(e.contains("Int"), "{e}");
    // `:reload` re-reads the sources and rechecks the project.
    let reloaded = out(repl.eval(":reload"));
    assert!(reloaded.contains("rechecked Util"), "{reloaded}");
    assert!(reloaded.contains("rechecked Main"), "{reloaded}");
    assert!(out(repl.eval("double 4")).contains("8"));

    // A broken revision keeps the previous checked session.
    std::fs::write(
        dir.join("Util.cinch"),
        common::cinch_corpus::source("repl", "load_and_reload_a_multi_file_project_3"),
    )
    .expect("broken Util.cinch");
    let failed = out(repl.eval(":reload"));
    assert!(failed.contains("reload failed"), "{failed}");
    assert!(failed.contains("previous checked session"), "{failed}");
    assert!(out(repl.eval("quad 21")).contains("84"));

    // A missing source is also a failed reload, not a silent stale mix.
    std::fs::remove_file(dir.join("Util.cinch")).expect("remove Util.cinch");
    let missing = out(repl.eval(":reload"));
    assert!(missing.contains("reload failed"), "{missing}");
    assert!(out(repl.eval("quad 21")).contains("84"));

    // Repair the source and reload it normally.
    std::fs::write(
        dir.join("Util.cinch"),
        common::cinch_corpus::source("repl", "load_and_reload_a_multi_file_project_4"),
    )
    .expect("restored Util.cinch");
    let repaired = out(repl.eval(":reload"));
    assert!(repaired.contains("rechecked Util"), "{repaired}");
    assert!(out(repl.eval("quad 21")).contains("84"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn multi_line_input_continues_until_the_block_closes() {
    let mut repl = Repl::with_root(std::env::temp_dir());
    // A trailing `then` waits for the rest of the expression.
    assert_eq!(repl.eval("y = if True then"), ReplOutcome::Incomplete);
    let d = out(repl.eval("  1 else 2"));
    assert!(d.contains("defined y"), "{d}");
    assert!(out(repl.eval("y")).contains("1"));
    // An open delimiter waits for its close.
    assert_eq!(repl.eval("w = (1 +"), ReplOutcome::Incomplete);
    let d = out(repl.eval("  2) * 3"));
    assert!(d.contains("defined w"), "{d}");
    assert!(out(repl.eval("w")).contains("9"));
    // A data declaration stays open until the blank line.
    assert_eq!(repl.eval(common::cinch_corpus::source("repl", "multi_line_input_continues_until_the_block_closes")), ReplOutcome::Incomplete);
    assert_eq!(repl.eval("  | Red"), ReplOutcome::Incomplete);
    let d = out(repl.eval(""));
    assert!(d.contains("defined Red"), "{d}");
}

#[test]
fn an_error_shows_its_source_span() {
    let mut repl = Repl::with_root(std::env::temp_dir());
    // A scope error in an expression: the span is in the input's own
    // coordinates, with the offending line and a caret.
    let e = out(repl.eval("zzz"));
    assert!(e.contains("error"), "{e}");
    assert!(e.contains("at 1:1"), "{e}");
    assert!(e.contains("zzz"), "{e}");
    // A type error in a definition maps back to the failing input.
    repl.eval("x: Int");
    let t = out(repl.eval("x = True"));
    assert!(t.contains("error"), "{t}");
    assert!(t.contains("at 1:"), "{t}");
    // The session rolled the failure back and stays usable.
    assert!(out(repl.eval("x = 5")).contains("defined x"));
}

#[test]
fn completion_covers_session_and_prelude_names() {
    let mut repl = Repl::with_root(std::env::temp_dir());
    repl.eval("x: Int");
    repl.eval("x = 5");
    repl.eval(common::cinch_corpus::source("repl", "completion_covers_session_and_prelude_names"));
    repl.eval("xyzzy = 1");
    let c = repl.complete("x");
    assert!(c.contains(&"x".to_string()), "{c:?}");
    assert!(c.contains(&"xyzzy".to_string()), "{c:?}");
    // Prelude names complete too (the implicit base layer).
    let p = repl.complete("no");
    assert!(p.iter().any(|n| n == "not"), "{p:?}");
    let l = repl.complete("len");
    assert!(l.iter().any(|n| n == "length"), "{l:?}");
    // Each name is offered once, even if several modules export it.
    let mut m = repl.complete("map");
    let count = m.len();
    m.sort();
    m.dedup();
    assert_eq!(m.len(), count, "{m:?}");
    // And the session commands complete after `:`.
    let cmds = repl.complete(":re");
    assert!(cmds.contains(&":reload".to_string()), "{cmds:?}");
}

#[test]
fn each_definition_in_a_block_is_reported_once() {
    let mut repl = Repl::with_root(std::env::temp_dir());
    let out = repl.eval(common::cinch_corpus::source("repl", "each_definition_in_a_block_is_reported_once"));
    let ReplOutcome::Output(text) = &out else { panic!("{out:?}") };
    assert_eq!(text.matches("defined f").count(), 1, "{text}");
    assert_eq!(text.matches("defined g").count(), 1, "{text}");
}

#[test]
fn plain_loop_handles_a_pipe() {
    let mut input = Cursor::new(common::cinch_corpus::source("repl", "plain_loop_handles_a_pipe"));
    let mut output = Vec::new();
    run_with_root(std::env::temp_dir(), &mut input, &mut output, false).unwrap();
    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("noted x"), "{text}");
    assert!(text.contains("defined x: Int"), "{text}");
    assert!(text.contains("5: Int"), "{text}");
    assert!(text.contains("Int"), "{text}");
}

#[test]
fn history_records_the_accepted_inputs() {
    let mut repl = Repl::with_root(std::env::temp_dir());
    repl.eval("x: Int");
    repl.eval("x = 5");
    repl.eval(":type x");
    assert_eq!(repl.history(), &["x: Int".to_string(), "x = 5".to_string(), ":type x".to_string()]);
}

#[test]
fn runtime_backed_io_uses_the_native_compiler() {
    let dir = std::env::temp_dir().join(format!("cinch-repl-runtime-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let mut repl = Repl::with_compiler(&dir, common::compiler_executable());
    let output = out(repl.eval(
        "do { _ <- ioWrite (string-to-bytes \"runtime\\n\"); 42 }",
    ));
    assert!(output.contains("runtime"), "{output}");
    assert!(output.contains("42: Int"), "{output}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn warm_expressions_reuse_the_checked_session() {
    let dir = std::env::temp_dir().join(format!("cinch-repl-warm-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let mut repl = Repl::with_root(&dir);
    assert!(out(repl.eval("1 + 2")).contains("3: Int"));
    let start = std::time::Instant::now();
    for _ in 0..20 {
        assert!(out(repl.eval("1 + 2")).contains("3: Int"));
    }
    let elapsed = start.elapsed();
    assert!(
        elapsed < std::time::Duration::from_secs(2),
        "20 warm expressions took {elapsed:?}; the prepared checker cache regressed"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn loaded_project_expressions_reuse_the_checked_closure() {
    let dir = std::env::temp_dir().join(format!("cinch-repl-loaded-warm-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    std::fs::write(
        dir.join("Util.cinch"),
        common::cinch_corpus::source("repl", "loaded_project_expressions_reuse_the_checked_closure"),
    )
    .expect("Util.cinch");
    std::fs::write(
        dir.join("Main.cinch"),
        common::cinch_corpus::source("repl", "loaded_project_expressions_reuse_the_checked_closure_2"),
    )
    .expect("Main.cinch");
    let mut repl = Repl::with_root(&dir);
    assert!(out(repl.eval(":load Main.cinch")).contains("loaded"));
    let start = std::time::Instant::now();
    for _ in 0..20 {
        assert!(out(repl.eval("quad 21")).contains("84: Int"));
    }
    let elapsed = start.elapsed();
    assert!(
        elapsed < std::time::Duration::from_secs(2),
        "20 loaded-package expressions took {elapsed:?}; the checked closure was rechecked"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_failed_load_keeps_the_previous_session() {
    let base = std::env::temp_dir().join(format!("cinch-repl-load-fail-{}", std::process::id()));
    let project = base.join("project");
    std::fs::create_dir_all(&project).expect("project dir");
    std::fs::write(
        project.join("Main.cinch"),
        common::cinch_corpus::source("repl", "a_failed_load_keeps_the_previous_session"),
    )
    .expect("Main.cinch");
    let mut repl = Repl::with_compiler(&base, common::compiler_executable());
    let failed = out(repl.eval(&format!(":load {}", project.join("Main.cinch").display())));
    assert!(failed.contains("kept the previous checked session"), "{failed}");
    assert!(out(repl.eval("1 + 2")).contains("3: Int"));
    std::fs::remove_dir_all(&base).ok();
}

#[test]
fn runtime_backed_probe_sees_a_session_definition() {
    let dir = std::env::temp_dir().join(format!("cinch-repl-runtime-session-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let mut repl = Repl::with_compiler(&dir, common::compiler_executable());
    repl.eval(common::cinch_corpus::source("repl", "runtime_backed_probe_sees_a_session_definition"));
    repl.eval("shout s = ioWrite (string-to-bytes s)");
    let output = out(repl.eval("shout \"session runtime\\n\""));
    assert!(output.contains("session runtime"), "{output}");
    assert!(output.contains("(): Unit"), "{output}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn runtime_backed_probe_sees_a_loaded_module() {
    let dir = std::env::temp_dir().join(format!("cinch-repl-runtime-load-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    std::fs::write(
        dir.join("Echo.cinch"),
        common::cinch_corpus::source("repl", "runtime_backed_probe_sees_a_loaded_module"),
    )
    .expect("Echo.cinch");
    let mut repl = Repl::with_compiler(&dir, common::compiler_executable());
    assert!(out(repl.eval(":load Echo.cinch")).contains("loaded"));
    let output = out(repl.eval("shout \"loaded runtime\\n\""));
    assert!(output.contains("loaded runtime"), "{output}");
    assert!(output.contains("(): Unit"), "{output}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn runtime_backed_probe_uses_session_imports_and_the_project_directory() {
    let dir = std::env::temp_dir().join(format!("cinch-repl-runtime-cwd-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let mut repl = Repl::with_compiler(&dir, common::compiler_executable());
    out(repl.eval(common::cinch_corpus::source("repl", "runtime_backed_probe_uses_session_imports_and_the_project_directory")));
    out(repl.eval(common::cinch_corpus::source("repl", "runtime_backed_probe_uses_session_imports_and_the_project_directory_2")));
    let output = out(repl.eval(
        "fs-write (path-from-string \"probe-out.txt\") (string-to-bytes \"ok\")",
    ));
    let trimmed = output.trim();
    assert!(
        trimmed.starts_with("<value>:")
            && trimmed.contains("Result")
            && trimmed.contains("FsError")
            && trimmed.contains("Unit"),
        "{trimmed}"
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("probe-out.txt")).expect("probe file"),
        "ok"
    );
    std::fs::remove_dir_all(&dir).ok();
}

/// A `quote-value` in a probe takes its kind from the expression's uses,
/// as a definition body's does: evaluated through `eval` it keeps the
/// reified body its template describes, and a body that is not the type
/// the use demands is still refused.
#[test]
fn a_probe_quotation_keeps_the_body_its_uses_select() {
    let dir = std::env::temp_dir().join(format!("cinch-repl-quote-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let mut repl = Repl::with_compiler(&dir, common::compiler_executable());
    let evaluated = out(repl.eval("let q = quote-value { 2 } in eval q"));
    assert_eq!(evaluated.trim(), "2: Int");
    let refused = out(repl.eval("let q = quote-value { True } in eval q + 1"));
    assert!(
        refused.contains("no instance for Add Bool")
            || (refused.contains("type mismatch") && refused.contains("Bool")),
        "{refused}"
    );
    std::fs::remove_dir_all(&dir).ok();
}
