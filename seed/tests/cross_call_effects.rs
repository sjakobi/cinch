//! Cross-call Koka-style algebraic effect handlers (`Effect.Throw`, tail-resumptive
//! and abortive handlers, cooperative bubbling, exact Perceus RC, `%1` linearity
//! soundness, flow-sensitive narrowing, and zero-overhead pure functions).
//!
//! Routed through `common::build_executable` / `common::check` / `common::drive`
//! so the same suite runs against both the Rust seed and Stage 3.

mod common;
use std::process::Command;

fn run_leak_checked(tag: &str, source: &str) {
    let dir = common::project(tag, &[("Main.cinch", source)]);
    let exe = common::build_executable(&dir, "Main.cinch", "cross-eff")
        .unwrap_or_else(|e| panic!("{tag}: {e}"));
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
        "{tag}: every block must be released cleanly on abort/resume; stderr:\n{stderr}"
    );
    common::cleanup(&dir);
}

fn refused_any(tag: &str, source: &str, needles: &[&str]) {
    let dir = common::project(tag, &[("Main.cinch", source)]);
    let error = common::check(&dir, "Main.cinch").expect_err(tag);
    assert!(
        needles.iter().any(|needle| error.contains(needle)),
        "{tag}: expected one of {needles:?} in:\n{error}"
    );
    common::cleanup(&dir);
}

#[test]
fn throw_deep_recursive_short_circuit_is_leak_free() {
    run_leak_checked(
        "throw-deep-recursive",
        common::cinch_corpus::source("cross_call_effects", "throw_deep_recursive_short_circuit_is_leak_free"),
    );
}

#[test]
fn throw_higher_order_map_and_fold_short_circuit_leak_free() {
    run_leak_checked(
        "throw-higher-order-map-fold",
        common::cinch_corpus::source("cross_call_effects", "throw_higher_order_map_and_fold_short_circuit_leak_free"),
    );
}

#[test]
fn nested_multiple_typed_throws_and_polymorphic_ensure() {
    run_leak_checked(
        "nested-typed-throws",
        common::cinch_corpus::source("cross_call_effects", "nested_multiple_typed_throws_and_polymorphic_ensure"),
    );
}

#[test]
fn non_tail_handle_expressions_compose_cleanly() {
    run_leak_checked(
        "non-tail-handles",
        common::cinch_corpus::source("cross_call_effects", "non_tail_handle_expressions_compose_cleanly"),
    );
}

#[test]
fn cross_call_tail_resumptive_and_mixed_handlers() {
    run_leak_checked(
        "tail-and-mixed-handlers",
        common::cinch_corpus::source("cross_call_effects", "cross_call_tail_resumptive_and_mixed_handlers"),
    );
}

#[test]
fn flow_sensitive_narrowing_after_throw_guard() {
    run_leak_checked(
        "flow-sensitive-throw",
        common::cinch_corpus::source("cross_call_effects", "flow_sensitive_narrowing_after_throw_guard"),
    );
}

#[test]
fn static_refusals_for_linear_abort_and_nontail_cross_call() {
    refused_any(
        "linear-live-across-throw",
        common::cinch_corpus::source("cross_call_effects", "static_refusals_for_linear_abort_and_nontail_cross_call"),
        &["must be used exactly once", "linear"],
    );

    refused_any(
        "linear-live-across-aborting-handler",
        common::cinch_corpus::source("cross_call_effects", "static_refusals_for_linear_abort_and_nontail_cross_call_2"),
        &["must be used exactly once", "linear"],
    );

    refused_any(
        "linear-live-across-cross-call-default-effect",
        common::cinch_corpus::source("cross_call_effects", "static_refusals_for_linear_abort_and_nontail_cross_call_3"),
        &["must be used exactly once", "linear"],
    );

    refused_any(
        "non-multishot-resume-twice-refused",
        common::cinch_corpus::source("cross_call_effects", "static_refusals_for_linear_abort_and_nontail_cross_call_4"),
        &["at most once", "multiplicity"],
    );

    refused_any(
        "affine-live-across-multishot-refused",
        common::cinch_corpus::source("cross_call_effects", "static_refusals_for_linear_abort_and_nontail_cross_call_5"),
        &[common::cinch_corpus::source("cross_call_effects", "static_refusals_for_linear_abort_and_nontail_cross_call_6"), "at most once"],
    );

    refused_any(
        "mut-borrow-live-across-multishot-refused",
        common::cinch_corpus::source("cross_call_effects", "static_refusals_for_linear_abort_and_nontail_cross_call_7"),
        &[common::cinch_corpus::source("cross_call_effects", "static_refusals_for_linear_abort_and_nontail_cross_call_8"), "Mut"],
    );

    refused_any(
        "multishot-escaping-with-scope-refused",
        common::cinch_corpus::source("cross_call_effects", "static_refusals_for_linear_abort_and_nontail_cross_call_9"),
        &["withScope", common::cinch_corpus::source("cross_call_effects", "static_refusals_for_linear_abort_and_nontail_cross_call_10")],
    );

    refused_any(
        "multishot-inside-memo-group-refused",
        common::cinch_corpus::source("cross_call_effects", "static_refusals_for_linear_abort_and_nontail_cross_call_11"),
        &["effect cannot cross a memo group"],
    );

    refused_any(
        "escaping-k-with-local-region-escape-refused",
        common::cinch_corpus::source("cross_call_effects", "static_refusals_for_linear_abort_and_nontail_cross_call_13"),
        &["region escape", "escaping continuation"],
    );
}

#[test]
fn cross_call_nontail_handlers_and_recursion_are_leak_free() {
    run_leak_checked(
        "cross-call-nontail-shift",
        common::cinch_corpus::source("cross_call_effects", "cross_call_nontail_handlers_and_recursion_are_leak_free"),
    );
}

#[test]
fn multishot_amb_cross_call_nested_and_composed_are_leak_free() {
    run_leak_checked(
        "multishot-amb-cross-call",
        common::cinch_corpus::source("cross_call_effects", "multishot_amb_cross_call_nested_and_composed_are_leak_free"),
    );
}

#[test]
fn escaping_continuations_coroutines_and_early_drop_are_leak_free() {
    run_leak_checked(
        "escaping-k-coroutine",
        common::cinch_corpus::source("cross_call_effects", "escaping_continuations_coroutines_and_early_drop_are_leak_free"),
    );
}

#[test]
fn escaped_loop() {
    let source = common::cinch_corpus::source("cross_call_effects", "escaped_loop");
    let dir = common::project("escaped-loop", &[("Main.cinch", source)]);
    let exe = common::build_executable(&dir, "Main.cinch", "escaped").unwrap();
    let out = Command::new(&exe)
        .env("CINCH_STACK_SIZE", "256K")
        .env("CINCH_ALLOC_STATS", "1")
        .env_remove("CINCH_RC_DEBUG")
        .output()
        .unwrap();
    let stats = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(42), "{stats}");
    let count = |prefix: &str| stats.split_whitespace()
        .find_map(|s| s.strip_prefix(prefix)).unwrap().parse::<u64>().unwrap();
    assert_eq!(count("live="), 0, "{stats}");
    // Only the language-level objects remain. A driver allocating
    // either vector or the outer evidence entry per resume exceeds this.
    assert!(count("blocks=") <= count("header-blocks=") + 128, "{stats}");
    common::cleanup(&dir);
}

#[test]
fn pure_functions_keep_zero_overhead_llvm_ir() {
    let dir = common::project(
        "pure-zero-overhead-ir",
        &[(
            "Main.cinch",
            common::cinch_corpus::source("cross_call_effects", "pure_functions_keep_zero_overhead_llvm_ir"),
        )],
    );
    let ir_path = dir.join("out.ll");
    common::drive(cinch::driver::Mode::EmitIr, &dir, "Main.cinch", Some(ir_path.clone()))
        .expect("emit IR");
    let ir = std::fs::read_to_string(&ir_path).expect("read emitted IR");
    let pure_fn_start = ir
        .match_indices("define ")
        .find(|(idx, _)| {
            let line = ir[*idx..].lines().next().unwrap_or("");
            line.contains("pure-add") || line.contains("pure_add") || line.contains("pure$2dadd")
        })
        .map(|(idx, _)| idx)
        .expect("pure-add function definition should appear in emitted IR");
    let pure_slice = &ir[pure_fn_start..];
    let pure_fn_body = &pure_slice[..pure_slice.find("\n}\n").unwrap_or(pure_slice.len())];
    assert!(
        !pure_fn_body.contains("cinch_ev_is_yielding"),
        "pure function must not emit cooperative yield checks:\n{pure_fn_body}"
    );
    let exe = common::build_executable(&dir, "Main.cinch", "pure-ir-exe")
        .expect("build pure-ir-exe");
    let out = Command::new(&exe)
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_RC_DEBUG", "1")
        .output()
        .expect("run pure-ir-exe");
    assert_eq!(out.status.code(), Some(42));
    common::cleanup(&dir);
}

// Inspect the IR that was linked for this test. Both backends can put
// a thin wrapper in front of the actual loop.
fn check_handler_loops(ir: &str, expected: &[(&str, usize)]) {
    for &(name, count) in expected {
        let marker = format!(".{name}$handled");
        let mut loops = 0;
        for body in ir.split("\ndefine ").skip(1).filter_map(|s| s.split_once("\n}").map(|p| p.0)) {
            let header = body.lines().next().unwrap();
            if !header.contains(&marker) || header.contains(".app") || header.contains(".tapp") {
                continue;
            }
            let saves_payload = matches!(name, "ordered" | "saved" | "limited" | "proved") && !header.contains("$replay");
            if saves_payload {
                // A fresh stack node takes ownership of the old stack.
                // A retain here adds work on every edge without changing
                // either allocation counter.
                assert!(!body.contains("@cinch.typed.rc.dup.obj("), "{header} copies the stack");
            } else {
                for alloc in ["@cinch_alloc", "@cinch.typed.alloc."] {
                    assert!(!body.contains(alloc), "{alloc} in {header}");
                }
            }
            for bad in ["@cinch_ev_", "@__apply", "call i64 %"] {
                assert!(!body.contains(bad), "{bad} in {header}");
            }
            let mut labels = std::collections::BTreeSet::new();
            if body.lines().any(|line| {
                let line = line.trim();
                if let Some(label) = line.strip_suffix(':') {
                    labels.insert(label);
                }
                line.strip_prefix("br label %").is_some_and(|target| labels.contains(target))
            }) {
                if matches!(name, "ordered" | "proved") && header.contains("cinch.typed.")
                    && header.contains("$replay") {
                    assert!(body.contains("icmp ult i64") && body.contains("sub i64"),
                        "missing inline comparison or subtraction in {header}");
                }
                loops += 1;
            }
        }
        assert_eq!(loops, count, "{name} must lower to {count} local loops");
    }
}

#[test]
fn continuation_machine() {
    let source = common::cinch_corpus::source("cross_call_effects", "continuation_machine");
    let dir = common::project("continuation-machine", &[("Main.cinch", source)]);
    let exe = common::build_executable(&dir, "Main.cinch", "continuations").unwrap();
    check_handler_loops(
        &std::fs::read_to_string(exe.with_extension("ll")).unwrap(),
        &[("direct", 1), ("pending", 2), ("deferred", 2), ("ordered", 2)],
    );
    let out = Command::new(&exe)
        .env("CINCH_STACK_SIZE", "256K")
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_RC_DEBUG", "1")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("leaked=0"), "{out:?}");
    // A tenfold increase in requests must not grow the repeated-frame
    // stack. RC debug quarantines freed allocations, so measure without it.
    let allocations = |args: &[&str]| {
        let run = Command::new(&exe)
            .args(args)
            .env("CINCH_STACK_SIZE", "256K")
            .env("CINCH_ALLOC_STATS", "1")
            .env_remove("CINCH_RC_DEBUG")
            .output()
            .unwrap();
        assert!(run.status.success(), "{run:?}");
        let stats = String::from_utf8_lossy(&run.stderr);
        let counter = |prefix: &str| {
            stats.split_whitespace()
                .find_map(|s| s.strip_prefix(prefix))
                .unwrap_or_else(|| panic!("missing {prefix} in {stats}"))
                .parse::<usize>()
                .unwrap()
        };
        (counter("blocks="), counter("peak="))
    };
    for mode in ["direct", "pending", "ordered"] {
        let (small, small_peak) = allocations(&[mode]);
        let (large, large_peak) = allocations(&[mode, "large"]);
        // Only ordered saves a distinct caller payload on every request.
        // Allow a little slack for process arguments.
        let extra = if mode == "ordered" { 900_000 } else { 0 };
        assert!(large <= small + extra + 64, "{mode}: {small} -> {large} blocks");
        if mode == "ordered" {
            let (blocks, peak) = allocations(&["manual", "large"]);
            assert!(large <= blocks + 64 && large_peak <= peak + 4096,
                "saved payloads {large}/{large_peak}, manual {blocks}/{peak}");
        } else {
            assert!(large_peak <= small_peak + 4096, "{mode}: peak {small_peak} -> {large_peak}");
        }
    }
    if std::env::var_os("CINCH_BENCH_RESUMPTIONS").is_some() {
        benchmark_resumptions(&exe);
    }
    common::cleanup(&dir);
}

fn benchmark_resumptions(exe: &std::path::Path) {
    let run = |mode: &str, stats: bool| {
        let mut cmd = Command::new(exe);
        cmd.args([mode, "large"]).env("CINCH_STACK_SIZE", "256K");
        for key in ["CINCH_ALLOC_STATS", "CINCH_LEAK_CHECK", "CINCH_RC_DEBUG"] {
            cmd.env_remove(key);
        }
        if stats {
            cmd.env("CINCH_ALLOC_STATS", "1");
        }
        let start = std::time::Instant::now();
        let out = cmd.output().unwrap();
        let ms = start.elapsed().as_secs_f64() * 1000.0;
        assert!(out.status.success(), "{mode}: {out:?}");
        if stats {
            eprintln!("{mode} {}", String::from_utf8_lossy(&out.stderr));
        }
        ms
    };
    let median = |mut xs: Vec<f64>| {
        xs.sort_by(f64::total_cmp);
        (xs[9] + xs[10]) / 2.0
    };
    for (mode, reference) in [
        ("direct", "accumulate"),
        ("pending", "accumulate"),
        ("pending", "saved"),
        ("ordered", "manual"),
    ] {
        run(mode, true);
        run(reference, true);
        let mut pairs = Vec::new();
        for i in 0..20 {
            let pair = if i % 2 == 0 {
                (run(mode, false), run(reference, false))
            } else {
                let b = run(reference, false);
                (run(mode, false), b)
            };
            pairs.push(pair);
        }
        eprintln!(
            "{mode}/{reference} {:.3}ms / {:.3}ms, median paired ratio {:.2}",
            median(pairs.iter().map(|p| p.0).collect()),
            median(pairs.iter().map(|p| p.1).collect()),
            median(pairs.iter().map(|p| p.0 / p.1).collect()),
        );
    }
}

#[test]
fn continuation_replay_laws() {
    let source = common::cinch_corpus::source("cross_call_effects", "continuation_laws");
    let dir = common::project("replay-laws", &[("Main.cinch", source)]);
    common::check(&dir, "Main.cinch").unwrap();
    common::cleanup(&dir);
    for invalid in [
        source.replace("OtherOwners -> Edge before", "OtherOwners -> before"),
        source.replace("LastOwner -> before", "LastOwner -> Edge before"),
        source.replace("Invoke f (Invoke p x)", "Invoke p (Invoke f x)"),
        source.replace("Invoke b (Invoke a x)", "Invoke a (Invoke b x)"),
        source.replace("select-trace First (replay l x)", "select-trace Second (replay l x)"),
        source.replace("drain m f (Invoke f x)", "drain m f x"),
        // An unknown stack might have more frames. Never pick the base case.
        source.replace("(replay rest (Invoke f (Invoke p x)))", "(Invoke f (Invoke p x))"),
    ] {
        assert_ne!(source, invalid);
        refused_any("invalid-replay-law", &invalid, &["grind"]);
    }
}

#[test]
fn handler_loop_requires_the_subtraction_proof() {
    let source = common::cinch_corpus::source("cross_call_effects", "continuation_machine");
    let invalid = source.replace("in if a < r then r - a", "in if r < a then r - a");
    assert_ne!(source, invalid);
    refused_any("handler-obligation", &invalid, &["<=", "obligation", "precondition"]);
}

#[test]
fn handler_identity() {
    let source = common::cinch_corpus::source("cross_call_effects", "handler_identity");
    let mut files = common::cinch_corpus::project_files("cross_call_effects", source);
    // Keep every signature and the client fixed. Change just the reply.
    let provider = files[1].1;
    let changed = provider.replacen("a + 1", "a + 3", 1);
    assert_ne!(changed, provider);
    for (body, expected) in [(provider, 0), (changed.as_str(), 3)] {
        files[1].1 = body;
        let (exit, output, ir) = common::source_frontend::run_project_ir_at_scope(&files, true).unwrap();
        assert_eq!(exit, expected, "{output}");
        check_handler_loops(&ir, &[
            ("across", 1), ("via", 1), ("local", 1), ("saved", 2),
            ("limited", 2), ("proved", 2), ("choice", 3),
        ]);
    }
}

#[test]
fn yielding_tail_calls_through_bindings_keep_a_constant_stack() {
    let source = common::cinch_corpus::source("cross_call_effects", "countdown_bindings");
    let dir = common::project("countdown-bindings", &[("Main.cinch", source)]);
    let exe = common::build_executable(&dir, "Main.cinch", "countdown").unwrap();
    let out = Command::new(exe).env("CINCH_STACK_SIZE", "1M").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    std::fs::remove_dir_all(dir).unwrap();
}
