//! End-to-end Stage 3 integration tests for the native code-quality triad
//! (`cinch fmt`, `cinch lint`, `cinch fix`) and the consolidated two-level CLI
//! hierarchy (`design/cli-hierarchy.md`, `design/formatter.md`,
//! `design/lint-and-deslop.md`, `design/hlint-catalog.md`).
//!
//! All Cinch fixture programs live under `seed/tests/cinch/stage3_lint_fmt_cli/`
//! and are loaded via `common::cinch_corpus::source` (zero embedded Cinch source
//! strings in Rust).

mod common;

use cinch::json_util::{parse_json, Json};
use common::cinch_corpus;
use common::stage3_cli::{stage3_compiler, Stage3LspClient};
use std::path::Path;
use std::process::{Command, Stdio};

fn run_stage3(cwd: &Path, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(stage3_compiler())
        .current_dir(cwd)
        .args(args)
        .output()
        .expect("spawn Stage 3 cinch binary");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn run_stage3_stdin(cwd: &Path, args: &[&str], stdin_data: &str) -> (i32, String, String) {
    use std::io::Write;
    let mut child = Command::new(stage3_compiler())
        .current_dir(cwd)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn Stage 3 cinch binary with stdin");
    child
        .stdin
        .take()
        .expect("stdin pipe")
        .write_all(stdin_data.as_bytes())
        .expect("write stdin");
    let out = child.wait_with_output().expect("wait Stage 3 cinch");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn cli_hierarchy_help_topics_and_scoped_namespaces() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let (code, stdout, stderr) = run_stage3(tmp.path(), &["--help"]);
    assert_eq!(code, 0, "stderr: {stderr}");
    for expected in [
        "Daily commands:",
        "fmt",
        "lint",
        "fix",
        "verify",
        "emit",
        "daemon",
        "-C <k>[=<v>]",
        "-V <k>[=<v>]",
        "-W/-D/-A <r>",
        "-Z <k>[=<v>]",
    ] {
        assert!(
            stdout.contains(expected),
            "expected `{expected}` in root --help:\n{stdout}"
        );
    }

    for (topic, needle) in [
        ("fmt", "zero-config conventional Draft 0.3 source formatter"),
        ("lint", "--update-baseline"),
        ("fix", "cinch fix qualify"),
        ("verify", "cinch verify codegen"),
        ("emit", "cinch emit core"),
        ("daemon", "cinch daemon start"),
        ("-C", "opt-level=0|1|2|3"),
        ("-V", "profile=dev|strict|jpl"),
        ("-Z", "worker=ir|stream|object"),
    ] {
        let (code, out, err) = run_stage3(tmp.path(), &["help", topic]);
        assert_eq!(code, 0, "help {topic} failed: {err}");
        assert!(
            out.contains(needle),
            "help {topic} missing `{needle}`:\n{out}"
        );
    }

    let (bad_code, _, bad_err) = run_stage3(tmp.path(), &["-C", "bogus-key=1", "lint"]);
    assert_ne!(bad_code, 0);
    assert!(
        bad_err.contains("unknown -C option"),
        "expected -C validation diagnostic, got: {bad_err}"
    );
}

#[test]
fn fmt_zero_config_idempotency_comment_preservation_and_off_regions() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let file = tmp.path().join("messy.cinch");
    let messy = cinch_corpus::source("stage3_lint_fmt_cli", "fmt_messy");
    std::fs::write(&file, messy).expect("write messy.cinch");

    // 1. `--check` detects unformatted file without touching disk.
    let (check_before, _, err_before) = run_stage3(tmp.path(), &["fmt", "--check", "messy.cinch"]);
    assert_eq!(check_before, 1, "expected drift exit 1, stderr: {err_before}");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), messy);

    // 2. `cinch fmt` formats in place, sorts contiguous imports, preserves comments & off-blocks.
    let (fmt_code, _, fmt_err) = run_stage3(tmp.path(), &["fmt", "messy.cinch"]);
    assert_eq!(fmt_code, 0, "fmt failed: {fmt_err}");
    let pass1 = std::fs::read_to_string(&file).unwrap();
    assert!(
        pass1.contains("-- Header comment preserved by cinch fmt"),
        "lost header comment:\n{pass1}"
    );
    let idx_list = pass1.find("import data/list").expect("import data/list");
    let idx_str = pass1.find("import data/string").expect("import data/string");
    assert!(
        idx_list < idx_str,
        "expected contiguous imports to be sorted alphabetically:\n{pass1}"
    );
    assert!(
        pass1.contains("raw-table = [ (1,   10),\n              (2,   20) ]"),
        "expected `-- cinch-fmt: off` region to stay verbatim:\n{pass1}"
    );
    assert!(
        pass1.contains("compute xs = map length xs"),
        "expected spacing normalization:\n{pass1}"
    );

    // 3. Second pass is strictly idempotent and `--check` exits 0.
    let (fmt2_code, _, _) = run_stage3(tmp.path(), &["fmt", "messy.cinch"]);
    assert_eq!(fmt2_code, 0);
    let pass2 = std::fs::read_to_string(&file).unwrap();
    assert_eq!(pass1, pass2, "cinch fmt must be strictly idempotent");

    let (check_after, _, _) = run_stage3(tmp.path(), &["fmt", "--check", "messy.cinch"]);
    assert_eq!(check_after, 0);

    // 4. `--stdin` formats from stdin to stdout cleanly.
    let (stdin_code, stdin_out, stdin_err) =
        run_stage3_stdin(tmp.path(), &["fmt", "--stdin"], messy);
    assert_eq!(stdin_code, 0, "fmt --stdin failed: {stdin_err}");
    assert_eq!(stdin_out, pass1);

    // 5. LSP `textDocument/formatting` uses the exact same zero-config Draft 0.3 formatter.
    let mut lsp = Stage3LspClient::spawn();
    let init = lsp.request_json(
        "initialize",
        Json::obj(vec![
            ("processId", Json::Null),
            ("capabilities", Json::obj(vec![])),
        ]),
    );
    assert_eq!(
        init.get("result")
            .and_then(|r| r.get("capabilities"))
            .and_then(|c| c.get("documentFormattingProvider"))
            .and_then(Json::as_bool),
        Some(true),
        "expected documentFormattingProvider: true in initialize response: {}",
        init.to_text()
    );
    let uri = "file:///tmp/lsp_messy.cinch";
    lsp.notify(
        "textDocument/didOpen",
        Json::obj(vec![(
            "textDocument",
            Json::obj(vec![
                ("uri", Json::Str(uri.to_string())),
                ("languageId", Json::Str("cinch".to_string())),
                ("version", Json::Num(1.0)),
                ("text", Json::Str(messy.to_string())),
            ]),
        )]),
    );
    let fmt_resp = lsp.request_json(
        "textDocument/formatting",
        Json::obj(vec![
            (
                "textDocument",
                Json::obj(vec![("uri", Json::Str(uri.to_string()))]),
            ),
            ("options", Json::obj(vec![])),
        ]),
    );
    let edits = fmt_resp.get("result").expect("formatting result");
    let Json::Arr(edit_list) = edits else {
        panic!("expected LSP TextEdit array, got: {}", fmt_resp.to_text());
    };
    assert_eq!(edit_list.len(), 1, "expected full-document TextEdit");
    assert_eq!(
        edit_list[0].get("newText").and_then(Json::as_str),
        Some(pass1.as_str())
    );
    lsp.shutdown();
}

#[test]
fn lint_arch_cycles_scc_exemption_and_field_leak_pictures() {
    // 1. Sibling cycle triggers `arch/sibling-cycle` with box-drawing `PicCycle` min-cut.
    let cyc_dir = tempfile::tempdir().expect("tempdir");
    let app_dir = cyc_dir.path().join("src/app");
    std::fs::create_dir_all(&app_dir).unwrap();
    std::fs::write(
        app_dir.join("alpha.cinch"),
        cinch_corpus::source("stage3_lint_fmt_cli", "arch_cycle_alpha"),
    )
    .unwrap();
    std::fs::write(
        app_dir.join("beta.cinch"),
        cinch_corpus::source("stage3_lint_fmt_cli", "arch_cycle_beta"),
    )
    .unwrap();

    let (code, stdout, stderr) = run_stage3(cyc_dir.path(), &["lint", "--only", "arch"]);
    assert_eq!(code, 1, "expected arch/sibling-cycle warning exit 1:\n{stdout}\n{stderr}");
    assert!(stdout.contains("arch/sibling-cycle"), "missing arch/sibling-cycle:\n{stdout}");
    assert!(stdout.contains("minimum cut"), "missing PicCycle minimum cut:\n{stdout}");

    // 2. `#![module-scc("alpha-beta")]` exempts declared mutual-recursion SCCs cleanly.
    let scc_dir = tempfile::tempdir().expect("tempdir");
    let scc_app = scc_dir.path().join("src/app");
    std::fs::create_dir_all(&scc_app).unwrap();
    std::fs::write(
        scc_app.join("alpha.cinch"),
        cinch_corpus::source("stage3_lint_fmt_cli", "arch_scc_alpha"),
    )
    .unwrap();
    std::fs::write(
        scc_app.join("beta.cinch"),
        cinch_corpus::source("stage3_lint_fmt_cli", "arch_scc_beta"),
    )
    .unwrap();

    let (_, scc_out, _) = run_stage3(scc_dir.path(), &["lint", "--only", "arch"]);
    assert!(
        !scc_out.contains("arch/sibling-cycle"),
        "#![module-scc] must exempt sibling cycle:\n{scc_out}"
    );

    // 3. Cross-module raw field projection triggers `arch/field-leak` with `PicSpread`.
    let leak_dir = tempfile::tempdir().expect("tempdir");
    let leak_app = leak_dir.path().join("src/app");
    std::fs::create_dir_all(&leak_app).unwrap();
    std::fs::write(
        leak_app.join("order.cinch"),
        cinch_corpus::source("stage3_lint_fmt_cli", "arch_leak_types"),
    )
    .unwrap();
    std::fs::write(
        leak_app.join("one.cinch"),
        cinch_corpus::source("stage3_lint_fmt_cli", "arch_leak_one"),
    )
    .unwrap();
    std::fs::write(
        leak_app.join("two.cinch"),
        cinch_corpus::source("stage3_lint_fmt_cli", "arch_leak_two"),
    )
    .unwrap();
    std::fs::write(
        leak_app.join("three.cinch"),
        cinch_corpus::source("stage3_lint_fmt_cli", "arch_leak_three"),
    )
    .unwrap();

    let (_, leak_out, _) = run_stage3(leak_dir.path(), &["lint", "--only", "arch"]);
    assert!(
        leak_out.contains("arch/field-leak"),
        "expected arch/field-leak finding:\n{leak_out}"
    );
    assert!(
        leak_out.contains("internal-cents"),
        "expected leaked field name in PicSpread:\n{leak_out}"
    );
}

#[test]
fn lint_perf_hlint_house_style_and_slop_packs() {
    let tmp = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        tmp.path().join("perf_case.cinch"),
        cinch_corpus::source("stage3_lint_fmt_cli", "perf_hazards"),
    )
    .unwrap();
    std::fs::write(
        tmp.path().join("idiom_case.cinch"),
        cinch_corpus::source("stage3_lint_fmt_cli", "idiom_hlint"),
    )
    .unwrap();
    std::fs::write(
        tmp.path().join("slop_case.cinch"),
        cinch_corpus::source("stage3_lint_fmt_cli", "slop_hazards"),
    )
    .unwrap();

    // 1. Perf + SQL + Test pack checks.
    let (p_code, p_out, p_err) =
        run_stage3(tmp.path(), &["lint", "--only", "perf,sql,test", "perf_case.cinch"]);
    assert_eq!(p_code, 1, "stderr: {p_err}");
    for rule in [
        "perf/n-plus-one",
        "perf/quadratic-concat",
        "perf/quadratic-nub",
        "sql/null-equality-trap",
        "test/real-clock-or-sleep",
        "test/no-focused-test",
    ] {
        assert!(p_out.contains(rule), "missing `{rule}` in perf output:\n{p_out}");
    }

    // 2. HLint idiom pack + default house style (`application_chains = "preserve"`).
    // Hints exit 0 by default, and exit 1 when promoted to warnings via `-W idiom`.
    let (h_code, h_out, _) =
        run_stage3(tmp.path(), &["lint", "--only", "idiom", "idiom_case.cinch"]);
    assert_eq!(h_code, 0, "pure idiom hints should exit 0 without -W/-D:\n{h_out}");
    let (hw_code, _, _) = run_stage3(
        tmp.path(),
        &["-W", "idiom", "lint", "--only", "idiom", "idiom_case.cinch"],
    );
    assert_eq!(hw_code, 1, "-W idiom should promote idiom hints to blocking warnings");
    for rule in [
        "idiom/if-to-bool",
        "idiom/list-literal",
        "idiom/monoid-identity",
        "idiom/eta-reduce",
        "idiom/naming-convention",
    ] {
        assert!(h_out.contains(rule), "missing `{rule}` in idiom output:\n{h_out}");
    }
    assert!(
        !h_out.contains("idiom/application-chain-style"),
        "default house style must preserve both `|>` and `$` chains:\n{h_out}"
    );

    // Configuring `application_chains = "prefer-pipe"` in `package.toml` flags chained `$`.
    std::fs::write(
        tmp.path().join("package.toml"),
        "[package]\nname = \"house-test\"\nversion = \"0.1.0\"\n\n[lints.style]\napplication_chains = \"prefer-pipe\"\n",
    )
    .unwrap();
    let (_, h_pipe_out, _) =
        run_stage3(tmp.path(), &["lint", "--only", "idiom", "idiom_case.cinch"]);
    assert!(
        h_pipe_out.contains("idiom/application-chain-style"),
        "expected prefer-pipe to flag chained `$`:\n{h_pipe_out}"
    );
    std::fs::remove_file(tmp.path().join("package.toml")).unwrap();

    // 3. AI-slop pack checks (including hints via JSON format).
    let (_, slop_json, _) = run_stage3(
        tmp.path(),
        &["lint", "--only", "slop", "--format", "json", "slop_case.cinch"],
    );
    let parsed = parse_json(&slop_json).expect("valid JSON output from cinch lint --format json");
    let Json::Arr(items) = parsed else {
        panic!("expected JSON array, got: {slop_json}");
    };
    let codes: Vec<String> = items
        .iter()
        .filter_map(|it| it.get("code").and_then(Json::as_str).map(str::to_owned))
        .collect();
    for rule in [
        "slop/sentinel-swallow",
        "slop/catchall-closed-adt",
        "slop/passthrough-wrapper",
        "slop/bool-blindness",
        "slop/leftover-debug-output",
        "slop/reinvented-stdlib",
    ] {
        assert!(
            codes.iter().any(|c| c == rule),
            "missing `{rule}` in slop JSON codes {codes:?}:\n{slop_json}"
        );
    }

    // 4. SARIF 2.1.0 output parses cleanly.
    let (_, sarif_txt, _) = run_stage3(
        tmp.path(),
        &["lint", "--only", "slop", "--format", "sarif", "slop_case.cinch"],
    );
    let sarif = parse_json(&sarif_txt).expect("valid SARIF 2.1.0 JSON");
    assert_eq!(sarif.get("version").and_then(Json::as_str), Some("2.1.0"));
}

#[test]
fn lint_baseline_ratcheting_forbidden_allows_and_verified_fix() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let target = tmp.path().join("fix_me.cinch");
    std::fs::write(
        &target,
        cinch_corpus::source("stage3_lint_fmt_cli", "fix_tiers"),
    )
    .unwrap();

    // 1. Record existing findings into `.cinch-lint.baseline`.
    let (up_code, up_out, up_err) =
        run_stage3(tmp.path(), &["lint", "--update-baseline", "fix_me.cinch"]);
    assert_eq!(up_code, 0, "update-baseline failed: {up_err}");
    assert!(up_out.contains(".cinch-lint.baseline"), "{up_out}");
    let baseline_before = std::fs::read_to_string(tmp.path().join(".cinch-lint.baseline")).unwrap();
    assert!(baseline_before.contains("idiom/if-to-bool"), "{baseline_before}");

    // 2. Subsequent `cinch lint` exits 0 because existing baseline covers debt.
    let (clean_code, clean_out, _) = run_stage3(tmp.path(), &["lint", "fix_me.cinch"]);
    assert_eq!(clean_code, 0, "baselined findings should not block: {clean_out}");

    // 3. `cinch fix` applies `SafeAuto` rewrites and re-parses each edit.
    let (fix_code, fix_out, fix_err) = run_stage3(tmp.path(), &["fix", "fix_me.cinch"]);
    assert_eq!(fix_code, 0, "cinch fix failed: {fix_err}");
    assert!(fix_out.contains("applied 3 fix(es)"), "unexpected fix summary: {fix_out}");
    let fixed_src = std::fs::read_to_string(&target).unwrap();
    assert!(fixed_src.contains("simplify-bool flag = flag"), "{fixed_src}");
    assert!(fixed_src.contains("singleton-item x = [x]"), "{fixed_src}");
    assert!(fixed_src.contains("trim-empty msg = msg"), "{fixed_src}");

    // 4. `cinch lint --ratchet` shrinks `.cinch-lint.baseline` (subset-monotone).
    let (r_code, _, _) = run_stage3(tmp.path(), &["lint", "--ratchet", "fix_me.cinch"]);
    assert_eq!(r_code, 0);
    let baseline_after = std::fs::read_to_string(tmp.path().join(".cinch-lint.baseline")).unwrap();
    assert!(
        !baseline_after.contains("idiom/if-to-bool"),
        "ratchet should evict resolved findings:\n{baseline_after}"
    );

    // 5. Inline `#[allow(slop/totality-dodge)]` triggers non-suppressible `E-LINT-FORBIDDEN-ALLOW`.
    let bad_allow = tmp.path().join("forbidden.cinch");
    std::fs::write(
        &bad_allow,
        cinch_corpus::source("stage3_lint_fmt_cli", "forbidden_allow"),
    )
    .unwrap();
    let (forbid_code, forbid_out, _) = run_stage3(tmp.path(), &["lint", "forbidden.cinch"]);
    assert_eq!(forbid_code, 1);
    assert!(
        forbid_out.contains("E-LINT-FORBIDDEN-ALLOW"),
        "expected E-LINT-FORBIDDEN-ALLOW:\n{forbid_out}"
    );
}
