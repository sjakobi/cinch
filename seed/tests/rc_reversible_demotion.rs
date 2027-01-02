//! Formal verification and end-to-end integration tests for Reversible Biased
//! Perceus:
//!   1. `by bv_decide` proofs over the exact 64-bit header bit-packing
//!      (`+1`, `-1`, `+2`, `-2`, `-1 -> +1` demotion preserving `kind`/`layout`,
//!      plus negative mutation catching metadata clobbering).
//!   2. Explicit-state TLA+-style `machine` model (`CINCH_MODEL_FAIL_ON_CAPPED=1`)
//!      verifying the asymmetric closure invariant (`MT -> ST` forbidden;
//!      `ST -> MT` allowed), acquire-before-reuse synchronization, lazy child
//!      healing, and two negative mutations (missing `fence(Acquire)` AND the
//!      unsound borrowed-projection `dup(-1 -> +2)` counterexample).
//!   3. LLVM IR checks confirming generic RC helpers unconditionally emit
//!      `load atomic monotonic`, cold `%mt:` branches, and `-1 -> +1` demotion
//!      without compile-time concurrency whitelists.
//!   4. End-to-end execution proving cross-thread + Waker + Channel sharing
//!      with zero leaks (`CINCH_LEAK_CHECK=1`, both fast-path and `CINCH_RC_DEBUG=1`)
//!      AND **FBIP in-place reuse recovery** (`allocs=0 atomics=0` across 1,000
//!      updates after cross-thread sharing ends!).
//!
//! All Cinch programs live in `seed/tests/cinch/rc_reversible_demotion/` (zero
//! inline Cinch strings in Rust) and route through `common::source_frontend` /
//! `common::build` so both Rust Seed and Stage 3 execute identically.

mod common;

use common::source_frontend::{
    check_sources, emit_project_source_ir_profile, run_project_source_io,
};
use std::process::Command;

fn expect_refused(case: &str, needles: &[&str]) {
    let src = common::cinch_corpus::source("rc_reversible_demotion", case);
    match check_sources(src, case) {
        Ok(()) => panic!("{case}: expected refusal matching {needles:?}, but checked cleanly"),
        Err(err) => assert!(
            needles.iter().any(|n| err.to_lowercase().contains(&n.to_lowercase())),
            "{case}: error did not contain any of {needles:?}:\n{err}"
        ),
    }
}

#[test]
fn header_bit_packing_bv_decide_proofs_pass() {
    let src = common::cinch_corpus::source("rc_reversible_demotion", "header_bv_proofs");
    check_sources(src, "header_bv_proofs")
        .unwrap_or_else(|e| panic!("header_bv_proofs failed to check:\n{e}"));
}

#[test]
fn negative_mutation_header_clobbers_layout_rejected_by_bv_decide() {
    expect_refused(
        "mut_header_clobbers_layout",
        &["disproved", "bv_decide", "counterexample", "sat", "falsif", "proof"],
    );
}

#[test]
fn protocol_machine_uncapped_passes() {
    let src = common::cinch_corpus::source("rc_reversible_demotion", "protocol_machine");
    check_sources(src, "protocol_machine")
        .unwrap_or_else(|e| panic!("protocol_machine failed to check:\n{e}"));
}

#[test]
fn negative_mutation_missing_acquire_fence_rejected() {
    expect_refused(
        "mut_missing_acquire_fence",
        &["invariant", "counterexample", "violat", "machine", "falsif"],
    );
}

#[test]
fn negative_mutation_unsound_dup_demotion_rejected() {
    expect_refused(
        "mut_unsound_dup_demotion",
        &["invariant", "counterexample", "violat", "machine", "falsif"],
    );
}

#[test]
fn generic_rc_helpers_always_emit_mt_and_sole_demotion_without_whitelists() {
    // Emit IR for a pure single-threaded program (no concurrency imports, no
    // foreign exports) and verify generic RC helpers unconditionally emit:
    //   1. `load atomic i64 ... monotonic`
    //   2. cold `%mt` `atomicrmw add`/`sub`
    //   3. `-1 -> +1` sole-ownership demotion (`-536870912` + `fence acquire`
    //      + `-34359738368` upper-mask preserving `kind` and `layout`).
    let profile = cinch::core::TargetProfile::native();
    let pure_src = common::cinch_corpus::source("rt_soundness", "single_threaded_pure");
    let ir = emit_project_source_ir_profile(pure_src, &profile)
        .expect("emit IR for single_threaded_pure");
    assert!(
        ir.contains("load atomic i64, ptr") && ir.contains("monotonic"),
        "expected monotonic atomic header load in generic RC helpers:\n{ir}"
    );
    assert!(
        ir.contains("atomicrmw sub ptr") && ir.contains("atomicrmw add ptr"),
        "expected always-emitted cold %mt atomicrmw dup & drop without whitelists:\n{ir}"
    );
    assert!(
        ir.contains("-536870912") && ir.contains("fence acquire") && ir.contains("-34359738368"),
        "expected -1 -> +1 sole-ownership demotion (fence acquire + upper-mask preserve):\n{ir}"
    );

    // Also verify `e2e_sharing_and_fbip_recovery` emits `-1 -> +1` demotion
    // inside `@cinch.rc.unique` or `@cinch.typed.rc.unique`.
    let fbip_src =
        common::cinch_corpus::source("rc_reversible_demotion", "e2e_sharing_and_fbip_recovery");
    let fbip_ir = emit_project_source_ir_profile(fbip_src, &profile)
        .expect("emit IR for e2e_sharing_and_fbip_recovery");
    let unique_start = fbip_ir
        .find("define internal i1 @cinch.typed.rc.unique(")
        .or_else(|| fbip_ir.find("define internal i1 @cinch.rc.unique("))
        .expect("expected rc.unique helper in FBIP program IR");
    let unique_tail = &fbip_ir[unique_start..];
    let unique_end = unique_tail.find("\n}\n").unwrap_or(unique_tail.len());
    let unique_body = &unique_tail[..unique_end];
    assert!(
        unique_body.contains("load atomic i64, ptr")
            && unique_body.contains("-536870912")
            && unique_body.contains("fence acquire")
            && unique_body.contains("-34359738368"),
        "rc.unique helper missing lazy -1 -> +1 demotion:\n{unique_body}"
    );
}

#[test]
fn e2e_cross_thread_sharing_waker_and_fbip_in_place_reuse_recovery() {
    let src =
        common::cinch_corpus::source("rc_reversible_demotion", "e2e_sharing_and_fbip_recovery");

    // 1. Standard debug-checked execution (`CINCH_RC_DEBUG=1`, `CINCH_LEAK_CHECK=1`).
    let (code_dbg, stdout_dbg) = run_project_source_io(
        src,
        b"",
        &[("CINCH_RC_DEBUG", "1"), ("CINCH_LEAK_CHECK", "1")],
    )
    .expect("run e2e_sharing_and_fbip_recovery under CINCH_RC_DEBUG=1");
    assert_eq!(
        code_dbg, 0,
        "CINCH_RC_DEBUG=1 run exited with {code_dbg}; stdout={stdout_dbg}"
    );

    // 2. Fast-path native binary (`CINCH_RC_DEBUG` unset, `CINCH_LEAK_CHECK=1`)
    //    built via `common::build_executable` (routes identically through Seed
    //    or Stage 3, linking all stdlib module objects and runtime archives):
    //    verifies zero leaks AND exact FBIP in-place reuse recovery
    //    (`allocs=0 atomics=0` across 1,000 updates after MT sharing ends!).
    let dir = common::project("rc-reversible-e2e", &[("Main.cinch", src)]);
    let exe = common::build_executable(&dir, "Main.cinch", "program")
        .expect("build e2e_sharing_and_fbip_recovery fast-path executable");

    let out = Command::new(&exe)
        .env_remove("CINCH_RC_DEBUG")
        .env("CINCH_LEAK_CHECK", "1")
        .output()
        .expect("execute e2e_sharing_and_fbip_recovery fast path");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        out.status.code(),
        Some(0),
        "fast-path run failed: stdout={stdout}\nstderr={stderr}"
    );
    assert!(
        stderr.contains("leaked=0"),
        "expected zero leaks in fast-path run, got stderr:\n{stderr}"
    );
    assert!(
        stdout.contains("allocs=0 atomics=0"),
        "expected 0-alloc FBIP reuse recovery and 0 atomic RC ops after -1 -> +1 demotion, got stdout:\n{stdout}\nstderr:\n{stderr}"
    );
    common::cleanup(&dir);
}
