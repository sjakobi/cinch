//! Codata and guardedness tests (P8): `codata` observations, `Later` as a
//! guarded modality distinct from `Thunk`, `corec` with productivity
//! checking, and the productivity-loss rule for unrestricted filtering
//! (core language specification section 9; codata and guardedness design).

mod common;

use common::source_frontend::{check_sources, run_source};

fn expect_ok(name: &str, src: &str, expected: i32) {
    match run_source(src) {
        Ok(code) => assert_eq!(code, expected, "{name}: expected exit {expected}, got {code}"),
        Err(e) => panic!("{name}: compilation failed: {e}"),
    }
}

fn expect_check_ok(name: &str, src: &str) {
    if let Err(e) = check_sources(src, "<test>") {
        panic!("{name}: expected the program to check, but it failed: {e}");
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

fn stream_src() -> &'static str {
    common::cinch_corpus::source("codata", "stream")
}

#[test]
fn corec_stream_observes_head_and_tail() {
    expect_ok(
        "stream-observe",
        &common::cinch_corpus::fill(&common::cinch_corpus::source("codata", "corec_stream_observes_head_and_tail"), &[("STREAM", &(stream_src()).to_string())]),
        0,
    );
}

#[test]
fn guarded_delay_and_force_accepted() {
    expect_ok(
        "guarded-later",
        common::cinch_corpus::source("codata", "guarded_delay_and_force_accepted"),
        0,
    );
}

#[test]
fn unproductive_corec_is_rejected_naming_the_call() {
    // `corec loop = loop` masquerades as a total stream: the guard check
    // rejects it and names the unguarded call.
    expect_err(
        "corec-loop",
        &common::cinch_corpus::fill(&common::cinch_corpus::source("codata", "unproductive_corec_is_rejected_naming_the_call"), &[("STREAM", &(stream_src()).to_string())]),
        "unguarded recursive call to `loop`",
    );
    // A recursive call outside a `delay` in a `Later` observation is
    // unguarded wherever it sits.
    expect_err(
        "corec-unguarded-head",
        &common::cinch_corpus::fill(&common::cinch_corpus::source("codata", "unproductive_corec_is_rejected_naming_the_call_2"), &[("STREAM", &(stream_src()).to_string())]),
        "unguarded recursive call to `bad`",
    );
    expect_err(
        "corec-unguarded-body",
        &common::cinch_corpus::fill(&common::cinch_corpus::source("codata", "unproductive_corec_is_rejected_naming_the_call_3"), &[("STREAM", &(stream_src()).to_string())]),
        "unguarded recursive call to `worse`",
    );
}

#[test]
fn corec_mutual_group_requires_a_guard_on_each_recursive_call() {
    let source = common::cinch_corpus::fill(&common::cinch_corpus::source("codata", "corec_mutual_group_requires_a_guard_on_each_recursive_call"), &[("STREAM", &(stream_src()).to_string())]);
    expect_check_ok("guarded-cycle", &source);
    expect_err(
        "unguarded-cycle",
        &source.replace(
            "third n = Stream { head = n, tail = delay (\\() -> first (n + 1)) }",
            "third n = first (n + 1)",
        ),
        "unguarded recursive call to `first`",
    );
}

#[test]
fn corec_needs_an_observation_layer_per_step() {
    expect_err(
        "corec-no-construction",
        &common::cinch_corpus::fill(&common::cinch_corpus::source("codata", "corec_needs_an_observation_layer_per_step"), &[("STREAM", &(stream_src()).to_string())]),
        "must build its codata type at every step",
    );
}

#[test]
fn later_is_not_interchangeable_with_thunk() {
    // A `Thunk` where a `Later` is expected: rejected, never converted.
    expect_err(
        "thunk-where-later",
        common::cinch_corpus::source("codata", "later_is_not_interchangeable_with_thunk"),
        "Later and Thunk are distinct",
    );
    // And the other direction.
    expect_err(
        "later-where-thunk",
        common::cinch_corpus::source("codata", "later_is_not_interchangeable_with_thunk_2"),
        "Later and Thunk are distinct",
    );
    // `Later` is a modality with no effect row; `Thunk {e} a` is where
    // effectful deferral lives.
    expect_err(
        "later-with-effect-row",
        common::cinch_corpus::source("codata", "later_is_not_interchangeable_with_thunk_3"),
        "Later must be applied to exactly one type",
    );
}

#[test]
fn later_must_not_be_an_unrestricted_thunk() {
    // The usage-multiplicity rule: a `Later` is consumed by `force`, so a
    // `%many` Later (an unrestricted thunk in disguise) is rejected.
    expect_err(
        "later-many",
        common::cinch_corpus::source("codata", "later_must_not_be_an_unrestricted_thunk"),
        "unrestricted-thunk",
    );
    // Forcing a bound `Later` twice violates its `%aff` default.
    expect_err(
        "later-force-twice",
        common::cinch_corpus::source("codata", "later_must_not_be_an_unrestricted_thunk_2"),
        "at most once",
    );
    // `force` of a Later performs nothing; a Later body must be pure.
    expect_err(
        "later-delay-not-pure",
        common::cinch_corpus::source("codata", "later_must_not_be_an_unrestricted_thunk_3"),
        "a `delay` building a `Later` must be pure",
    );
}

fn pstream_src() -> &'static str {
    common::cinch_corpus::source("codata", "pstream")
}

#[test]
fn unrestricted_filter_loses_productivity() {
    // An unrestricted filter cannot be a `corec`: the skip branch
    // recurses unguarded.
    expect_err(
        "filter-corec",
        &common::cinch_corpus::fill(&common::cinch_corpus::source("codata", "unrestricted_filter_loses_productivity"), &[("STREAM", &(stream_src()).to_string())]),
        "unguarded recursive call to `filter`",
    );
    // Written as an ordinary definition it may not promise productivity:
    // the unguarded search must be reflected in its type as `Diverge`.
    expect_err(
        "filter-pure-type",
        &common::cinch_corpus::fill(&common::cinch_corpus::source("codata", "unrestricted_filter_loses_productivity_2"), &[("STREAM", &(stream_src()).to_string())]),
        "reflect the loss of productivity",
    );
    // With `Diverge` declared it still cannot return a productive
    // `Stream`: the next-match search would hide in a `Later` guard.
    expect_err(
        "filter-into-later",
        &common::cinch_corpus::fill(&common::cinch_corpus::source("codata", "unrestricted_filter_loses_productivity_3"), &[("STREAM", &(stream_src()).to_string())]),
        "a `delay` building a `Later` must be pure",
    );
    // The honest form: the loss of productivity lives in the observation
    // types (`Thunk {Diverge}` instead of `Later`), and the search runs at
    // call time under a declared `Diverge`. The definition checks.
    let filter_src = |main: &str| {
        common::cinch_corpus::fill(&common::cinch_corpus::source("codata", "unrestricted_filter_loses_productivity_4"), &[("STREAM", &(stream_src()).to_string()), ("PSTREAM", &(pstream_src()).to_string()), ("main", &(main).to_string())])
    };
    expect_check_ok("filter-pstream", &filter_src("0"));
    // And its `Diverge` does not leak into total code: consuming the
    // filtered stream from a pure `main` is refused, so the filter never
    // promises a productive output stream (core language specification
    // section 9).
    expect_err(
        "filter-pstream-total-use",
        &filter_src("if (filter (\\x -> x > 1) (from 0)).head == 2 then 0 else 1"),
        "must be pure",
    );
}

#[test]
fn codata_keeps_thunk_and_memo_discipline() {
    // An observation closure may run any number of times: a `%1` thunk
    // cannot be forced from one (ownership and usage design, section 2).
    expect_err(
        "one-shot-thunk-in-observation",
        common::cinch_corpus::source("codata", "codata_keeps_thunk_and_memo_discipline"),
        "unboundedly",
    );
    // A memo cell caches `Share` values; an infinite stream is not one, so
    // the bare use is refused rather than silently shared (laziness
    // specification, section 5).
    expect_err(
        "memo-of-stream",
        &common::cinch_corpus::fill(&common::cinch_corpus::source("codata", "codata_keeps_thunk_and_memo_discipline_2"), &[("STREAM", &(stream_src()).to_string())]),
        "Copy",
    );
}

#[test]
fn codata_is_observed_not_destructured() {
    expect_err(
        "codata-pattern",
        &common::cinch_corpus::fill(&common::cinch_corpus::source("codata", "codata_is_observed_not_destructured"), &[("STREAM", &(stream_src()).to_string())]),
        "observed, not destructured",
    );
    expect_err(
        "codata-constructor-value",
        &common::cinch_corpus::fill(&common::cinch_corpus::source("codata", "codata_is_observed_not_destructured_2"), &[("STREAM", &(stream_src()).to_string())]),
        "observed construction form",
    );
}

#[test]
fn acceptance_example_04_productive_stream_checks() {
    let src = include_str!("../../examples/source/04-productive-stream.cinch");
    if let Err(e) = check_sources(src, "04-productive-stream.cinch") {
        panic!("example 04 must check end to end: {e}");
    }
}

#[test]
fn clocked_later_fixes_under_one_clock() {
    expect_ok("clocked-later", common::cinch_corpus::source("codata", "clocked_later_fixes_under_one_clock"), 0);
}

#[test]
fn mismatched_clocks_do_not_compose() {
    let error = check_sources(common::cinch_corpus::source("codata", "mismatched_clocks_do_not_compose"), "<test>")
        .expect_err("`laterAp` mixed two clocks")
        .to_string();
    assert!(
        error.contains("regions do not match") || (error.contains("k1") && error.contains("k2")),
        "expected a clock mismatch, got: {error}"
    );
}

#[test]
fn force_clock_needs_a_polymorphic_clock() {
    expect_err(
        "clock-escape",
        common::cinch_corpus::source("codata", "force_clock_needs_a_polymorphic_clock"),
        "forceClock requires a clock-polymorphic",
    );
}
