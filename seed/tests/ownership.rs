//! Ownership, usage, sharing and region tests (P5): the `%0`/`%1`/
//! `%aff`/`%many` usage discipline, the `Copy` class and `copyOut`,
//! `Ref`/`Mut` borrows with region escape checking, and the thunk
//! multiplicity discipline. See `../design/ownership-and-usage.md`.

mod common;

use common::source_frontend::{check_sources, run_source, run_source_io};

fn expect_ok(name: &str, src: &str, expected: i32) {
    match run_source(src) {
        Ok(code) => assert_eq!(code, expected, "{name}: expected exit {expected}, got {code}"),
        Err(e) => panic!("{name}: compilation failed: {e}"),
    }
}

fn expect_err(name: &str, src: &str, needles: &[&str]) {
    match check_sources(src, "<test>") {
        Ok(_) => panic!(
            "{name}: expected an error containing {needles:?}, but the program checked"
        ),
        Err(e) => {
            let msg = e.to_string();
            for n in needles {
                assert!(
                    msg.contains(n),
                    "{name}: error {msg:?} does not contain {n:?}"
                );
            }
        }
    }
}

// ------------------------------------------------------------ multiplicities

#[test]
fn strict_aliases_preserve_linear_and_affine_usage() {
    for multiplicity in ["%1", "%aff"] {
        expect_err(
            "alias-double-use",
            &common::cinch_corpus::fill(&common::cinch_corpus::source("ownership", "strict_aliases_preserve_linear_and_affine_usage"), &[("_n_multiplicity", &(multiplicity).to_string())]),
            &["used 2 time"],
        );
    }
    expect_err(
        "linear-alias-drop",
        common::cinch_corpus::source("ownership", "strict_aliases_preserve_linear_and_affine_usage_2"),
        &["multiplicity %1", "never used"],
    );
    expect_ok(
        "linear-alias-branch",
        common::cinch_corpus::source("ownership", "strict_aliases_preserve_linear_and_affine_usage_3"),
        0,
    );
}

#[test]
fn branch_local_linear_lambda_parameters_keep_their_lexical_scope() {
    expect_ok(
        "branch-local-linear-lambdas",
        common::cinch_corpus::source("ownership", "branch_local_linear_lambda_parameters_keep_their_lexical_scope"),
        0,
    );
    expect_err(
        "linear-lambda-still-needs-every-inner-path",
        common::cinch_corpus::source("ownership", "branch_local_linear_lambda_parameters_keep_their_lexical_scope_2"),
        &["multiplicity %1"],
    );
    expect_err(
        "outer-linear-capture-still-needs-every-outer-path",
        common::cinch_corpus::source("ownership", "branch_local_linear_lambda_parameters_keep_their_lexical_scope_3"),
        &["multiplicity %1"],
    );
}

#[test]
fn linear_double_use_is_rejected() {
    expect_err(
        "linear-double-use",
        common::cinch_corpus::source("ownership", "linear_double_use_is_rejected"),
        &["multiplicity %1", "used 2 time"],
    );
}

#[test]
fn linear_use_once_per_if_branch_is_accepted() {
    expect_ok(
        "linear-per-branch",
        common::cinch_corpus::source("ownership", "linear_use_once_per_if_branch_is_accepted"),
        0,
    );
}

#[test]
fn linear_use_once_per_case_branch_is_accepted() {
    expect_ok(
        "linear-per-case-branch",
        common::cinch_corpus::source("ownership", "linear_use_once_per_case_branch_is_accepted"),
        0,
    );
}

#[test]
fn linear_dropped_on_one_path_is_rejected() {
    expect_err(
        "linear-dropped",
        common::cinch_corpus::source("ownership", "linear_dropped_on_one_path_is_rejected"),
        &["multiplicity %1", "unused on some path"],
    );
}

#[test]
fn erased_use_is_rejected_and_non_use_is_accepted() {
    expect_err(
        "erased-used",
        common::cinch_corpus::source("ownership", "erased_use_is_rejected_and_non_use_is_accepted"),
        &["multiplicity %0", "used 1 time"],
    );
    expect_ok(
        "erased-unused",
        common::cinch_corpus::source("ownership", "erased_use_is_rejected_and_non_use_is_accepted_2"),
        0,
    );
}

#[test]
fn erased_argument_has_no_worker_word() {
    let src = common::cinch_corpus::source("ownership", "erased_argument_has_no_worker_word");
    let ir = common::source_frontend::emit_ir(src).expect("emit erased worker");
    // The self-hosted frontend escapes the hyphen and names SSA values
    // differently. Both must emit a nullary worker and a zero-argument call.
    assert!(ir.lines().any(|line| {
        line.starts_with("define ") && (line.contains(r#".discard-word"()"#)
            || line.contains(r#".discard$2dword"()"#))
    }), "discard-word must have no runtime parameters");
    assert!(ir.lines().any(|line| {
        line.contains("call i64 @__apply(i64 %") && line.contains(", i64 0, ptr ")
    }), "erased application must pass zero arguments");
    assert!(!ir.contains("928374615"));
    expect_ok("zero-word-worker", src, 7);
}

#[test]
fn erased_arrows_preserve_curried_stages_and_counted_captures() {
    expect_ok(
        "curried-erasure",
        common::cinch_corpus::source("ownership", "erased_arrows_preserve_curried_stages_and_counted_captures"),
        0,
    );
}

#[test]
fn erased_boundary_preserves_the_callees_effects() {
    let src = common::cinch_corpus::source("ownership", "erased_boundary_preserves_the_callees_effects");
    let (code, stdout) = run_source_io(src, b"").expect("run erased IO call");
    assert_eq!((code, stdout.as_str()), (0, "ping"));
}

#[test]
fn erased_operand_must_typecheck_and_be_pure() {
    expect_err(
        "wrong-erased-operand-type",
        common::cinch_corpus::source("ownership", "erased_operand_must_typecheck_and_be_pure"),
        &["I64", "Bool"],
    );
    expect_err(
        "effectful-erased-operand",
        common::cinch_corpus::source("ownership", "erased_operand_must_typecheck_and_be_pure_2"),
        &["multiplicity %0", "erased argument cannot perform effects"],
    );
}

#[test]
fn affine_double_use_is_rejected() {
    expect_err(
        "affine-double-use",
        common::cinch_corpus::source("ownership", "affine_double_use_is_rejected"),
        &["multiplicity %aff", "used 2 time"],
    );
    expect_ok(
        "affine-drop-or-use",
        common::cinch_corpus::source("ownership", "affine_double_use_is_rejected_2"),
        0,
    );
}

#[test]
fn unrestricted_use_is_free() {
    expect_ok(
        "unrestricted",
        common::cinch_corpus::source("ownership", "unrestricted_use_is_free"),
        0,
    );
}

#[test]
fn unannotated_binders_default_to_unrestricted() {
    // Unannotated parameters are unrestricted in this slice (decision
    // D15): previously checked programs keep their meaning.
    expect_ok(
        "default-many",
        common::cinch_corpus::source("ownership", "unannotated_binders_default_to_unrestricted"),
        0,
    );
}

// ------------------------------------------------------------ the Copy class

#[test]
fn copy_class_from_the_vector_filter_shape_works() {
    // The shape of examples/source/02-vector-filter.cinch with plain types:
    // borrow matching yields references, `copyOut` copies out of a borrow
    // with `Copy` evidence, and the recursive call reuses the predicate
    // and the tail borrow.
    expect_ok(
        "filter-shape",
        common::cinch_corpus::source("ownership", "copy_class_from_the_vector_filter_shape_works"),
        0,
    );
}

#[test]
fn copy_dictionaries_follow_the_carrier_through_polymorphic_calls() {
    let duplicate = common::cinch_corpus::source("ownership", "copy_dictionaries_follow_the_carrier_through_polymorphic_calls");
    expect_ok(
        "tuple-copy-dictionary",
        common::cinch_corpus::source("ownership", "copy_dictionaries_follow_the_carrier_through_polymorphic_calls_5"),
        0,
    );
    for (name, declaration) in [
        ("bytes", common::cinch_corpus::source("ownership", "copy_dictionaries_follow_the_carrier_through_polymorphic_calls_2")),
        ("abstract", common::cinch_corpus::source("ownership", "copy_dictionaries_follow_the_carrier_through_polymorphic_calls_3")),
    ] {
        let source = common::cinch_corpus::fill(&common::cinch_corpus::source("ownership", "copy_dictionaries_follow_the_carrier_through_polymorphic_calls_4"), &[("_n_duplicate", &(duplicate).to_string()), ("_n_declaration", &(declaration).to_string())]);
        expect_err(name, &source, &["no Copy evidence"]);
    }
}

#[test]
fn copy_class_is_structural_and_not_user_extensible() {
    expect_err(
        "copy-no-evidence",
        common::cinch_corpus::source("ownership", "copy_class_is_structural_and_not_user_extensible"),
        &["no Copy evidence"],
    );
    expect_err(
        "copy-class-cannot-be-declared",
        common::cinch_corpus::source("ownership", "copy_class_is_structural_and_not_user_extensible_2"),
        &["compiler-known class"],
    );
    expect_err(
        "copy-class-has-no-instances",
        common::cinch_corpus::source("ownership", "copy_class_is_structural_and_not_user_extensible_3"),
        &["compiler-known class"],
    );
}

#[test]
fn copy_out_coheres_with_multiplicity() {
    // Copying duplicates a value; a linear value must not be duplicated
    // (ownership and usage design, sections 2 and 3).
    expect_err(
        "copy-out-linear",
        common::cinch_corpus::source("ownership", "copy_out_coheres_with_multiplicity"),
        &["multiplicity %1", "copyOut"],
    );
    expect_err(
        "copy-out-affine-alias",
        common::cinch_corpus::source("ownership", "copy_out_coheres_with_multiplicity_2"),
        &["multiplicity %aff", "copyOut"],
    );
    expect_err(
        "copy-out-linear-projection",
        common::cinch_corpus::source("ownership", "copy_out_coheres_with_multiplicity_3"),
        &["multiplicity %1", "copyOut"],
    );
    expect_ok(
        "copy-out-borrowed-linear-argument",
        common::cinch_corpus::source("ownership", "copy_out_coheres_with_multiplicity_4"),
        0,
    );
}

// ------------------------------------------------------------ regions and borrows

#[test]
fn returning_polymorphic_calls_keep_loan_paths_live() {
    for name in [
        "loan_return_ask_plain_if",
        "loan_return_ask_resume",
        "loan_return_ask_nested",
        "loan_return_higher_rank",
        "loan_return_higher_rank_guard",
    ] {
        let source = common::cinch_corpus::source("ownership", name);
        expect_err(name, source, &["consumed"]);
    }
    let safe = common::cinch_corpus::source("ownership", "loan_return_ask_safe");
    check_sources(safe, "<test>").unwrap_or_else(|error| panic!("loan_return_ask_safe: {error}"));
}

#[test]
fn scoped_borrow_is_accepted() {
    // A borrow introduced by `borrow` and consumed by `copyOut` in the
    // region's scope.
    expect_ok(
        "scoped-borrow",
        common::cinch_corpus::source("ownership", "scoped_borrow_is_accepted"),
        0,
    );
    // A memo demand's borrow is copied out inside the group's scope.
    expect_ok(
        "scoped-demand",
        common::cinch_corpus::source("ownership", "scoped_borrow_is_accepted_2"),
        0,
    );
}

#[test]
fn borrow_escape_is_rejected() {
    expect_err(
        "demand-escape",
        common::cinch_corpus::source("ownership", "borrow_escape_is_rejected"),
        &["region", "escape"],
    );
    expect_err(
        "cell-capture-escape",
        common::cinch_corpus::source("ownership", "borrow_escape_is_rejected_2"),
        &["region", "escape"],
    );
}

#[test]
fn borrow_of_a_body_temporary_cannot_have_a_caller_region() {
    // The signature quantifies `region`, so the caller names it and
    // supplies the place that lives in it. `borrow` lends a place the
    // body builds, and that place dies with the call, so no value with a
    // caller region can hold one: the result type is inhabited by a
    // place the caller passes in (ownership and usage design, section 4).
    expect_err(
        "borrowed-temporary-escapes",
        common::cinch_corpus::source("ownership", "borrow_of_a_body_temporary_cannot_have_a_caller_region"),
        &["region escape", "signature", "borrow"],
    );
    // The same hole through a `Mut` borrow: the copied sum is a temporary
    // too, even though its operand is a caller parameter.
    expect_err(
        "mut-borrowed-temporary-escapes",
        common::cinch_corpus::source("ownership", "borrow_of_a_body_temporary_cannot_have_a_caller_region_2"),
        &["region escape", "borrow"],
    );
}

#[test]
fn borrows_from_caller_regions_still_check() {
    // A borrow built where the region is not the signature's is a
    // temporary inside the callee's own scope, and a borrow the caller
    // passes in is reborrowed nowhere: what the rule forbids is only a
    // body-made place wearing a caller region.
    expect_ok(
        "caller-region-borrow",
        common::cinch_corpus::source("ownership", "borrows_from_caller_regions_still_check"),
        0,
    );
}

#[test]
fn borrow_matching_yields_field_borrows() {
    // The core notation table's `first`: matching a borrowed value binds
    // references to the fields, and the result may be a borrow of the
    // same region (core specification, section 1).
    expect_ok(
        "first-borrow",
        common::cinch_corpus::source("ownership", "borrow_matching_yields_field_borrows"),
        0,
    );
}

#[test]
fn nested_borrowed_patterns_preserve_the_field_region_and_require_copy() {
    let source = common::cinch_corpus::source("ownership", "nested_borrowed_patterns_preserve_the_field_region_and_require_copy");
    expect_ok("nested-shared-field", source, 42);
    let owned = source.replace("-> Ref region a\n", "-> a\n");
    expect_err("borrowed-field-is-not-an-owned-value", &owned, &["mismatch", "Ref"]);
}

#[test]
fn failed_guards_keep_moves_and_live_borrows() {
    let source = |name| common::cinch_corpus::source("ownership", name);
    for name in [
        "case_guard_move_borrow",
        "case_guard_chain_borrow",
        "case_guard_alias_wild",
        "case_guard_affine_move_borrow",
        "case_guard_nested_case_move",
        "case_guard_nested_payload_borrow",
        "case_guard_exclusive_borrow",
        "case_guard_split_borrow",
        "case_guard_abort_in_borrowing_call_bypass",
        "equation_guard_move_borrow",
        "equation_guard_other_arg_borrow",
        "equation_guard_where_move_borrow",
        "equation_guard_retained_ref",
        "equation_guard_child_move_borrow",
        "equation_guard_sibling_borrow",
    ] {
        expect_err(name, source(name), &["consumed"]);
    }
    let live = "case_guard_live_ref";
    expect_err(live, source(live), &["active `Ref` borrow"]);
    let opened = "case_guard_open_definite";
    expect_err(opened, source(opened), &["use of consumed value"]);
}

#[test]
fn failed_guards_preserve_disjoint_and_diverging_paths() {
    for name in [
        "case_guard_split_valid",
        "case_guard_disjoint_ref",
        "case_guard_abort_in_borrowing_call",
        "equation_guard_sibling_covered",
        "equation_guard_expired_ref",
    ] {
        check_sources(common::cinch_corpus::source("ownership", name), "<test>")
            .unwrap_or_else(|error| panic!("{name}: {error}"));
    }
}

#[test]
fn exclusive_borrows_are_lexically_unique() {
    expect_err(
        "two-mut-borrows",
        common::cinch_corpus::source("ownership", "exclusive_borrows_are_lexically_unique"),
        &["region", "exclusive"],
    );
    expect_err(
        "ref-with-mut-borrow",
        common::cinch_corpus::source("ownership", "exclusive_borrows_are_lexically_unique_2"),
        &["region", "exclusive"],
    );
}

// ------------------------------------------------------------ records and places

#[test]
fn temporary_projection_preserves_linear_field_obligations() {
    for case in [
        "temporary_projection_direct",
        "temporary_projection_let",
        "temporary_projection_case",
        "temporary_projection_if",
        "temporary_projection_guard",
        "temporary_projection_nested",
        "temporary_projection_call",
        "temporary_projection_deferred",
        "temporary_projection_closure",
        "temporary_projection_closure_direct",
        "temporary_projection_closure_generic",
        "temporary_projection_closure_call",
    ] {
        let source = common::cinch_corpus::source("ownership", case);
        expect_err(case, source, &["multiplicity %1", "never used"]);
    }
    for case in [
        "temporary_projection_split",
        "temporary_projection_mixed",
        "temporary_projection_borrow",
        "temporary_projection_closure_keep",
    ] {
        let source = common::cinch_corpus::source("ownership", case);
        check_sources(source, "Main.cinch").unwrap_or_else(|e| panic!("{case}: {e}"));
    }
}

#[test]
fn linear_record_disjoint_projections_split_once() {
    // The shape of examples/source/06-counter-upgrade.cinch: `c.base` and
    // `c.delta` are disjoint places of the record, one split of a `%1`
    // value (ownership and usage design, section 2).
    expect_ok(
        "linear-record",
        common::cinch_corpus::source("ownership", "linear_record_disjoint_projections_split_once"),
        0,
    );
    expect_err(
        "linear-record-repeated-place",
        common::cinch_corpus::source("ownership", "linear_record_disjoint_projections_split_once_2"),
        &["multiplicity %1", "used 2 time"],
    );
}

// ------------------------------------------------------------ thunk discipline

#[test]
fn linear_thunk_is_forced_exactly_once() {
    expect_err(
        "linear-thunk-twice",
        common::cinch_corpus::source("ownership", "linear_thunk_is_forced_exactly_once"),
        &["multiplicity %1", "used 2 time"],
    );
    expect_err(
        "linear-thunk-never",
        common::cinch_corpus::source("ownership", "linear_thunk_is_forced_exactly_once_2"),
        &["multiplicity %1", "never used"],
    );
    expect_ok(
        "linear-thunk-once",
        common::cinch_corpus::source("ownership", "linear_thunk_is_forced_exactly_once_3"),
        0,
    );
}

#[test]
fn affine_thunk_is_forced_at_most_once() {
    expect_err(
        "affine-thunk-twice",
        common::cinch_corpus::source("ownership", "affine_thunk_is_forced_at_most_once"),
        &["multiplicity %aff", "used 2 time"],
    );
    expect_ok(
        "affine-thunk-drop-or-force",
        common::cinch_corpus::source("ownership", "affine_thunk_is_forced_at_most_once_2"),
        0,
    );
}

#[test]
fn unannotated_thunk_defaults_to_affine() {
    // A thunk is used at `%1` or `%aff` by default (laziness and
    // reclamation specification, section 3); the default is `%aff`.
    expect_err(
        "default-thunk-twice",
        common::cinch_corpus::source("ownership", "unannotated_thunk_defaults_to_affine"),
        &["multiplicity %aff", "used 2 time"],
    );
}

#[test]
fn linear_thunk_forced_once_per_branch_is_accepted() {
    expect_ok(
        "thunk-per-branch",
        common::cinch_corpus::source("ownership", "linear_thunk_forced_once_per_branch_is_accepted"),
        0,
    );
}


#[test]
fn annotated_linear_lambda_owns_its_parameter_inside_its_body() {
    for case in [
        "annotated_linear_lambda_owns_its_parameter_inside_its_body",
        "annotated_linear_lambda_owns_its_parameter_inside_its_body_2",
    ] {
        expect_ok(case, common::cinch_corpus::source("ownership", case), 42);
    }
}

#[test]
fn linear_lambda_parameter_still_cannot_be_captured_duplicated_or_dropped() {
    for case in [
        "linear_lambda_parameter_still_cannot_be_captured_duplicated_or_dropped",
        "linear_lambda_parameter_still_cannot_be_captured_duplicated_or_dropped_2",
        "linear_lambda_parameter_still_cannot_be_captured_duplicated_or_dropped_3",
    ] {
        expect_err(case, common::cinch_corpus::source("ownership", case), &["multiplicity %1"]);
    }
}

#[test]
fn closure_usage_is_independent_of_argument_usage() {
    for case in ["closure_once", "closure_domain", "closure_affine", "closure_lambda", "closure_tuple"] {
        expect_ok(case, common::cinch_corpus::source("ownership", case), 0);
    }
}

#[test]
fn linear_closure_transfers_the_effectful_capture_once() {
    let source = common::cinch_corpus::source("ownership", "closure_effect");
    let (code, stdout) = run_source_io(source, b"").expect("run linear callback");
    assert_eq!((code, stdout.as_str()), (0, "released\n"));
}

#[test]
fn effectful_calls_can_return_restricted_closures() {
    let case = "closure_effect_result";
    expect_ok(case, common::cinch_corpus::source("ownership", case), 0);
    for case in ["closure_effect_result_twice", "closure_effect_result_weaken"] {
        expect_err(case, common::cinch_corpus::source("ownership", case), &["multiplicity %1"]);
    }
}

#[test]
fn restricted_closures_reject_duplication_dropping_and_weakening() {
    for (case, message) in [
        ("closure_dropped", "multiplicity %1"),
        ("closure_twice", "multiplicity %1"),
        ("closure_affine_twice", "multiplicity %aff"),
        ("closure_builtin_twice", "multiplicity %1"),
        ("closure_weaken", "multiplicity %1"),
        ("closure_lambda_weaken", "multiplicity %1"),
        ("closure_invalid", "closure multiplicity"),
    ] {
        expect_err(case, common::cinch_corpus::source("ownership", case), &[message]);
    }
}

#[test]
fn closure_bounds_survive_separate_compilation() {
    let check = |client| {
        common::source_frontend::check_package_client(
            common::cinch_corpus::source("ownership", "closure_package"),
            "Actions",
            common::cinch_corpus::source("ownership", client),
        )
    };
    check("closure_client").expect("transfer an imported closure to a linear callback");
    for (client, bound) in [
        ("closure_client_twice", "multiplicity %1"),
        ("closure_client_affine_twice", "multiplicity %aff"),
    ] {
        match check(client) {
            Ok(_) => panic!("{client}: called a restricted imported closure twice"),
            Err(error) => assert!(error.contains(bound), "{client}: {error}"),
        }
    }
}

#[test]
fn curried_calls_transfer_each_new_capture() {
    for case in ["closure_curried", "closure_curried_domain", "closure_new_capture_once"] {
        expect_ok(case, common::cinch_corpus::source("ownership", case), 0);
    }
    for case in ["closure_curried_weaken", "closure_new_capture"] {
        expect_err(case, common::cinch_corpus::source("ownership", case), &["multiplicity %1"]);
    }
}
