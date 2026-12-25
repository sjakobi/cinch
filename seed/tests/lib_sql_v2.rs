//! End-to-end verification, RC leak check, documentation check, and negative
//! mutation tests for the SQL v2 foundation (`data/sql/kernel`, `data/sql/dialect`,
//! and `effect/sql/backend`).

mod common;

use cinch::check::StageMode;
use cinch::core::TargetProfile;
use cinch::driver::Mode;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

fn fresh_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!(
        "cinch_sql_v2_{}_{}_{}",
        tag,
        std::process::id(),
        n
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create sql v2 temp project");
    dir
}

fn run_with_timeout(exe: &Path, rc_debug: bool) -> Output {
    let mut cmd = Command::new(exe);
    cmd.env("CINCH_HEAP_LIMIT", "512M")
        .env("CINCH_LEAK_CHECK", "1")
        .env_remove("CINCH_ALLOC_STATS")
        .env("CINCH_THREADS", "2");
    if rc_debug {
        cmd.env("CINCH_RC_DEBUG", "1");
    }
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn sql v2 test binary");
    let start = Instant::now();
    while child.try_wait().expect("poll sql v2 test binary").is_none() {
        if start.elapsed() > Duration::from_secs(30) {
            let _ = child.kill();
            panic!("sql v2 test timed out: {:?}", child.wait_with_output());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    child.wait_with_output().expect("collect sql v2 test output")
}

fn parse_leaked(out: &Output) -> u64 {
    let err = String::from_utf8_lossy(&out.stderr);
    let line = err
        .lines()
        .find(|l| l.starts_with("cinch-leak:"))
        .unwrap_or_else(|| panic!("no cinch-leak line in stderr: {err}"));
    line.split_whitespace()
        .find_map(|w| w.strip_prefix("leaked="))
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| panic!("no leaked= field in {line}"))
}

fn run_v2_suite(tag: &str, main_src: &str, rc_debug: bool) {
    let prelude = Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/stdlib");
    std::env::set_var("CINCH_BASE", &prelude);

    let dir = fresh_dir(tag);
    std::fs::write(dir.join("main.cinch"), main_src).expect("write main.cinch");
    let exe = dir.join(if rc_debug { "sql_v2_dbg" } else { "sql_v2" });
    let profile = TargetProfile {
        reclaim: true,
        rc_debug,
        ..TargetProfile::native()
    };
    common::drive_with_profile(
        Mode::Build,
        StageMode::Refresh,
        &dir,
        "main.cinch",
        Some(exe.clone()),
        &profile,
    )
    .unwrap_or_else(|e| panic!("{tag}: build failed: {e}"));

    let out = run_with_timeout(&exe, rc_debug);
    let code = out.status.code();
    assert_eq!(
        code,
        Some(200),
        "{tag} (rc_debug={rc_debug}): expected exit 200, got {code:?}\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
    );
    let leaked = parse_leaked(&out);
    assert_eq!(
        leaked,
        0,
        "{tag} (rc_debug={rc_debug}): leaked {leaked} blocks\nstderr: {}",
        String::from_utf8_lossy(&out.stderr),
    );
    common::cleanup(&dir);
}

fn assert_headerless_documented(name: &str, source: &str) {
    assert!(
        source.trim_start().starts_with("-- |"),
        "{name}: missing leading `-- |` module documentation block"
    );
    let parsed = common::stage3_cli::doc_extract(source, Some(name), name).unwrap();
    assert!(parsed.diagnostics.is_empty(), "{name}: {:?}", parsed.diagnostics);
    let raw_lines: Vec<&str> = source.lines().collect();
    for declaration in &parsed.declarations {
        let src_line = raw_lines.get(declaration.line.saturating_sub(1)).copied().unwrap_or("");
        if src_line.starts_with(' ') || src_line.starts_with('\t') {
            continue;
        }
        let doc = declaration
            .doc
            .as_ref()
            .unwrap_or_else(|| panic!("{name}: {} has no documentation", declaration.id));
        assert!(!doc.legacy, "{name}: {} uses legacy documentation", declaration.id);
    }
}

#[test]
fn sql_v2_modules_have_canonical_documentation() {
    assert_headerless_documented("data/sql", include_str!("../../packages/stdlib/data/sql.cinch"));
    assert_headerless_documented(
        "data/sql/kernel",
        include_str!("../../packages/stdlib/data/sql/kernel.cinch"),
    );
    assert_headerless_documented(
        "data/sql/dialect",
        include_str!("../../packages/stdlib/data/sql/dialect.cinch"),
    );
    assert_headerless_documented("effect/sql", include_str!("../../packages/stdlib/effect/sql.cinch"));
    assert_headerless_documented(
        "effect/sql/backend",
        include_str!("../../packages/stdlib/effect/sql/backend.cinch"),
    );
}

#[test]
fn sql_v2_kernel_dialect_and_backend_e2e_leak_free() {
    run_v2_suite("v2_e2e", sql_v2_e2e_main_src(), false);
    run_v2_suite("v2_e2e_dbg", sql_v2_e2e_main_src(), true);
}

#[test]
fn sql_v2_negative_mutation_rejects_broken_aborted_tx_and_dirty_checkin_guards() {
    let prelude = Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/stdlib");
    std::env::set_var("CINCH_BASE", &prelude);

    let orig = include_str!("../../packages/stdlib/data/sql/kernel.cinch");

    // Non-vacuity baseline: unmutated kernel.cinch must check cleanly.
    let dir0 = fresh_dir("unmutated_kernel");
    std::fs::write(dir0.join("main.cinch"), orig).expect("write unmutated kernel");
    let res0 = common::drive_with_profile(
        Mode::Check,
        StageMode::Refresh,
        &dir0,
        "main.cinch",
        None,
        &TargetProfile::native(),
    );
    common::cleanup(&dir0);
    assert!(
        res0.is_ok(),
        "unmutated data/sql/kernel.cinch must pass verification: {res0:?}"
    );

    // Mutation 1: allow Commit (9) inside Aborted phase (2) instead of rejecting.
    let mut_aborted_commit = orig.replace(
        "    2 -> case evt of\n      10 -> pod-accept 0 0 0",
        "    2 -> case evt of\n      9 -> pod-accept 0 0 0\n      10 -> pod-accept 0 0 0",
    );
    assert_ne!(
        orig, mut_aborted_commit,
        "mutation 1 pattern must match data/sql/kernel.cinch"
    );
    let dir1 = fresh_dir("mut_aborted_commit");
    std::fs::write(dir1.join("main.cinch"), &mut_aborted_commit).expect("write mut1");
    let res1 = common::drive_with_profile(
        Mode::Check,
        StageMode::Refresh,
        &dir1,
        "main.cinch",
        None,
        &TargetProfile::native(),
    );
    common::cleanup(&dir1);
    let err1 = res1.expect_err("mutating pod-step to allow Commit in Aborted phase must fail");
    assert!(
        err1.contains("bv_decide") || err1.contains("disproved") || err1.contains("falsified"),
        "expected bv_decide counterexample on Aborted Commit mutation, got: {err1}"
    );

    // Mutation 2: return KeepClean (0) when session-dirty != 0 on idle connection.
    let mut_dirty_keep = orig.replace(
        "  else\n    if ne-u8 session-dirty 0 then 2 else 0",
        "  else\n    0",
    );
    assert_ne!(
        orig, mut_dirty_keep,
        "mutation 2 pattern must match data/sql/kernel.cinch"
    );
    let dir2 = fresh_dir("mut_dirty_keep");
    std::fs::write(dir2.join("main.cinch"), &mut_dirty_keep).expect("write mut2");
    let res2 = common::drive_with_profile(
        Mode::Check,
        StageMode::Refresh,
        &dir2,
        "main.cinch",
        None,
        &TargetProfile::native(),
    );
    common::cleanup(&dir2);
    let err2 = res2.expect_err("mutating pod-checkin-action to skip reset on dirty session must fail");
    assert!(
        err2.contains("bv_decide") || err2.contains("disproved") || err2.contains("falsified"),
        "expected bv_decide counterexample on dirty session checkin mutation, got: {err2}"
    );
}

fn sql_v2_e2e_main_src() -> &'static str { common::cinch_corpus::source("lib_sql_v2", "sql_v2_e2e_main") }
