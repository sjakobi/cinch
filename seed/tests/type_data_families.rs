//! Integration tests for Cinch type families, data families, GADT branch
//! refinement, and rank-polymorphic N-dimensional arrays (`Data.Array.ND`).

mod common;

use std::process::Command;

const SOURCES: &[(&str, &str)] = &[
    ("data/array.cinch", include_str!("../../packages/stdlib/data/array.cinch")),
    ("data/array/packed.cinch", include_str!("../../packages/stdlib/data/array/packed.cinch")),
    ("data/tensor.cinch", include_str!("../../packages/stdlib/data/tensor.cinch")),
    ("data/columnar.cinch", include_str!("../../packages/stdlib/data/columnar.cinch")),
    ("data/array/compute.cinch", include_str!("../../packages/stdlib/data/array/compute.cinch")),
    ("data/array/nd.cinch", include_str!("../../packages/stdlib/data/array/nd.cinch")),
];

fn run_cinch(tag: &str, extra_modules: &[(&str, &str)], main_src: &str) {
    let mut sources = SOURCES.to_vec();
    sources.extend_from_slice(extra_modules);
    sources.push(("Main.cinch", main_src));
    let dir = common::project(tag, &sources);
    let exe = common::build(&dir, "Main.cinch", "program").expect("build program");
    let out = Command::new(&exe)
        .env("CINCH_RC_DEBUG", "1")
        .env("CINCH_LEAK_CHECK", "1")
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(0),
        "tag={tag}\nstdout:\n{stdout}\nstderr:\n{stderr}\ndir: {}",
        dir.display()
    );
    assert!(stderr.contains("leaked=0"), "tag={tag}: blocks leaked\nstderr:\n{stderr}");
    common::cleanup(&dir);
}

fn expect_build_error(tag: &str, extra_modules: &[(&str, &str)], main_src: &str, expected_substrings: &[&str]) {
    let mut sources = SOURCES.to_vec();
    sources.extend_from_slice(extra_modules);
    sources.push(("Main.cinch", main_src));
    let dir = common::project(tag, &sources);
    let res = common::build(&dir, "Main.cinch", "program");
    common::cleanup(&dir);
    let err = match res {
        Ok(exe) => panic!("tag={tag}: expected compile error, but succeeded producing {}", exe.display()),
        Err(e) => e,
    };
    for sub in expected_substrings {
        assert!(
            err.to_lowercase().contains(&sub.to_lowercase()),
            "tag={tag}: expected error containing `{sub}`, got:\n{err}"
        );
    }
}

#[test]
fn closed_and_open_type_families_reduce_types_and_nats() {
    run_cinch(
        "tf_closed_open",
        &[(
            "Ext.cinch",
            common::cinch_corpus::source("type_data_families", "closed_and_open_type_families_reduce_types_and_nats"),
        )],
        common::cinch_corpus::source("type_data_families", "closed_and_open_type_families_reduce_types_and_nats_2"),
    );
}

/// A higher-kinded-data row module: `Col ctx n a` is the raw or counted
/// field type at `ResultCtx` and a column reference at `ExprCtx s`.
fn row_family_module_src() -> &'static str { common::cinch_corpus::source("type_data_families", "row_family_module") }

/// A record or sum whose field types are type family applications over
/// its parameters (a higher-kinded-data row) lays out each such field by
/// the reduced type at the instantiation: `Col ResultCtx Required I32` is a
/// raw `I32` word, `Col (ExprCtx s) n a` a counted block. The field values
/// are even, so a raw word the block mistakenly counts is dereferenced as a
/// pointer when the block is dropped rather than skipped as an immediate.
#[test]
fn family_typed_fields_take_their_class_from_the_instantiation() {
    run_cinch(
        "tf_family_fields",
        &[(
            "Row.cinch",
            row_family_module_src(),
        )],
        common::cinch_corpus::source("type_data_families", "family_typed_fields_take_their_class_from_the_instantiation"),
    );
}

/// Generic code over the context runs as a copy specialized at each
/// instantiation, which reduces the family: a reader at `ResultCtx` (a raw
/// `I32`) and at `ExprCtx s` (a counted column reference), a generic
/// constructor wrapper, a generic function mapped over a list from another
/// generic function, one held in a record, and one used before it is
/// defined. The values drop without leaks.
#[test]
fn generic_code_over_family_typed_fields_runs_at_each_instantiation() {
    run_cinch(
        "tf_family_generic",
        &[("Row.cinch", row_family_module_src())],
        common::cinch_corpus::source("type_data_families", "generic_code_over_family_typed_fields_runs_at_each_instantiation"),
    );
}

#[test]
fn type_and_data_family_errors_are_diagnosed() {
    // 1. Adding `type instance` to a closed type family is rejected.
    expect_build_error(
        "tf_err_closed_inst",
        &[],
        common::cinch_corpus::source("type_data_families", "type_and_data_family_errors_are_diagnosed"),
        &["closed type family"],
    );

    // 2. Overlapping `type instance` for an open type family is rejected.
    expect_build_error(
        "tf_err_overlap_type",
        &[],
        common::cinch_corpus::source("type_data_families", "type_and_data_family_errors_are_diagnosed_2"),
        &["overlapping"],
    );

    // 3. Overlapping `data instance` for an open data family is rejected.
    expect_build_error(
        "tf_err_overlap_data",
        &[],
        common::cinch_corpus::source("type_data_families", "type_and_data_family_errors_are_diagnosed_3"),
        &["overlapping"],
    );

    // 4. Impossible arm on a data family is rejected (SWZ cannot build ShapeWitness (Dim 3 Z)).
    expect_build_error(
        "df_err_impossible_arm",
        &[],
        common::cinch_corpus::source("type_data_families", "type_and_data_family_errors_are_diagnosed_4"),
        &["impossible arm"],
    );

    // 5. Using a Nat-returning type family in a Type position is rejected.
    expect_build_error(
        "tf_err_nat_in_type_pos",
        &[],
        common::cinch_corpus::source("type_data_families", "type_and_data_family_errors_are_diagnosed_5"),
        &["index value"],
    );

    // 6. Non-terminating type family terminates safely via fuel bound (does not hang).
    expect_build_error(
        "tf_err_nonterm_fuel",
        &[],
        common::cinch_corpus::source("type_data_families", "type_and_data_family_errors_are_diagnosed_6"),
        &["mismatch"],
    );
}

#[test]
fn nd_array_static_shape_and_reshape_checks_reject_mismatches() {
    // 1. Statically invalid reshape: 2x3x4 (size 24) -> 5x5 (size 25) rejected at compile time!
    expect_build_error(
        "nd_err_bad_reshape",
        &[],
        common::cinch_corpus::source("type_data_families", "nd_array_static_shape_and_reshape_checks_reject_mismatches"),
        &["24", "25"],
    );

    // 2. Statically mismatched N-D shapes in dot product: 2x3 vs 3x2 rejected at compile time!
    expect_build_error(
        "nd_err_bad_dot_shape",
        &[],
        common::cinch_corpus::source("type_data_families", "nd_array_static_shape_and_reshape_checks_reject_mismatches_2"),
        &["mismatch"],
    );
}

#[test]
fn nd_array_rank_polymorphic_0d_1d_2d_3d_4d_end_to_end() {
    run_cinch(
        "nd_e2e_01234d",
        &[],
        common::cinch_corpus::source("type_data_families", "nd_array_rank_polymorphic_0d_1d_2d_3d_4d_end_to_end"),
    );
}

#[test]
fn nd_array_tensor_boundary_stencil_and_histogram_across_ranks() {
    run_cinch(
        "nd_tensor_stencil_hist",
        &[],
        common::cinch_corpus::source("type_data_families", "nd_array_tensor_boundary_stencil_and_histogram_across_ranks"),
    );
}

#[test]
fn ndarray_type_level_dim_list_3d_end_to_end() {
    run_cinch(
        "ndarray_dim_list_3d",
        &[],
        common::cinch_corpus::source("type_data_families", "ndarray_type_level_dim_list_3d_end_to_end"),
    );
}

#[test]
fn promoted_data_types_string_literals_and_type_level_arithmetic() {
    run_cinch(
        "promoted_data_and_lits",
        &[(
            "Layouts.cinch",
            common::cinch_corpus::source("type_data_families", "promoted_data_types_string_literals_and_type_level_arithmetic"),
        )],
        common::cinch_corpus::source("type_data_families", "promoted_data_types_string_literals_and_type_level_arithmetic_2"),
    );
}

#[test]
fn promoted_data_and_ndarray_compile_time_rejections() {
    // 1. Shape mismatch between `NDArray [(10, Int32), (20, Int32)]` and `[(10, Int32), (21, Int32)]`.
    expect_build_error(
        "nd_err_list_shape_mismatch",
        &[],
        common::cinch_corpus::source("type_data_families", "promoted_data_and_ndarray_compile_time_rejections"),
        &["20", "21"],
    );

    // 2. Reshape size mismatch on `NDArray`: 10*20 = 200 /= 10*21 = 210.
    expect_build_error(
        "nd_err_list_reshape_size",
        &[],
        common::cinch_corpus::source("type_data_families", "promoted_data_and_ndarray_compile_time_rejections_2"),
        &["200", "210"],
    );

    // 3. Kind error: passing `[10, 20]` (`List Nat`) where `List (Nat, Type)` is required.
    expect_build_error(
        "nd_err_kind_list_nat_not_pair",
        &[],
        common::cinch_corpus::source("type_data_families", "promoted_data_and_ndarray_compile_time_rejections_3"),
        &["numeral", "expected"],
    );

    // 4. Kind error: swapped tuple component kinds `[(Int32, 10)]` instead of `[(10, Int32)]`.
    expect_build_error(
        "nd_err_kind_swapped_tuple",
        &[],
        common::cinch_corpus::source("type_data_families", "promoted_data_and_ndarray_compile_time_rejections_4"),
        &["index"],
    );

    // 5. Kind error: passing a plain type `Int32` where `List (Nat, Type)` is expected.
    expect_build_error(
        "nd_err_kind_plain_type",
        &[],
        common::cinch_corpus::source("type_data_families", "promoted_data_and_ndarray_compile_time_rejections_5"),
        &["not a promoted value"],
    );

    // 6. Kind error: wrong promoted data constructor (`Some 1` where `Layout` is expected).
    expect_build_error(
        "nd_err_kind_wrong_ctor",
        &[],
        common::cinch_corpus::source("type_data_families", "promoted_data_and_ndarray_compile_time_rejections_6"),
        &["promoted constructor", "expected"],
    );
}

/// A record literal of a higher-kinded record checks its fields at the
/// expected instantiation, as the positional constructor does: at
/// `R ResultCtx` the field type `Col ResultCtx (ColSpec NotNull w I32)`
/// reduces to `I32`, so `R { a = 7 }` checks like `R 7`.
#[test]
fn a_record_literal_checks_fields_at_the_expected_context() {
    run_cinch(
        "hkd_record_literal",
        &[],
        common::cinch_corpus::source("type_data_families", "a_record_literal_checks_fields_at_the_expected_context"),
    );
}

#[test]
fn nested_family_results_select_wide_and_word_calling_conventions() {
    // The first equation reduces through a nullary family. The catch-all
    // equation for the other argument must still produce a single word.
    let source = common::cinch_corpus::source(
        "type_data_families", "nested_family_results_select_wide_and_word_calling_conventions",
    );
    let ir = common::source_frontend::emit_ir(source).expect("emit nested family calls");
    for (name, ty) in [("preserve", "i128"), ("fallback", "i64")] {
        let signature = format!(".{name}\"({ty} ");
        assert!(
            ir.lines().any(|line| {
                line.starts_with("define ") && line.contains(&format!(" {ty} @")) && line.contains(&signature)
            }),
            "missing {ty} argument and return type for {name}"
        );
    }
    assert_eq!(common::source_frontend::run_source(source).unwrap(), 42);
}
