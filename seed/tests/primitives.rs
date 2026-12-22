//! Machine primitive conformance tests: the fixed-width scalars, the
//! checked/wrapping/saturating operation families, IEEE floating point,
//! explicit conversions and literal range checking
//! (`specifications/primitive-types-specification.md`).

mod common;

use common::source_frontend::{check_sources, run_source};

/// Compile, run and assert the exit code.
fn run_ok(name: &str, src: &str, expected: i32) {
    match run_source(src) {
        Ok(code) => assert_eq!(code, expected, "{name}: expected exit {expected}, got {code}"),
        Err(e) => panic!("{name}: compilation failed: {e}"),
    }
}

/// Assert that checking the program fails with a message containing
/// `needle`.
fn expect_err(name: &str, src: &str, needle: &str) {
    match check_sources(src, name) {
        Ok(_) => panic!("{name}: expected a compilation error containing {needle:?}"),
        Err(e) => {
            let msg = e.to_string();
            assert!(
                msg.contains(needle),
                "{name}: error {msg:?} does not contain {needle:?}"
            );
        }
    }
}

// ------------------------------------------------------------ section 4: integer families

#[test]
fn sub_word_canonicalization() {
    // Every result is canonicalized to the type's word form: sub-word
    // values wrap at their own width.
    run_ok(
        "sub-word",
        common::cinch_corpus::source("primitives", "sub_word_canonicalization"),
        0,
    );
}

#[test]
fn checked_overflow_returns_none() {
    run_ok(
        "checked",
        common::cinch_corpus::source("primitives", "checked_overflow_returns_none"),
        0,
    );
}

#[test]
fn saturating_clamps_to_bounds() {
    run_ok(
        "saturating",
        common::cinch_corpus::source("primitives", "saturating_clamps_to_bounds"),
        0,
    );
}

#[test]
fn checked_div_and_rem() {
    // `None` on a zero divisor and on `minBound / -1`; quotients truncate
    // toward zero and `x = div x y * y + rem x y`.
    run_ok(
        "div-rem",
        common::cinch_corpus::source("primitives", "checked_div_and_rem"),
        0,
    );
}

#[test]
fn shifts_distinguish_invalid_counts() {
    // `checked*` return `None` for counts at or above the width; the
    // `wrapping*` families reduce the count modulo the width. `shr` is
    // arithmetic on signed types and logical on unsigned ones.
    run_ok(
        "shifts",
        common::cinch_corpus::source("primitives", "shifts_distinguish_invalid_counts"),
        0,
    );
}

#[test]
fn rotates_are_total() {
    run_ok(
        "rotates",
        common::cinch_corpus::source("primitives", "rotates_are_total"),
        0,
    );
}

#[test]
fn bit_operations_and_inspection() {
    run_ok(
        "bits",
        common::cinch_corpus::source("primitives", "bit_operations_and_inspection"),
        0,
    );
}

#[test]
fn min_and_max_bounds() {
    run_ok(
        "bounds",
        common::cinch_corpus::source("primitives", "min_and_max_bounds"),
        0,
    );
}

// ------------------------------------------------------------ sections 5 and 8: floats

#[test]
fn float_nan_behavior() {
    // Floats have no Eq instance: comparisons go through the quiet IEEE
    // operations, and `feq` is false on NaN.
    run_ok(
        "nan",
        common::cinch_corpus::source("primitives", "float_nan_behavior"),
        0,
    );
}

#[test]
fn minimum_maximum_propagate_nan() {
    // IEEE 754-2019 minimum/maximum: NaN propagates and -0 sorts below +0.
    run_ok(
        "minmax",
        common::cinch_corpus::source("primitives", "minimum_maximum_propagate_nan"),
        0,
    );
}

#[test]
fn total_order_orders_neg_zero_and_nan() {
    // IEEE 754-2019 totalOrder: -NaN < -inf < ... < -0 < +0 < ... < +inf
    // < +NaN. The sign of a produced NaN is unspecified, so the test
    // builds +NaN with `abs-f64` and -NaN by negating it.
    run_ok(
        "total-order",
        common::cinch_corpus::source("primitives", "total_order_orders_neg_zero_and_nan"),
        0,
    );
}

#[test]
fn f32_families_match_f64_shape() {
    run_ok(
        "f32",
        common::cinch_corpus::source("primitives", "f32_families_match_f64_shape"),
        0,
    );
}

// ------------------------------------------------------------ section 6: Char

#[test]
fn char_values_and_ordering() {
    run_ok(
        "char",
        common::cinch_corpus::source("primitives", "char_values_and_ordering"),
        0,
    );
}

#[test]
fn u32_to_char_rejects_non_scalars() {
    run_ok(
        "u32-to-char",
        common::cinch_corpus::source("primitives", "u32_to_char_rejects_non_scalars"),
        0,
    );
}

// ------------------------------------------------------------ section 7: conversions

#[test]
fn conversions_at_range_boundaries() {
    run_ok(
        "conversions",
        common::cinch_corpus::source("primitives", "conversions_at_range_boundaries"),
        0,
    );
}

#[test]
fn float_conversions() {
    // Float-to-integer is never total: `checked` returns None on NaN and
    // out of range, `saturating` clamps and maps NaN to zero. The total
    // directions round per IEEE 754.
    run_ok(
        "float-conversions",
        common::cinch_corpus::source("primitives", "float_conversions"),
        0,
    );
}

// ------------------------------------------------------------ literals

#[test]
fn literal_range_checking() {
    expect_err(
        "lit-300-u8",
        common::cinch_corpus::source("primitives", "literal_range_checking"),
        "integer literal 300 is out of range for U8",
    );
    expect_err(
        "lit-neg-u8",
        common::cinch_corpus::source("primitives", "literal_range_checking_2"),
        "integer literal -1 is out of range for U8",
    );
    expect_err(
        "lit-128-i8",
        common::cinch_corpus::source("primitives", "literal_range_checking_3"),
        "integer literal 128 is out of range for I8",
    );
    expect_err(
        "lit-hex-u8",
        common::cinch_corpus::source("primitives", "literal_range_checking_4"),
        "out of range for U8",
    );
    // The negative literal folds into the literal and is range-checked
    // with it: `-128 : I8` is valid, and `255 : U8` survives a wrap.
    run_ok(
        "lit-in-range",
        common::cinch_corpus::source("primitives", "literal_range_checking_5"),
        0,
    );
}

#[test]
fn haskell_style_numeric_literal_inference_and_defaulting() {
    let source = common::cinch_corpus::source("primitives", "haskell_style_numeric_literal_inference_and_defaulting_5");
    check_sources(source, "lit-collection-default").expect("the FromList factory selects List Int");

    // Unconstrained integer literals default to Int and unconstrained float
    // literals default to F64 (Haskell-style `default (Int, F64)`), while
    // context infers I8..I64, U8..U64, F32, F64, Nat, and Int without casts.
    run_ok(
        "lit-haskell-inference",
        common::cinch_corpus::source("primitives", "haskell_style_numeric_literal_inference_and_defaulting"),
        0,
    );

    // Float literals cannot elaborate to non-float types.
    expect_err(
        "lit-float-at-i32",
        common::cinch_corpus::source("primitives", "haskell_style_numeric_literal_inference_and_defaulting_2"),
        "float literal 1.5 cannot have type I32",
    );

    // Overflowing float literals are rejected at compile time.
    expect_err(
        "lit-float-overflow-f32",
        common::cinch_corpus::source("primitives", "haskell_style_numeric_literal_inference_and_defaulting_3"),
        "float literal 1e50 overflows F32",
    );

    // Deferred integer literals inferred through `let` still range-check!
    expect_err(
        "lit-deferred-range-u8",
        common::cinch_corpus::source("primitives", "haskell_style_numeric_literal_inference_and_defaulting_4"),
        "integer literal 300 is out of range for U8",
    );
}

#[test]
fn literal_patterns_are_range_checked() {
    expect_err(
        "pat-lit-range",
        common::cinch_corpus::source("primitives", "literal_patterns_are_range_checked"),
        "integer literal 300 is out of range for U8",
    );
    expect_err(
        "pat-lit-float",
        common::cinch_corpus::source("primitives", "literal_patterns_are_range_checked_2"),
        "floats have no Eq instance",
    );
    run_ok(
        "pat-lit-scalar",
        common::cinch_corpus::source("primitives", "literal_patterns_are_range_checked_3"),
        0,
    );
}

#[test]
fn char_literal_rejects_non_scalars() {
    expect_err(
        "char-lit-surrogate",
        common::cinch_corpus::source("primitives", "char_literal_rejects_non_scalars"),
        "Unicode scalar value",
    );
}

// ------------------------------------------------------------ required rejections (section 10)

#[test]
fn rejects_arith_on_machine_integers() {
    expect_err(
        "no-add-i32",
        common::cinch_corpus::source("primitives", "rejects_arith_on_machine_integers"),
        "no instance for Add I32",
    );
}

#[test]
fn rejects_eq_and_ord_on_floats() {
    expect_err(
        "no-eq-f64",
        common::cinch_corpus::source("primitives", "rejects_eq_and_ord_on_floats"),
        "no instance for Eq F64",
    );
    expect_err(
        "no-ord-f32",
        common::cinch_corpus::source("primitives", "rejects_eq_and_ord_on_floats_2"),
        "no instance for Ord F32",
    );
}

#[test]
fn prefix_negation_uses_the_operands_own_dictionary() {
    run_ok(
        "user-negation",
        common::cinch_corpus::source("primitives", "prefix_negation_uses_the_operands_own_dictionary"),
        42,
    );
}

#[test]
fn rejects_neg_on_non_literal_machine_numbers() {
    expect_err(
        "no-neg-u8",
        common::cinch_corpus::source("primitives", "rejects_neg_on_non_literal_machine_numbers"),
        "no instance for Neg U8",
    );
}

#[test]
fn eq_ord_instances_for_machine_types() {
    // Eq and Ord exist for every integer type, Usize, Isize and Char
    // (section 8), with signed numeric order on the signed types and code
    // point order on Char.
    run_ok(
        "instances",
        common::cinch_corpus::source("primitives", "eq_ord_instances_for_machine_types"),
        0,
    );
}

#[test]
fn a_narrow_comparison_nested_under_a_conjunction_keeps_its_sign() {
    // A regression for a miscompile, not a test of the language: the
    // comparison conjunct `(-2 :: I8) < (1 :: I8)` is a *signed*
    // comparison whose operands cross a narrowed boundary.
    //
    // `I8`'s `Ord` instance is a real unit (`Data.Machine.Ord_I8.<`)
    // with `i8` parameters, so the slot word it reads has to be the
    // sign-extended `-2`. It used to be zero-extended to `254`, which
    // made the comparison false and the program answer `2`.
    //
    // The nesting is what made it visible: alone the conjunct folded
    // through `cinch.prim.ltI8`, and under a `True` guard the whole
    // `if` folded, so only a guard that is itself a conjunction of narrow
    // comparisons left the comparison to run through the narrowed unit.
    // All three shapes are pinned here so the folding that hid it stays
    // covered.
    for (name, src) in [
        (
            "unguarded",
            common::cinch_corpus::source("primitives", "a_narrow_comparison_nested_under_a_conjunction_keeps_its_sign"),
        ),
        (
            "under a True guard",
            common::cinch_corpus::source("primitives", "a_narrow_comparison_nested_under_a_conjunction_keeps_its_sign_2"),
        ),
        (
            "under a narrow conjunction guard",
            common::cinch_corpus::source("primitives", "a_narrow_comparison_nested_under_a_conjunction_keeps_its_sign_3"),
        ),
        (
            "a signed and an unsigned width in one guard",
            common::cinch_corpus::source("primitives", "a_narrow_comparison_nested_under_a_conjunction_keeps_its_sign_4"),
        ),
        // The extreme negative of each signed width against its extreme
        // positive, which is the sharpest form of the same bug: with the
        // sign lost, `-128` becomes `128` and the first comparison turns
        // false, so the program answers `3` instead of `0`.
        (
            "the extreme bounds of every signed width",
            common::cinch_corpus::source("primitives", "a_narrow_comparison_nested_under_a_conjunction_keeps_its_sign_5"),
        ),
    ] {
        run_ok(name, src, 0);
    }
}

// ------------------------------------------------------------ CLI smoke

#[test]
fn cli_smoke_several_prim_families() {
    let dir = std::env::temp_dir().join(format!("cinch-prim-smoke-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create scratch dir");
    let file = dir.join("smoke.cinch");
    std::fs::write(
        &file,
        common::cinch_corpus::source("primitives", "cli_smoke_several_prim_families"),
    )
    .expect("write smoke source");
    let status = std::process::Command::new(env!("CARGO_BIN_EXE_cinch"))
        .arg("run")
        .arg(&file)
        .status()
        .expect("run the cinch CLI");
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(status.code(), Some(23), "cli smoke: expected exit 23");
}

// ------------------------------------------------------------ mathematical Nat and Int (section 1)

#[test]
fn bignum_arithmetic_through_the_language() {
    // (10^19 + 7) - 10^19 = 7: the operands are boxed bignums.
    run_ok(
        "bignum-arith",
        common::cinch_corpus::source("primitives", "bignum_arithmetic_through_the_language"),
        7,
    );
}

#[test]
fn int_beyond_i64_computed_and_compared() {
    run_ok(
        "beyond-i64",
        common::cinch_corpus::source("primitives", "int_beyond_i64_computed_and_compared"),
        0,
    );
}

#[test]
fn nat_subtraction_requires_its_operands_in_order() {
    // `Nat` subtraction is the exact difference and demands `b <= a`
    // (design/no-faults.md section 7): numerals decide it at compile
    // time, so an in-order pair runs and a reversed one is refused
    // before anything runs.
    run_ok(
        "nat-sub",
        common::cinch_corpus::source("primitives", "nat_subtraction_requires_its_operands_in_order"),
        0,
    );
    expect_err(
        "nat-sub-reversed",
        common::cinch_corpus::source("primitives", "nat_subtraction_requires_its_operands_in_order_2"),
        "the obligation `5 <= 3` of this call is false",
    );
}

#[test]
fn negative_nat_literal_is_rejected() {
    expect_err(
        "neg-nat",
        common::cinch_corpus::source("primitives", "negative_nat_literal_is_rejected"),
        "integer literal -3 is out of range for Nat",
    );
    // A negated variable at Nat has no Neg instance either.
    expect_err(
        "neg-nat-var",
        common::cinch_corpus::source("primitives", "negative_nat_literal_is_rejected_2"),
        "no instance for Neg Nat",
    );
}

#[test]
fn literal_ranges_at_machine_and_mathematical_types() {
    // `300 :: U8` is still rejected; `300 :: Nat` works, and so do
    // literals beyond `i64` range at `Nat` and `Int`.
    expect_err(
        "lit-u8-range",
        common::cinch_corpus::source("primitives", "literal_ranges_at_machine_and_mathematical_types"),
        "integer literal 300 is out of range for U8",
    );
    run_ok(
        "lit-nat-big",
        common::cinch_corpus::source("primitives", "literal_ranges_at_machine_and_mathematical_types_2"),
        0,
    );
}

#[test]
fn inferred_tuple_fields_keep_the_consumers_machine_carriers() {
    let source = common::cinch_corpus::source("primitives", "inferred_tuple_fields_keep_the_consumers_machine_carriers");
    run_ok("inferred-machine-tuple", source, 42);
    expect_err("inferred-tuple-literal-range", &source.replace("number, 255", "number, 256"),
               "integer literal 256 is out of range for U8");
    expect_err("inferred-tuple-width", &source.replace("u16-to-u32 42", "(42 :: U16)"),
               common::cinch_corpus::source("primitives", "inferred_tuple_fields_keep_the_consumers_machine_carriers_2"));
}

#[test]
fn literal_patterns_at_nat_and_int_fall_through() {
    run_ok(
        "nat-lit-pats",
        common::cinch_corpus::source("primitives", "literal_patterns_at_nat_and_int_fall_through"),
        0,
    );
}

#[test]
fn int_and_nat_comparison_instances() {
    run_ok(
        "cmp-instances",
        common::cinch_corpus::source("primitives", "int_and_nat_comparison_instances"),
        0,
    );
}

#[test]
fn neg_and_conversions_at_int() {
    run_ok(
        "neg-conversions",
        common::cinch_corpus::source("primitives", "neg_and_conversions_at_int"),
        0,
    );
}

#[test]
fn division_by_a_zero_literal_is_a_compile_error() {
    // The divisor is a `NonZero`: a zero numeral refutes its predicate at
    // compile time, so no program can reach a zero divisor at runtime.
    expect_err(
        "int-div-zero",
        common::cinch_corpus::source("primitives", "division_by_a_zero_literal_is_a_compile_error"),
        "integer literal 0 is not a NonZero Int",
    );
    expect_err(
        "nat-rem-zero",
        common::cinch_corpus::source("primitives", "division_by_a_zero_literal_is_a_compile_error_2"),
        "integer literal 0 is not a NonZero Nat",
    );
}

// ------------------------------------------------------------ Bytes (section 1)

#[test]
fn bytes_construction_length_get_set() {
    run_ok(
        "bytes-round-trip",
        common::cinch_corpus::source("primitives", "bytes_construction_length_get_set"),
        0,
    );
}

#[test]
fn bytes_faults_are_refused_at_compile_time() {
    // These three programs used to fault at run time (exit 71): an
    // out-of-bounds read, an out-of-bounds write and a byte value above
    // 255. Bytes operations are now total by construction, so each one is
    // refused when it is checked, naming the obligation that cannot hold.
    expect_err(
        "bytes-get-oob",
        common::cinch_corpus::source("primitives", "bytes_faults_are_refused_at_compile_time"),
        "the obligation `2 < (data/bytes.bytes-len b)`",
    );
    expect_err(
        "bytes-set-oob",
        common::cinch_corpus::source("primitives", "bytes_faults_are_refused_at_compile_time_2"),
        "the obligation `2 < (data/bytes.bytes-len b)`",
    );
    expect_err(
        "bytes-set-bad-value",
        common::cinch_corpus::source("primitives", "bytes_faults_are_refused_at_compile_time_3"),
        "its predicate `(0 <= 300 && 300 <= 255)` is false",
    );
}

// ------------------------------------------------------------ retired legacy family

#[test]
fn retired_int_family_no_longer_resolves() {
    expect_err(
        "retired-addInt",
        common::cinch_corpus::source("primitives", "retired_int_family_no_longer_resolves"),
        "not a cinch intrinsic",
    );
    expect_err(
        "retired-eqInt",
        common::cinch_corpus::source("primitives", "retired_int_family_no_longer_resolves_2"),
        "not a cinch intrinsic",
    );
    // The machine case is the P2 family; the mathematical case is the
    // runtime family.
    run_ok(
        "replacements-exist",
        common::cinch_corpus::source("primitives", "retired_int_family_no_longer_resolves_3"),
        0,
    );
}
