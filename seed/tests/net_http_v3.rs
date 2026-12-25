//! RFC 9114 + RFC 9218 + RFC 9297 HTTP/3 conformance suite, end-to-end
//! client/server HTTP/3 over real `Net.Quic.Conn` packets, and 25,000-cycle
//! zero-allocation / zero-atomic-RC / leak-checked tests for
//! `Net.Http.V3.{Frame,Conn}`.
//!
//! Routed through `common::drive_with_profile_opts` / `common::check_interfaces`
//! so the exact same suite runs against both the Rust seed and the Stage 3
//! self-hosted compiler.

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
        "cinch-net-http-v3-{tag}-{}-{n}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn build_and_run_leak_checked(tag: &str, src: &str, expected_code: i32) -> (String, String) {
    let dir = fresh_dir(tag);
    std::fs::write(dir.join("Main.cinch"), src).expect("write Main.cinch");
    let exe = dir.join(format!("http3-{tag}"));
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
fn net_http_v3_manifest_registration_and_no_alloc_check() {
    let pkg = Package::parse(STDLIB_PKG).expect("parse packages/stdlib/package.toml");
    for (name, rel_path) in [
        ("net/http/v3/frame", "net/http/v3/frame.cinch"),
        ("net/http/v3/conn", "net/http/v3/conn.cinch"),
    ] {
        let entry = pkg
            .modules
            .iter()
            .find(|m| m.name == name)
            .unwrap_or_else(|| panic!("{name} missing from packages/stdlib/package.toml modules"));
        assert_eq!(entry.path, rel_path);
    }

    // Compile-time #[no-alloc] audit across all hot-path Frame & Conn entry points
    let dir = fresh_dir("no-alloc-check");
    std::fs::write(
        dir.join("Main.cinch"),
        common::cinch_corpus::source("net_http_v3", "net_http_v3_manifest_registration_and_no_alloc_check"),
    )
    .expect("write Main.cinch");

    let ifaces = common::check_interfaces(&dir, "Main.cinch")
        .expect("Net.Http.V3.{Frame,Conn} #[no-alloc] hot-path audit must check cleanly");
    let main_iface = ifaces
        .iter()
        .find(|i| i.module == "Main")
        .expect("Main interface present");
    for fn_name in ["audit-h3-frame-hot", "audit-h3-conn-hot"] {
        let entry = main_iface
            .assertions
            .iter()
            .find(|a| a.name == fn_name)
            .unwrap_or_else(|| panic!("missing assertion for {fn_name}"));
        assert!(
            entry.facts.iter().any(|f| f == "no-alloc"),
            "expected no-alloc fact on {fn_name}, got {:?}",
            entry.facts
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

// =========================================================================
// 2. RFC 9114 + RFC 9218 + RFC 9297 Conformance & Full End-to-End QUIC Suite
// =========================================================================

#[test]
fn rfc9114_rfc9297_conformance_and_e2e_quic_suite() {
    let src = common::cinch_corpus::source("net_http_v3", "rfc9114_rfc9297_conformance_and_e2e_quic_suite");
    build_and_run_leak_checked("rfc9114-e2e-suite", src, 0);
}

// =========================================================================
// 3. Steady-state 25,000 HTTP/3 HEADERS+DATA encode/decode + QPACK zero-HOL
//    request cycles: allocs == 0, atomic_rc == 0, leaked == 0
// =========================================================================

#[test]
fn steady_state_25000_http3_zero_hol_cycles_zero_alloc_zero_atomic_rc() {
    let src = common::cinch_corpus::source("net_http_v3", "steady_state_25000_http3_zero_hol_cycles_zero_alloc_zero_atomic_rc");
    build_and_run_leak_checked("steady-25000-zero-alloc", src, 0);
}
