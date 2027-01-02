//! Sealed finite-array payload evidence admits recursion without granting unknown variance.
mod common;

use common::source_frontend::check_sources;
use serde::Deserialize;

#[test]
fn nested_positivity_tracks_each_parameter_of_the_same_wrapper() {
    let suite = "nested_array_positivity";
    let name = "nested_positivity_tracks_each_parameter_of_the_same_wrapper";
    check_sources(common::cinch_corpus::source(suite, name), "Main.cinch").unwrap();
    let negative = common::cinch_corpus::source(suite, &format!("{name}_2"));
    let error = check_sources(negative, "Main.cinch").unwrap_err();
    assert!(error.contains("positivity"), "{error}");
}

/// One source verdict with a required semantic diagnostic for every refusal.
#[derive(Deserialize)]
struct Case {
    name: String,
    source: String,
    accepted: bool,
    diagnostic: String,
}

/// Check the same source corpus through the selected frontend and require named failures.
#[test]
fn source_array_payload_admission_preserves_strict_positivity_boundaries() {
    let cases: Vec<Case> = serde_json::from_str(include_str!(
        "fixtures/nested-array-positivity-vectors.json"
    ))
    .unwrap();
    for case in cases {
        match check_sources(&case.source, "nested-array-positivity") {
            Ok(()) => assert!(case.accepted, "{} unexpectedly checked", case.name),
            Err(error) => {
                assert!(!case.accepted, "{} failed: {error}", case.name);
                assert!(
                    error.contains(&case.diagnostic),
                    "{}: expected {:?}, got {error}",
                    case.name,
                    case.diagnostic
                );
            }
        }
    }
}

/// Explain a stable diagnostic exit without collapsing private context failures into source cases.
fn failure_description(code: Option<i32>) -> String {
    /// Stable labels match the one-based private fixture order.
    const CONTEXT_CASES: [&str; 14] = [
        "actual sealed primitive payload",
        "missing compiler-owned certificate",
        "competing local type header",
        "competing imported defining identity",
        "competing local alias name",
        "ordinary imported flag preserves real builtin authority",
        "value binding does not replace a type identity",
        "unrelated qualified constructor",
        "shadowed higher-kinded binder",
        "forged primitive constructor kind",
        "oversaturated primitive application",
        "recursive quantified value domain",
        "array-wrapped quantified value domain",
        "uncertified structural refinement wrapper",
    ];
    match code {
        Some(value) if (101..=114).contains(&value) => format!(
            "private context condition {}: {}",
            value - 100,
            CONTEXT_CASES[(value - 101) as usize]
        ),
        Some(value) if value > 0 => {
            let cases: Vec<Case> = serde_json::from_str(include_str!(
                "fixtures/nested-array-positivity-vectors.json"
            ))
            .unwrap();
            match cases.get((value - 1) as usize) {
                Some(case) => format!("source case {value}: {}", case.name),
                None => format!("unexpected process exit {value}"),
            }
        }
        other => format!("process status {other:?}"),
    }
}

/// Execute the actual Native source elaborator in normal reclamation and poisoned-free profiles.
#[test]
fn cinch_source_array_payload_evidence_matches_the_independent_verdicts() {
    let inference = format!(
        "{}\n{}",
        include_str!("../../compiler/cinch/infer.cinch"),
        include_str!("fixtures/nested-array-positivity-context.cinch")
    );
    let source = include_str!("../../compiler/programs/Run.NestedArrayPositivity.cinch");
    let marker = "main = first-failure ";
    assert_eq!(source.matches(marker).count(), 1);
    let checked_source = source.replace(
        marker,
        "main = let context-failure = payload-context-first-failure () in if context-failure == 0 then first-failure ",
    );
    let checked_source = format!("{} else 100 + context-failure\n", checked_source.trim_end());
    let directory = common::project(
        "nested_array_positivity",
        &[
            (
                "cinch/check.cinch",
                include_str!("../../compiler/cinch/check.cinch"),
            ),
            (
                "cinch/resolve.cinch",
                include_str!("../../compiler/cinch/resolve.cinch"),
            ),
            (
                "cinch/inputs.cinch",
                include_str!("../../compiler/cinch/inputs.cinch"),
            ),
            ("cinch/infer.cinch", &inference),
            ("Main.cinch", &checked_source),
        ],
    );
    let executable = directory.join("nested-array-positivity");
    let profile = cinch::core::TargetProfile {
        reclaim: true,
        rc_debug: true,
        ..cinch::core::TargetProfile::native()
    };
    common::drive_with_profile(
        cinch::driver::Mode::Build,
        cinch::check::StageMode::Refresh,
        &directory,
        "Main.cinch",
        Some(executable.clone()),
        &profile,
    )
    .expect("build sealed-array positivity checker");
    for poisoned in [false, true] {
        let output = std::process::Command::new(&executable)
            .env("CINCH_HEAP_LIMIT", if poisoned { "256M" } else { "32M" })
            .env("CINCH_STACK_SIZE", "8M")
            .env("CINCH_LEAK_CHECK", "1")
            .env("CINCH_RC_DEBUG", if poisoned { "1" } else { "0" })
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(0),
            "poisoned={poisoned}, {}: {}",
            failure_description(output.status.code()),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stderr).contains("leaked=0"));
    }
    common::cleanup(&directory);
}

/// Finite nested arrays retain managed leaves through persistent updates, shared values and temporary-owner release.
#[test]
fn recursive_array_runtime_owners_survive_persistent_aliases() {
    let directory = common::project(
        "nested_array_runtime",
        &[
            (
                "data/array.cinch",
                include_str!("../../packages/stdlib/data/array.cinch"),
            ),
            (
                "Main.cinch",
                include_str!("fixtures/nested-array-runtime-control.cinch"),
            ),
        ],
    );
    let executable = directory.join("nested-array-runtime");
    let profile = cinch::core::TargetProfile {
        reclaim: true,
        rc_debug: true,
        ..cinch::core::TargetProfile::native()
    };
    common::drive_with_profile(
        cinch::driver::Mode::Build,
        cinch::check::StageMode::Refresh,
        &directory,
        "Main.cinch",
        Some(executable.clone()),
        &profile,
    )
    .expect("build actual finite recursive-array runtime fixture");
    for poisoned in [false, true] {
        let output = std::process::Command::new(&executable)
            .env("CINCH_HEAP_LIMIT", if poisoned { "256M" } else { "32M" })
            .env("CINCH_STACK_SIZE", "8M")
            .env("CINCH_LEAK_CHECK", "1")
            .env("CINCH_RC_DEBUG", if poisoned { "1" } else { "0" })
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(0),
            "poisoned={poisoned}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stderr).contains("leaked=0"));
    }
    common::cleanup(&directory);
}

#[test]
fn positivity_diagnostic_points_to_the_constructor_field_type() {
    let bad_field = "(Tree -> Unit)";
    for (constructor, field, ordinal) in [
        ("BadFirst :: (Tree -> Unit) -> Tree", bad_field, 1),
        ("BadSecond :: Int -> (Tree -> Unit) -> Tree", bad_field, 2),
        (
            "BadNamed :: Nat -> (callback :: (Tree -> Unit)) -> Tree",
            bad_field,
            2,
        ),
        (
            "BadQuantified :: forall (n :: Nat). Int -> Nat -> (Tree -> Unit) -> Tree",
            bad_field,
            3,
        ),
        ("BadUsage :: Int %1 -> (Tree -> Unit) -> Tree", bad_field, 2),
        ("BadNested :: Int -> Array (Tree -> Unit) -> Tree", "Array", 2),
    ] {
        let source = common::cinch_corpus::fill(&common::cinch_corpus::source("nested_array_positivity", "positivity_diagnostic_points_to_the_constructor_field_type"), &[("_n_constructor", &(constructor).to_string())]);
        let name = constructor.split_once(" :: ").unwrap().0;
        // A parenthesized type can start at its opening parenthesis or at
        // the first token inside it. Both locations select the same field.
        let column = 5 + constructor.find(field).unwrap();
        let wanted = format!("field {ordinal} of constructor `{name}`");
        let error = check_sources(&source, "positivity-field.cinch").unwrap_err();
        assert!(
            error.lines().any(|line| {
                line.contains(&wanted)
                    && [column, column + 1]
                        .iter()
                        .any(|col| {
                            line.starts_with(&format!("4:{col}:"))
                                || line.contains(&format!("positivity-field.cinch:4:{col})"))
                        })
            }),
            "expected {wanted} at line 4, column {column} or {}: {error}",
            column + 1,
        );
        let positive = source.replace(bad_field, "(Unit -> Tree)");
        check_sources(&positive, "positivity-field-control.cinch").unwrap();
    }
}
