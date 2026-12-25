//! RFC 9113 & RFC 9218 conformance/torture suite, CVE-2023-44487 Rapid-Reset &
//! control-frame flood defense, 1,000-trial differential fuzzing, and 25,000
//! multiplexed request/response zero-allocation / zero-atomic-RC / leak-checked
//! tests for `Net.Http.V2.{Frame,Stream,Conn}`.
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
        "cinch-net-http-v2-{tag}-{}-{n}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn build_and_run_leak_checked(tag: &str, src: &str, expected_code: i32) -> (String, String) {
    let dir = fresh_dir(tag);
    std::fs::write(dir.join("Main.cinch"), src).expect("write Main.cinch");
    let exe = dir.join(format!("http2-{tag}"));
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
// 1. Manifest registration & #[no-alloc] safety assertions check
// =========================================================================

#[test]
fn net_http_v2_manifest_registration_and_no_alloc_check() {
    let pkg = Package::parse(STDLIB_PKG).expect("parse packages/stdlib/package.toml");
    for (name, rel_path) in [
        ("Net.Http.V2.Frame", "Net/Http/V2/Frame.cinch"),
        ("Net.Http.V2.Stream", "Net/Http/V2/Stream.cinch"),
        ("Net.Http.V2.Conn", "Net/Http/V2/Conn.cinch"),
    ] {
        let entry = pkg
            .modules
            .iter()
            .find(|m| m.name == name)
            .unwrap_or_else(|| panic!("{name} missing from packages/stdlib/package.toml modules"));
        assert_eq!(entry.path, rel_path);
    }

    // Compile-time #[no-alloc] audit across all hot-path Frame, Stream & Conn entry points
    let dir = fresh_dir("no-alloc-check");
    std::fs::write(
        dir.join("Main.cinch"),
        common::cinch_corpus::source("net_http_v2", "net_http_v2_manifest_registration_and_no_alloc_check"),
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
    .expect("Net.Http.V2.{Frame,Stream,Conn} #[no-alloc] hot-path audit must check cleanly");
    let _ = std::fs::remove_dir_all(&dir);
}

// =========================================================================
// 2. RFC 9113 / RFC 9218 Conformance, Torture & Rapid-Reset Defense Suite
// =========================================================================

#[test]
fn rfc9113_conformance_priority_window_and_rapid_reset_defense() {
    let src = common::cinch_corpus::source("net_http_v2", "rfc9113_conformance_priority_window_and_rapid_reset_defense");
    build_and_run_leak_checked("rfc9113-conformance", src, 0);
}

// =========================================================================
// 3. 1,000-trial differential torture test (reference model vs live DMA H2Conn
//    + H2StreamTable)
// =========================================================================

#[test]
fn property_1000_trial_differential_http2_torture_test() {
    let src = common::cinch_corpus::source("net_http_v2", "property_1000_trial_differential_http2_torture_test");
    build_and_run_leak_checked("property-1000-diff", src, 0);
}

// =========================================================================
// 4. Steady-state 25,000 multiplexed request/response stream cycles:
//    allocs == 0, atomic_rc == 0, CINCH_RC_DEBUG=1 CINCH_LEAK_CHECK=1
// =========================================================================

#[test]
fn steady_state_25000_multiplexed_streams_zero_alloc_zero_atomic_rc() {
    let src = common::cinch_corpus::source("net_http_v2", "steady_state_25000_multiplexed_streams_zero_alloc_zero_atomic_rc");
    build_and_run_leak_checked("steady-25000-zero-alloc", src, 0);
}
