//! Size-Change Termination (SCT) integration tests routed through
//! `common::source_frontend` so they run identically against both the Rust
//! seed and the Stage 3 self-hosted compiler.
//!
//! Tests cover Lee-Jones-Ben-Amram (POPL 2001) & Abel-Altenkirch (JFP 2002)
//! multi-parameter lexicographic descent, constructor reconstruction, argument
//! permutation, mutually recursive `spec` SCCs, and sound rejection of
//! non-terminating / higher-order escapes.

mod common;
use common::source_frontend::{check_sources, run_source};

#[track_caller]
fn refuses_all(label: &str, source: &str, expected_substrs: &[&str]) {
    let err = check_sources(source, "sct-test.cinch")
        .err()
        .unwrap_or_else(|| panic!("{label}: expected failure, but program checked"));
    let msg = err.to_string();
    for expected in expected_substrs {
        assert!(
            msg.contains(expected),
            "{label}: expected error containing {expected:?}, got: {msg}"
        );
    }
}

#[track_caller]
fn refuses(label: &str, source: &str, expected_substr: &str) {
    refuses_all(label, source, &[expected_substr]);
}

#[test]
fn ackermann_spec_passes_sct() {
    let source = common::cinch_corpus::source("sct_termination", "ackermann_spec_passes_sct");
    assert_eq!(run_source(source).unwrap(), 42);
}

#[test]
fn lexicographic_list_merge_passes_sct() {
    let source = common::cinch_corpus::source("sct_termination", "lexicographic_list_merge_passes_sct");
    assert_eq!(run_source(source).unwrap(), 42);
}

#[test]
fn swapped_arguments_with_strict_descent_pass_sct() {
    let source = common::cinch_corpus::source("sct_termination", "swapped_arguments_with_strict_descent_pass_sct");
    assert_eq!(run_source(source).unwrap(), 42);
}

#[test]
fn mutually_recursive_even_odd_specs_pass_sct() {
    let source = common::cinch_corpus::source("sct_termination", "mutually_recursive_even_odd_specs_pass_sct");
    assert_eq!(run_source(source).unwrap(), 42);
}

#[test]
fn guarded_nat_arithmetic_ackermann_gcd_and_halving_pass_sct() {
    let source = common::cinch_corpus::source("sct_termination", "guarded_nat_arithmetic_ackermann_gcd_and_halving_pass_sct");
    assert_eq!(run_source(source).unwrap(), 42);
}

#[test]
fn higher_order_map_and_foldr_structural_descent_pass_sct() {
    let source = common::cinch_corpus::source("sct_termination", "higher_order_map_and_foldr_structural_descent_pass_sct");
    assert_eq!(run_source(source).unwrap(), 42);
}

#[test]
fn multi_clause_and_mutual_proofs_pass_sct() {
    let source = common::cinch_corpus::source("sct_termination", "multi_clause_and_mutual_proofs_pass_sct");
    assert_eq!(run_source(source).unwrap(), 42);
}

#[test]
fn non_terminating_multi_arg_and_swapped_and_mutual_cycles_are_rejected() {
    refuses(
        "reset-without-decrease",
        common::cinch_corpus::source("sct_termination", "non_terminating_multi_arg_and_swapped_and_mutual_cycles_are_rejected"),
        "must terminate",
    );

    refuses_all(
        "swapped-without-strict-step",
        common::cinch_corpus::source("sct_termination", "non_terminating_multi_arg_and_swapped_and_mutual_cycles_are_rejected_2"),
        &["must terminate", "idempotent call cycle", "param#0 -> param#0 (<=)"],
    );

    refuses(
        "one-good-call-does-not-excuse-non-decreasing-call",
        common::cinch_corpus::source("sct_termination", "non_terminating_multi_arg_and_swapped_and_mutual_cycles_are_rejected_3"),
        "must terminate",
    );

    refuses_all(
        "mutual-non-decreasing-specs",
        common::cinch_corpus::source("sct_termination", "non_terminating_multi_arg_and_swapped_and_mutual_cycles_are_rejected_4"),
        &["mutually recursive", "idempotent call cycle"],
    );

    refuses(
        "higher-order-escape-in-spec",
        common::cinch_corpus::source("sct_termination", "non_terminating_multi_arg_and_swapped_and_mutual_cycles_are_rejected_5"),
        "must terminate",
    );

    refuses_all(
        "swapped-proof-cycle-is-rejected",
        common::cinch_corpus::source("sct_termination", "non_terminating_multi_arg_and_swapped_and_mutual_cycles_are_rejected_6"),
        &["must terminate", "idempotent call cycle", "param#0 -> param#0 (<=)"],
    );

    refuses_all(
        "unguarded-nat-div-is-rejected",
        common::cinch_corpus::source("sct_termination", "non_terminating_multi_arg_and_swapped_and_mutual_cycles_are_rejected_7"),
        &["must terminate", "idempotent call cycle"],
    );

    refuses_all(
        "signed-int-subtraction-is-rejected",
        common::cinch_corpus::source("sct_termination", "non_terminating_multi_arg_and_swapped_and_mutual_cycles_are_rejected_8"),
        &["must terminate", "idempotent call cycle"],
    );

    refuses_all(
        "mutual-non-decreasing-proofs-are-rejected",
        common::cinch_corpus::source("sct_termination", "non_terminating_multi_arg_and_swapped_and_mutual_cycles_are_rejected_9"),
        &["mutually recursive", "idempotent call cycle"],
    );
}

#[test]
fn a_constructor_named_nonzero_is_not_the_number() {
    // A program's own `NonZero` is a constructor like any other.
    for name in [
        "a_constructor_named_nonzero_is_not_the_number",
        "a_constructor_named_nonzero_is_not_the_number_2",
        "a_constructor_named_nonzero_is_not_the_number_3",
    ] {
        refuses("a program's own `NonZero`", common::cinch_corpus::source("sct_termination", name), "terminat");
    }
}

// A control: these calls do get smaller, and must still be accepted.
#[test]
fn a_constructor_named_nonzero_still_descends() {
    let source = common::cinch_corpus::source("sct_termination", "a_constructor_named_nonzero_still_descends");
    assert_eq!(run_source(source).unwrap(), 42);
}

#[test]
fn temporal_recurrence_accepts_lexicographic_permuted_and_nat_sct() {
    let source = common::cinch_corpus::source("sct_termination", "temporal_recurrence_accepts_lexicographic_permuted_and_nat_sct");
    check_sources(source, "sct-temporal-recurrence-ok.cinch")
        .unwrap_or_else(|e| panic!("expected SCT temporal recurrence to check, got: {e}"));
}

#[test]
fn temporal_recurrence_rejects_oscillating_and_swapped_non_terminating_cycles() {
    // Oscillating two-parameter recursion: Call 1 shrinks `xs` while growing `ys`,
    // Call 2 shrinks `ys` while growing `xs`. Each call individually shrinks some
    // argument, yet the composed cycle is non-terminating.
    refuses_all(
        "sct-temporal-recurrence-ping-bad",
        common::cinch_corpus::source("sct_termination", "temporal_recurrence_rejects_oscillating_and_swapped_non_terminating_cycles"),
        &["temporal recurrence", "has no structural depth bound", "refused, never trusted"],
    );

    // Pure argument swap with no strict decrease anywhere.
    refuses_all(
        "sct-temporal-recurrence-swap-bad",
        common::cinch_corpus::source("sct_termination", "temporal_recurrence_rejects_oscillating_and_swapped_non_terminating_cycles_2"),
        &["temporal recurrence", "has no structural depth bound", "refused, never trusted"],
    );
}

#[test]
fn jpl_profile_accepts_permuted_and_guarded_nat_sct_recursion() {
    let source = common::cinch_corpus::source("sct_termination", "jpl_profile_accepts_permuted_and_guarded_nat_sct_recursion");
    check_sources(source, "sct-jpl-positive.cinch")
        .unwrap_or_else(|e| panic!("expected JPL SCT recursion to check, got: {e}"));
}

#[test]
fn only_unreachable_calls_can_skip_the_decrease_check() {
    // The inner guard contradicts the outer one in the first fixture.
    // Changing only its literal makes the unchanged recursive argument reachable.
    check_sources(
        common::cinch_corpus::source("sct_termination", "unreachable_non_decreasing_call"),
        "sct-test.cinch",
    )
    .expect("an impossible branch cannot recurse");
    refuses(
        "reachable self call",
        common::cinch_corpus::source("sct_termination", "reachable_non_decreasing_call"),
        "decreases",
    );
}

#[test]
fn explicit_mutual_descent() {
    // At the batch threshold, check a successful cycle, then leave
    // individual edges unchanged in different parts of the same cycle.
    let member = common::cinch_corpus::source("sct_termination", "explicit_mutual_descent");
    let cycle = |unchanged: &[usize]| {
        (0..16)
            .map(|index| {
                common::cinch_corpus::fill(
                    member,
                    &[
                        ("index", &index.to_string()),
                        ("next", &((index + 1) % 16).to_string()),
                        ("drop", if unchanged.contains(&index) { "0" } else { "1" }),
                    ],
                )
            })
            .collect::<String>()
    };
    check_sources(&cycle(&[]), "sct-test.cinch").expect("all 16 edges decrease");
    refuses_all("one failure", &cycle(&[3]), &["decreases", "step3"]);
    refuses_all("several failures", &cycle(&[0, 7, 10]), &["decreases", "step0"]);
}

#[test]
fn structural_evidence_belongs_to_the_selected_branch_and_parameter() {
    check_sources(
        common::cinch_corpus::source("sct_termination", "fold_elements"),
        "sct-test.cinch",
    )
    .expect("a left fold visits children in its second callback argument");
    refuses(
        "fold accumulator can be the parent",
        common::cinch_corpus::source("sct_termination", "fold_accumulator"),
        "terminat",
    );
    refuses(
        "a guarded zero can fall through",
        common::cinch_corpus::source("sct_termination", "guarded_zero_fallthrough"),
        "decreases",
    );
}
