//! Attribute annotations (P17): attachment points and argument grammar,
//! branch weights with the `cold`/`likely`/`unlikely` wrappers and the
//! all-or-nothing reports, inline hints, and representations with their
//! computed layout facts (attribute annotations specification sections
//! 1-5, 7).

mod common;

use cinch::check::{check_program_multi_diag, Diagnostic, StagingCx};
use cinch::core::Program;
use cinch::driver::{parse_prelude, parse_source};
use common::source_frontend::{check_source_interfaces, check_sources, emit_ir, run_source};
use cinch::interface::Iface;
use cinch::Result;
use std::collections::HashMap;

/// Check `src` against the prelude family, returning the elaborated
/// program, the interfaces (the family first), and the non-fatal
/// diagnostics.
fn check_with_diags(src: &str) -> Result<(Program, Vec<Iface>, Vec<Diagnostic>)> {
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
    let (program, ifaces, _report, diags) =
        check_program_multi_diag(&prelude.modules, &user.modules, &hashes, &scx)?;
    Ok((program, ifaces, diags))
}

fn expect_ok(name: &str, src: &str, expected: i32) {
    match run_source(src) {
        Ok(code) => assert_eq!(code, expected, "{name}: expected exit {expected}, got {code}"),
        Err(e) => panic!("{name}: compilation failed: {e}"),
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

/// The emitted LLVM IR of a program (every IR test carries a `main`,
/// which code generation requires).
fn ir_of(name: &str, src: &str) -> String {
    emit_ir(src).unwrap_or_else(|error| panic!("{name}: emit failed: {error}"))
}

/// The checked interface of a single-module source (main-less is fine).
fn iface_of(name: &str, src: &str) -> Iface {
    if common::external_frontend::configured().expect("selected frontend").is_some() {
        return check_source_interfaces(src, "Main.cinch")
            .unwrap_or_else(|error| panic!("{name}: check failed: {error}"))
            .into_iter()
            .find(|interface| interface.module == "Main")
            .unwrap_or_else(|| panic!("{name}: selected compiler did not write Main's interface"));
    }
    let (_p, ifaces, diags) = check_with_diags(src)
        .unwrap_or_else(|e| panic!("{name}: check failed: {e}"));
    assert!(diags.is_empty(), "{name}: unexpected diagnostics: {diags:?}");
    ifaces.last().expect("one user interface").clone()
}

// ------------------------------------------- the worked example (section 7)

/// The chapter's section 7 worked example, verbatim.
fn worked_example_src() -> &'static str {
    common::cinch_corpus::source("attributes", "worked_example")
}

#[test]
fn worked_example_checks_cleanly() {
    let (_program, ifaces, diags) =
        check_with_diags(worked_example_src()).expect("the worked example must check");
    // The example's `if` annotations are complete: the condition
    // position carries the true branch's weight and completes the pair
    // with the reference base 1 (attribute annotations specification
    // section 2.1), so nothing is dropped and nothing is reported.
    assert!(
        diags.is_empty(),
        "the worked example's annotations are complete; got {diags:?}"
    );
    // The example is main-less: it checks cleanly.
    // The `repr(C)` record's layout facts are in the contract.
    let fast = ifaces.last().expect("Fast interface");
    let header = fast
        .layouts
        .iter()
        .find(|l| l.name == "Header")
        .expect("Header layout");
    assert_eq!(header.repr, "C");
    assert_eq!(header.size, 16);
    assert_eq!(header.align, 8);
    assert_eq!(header.fields.len(), 2);
    assert_eq!((header.fields[0].offset, header.fields[0].size), (0, 8));
    assert_eq!((header.fields[1].offset, header.fields[1].size), (8, 4));
}

#[test]
fn worked_example_compiles_and_runs() {
    // The same program with an entry point exercising every definition.
    let src = worked_example_src().replace(
        "",
        common::cinch_corpus::source("attributes", "worked_example_compiles_and_runs"),
    );
    expect_ok("worked-example", &src, 0);
    // Every hint and weight of the example reaches the emitted LLVM.
    let ir = ir_of("worked-example-ir", &src);
    assert!(ir.contains("inlinehint"), "the `#[inline]` hint must reach LLVM");
    assert!(ir.contains("!{!\"branch_weights\", i32 2000, i32 1}"), "{ir}");
    assert!(ir.contains("!{!\"branch_weights\", i32 100, i32 1}"), "{ir}");
    assert!(ir.contains("!{!\"branch_weights\", i32 0, i32 2000}"), "{ir}");
}

// ------------------------------------------------------- weights (sections 2-3)

#[test]
fn weights_on_case_alternatives() {
    let ir = ir_of(
        "case-weights",
        common::cinch_corpus::source("attributes", "weights_on_case_alternatives"),
    );
    // One weight per successor; the LLVM switch default (case #0) is the
    // covered match's run-out path at weight 0.
    assert!(
        ir.contains("!{!\"branch_weights\", i32 0, i32 2000, i32 100, i32 1}"),
        "expected the switch weights in:\n{ir}"
    );
}

#[test]
fn weights_on_function_clauses() {
    let ir = ir_of(
        "clause-weights",
        common::cinch_corpus::source("attributes", "weights_on_function_clauses"),
    );
    assert!(
        ir.contains("!{!\"branch_weights\", i32 0, i32 2000, i32 100, i32 1}"),
        "expected the clause weights in:\n{ir}"
    );
}

#[test]
fn weights_on_guards() {
    let ir = ir_of(
        "guard-weights",
        common::cinch_corpus::source("attributes", "weights_on_guards"),
    );
    // The guard's own decision point: its pass outcome at 2000, the
    // fallthrough completed with the reference base 1 (section 2.1).
    assert!(
        ir.contains("!{!\"branch_weights\", i32 2000, i32 1}"),
        "expected the guard pair in:\n{ir}"
    );
    // The `Bool` match carries the alternatives' weights too.
    assert!(
        ir.matches("branch_weights").count() >= 2,
        "expected the guard and the decision weights in:\n{ir}"
    );
}

#[test]
fn weights_on_if_branches_both_spellings() {
    // The condition position annotates the true branch and completes the
    // pair; the branch positions annotate their branch directly.
    let pair = ir_of(
        "if-pair",
        common::cinch_corpus::source("attributes", "weights_on_if_branches_both_spellings"),
    );
    assert!(pair.contains("!{!\"branch_weights\", i32 2000, i32 1}"));
    let explicit = ir_of(
        "if-explicit",
        common::cinch_corpus::source("attributes", "weights_on_if_branches_both_spellings_2"),
    );
    assert!(explicit.contains("!{!\"branch_weights\", i32 2000, i32 1}"));
}

#[test]
fn wrapper_expansions_match_manual_weights() {
    // `#[likely]`, `#[unlikely]` and `#[cold]` are exactly the manual
    // weights 2000, 1 and 0 (attribute annotations specification
    // section 3): the observable weight behavior is identical.
    let wrappers = common::cinch_corpus::source("attributes", "wrapper_expansions_match_manual_weights");
    let manual = common::cinch_corpus::source("attributes", "wrapper_expansions_match_manual_weights_2");
    let w = ir_of("wrappers", wrappers);
    let m = ir_of("manual", manual);
    let first_diff = w
        .lines()
        .zip(m.lines())
        .enumerate()
        .find(|(_, (a, b))| a != b);
    match first_diff {
        None => assert_eq!(
            w.lines().count(),
            m.lines().count(),
            "the wrappers must expand to exactly the manual weights (length)"
        ),
        Some((i, (a, b))) => panic!(
            "the wrappers must expand to exactly the manual weights; first difference at line {}:\n  wrappers: {a}\n  manual:   {b}",
            i + 1
        ),
    }
}

#[test]
fn marginalization_sums_clause_weights() {
    // The reference example of section 2.2: the outer alternatives take
    // the marginal sums (2100, 100) and each inner decision keeps its
    // clause weights.
    let ir = ir_of(
        "marginal",
        common::cinch_corpus::source("attributes", "marginalization_sums_clause_weights"),
    );
    assert!(ir.contains("!{!\"branch_weights\", i32 0, i32 2100, i32 100}"), "{ir}");
    assert!(ir.contains("!{!\"branch_weights\", i32 100, i32 2000}"), "{ir}");
    assert!(ir.contains("!{!\"branch_weights\", i32 50, i32 50}"), "{ir}");
}

#[test]
fn partial_annotation_drops_all_weights_and_reports() {
    let (program, _ifaces, diags) = check_with_diags(
        common::cinch_corpus::source("attributes", "partial_annotation_drops_all_weights_and_reports"),
    )
    .expect("partial annotation is not an error");
    let reported: Vec<&Diagnostic> = diags
        .iter()
        .filter(|d| d.code == "incomplete-branch-weights")
        .collect();
    assert_eq!(reported.len(), 1, "expected one report, got {diags:?}");
    assert!(!reported[0].informational, "the drop report is a warning");
    // Inspect this decision point, not unrelated weighted prelude functions.
    let ir = cinch::codegen::emit(&program).expect("emit");
    let body = ir.split("\ndefine ")
        .find(|definition| definition.lines().next().is_some_and(|header| header.contains("@\"Main.partial\"(")))
        .expect("Main.partial is emitted");
    assert!(
        !body.contains("!prof"),
        "partial annotation must drop ALL weights of the decision point:\n{body}"
    );
}

#[test]
fn partial_if_annotation_drops_and_reports() {
    let (_program, _ifaces, diags) = check_with_diags(
        common::cinch_corpus::source("attributes", "partial_if_annotation_drops_and_reports"),
    )
    .expect("partial annotation is not an error");
    assert!(
        diags.iter().any(|d| d.code == "incomplete-branch-weights"),
        "expected `incomplete-branch-weights`, got {diags:?}"
    );
}

#[test]
fn incoherent_weights_fire_informationally_on_wildcard_inflation() {
    // The wildcard clause is reachable through both constructors, so its
    // weight is counted at more than one path (section 2.3).
    let (program, _ifaces, diags) = check_with_diags(
        common::cinch_corpus::source("attributes", "incoherent_weights_fire_informationally_on_wildcard_inflation"),
    )
    .expect("inflation is not an error");
    let reported: Vec<&Diagnostic> = diags
        .iter()
        .filter(|d| d.code == "incoherent-weights")
        .collect();
    assert_eq!(reported.len(), 1, "expected one report, got {diags:?}");
    assert!(reported[0].informational, "the inflation report is informational");
    // The weights remain usable per decision point.
    let ir = cinch::codegen::emit(&program).expect("emit");
    assert!(ir.contains("branch_weights"), "the weights must survive:\n{ir}");
}

#[test]
fn two_same_name_attributes_are_rejected() {
    expect_err(
        "dup-inline",
        common::cinch_corpus::source("attributes", "two_same_name_attributes_are_rejected"),
        "two `inline` attributes",
    );
    expect_err(
        "dup-weight",
        common::cinch_corpus::source("attributes", "two_same_name_attributes_are_rejected_2"),
        "two `weight` attributes",
    );
    expect_err(
        "dup-meta",
        common::cinch_corpus::source("attributes", "two_same_name_attributes_are_rejected_3"),
        "two `meta` attributes",
    );
}

#[test]
fn weight_argument_grammar() {
    expect_err(
        "weight-range",
        common::cinch_corpus::source("attributes", "weight_argument_grammar"),
        "32 bits",
    );
    expect_err(
        "weight-not-a-literal",
        common::cinch_corpus::source("attributes", "weight_argument_grammar_2"),
        "non-negative integer literal",
    );
    expect_err(
        "weight-placement",
        common::cinch_corpus::source("attributes", "weight_argument_grammar_3"),
        "between the name and its patterns",
    );
}

// ------------------------------------------------------------- inline (section 5)

/// Resolve attributes on the named definition rather than accepting a hint
/// contributed by an unrelated intrinsic wrapper in the same module.
fn definition_attributes<'a>(ir: &'a str, name: &str) -> &'a str {
    let typed_name = if name == "Main.main" {
        "cinch.typed.main".to_string()
    } else {
        format!("cinch.typed.m.{name}")
    };
    let markers = [format!("@\"{name}\"("), format!("@\"{typed_name}\"(")];
    let header = ir.lines().find(|line| {
        line.starts_with("define ") && markers.iter().any(|marker| line.contains(marker))
    }).unwrap_or_else(|| panic!("missing LLVM definition for {name}"));
    header_attributes(ir, header)
}

fn header_attributes<'a>(ir: &'a str, header: &'a str) -> &'a str {
    let suffix = header.rsplit_once(')').expect("LLVM parameter list").1;
    if let Some(group) = suffix.split_whitespace().find(|word| word.starts_with('#')) {
        let prefix = format!("attributes {group} = ");
        return ir.lines().find_map(|line| line.strip_prefix(&prefix))
            .unwrap_or_else(|| panic!("missing LLVM attribute group {group}"));
    }
    suffix.trim_end_matches('{').trim()
}

fn escaped_llvm_symbol(name: &str) -> String {
    let spelling: String = name.bytes().map(|b| format!("\\{b:02X}")).collect();
    format!("@\"{spelling}\"(")
}

/// An opaque foreign implementation may call back through the current unit.
#[test]
fn opaque_callbacks_prevent_norecurse_on_direct_and_transitive_callers() {
    let ir = ir_of("opaque-reentry", common::cinch_corpus::source("attributes", "opaque_callbacks_prevent_norecurse_on_direct_and_transitive_callers"));
    // The bootstrap frontend calls the foreign declaration directly. In that
    // form the reentry contract belongs to the external symbol itself.
    if ir.contains("@\"Main.callback\"(") {
        assert!(!definition_attributes(&ir, "Main.callback").contains("norecurse"));
    } else {
        let symbol = escaped_llvm_symbol("opaque_reentry");
        let decl = ir.lines().find(|l| l.starts_with("declare ") && l.contains(&symbol))
            .expect("opaque foreign declaration");
        assert!(!header_attributes(&ir, decl).contains("norecurse"));
        assert!(ir.lines().any(|line| line.contains("call i64 ") && line.contains(&symbol)));
    }
    for name in ["Main.forward", "Main.main"] {
        assert!(!definition_attributes(&ir, name).contains("norecurse"), "{name}: opaque reentry was excluded\n{ir}");
    }
}

/// User hints remain attached to each requested function even when primitive
/// wrappers independently use the same LLVM attribute vocabulary.
#[test]
fn inline_hints_reach_llvm() {
    let ir = ir_of(
        "inline-hints",
        common::cinch_corpus::source("attributes", "inline_hints_reach_llvm"),
    );
    assert!(definition_attributes(&ir, "Main.a").contains("inlinehint"), "{ir}");
    assert!(definition_attributes(&ir, "Main.b").contains("alwaysinline"), "{ir}");
    for name in ["Main.c", "Main.d"] {
        assert!(definition_attributes(&ir, name).contains("noinline"), "{name}");
    }
    assert!(definition_attributes(&ir, "Main.e").contains("cold"), "{ir}");
}

/// Tagged arithmetic and byte wrappers expose their fast paths to LLVM;
/// unrelated allocating operations retain the ordinary inlining policy.
#[test]
fn tagged_primitive_wrappers_expose_their_fast_paths() {
    let ir = ir_of("tagged-primitive-inline", common::cinch_corpus::source("attributes", "tagged_primitive_wrappers_expose_their_fast_paths"));
    // Under separate compilation the client calls the object's exported
    // addition method, which in turn calls the tagged primitive wrapper.
    let ir = if common::external_frontend::configured().unwrap().is_some() {
        use serde_json::Value;
        use sha2::{Digest, Sha256};
        use std::{fs, path::Path};

        let addition = "Data.Nat.Add_Nat.+";
        // The client reaches the fast path one of two ways. It may call the
        // object's method, or it may emit the method's published body in
        // place: two immediates add where they are and anything else goes
        // to the runtime's addition. Either way the provider's method below
        // is the wrapper over the tagged primitive.
        let called = ir.lines().any(|l| l.contains("call i64 ") && l.contains(&escaped_llvm_symbol(addition)));
        let inlined = ir.lines().any(|l| l.contains("call i64 @cinch_nat_add("))
            && ir.lines().any(|l| l.starts_with("immediate") && l.ends_with(':'));
        assert!(called || inlined);
        let configuration = std::env::var_os("CINCH_TEST_OBJECTS").expect("selected library object");
        let config: Value = serde_json::from_slice(&fs::read(configuration).unwrap()).unwrap();
        let metadata = Path::new(config["metadata"].as_str().unwrap());
        let metadata_bytes = fs::read(metadata).unwrap();
        assert_eq!(config["metadata_sha256"], format!("{:x}", Sha256::digest(&metadata_bytes)));
        let abi: Value = serde_json::from_slice(&metadata_bytes).unwrap();
        let object = Path::new(config["object"].as_str().unwrap());
        assert_eq!(config["object_sha256"], format!("{:x}", Sha256::digest(fs::read(object).unwrap())));
        let provider = fs::read_to_string(object.with_extension("ll")).unwrap();
        assert_eq!(abi["ir_content_hash"], cinch::interface::content_hash(&provider));
        let method = provider.split_once(&format!("define i64 @\"{addition}\"(")).unwrap().1
            .split_once("\n}").unwrap().0;
        assert!(method.lines().any(|l| l.contains("call i64 @\"cinch.runtime.natAdd\"(")));
        provider
    } else {
        ir
    };
    for name in ["natAdd", "natSub", "natCmp", "natFromI64", "natToI64", "bytesLen", "bytesGet", "bytesSet", "bytesCopy"] {
        assert!(definition_attributes(&ir, &format!("cinch.runtime.{name}")).contains("alwaysinline"), "{name}");
    }
    assert!(!definition_attributes(&ir, "cinch.runtime.bytesNew").contains("alwaysinline"));
}

#[test]
fn inline_never_keeps_the_call_through_the_optimizer() {
    // The hint is a promise about the optimizer, not only about LLVM:
    // neither driving's unfold nor the simplifier's inliner may copy the
    // body, so the call survives the full default pipeline. A small, pure,
    // single-site callee is exactly what both would otherwise inline.
    let src = common::cinch_corpus::source("attributes", "inline_never_keeps_the_call_through_the_optimizer");
    let program = cinch::driver::check_sources(src, "<test>").expect("check");
    let (optimized, _) = cinch::specialize::optimize(&program, &cinch::core::TargetProfile::native()).expect("optimize");
    let ir = cinch::codegen::emit(&optimized).expect("emit");
    let main = ir
        .split("\ndefine ")
        .find(|d| d.lines().next().is_some_and(|h| h.contains("@\"Main.main\"(")))
        .expect("Main.main is emitted");
    assert!(main.contains("@\"Main.kept\"("), "the inline(never) call was copied:\n{main}");
    assert!(!main.contains("@\"Main.copied\"("), "the unhinted call is still inlined (the control):\n{main}");
    assert_eq!(run_source(src).expect("run"), 0);
}

#[test]
fn noinline_and_inline_never_together_are_a_duplicate() {
    expect_err(
        "noinline-plus-never",
        common::cinch_corpus::source("attributes", "noinline_and_inline_never_together_are_a_duplicate"),
        "one inline hint",
    );
    expect_err(
        "noinline-args",
        common::cinch_corpus::source("attributes", "noinline_and_inline_never_together_are_a_duplicate_2"),
        "takes no arguments",
    );
}

#[test]
fn hints_on_separate_declarations_are_scoped_by_owner_and_family() {
    expect_err(
        "duplicate across signature and body",
        common::cinch_corpus::source("attributes", "duplicate_hint_across_declarations"),
        "inline hint",
    );
    expect_ok(
        "distinct owners and families",
        common::cinch_corpus::source("attributes", "independent_hint_families"),
        42,
    );
}

#[test]
fn inline_hint_placement_is_checked() {
    expect_err(
        "inline-on-alt",
        common::cinch_corpus::source("attributes", "inline_hint_placement_is_checked"),
        "function declaration",
    );
}

// ---------------------------------------------------------- repr and layout (section 4)

#[test]
fn repr_align_only_raises() {
    expect_err(
        "align-below-natural-field",
        common::cinch_corpus::source("attributes", "repr_align_only_raises"),
        "only raises",
    );
    expect_err(
        "align-below-natural-type",
        common::cinch_corpus::source("attributes", "repr_align_only_raises_2"),
        "only raises",
    );
}

/// Keep each rejected borrow local so an unrelated escaping-region error
/// cannot mask the packed-field alignment check; copying the value still runs.
#[test]
fn packed_field_borrow_is_rejected_and_copy_works() {
    expect_err(
        "packed-borrow",
        common::cinch_corpus::source("attributes", "packed_field_borrow_is_rejected_and_copy_works"),
        "cannot be borrowed",
    );
    expect_err(
        "packed-mut-borrow",
        common::cinch_corpus::source("attributes", "packed_field_borrow_is_rejected_and_copy_works_2"),
        "cannot be borrowed",
    );
    // A plain copy of the same misaligned field works and runs.
    expect_ok(
        "packed-copy",
        common::cinch_corpus::source("attributes", "packed_field_borrow_is_rejected_and_copy_works_3"),
        0,
    );
}

#[test]
fn repr_transparent_round_trips_layout() {
    let iface = iface_of(
        "transparent",
        common::cinch_corpus::source("attributes", "repr_transparent_round_trips_layout"),
    );
    let w = iface
        .layouts
        .iter()
        .find(|l| l.name == "W")
        .expect("W layout");
    assert_eq!(w.repr, "transparent");
    // Exactly the field's layout: `U32` is 4 bytes at alignment 4
    // (primitive types specification section 2).
    assert_eq!((w.size, w.align), (4, 4));
    assert_eq!(w.fields.len(), 1);
    assert_eq!(w.fields[0].name, "x");
    assert_eq!((w.fields[0].offset, w.fields[0].size, w.fields[0].align), (0, 4, 4));
    // Taking the wrapper apart is layout-preserving at run time.
    expect_ok(
        "transparent-round-trip",
        common::cinch_corpus::source("attributes", "repr_transparent_round_trips_layout_2"),
        0,
    );
}

#[test]
fn repr_layout_facts_recorded_in_the_abi_table() {
    let iface = iface_of(
        "abi-table",
        common::cinch_corpus::source("attributes", "repr_layout_facts_recorded_in_the_abi_table"),
    );
    let p = iface
        .layouts
        .iter()
        .find(|l| l.name == "P")
        .expect("P layout");
    assert_eq!(p.repr, "C, packed(2)");
    // Field alignments are capped at 2: offsets 0, 2, 6; size 8.
    assert_eq!(
        (p.fields[0].offset, p.fields[0].size, p.fields[0].align),
        (0, 1, 1)
    );
    assert_eq!(
        (p.fields[1].offset, p.fields[1].size, p.fields[1].align),
        (2, 4, 4)
    );
    assert_eq!(
        (p.fields[2].offset, p.fields[2].size, p.fields[2].align),
        (6, 2, 2)
    );
    assert_eq!((p.size, p.align), (8, 2));
}

#[test]
fn repr_combination_rules() {
    expect_err(
        "transparent-exclusive",
        common::cinch_corpus::source("attributes", "repr_combination_rules"),
        "combines with no other representation",
    );
    expect_err(
        "packed-align-conflict",
        common::cinch_corpus::source("attributes", "repr_combination_rules_2"),
        "conflict",
    );
    expect_err(
        "align-not-power-of-two",
        common::cinch_corpus::source("attributes", "repr_combination_rules_3"),
        "power of two",
    );
    expect_err(
        "repr-on-multi-constructor-data",
        common::cinch_corpus::source("attributes", "repr_combination_rules_4"),
        "multi-constructor",
    );
    expect_err(
        "field-repr-needs-repr-c",
        common::cinch_corpus::source("attributes", "repr_combination_rules_5"),
        "`repr(C)` record",
    );
    expect_err(
        "repr-unknown-item",
        common::cinch_corpus::source("attributes", "repr_combination_rules_6"),
        "not a representation",
    );
}

// ------------------------------------------------------ identity (sections 1.3, 4.3)

#[test]
fn repr_change_changes_the_interface_hash() {
    let c = iface_of(
        "repr-c",
        common::cinch_corpus::source("attributes", "repr_change_changes_the_interface_hash"),
    );
    let transparent = iface_of(
        "repr-transparent",
        common::cinch_corpus::source("attributes", "repr_change_changes_the_interface_hash_2"),
    );
    let plain = iface_of(
        "repr-none",
        common::cinch_corpus::source("attributes", "repr_change_changes_the_interface_hash_3"),
    );
    let aligned = iface_of(
        "repr-aligned",
        common::cinch_corpus::source("attributes", "repr_change_changes_the_interface_hash_4"),
    );
    // A representation attribute is semantic: it is in the contract
    // projection, so every change rechecks dependents.
    assert_ne!(c.iface_hash(), transparent.iface_hash());
    assert_ne!(c.iface_hash(), plain.iface_hash());
    assert_ne!(c.iface_hash(), aligned.iface_hash());
    assert_ne!(transparent.iface_hash(), plain.iface_hash());
    assert_ne!(transparent.iface_hash(), aligned.iface_hash());
    assert_ne!(plain.iface_hash(), aligned.iface_hash());
}

#[test]
fn hints_never_change_the_interface_hash() {
    let plain = iface_of(
        "hints-plain",
        common::cinch_corpus::source("attributes", "hints_never_change_the_interface_hash"),
    );
    let weighted = iface_of(
        "hints-weighted",
        common::cinch_corpus::source("attributes", "hints_never_change_the_interface_hash_2"),
    );
    let reweighted = iface_of(
        "hints-reweighted",
        common::cinch_corpus::source("attributes", "hints_never_change_the_interface_hash_3"),
    );
    let inlined = iface_of(
        "hints-inlined",
        common::cinch_corpus::source("attributes", "hints_never_change_the_interface_hash_4"),
    );
    let noinlined = iface_of(
        "hints-noinlined",
        common::cinch_corpus::source("attributes", "hints_never_change_the_interface_hash_5"),
    );
    // Hint attributes are erasable: they never enter the contract
    // projection (attribute annotations specification section 1.3).
    let base = plain.iface_hash();
    assert_eq!(base, weighted.iface_hash(), "weights are hints");
    assert_eq!(base, reweighted.iface_hash(), "wrappers are weights");
    assert_eq!(base, inlined.iface_hash(), "inline hints are hints");
    assert_eq!(base, noinlined.iface_hash(), "noinline is a hint");
}

#[test]
fn hints_do_not_change_type_checking_outcomes() {
    // The same program with and without hints produces the same values.
    expect_ok(
        "hints-semantics-plain",
        common::cinch_corpus::source("attributes", "hints_do_not_change_type_checking_outcomes"),
        0,
    );
    expect_ok(
        "hints-semantics-hinted",
        common::cinch_corpus::source("attributes", "hints_do_not_change_type_checking_outcomes_2"),
        0,
    );
}

#[test]
fn repr_unboxed_round_trip() {
    let source = common::cinch_corpus::source("attributes", "repr_unboxed_round_trip");
    let (program, _, _) = check_with_diags(source).unwrap();
    for name in ["Main.Wrap", "Main.Flag"] {
        let unit = program.fns.iter().find(|unit| unit.id.symbol() == name).unwrap();
        assert!(unit.ctor.is_none());
        assert!(matches!(unit.body, cinch::core::Core::Var(_)));
    }
    let interface = iface_of("unboxed layouts", source);
    for (name, size) in [("Number", 8), ("Flag", 1), ("Label", 8)] {
        let layout = interface.layouts.iter().find(|row| row.name == name).expect(name);
        assert_eq!((layout.repr.as_str(), layout.size, layout.align), ("unboxed", size, size));
    }
    expect_ok("unboxed data and record", source, 37);
}

#[test]
fn repr_unboxed_requires_one_runtime_field() {
    expect_err("sum", common::cinch_corpus::source("attributes", "repr_unboxed_requires_one_runtime_field"), "exactly one represented field");
    expect_err("product", common::cinch_corpus::source("attributes", "repr_unboxed_requires_one_runtime_field_2"), "exactly one represented field");
}

#[test]
fn unpack_record_fields_preserve_construction_projection_and_patterns() {
    let src = common::cinch_corpus::source("attributes", "unpack_record_fields_preserve_construction_projection_and_patterns");
    let layout = iface_of("unpack", src).layouts.into_iter().find(|l| l.name == "Entry").unwrap();
    assert_eq!(layout.repr, "unpack(pair)");
    assert_eq!(layout.size, 32);
    assert_eq!(layout.fields[2].offset, 24);
    expect_ok("unpacked record", src, 37);
}

#[test]
fn unpack_rejects_sum_and_recursive_layouts() {
    expect_err("open product", common::cinch_corpus::source("attributes", "unpack_rejects_sum_and_recursive_layouts"), "cannot unpack open type");
    expect_err("sum field", common::cinch_corpus::source("attributes", "unpack_rejects_sum_and_recursive_layouts_2"), "single-constructor native product");
    expect_err("recursive field", common::cinch_corpus::source("attributes", "unpack_rejects_sum_and_recursive_layouts_3"), "single-constructor native product");
}

#[test]
fn unpack_mixed_record_labels() {
    let src = common::cinch_corpus::source("attributes", "unpack_mixed_record_labels");
    expect_ok("mixed automatic and explicit record layouts", src, 42);
}
