//! End-to-end tests for:
//!   1. Compile-time negative testing (`#[compile_fail(...)]`)
//!   2. Automatic vacuity checking (`by bv_decide` hypotheses)
//!   3. Rebranded `Effect.Test.Property` (`Sample`, `MutateValue`, algebraic laws)
//!   4. Compiler-driven Core/AST mutation testing (`#[check_mutations]`,
//!      `#[skip_mutations]`, language-level `#[mutator]` plugins, `bv_decide`
//!      equivalent-mutant filtering, and `cinch mutate --verify` / `--tests`).
//!
//! Routed through `common::source_frontend` so every test runs identically on
//! both the Rust seed and the Stage 3 self-hosted compiler.

mod common;

use common::source_frontend::{check_sources as check_source, run_source};
use std::process::Command;

fn check_with_testing_stdlib(tag: &str, main_src: &str) -> Result<(), String> {
    let dir = common::project(tag, &[("Main.cinch", main_src)]);
    common::drive_with_profile(
        cinch::driver::Mode::Check,
        cinch::check::StageMode::Refresh,
        &dir,
        "Main.cinch",
        None,
        &cinch::core::TargetProfile::native(),
    )
    .map(|_| ())
}

fn run_with_testing_stdlib(tag: &str, main_src: &str) -> Result<i32, String> {
    let dir = common::project(tag, &[("Main.cinch", main_src)]);
    common::drive_with_profile(
        cinch::driver::Mode::Run,
        cinch::check::StageMode::Refresh,
        &dir,
        "Main.cinch",
        None,
        &cinch::core::TargetProfile::native(),
    )
}

#[test]
fn compile_fail_accepts_expected_errors_across_categories_and_erases_from_codegen() {
    let src = common::cinch_corpus::source("negative_and_mutation", "compile_fail_accepts_expected_errors_across_categories_and_erases_from_codegen");

    let code = run_source(src).expect("module with valid #[compile_fail] cases must compile & run");
    assert_eq!(code, 0, "valid runtime code must still execute cleanly");
}

#[test]
fn compile_fail_rejects_unexpected_success_wrong_category_and_invalid_category() {
    // 1. Unexpected success must fail compilation!
    let unexpectedly_ok = common::cinch_corpus::source("negative_and_mutation", "compile_fail_rejects_unexpected_success_wrong_category_and_invalid_category");
    let err = check_source(unexpectedly_ok, "CfUnexpectedOk")
        .expect_err("expected #[compile_fail] on valid fn to fail");
    assert!(
        err.contains("unexpectedly compiled"),
        "expected unexpected-success diagnostic, got: {err}"
    );

    // 2. Wrong category must fail compilation!
    let wrong_cat = common::cinch_corpus::source("negative_and_mutation", "to");
    let err2 = check_source(wrong_cat, "CfWrongCat")
        .expect_err("expected wrong #[compile_fail] category to fail");
    assert!(
        err2.contains("failed in category `type` instead of `proof`"),
        "expected category mismatch diagnostic, got: {err2}"
    );

    // 3. Unknown category must be rejected cleanly with valid category list!
    let bad_cat = common::cinch_corpus::source("negative_and_mutation", "to_2");
    let err3 = check_source(bad_cat, "CfBadCat")
        .expect_err("expected unknown category `rung` to be rejected");
    assert!(
        err3.contains("unknown `#[compile_fail]` category `rung`"),
        "expected unknown-category diagnostic, got: {err3}"
    );
}

#[test]
fn vacuity_checks_catch_unsatisfiable_bv_decide_hypotheses() {
    // 1. Contradictory hypotheses in `by bv_decide` -> rejected as vacuous!
    let vacuous_bv = common::cinch_corpus::source("negative_and_mutation", "vacuity_checks_catch_unsatisfiable_bv_decide_hypotheses");
    let err = check_source(vacuous_bv, "VacuousBv")
        .expect_err("expected contradictory bv_decide hypotheses to be rejected as vacuous");
    assert!(
        err.contains("vacuous proof hypothesis"),
        "expected vacuous hypothesis error, got: {err}"
    );

    // 2. Satisfiable hypothesis + inline #[compile_fail(proof, "vacuous")] self-test -> succeeds!
    let valid_and_negative_vac = common::cinch_corpus::source("negative_and_mutation", "vacuity_checks_catch_unsatisfiable_bv_decide_hypotheses_2");
    check_source(valid_and_negative_vac, "NonVacuousBv")
        .expect("non-vacuous proof and #[compile_fail(proof, \"vacuous\")] must pass");
}

#[test]
fn property_sample_mutate_value_and_algebraic_laws_work_end_to_end() {
    let src = common::cinch_corpus::source("negative_and_mutation", "property_sample_mutate_value_and_algebraic_laws_work_end_to_end");

    let code = run_with_testing_stdlib("prop-laws-demo", src)
        .expect("Effect.Test.Property laws & MutateValue test must compile & run");
    assert_eq!(code, 0, "all Effect.Test.Property algebraic law checks must pass");
}

#[test]
fn check_mutations_and_language_level_mutator_plugins_verify_and_catch_gaps() {
    // 1. Tightly proved function with `#[check_mutations]` passes (all mutants killed)!
    let tight_kernel = common::cinch_corpus::source("negative_and_mutation", "check_mutations_and_language_level_mutator_plugins_verify_and_catch_gaps");
    let code = run_source(tight_kernel)
        .expect("tightly verified #[check_mutations] function must compile & run");
    assert_eq!(code, 0);

    // 2. Weakly proved function with `#[check_mutations]` FAILS compilation with surviving mutant!
    let weak_kernel = common::cinch_corpus::source("negative_and_mutation", "check_mutations_and_language_level_mutator_plugins_verify_and_catch_gaps_2");
    let err = check_source(weak_kernel, "WeakKernel")
        .expect_err("expected weak proof to fail #[check_mutations] with surviving mutant");
    assert!(
        err.contains("surviving non-equivalent mutant"),
        "expected surviving mutant diagnostic, got: {err}"
    );

    // 3. String literal in `mutators = [...]` must be rejected (identifiers only)!
    let string_mutator = common::cinch_corpus::source("negative_and_mutation", "check_mutations_and_language_level_mutator_plugins_verify_and_catch_gaps_3");
    let err_str = check_source(string_mutator, "StringMutatorRejected")
        .expect_err("expected string literal in mutators = [...] to be rejected");
    assert!(
        err_str.contains("language-level identifiers, not string literal"),
        "expected identifier-only error, got: {err_str}"
    );

    // 4. Custom user-defined pure-Cinch `#[mutator]` plugin referenced by language-level identifier!
    let custom_plugin = common::cinch_corpus::source("negative_and_mutation", "check_mutations_and_language_level_mutator_plugins_verify_and_catch_gaps_4");
    let code2 = run_with_testing_stdlib("custom-mutator-ok", custom_plugin)
        .expect("custom pure-Cinch #[mutator] plugin must execute and pass when killed by proof");
    assert_eq!(code2, 0);

    // 5. Same custom `#[mutator]` plugin FAILS when the proof does NOT catch the dropped increment!
    let custom_plugin_uncaught = common::cinch_corpus::source("negative_and_mutation", "check_mutations_and_language_level_mutator_plugins_verify_and_catch_gaps_5");
    let err_custom = check_with_testing_stdlib("custom-mutator-uncaught", custom_plugin_uncaught)
        .expect_err("expected custom #[mutator] plugin mutant to survive and fail #[check_mutations]");
    assert!(
        err_custom.contains("[drop-u8-increment] drop u8 increment"),
        "expected custom mutator plugin label in diagnostic, got: {err_custom}"
    );
}

#[test]
fn cinch_mutate_cli_verify_and_tests_schemata_work_end_to_end() {
    // The staged harness selects its adapter; otherwise exercise the seed CLI.
    let bin = std::env::var_os("CINCH_TEST_COMPILER")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(env!("CARGO_BIN_EXE_cinch")));
    let tmp = std::env::temp_dir().join(format!("cinch_mutate_cli_test_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);

    // 1. `cinch mutate --verify --json`
    let verify_file = tmp.join("VerifyTarget.cinch");
    std::fs::write(
        &verify_file,
        common::cinch_corpus::source("negative_and_mutation", "cinch_mutate_cli_verify_and_tests_schemata_work_end_to_end"),
    )
    .unwrap();

    let out = Command::new(&bin)
        .args(["mutate", "--verify", "--json", verify_file.to_str().unwrap()])
        .output()
        .expect("invoke cinch mutate --verify");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "cinch mutate --verify failed: stdout={stdout} stderr={stderr}"
    );
    assert!(
        stdout.contains("\"survived\":0") && !stdout.contains("\"killed\":0"),
        "expected killed > 0 and survived == 0 in JSON report, got: {stdout}"
    );

    // 2. `cinch mutate --tests --json` (single-binary mutant schemata!)
    let tests_file = tmp.join("RuntimeSchemataTarget.cinch");
    std::fs::write(
        &tests_file,
        common::cinch_corpus::source("negative_and_mutation", "cinch_mutate_cli_verify_and_tests_schemata_work_end_to_end_2"),
    )
    .unwrap();

    let out2 = Command::new(&bin)
        .args([
            "mutate",
            "--tests",
            "--fn",
            "clamp-flag",
            "--mutators",
            "flip-comparison,flip-boolean-branch",
            "--json",
            tests_file.to_str().unwrap(),
        ])
        .output()
        .expect("invoke cinch mutate --tests");
    let stdout2 = String::from_utf8_lossy(&out2.stdout);
    let stderr2 = String::from_utf8_lossy(&out2.stderr);
    assert!(
        out2.status.success(),
        "cinch mutate --tests failed: stdout={stdout2} stderr={stderr2}"
    );
    assert!(
        stdout2.contains("\"survived\":0") && !stdout2.contains("\"killed\":0"),
        "expected runtime mutant schemata to kill all mutants, got: {stdout2}"
    );

    // Imported, aliased identifiers execute the same checked plugin in the CLI.
    let plugin_file = tmp.join("PluginTarget.cinch");
    std::fs::write(&plugin_file, common::cinch_corpus::source("negative_and_mutation", "cinch_mutate_cli_verify_and_tests_schemata_work_end_to_end_3")).unwrap();
    let plugin = Command::new(&bin)
        .args(["mutate", "--verify", "--json", plugin_file.to_str().unwrap()])
        .output().expect("invoke imported mutator plugin");
    let plugin_stdout = String::from_utf8_lossy(&plugin.stdout);
    let plugin_stderr = String::from_utf8_lossy(&plugin.stderr);
    assert!(!plugin.status.success() && plugin_stdout.contains("\"survived\":1"),
        "uncaught imported plugin must produce one surviving mutant: {plugin_stdout} {plugin_stderr}");
    let plugin_runtime = Command::new(&bin)
        .args(["mutate", "--tests", "--fn", "default-colour", "--json", plugin_file.to_str().unwrap()])
        .output().expect("execute domain value mutation");
    let plugin_runtime_stdout = String::from_utf8_lossy(&plugin_runtime.stdout);
    let plugin_runtime_stderr = String::from_utf8_lossy(&plugin_runtime.stderr);
    assert!(plugin_runtime.status.success() && plugin_runtime_stdout.contains("\"killed\":1"),
        "Finite/Sample/MutateValue ADT plugin must execute and be caught: {plugin_runtime_stdout} {plugin_runtime_stderr}");

    // A branch mutant that loops must be bounded and never reported as killed.
    let timeout_file = tmp.join("TimeoutTarget.cinch");
    std::fs::write(&timeout_file, common::cinch_corpus::source("negative_and_mutation", "cinch_mutate_cli_verify_and_tests_schemata_work_end_to_end_4")).unwrap();
    let timeout = Command::new(&bin)
        .env("CINCH_MUTANT_TIMEOUT_SECONDS", "1")
        .args(["mutate", "--tests", "--fn", "countdown", "--mutators",
            "flip-boolean-branch", "--json", timeout_file.to_str().unwrap()])
        .output().expect("invoke bounded runtime mutation");
    let timeout_stdout = String::from_utf8_lossy(&timeout.stdout);
    let timeout_stderr = String::from_utf8_lossy(&timeout.stderr);
    assert!(!timeout.status.success() && timeout_stdout.contains("\"timed_out\":1"),
        "looping mutant must time out without becoming a killed mutant: {timeout_stdout} {timeout_stderr}");
    let _ = std::fs::remove_dir_all(&tmp);
}
