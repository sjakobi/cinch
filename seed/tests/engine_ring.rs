//! Integration, cache-line layout audit, `%1` linear `ClaimToken` compile-fail, 1,000,000-message pinned-worker
//! SPSC & Multi-Producer Disruptor stress, and shared-memory `mmap` IPC tests
//! for `Engine.Ring.{Spsc,Disruptor,Shm}`.
//!
//! Routed through `common::drive_with_profile` / `common::drive_with_profile_opts` /
//! `common::check_interfaces` / `common::source_frontend` so the suite runs
//! against both the Rust seed and the Stage 3 self-hosted compiler.

mod common;

use cinch::check::StageMode;
use cinch::core::TargetProfile;
use cinch::driver::{DriverOptions, Mode, Package};
use cinch::prim_verify::mem_contract::{audit_cache_line_file, MIN_CACHE_LINE_BYTES};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

const STDLIB_PKG: &str = include_str!("../../packages/stdlib/package.toml");

fn fresh_dir(tag: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "cinch-engine-ring-{tag}-{}-{n}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

/// Compile a small C bridge to an object file and return its path.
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
) -> (std::time::Duration, String) {
    let dir = fresh_dir(tag);
    std::fs::write(dir.join("Main.cinch"), src).expect("write Main.cinch");
    let exe = dir.join(format!("ring-{tag}"));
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

    let t0 = Instant::now();
    let out = Command::new(&exe)
        .env("CINCH_RC_DEBUG", "1")
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_HEAP_LIMIT", "64M")
        .output()
        .expect("run built binary");
    let elapsed = t0.elapsed();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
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
    (elapsed, stderr)
}

// =========================================================================
// 1. Stdlib manifest registration
// =========================================================================

#[test]
fn engine_ring_modules_registered_in_stdlib_package_manifest() {
    let pkg = Package::parse(STDLIB_PKG).expect("parse packages/stdlib/package.toml");
    for (name, rel_path) in [
        ("Engine.Ring.Spsc", "Engine/Ring/Spsc.cinch"),
        ("Engine.Ring.Disruptor", "Engine/Ring/Disruptor.cinch"),
        ("Engine.Ring.Shm", "Engine/Ring/Shm.cinch"),
    ] {
        let entry = pkg
            .modules
            .iter()
            .find(|m| m.name == name)
            .unwrap_or_else(|| panic!("{name} missing from packages/stdlib/package.toml modules"));
        assert_eq!(entry.path, rel_path);
    }
}

// =========================================================================
// 2. Cache-line isolation audit on `Engine.Ring.Spsc` (`0 violations`)
// =========================================================================

#[test]
fn spsc_ring_header_passes_cache_line_isolation_audit() {
    let dir = fresh_dir("spsc-cache-line-audit");
    std::fs::write(
        dir.join("Main.cinch"),
        common::cinch_corpus::source("engine_ring", "spsc_ring_header_passes_cache_line_isolation_audit"),
    )
    .expect("write Main.cinch");

    let ifaces = common::check_interfaces(&dir, "Main.cinch").expect("check Engine.Ring.Spsc");
    let spsc = ifaces
        .iter()
        .find(|i| i.module == "Engine.Ring.Spsc")
        .expect("Engine.Ring.Spsc interface emitted");

    let hdr = spsc
        .layouts
        .iter()
        .find(|l| l.name == "RingHeader")
        .expect("SpscRingHeader layout present");
    assert_eq!(hdr.size, 384, "spsc/RingHeader size must be 384 (3 x 128B)");
    assert_eq!(hdr.align, 128, "SpscRingHeader align must be 128");
    let head_f = hdr.fields.iter().find(|f| f.name == "head").expect("head field");
    let tail_f = hdr.fields.iter().find(|f| f.name == "tail").expect("tail field");
    assert_eq!(head_f.offset, 0);
    assert_eq!(tail_f.offset, 128);
    assert!(tail_f.offset - head_f.offset >= 128);

    // Write `.cinchif` and audit both via Rust API and `cinch verify-prims --audit-cache-line=` CLI.
    let cinchif_path = dir.join("Engine.Ring.Spsc.cinchif");
    std::fs::write(&cinchif_path, spsc.to_json()).expect("write Engine.Ring.Spsc.cinchif");

    let rep = audit_cache_line_file(&cinchif_path, MIN_CACHE_LINE_BYTES)
        .expect("audit Engine.Ring.Spsc.cinchif");
    assert_eq!(rep.structs_checked, 2, "expected SpscRingHeader & SpscRing audited: {rep:?}");
    assert_eq!(rep.cursor_pairs_checked, 1, "expected (head, tail) cursor pair audited: {rep:?}");
    assert!(
        rep.violations.is_empty(),
        "SpscRingHeader & SpscRing must have 0 cache-line violations, got: {:?}",
        rep.violations
    );

    let cinch_bin = common::stage3_cli::stage3_compiler();
    let cli_out = Command::new(cinch_bin)
        .arg("verify-prims")
        .arg(format!("--audit-cache-line={}", cinchif_path.display()))
        .output()
        .expect("run cinch verify-prims --audit-cache-line");
    let stdout = String::from_utf8_lossy(&cli_out.stdout);
    let stderr = String::from_utf8_lossy(&cli_out.stderr);
    assert!(
        cli_out.status.success(),
        "cinch verify-prims --audit-cache-line failed:\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    assert!(
        stdout.contains("structs=2 cursor_pairs=1 violations=0"),
        "expected clean cache-line audit line, got:\n{stdout}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

// =========================================================================
// 3. Compile-fail `%1` linear `ClaimToken` tests
// =========================================================================

fn check_project_src(tag: &str, src: &str) -> Result<i32, String> {
    let dir = fresh_dir(tag);
    std::fs::write(dir.join("Main.cinch"), src).expect("write Main.cinch");
    let res = common::drive_with_profile(
        Mode::Check,
        StageMode::Refresh,
        &dir,
        "Main.cinch",
        None,
        &TargetProfile::native(),
    );
    let _ = std::fs::remove_dir_all(&dir);
    res
}

#[test]
fn disruptor_linear_claim_token_forbids_drop_and_double_publish() {
    // Case A: Dropping a `%1` ClaimToken without calling `disruptor-publish` MUST fail to compile.
    let drop_direct = common::cinch_corpus::source("engine_ring", "disruptor_linear_claim_token_forbids_drop_and_double_publish");
    let msg_drop = check_project_src("linear-drop-direct", drop_direct)
        .expect_err("dropping ClaimToken %1 MUST be rejected at compile time");
    assert!(
        msg_drop.contains("multiplicity %1") || msg_drop.contains("unused"),
        "expected %1 linearity diagnostic, got:\n{msg_drop}"
    );

    // Case B: Dropping a `%1` ClaimToken inside `disruptor/with-claim` callback MUST fail to compile.
    let drop_callback = common::cinch_corpus::source("engine_ring", "disruptor_linear_claim_token_forbids_drop_and_double_publish_2");
    let msg_cb = check_project_src("linear-drop-callback", drop_callback)
        .expect_err("dropping ClaimToken %1 inside disruptor/with-claim MUST be rejected");
    assert!(
        msg_cb.contains("multiplicity %1") || msg_cb.contains("unused"),
        "expected %1 linearity diagnostic in callback, got:\n{msg_cb}"
    );

    // Case C: Publishing a `%1` ClaimToken twice MUST fail to compile.
    let double_pub = common::cinch_corpus::source("engine_ring", "disruptor_linear_claim_token_forbids_drop_and_double_publish_3");
    let msg_dbl = check_project_src("linear-double-publish", double_pub)
        .expect_err("double-publishing ClaimToken %1 MUST be rejected");
    assert!(
        msg_dbl.contains("multiplicity %1") || msg_dbl.contains("more than once") || msg_dbl.contains("exactly once"),
        "expected %1 double-use diagnostic, got:\n{msg_dbl}"
    );

    // Case D: Valid linear threading (`claim-write-msg` -> `disruptor-publish`) MUST check cleanly.
    let valid_lin = common::cinch_corpus::source("engine_ring", "disruptor_linear_claim_token_forbids_drop_and_double_publish_4");
    check_project_src("linear-valid-publish", valid_lin)
        .expect("valid linear ClaimToken publish must compile cleanly");
}

// =========================================================================
// 4. Functional unit test: SPSC, Batch, CoreMesh (4x3), Disruptor SP+Barrier
// =========================================================================

#[test]
fn spsc_batch_core_mesh_and_disruptor_unit_suite_leak_free() {
    let src = common::cinch_corpus::source("engine_ring", "spsc_batch_core_mesh_and_disruptor_unit_suite_leak_free");

    let (_, _) = build_and_run_leak_checked("unit-suite", src, &[], 0);
}

// =========================================================================
// 5. Native pinned-worker stress tests:
//    - 2 pinned OS workers exchanging 1,000,000 MsgEnvelopes over SpscRing
//      (both single-item AND batched push/pop!)
//    - 2 pinned Multi-Producer Disruptor workers -> 1 pinned Consumer
//      using atomic/fetch-add-acqrel-i64 + SequenceBarrier + WaitAdaptivePark
//    - Verifying exact FIFO/sequence integrity, 0 heap allocs, 0 atomic RC ops,
//      and CINCH_RC_DEBUG=1 CINCH_LEAK_CHECK=1 (leaked=0)!
// =========================================================================

#[test]
fn pinned_workers_1m_spsc_and_multi_producer_disruptor_zero_alloc_stress() {
    let bridge = c_fixture(
        "engine_ring_stress_bridge",
        r#"
#include <stdint.h>

extern int64_t ring_spsc_prod_1m(int64_t ring_base);
extern int64_t ring_spsc_cons_1m(int64_t ring_base);
extern int64_t ring_batch_prod_1m(int64_t ring_base);
extern int64_t ring_batch_cons_1m(int64_t ring_base);
extern int64_t ring_mp_prod_a(int64_t dis_base);
extern int64_t ring_mp_prod_b(int64_t dis_base);
extern int64_t ring_mp_cons(int64_t dis_base);

typedef struct {
    uint64_t header;
    int64_t code;
    int64_t arity;
    int64_t nfilled;
} CinchStaticClosure;

/* KIND_CLOSURE = 2, bits 35..40 (`block_kinds.rs`: RC_BITS = 35); rc = 0 (RC_IMMORTAL). */
#define IMMORTAL_CLOSURE_HEADER ((uint64_t)2ULL << 35)

#define DEF_CLO(NAME, FN) \
  static int64_t stub_##NAME(int64_t self, int64_t argc, int64_t *argv) { \
      (void)self; (void)argc; \
      return FN(argv[0]); \
  } \
  static CinchStaticClosure clo_##NAME; \
  int64_t ring_get_clo_##NAME(void) { \
      clo_##NAME.header = IMMORTAL_CLOSURE_HEADER; \
      clo_##NAME.code = (int64_t)(uintptr_t)stub_##NAME; \
      clo_##NAME.arity = 1; \
      clo_##NAME.nfilled = 0; \
      return (int64_t)(uintptr_t)&clo_##NAME.code; \
  }

DEF_CLO(spsc_prod, ring_spsc_prod_1m)
DEF_CLO(spsc_cons, ring_spsc_cons_1m)
DEF_CLO(batch_prod, ring_batch_prod_1m)
DEF_CLO(batch_cons, ring_batch_cons_1m)
DEF_CLO(mp_prod_a, ring_mp_prod_a)
DEF_CLO(mp_prod_b, ring_mp_prod_b)
DEF_CLO(mp_cons, ring_mp_cons)
"#,
    );

    let src = common::cinch_corpus::source("engine_ring", "pinned_workers_1m_spsc_and_multi_producer_disruptor_zero_alloc_stress");

    let (elapsed, _stderr) =
        build_and_run_leak_checked("pinned-1m-stress", src, &[bridge], 0);
    let secs = elapsed.as_secs_f64();
    let total_msgs = 2_200_000.0;
    println!(
        "[Engine.Ring 1M+1M SPSC + 200k MP Disruptor] elapsed={:.3}s aggregate={:.2}M msgs/sec (0 heap allocs, 0 atomic RC, leaked=0)",
        secs,
        (total_msgs / secs) / 1e6
    );
}

// =========================================================================
// 6. `ShmRing` cross-mapping zero-copy IPC test over a real temp-file `mmap`
// =========================================================================

#[test]
fn shm_ring_temp_file_mmap_init_attach_roundtrip_and_detach() {
    // Create and pre-size a temporary backing file from Rust so the test runs
    // cleanly on both macOS and Linux (using `sys-mmap`/`sys-munmap` in Cinch).
    let tmp_dir = fresh_dir("shm-file-backing");
    let shm_file = tmp_dir.join("cinch_ring_ipc.shm");
    let region_bytes: u64 = 16384; // 4 pages (> 384 + 128*64 = 8576 bytes)
    {
        let f = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(&shm_file)
            .expect("create shm backing file");
        f.set_len(region_bytes).expect("size shm backing file");
    }

    // Tiny C helper opening the temp path O_RDWR so Cinch gets a live OS `Fd`
    // portably across macOS and Linux, then Cinch calls `shm-ring-map-fd` twice
    // (`MAP_SHARED`), `shm-ring-init`, `shm-ring-attach`, `shm-ring-try-push`,
    // `shm-ring-try-pop`, and `shm-ring-detach`!
    let path_c = shm_file.to_string_lossy().replace('\\', "\\\\").replace('"', "\\\"");
    let open_bridge = c_fixture(
        "shm_open_bridge",
        &format!(
            r#"
#include <fcntl.h>
#include <unistd.h>
#include <stdint.h>

int32_t test_open_shm_file(void) {{
    return (int32_t)open("{path_c}", O_RDWR);
}}
int32_t test_close_shm_fd(int32_t fd) {{
    return (int32_t)close(fd);
}}
"#
        ),
    );

    let src = common::cinch_corpus::source("engine_ring", "shm_ring_temp_file_mmap_init_attach_roundtrip_and_detach");

    let (_, _) = build_and_run_leak_checked("shm-ipc-mmap", src, &[open_bridge], 0);
    let _ = std::fs::remove_dir_all(&tmp_dir);
}
