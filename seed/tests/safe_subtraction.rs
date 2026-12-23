//! `Nat` subtraction is total by construction (design/no-faults.md
//! section 7): `a - b` at `Nat` and `nat-sub a b` are the exact difference
//! and demand evidence that `b <= a`. Numerals decide it at compile time,
//! a branch fact (`if`, a guard, a `case` row) or `Dec` evidence supplies
//! it, and a definition's own `using (b <= a)` obligation holds in its
//! body. `saturating-sub` truncates at zero under its own name and
//! `checked-sub` answers `None`. The `Sub` class is unchanged: the `Nat`
//! instance states the obligation in a method signature, so `-` at `Int`
//! needs nothing, and that instance's dictionary never reaches generic
//! code, where `-` could be applied without the evidence.

mod common;

use common::source_frontend::{check_sources, run_source};

fn expect_run(name: &str, src: &str, expected: i32) {
    match run_source(src) {
        Ok(code) => assert_eq!(code, expected, "{name}: expected exit {expected}, got {code}"),
        Err(e) => panic!("{name}: compilation failed: {e}"),
    }
}

fn expect_err(name: &str, src: &str, needles: &[&str]) {
    match check_sources(src, "<test>") {
        Ok(_) => panic!("{name}: expected an error containing {needles:?}, but the program checked"),
        Err(e) => {
            let msg = e.to_string();
            for n in needles {
                assert!(msg.contains(n), "{name}: error {msg:?} does not contain {n:?}");
            }
        }
    }
}

// ------------------------------------------------------------- literals

#[test]
fn numeral_operands_decide_at_compile_time() {
    expect_run(
        "literal-in-order",
        common::cinch_corpus::source("safe_subtraction", "numeral_operands_decide_at_compile_time"),
        0,
    );
    expect_err(
        "literal-reversed",
        common::cinch_corpus::source("safe_subtraction", "numeral_operands_decide_at_compile_time_2"),
        &["the obligation `5 <= 3` of this call is false"],
    );
    expect_err(
        "literal-reversed-nat-sub",
        common::cinch_corpus::source("safe_subtraction", "numeral_operands_decide_at_compile_time_3"),
        &["the obligation `1 <= 0` of this call is false"],
    );
    // At `Int` the same spelling needs nothing.
    expect_run(
        "int-unchanged",
        common::cinch_corpus::source("safe_subtraction", "numeral_operands_decide_at_compile_time_4"),
        0,
    );
}

// ------------------------------------------------------------ evidence

#[test]
fn a_guard_supplies_the_evidence() {
    expect_run(
        "guarded",
        common::cinch_corpus::source("safe_subtraction", "a_guard_supplies_the_evidence"),
        0,
    );
}

#[test]
fn an_unguarded_variable_subtraction_is_refused() {
    expect_err(
        "unguarded-operator",
        common::cinch_corpus::source("safe_subtraction", "an_unguarded_variable_subtraction_is_refused"),
        &["the obligation `b <= a`", "no evidence"],
    );
    expect_err(
        "unguarded-nat-sub",
        common::cinch_corpus::source("safe_subtraction", "an_unguarded_variable_subtraction_is_refused_2"),
        &["the obligation `b <= a`", "no evidence"],
    );
    // The wrong guard proves nothing about this difference.
    expect_err(
        "wrong-guard",
        common::cinch_corpus::source("safe_subtraction", "an_unguarded_variable_subtraction_is_refused_3"),
        &["the obligation `b <= a`"],
    );
}

#[test]
fn case_rows_supply_the_evidence() {
    expect_run(
        "case-rows",
        common::cinch_corpus::source("safe_subtraction", "case_rows_supply_the_evidence"),
        0,
    );
}

#[test]
fn a_signature_obligation_holds_in_its_own_body() {
    // The callers discharge `1 <= depth`, so the body may count down
    // past a `depth == 1` test.
    expect_run(
        "own-obligation",
        common::cinch_corpus::source("safe_subtraction", "a_signature_obligation_holds_in_its_own_body"),
        0,
    );
    expect_err(
        "own-obligation-caller",
        common::cinch_corpus::source("safe_subtraction", "a_signature_obligation_holds_in_its_own_body_2"),
        &["the obligation `1 <= 0` of this call is false"],
    );
}

// ------------------------------------------------- the total named forms

#[test]
fn saturating_and_checked_subtraction_at_the_edges() {
    expect_run(
        "named-forms",
        common::cinch_corpus::source("safe_subtraction", "saturating_and_checked_subtraction_at_the_edges"),
        0,
    );
}

// --------------------------------------------- the class and its holes

#[test]
fn generic_code_cannot_receive_the_nat_instance() {
    // Code over `Sub a` could apply `-` to anything, so the `Nat`
    // dictionary, whose method needs evidence of its arguments, is
    // refused there; `Int` passes as before.
    expect_run(
        "generic-int",
        common::cinch_corpus::source("safe_subtraction", "generic_code_cannot_receive_the_nat_instance"),
        0,
    );
    expect_err(
        "generic-nat",
        common::cinch_corpus::source("safe_subtraction", "generic_code_cannot_receive_the_nat_instance_2"),
        &["instance `Sub_Nat`", "applied directly"],
    );
    // The method as a value is the same indirect use.
    expect_err(
        "method-as-value",
        common::cinch_corpus::source("safe_subtraction", "generic_code_cannot_receive_the_nat_instance_3"),
        &["instance `Sub_Nat`", "applied directly"],
    );
}

#[test]
fn a_qualified_callee_carries_its_obligation() {
    // Regression: a qualified name used to skip the callee's obligations.
    expect_err(
        "qualified",
        common::cinch_corpus::source("safe_subtraction", "a_qualified_callee_carries_its_obligation"),
        &["the obligation `b <= a`"],
    );
    expect_run(
        "qualified-guarded",
        common::cinch_corpus::source("safe_subtraction", "a_qualified_callee_carries_its_obligation_2"),
        0,
    );
}

#[test]
fn an_obligation_bearing_function_passed_inside_a_callee_is_refused() {
    // Regression: a function passed as an argument within a callee
    // expression (`(pick nat-sub) a b`) escaped the "applied directly"
    // rule, so its obligation never discharged.
    expect_err(
        "passed-in-callee",
        common::cinch_corpus::source("safe_subtraction", "an_obligation_bearing_function_passed_inside_a_callee_is_refused"),
        &["must be applied directly"],
    );
    expect_err(
        "conditional-callee",
        common::cinch_corpus::source("safe_subtraction", "an_obligation_bearing_function_passed_inside_a_callee_is_refused_2"),
        &["must be applied directly"],
    );
}

#[test]
fn an_obligation_after_an_unnamed_argument_names_the_right_one() {
    // Regression: positions counted only named binders, so an obligation
    // on the second argument was checked against the first.
    expect_err(
        "positions",
        common::cinch_corpus::source("safe_subtraction", "an_obligation_after_an_unnamed_argument_names_the_right_one"),
        &["the obligation `9 < 5` of this call is false"],
    );
    expect_run(
        "positions-ok",
        common::cinch_corpus::source("safe_subtraction", "an_obligation_after_an_unnamed_argument_names_the_right_one_2"),
        0,
    );
}
