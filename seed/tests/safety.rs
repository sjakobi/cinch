//! P20: the safety assertion attributes acceptance matrix (attribute
//! annotations specification section 10;
//! design/safety-assertion-attributes.md; decisions D111-D114): every
//! assertion has a positive and a negative case whose error names the
//! rule and the offending site, the contract facts pin interface
//! identity both ways, the `jpl` profile enforces the rule numbers and
//! reports its summary, the manifest records the assertions summary,
//! and the `Result` must-use default holds.

use cinch::check::{
    check_program_multi_full, Diagnostic, JplSummary, SafetyReport, StagingCx,
};
use cinch::core::{Program, TargetProfile};
use cinch::driver::{parse_prelude, parse_source, Mode, StageMode};
mod common;
use common::source_frontend::{check_source_interfaces, check_sources, run_source};
use cinch::interface::Iface;
use cinch::Result;
use std::collections::HashMap;
use std::path::PathBuf;

/// Check `src` under `profile`, returning the elaborated program, the
/// interfaces (the family first), the safety report, and the non-fatal
/// diagnostics.
fn check_with(
    src: &str,
    profile: &TargetProfile,
) -> Result<(Program, Vec<Iface>, SafetyReport, Vec<Diagnostic>)> {
    let prelude = parse_prelude(&[])?;
    let user = parse_source(src, "<test>", &prelude.base, &HashMap::new())?;
    let mut hashes = HashMap::new();
    let mut files = HashMap::new();
    let mut fixities = prelude.fixities.clone();
    for (m, f) in &user.fixities {
        fixities.insert(m.clone(), f.clone());
    }
    for m in &user.modules {
        hashes.insert(m.name.text.clone(), String::new());
        files.insert(m.name.text.clone(), "<test>".to_string());
    }
    let mut scx = StagingCx::default();
    scx.fixities = fixities;
    scx.files = files;
    scx.entry_modules = user.modules.iter().map(|m| m.name.text.clone()).collect();
    let (program, ifaces, report, diags) =
        check_program_multi_full(&prelude.modules, &user.modules, &hashes, &scx, &[], profile)?;
    Ok((program, ifaces, report.safety, diags))
}

/// The safety report of a checked source under the native profile.
fn check_report(src: &str) -> SafetyReport {
    cinch::driver::check_sources_full_report(src, "<test>")
        .unwrap_or_else(|e| panic!("check failed: {e}"))
        .2
        .safety
}

/// The safety report of a checked source under the `jpl` profile.
fn check_jpl_report(src: &str) -> Result<SafetyReport> {
    Ok(check_with(src, &TargetProfile::jpl())?.2)
}

fn expect_ok(name: &str, src: &str, expected: i32) {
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

fn expect_err_jpl(name: &str, src: &str, needles: &[&str]) {
    match check_jpl_report(src) {
        Ok(_) => panic!("{name}: expected an error containing {needles:?}, but the program checked"),
        Err(e) => {
            let msg = e.to_string();
            for n in needles {
                assert!(msg.contains(n), "{name}: error {msg:?} does not contain {n:?}");
            }
        }
    }
}

/// Assert the report carries `definition`'s `attribute` row with a
/// result mentioning `result`.
fn assert_row(report: &SafetyReport, definition: &str, attribute: &str, result: &str) {
    let hit = report.assertions.iter().find(|a| {
        a.definition == definition && a.attribute == attribute
    });
    let Some(row) = hit else {
        panic!(
            "no row for {definition} {attribute}; rows: {:?}",
            report
                .assertions
                .iter()
                .map(|a| (&a.definition, &a.attribute))
                .collect::<Vec<_>>()
        )
    };
    assert!(
        row.result.contains(result),
        "{definition} {attribute}: result {:?} does not mention {result:?}",
        row.result
    );
}

/// A temp project directory holding the given `(file, source)` pairs.
fn write_project(files: &[(&str, &str)]) -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("cinch_safety_{}_{}", std::process::id(), n));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp project dir");
    for (name, src) in files {
        std::fs::write(dir.join(name), src).expect("write module");
    }
    dir
}

// ------------------------------------------- `#[recursion ...]` (rule 1)

#[test]
fn recursion_none_accepts_a_non_recursive_definition() {
    let src = common::cinch_corpus::source("safety", "recursion_none_accepts_a_non_recursive_definition");
    expect_ok("recursion-none-ok", src, 0);
    let report = check_report(src);
    assert_row(&report, "Main.double", "recursion=none", "verified (no recursive calls)");
}

#[test]
fn recursion_none_names_the_recursive_call() {
    expect_err(
        "recursion-none-bad",
        common::cinch_corpus::source("safety", "recursion_none_names_the_recursive_call"),
        &[
            "`#[recursion \"none\"]` on Main.loopy",
            "no-recursion rule (JPL rule 1)",
            "the recursive call at this site",
        ],
    );
}

#[test]
fn recursion_tail_covers_self_and_mutual_groups() {
    let src = common::cinch_corpus::source("safety", "recursion_tail_covers_self_and_mutual_groups");
    expect_ok("recursion-tail-ok", src, 0);
    let report = check_report(src);
    for d in ["Main.sum-to", "Main.ping", "Main.pong"] {
        assert_row(&report, d, "recursion=tail", "verified (D104 tail marks)");
    }
}

#[test]
fn recursion_tail_names_the_non_tail_call() {
    expect_err(
        "recursion-tail-bad",
        common::cinch_corpus::source("safety", "recursion_tail_names_the_non_tail_call"),
        &[
            "`#[recursion \"tail\"]` on Main.notail",
            "tail-recursion rule (JPL rule 1",
            "the call to `Main.notail` at this site is not in tail position",
        ],
    );
}

/// `bounded(x)` proves the depth and the report says which method did
/// it (decision D113): a structural descent proves the bound named by
/// the argument (its size), the literal counter ladder proves a numeric
/// depth conservatively, and a claim over a bound that does not match
/// is refused.
#[test]
fn bounded_claims_name_their_proof_method_or_are_refused() {
    // Structural depth: the descent on the decreasing argument, cited
    // by the argument's name or its size index.
    let structural = common::cinch_corpus::source("safety", "bounded_claims_name_their_proof_method_or_are_refused");
    let report = check_report(structural);
    assert_row(
        &report,
        "Main.len",
        "recursion=bounded(xs)",
        "structural (depth <= xs: the size of the decreasing argument)",
    );
    assert_row(
        &report,
        "Main.count",
        "recursion=bounded(n)",
        "structural (depth <= n: the size of the decreasing argument)",
    );

    // `bounded(3)` accepts a depth of 3 established conservatively (the
    // literal counter ladder), and the report names the method.
    let counter = common::cinch_corpus::source("safety", "bounded_claims_name_their_proof_method_or_are_refused_2");
    let report = check_report(counter);
    assert_row(
        &report,
        "Main.down",
        "recursion=bounded(3)",
        "call-graph (the literal counter ladder: depth <= 3)",
    );

    // The unprovable is refused, with the refusal named.
    expect_err(
        "bounded-unprovable",
        common::cinch_corpus::source("safety", "bounded_claims_name_their_proof_method_or_are_refused_3"),
        &[
            "`#[recursion \"bounded(3)\"]` on Main.lenL",
            "no depth bound is established",
            "refused, never trusted",
        ],
    );
    // A false claim on unbounded recursion refuses.
    expect_err(
        "bounded-unbounded",
        common::cinch_corpus::source("safety", "bounded_claims_name_their_proof_method_or_are_refused_4"),
        &[
            "`#[recursion \"bounded(3)\"]` on Main.up",
            "no depth bound is established",
            "refused, never trusted",
        ],
    );
    // A numeric claim over an established structural bound refuses (a
    // structural bound names the argument's size; it is not a number).
    expect_err(
        "bounded-numeric-over-structural",
        common::cinch_corpus::source("safety", "bounded_claims_name_their_proof_method_or_are_refused_5"),
        &[
            "`#[recursion \"bounded(3)\"]` on Main.count",
            "the established bound is structural (depth <= n: the size of the decreasing argument)",
            "does not bound the depth by 3",
            "refused, never trusted",
        ],
    );
    // A numeric claim above the established depth refuses.
    expect_err(
        "bounded-over-claim",
        common::cinch_corpus::source("safety", "bounded_claims_name_their_proof_method_or_are_refused_6"),
        &[
            "`#[recursion \"bounded(2)\"]` on Main.down",
            "the established bound is call-graph (the literal counter ladder: depth <= 3)",
            "does not bound the depth by 2",
        ],
    );
    // A numeric claim over a descent whose depth only its size bounds
    // refuses: a literal index is not a size the descent shrinks (the
    // matrix surfaced this false positive in the size-index detection).
    expect_err(
        "bounded-index-is-not-a-size",
        common::cinch_corpus::source("safety", "bounded_claims_name_their_proof_method_or_are_refused_7"),
        &[
            "`#[recursion \"bounded(3)\"]` on Main.depth3",
            "the established bound is structural (depth <= w: the size of the decreasing argument)",
            "does not bound the depth by 3",
        ],
    );
    // A mutual cycle establishes no depth bound.
    expect_err(
        "bounded-mutual",
        common::cinch_corpus::source("safety", "bounded_claims_name_their_proof_method_or_are_refused_8"),
        &["`#[recursion \"bounded(3)\"]` on Main.ping", "is mutual", "mutual cycle"],
    );
    // Soundness: an oscillating two-parameter recursion where Call 1 shrinks `xs`
    // while growing `ys` and Call 2 shrinks `ys` while growing `xs` does NOT
    // terminate and must NOT satisfy `bounded(xs)` or JPL static recursion bounds.
    expect_err(
        "bounded-oscillating-unsound",
        common::cinch_corpus::source("safety", "bounded_claims_name_their_proof_method_or_are_refused_9"),
        &[
            "`#[recursion \"bounded(xs)\"]` on Main.ping",
            "no depth bound is established",
            "refused, never trusted",
        ],
    );
    // Soundness: signed `Int` subtraction (`n - 1`) is not well-founded (loops
    // forever on negative inputs) and must be refused for `bounded(n)`.
    expect_err(
        "bounded-signed-int-unsound",
        common::cinch_corpus::source("safety", "bounded_claims_name_their_proof_method_or_are_refused_10"),
        &[
            "`#[recursion \"bounded(n)\"]` on Main.down-int",
            "no depth bound is established",
            "refused, never trusted",
        ],
    );
}

// -------------------------------------------- `#[stack ...]` (rule 1)

#[test]
fn stack_constant_implies_tail_or_non_recursion() {
    let src = common::cinch_corpus::source("safety", "stack_constant_implies_tail_or_non_recursion");
    expect_ok("stack-constant-ok", src, 0);
    let report = check_report(src);
    assert_row(&report, "Main.sum-to", "stack=constant", "verified");
    assert_row(&report, "Main.double", "stack=constant", "verified");
}

#[test]
fn stack_constant_names_the_non_tail_call() {
    expect_err(
        "stack-constant-bad",
        common::cinch_corpus::source("safety", "stack_constant_names_the_non_tail_call"),
        &[
            "`#[stack \"constant\"]` on Main.notail",
            "asserts constant stack (JPL rule 1: tail or non-recursive)",
            "is not in tail position",
        ],
    );
}

#[test]
fn stack_bounded_establishes_or_refuses_the_bound() {
    let src = common::cinch_corpus::source("safety", "stack_bounded_establishes_or_refuses_the_bound");
    let report = check_report(src);
    assert_row(
        &report,
        "Main.len",
        "stack=bounded(xs)",
        "structural (depth <= xs: the size of the decreasing argument)",
    );
    expect_err(
        "stack-bounded-bad",
        common::cinch_corpus::source("safety", "stack_bounded_establishes_or_refuses_the_bound_2"),
        &[
            "`#[stack \"bounded(3)\"]` on Main.up",
            "no stack bound is established",
            "refused, never trusted",
        ],
    );
}

// ------------------------------- `#[no-alloc]` and `#[alloc "once"]` (rule 3)

#[test]
fn no_alloc_accepts_an_allocation_free_body() {
    let src = common::cinch_corpus::source("safety", "no_alloc_accepts_an_allocation_free_body");
    expect_ok("no-alloc-ok", src, 0);
    let report = check_report(src);
    assert_row(&report, "Main.arith", "no-alloc", "verified (0 allocation site(s)");
}

/// Every allocation kind the analysis classifies (attribute annotations
/// specification section 10: cons, closures, thunks, `Mut`, strings,
/// `Bytes`, foreign aggregates) names its construction site.
#[test]
fn no_alloc_names_the_constructor() {
    let cases: &[(&str, &str, &str)] = &[
        (
            "no-alloc-cons",
            common::cinch_corpus::source("safety", "no_alloc_names_the_constructor"),
            "the constructor `Cons` is constructed here",
        ),
        (
            "no-alloc-local-fn",
            common::cinch_corpus::source("safety", "no_alloc_names_the_constructor_2"),
            "a closure (a local function) is constructed here",
        ),
        (
            "no-alloc-lambda",
            common::cinch_corpus::source("safety", "no_alloc_names_the_constructor_3"),
            "a closure (a lambda) is constructed here",
        ),
        (
            "no-alloc-thunk",
            common::cinch_corpus::source("safety", "no_alloc_names_the_constructor_4"),
            "a `delay` thunk (a memo binding) is constructed here",
        ),
        (
            "no-alloc-mut",
            common::cinch_corpus::source("safety", "no_alloc_names_the_constructor_5"),
            "a `Mut` cell (the `mutBorrow` introduction) is constructed here",
        ),
        (
            "no-alloc-bytes",
            common::cinch_corpus::source("safety", "no_alloc_names_the_constructor_6"),
            "a list construction (a `Bytes` buffer or cons cells) is constructed here",
        ),
        (
            "no-alloc-foreign-aggregate",
            common::cinch_corpus::source("safety", "no_alloc_names_the_constructor_7"),
            "a foreign aggregate (the call to `take`) is constructed here",
        ),
    ];
    for (name, src, site) in cases {
        expect_err(
            name,
            src,
            &["`#[no-alloc]` on Main.", "no-allocation rule (JPL rule 3)", site],
        );
    }
    // A string literal is NOT an allocation: its data lives in the
    // data section as one shared read-only constant every evaluation
    // references directly (no construction), so a `#[no-alloc]`
    // function may use literals in an ordinary term and in the
    // compile-time body of a `stage` definition the generator compiles
    // alike (the treatment is pinned in
    // seed/tests/string_literals.rs).
    let report = check_report(
        common::cinch_corpus::source("safety", "no_alloc_names_the_constructor_8"),
    );
    assert_row(
        &report,
        "Main.greet",
        "no-alloc",
        "verified (0 allocation site(s)",
    );
    assert_row(
        &report,
        "Main.echo",
        "no-alloc",
        "verified (0 allocation site(s)",
    );
}

#[test]
fn alloc_once_allows_one_site_and_names_the_violation() {
    // Scoped `#[allow(alloc)]` on a cold error branch inside `#[no-alloc]` verifies cleanly.
    let src = common::cinch_corpus::source("safety", "alloc_once_allows_one_site_and_names_the_violation");
    let report = check_report(src);
    assert_row(&report, "main.checked-wrap", "no-alloc", "verified");
    // Unexempted allocation inside `#[no-alloc]` is rejected.
    expect_err(
        "no-alloc-unexempted-branch",
        common::cinch_corpus::source("safety", "alloc_once_allows_one_site_and_names_the_violation_2"),
        &["no-alloc"],
    );
    // Legacy `#[alloc("once")]` is retired and rejected cleanly.
    expect_err(
        "legacy-alloc-once-retired",
        common::cinch_corpus::source("safety", "alloc_once_allows_one_site_and_names_the_violation_3"),
        &["alloc"],
    );
}

// ------------------------ `#[max-complexity n]`, `#[max-lines n]`, `#[assert-min n]`

#[test]
fn max_complexity_holds_the_boundary() {
    // Complexity is branches + 1: one `if` is exactly 2.
    let src = common::cinch_corpus::source("safety", "max_complexity_holds_the_boundary");
    let report = check_report(src);
    assert_row(&report, "Main.one", "complexity<=2", "verified (cyclomatic complexity 2 <= 2)");
    expect_err(
        "max-complexity-bad",
        common::cinch_corpus::source("safety", "max_complexity_holds_the_boundary_2"),
        &[
            "`#[max-complexity 2]` on Main.two",
            "bounded-complexity rule (JPL rule 4)",
            "the body's cyclomatic complexity (branches + 1) is 3, above 2",
        ],
    );
}

#[test]
fn max_lines_holds_the_boundary() {
    // The body's syntax spans two source lines: exactly the cap.
    let src = common::cinch_corpus::source("safety", "max_lines_holds_the_boundary");
    let report = check_report(src);
    assert_row(&report, "Main.three", "lines<=2", "verified (2 source line(s) <= 2)");
    expect_err(
        "max-lines-bad",
        common::cinch_corpus::source("safety", "max_lines_holds_the_boundary_2"),
        &[
            "`#[max-lines 1]` on Main.three",
            "small-functions rule (JPL rule 4)",
            "the body spans 2 source lines, above 1",
        ],
    );
}

#[test]
fn assert_min_counts_runtime_decides_not_proof_obligations() {
    let src = common::cinch_corpus::source("safety", "assert_min_counts_runtime_decides_not_proof_obligations");
    let report = check_report(src);
    assert_row(&report, "Main.one", "assert-min=1", "verified (1 runtime `decide` check(s) >= 1)");
    expect_err(
        "assert-min-bad",
        common::cinch_corpus::source("safety", "assert_min_counts_runtime_decides_not_proof_obligations_2"),
        &[
            "`#[assert-min 2]` on Main.one",
            "runtime-assertion rule (JPL rule 5)",
            "the body has 1 runtime `decide` check(s) (proof obligations do not count), below 2",
        ],
    );
    // A folded proof obligation is a compile-time discharge, not a
    // runtime check.
    expect_err(
        "assert-min-proof-obligation",
        common::cinch_corpus::source("safety", "assert_min_counts_runtime_decides_not_proof_obligations_3"),
        &["`#[assert-min 1]` on Main.proofonly", "proof obligations do not count", "below 1"],
    );
}

// ------------------------------------------------ `#[checked-params]` (rule 7)

#[test]
fn checked_params_accepts_validation_before_use() {
    let src = common::cinch_corpus::source("safety", "checked_params_accepts_validation_before_use");
    expect_ok("checked-params-ok", src, 0);
    let report = check_report(src);
    for d in ["Main.validated", "Main.decider"] {
        assert_row(&report, d, "checked-params", "verified (every parameter validated before first use)");
    }
}

#[test]
fn checked_params_names_the_unchecked_use() {
    expect_err(
        "checked-params-bad",
        common::cinch_corpus::source("safety", "checked_params_names_the_unchecked_use"),
        &[
            "`#[checked-params]` on Main.raw",
            "boundary-validation rule (JPL rule 7)",
            "the parameter `x` is used here before any validating check",
        ],
    );
}

// ---------------------------------------------------- `#[no-macros]` (rule 8)

#[test]
fn no_macros_accepts_handwritten_code_and_refuses_expansion() {
    let src = common::cinch_corpus::source("safety", "no_macros_accepts_handwritten_code_and_refuses_expansion");
    expect_ok("no-macros-ok", src, 0);
    let report = check_report(src);
    assert_row(&report, "Main.plain", "no-macros", "verified (no macro expansion inside the definition)");
    // A definition the macro expansion produced carries the expansion
    // provenance its assertion refuses.
    expect_err(
        "no-macros-bad",
        common::cinch_corpus::source("safety", "no_macros_accepts_handwritten_code_and_refuses_expansion_2"),
        &[
            "`#[no-macros]` on Main.gen",
            "preprocessor rule (JPL rule 8)",
            "a macro expansion occurred at this site",
        ],
    );
}

// --------------------------------------------------- `#[no-raw-ptr]` (rule 9)

#[test]
fn no_raw_ptr_accepts_pointer_free_code_and_refuses_pointers() {
    let src = common::cinch_corpus::source("safety", "no_raw_ptr_accepts_pointer_free_code_and_refuses_pointers");
    expect_ok("no-raw-ptr-ok", src, 0);
    let report = check_report(src);
    assert_row(&report, "Main.arith", "no-raw-ptr", "verified (no raw pointer or opaque type in the signature");
    expect_err(
        "no-raw-ptr-signature",
        common::cinch_corpus::source("safety", "no_raw_ptr_accepts_pointer_free_code_and_refuses_pointers_2"),
        &[
            "`#[no-raw-ptr]` on Main.ptrFn",
            "pointer rule (JPL rule 9)",
            "RawPtr appears in the signature",
        ],
    );
    expect_err(
        "no-raw-ptr-opaque",
        common::cinch_corpus::source("safety", "no_raw_ptr_accepts_pointer_free_code_and_refuses_pointers_3"),
        &[
            "`#[no-raw-ptr]` on Main.hold",
            "pointer rule (JPL rule 9)",
            "the opaque type `Main.H` appears in the signature",
        ],
    );
}

// ---------------------------------------------------- `#[deny-warnings]` (rule 10)

#[test]
fn deny_warnings_scopes_warn_hash_error_to_the_definition() {
    let src = common::cinch_corpus::source("safety", "deny_warnings_scopes_warn_hash_error_to_the_definition");
    let report = check_report(src);
    assert_row(&report, "Main.clean", "deny-warnings", "verified (warnings in scope are compile errors)");
    // The partial weight report (attribute annotations specification
    // section 2.1) is a warning; under the assertion it is an error
    // naming the assertion.
    expect_err(
        "deny-warnings-bad",
        common::cinch_corpus::source("safety", "deny_warnings_scopes_warn_hash_error_to_the_definition_2"),
        &["partly annotated with weights", "denied by `#[deny-warnings]`"],
    );
    // Without the assertion the same body only warns: it checks.
    let warned = common::cinch_corpus::source("safety", "deny_warnings_scopes_warn_hash_error_to_the_definition_3");
    let (_p, _i, _s, diags) =
        check_with(warned, &TargetProfile::native()).expect("warning-only body checks");
    assert!(
        diags.iter().any(|d| d.message.contains("partly annotated")),
        "the partial weight warning must be reported: {:?}",
        diags
    );
}

// --------------------------------------------- contract facts (decision D112)

#[test]
fn contract_facts_hash_assertions_and_must_use_both_ways() {
    let plain = common::cinch_corpus::source("safety", "contract_facts_hash_assertions_and_must_use_both_ways");
    let asserted = plain.replace(
        common::cinch_corpus::source("safety", "contract_facts_hash_assertions_and_must_use_both_ways_2"),
        "  #[recursion(\"tail\")]\n  loop: Int -> Int -> Int",
    );
    let iface_of = |src: &str| -> Iface {
        let ifaces = check_source_interfaces(src, "<test>").expect("check");
        ifaces
            .into_iter()
            .find(|i| i.module == "Main")
            .expect("Main interface")
    };
    let base = iface_of(plain);
    let with = iface_of(&asserted);

    // The satisfied assertion is a contract fact recorded in the
    // interface exactly like `repr` facts.
    assert!(
        base.assertions.is_empty(),
        "no assertion, no fact: {:?}",
        base.assertions
    );
    let fact = with
        .assertions
        .iter()
        .find(|a| a.name == "loop")
        .expect("assertion row for `loop`");
    assert_eq!(fact.facts, vec!["recursion=tail".to_string()]);
    let text = with.to_json();
    assert!(text.contains("\"assertions\""), "{text}");
    assert!(text.contains("recursion=tail"), "{text}");

    // The `must_use` rows of the return-value discipline (projected via `meta/must_use`).
    for iface in [&base, &with] {
        let must_use = iface.must_use_names();
        assert!(
            must_use.iter().any(|n| n == "mightFail"),
            "must_use must record the Result-returning value: {:?}",
            must_use
        );
        assert!(iface.to_json().contains("\"meta/must_use\""), "{}", iface.to_json());
    }

    // Interface identity is pinned both ways: the assertion's
    // appearance changes `iface_hash`, and its disappearance returns to
    // the identity it left (the `repr` precedent).
    assert_ne!(
        base.iface_hash(),
        with.iface_hash(),
        "an assertion appearing must change the interface identity"
    );
    let base_again = iface_of(plain);
    let with_again = iface_of(&asserted);
    assert_eq!(
        base.iface_hash(),
        base_again.iface_hash(),
        "the same interface must hash identically"
    );
    assert_eq!(
        with.iface_hash(),
        with_again.iface_hash(),
        "the same interface must hash identically"
    );
}

// ------------------------------------------------------- the `jpl` profile

/// The compliance case for one exported definition under the `jpl`
/// profile: bounded recursion or none, complexity and lines at the rule
/// numbers, and two runtime `decide` checks.
fn jpl_checked_src() -> &'static str {
    common::cinch_corpus::source("safety", "jpl_checked")
}

#[test]
fn jpl_profile_reports_the_whole_program_summary() {
    let src = common::cinch_corpus::fill(&common::cinch_corpus::source("safety", "jpl_profile_reports_the_whole_program_summary"), &[("JPL_CHECKED", &(jpl_checked_src()).to_string())]);
    let report = check_jpl_report(&src).expect("the rule numbers must pass");
    let JplSummary {
        modules,
        definitions,
        assertions,
    } = report.jpl.clone().expect("the profile reports its summary");
    assert_eq!(modules, vec!["Main".to_string()]);
    assert_eq!(definitions, 4);
    assert!(assertions >= definitions, "each definition reports its rules: {assertions}");
    // Every definition reports the mandated set, and the explicit
    // claims report their proof method.
    assert_row(&report, "Main.classify", "jpl recursion", "verified (no recursive calls)");
    assert_row(&report, "Main.classify", "jpl complexity<=10", "verified (cyclomatic complexity 3)");
    assert_row(&report, "Main.classify", "jpl assert-min=2", "verified (2 runtime `decide` checks)");
    assert_row(&report, "Main.classify", "jpl alloc=none", "verified (0 allocation site(s))");
    assert_row(&report, "Main.classify", "jpl no-macros", "verified (no macro expansion");
    assert_row(&report, "Main.classify", "jpl no-raw-ptr", "verified (no raw pointer");
    assert_row(&report, "Main.classify", "jpl deny-warnings", "verified (warnings in scope");
    assert_row(
        &report,
        "Main.walk",
        "recursion=bounded(xs)",
        "structural (depth <= xs: the size of the decreasing argument)",
    );
    assert_row(
        &report,
        "Main.down",
        "recursion=bounded(3)",
        "call-graph (the literal counter ladder: depth <= 3)",
    );
}

#[test]
fn jpl_profile_rejects_each_rule_and_never_looser() {
    // The rule cases include a legal 61-nested-`let` program whose
    // elaboration depth needs more stack than a default test thread
    // provides in the debug build (the shipped driver elaborates on the
    // main thread); run the cases on a wide-stack thread.
    std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(jpl_rule_cases)
        .expect("spawn the jpl rule cases")
        .join()
        .expect("the jpl rule cases");
}

/// The `jpl` profile's per-rule rejection cases (wide stack; see the
/// test above).
fn jpl_rule_cases() {
    // Rule 4: complexity 10.
    expect_err_jpl(
        "jpl-complexity",
        common::cinch_corpus::source("safety", "jpl_rule_cases"),
        &[
            "the `jpl` profile mandates complexity 10",
            "the body's cyclomatic complexity (branches + 1) is 12, above 10",
        ],
    );
    // Rule 4: 60 source lines.
    expect_err_jpl(
        "jpl-lines",
        common::cinch_corpus::source("safety", "jpl_rule_cases_2"),
        &[
            "the `jpl` profile mandates at most 60 source lines",
            "the body spans 62 source lines, above 60",
        ],
    );
    // Rule 5: two runtime checks on exported functions.
    expect_err_jpl(
        "jpl-assert-min",
        common::cinch_corpus::source("safety", "jpl_rule_cases_3"),
        &[
            "the `jpl` profile mandates 2 runtime checks on exported functions",
            "below 2",
        ],
    );
    // Rule 1: a static recursion bound for every definition.
    expect_err_jpl(
        "jpl-recursion",
        common::cinch_corpus::source("safety", "jpl_rule_cases_4"),
        &[
            "the `jpl` profile requires a static recursion bound for every definition",
            "Main.climb establishes none",
        ],
    );
    // Rule 3: no allocation outside initialization.
    expect_err_jpl(
        "jpl-no-alloc",
        common::cinch_corpus::source("safety", "jpl_rule_cases_5"),
        &[
            "the `jpl` profile admits no allocation outside initialization",
            "the constructor `Cons` is constructed here",
            "no allocation site may run per call",
        ],
    );
    // Rule 8: no macro expansion inside a definition.
    expect_err_jpl(
        "jpl-no-macros",
        common::cinch_corpus::source("safety", "jpl_rule_cases_6"),
        &[
            "the `jpl` profile forbids macro expansion inside a definition",
            "a macro expansion occurred at this site",
        ],
    );
    // Rule 9: no raw pointers.
    expect_err_jpl(
        "jpl-no-raw-ptr",
        common::cinch_corpus::source("safety", "jpl_rule_cases_7"),
        &[
            "the `jpl` profile forbids raw pointers and opaque types",
            "RawPtr appears in the signature",
        ],
    );
    // Rule 10: warnings are errors under the profile.
    expect_err_jpl(
        "jpl-deny-warnings",
        common::cinch_corpus::source("safety", "jpl_rule_cases_8"),
        &["partly annotated with weights", "denied by `#[deny-warnings]`"],
    );
    // A definition's own attributes may be stricter, never looser.
    expect_err_jpl(
        "jpl-never-looser",
        common::cinch_corpus::source("safety", "jpl_rule_cases_9"),
        &[
            "`#[max-complexity 20]` is looser than the `jpl` profile's rule (complexity 10)",
            "never looser",
        ],
    );
}

// ---------------------------------------- the artifact manifest's safety section

#[test]
fn manifest_records_the_safety_summary_without_paths() {
    let dir = write_project(&[(
        "Main.cinch",
        common::cinch_corpus::source("safety", "manifest_records_the_safety_summary_without_paths"),
    )]);
    common::drive_with_profile(
        Mode::Check,
        StageMode::Refresh,
        &dir,
        "Main.cinch",
        None,
        &TargetProfile::jpl(),
    )
    .expect("jpl check run");
    let manifest =
        std::fs::read_to_string(dir.join("build/Main.manifest.json")).expect("manifest");

    // Per definition: the assertion, its verification result, and for
    // `bounded(x)` which proof method established the bound.
    let section_start = manifest.find("\"safety\":{").expect("safety section");
    let section_end = manifest[section_start..]
        .find("\"specialization\":")
        .map(|i| section_start + i)
        .expect("the section after safety");
    let section = &manifest[section_start..section_end];
    assert!(section.contains("\"assertions\":["), "{section}");
    assert!(
        section.contains(
            "{\"attribute\":\"recursion=bounded(xs)\",\"definition\":\"Main.walk\",\"result\":\"structural (depth <= xs: the size of the decreasing argument)\"}"
        ),
        "{section}"
    );
    assert!(section.contains("{\"attribute\":\"jpl assert-min=2\",\"definition\":\"Main.walk\""), "{section}");
    // The `jpl` summary (decision D114).
    assert!(section.contains("\"jpl\":{\"assertions\":"), "{section}");
    assert!(section.contains("\"modules\":[\"Main\"]}}"), "{section}");
    // The summary names definitions and rules, never paths.
    assert!(!section.contains('/'), "no paths in the safety summary: {section}");
    assert!(!section.contains(&dir.display().to_string()), "{section}");
    let _ = std::fs::remove_dir_all(&dir);
}

// ------------------------------------------ the Result must-use default (rule 7)

#[test]
fn result_must_use_rejects_the_bare_discard() {
    expect_err(
        "must-use-discard",
        common::cinch_corpus::source("safety", "result_must_use_rejects_the_bare_discard"),
        &[
            "discarding a `Result`-typed expression without `ignore`",
            "return-value discipline of JPL rule 7",
        ],
    );
    // The purposeful discard passes and runs.
    expect_ok(
        "must-use-ignore",
        common::cinch_corpus::source("safety", "result_must_use_rejects_the_bare_discard_2"),
        0,
    );
}
