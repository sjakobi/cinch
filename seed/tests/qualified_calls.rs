//! Saturation and constant-space calls carrying checked runtime evidence.
mod common;
#[path = "common/inspection.rs"]
#[allow(dead_code)]
mod inspection;

use cinch::driver::Mode;
use inspection::{Graph, Kind};
use std::cell::Cell;

/// Compile one source and retain the generated LLVM beside a checked runtime execution.
fn run(source: &str) -> String {
    run_expected(source, b"")
}

/// Preserve observable effect order while checking runtime ownership and the emitted calls.
fn run_expected(source: &str, expected_stdout: &[u8]) -> String {
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(directory.path().join("Main.cinch"), source).unwrap();
    let exe = directory.path().join("consumer");
    let profile = cinch::core::TargetProfile {
        reclaim: true,
        rc_debug: true,
        ..cinch::core::TargetProfile::native()
    };
    common::drive_with_profile(
        Mode::Build,
        cinch::check::StageMode::Refresh,
        directory.path(),
        "Main.cinch",
        Some(exe.clone()),
        &profile,
    )
    .unwrap();
    let output = std::process::Command::new(&exe)
        .env("CINCH_STACK_SIZE", "8M")
        .env("CINCH_HEAP_LIMIT", "16M")
        .env("CINCH_RC_DEBUG", "1")
        .env("CINCH_LEAK_CHECK", "1")
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("leaked=0"));
    assert_eq!(output.stdout, expected_stdout);
    std::fs::read_to_string(exe.with_extension("ll")).unwrap()
}

// Borrow inference can leave only a private worker. Inspect its body
// even when a public forwarding entry also exists.
fn worker<'a>(graph: &'a Graph, name: &str) -> &'a str {
    let owned = format!("cinch.typed.m.Main.{name}");
    let borrowed = format!("[0]{owned}#b");
    graph
        .names()
        .find(|&n| n == borrowed)
        .or_else(|| graph.names().find(|&n| n == owned))
        .unwrap_or_else(|| panic!("missing worker {name}"))
}

/// Saturated evidence calls avoid partial closures while genuine partial and excess applications still work.
#[test]
fn qualified_calls_preserve_saturation_partial_and_excess_arguments() {
    let ir = run(common::cinch_corpus::source(
        "qualified_calls",
        "qualified_calls_preserve_saturation_partial_and_excess_arguments",
    ));
    if common::external_frontend::configured().unwrap().is_some() {
        let graph = Graph::parse(&ir).unwrap();
        let caller = worker(&graph, "caller");
        let plus = worker(&graph, "plus");
        let direct = Cell::new(false);
        // Visiting the callees without following their bodies checks a direct edge.
        let findings = graph
            .inspect_where(caller, |name, _| {
                if name == plus {
                    direct.set(true);
                }
                name == caller
            })
            .unwrap();
        assert!(direct.get(), "{caller} did not call {plus} directly");
        assert!(
            findings.iter().all(|f| f.kind == Kind::External),
            "saturated call still builds an application chain: {findings:#?}"
        );
    }
}

/// Mutual recursion includes the evidence prefix in its shared prototype even when source arities differ.
#[test]
fn qualified_mutual_tail_calls_keep_constant_stack_and_heap() {
    let ir = run(common::cinch_corpus::source("qualified_calls", "qualified_mutual_tail_calls_keep_constant_stack_and_heap"));
    if common::external_frontend::configured().unwrap().is_some() {
        assert!(ir.contains("musttail call i64 @\"cinch.typed.m.Main.odd#tail\""));
        assert!(ir.contains("musttail call i64 @\"cinch.typed.m.Main.even#tail\""));
    }
}

/// Owned evidence survives mutual transfers, partial capture and the final boxed result without count imbalance.
#[test]
fn qualified_owned_evidence_is_retained_before_frame_roots_are_dropped() {
    run(common::cinch_corpus::source("qualified_calls", "qualified_owned_evidence_is_retained_before_frame_roots_are_dropped"));
}

/// An effectful application stage runs before evaluating an excess argument to its returned function.
#[test]
fn qualified_excess_arguments_preserve_observable_effect_order() {
    run_expected(
        common::cinch_corpus::source("qualified_calls", "qualified_excess_arguments_preserve_observable_effect_order"),
        b"1F2",
    );
}

/// A function returned through a local alias preserves every effectful application boundary.
#[test]
fn qualified_nested_effectful_stages_keep_arguments_after_their_prefix() {
    run_expected(
        common::cinch_corpus::source("qualified_calls", "qualified_nested_effectful_stages_keep_arguments_after_their_prefix"),
        b"1F2G3",
    );
}

/// Applying the last dictionary in a loop must keep both halves of the result on a bounded stack.
#[test]
fn qualified_wide_results_reuse_the_call_frame() {
    run(common::cinch_corpus::source(
        "qualified_calls",
        "qualified_wide_results_reuse_the_call_frame",
    ));
}

/// The apply stub stores both registers even when the source record is smaller.
#[test]
fn qualified_record_results_fill_two_words() {
    let ir = run(common::cinch_corpus::source(
        "qualified_calls",
        "qualified_record_results_fill_two_words",
    ));
    if common::external_frontend::configured().unwrap().is_some() {
        let graph = Graph::parse(&ir).unwrap();
        let force = worker(&graph, "force$2dvalue");
        let blocks = graph.blocks(force).unwrap();
        assert!(
            blocks
                .iter()
                .flat_map(|(_, lines, _)| *lines)
                .any(|line| line.contains("alloca { i64, i64 }, align 8")),
            "{force} must reserve two words: {blocks:#?}"
        );
    }
}
