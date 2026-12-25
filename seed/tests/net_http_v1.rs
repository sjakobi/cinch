//! RFC 9112 smuggling & conformance corpus, 1,000-trial differential fuzzing,
//! live macOS loopback HTTP/1.1 pipelined server, and 50,000-request
//! zero-allocation hot-loop tests for `Net.Http.V1.{Parser,Conn}`.
//!
//! Routed through `common::drive_with_profile_opts` so the exact same suite
//! runs against both the Rust seed and the Stage 3 self-hosted compiler.

mod common;

use cinch::check::StageMode;
use cinch::core::TargetProfile;
use cinch::driver::{DriverOptions, Mode, Package};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

const STDLIB_PKG: &str = include_str!("../../packages/stdlib/package.toml");

fn fresh_dir(tag: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "cinch-net-http-v1-{tag}-{}-{n}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn build_and_run_leak_checked(tag: &str, src: &str, expected_code: i32) -> (String, String) {
    let dir = fresh_dir(tag);
    std::fs::write(dir.join("Main.cinch"), src).expect("write Main.cinch");
    let exe = dir.join(format!("http1-{tag}"));
    let opts = DriverOptions::default();
    let build_res = common::drive_with_profile_opts(
        Mode::Build,
        StageMode::Refresh,
        &dir,
        "Main.cinch",
        Some(exe.clone()),
        &TargetProfile::native(),
        &opts,
    );
    if let Err(e) = build_res {
        let _ = std::fs::remove_dir_all(&dir);
        panic!("{tag}: build failed:\n{e}");
    }

    let out = Command::new(&exe)
        .env("CINCH_RC_DEBUG", "1")
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_HEAP_LIMIT", "128M")
        .output()
        .expect("run built binary");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let _ = std::fs::remove_dir_all(&dir);

    assert_eq!(
        out.status.code(),
        Some(expected_code),
        "{tag}: expected exit {expected_code}, got {:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
        out.status.code()
    );
    assert!(
        stderr.contains("cinch-leak: live=0 immortal=0 leaked=0"),
        "{tag}: expected clean leak check (`leaked=0`), got stderr:\n{stderr}"
    );
    (stdout, stderr)
}

// =========================================================================
// 1. Manifest registration & #[no-alloc] safety check
// =========================================================================

#[test]
fn net_http_v1_manifest_registration_and_no_alloc_check() {
    let pkg = Package::parse(STDLIB_PKG).expect("parse packages/stdlib/package.toml");
    for (name, rel_path) in [
        ("Net.Http.V1.Parser", "Net/Http/V1/Parser.cinch"),
        ("Net.Http.V1.Conn", "Net/Http/V1/Conn.cinch"),
    ] {
        let entry = pkg
            .modules
            .iter()
            .find(|m| m.name == name)
            .unwrap_or_else(|| panic!("{name} missing from packages/stdlib/package.toml modules"));
        assert_eq!(entry.path, rel_path);
    }

    // Compile-time #[no-alloc] audit across all hot-path Parser & Conn entry points
    let dir = fresh_dir("no-alloc-check");
    std::fs::write(
        dir.join("Main.cinch"),
        common::cinch_corpus::source("net_http_v1", "net_http_v1_manifest_registration_and_no_alloc_check"),
    )
    .expect("write Main.cinch");

    let opts = DriverOptions::default();
    common::drive_with_profile_opts(
        Mode::Check,
        StageMode::Refresh,
        &dir,
        "Main.cinch",
        None,
        &TargetProfile::native(),
        &opts,
    )
    .expect("Net.Http.V1.{Parser,Conn} #[no-alloc] hot-path audit must check cleanly");
    let _ = std::fs::remove_dir_all(&dir);
}

// =========================================================================
// 2. RFC 9112 smuggling & malformed corpus (30+ attack vectors) + valid
//    pipelined, incremental NeedMore, chunked, 100-continue & Upgrade cases
// =========================================================================

#[test]
fn rfc9112_smuggling_corpus_and_conformance_suite() {
    let src = common::cinch_corpus::source("net_http_v1", "rfc9112_smuggling_corpus_and_conformance_suite");
    build_and_run_leak_checked("rfc9112-corpus", src, 0);
}

// =========================================================================
// 3. 1,000-trial differential test: parser + connection state machine vs a
//    reference model of the connection
// =========================================================================

#[test]
fn property_1000_trial_differential_parser_and_conn_state_machine() {
    let src = common::cinch_corpus::source("net_http_v1", "property_1000_trial_differential_parser_and_conn_state_machine");
    build_and_run_leak_checked("property-1000-diff", src, 0);
}

// =========================================================================
// 4. Live macOS loopback plaintext HTTP/1.1 pipelined keep-alive server +
//    50,000-request steady-state parse+serialize zero-alloc hot loop
// =========================================================================

#[cfg(target_os = "macos")]
#[test]
fn live_macos_loopback_http1_pipelined_server_and_50000_req_zero_alloc_hot_loop() {
    let src = common::cinch_corpus::source("net_http_v1", "live_macos_loopback_http1_pipelined_server_and_50000_req_zero_alloc_hot_loop");
    build_and_run_leak_checked("live-loopback-and-50000-hot", src, 0);
}
