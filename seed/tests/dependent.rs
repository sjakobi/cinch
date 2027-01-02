//! Dependent core (P7) acceptance: universes and Pi/Sigma with conversion
//! checking, implicit arguments, indexed families with index-aware
//! coverage, `Prop`/erasure with proof irrelevance, `decide` with
//! obligation statuses, totality of the logical fragment, and the
//! positivity discipline (roadmap gap A1).

mod common;

use common::source_frontend::{check_sources, run_source};

fn expect_ok(name: &str, src: &str, expected: i32) {
    match run_source(src) {
        Ok(code) => assert_eq!(code, expected, "{name}: expected exit {expected}, got {code}"),
        Err(e) => panic!("{name}: compilation failed: {e}"),
    }
}

/// A refusal whose wording differs between the seed and the self-hosted
/// compiler, because they stop at different points: each spelling names the
/// same cause, so the test asserts a refusal that names it in either form.
fn expect_err_any(name: &str, src: &str, needles: &[&str]) {
    match check_sources(src, "<test>") {
        Ok(_) => panic!("{name}: expected an error containing one of {needles:?}, but the program checked"),
        Err(e) => {
            let msg = e.to_string();
            assert!(
                needles.iter().any(|needle| msg.contains(needle)),
                "{name}: error {msg:?} does not contain any of {needles:?}"
            );
        }
    }
}

fn expect_err(name: &str, src: &str, needle: &str) {
    match check_sources(src, "<test>") {
        Ok(_) => panic!("{name}: expected an error containing {needle:?}, but the program checked"),
        Err(e) => {
            let msg = e.to_string();
            assert!(
                msg.contains(needle),
                "{name}: error {msg:?} does not contain {needle:?}"
            );
        }
    }
}

// ------------------------------------------------------------ universes, Pi/Sigma

#[test]
fn dependent_function_applied_at_a_computed_type() {
    // `bump`'s result type is `Tagged (n + 1)`, computed at the call site:
    // `bump 2` builds a `Tagged 3`, and the implicit index of `readTag`
    // is solved from the argument's type and passed at runtime.
    expect_ok(
        "computed-type",
        common::cinch_corpus::source("dependent", "dependent_function_applied_at_a_computed_type"),
        0,
    );
}

#[test]
fn pi_sigma_construction_and_elimination() {
    // Pi: `safeAt`/`finVal` take explicit dependent parameters; Sigma:
    // `pack` constructs `(n, xs)` and `unpack` eliminates it, retaining
    // the witness `m` (core specification section 3).
    expect_ok(
        "pi-sigma",
        common::cinch_corpus::source("dependent", "pi_sigma_construction_and_elimination"),
        0,
    );
}

#[test]
fn universe_stratification_rejects_type_in_type() {
    // `Type` has kind `Type 1`, so it cannot fill a `Type 0` parameter:
    // `Type : Type` is never admitted (core specification section 2).
    expect_err(
        "type-in-type",
        common::cinch_corpus::source("dependent", "universe_stratification_rejects_type_in_type"),
        "Type : Type",
    );
}

#[test]
fn conversion_on_definitionally_equal_indices() {
    // `three` has the computed index `2 + 1` and is used at `Vec 3`;
    // conversion reduces the arithmetic on numerals (design section 4).
    expect_ok(
        "conversion",
        common::cinch_corpus::source("dependent", "conversion_on_definitionally_equal_indices"),
        0,
    );
}

// ------------------------------------------------------------ indexed families

#[test]
fn natural_successor_indices_refine_user_defined_constructors() {
    let source = common::cinch_corpus::source("dependent", "natural_successor_indices_refine_user_defined_constructors");
    expect_ok("indexed-successor", source, 42);
    expect_err("impossible-successor", &source.replace(
        "case chain of Empty -> 42",
        "case chain of { Empty -> 42; Step tail -> 1 }",
    ), "impossible arm");
}

#[test]
fn qualified_list_constructors_keep_their_family() {
    let source = common::cinch_corpus::source("dependent", "qualified_list_constructors_keep_their_family");
    expect_ok("qualified-list", source, 42);
    expect_err_any("qualified-list-as-vector", &source.replace("only Nil", "only Core.Nil"), &["Vec", "List"]);
    expect_err_any("qualified-list-pattern", &source.replace("case xs of Nil", "case xs of Core.Nil"), &["Vec", "List"]);
}

#[test]
fn index_refuted_constructor_needs_no_branch() {
    // `Vec 0` has no `Cons`: matching `Nil` alone is exhaustive because
    // the indices refute the other constructor (core specification
    // section 2: coverage accounts for indices and impossible
    // constructors).
    expect_ok(
        "refuted-coverage",
        common::cinch_corpus::source("dependent", "index_refuted_constructor_needs_no_branch"),
        0,
    );
}

#[test]
fn index_refuted_arm_is_rejected() {
    // An arm for a constructor the indices refute can never match.
    expect_err(
        "refuted-arm",
        common::cinch_corpus::source("dependent", "index_refuted_arm_is_rejected"),
        "impossible arm",
    );
}

#[test]
fn fin_construction_bounds_are_enforced() {
    // Fabricating `Fin 7` for `Fin 3` is an out-of-bounds construction:
    // the bound obligation `7 < 3` is statically disproved, and a failed
    // check must not produce evidence (core specification section 3).
    expect_err(
        "fin-bounds",
        common::cinch_corpus::source("dependent", "fin_construction_bounds_are_enforced"),
        "obligation disproved",
    );
    // The catalogue's checked construction: the bound evidence comes from
    // the successful branch of a static decision.
    expect_ok(
        "fin-bounds-ok",
        common::cinch_corpus::source("dependent", "fin_construction_bounds_are_enforced_2"),
        0,
    );
}

// ------------------------------------------------------------ Prop and erasure

#[test]
fn erased_fields_are_absent_from_runtime() {
    // The erased field is declared first: if its evidence leaked into the
    // block, `t.val` would read the wrong word. The field is present in
    // the type and absent from the runtime representation.
    expect_ok(
        "erased-field",
        common::cinch_corpus::source("dependent", "erased_fields_are_absent_from_runtime"),
        0,
    );
}

#[test]
fn proof_irrelevance_makes_refls_interchangeable() {
    // Two proofs of one proposition are interchangeable at runtime: both
    // erase to nothing (core specification section 3).
    expect_ok(
        "proof-irrelevance",
        common::cinch_corpus::source("dependent", "proof_irrelevance_makes_refls_interchangeable"),
        0,
    );
}

#[test]
fn closed_proof_aliases_follow_their_declared_proposition() {
    let source = common::cinch_corpus::source("dependent", "closed_proof_aliases_follow_their_declared_proposition");
    expect_ok("closed proof alias chain", source, 42);
    let wrong = source.replace("late: Eq 3 3", "late: Eq 4 4")
        .replace("use: Eq 3 3", "use: Eq 4 4");
    assert!(check_sources(&wrong, "wrong-proof-alias.cinch").is_err());
    let cycle = source.replace("base = refl", "base = late");
    expect_err("cyclic proof alias", &cycle, "mutually recursive");
}

#[test]
fn non_positive_data_is_rejected() {
    // The positivity discipline applies to ordinary `data` too (core
    // specification section 2; roadmap gap A1).
    expect_err(
        "negative-occurrence",
        common::cinch_corpus::source("dependent", "non_positive_data_is_rejected"),
        "positivity",
    );
    expect_err(
        "nested-occurrence",
        common::cinch_corpus::source("dependent", "non_positive_data_is_rejected_2"),
        "positivity",
    );
}

// ------------------------------------------------------------ mutual data groups

#[test]
fn mutual_data_two_declaration_cycle_runs() {
    // Two data declarations that name each other, written with `Stmt`
    // after `Expr`. The module's data declarations resolve as one block and
    // the cycle is strictly positive on both sides (core specification
    // section 2, mutual inductive groups). The occurrences are direct: a
    // group member nested inside another type constructor (`List Stmt`)
    // stays refused until positivity-preserving nesting is decided.
    expect_ok(
        "mutual-two",
        common::cinch_corpus::source("dependent", "mutual_data_two_declaration_cycle_runs"),
        0,
    );
}

#[test]
fn mutual_data_three_declaration_cycle_runs() {
    // A three-declaration cycle, written in the order `A`, `C`, `B` so the
    // middle declaration of the cycle refers both backwards and forwards.
    expect_ok(
        "mutual-three",
        common::cinch_corpus::source("dependent", "mutual_data_three_declaration_cycle_runs"),
        0,
    );
}

#[test]
fn mutual_data_cycle_through_a_record_runs() {
    // A record is a data declaration with one constructor, so it is a group
    // member like any other and the cycle `A -> Wrap -> A` is judged as one
    // block. The occurrence in `Wrap.inner` is the field type itself.
    expect_ok(
        "mutual-record",
        common::cinch_corpus::source("dependent", "mutual_data_cycle_through_a_record_runs"),
        0,
    );
}

#[test]
fn mutual_data_interleaved_cycles() {
    expect_ok(
        "interleaved-cycles",
        common::cinch_corpus::source("dependent", "mutual_data_interleaved_cycles"),
        42,
    );
}

#[test]
fn mutual_data_rejections_remain() {
    // Nothing widened: a negative occurrence inside a cycle, a group
    // occurrence nested inside another type constructor, a negative
    // occurrence in a record that is part of the cycle, and a cycle
    // through a type declaration that is not a data declaration (this
    // surface has no type synonyms, so a refinement is the analogous
    // former) all stay refused.
    expect_err(
        "mutual-negative",
        common::cinch_corpus::source("dependent", "mutual_data_rejections_remain"),
        "positivity",
    );
    expect_err(
        "mutual-nested",
        common::cinch_corpus::source("dependent", "mutual_data_rejections_remain_2"),
        "positivity",
    );
    expect_err(
        "mutual-record-negative",
        common::cinch_corpus::source("dependent", "mutual_data_rejections_remain_3"),
        "positivity",
    );
    expect_err_any(
        "mutual-through-refinement",
        common::cinch_corpus::source("dependent", "mutual_data_rejections_remain_4"),
        &["unknown type R", "ill-formed source refinement"],
    );
}

// ------------------------------------------------------------ acceptance probe 01

#[test]
fn mutual_data_accepts_a_forward_reference_without_a_cycle() {
    // A declaration order that is not a cycle: `P` names `Q` written
    // later, and `Q` names `P` back, which is a cycle of two. `R` names
    // `Q` and nothing names `R`, so `R`'s group is itself.
    expect_ok(
        "forward-no-cycle",
        common::cinch_corpus::source("dependent", "mutual_data_accepts_a_forward_reference_without_a_cycle"),
        0,
    );
}

#[test]
fn acceptance_probe_01_bounded_index_runs() {
    // examples/source/01-bounded-index.cinch checks unchanged; this is the
    // same program with a `main` exercising it end to end (the example is
    // a library module, and `run` needs `main :: Int` per decision D20).
    expect_ok(
        "probe-01",
        common::cinch_corpus::source("dependent", "acceptance_probe_01_bounded_index_runs"),
        0,
    );
}


#[test]
fn decide_success_and_runtime_branches() {
    // `decide` folds on numerals and compares at runtime otherwise; the
    // evidence is scoped to the examined values.
    expect_ok(
        "decide",
        common::cinch_corpus::source("dependent", "decide_success_and_runtime_branches"),
        0,
    );
}

#[test]
fn decide_obligation_statuses_are_distinguished() {
    // Disproved: evidence for a false proposition cannot exist.
    expect_err(
        "status-disproved",
        common::cinch_corpus::source("dependent", "decide_obligation_statuses_are_distinguished"),
        "obligation disproved",
    );
    // Negation can reuse a checked runtime decision, including a nested one.
    expect_ok("runtime-negation", common::cinch_corpus::source("dependent", "decide_obligation_statuses_are_distinguished_2"), 0);
    // An abstract proposition carries no decision procedure.
    expect_err(
        "status-unsupported",
        common::cinch_corpus::source("dependent", "decide_obligation_statuses_are_distinguished_3"),
        "obligation status: unsupported",
    );
    // Timeout: static evaluation runs out of steps on a chain that cannot
    // fold to a numeral (every level mentions the parameter); that
    // outcome is not a proof either (core specification section 4). The
    // expression is deep, so the check runs on a large-stack thread.
    let mut expr = "x".to_string();
    for _ in 0..40 {
        expr = format!("x + (1 + ({expr}))");
    }
    let src = common::cinch_corpus::fill(&common::cinch_corpus::source("dependent", "decide_obligation_statuses_are_distinguished_4"), &[("_n_expr", &(expr).to_string())]);
    std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(move || expect_err("status-timeout", &src, "obligation status: timeout"))
        .expect("spawn")
        .join()
        .expect("timeout case");
}

#[test]
fn logical_definitions_must_terminate() {
    // A structurally recursive `spec` definition checks...
    expect_ok(
        "total-spec",
        common::cinch_corpus::source("dependent", "logical_definitions_must_terminate"),
        0,
    );
    // ... and one without a structural decrease is rejected: a looping
    // function cannot inhabit a proposition (core specification
    // sections 2 and 8).
    expect_err(
        "nonterminating-spec",
        common::cinch_corpus::source("dependent", "logical_definitions_must_terminate_2"),
        "must terminate",
    );
    expect_err(
        "one decreasing call does not justify another",
        common::cinch_corpus::source("dependent", "logical_definitions_must_terminate_3"),
        "must terminate",
    );
    // Mutual recursion between logical definitions is a cycle, not a
    // termination argument.
    expect_err(
        "mutual-proofs",
        common::cinch_corpus::source("dependent", "logical_definitions_must_terminate_4"),
        "mutually recursive",
    );
}

#[test]
fn rigid_index_gadt_refinement_for_indexed_families() {
    // Ordinary indexed `data` families refine rigid index parameters locally
    // in each `case` branch (respecting D28 definitional equality): `vmap-head`
    // (preserving rigid length `n`), cross-argument `vzip-head` (refining
    // `ys :: Vec n b` to `Vec 0 b` / `Vec ($gadt + 1) b` so impossible arms
    // are refuted), and phase-indexed `TlsChannel`.
    expect_ok(
        "rigid-index-gadt-refinement",
        common::cinch_corpus::source("dependent", "rigid_index_gadt_refinement_for_indexed_families"),
        0,
    );
}
