//! Regression tests for Seed <-> Stage 3 parity hardening:
//! 1. Portable `.cpk` type export and decoding for `URow` effect-row arguments
//!    (e.g. `instance Dispose RuntimeGuard [IO]`, `[]`, and row-indexed data).
//! 2. Per-field `%1` multiplicity arrows on data constructors (`Yielded: h %1 -> a -> Step h a`)
//!    across pattern matching, `.cpk` export, and native LLVM lowering.
//! 3. Separate-module `temporal-mc` checking for cross-module pure/total kernel
//!    definitions (both positive verification/refinement and negative falsification).
//!
//! All Cinch programs live in `seed/tests/cinch/stage3_parity_hardening/` and
//! run through `common::build` / `common::drive` so Seed and Stage 3 execute
//! the same tests identically.

mod common;

use std::process::Command;

fn run_exe(exe: &std::path::Path) -> (i32, String, String) {
    let out = Command::new(exe)
        .env("CINCH_RC_DEBUG", "1")
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_HEAP_LIMIT", "128M")
        .output()
        .expect("execute compiled program");
    let code = out.status.code().unwrap_or(-1);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    (code, stdout, stderr)
}

#[test]
fn urow_effect_row_arguments_roundtrip_across_cpk_interfaces() {
    let provider = common::cinch_corpus::source("stage3_parity_hardening", "urow_provider");
    let consumer = common::cinch_corpus::source("stage3_parity_hardening", "urow_consumer");
    let dir = common::project(
        "s3_parity_urow",
        &[("Guard.cinch", &provider), ("Main.cinch", &consumer)],
    );
    let exe = common::build(&dir, "Main.cinch", "prog")
        .unwrap_or_else(|e| panic!("urow multi-module build failed:\n{e}"));
    let (code, stdout, stderr) = run_exe(&exe);
    assert_eq!(code, 0, "stdout={stdout}\nstderr={stderr}");
    common::cleanup(&dir);
}

#[test]
fn linear_field_constructor_lowers_and_runs_standalone() {
    let src = common::cinch_corpus::source("stage3_parity_hardening", "ctor_linear_field");
    let dir = common::project("s3_parity_ctor_linear", &[("Main.cinch", &src)]);
    let exe = common::build(&dir, "Main.cinch", "prog")
        .unwrap_or_else(|e| panic!("linear ctor standalone build failed:\n{e}"));
    let (code, stdout, stderr) = run_exe(&exe);
    assert_eq!(code, 0, "stdout={stdout}\nstderr={stderr}");
    common::cleanup(&dir);
}

#[test]
fn linear_field_constructor_roundtrips_across_modules() {
    let provider = common::cinch_corpus::source("stage3_parity_hardening", "ctor_linear_provider");
    let consumer = common::cinch_corpus::source("stage3_parity_hardening", "ctor_linear_consumer");
    let dir = common::project(
        "s3_parity_ctor_linear_mod",
        &[("StepLib.cinch", &provider), ("Main.cinch", &consumer)],
    );
    let exe = common::build(&dir, "Main.cinch", "prog")
        .unwrap_or_else(|e| panic!("linear ctor multi-module build failed:\n{e}"));
    let (code, stdout, stderr) = run_exe(&exe);
    assert_eq!(code, 0, "stdout={stdout}\nstderr={stderr}");
    common::cleanup(&dir);
}

#[test]
fn separate_module_temporal_mc_verifies_imported_kernel_transitions() {
    let kernel = common::cinch_corpus::source("stage3_parity_hardening", "mc_kernel");
    let spec = common::cinch_corpus::source("stage3_parity_hardening", "mc_spec");
    let main = common::cinch_corpus::source("stage3_parity_hardening", "mc_main");
    let dir = common::project(
        "s3_parity_mc_sep",
        &[
            ("CounterKernel.cinch", &kernel),
            ("CounterSpec.cinch", &spec),
            ("Main.cinch", &main),
        ],
    );
    let exe = common::build(&dir, "Main.cinch", "prog")
        .unwrap_or_else(|e| panic!("separate-module temporal-mc build failed:\n{e}"));
    let (code, stdout, stderr) = run_exe(&exe);
    assert_eq!(code, 0, "stdout={stdout}\nstderr={stderr}");
    common::cleanup(&dir);
}

#[test]
fn separate_module_temporal_mc_falsifies_broken_invariant_via_imported_kernel() {
    let kernel = common::cinch_corpus::source("stage3_parity_hardening", "mc_kernel");
    let bad_spec = common::cinch_corpus::source("stage3_parity_hardening", "mc_bad_spec");
    let dir = common::project(
        "s3_parity_mc_bad",
        &[
            ("CounterKernel.cinch", &kernel),
            ("Main.cinch", &bad_spec),
        ],
    );
    let err = common::build(&dir, "Main.cinch", "prog")
        .expect_err("broken invariant over imported kernel must fail temporal-mc");
    assert!(
        err.contains("falseAlwaysIdle")
            || err.contains("violat")
            || err.contains("invariant")
            || err.contains("counterexample"),
        "expected temporal-mc invariant failure, got:\n{err}"
    );
    common::cleanup(&dir);
}
