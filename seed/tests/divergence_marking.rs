//! Totality is a property of the definition, not an effect label (surface
//! syntax v2 section 7.7): a function is termination-checked by default,
//! `#[diverges]` is the explicit opt-out, and a non-terminating definition
//! without it is refused.
//!
//! These pin the pair the stdlib relies on: the retired `Diverge` effect
//! label was replaced by the attribute, so every function that genuinely may
//! not terminate must carry `#[diverges]`, and an unmarked one must be
//! rejected rather than silently accepted.

mod common;

use common::source_frontend::check_sources;

fn accepts(name: &str, src: &str) {
    if let Err(error) = check_sources(src, name) {
        panic!("{name}: expected the module to check: {error}");
    }
}

fn rejects(name: &str, src: &str, needle: &str) {
    match check_sources(src, name) {
        Ok(()) => panic!("{name}: expected an error containing {needle:?}"),
        Err(error) => assert!(
            error.contains(needle),
            "{name}: error {error:?} does not contain {needle:?}"
        ),
    }
}

#[test]
fn an_unmarked_non_terminating_function_is_refused() {
    rejects(
        "unmarked-loop",
        common::cinch_corpus::source("divergence_marking", "an_unmarked_non_terminating_function_is_refused"),
        "is not proved terminating",
    );
}

#[test]
fn diverges_marks_a_non_terminating_function() {
    accepts(
        "marked-loop",
        common::cinch_corpus::source("divergence_marking", "diverges_marks_a_non_terminating_function"),
    );
}

#[test]
fn an_unmarked_non_terminating_effectful_function_is_refused() {
    // An effect row is not a totality escape: `[IO r]` says what authority
    // the body uses, never that it stops.
    rejects(
        "unmarked-effectful-loop",
        common::cinch_corpus::source("divergence_marking", "an_unmarked_non_terminating_effectful_function_is_refused"),
        "is not proved terminating",
    );
}

#[test]
fn a_structural_descent_needs_no_marker() {
    // A function that provably terminates stays total: the marker is an
    // opt-out, never a requirement.
    accepts(
        "structural-descent",
        common::cinch_corpus::source("divergence_marking", "a_structural_descent_needs_no_marker"),
    );
}

#[test]
fn a_diverging_polymorphic_return_needs_nonempty_evidence() {
    // `#[diverges]` states that the definition may not return, so its
    // return type must be inhabited; for a type variable that is the
    // caller's `Nonempty b` obligation (surface syntax v2 section 7.7).
    rejects(
        "diverges-without-nonempty",
        common::cinch_corpus::source("divergence_marking", "a_diverging_polymorphic_return_needs_nonempty_evidence"),
        "Nonempty",
    );
    accepts(
        "diverges-with-nonempty",
        common::cinch_corpus::source("divergence_marking", "a_diverging_polymorphic_return_needs_nonempty_evidence_2"),
    );
    // An argument of the same type is such evidence.
    accepts(
        "diverges-with-argument",
        common::cinch_corpus::source("divergence_marking", "a_diverging_polymorphic_return_needs_nonempty_evidence_3"),
    );
}

#[test]
fn diverges_on_an_uninhabited_return_is_rejected() {
    // `#[diverges] loop: False` would prove anything, so the kernel
    // refuses it outright (surface syntax v2 section 7.7).
    rejects(
        "diverges-on-false",
        common::cinch_corpus::source("divergence_marking", "diverges_on_an_uninhabited_return_is_rejected"),
        "inhabited",
    );
}

#[test]
fn nonempty_resolves_structurally() {
    // Scalars, tuples of inhabited types and ADTs with one inhabited
    // constructor carry the evidence; an empty data type does not.
    accepts(
        "nonempty-inhabited",
        common::cinch_corpus::source("divergence_marking", "nonempty_resolves_structurally"),
    );
    rejects(
        "nonempty-uninhabited",
        common::cinch_corpus::source("divergence_marking", "nonempty_resolves_structurally_2"),
        "Nonempty",
    );
}

#[test]
fn a_type_with_no_inhabited_constructor_is_uninhabited_too() {
    // Emptiness is structural: a constructor that needs a value of an
    // empty type builds nothing.
    rejects(
        "diverges-on-wrapped-empty",
        common::cinch_corpus::source("divergence_marking", "a_type_with_no_inhabited_constructor_is_uninhabited_too"),
        "inhabited",
    );
}

#[test]
fn a_polymorphic_diverging_return_states_nonempty() {
    // An unconstrained `a` could be instantiated at an empty type, so the
    // marker asks the signature to say `Nonempty a`.
    rejects(
        "diverges-at-any-type",
        common::cinch_corpus::source("divergence_marking", "a_polymorphic_diverging_return_states_nonempty"),
        "Nonempty",
    );
    accepts(
        "diverges-at-nonempty-type",
        common::cinch_corpus::source("divergence_marking", "a_polymorphic_diverging_return_states_nonempty_2"),
    );
}
