//! Forms the base library's engine, store and net modules are written in,
//! which the self-hosted compiler has to read when it compiles those
//! modules from source: a foreign import of no parameters and a
//! container whose region parameter no constructor mentions.
//!
//! Every program runs through the selected frontend.

mod common;

use common::source_frontend::{check_sources, run_source};

fn case(name: &str) -> &'static str {
    common::cinch_corpus::source("selfhost_base_forms", name)
}

/// `name: [E] T` imports a C function of no arguments, run each time
/// `name` is.
#[test]
fn a_foreign_import_of_no_parameters_runs() {
    let code = run_source(case("a_foreign_import_of_no_parameters_runs"))
        .unwrap_or_else(|error| panic!("a foreign import of no parameters does not build: {error}"));
    assert_eq!(code, 0, "the import returned a different process each call, or none");
}

/// `Deque r a` and `HashTable r k v` mention `r` in no constructor; an
/// importer still applies them to a region.
#[test]
fn a_region_container_keeps_its_region_through_an_interface() {
    check_sources(case("a_region_container_keeps_its_region_through_an_interface"), "<test>")
        .unwrap_or_else(|error| panic!("the container's region parameter lost its kind: {error}"));
}

/// `sub-sat-u64 rem 1` under the guard `rem /= 0` is `rem - 1`: the
/// loop needs no `#[diverges]` on either compiler.
#[test]
fn a_loop_steps_by_a_truncating_subtraction() {
    check_sources(case("a_loop_steps_by_a_truncating_subtraction"), "<test>")
        .unwrap_or_else(|error| panic!("the countdown is not proved to terminate: {error}"));
}

/// A record field `pop: [IO] Pair` holds a nullary effectful value whose
/// result is a 16-byte unboxed record. Running it hands the closure the
/// out pointer it writes that record through.
#[test]
fn a_nullary_effect_returns_an_unboxed_record() {
    let code = run_source(case("a_nullary_effect_returns_an_unboxed_record"))
        .unwrap_or_else(|error| panic!("the nullary effect does not build: {error}"));
    assert_eq!(code, 0, "the record's second field did not come back as written");
}

/// A two-way switch whose second arm opens by reading a field of an unboxed
/// record names its join once: the arm's own join gets a label of its own,
/// so the emitted function passes the LLVM verifier and runs.
#[test]
fn a_switch_arm_reads_an_unboxed_record_field() {
    let code = run_source(case("a_switch_arm_reads_an_unboxed_record_field"))
        .unwrap_or_else(|error| panic!("the switch does not build: {error}"));
    assert_eq!(code, 0, "the skipped frame's end offset is wrong");
}

/// `if d /= 0 then div-u64 a d` and its `==`, `>` and `U128` forms: the
/// branch condition on a machine word is the divisor's evidence.
#[test]
fn a_branch_on_a_machine_word_gives_its_fact() {
    check_sources(case("a_branch_on_a_machine_word_gives_its_fact"), "<test>")
        .unwrap_or_else(|error| panic!("the branch does not establish the divisor: {error}"));
}

/// `bv_decide` reads a prim whose body broadcasts one byte across the
/// sixteen lanes of a `U128` (`insertelement`, then a zero-mask
/// `shufflevector`), the form the bit-sliced AES proofs depend on.
#[test]
fn a_bit_vector_proof_reads_a_lane_splat() {
    check_sources(case("a_bit_vector_proof_reads_a_lane_splat"), "<test>")
        .unwrap_or_else(|error| panic!("the lane splat is not read: {error}"));
}

/// A let-bound word in a `bv_decide` goal is named once however often the
/// body uses it, so a circuit whose written-out form is exponential in its
/// depth is still proved, and a false claim about it is still refuted.
#[test]
fn a_bit_vector_proof_shares_a_let_bound_word() {
    check_sources(case("a_bit_vector_proof_shares_a_let_bound_word"), "<test>")
        .unwrap_or_else(|error| panic!("the shared circuit is not proved: {error}"));
    let error = check_sources(case("a_bit_vector_proof_shares_a_let_bound_word_2"), "<test>")
        .expect_err("the circuit is not the identity");
    assert!(error.contains("Disproved"), "the refusal carries a counterexample: {error}");
}

/// A `#[decreases]` measure is checked under the requirements its function
/// states on its own parameters, and is refused without them.
#[test]
fn a_measure_reads_the_requirements_of_its_function() {
    check_sources(case("a_measure_reads_the_requirements_of_its_function"), "<test>")
        .unwrap_or_else(|error| panic!("the requirement does not bound the measure: {error}"));
    let error = check_sources(case("a_measure_reads_the_requirements_of_its_function_2"), "<test>")
        .expect_err("the measure has no lower bound");
    assert!(error.contains("decreases"), "the refusal names the measure: {error}");
}

/// A call whose middle argument applies a function to a field read is
/// elaborated through an alias of the partial call. The alias is folded
/// into the call, so the step allocates nothing.
#[test]
fn a_partial_call_alias_leaves_no_closure() {
    let code = run_source(case("a_partial_call_alias_leaves_no_closure"))
        .unwrap_or_else(|error| panic!("the step does not build: {error}"));
    assert_eq!(code, 0, "1: the step returned a different word; 2: it allocated");
}

/// `#[no-alloc]` is published as a fact of the function's interface under
/// its source name, whether the name has a hyphen or the module a slash.
#[test]
fn a_safety_fact_is_exported_under_its_source_name() {
    let dir = common::project(
        "selfhost-safety-fact-names",
        &[
            ("facts/lib.cinch", case("a_safety_fact_is_exported_under_its_source_name_2")),
            ("Main.cinch", case("a_safety_fact_is_exported_under_its_source_name")),
        ],
    );
    let interfaces = common::check_interfaces(&dir, "Main.cinch")
        .unwrap_or_else(|error| panic!("the two modules do not check: {error}"));
    for (module, function) in [("facts/lib", "sum-pair"), ("Main", "twice-the-sum")] {
        let interface = interfaces
            .iter()
            .find(|interface| interface.module == module)
            .unwrap_or_else(|| panic!("no interface for {module}"));
        let facts: Vec<&String> = interface
            .assertions
            .iter()
            .filter(|assertion| assertion.name == function)
            .flat_map(|assertion| assertion.facts.iter())
            .collect();
        assert!(facts.iter().any(|fact| *fact == "no-alloc"), "{module}.{function} carries {facts:?}");
    }
}

/// A primitive declared with a named parameter and a refined result,
/// `(x: U32) -> { r: U64 | ... }`, is read in a proof statement as a
/// function between words, and a false statement about it is refused.
#[test]
fn a_refined_primitive_is_read_in_a_proof_statement() {
    check_sources(case("a_refined_primitive_is_read_in_a_proof_statement"), "<test>")
        .unwrap_or_else(|error| panic!("the statement is not read: {error}"));
    let error = check_sources(case("a_refined_primitive_is_read_in_a_proof_statement_2"), "<test>")
        .expect_err("the two shifts differ");
    assert!(error.contains("Disproved"), "the refusal carries a counterexample: {error}");
}

/// A call whose operands both need a witness sits behind an alias of the
/// partly applied function. A proof statement reads the alias at the type
/// left after the operand it holds, and still refuses a false statement.
#[test]
fn a_partial_call_alias_is_read_in_a_proof_statement() {
    check_sources(case("a_partial_call_alias_is_read_in_a_proof_statement"), "<test>")
        .unwrap_or_else(|error| panic!("the statement is not read: {error}"));
    let error = check_sources(case("a_partial_call_alias_is_read_in_a_proof_statement_2"), "<test>")
        .expect_err("the second operands differ");
    assert!(error.contains("Disproved"), "the refusal carries a counterexample: {error}");
}

/// An adder whose operand is rotated pairs bits sixteen places apart. The
/// self-hosted prover orders its variables in step with the rotation, so
/// the proof stays small, and a wrong rotation is still refused.
#[test]
fn a_rotated_operand_is_proved_in_step_with_its_sum() {
    check_sources(case("a_rotated_operand_is_proved_in_step_with_its_sum"), "<test>")
        .unwrap_or_else(|error| panic!("the inverse is not proved: {error}"));
    let error = check_sources(case("a_rotated_operand_is_proved_in_step_with_its_sum_2"), "<test>")
        .expect_err("the rotations differ");
    assert!(error.contains("Disproved"), "the refusal carries a counterexample: {error}");
}

/// `flag == True` in a proof statement is an equality between Booleans, not
/// a numeric comparison: it is read as `Eq flag True`, proved, and a false
/// one refused.
#[test]
fn a_boolean_statement_is_an_equality() {
    check_sources(case("a_boolean_statement_is_an_equality"), "<test>")
        .unwrap_or_else(|error| panic!("the statement is not read: {error}"));
    let error = check_sources(case("a_boolean_statement_is_an_equality_2"), "<test>")
        .expect_err("one is neither zero nor two");
    assert!(error.contains("isproved"), "the refusal carries a counterexample: {error}");
}

/// A countdown stepped through a small clamping helper (`minus n 1`) is
/// read through the helper's own definition where the caller's guard rules
/// zero out, and stays refused where nothing does.
#[test]
fn a_clamped_helper_step_is_a_descent() {
    check_sources(case("a_clamped_helper_step_is_a_descent"), "<test>")
        .unwrap_or_else(|error| panic!("the countdown is not proved: {error}"));
    let error = check_sources(case("a_clamped_helper_step_is_a_descent_2"), "<test>")
        .expect_err("the clamp can hold the argument level");
    assert!(error.contains("not proved terminating"), "the refusal names termination: {error}");
}

/// A loop that stops at `pos == end` and steps by a value it reads has only
/// the distance between its two parameters as a measure.
#[test]
fn a_distance_between_parameters_is_a_measure() {
    check_sources(case("a_distance_between_parameters_is_a_measure"), "<test>")
        .unwrap_or_else(|error| panic!("the scan is not proved: {error}"));
}

/// The same alias in front of a value record's constructor: the record is
/// built by the one saturated call, with no closure of the constructor.
#[test]
fn a_constructor_alias_builds_the_record_once() {
    let code = run_source(case("a_constructor_alias_builds_the_record_once"))
        .unwrap_or_else(|error| panic!("the record does not build: {error}"));
    assert_eq!(code, 0, "1 or 3: a field differs; 2: the constructor allocated");
}
