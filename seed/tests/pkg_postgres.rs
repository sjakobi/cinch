//! Offline verification of the pure-Cinch PostgreSQL client package
//! (`packages/postgres`): its native test suites (built leak-checked and run
//! without a server), and mutations of the proved wire kernel that must fail
//! verification.
//!
//! The live-server suites (`live_*`) need a running PostgreSQL and are driven
//! by `packages/postgres/scripts/run-live-matrix.sh` instead.

mod common;

use cinch::check::StageMode;
use cinch::core::TargetProfile;
use cinch::driver::Mode;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

fn package_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/postgres")
}

fn fresh_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("cinch_pkg_postgres_{tag}_{}_{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp project");
    dir
}

/// Copy the package sources (not its build outputs) into a fresh directory,
/// so builds never write into the source tree and tests stay independent.
fn package_copy(tag: &str) -> PathBuf {
    let dst = fresh_dir(tag);
    let src = package_dir();
    std::fs::copy(src.join("package.toml"), dst.join("package.toml")).expect("copy package.toml");
    let mut pending: Vec<PathBuf> = ["src", "tests", "snapshots", "vendor"].iter().map(PathBuf::from).collect();
    while let Some(rel) = pending.pop() {
        let from = src.join(&rel);
        if from.is_dir() {
            std::fs::create_dir_all(dst.join(&rel)).expect("create package subdirectory");
            for entry in std::fs::read_dir(&from).expect("read package directory") {
                let name = entry.expect("package directory entry").file_name();
                pending.push(rel.join(name));
            }
        } else if from.is_file() {
            std::fs::copy(&from, dst.join(&rel)).expect("copy package file");
        }
    }
    dst
}

fn setup_env() {
    std::env::set_var("CINCH_BASE", Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/stdlib"));
}

fn run_with_timeout(exe: &Path, cwd: &Path) -> Output {
    let mut child = Command::new(exe)
        .current_dir(cwd)
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_HEAP_LIMIT", "1G")
        .env("CINCH_THREADS", "2")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn package test binary");
    let start = Instant::now();
    while child.try_wait().expect("poll package test binary").is_none() {
        if start.elapsed() > Duration::from_secs(120) {
            let _ = child.kill();
            panic!("package test timed out: {:?}", child.wait_with_output());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    child.wait_with_output().expect("collect package test output")
}

fn leaked_blocks(out: &Output) -> u64 {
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

/// Build `tests/<suite>.cinch` from a package copy, run it from the package
/// root (suites read `vendor/` and `snapshots/` relative to it), and require
/// `expected_exit` with zero leaked blocks.
fn run_suite(suite: &str, expected_exit: i32) {
    run_suite_in(&package_copy(suite), suite, expected_exit);
}

fn run_suite_in(dir: &Path, suite: &str, expected_exit: i32) {
    setup_env();
    let exe = dir.join(suite);
    let profile = TargetProfile { reclaim: true, ..TargetProfile::native() };
    common::drive_with_profile(
        Mode::Build,
        StageMode::Refresh,
        dir,
        &format!("tests/{suite}.cinch"),
        Some(exe.clone()),
        &profile,
    )
    .unwrap_or_else(|e| panic!("{suite}: build failed: {e}"));
    let out = run_with_timeout(&exe, dir);
    assert_eq!(
        out.status.code(),
        Some(expected_exit),
        "{suite}: expected exit {expected_exit}\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
    );
    assert_eq!(leaked_blocks(&out), 0, "{suite}: leaked blocks\nstderr: {}", String::from_utf8_lossy(&out.stderr));
    common::cleanup(dir);
}

#[test]
fn wire_codecs_scram_and_dependent_versions() {
    run_suite("wire_types_pool_test", 0);
}

/// Run a suite that must fail once `from` is replaced by `to` in the wire kernel.
fn mutated_kernel_fails(suite: &str, from: &str, to: &str) {
    let dir = package_copy(&format!("{suite}_mutated"));
    let path = dir.join("src/postgres/kernel.cinch");
    let kernel = std::fs::read_to_string(&path).expect("read kernel");
    assert!(kernel.contains(from));
    std::fs::write(&path, kernel.replace(from, to)).expect("write kernel");
    run_suite_in(&dir, suite, 1);
}

#[test]
fn every_wire_event_in_every_state() {
    run_suite("wire_protocol_test", 0);
    // The kernel once refused a server error during COPY FROM STDIN.
    let done = "      18 -> pod-allow 6 tx sy ab li gu\n";
    let error = "      15 -> pod-allow 6 tx sy 1 li gu\n";
    mutated_kernel_fails("wire_protocol_test", &format!("{done}{error}"), done);
}

#[test]
fn check_in_of_every_connection_state() {
    run_suite("pool_checkin_test", 0);
    // After `LISTEN` and `SET`, only `UNLISTEN *` would run.
    mutated_kernel_fails("pool_checkin_test", "  else if ne-u8 li 0 && ne-u8 gu 0 then 3\n", "");
}

#[test]
fn hkd_query_algebra_and_sql_islands() {
    run_suite("query_and_sql_island_test", 0);
}

/// Instances over `accounts-table`'s HKD row read `Col ctx ...` fields: a
/// raw `I32` at `ResultCtx`, a counted `Expr` at `ExprCtx s`. Each
/// dictionary built at a concrete context runs methods specialized to its
/// layout, directly and through class-polymorphic functions.
#[test]
fn hkd_row_instances_run_at_each_context() {
    run_suite("hkd_instance_test", 0);
}

#[test]
fn ddl_reflection_migrations_and_lints() {
    run_suite("ddl_migrations_lints_test", 0);
}

/// `postgres/reflect` turns `snapshots/reflection_fixture.json` into an enum,
/// its instances, and a row record and descriptor for `orders`, which the
/// suite uses.
#[test]
fn schema_reflection_generates_typed_bindings() {
    run_suite("schema_reflection_test", 0);
}

/// The fixture's `shapes` table has a `circle` column, which no Cinch type
/// maps: it gets no bindings, and the build says which column stopped it.
#[test]
fn schema_reflection_reports_an_unmapped_table() {
    setup_env();
    let dir = package_copy("reflection_unmapped");
    let text = common::check_output(&dir, "tests/schema_reflection_test.cinch")
        .unwrap_or_else(|e| panic!("run cinch check: {e}"));
    let note = text
        .lines()
        .find(|l| l.contains("I-PG-UNMAPPED-COLUMN"))
        .unwrap_or_else(|| panic!("no unmapped-column note: {text}"));
    assert!(note.contains("public.shapes") && note.contains("outline") && note.contains("circle"), "{note}");
    assert!(!text.contains("public.orders"), "orders is mapped: {text}");
    common::cleanup(&dir);
}

#[test]
fn parser_accepts_pg19_regression_corpus() {
    run_suite("parser_corpus_test", 200);
}

/// Check `source` as a standalone copy of the wire kernel (it imports only
/// the standard library).
fn check_kernel(tag: &str, source: &str) -> Result<i32, String> {
    let dir = fresh_dir(tag);
    std::fs::write(dir.join("main.cinch"), source).expect("write kernel copy");
    let res = common::drive_with_profile(
        Mode::Check,
        StageMode::Refresh,
        &dir,
        "main.cinch",
        None,
        &TargetProfile::native(),
    );
    common::cleanup(&dir);
    res
}

/// Apply `from -> to` to the kernel and require verification to fail at the
/// `by bv_decide` equation of `proof` (diagnostics name the refuted goal by
/// its source position, `line:col`).
fn assert_mutation_rejected(tag: &str, original: &str, from: &str, to: &str, proof: &str) {
    let mutated = original.replace(from, to);
    assert_ne!(original, mutated, "{tag}: mutation pattern must match postgres/kernel.cinch");
    let proof_line = mutated
        .lines()
        .position(|l| l.starts_with(&format!("{proof} ")) && l.contains("= by bv_decide"))
        .map(|i| i + 1)
        .unwrap_or_else(|| panic!("{tag}: no `{proof} ... = by bv_decide` equation in the kernel"));
    let err = check_kernel(tag, &mutated).expect_err(&format!("{tag}: mutated kernel must fail verification"));
    assert!(
        (err.starts_with(&format!("{proof_line}:")) || err.contains(&format!("main.cinch:{proof_line}:")))
            && err.contains("bv_decide")
            && (err.contains("falsified") || err.contains("disproved")),
        "{tag}: expected `{proof}` (line {proof_line}) to be refuted, got: {err}"
    );
}

/// Breaking a guard in the shipped kernel fails the `by bv_decide` proof
/// that depends on it; the unmutated kernel verifies.
#[test]
fn kernel_guard_mutations_fail_their_proofs() {
    setup_env();
    let original = std::fs::read_to_string(package_dir().join("src/postgres/kernel.cinch")).expect("read kernel");
    check_kernel("kernel_unmutated", &original)
        .unwrap_or_else(|e| panic!("unmutated postgres/kernel.cinch must verify: {e}"));

    // A `Sync` at 255 outstanding syncs wraps the counter instead of failing closed.
    assert_mutation_rejected(
        "kernel_sync_overflow",
        &original,
        "      13 ->\n        if lt-u8 sy 255 then pod-allow 6 tx (wrapping-add-u8 sy 1) ab li gu\n        else pod-deny ph tx sy ab li gu",
        "      13 -> pod-allow 6 tx (wrapping-add-u8 sy 1) ab li gu",
        "sync-counter-never-overflows",
    );

    // An Extended Query frame is accepted while `COPY IN` is in progress.
    assert_mutation_rejected(
        "kernel_copy_isolation",
        &original,
        "    7 -> case evt of\n      17 ->",
        "    7 -> case evt of\n      12 -> pod-allow 7 tx sy ab li gu\n      17 ->",
        "copy-mode-isolates-queries",
    );

    // A connection with an active `LISTEN` is returned to the pool as clean.
    assert_mutation_rejected(
        "kernel_listen_checkin",
        &original,
        "  else if ne-u8 li 0 then 1\n",
        "  else if ne-u8 li 0 then 0\n",
        "checkin-never-leaks-listen-or-tx",
    );
}
