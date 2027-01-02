//! Integration and Stage 3 IR verification suite for Cinch generic conversions
//! (`data/convert` + `meta/derive/convert`).
//!
//! Covers all five design pillars on both the Rust seed and the Stage 3
//! self-hosted compiler:
//!   1. Stratified `From` / `TryFrom` / `As`, non-linear Robinson apartness
//!      (`s # t`), `E-CONVERT-REFL`, and higher-kinded `FromK`.
//!   2. Verified `Prism` / `Iso` laws (`by bv_decide`) including a negative
//!      guard-mutation check on silent truncation, `try-into-err`, and
//!      round-trip `#[rewrite]` fusion.
//!   3. Path-sensitive refinement-upgraded total conversions (`into` under
//!      bounds guards with zero `Result` overhead).
//!   4. Compile-time thin-category coherence audits (`convert-cycle` and
//!      `convert-diamond`, licensed by `Iso` and `FromCommutes`).
//!   5. Closed-world directional `ReprInto` (`retype`), `#[role(...)]`
//!      (absence = `nominal` on `Table` modes and `Map` keys), `O(n) -> O(1)`
//!      `array/map` & `list/map` Stage 3 fusion, and `deriving (Convert)`.

mod common;

use common::cinch_corpus::source;
use common::external_frontend;
use common::source_frontend::{check_sources, emit_ir, run_source};

fn assert_runs_zero(case: &str) {
    let src = source("data_convert", case);
    match run_source(&src) {
        Ok(code) => assert_eq!(code, 0, "case `{case}` exited with {code}"),
        Err(err) => panic!("case `{case}` failed to compile or run:\n{err}"),
    }
}

fn assert_refused_with(case: &str, needle: &str) {
    let src = source("data_convert", case);
    match check_sources(&src, "Main.cinch") {
        Ok(()) => panic!("expected case `{case}` to be refused with `{needle}`, but it succeeded"),
        Err(err) => assert!(
            err.contains(needle),
            "expected case `{case}` diagnostic to contain `{needle}`, got:\n{err}"
        ),
    }
}

#[test]
fn pillar1_stratified_as_apartness_and_fromk() {
    assert_runs_zero("pillar1_stratified_as_apart_and_fromk");
    assert_refused_with("pillar1_poly_as_without_apart_refused", "As");
    assert_refused_with("pillar1_refl_from_concrete_refused", "E-CONVERT-REFL");
    assert_refused_with("pillar1_refl_from_poly_refused", "E-CONVERT-REFL");
}

#[test]
fn pillar2_try_from_prism_laws_and_truncation_mutation_guard() {
    assert_runs_zero("pillar2_try_from_prism_and_fusion");
    assert_refused_with("pillar2_broken_prism_truncation_refused", "bv_decide");
}

#[test]
fn pillar3_refinement_upgraded_total_narrowing() {
    assert_runs_zero("pillar3_refinement_upgraded_into");
    assert_refused_with("pillar3_unguarded_narrow_into_refused", "From");
}

#[test]
fn pillar4_thin_category_cycles_and_diamonds() {
    assert_refused_with("pillar4_unwitnessed_cycle_refused", "W-CONVERT-CYCLE");
    assert_runs_zero("pillar4_witnessed_iso_cycle_ok");
    assert_refused_with("pillar4_unwitnessed_diamond_refused", "W-CONVERT-DIAMOND");
    assert_runs_zero("pillar4_witnessed_diamond_ok");
}

#[test]
fn pillar5_directional_repr_into_roles_derive_convert_and_stage3_map_fusion() {
    assert_runs_zero("pillar5_repr_visibility_roles_and_fusion");
    assert_refused_with("pillar5_private_ctor_reverse_retype_refused", "ReprInto");
    assert_refused_with("pillar5_private_ctor_array_reverse_refused", "ReprInto");
    assert_refused_with("pillar5_unrefined_to_refined_retype_refused", "ReprInto");
    assert_refused_with("pillar5_opaque_type_retype_refused", "ReprInto");
    assert_refused_with("pillar5_table_mode_nominal_refused", "ReprInto");
    assert_refused_with("pillar5_map_key_nominal_refused", "ReprInto");
    assert_refused_with("pillar5_unsound_phantom_role_refused", "phantom");
    assert_refused_with("pillar5_derive_convert_bad_shape_refused", "E-DERIVE-CONVERT-SHAPE");

    // Performance-optimization assertion targets Stage 3 (`AGENTS.md`):
    // `emails-to-strings` (`array/map into es`) must fuse `O(n) -> O(1)` to a
    // direct pointer identity without calling `@cinch_array_map` or `@cinch_array_new`.
    if external_frontend::configured().ok().flatten().is_some() {
        let src = source("data_convert", "pillar5_repr_visibility_roles_and_fusion");
        let ir = emit_ir(&src).expect("emit Stage 3 LLVM IR for pillar5_repr_visibility_roles_and_fusion");
        let mut found_fn = false;
        for chunk in ir.split("define ") {
            let header = chunk.lines().next().unwrap_or("");
            if header.contains("emails") && header.contains("strings") {
                found_fn = true;
                assert!(
                    !chunk.contains("@cinch_array_new") && !chunk.contains("array_47_map"),
                    "Stage 3 `emails-to-strings` (`array/map into es`) must fuse `O(n) -> O(1)` without array allocation or map loop:\n{chunk}"
                );
            }
        }
        assert!(
            found_fn,
            "expected `emails-to-strings` definition in Stage 3 LLVM IR"
        );
    }
}
