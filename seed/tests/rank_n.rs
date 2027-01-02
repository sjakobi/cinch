//! Rank-N polymorphism (design/rank-n-polymorphism.md): nested `forall`
//! in argument, result and constructor-field positions, checked
//! predicatively with skolemisation at generalisation sites and
//! instantiation at uses, and compiled as anonymous instances of the
//! `#poly.<k>` dictionary families.
//!
//! Every accepted fixture under `fixtures/rank_n/` exits 42 and releases
//! every block exactly once: it runs under `CINCH_LEAK_CHECK=1` and
//! `CINCH_RC_DEBUG=1`, so a dictionary slot whose class is wrong (a counted
//! word read as raw, or the reverse) is a leak or a trap, not a silent
//! pass. Several fixtures use one polymorphic value at words of different
//! classes (`I64`, `Int`, `String`, `Bool`), which needs distinct slots of
//! the family's shared table. The rejected fixtures pin each refusal's
//! diagnostic.

mod common;
use std::process::Command;

fn run_leak_checked(tag: &str, source: &str) {
    let dir = common::project(tag, &[("Main.cinch", source)]);
    let exe = common::build_executable(&dir, "Main.cinch", "rank-n").unwrap_or_else(|e| panic!("{tag}: {e}"));
    let out = Command::new(&exe)
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_RC_DEBUG", "1")
        .env("CINCH_HEAP_LIMIT", "256M")
        .output()
        .expect("run the built program");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(42), "{tag}: exit status; stderr:\n{stderr}");
    assert!(
        stderr.contains("cinch-leak: live=0 immortal=0 leaked=0"),
        "{tag}: every block must be released exactly once; stderr:\n{stderr}"
    );
    common::cleanup(&dir);
}

fn refused(tag: &str, source: &str, needle: &str) {
    refused_any(tag, source, &[needle]);
}

/// The Rust and Cinch frontends refuse each of these programs; where their
/// established wording differs, either spelling is accepted.
fn refused_any(tag: &str, source: &str, needles: &[&str]) {
    let dir = common::project(tag, &[("Main.cinch", source)]);
    let error = common::check(&dir, "Main.cinch").expect_err(tag);
    assert!(needles.iter().any(|needle| error.contains(needle)), "{tag}: expected one of {needles:?} in:\n{error}");
    common::cleanup(&dir);
}

macro_rules! accepted {
    ($($name:ident),* $(,)?) => {$(
        #[test]
        fn $name() {
            run_leak_checked(
                concat!("rank-n-", stringify!($name)),
                include_str!(concat!("fixtures/rank_n/", stringify!($name), ".cinch")),
            );
        }
    )*};
}

accepted!(
    // A rank-2 argument used at two raw words.
    rank2,
    // One argument used at a raw word and a counted one: two slots.
    mixed,
    // A generalisation site that captures a raw and a counted local, and a
    // call that returns a polytype passed through without rebuilding.
    capture,
    // A polytype constructor field: Church numerals at Int and String.
    church,
    // A generalisation site inside a polymorphic definition, generic over
    // the enclosing parameter and its own.
    generic,
    // Rank 3: the argument itself takes a polymorphic argument.
    rank3,
    // A polymorphic argument forwarded unchanged to another rank-2 callee.
    pass_through,
    // A function whose result is a polytype, applied past it.
    ret,
    // A recursive (never inlined) callee projecting a dictionary it cannot
    // see, and a polytype applied across a list.
    opaque,
    // A higher-kinded nested binder: a natural transformation.
    hkt,
    // Polytypes stored in a data structure and used at three classes.
    stored,
);

#[test]
fn eff_row() {
    run_leak_checked("rank-n-eff_row", common::cinch_corpus::source("rank_n", "eff_row"));
}

#[test]
fn escape_through_an_outer_metavariable_is_refused() {
    refused_any(
        "rank-n-escape",
        include_str!("fixtures/rank_n/bad_escape.cinch"),
        // Cinch: the established rigid-escape refusal.
        &["the polymorphic type variable `a` would escape its `forall`", "a quantified type variable escapes its scope"][..],
    );
}

#[test]
fn impredicative_instantiation_is_refused() {
    refused(
        "rank-n-impredicative",
        include_str!("fixtures/rank_n/bad_impredicative.cinch"),
        "a type variable cannot stand for a polymorphic type",
    );
}

#[test]
fn nested_using_constraints_work() {
    run_leak_checked(
        "rank-n-using",
        common::cinch_corpus::source("rank_n", "nested_using_constraints_work"),
    );
}

#[test]
fn quantifier_mismatch_is_refused() {
    refused(
        "rank-n-arity",
        include_str!("fixtures/rank_n/bad_arity.cinch"),
        "polymorphic types differ in their quantifiers: expected (forall a b. (a -> (b -> a)))",
    );
}

#[test]
fn a_monomorphic_function_is_not_polymorphic() {
    refused_any("rank-n-mono", include_str!("fixtures/rank_n/bad_mono.cinch"),
        &[common::cinch_corpus::source("rank_n", "a_monomorphic_function_is_not_polymorphic"), common::cinch_corpus::source("rank_n", "a_monomorphic_function_is_not_polymorphic_2")]);
}

#[test]
fn a_negative_occurrence_under_a_polytype_is_refused() {
    refused_any(
        "rank-n-positivity",
        include_str!("fixtures/rank_n/bad_positive.cinch"),
        &["Main.Bad occurs negatively in field", "recursive field is negative"],
    );
}

#[test]
fn an_effectful_generalisation_body_is_refused() {
    // The dictionary of a polymorphic value is built once per reached class
    // vector, so building it twice must be unobservable: the body is pure.
    refused(
        "rank-n-impure",
        common::cinch_corpus::source("rank_n", "an_effectful_generalisation_body_is_refused"),
        "a polymorphic value must be pure to build",
    );
}

#[test]
fn shadowing_an_outer_type_variable_is_refused() {
    refused(
        "rank-n-shadow",
        common::cinch_corpus::source("rank_n", "shadowing_an_outer_type_variable_is_refused"),
        "the nested forall binder `a` shadows a type variable already in scope",
    );
}

#[test]
fn a_rank_n_signature_renders_back_to_source() {
    use common::cinch_corpus::{fill, source};

    let producer = source("rank_n", "a_rank_n_signature_renders_back_to_source");
    let dir = common::project("rank-n-interface", &[("producer.cinch", producer)]);
    let interfaces = common::check_interfaces(&dir, "producer.cinch").expect("check producer");
    let interface = interfaces.iter().find(|i| i.module == "producer").expect("producer interface");
    let both = interface.exports.values.iter().find(|v| v.name == "both").expect("both exported");

    let consumer = fill(
        source("rank_n", "a_rank_n_signature_renders_back_to_source_2"),
        &[("scheme", &both.scheme)],
    );
    std::fs::write(dir.join("Main.cinch"), consumer).expect("write consumer");
    common::check(&dir, "Main.cinch").expect("use the published scheme as a source annotation");
    common::cleanup(&dir);
}
