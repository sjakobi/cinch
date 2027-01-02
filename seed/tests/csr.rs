//! Constructed Sum Results (CSR): 2-variant 0/1-word uniform sums (`Option`,
//! `Result`, user sums) returned unboxed in `{ i64, i64 }` registers with zero
//! heap allocation on direct `case`-scrutinized calls and exact Perceus RC.
//!
//! Routed through `common::build_executable` so the same suite runs against
//! both the Rust seed and the Stage 3 self-hosted compiler.

mod common;
use std::process::Command;

fn run_leak_checked(tag: &str, source: &str) -> String {
    let dir = common::project(tag, &[("Main.cinch", source)]);
    let exe = common::build_executable(&dir, "Main.cinch", "csr-test")
        .unwrap_or_else(|e| panic!("{tag}: {e}"));
    let out = Command::new(&exe)
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_RC_DEBUG", "1")
        .env("CINCH_HEAP_LIMIT", "256M")
        .output()
        .expect("run the built program");
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(42), "{tag}: exit status; stderr:\n{stderr}");
    assert!(
        stderr.contains("cinch-leak: live=0 immortal=0 leaked=0"),
        "{tag}: every block must be released exactly once; stderr:\n{stderr}"
    );
    common::cleanup(&dir);
    stderr
}

#[test]
fn abort_releases_unboxed_payloads_even_without_a_field_binder() {
    run_leak_checked(
        "csr-abort",
        common::cinch_corpus::source(
            "csr",
            "abort_releases_unboxed_payloads_even_without_a_field_binder",
        ),
    );
}

#[test]
fn result_chains_with_counted_payloads_and_wildcards_are_leak_free() {
    run_leak_checked(
        "csr-result-chain",
        common::cinch_corpus::source("csr", "result_chains_with_counted_payloads_and_wildcards_are_leak_free"),
    );
}

#[test]
fn option_recursive_and_loop_paths_are_unboxed_and_leak_free() {
    run_leak_checked(
        "csr-option-loop",
        common::cinch_corpus::source("csr", "option_recursive_and_loop_paths_are_unboxed_and_leak_free"),
    );
}

#[test]
fn user_two_variant_sum_works_unboxed_and_boxed() {
    run_leak_checked(
        "csr-user-sum",
        common::cinch_corpus::source("csr", "user_two_variant_sum_works_unboxed_and_boxed"),
    );
}

#[test]
fn csr_emits_register_pair_ir_for_option_and_result() {
    let dir = common::project(
        "csr-ir-check",
        &[(
            "Main.cinch",
            common::cinch_corpus::source("csr", "csr_emits_register_pair_ir_for_option_and_result"),
        )],
    );
    let ir_path = dir.join("out.ll");
    common::drive(cinch::driver::Mode::EmitIr, &dir, "Main.cinch", Some(ir_path.clone()))
        .expect("emit IR");
    let ir = std::fs::read_to_string(&ir_path).expect("read emitted IR");
    // Both Rust seed (`#cc`) and Stage 3 (`#csr`) emit `{ i8, i64 }` workers.
    assert!(
        ir.contains("{ i8, i64 }"),
        "expected unboxed {{ i8, i64 }} CSR signature in IR"
    );
    let exe = common::build_executable(&dir, "Main.cinch", "csr-ir")
        .expect("build csr-ir");
    let out = Command::new(&exe)
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_RC_DEBUG", "1")
        .output()
        .expect("run csr-ir");
    assert_eq!(out.status.code(), Some(42));
    common::cleanup(&dir);
}

#[test]
fn specialized_niche() {
    // All three payloads erase to Raw. The full-width arm deliberately
    // returns the same integer that represents a missing Unicode scalar.
    let source = common::cinch_corpus::source("csr", "specialized_niche");
    let dir = common::project("csr-specialized", &[("Main.cinch", source)]);
    let path = dir.join("out.ll");
    common::drive(cinch::driver::Mode::EmitIr, &dir, "Main.cinch", Some(path.clone()))
        .expect("emit specialized results");
    let ir = std::fs::read_to_string(path).unwrap().replace("$2d", "-");
    for (name, sentinel) in [("choose-char", 1114112), ("choose-byte", 256)] {
        let worker = ir.split("\ndefine ").find(|body| {
            let header = body.lines().next().unwrap_or_default();
            header.contains(&format!("{name}#cc\"")) || header.contains(&format!("{name}#csr\""))
        }).unwrap_or_else(|| panic!("missing specialized {name} worker"));
        assert!(worker.contains(&format!("ret i64 {sentinel}\n")), "{worker}");
        assert!(!worker.contains("alloc.ctor"), "{worker}");
    }
    let reader = ir.split("\ndefine ").find(|body| {
        body.lines().next().unwrap_or_default().contains("read-char\"")
    }).expect("non-inlined consumer");
    assert!(reader.contains("choose-char#cc\"") || reader.contains("choose-char#csr\""),
        "an immediate let-bound match should consume the packed worker: {reader}");
    assert!(ir.lines().any(|line| {
        line.starts_with("define ") && line.contains("{ i8, i64 }")
            && (line.contains("choose-word#cc\"") || line.contains("choose-word#csr\""))
    }), "full-width payload lost its tag or was boxed");
    common::cleanup(&dir);
    run_leak_checked("csr-specialized-run", source);
}

#[test]
fn forwarding_reuses_only_plans_with_the_same_remaining_depth() {
    // The short path through mixed reaches pair with three steps left.
    // The long path reaches it with none, so the self-hosted planner must
    // reject mixed even after seeing a successful plan for pair.
    let source = common::cinch_corpus::source(
        "csr", "forwarding_reuses_only_plans_with_the_same_remaining_depth",
    );
    let ir = common::source_frontend::emit_ir(source).expect("emit forwarding IR");
    for name in ["choose", "pair", "step", "more", "last"] {
        assert!(ir.lines().any(|line| line.starts_with("define ")
            && line.contains("{ i8, i64 }")
            && (line.contains(&format!(".{name}#cc\"")) || line.contains(&format!(".{name}#csr\"")))),
            "missing sum worker for {name}");
    }
    // The Rust seed has a different forwarding policy without this depth limit.
    assert!(!ir.contains(".mixed#csr"));
    assert!(!ir.contains(".fallback#cc") && !ir.contains(".fallback#csr"));
    run_leak_checked("csr-forwarding", source);
}
