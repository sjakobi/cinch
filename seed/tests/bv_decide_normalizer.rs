//! Regression tests for the `BvExpr` algebraic and constant-folding normalizer
//! in `by bv_decide` (masked shifts via `wrapping-shl-u64`/`wrapping-shr-u64`,
//! `zext`/`sext`/`trunc` of constants, compound bitmask identities, and
//! negative soundness counterexamples).

mod common;

use common::cinch_corpus::source;
use common::source_frontend::check_sources;

const SUITE: &str = "bv_decide_normalizer";

#[test]
fn masked_shifts_roundtrip_proves() {
    let text = source(SUITE, "masked_shifts_roundtrip");
    check_sources(text, "Main.cinch")
        .unwrap_or_else(|err| panic!("masked_shifts_roundtrip must prove: {err}"));
}

#[test]
fn zext_sext_trunc_constants_prove() {
    let text = source(SUITE, "zext_sext_trunc_constants");
    check_sources(text, "Main.cinch")
        .unwrap_or_else(|err| panic!("zext_sext_trunc_constants must prove: {err}"));
}

#[test]
fn compound_bitmask_identities_prove() {
    let text = source(SUITE, "compound_bitmask_identities");
    check_sources(text, "Main.cinch")
        .unwrap_or_else(|err| panic!("compound_bitmask_identities must prove: {err}"));
}

#[test]
fn false_masked_shift_is_refused_with_validated_counterexample() {
    let text = source(SUITE, "false_masked_shift_refused");
    let err = check_sources(text, "Main.cinch")
        .expect_err("false_masked_shift_refused must be disproved");
    assert!(
        err.contains("Disproved") && err.contains("validated: true"),
        "expected validated counterexample, got: {err}"
    );
}

#[test]
fn false_sext_mask_is_refused_with_validated_counterexample() {
    let text = source(SUITE, "false_sext_mask_refused");
    let err = check_sources(text, "Main.cinch")
        .expect_err("false_sext_mask_refused must be disproved");
    assert!(
        err.contains("Disproved") && err.contains("validated: true"),
        "expected validated counterexample, got: {err}"
    );
}
