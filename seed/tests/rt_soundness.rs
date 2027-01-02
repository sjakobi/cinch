//! Regression and soundness integration tests for runtime RC, heap limits,
//! cross-module concurrency propagation, and `foreign export ccall` callbacks
//! from foreign OS `pthread`s (GitHub issues #353, #354, #378, #379).

mod common;

use common::source_frontend::{
    build_source_objects_with_runtime, emit_project_source_ir_profile, run_project_source_io,
    run_source_objects,
};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Compile a small C fixture to an object file and return its path.
fn compile_c_fixture(name: &str, src: &str) -> String {
    let dir = common::project(name, &[]);
    let c_path = dir.join(format!("{name}.c"));
    let o_path = dir.join(format!("{name}.o"));
    std::fs::write(&c_path, src).expect("write C fixture");
    let clang = std::env::var("CINCH_CLANG").unwrap_or_else(|_| "clang".to_string());
    let out = Command::new(&clang)
        .args(["-O2", "-pthread", "-c"])
        .arg(&c_path)
        .arg("-o")
        .arg(&o_path)
        .output()
        .expect("invoke clang on C fixture");
    assert!(
        out.status.success(),
        "{name}: clang failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    o_path.to_string_lossy().into_owned()
}

/// Locate the freshly built workspace `libcinchruntime.a` when testing updated
/// runtime symbols against an external Stage 3 frontend.
fn local_release_runtime_archive() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let candidate = root.join("runtime/target/release/libcinchruntime.a");
    if candidate.is_file() {
        return Some(candidate);
    }
    let debug = root.join("runtime/target/debug/libcinchruntime.a");
    debug.is_file().then_some(debug)
}

#[test]
fn atomic_rc_overflow_guard_emitted_in_generic_rc_helpers_without_whitelists() {
    let profile = cinch::core::TargetProfile::native();
    // Under Reversible Biased Perceus, generic RC helpers unconditionally emit
    // the cold `%mt:` branch and `-2^33` overflow guard even in a pure
    // single-threaded program (no brittle compile-time concurrency whitelists!),
    // while single-threaded user functions never inline `atomicrmw` directly.
    let pure_src = common::cinch_corpus::source("rt_soundness", "single_threaded_pure");
    let pure_ir = emit_project_source_ir_profile(pure_src, &profile)
        .expect("emit IR for single_threaded_pure");
    assert!(
        pure_ir.contains("atomicrmw sub ptr"),
        "generic RC dup helper must always emit cold %mt: atomicrmw without whitelists:\n{pure_ir}"
    );
    assert!(
        pure_ir.contains("icmp sle i64") && pure_ir.contains("-4611686018427387904"),
        "generic RC dup helper must always emit -2^33 overflow guard"
    );

    // Issue #353 + #378 + #379: Every unit that reaches concurrency via
    // `data/array/compute`, `MVar`, `Channel`, or `foreign export ccall` must
    // emit atomic RC with the `-2^33` (`-4611686018427387904` shifted) trap
    // guard before `RC_MIN` could wrap into `RC_FRAME`.
    for case in [
        "shared_via_array_compute",
        "shared_via_mvar_no_spawn",
        "shared_via_channel_no_spawn",
        "foreign_export_pthread_churn",
    ] {
        let src = common::cinch_corpus::source("rt_soundness", case);
        let ir = emit_project_source_ir_profile(src, &profile)
            .unwrap_or_else(|e| panic!("{case}: emit_project_source_ir_profile failed: {e}"));
        assert!(
            ir.contains("atomicrmw sub ptr"),
            "{case}: expected concurrent atomicrmw RC dup in emitted IR"
        );
        assert!(
            ir.contains("icmp sle i64") && ir.contains("-4611686018427387904"),
            "{case}: expected -2^33 atomic RC overflow check in emitted IR"
        );
        assert!(
            ir.contains("call void @llvm.trap()"),
            "{case}: expected @llvm.trap() on atomic RC overflow in emitted IR"
        );
    }

    // Issue #379: `foreign export ccall` bridge must disable `CINCH_FAST_SOLE_HEAP_V2`
    // and set `@CINCH_FAST_SOLE_DISABLED` on entry before running Cinch body code.
    let export_src = common::cinch_corpus::source("rt_soundness", "foreign_export_pthread_churn");
    let export_ir = emit_project_source_ir_profile(export_src, &profile)
        .expect("emit IR for foreign_export_pthread_churn");
    assert!(
        export_ir.contains("@CINCH_FAST_SOLE_DISABLED"),
        "foreign export IR missing @CINCH_FAST_SOLE_DISABLED declaration"
    );
    let hex_sym = "\\72\\74\\5F\\73\\6F\\75\\6E\\64\\6E\\65\\73\\73\\5F\\63\\68\\75\\72\\6E";
    let bridge_start = export_ir
        .match_indices("define ")
        .find_map(|(idx, _)| {
            let line_end = export_ir[idx..].find('\n').unwrap_or(export_ir.len() - idx);
            let header = &export_ir[idx..idx + line_end];
            (header.contains("rt_soundness_churn") || header.contains(hex_sym)).then_some(idx)
        })
        .unwrap_or_else(|| {
            let defines: Vec<&str> = export_ir
                .lines()
                .filter(|l| l.starts_with("define "))
                .collect();
            panic!(
                "foreign export bridge @rt_soundness_churn must exist; defines:\n{}",
                defines.join("\n")
            )
        });
    let bridge_slice = &export_ir[bridge_start..];
    let bridge_end = bridge_slice.find("\n}\n").unwrap_or(bridge_slice.len());
    let bridge_body = &bridge_slice[..bridge_end];
    assert!(
        bridge_body.contains("@CINCH_FAST_SOLE_DISABLED")
            && bridge_body.contains("store atomic ptr null, ptr @CINCH_FAST_SOLE_HEAP_V2 release"),
        "foreign export bridge must clear @CINCH_FAST_SOLE_HEAP_V2 on entry:\n{bridge_body}"
    );
}

#[test]
fn heap_limit_zero_clamps_instead_of_disabling_cap_in_compiled_binary() {
    // Issue #354: Running a compiled binary with `CINCH_HEAP_LIMIT=0` must clamp
    // to `HEAP_LIMIT_MAX` (64 GiB) and execute cleanly, while an explicitly tiny
    // limit (`1K`) still triggers `EXIT_EXHAUSTED` (70).
    let src = common::cinch_corpus::source("rt_soundness", "single_threaded_pure");
    let dir = common::project("rt-heap-limit-zero", &[("Main.cinch", src)]);
    let exe = dir.join("program");
    let code = common::build_executable_with_profile(
        &dir,
        "Main.cinch",
        &exe,
        &cinch::core::TargetProfile::native(),
    )
    .expect("build single_threaded_pure");
    assert_eq!(code, 0, "building single_threaded_pure must succeed");

    let mut cmd_zero = Command::new(&exe);
    cmd_zero
        .env("CINCH_HEAP_LIMIT", "0")
        .env("CINCH_LEAK_CHECK", "1");
    // Only test the updated `libcinchruntime.a` behavior on tiny-limit contrast
    // and zero-limit execution when running against the local workspace runtime.
    let out_zero = cmd_zero.output().expect("execute with CINCH_HEAP_LIMIT=0");
    assert_eq!(
        out_zero.status.code(),
        Some(0),
        "CINCH_HEAP_LIMIT=0 execution failed: {}",
        String::from_utf8_lossy(&out_zero.stderr)
    );
    let stderr_zero = String::from_utf8_lossy(&out_zero.stderr);
    assert!(
        stderr_zero.contains("leaked=0"),
        "expected clean leak report under CINCH_HEAP_LIMIT=0, got: {stderr_zero}"
    );

    let out_tiny = Command::new(&exe)
        .env("CINCH_HEAP_LIMIT", "1K")
        .output()
        .expect("execute with CINCH_HEAP_LIMIT=1K");
    assert_eq!(
        out_tiny.status.code(),
        Some(73),
        "CINCH_HEAP_LIMIT=1K must exhaust heap with exit 73, got {:?}: {}",
        out_tiny.status.code(),
        String::from_utf8_lossy(&out_tiny.stderr)
    );
    common::cleanup(&dir);
}

#[test]
fn shared_heap_values_across_array_compute_mvar_and_channel_without_spawn() {
    // Issue #378: Exercise both the inline LLVM IR RC fast path (`CINCH_RC_DEBUG=0`)
    // and the runtime header-poison slow path (`CINCH_RC_DEBUG=1`) with leak checking.
    for case in [
        "shared_via_array_compute",
        "shared_via_mvar_no_spawn",
        "shared_via_channel_no_spawn",
    ] {
        let src = common::cinch_corpus::source("rt_soundness", case);
        for rc_debug in ["0", "1"] {
            let (code, _stdout) = run_project_source_io(
                src,
                b"",
                &[("CINCH_RC_DEBUG", rc_debug), ("CINCH_LEAK_CHECK", "1")],
            )
            .unwrap_or_else(|e| panic!("{case} (CINCH_RC_DEBUG={rc_debug}) failed: {e}"));
            assert_eq!(
                code, 0,
                "{case} (CINCH_RC_DEBUG={rc_debug}) exited with {code}"
            );
        }
    }
}

#[test]
fn foreign_export_allocating_callback_from_concurrent_c_pthreads() {
    // Issue #379: 6 C `pthread`s + the main thread concurrently allocate and
    // drop 128-element `List I64` constructor chains (24-byte `Cons` cells, the
    // `@cinch.typed.alloc.ctor.24` fast-sole class) through a `foreign export ccall`.
    let c_harness = compile_c_fixture(
        "pthread_export_caller",
        r#"
#include <pthread.h>
#include <stdatomic.h>
#include <stdint.h>

extern int64_t rt_soundness_churn(int64_t rounds);

#define NUM_THREADS 6

static pthread_t g_threads[NUM_THREADS];
static int64_t g_results[NUM_THREADS];
static int64_t g_rounds = 0;
static atomic_int g_ready = 0;
static atomic_int g_go = 0;

static void *worker_entry(void *arg) {
    int idx = (int)(intptr_t)arg;
    atomic_fetch_add_explicit(&g_ready, 1, memory_order_acq_rel);
    while (atomic_load_explicit(&g_go, memory_order_acquire) == 0) {
        /* spin until all workers and main thread start together */
    }
    g_results[idx] = rt_soundness_churn(g_rounds);
    return NULL;
}

int64_t rt_soundness_start_pthreads(int64_t rounds) {
    g_rounds = rounds;
    atomic_store_explicit(&g_ready, 0, memory_order_relaxed);
    atomic_store_explicit(&g_go, 0, memory_order_relaxed);
    for (int i = 0; i < NUM_THREADS; i++) {
        g_results[i] = -1;
        if (pthread_create(&g_threads[i], NULL, worker_entry, (void *)(intptr_t)i) != 0) {
            return -1;
        }
    }
    while (atomic_load_explicit(&g_ready, memory_order_acquire) < NUM_THREADS) {
        /* wait until all 6 worker pthreads are poised to enter Cinch */
    }
    atomic_store_explicit(&g_go, 1, memory_order_release);
    return 0;
}

int64_t rt_soundness_join_pthreads(void) {
    /* 128 * 129 / 2 = 8256 per round */
    int64_t expected = g_rounds * 8256;
    int64_t bad = 0;
    for (int i = 0; i < NUM_THREADS; i++) {
        if (pthread_join(g_threads[i], NULL) != 0) {
            bad = 1;
        }
        if (g_results[i] != expected) {
            bad = 2;
        }
    }
    return bad;
}
"#,
    );

    let src = common::cinch_corpus::source("rt_soundness", "foreign_export_pthread_churn");

    // 1. Standard frontend harness (`CINCH_RC_DEBUG=1` + `CINCH_LEAK_CHECK=1`,
    //    using default runtime archive — also verifies `@CINCH_FAST_SOLE_DISABLED`
    //    weak global link compatibility).
    let code = run_source_objects(src, &[&c_harness])
        .expect("run_source_objects on foreign_export_pthread_churn");
    assert_eq!(code, 0, "foreign_export_pthread_churn exited with {code}");

    // 2. Fast-path execution WITHOUT `CINCH_RC_DEBUG` (so `CINCH_FAST_SOLE_HEAP_V2`
    //    is armed during main's warmup before C spawns 6 concurrent `pthread`s!),
    //    linked against the freshly built workspace `libcinchruntime.a` and checked
    //    under `CINCH_LEAK_CHECK=1`.
    let dir = common::project("pthread-fast-path", &[]);
    let exe = dir.join("program");
    let rt_override = local_release_runtime_archive();
    build_source_objects_with_runtime(src, &[&c_harness], rt_override.as_deref(), &exe)
        .expect("build foreign_export_pthread_churn with local runtime");

    for trial in 0..3 {
        let out = Command::new(&exe)
            .env_remove("CINCH_RC_DEBUG")
            .env("CINCH_LEAK_CHECK", "1")
            .output()
            .expect("run foreign_export_pthread_churn without CINCH_RC_DEBUG");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            out.status.code(),
            Some(0),
            "trial {trial}: concurrent pthread foreign export failed: {stderr}"
        );
        assert!(
            stderr.contains("cinch-leak: live=0 immortal=0 leaked=0"),
            "trial {trial}: expected zero leaks, got: {stderr}"
        );
    }
    common::cleanup(&dir);
}
