//! `Bytes` operations are total by construction (design/no-faults.md):
//! `bytes-get` and `bytes-set` demand evidence that the index is below
//! `bytes-len b`, `bytes-copy-range` that both ranges end inside their
//! buffers, and a byte is an `InRange 0 255 Nat` both ways, so a read's
//! result carries its range and a write's value must prove it. A
//! buffer's length never changes, so facts over `bytes-len b` survive
//! writes to `b`, and `bytes-new n` gives `bytes-len out == n` to the
//! name it is bound to. A string literal's read-only backing exists only
//! inside a `String`: every conversion out copies into a fresh heap
//! buffer, so a write to it cannot be written.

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

// ---------------------------------------------------------------- loops

#[test]
fn a_guarded_byte_loop_is_proven_in_bounds() {
    expect_run(
        "loops",
        common::cinch_corpus::source("safe_bytes", "a_guarded_byte_loop_is_proven_in_bounds"),
        0,
    );
}

#[test]
fn an_unguarded_index_is_refused_naming_the_obligation() {
    expect_err(
        "unguarded-get",
        common::cinch_corpus::source("safe_bytes", "an_unguarded_index_is_refused_naming_the_obligation"),
        &["the obligation `0 < (data/bytes.bytes-len b)`"],
    );
    expect_err(
        "unguarded-set",
        common::cinch_corpus::source("safe_bytes", "an_unguarded_index_is_refused_naming_the_obligation_2"),
        &["the obligation `i < (data/bytes.bytes-len b)`"],
    );
    // A guard on another buffer proves nothing about this one.
    expect_err(
        "wrong-buffer",
        common::cinch_corpus::source("safe_bytes", "an_unguarded_index_is_refused_naming_the_obligation_3"),
        &["the obligation `i < (data/bytes.bytes-len b)`"],
    );
    // A literal past a fresh buffer's known length is refused as well.
    expect_err(
        "past-fresh",
        common::cinch_corpus::source("safe_bytes", "an_unguarded_index_is_refused_naming_the_obligation_4"),
        &["2 < (data/bytes.bytes-len b)"],
    );
}

#[test]
fn an_off_by_one_is_refused() {
    expect_err(
        "le-guard",
        common::cinch_corpus::source("safe_bytes", "an_off_by_one_is_refused"),
        &["the obligation `i < (data/bytes.bytes-len b)`"],
    );
    expect_err(
        "own-obligation-le",
        common::cinch_corpus::source("safe_bytes", "an_off_by_one_is_refused_2"),
        &["the obligation `i < (data/bytes.bytes-len b)`"],
    );
    expect_err(
        "recursion-overshoots",
        common::cinch_corpus::source("safe_bytes", "an_off_by_one_is_refused_3"),
        &["i + 1"],
    );
}

// ---------------------------------------------------------------- values

#[test]
fn a_byte_value_carries_its_range_both_ways() {
    expect_run(
        "byte-values",
        common::cinch_corpus::source("safe_bytes", "a_byte_value_carries_its_range_both_ways"),
        0,
    );
    expect_err(
        "literal-too-large",
        common::cinch_corpus::source("safe_bytes", "a_byte_value_carries_its_range_both_ways_2"),
        &["256"],
    );
    expect_err(
        "unproven-value",
        common::cinch_corpus::source("safe_bytes", "a_byte_value_carries_its_range_both_ways_3"),
        &["v <= 255"],
    );
}

// ------------------------------------------------------------------ copy

#[test]
fn a_copy_range_is_proven() {
    expect_run(
        "copy",
        common::cinch_corpus::source("safe_bytes", "a_copy_range_is_proven"),
        0,
    );
    expect_err(
        "copy-overruns",
        common::cinch_corpus::source("safe_bytes", "a_copy_range_is_proven_2"),
        &["the obligation `(1 + (data/bytes.bytes-len b)) <= (data/bytes.bytes-len b)`"],
    );
    expect_err(
        "copy-source-unchecked",
        common::cinch_corpus::source("safe_bytes", "a_copy_range_is_proven_3"),
        &["(0 + n) <= (data/bytes.bytes-len src)"],
    );
}

// --------------------------------------------------------------- literals

/// A string literal's backing is a read-only data-section buffer, and a
/// `String` is not a `Bytes`: a write to a literal does not typecheck,
/// the representation constructor is not exported, and the one
/// conversion out copies, so writing the copy leaves the literal as it
/// was.
#[test]
fn a_literal_buffer_cannot_be_written() {
    expect_err(
        "string-is-not-bytes",
        common::cinch_corpus::source("safe_bytes", "a_literal_buffer_cannot_be_written"),
        &["String"],
    );
    expect_err(
        "no-representation",
        common::cinch_corpus::source("safe_bytes", "a_literal_buffer_cannot_be_written_2"),
        &["StrBuf"],
    );
    expect_run(
        "copy-out",
        common::cinch_corpus::source("safe_bytes", "a_literal_buffer_cannot_be_written_3"),
        0,
    );
}

// ------------------------------------------------------------ digit parse

/// The decimal digit loop: the read's range and an `is-digit` guard give
/// `48 <= c`, so `c - 48` needs nothing more; without the lower half of
/// the guard the subtraction is refused.
#[test]
fn the_digit_parse_shape_proves_its_subtraction() {
    expect_run(
        "digits",
        common::cinch_corpus::source("safe_bytes", "the_digit_parse_shape_proves_its_subtraction"),
        0,
    );
    expect_err(
        "digit-without-lower-bound",
        common::cinch_corpus::source("safe_bytes", "the_digit_parse_shape_proves_its_subtraction_2"),
        &["the obligation `48 <= c`"],
    );
}

// ------------------------------------------------------- the linear pass

/// A copy's range has three terms (`di + n <= bytes-len dst`), outside
/// difference logic: the obligations below discharge only through the
/// linear pass (Fourier-Motzkin with a Farkas certificate the checker
/// re-checks), from a bound that is itself three-term.
#[test]
fn three_term_bounds_discharge_through_the_linear_pass() {
    expect_run(
        "three-term",
        common::cinch_corpus::source("safe_bytes", "three_term_bounds_discharge_through_the_linear_pass"),
        0,
    );
}

/// The linear pass refutes the rational relaxation: a fact set with a
/// rational solution and no integer one is not refuted, so an
/// obligation under it is refused even though no integers reach it.
/// Here `x == 2 * y` and `x == 2 * z + 1` say `x` is both even and odd
/// (`y - z == 1/2` over the rationals). This is the procedure's one
/// documented incompleteness (design/proof-automation.md section 5).
#[test]
fn an_integer_only_contradiction_is_not_used() {
    expect_err(
        "parity",
        common::cinch_corpus::source("safe_bytes", "an_integer_only_contradiction_is_not_used"),
        &["the obligation `0 < (data/bytes.bytes-len b)`"],
    );
}
