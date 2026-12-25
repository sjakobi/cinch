//! Integration tests for Wave 5 `Store.Kv` (`Store.Kv.Engine` and
//! `Store.Kv.Server`):
//!
//!   1. Stdlib manifest registration (`packages/stdlib/package.toml`), CinchDoc
//!      coverage, and compile-time `#[no-alloc]` hot-path verification.
//!   2. Full `KvShard` SwissTable + DMA arena + `TimerWheel` + `Store.Wal` AOF
//!      tests: insert/update/delete/probe-chain/tombstone reuse, `INCR`/`DECR`
//!      (incl. overflow & non-int rejection), active (`TimerWheel`) + passive
//!      TTL expiration, and `Store.Wal` AOF power-loss crash recovery.
//!   3. Multi-core pinned OS worker mesh linearizability (2 pinned cores via
//!      `Engine.Runtime` + `CoreMesh` SPSC concurrently incrementing keys on
//!      both shards) + live macOS loopback pipelined RESP2/RESP3 client
//!      (`-P 16` batches) verifying exact responses and `leaked=0`.
//!   4. Steady-state 100,000 `GET`/`SET` + RESP parse/encode hot loop asserting
//!      `engine-thread-alloc-count () == 0`, `engine-thread-atomic-rc-count () == 0`,
//!      and `CINCH_RC_DEBUG=1 CINCH_LEAK_CHECK=1` (`leaked=0`).
//!
//! Routed through `common::drive_with_profile` / `common::drive_with_profile_opts` /
//! `common::check_interfaces` so the exact same suite runs against both the
//! Rust seed and the Stage 3 self-hosted compiler.

mod common;

use cinch::check::StageMode;
use cinch::core::TargetProfile;
use cinch::driver::{DriverOptions, Mode, Package};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

const STORE_KV_ENGINE: &str = include_str!("../../packages/stdlib/store/kv/engine.cinch");
const STORE_KV_SERVER: &str = include_str!("../../packages/stdlib/store/kv/server.cinch");
const STDLIB_PKG: &str = include_str!("../../packages/stdlib/package.toml");

fn fresh_dir(tag: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "cinch-store-kv-engine-{tag}-{}-{n}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[cfg(target_os = "macos")]
fn c_fixture(name: &str, src: &str) -> PathBuf {
    let dir = fresh_dir(&format!("cfix-{name}"));
    let c_path = dir.join(format!("{name}.c"));
    let o_path = dir.join(format!("{name}.o"));
    std::fs::write(&c_path, src).expect("write C fixture");
    let clang = std::env::var("CINCH_CLANG").unwrap_or_else(|_| "clang".to_string());
    let status = Command::new(&clang)
        .arg("-O2")
        .arg("-c")
        .arg(&c_path)
        .arg("-o")
        .arg(&o_path)
        .status()
        .expect("run clang");
    assert!(status.success(), "{name}: clang failed to compile C fixture");
    o_path
}

fn build_and_run_leak_checked(
    tag: &str,
    src: &str,
    objects: &[PathBuf],
    expected_code: i32,
) -> (String, String) {
    let dir = fresh_dir(tag);
    std::fs::write(dir.join("Main.cinch"), src).expect("write Main.cinch");
    let exe = dir.join(format!("kv-{tag}"));
    let mut opts = DriverOptions::default();
    opts.native_objects = objects.to_vec();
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
        .env("CINCH_HEAP_LIMIT", "256M")
        .output()
        .expect("run built binary");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let _ = std::fs::remove_dir_all(&dir);

    assert_eq!(
        out.status.code(),
        Some(expected_code),
        "{tag}: expected exit {expected_code}, got status={:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
        out.status
    );
    assert!(
        stderr.contains("cinch-leak: live=0 immortal=0 leaked=0"),
        "{tag}: expected clean leak report (`leaked=0`), got stderr:\n{stderr}"
    );
    (stdout, stderr)
}

// =========================================================================
// 1. Manifest registration, CinchDoc coverage, and #[no-alloc] safety check
// =========================================================================

#[test]
fn store_kv_engine_manifest_docs_and_no_alloc_check() {
    let pkg = Package::parse(STDLIB_PKG).expect("parse packages/stdlib/package.toml");
    for (name, path) in [
        ("store/kv/engine", "store/kv/engine.cinch"),
        ("store/kv/server", "store/kv/server.cinch"),
    ] {
        let entry = pkg
            .modules
            .iter()
            .find(|m| m.name == name)
            .unwrap_or_else(|| panic!("{name} missing from packages/stdlib/package.toml modules"));
        assert_eq!(entry.path, path);
    }

    common::assert_documented("store/kv/engine", STORE_KV_ENGINE);
    common::assert_documented("store/kv/server", STORE_KV_SERVER);

    // Compile-time #[no-alloc] audit across Store.Kv.Engine & Store.Kv.Server hot paths
    let src = common::cinch_corpus::source("store_kv_engine", "store_kv_engine_manifest_docs_and_no_alloc_check");

    let dir = fresh_dir("iface-check");
    std::fs::write(dir.join("Main.cinch"), src).expect("write Main.cinch");
    common::drive_with_profile(
        Mode::Check,
        StageMode::Refresh,
        &dir,
        "Main.cinch",
        None,
        &TargetProfile::native(),
    )
    .expect("Store.Kv.* typechecks cleanly with #[no-alloc]");
    let ifaces = common::check_interfaces(&dir, "Main.cinch").expect("check_interfaces");
    assert!(ifaces.iter().any(|i| i.module == "Main"));
    let _ = std::fs::remove_dir_all(&dir);

    build_and_run_leak_checked("manifest-no-alloc", src, &[], 0);
}

// =========================================================================
// 2. Full KvShard tests: SwissTable probe-chain/tombstone reuse, INCR/DECR,
//    EXPIRE/TTL active (TimerWheel) + passive expiry, and Store.Wal AOF recovery
// =========================================================================

#[test]
fn kv_shard_swisstable_tombstone_incr_ttl_and_wal_crash_recovery() {
    let src = common::cinch_corpus::source("store_kv_engine", "kv_shard_swisstable_tombstone_incr_ttl_and_wal_crash_recovery");

    build_and_run_leak_checked("shard-swisstable-ttl-wal", src, &[], 0);
}

// =========================================================================
// 3. Multi-Core Pinned Worker Mesh Linearizability + Live Loopback RESP Test
// =========================================================================

#[cfg(target_os = "macos")]
#[test]
fn kv_mesh_multicore_pinned_workers_linearizability_and_live_loopback_resp() {
    let bridge = c_fixture(
        "kv_mesh_worker_bridge",
        r#"
#include <stdint.h>

extern int64_t kv_mesh_worker_entry(int64_t slot_addr);

typedef struct {
    uint64_t header;
    int64_t code;
    int64_t arity;
    int64_t nfilled;
} CinchStaticClosure;

#define IMMORTAL_CLOSURE_HEADER ((uint64_t)2ULL << 35)

static int64_t stub_kv_worker(int64_t self, int64_t argc, int64_t *argv) {
    (void)self;
    (void)argc;
    return kv_mesh_worker_entry(argv[0]);
}

static CinchStaticClosure clo_kv_worker;

int64_t kv_get_worker_closure(void) {
    clo_kv_worker.header = IMMORTAL_CLOSURE_HEADER;
    clo_kv_worker.code = (int64_t)(uintptr_t)stub_kv_worker;
    clo_kv_worker.arity = 1;
    clo_kv_worker.nfilled = 0;
    return (int64_t)(uintptr_t)&clo_kv_worker.code;
}
"#,
    );

    let src = common::cinch_corpus::source("store_kv_engine", "kv_mesh_multicore_pinned_workers_linearizability_and_live_loopback_resp");

    build_and_run_leak_checked("multicore-mesh-and-loopback-resp", src, &[bridge], 0);
}

// =========================================================================
// 4. Steady-state 100,000 GET/SET + RESP parse/encode hot loop asserting
//    allocs == 0, atomic_rc == 0, and CINCH_RC_DEBUG=1 CINCH_LEAK_CHECK=1
// =========================================================================

#[test]
fn kv_steady_state_100000_get_set_resp_zero_alloc_zero_atomic_rc_zero_leak() {
    let src = common::cinch_corpus::source("store_kv_engine", "kv_steady_state_100000_get_set_resp_zero_alloc_zero_atomic_rc_zero_leak");

    build_and_run_leak_checked("steady-state-100k-zero-alloc", src, &[], 0);
}
