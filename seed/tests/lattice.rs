//! The refinement lattice (P28-2; `design/refinement-types.md`):
//! compound predicates (`&&`/`||`, measure atoms) with their discharge
//! in the `Dec`/`decide` world (static and runtime), the table-driven
//! implication theory with implicit weakening and checked `narrow`
//! casts, `forget`/ascription partial weakening, predicate-level
//! instance transfer with preservation postconditions, and instance
//! resolution most-specific along the lattice (with the coherence rule
//! for incomparable heads). The acceptance matrix of the design
//! conversation: the `SizedAscii` compound refinement and its flow
//! down the lattice, `narrow` back up (refused without a `Dec`,
//! accepted with one, forged evidence still refused), measure atoms in
//! `decide`, transfer conditioned on preservation (rejecting `SizedAscii`
//! naming the `<= 200` conjunct), the `Sorted`/merge instance
//! overriding the generic rule by specificity, coherence for
//! incomparable constrained instances, and law/postcondition rows in
//! the manifest.

use cinch::check::StageMode;
use cinch::core::TargetProfile;
mod common;

use cinch::driver::Mode;
use common::source_frontend::run_source;
use std::path::PathBuf;

/// Assert that checking the program fails with errors containing every
/// `needle`.
fn expect_err(name: &str, src: &str, needles: &[&str]) {
    match common::source_frontend::check_sources(src, name) {
        Ok(_) => panic!("{name}: expected an error, but the program checked"),
        Err(e) => {
            let msg = e.to_string();
            for n in needles {
                assert!(
                    msg.contains(n),
                    "{name}: error {msg:?} does not contain {n:?}"
                );
            }
        }
    }
}

/// Assert that the program checks.
fn expect_checks(name: &str, src: &str) {
    if let Err(e) = common::source_frontend::check_sources(src, name) {
        panic!("{name}: compilation failed: {e}");
    }
}

/// A program that must compile and run to `expected`.
fn expect_run(name: &str, src: &str, expected: i32) {
    match run_source(src) {
        Ok(code) => assert_eq!(code, expected, "{name}: expected exit {expected}, got {code}"),
        Err(e) => panic!("{name}: compilation failed: {e}"),
    }
}

/// Write one source (and any extra `(file, source)` modules beside it)
/// to a fresh temporary project and return its directory.
fn write_project_files(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "cinch-lattice-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp project");
    for (file, src) in files {
        std::fs::write(dir.join(file), src).expect("write module");
    }
    dir
}

/// Write one source to a fresh temporary project and return its
/// directory.
fn write_project(name: &str, src: &str) -> PathBuf {
    write_project_files(name, &[("Main.cinch", src)])
}

/// The artifact manifest of one checked source (the law rows and their
/// honest statuses).
fn manifest_of(name: &str, src: &str) -> String {
    let dir = write_project(name, src);
    common::drive_with_profile(
        Mode::Check,
        StageMode::Refresh,
        &dir,
        "Main.cinch",
        None,
        &TargetProfile::native(),
    )
    .unwrap_or_else(|e| panic!("{name}: check run failed: {e}"));
    std::fs::read_to_string(dir.join("build/Main.manifest.json"))
        .unwrap_or_else(|e| panic!("{name}: manifest missing: {e}"))
}

/// The `SizedAscii` program of the design conversation: a compound
/// predicate with measure atoms over a list of chars.
fn sized_ascii_prelude_src() -> &'static str {
    common::cinch_corpus::source("lattice", "sized_ascii_prelude")
}

// ---------------------------------------------------- compound predicates

#[test]
fn compound_predicate_declares_the_lattice_point() {
    // The headline form (compound predicates): `&&` over measure atoms
    // and a vocabulary predicate over the binder. The measure atoms
    // discharge at runtime through the baked `length` unit and the
    // char scan; the value built at the lattice point runs.
    expect_run(
        "sized-ascii",
        &common::cinch_corpus::fill(&common::cinch_corpus::source("lattice", "compound_predicate_declares_the_lattice_point"), &[("SIZED_ASCII_PRELUDE", &(sized_ascii_prelude_src()).to_string())]),
        0,
    );
}

#[test]
fn disjunction_predicates_decide_too() {
    // `||` is the lattice join: a predicate that admits either bound
    // decides by cases (both disjuncts decide the compound).
    expect_run(
        "disj",
        common::cinch_corpus::source("lattice", "disjunction_predicates_decide_too"),
        0,
    );
}

#[test]
fn measure_atoms_decide_statically_where_the_spine_folds() {
    // Static discharge of a measure atom: the D92 evaluator walks the
    // constructor spine at check time, so the discharge decides at the
    // construction (the erased witness story is unchanged).
    expect_run(
        "static-measure",
        common::cinch_corpus::source("lattice", "measure_atoms_decide_statically_where_the_spine_folds"),
        0,
    );
    // The disproved side names the discharge (no refined value can be
    // constructed here).
    expect_err(
        "static-measure-disproved",
        common::cinch_corpus::source("lattice", "measure_atoms_decide_statically_where_the_spine_folds_2"),
        &["the discharge"],
    );
}

// --------------------------------------------- weakening down the lattice

#[test]
fn ascription_weakens_implicitly_at_zero_cost() {
    // Type ascription is the everyday form of partial weakening: a
    // value at the compound lattice point flows to `refined (Ascii)`
    // with no cast, and the projection stays the identity function.
    expect_run(
        "ascription",
        &common::cinch_corpus::fill(&common::cinch_corpus::source("lattice", "ascription_weakens_implicitly_at_zero_cost"), &[("SIZED_ASCII_PRELUDE", &(sized_ascii_prelude_src()).to_string())]),
        0,
    );
    // The flow is one way: a weaker value does not reach a stronger
    // point implicitly (that is `narrow`'s checked cast).
    expect_err(
        "no-silent-strengthening",
        &common::cinch_corpus::fill(&common::cinch_corpus::source("lattice", "ascription_weakens_implicitly_at_zero_cost_2"), &[("SIZED_ASCII_PRELUDE", &(sized_ascii_prelude_src()).to_string())]),
        &["does not flow to"],
    );
}

#[test]
fn forget_drops_named_conjuncts_and_names_absent_ones() {
    // `forget [p1, p2] from e` names what is given up (top-level
    // conjuncts only), typing to the conjunction minus those atoms at
    // zero runtime cost; an atom that is not there is an error naming
    // it.
    expect_run(
        "forget",
        &common::cinch_corpus::fill(&common::cinch_corpus::source("lattice", "forget_drops_named_conjuncts_and_names_absent_ones"), &[("SIZED_ASCII_PRELUDE", &(sized_ascii_prelude_src()).to_string())]),
        0,
    );
    // The single-atom spelling drops one conjunct.
    expect_checks(
        "forget-single",
        &common::cinch_corpus::fill(&common::cinch_corpus::source("lattice", "forget_drops_named_conjuncts_and_names_absent_ones_2"), &[("SIZED_ASCII_PRELUDE", &(sized_ascii_prelude_src()).to_string())]),
    );
    // Forgetting an atom that is not a conjunct names it.
    expect_err(
        "forget-absent",
        &common::cinch_corpus::fill(&common::cinch_corpus::source("lattice", "forget_drops_named_conjuncts_and_names_absent_ones_3"), &[("SIZED_ASCII_PRELUDE", &(sized_ascii_prelude_src()).to_string())]),
        &["NotNull", "not a top-level conjunct"],
    );
}

// ------------------------------------------------ the checked `narrow` cast

#[test]
fn narrow_back_up_is_refused_without_a_dec() {
    // Strengthening is always checked: `narrow` carries a `Dec` of the
    // stronger predicate, and the cast without evidence names the
    // evidence it needs.
    expect_err(
        "narrow-no-dec",
        &common::cinch_corpus::fill(&common::cinch_corpus::source("lattice", "narrow_back_up_is_refused_without_a_dec"), &[("SIZED_ASCII_PRELUDE", &(sized_ascii_prelude_src()).to_string())]),
        &["`narrow` carries a `Dec` of the stronger predicate"],
    );
}

#[test]
fn narrow_back_up_is_accepted_with_a_dec() {
    // The same cast carrying its `Dec` (discharged here at runtime by
    // a `decide`; the evidence path is the transparent constructor's).
    expect_run(
        "narrow-with-dec",
        &common::cinch_corpus::fill(&common::cinch_corpus::source("lattice", "narrow_back_up_is_accepted_with_a_dec"), &[("SIZED_ASCII_PRELUDE", &(sized_ascii_prelude_src()).to_string())]),
        0,
    );
}

#[test]
fn narrow_rejects_forged_dec_evidence() {
    // Forged evidence is refused exactly as at the transparent
    // constructor: a disproved discharge cannot produce evidence, and
    // evidence of the wrong proposition names both propositions.
    expect_err(
        "narrow-forged-dec",
        &common::cinch_corpus::fill(&common::cinch_corpus::source("lattice", "narrow_rejects_forged_dec_evidence"), &[("SIZED_ASCII_PRELUDE", &(sized_ascii_prelude_src()).to_string())]),
        &["3 < 9"],
    );
    expect_err(
        "narrow-wrong-witness",
        &common::cinch_corpus::fill(&common::cinch_corpus::source("lattice", "narrow_rejects_forged_dec_evidence_2"), &[("SIZED_ASCII_PRELUDE", &(sized_ascii_prelude_src()).to_string())]),
        &["is evidence of"],
    );
}

#[test]
fn the_implication_table_drives_the_flow() {
    // Interval containment (`> 1 && < 9` implies `> 0 && < 10`) and
    // the syntactic rows decide the flow; unknown pairs are not
    // implied (the cast needs a `Dec`, or refuses).
    expect_checks(
        "intervals",
        common::cinch_corpus::source("lattice", "the_implication_table_drives_the_flow"),
    );
    // `> 1` alone does not reach `> 5` (the interval is not
    // contained): the flow refuses, naming the obligation that no fact
    // in scope discharges.
    expect_err(
        "unknown-not-implied",
        common::cinch_corpus::source("lattice", "the_implication_table_drives_the_flow_2"),
        &["the obligation `v > 5`"],
    );
    // The documented vocabulary row: `length xs > 0` implies
    // `NotNull xs`.
    expect_checks(
        "vocab-row",
        common::cinch_corpus::source("lattice", "the_implication_table_drives_the_flow_3"),
    );
}

// ============================ instance half: the acceptance matrix ============================
//
// Predicate-level transfer with preservation postconditions, the
// generic `Preserves` transfer against the specialized `Sorted`/merge
// instance (most-specific resolution), the coherence rule for
// incomparable heads, `using` obligations discharged through the `Dec`
// evidence path, and the manifest's law/postcondition rows round-tripped
// through `.cinchif`.

/// The generic transfer instance of the design's shape: the container's
/// `<>` at any point whose predicate it preserves (`Preserves (<>) p`).
fn generic_transfer_src() -> &'static str {
    common::cinch_corpus::source("lattice", "generic_transfer")
}

#[test]
fn transfer_rejects_sized_ascii_naming_the_conjunct() {
    // `Semigroup (List Char)` at `refined SizedAscii`: append grows
    // length, so the preservation law rejects the transfer naming the
    // `<= 200` conjunct (the compound predicates design: a failure
    // names the conjunct that does not survive).
    expect_err(
        "transfer-sized-ascii",
        common::cinch_corpus::source("lattice", "transfer_rejects_sized_ascii_naming_the_conjunct"),
        &["SizedAscii.preserve-<>", "length xs <= 200"],
    );
}

#[test]
fn transfer_accepts_non_empty_with_preservation_evidence() {
    // `Semigroup (List Char)` at `refined NonEmpty`: append of
    // non-empties is non-empty, so the transfer is accepted and the
    // manifest carries its preservation row and its postcondition row.
    let m = manifest_of(
        "transfer-nonempty",
        common::cinch_corpus::source("lattice", "transfer_accepts_non_empty_with_preservation_evidence"),
    );
    let pres = m
        .find("NonEmpty.preserve-<>")
        .unwrap_or_else(|| panic!("the preservation row is in the manifest: {m}"));
    let row = &m[pres.saturating_sub(200)..((pres + 300).min(m.len()))];
    assert!(row.contains("checked ("), "{row}");
    let post = m
        .find("NonEmpty.post-<>")
        .unwrap_or_else(|| panic!("the postcondition row is in the manifest: {m}"));
    let row = &m[post.saturating_sub(200)..((post + 300).min(m.len()))];
    assert!(row.contains("derived:"), "{row}");
}

#[test]
fn generic_preserves_transfer_works_where_the_method_preserves() {
    // The generic `Preserves` transfer at a point whose predicate the
    // method preserves (`Ascii` survives concatenation): accepted.
    expect_checks(
        "generic-ascii",
        &common::cinch_corpus::fill(&common::cinch_corpus::source("lattice", "generic_preserves_transfer_works_where_the_method_preserves"), &[("GENERIC_TRANSFER", &(generic_transfer_src()).to_string())]),
    );
}

#[test]
fn specialized_sorted_merge_wins_by_most_specific_resolution() {
    // At the `Sorted` lattice top both candidates exist (the generic
    // transfer and the specialized `Sorted`/merge instance): the
    // specialized one is selected (merge of sorted lists stays sorted;
    // append would not), law-checked beside its preservation row.
    expect_run(
        "sorted-merge-wins",
        &common::cinch_corpus::fill(&common::cinch_corpus::source("lattice", "specialized_sorted_merge_wins_by_most_specific_resolution"), &[("GENERIC_TRANSFER", &(generic_transfer_src()).to_string())]),
        0,
    );
    // The probe that both candidates exist: without the specialized
    // instance the generic candidate serves the point and its `Preserves`
    // obligation rejects (append does not preserve `Ordered xs`).
    let sorted = include_str!("../../packages/stdlib/data/sorted.cinch");
    let sorted_no_instance: String = sorted
        .lines()
        .filter(|l| {
            !l.contains("Semigroup_Sorted") && !l.contains("(<>) p q = merge p q")
        })
        .collect::<Vec<_>>()
        .join("\n");
    let dir = write_project_files(
        "sorted-generic-only",
        &[
            ("Sorted.cinch", &sorted_no_instance),
            (
                "Main.cinch",
                &common::cinch_corpus::fill(&common::cinch_corpus::source("lattice", "specialized_sorted_merge_wins_by_most_specific_resolution_2"), &[("GENERIC_TRANSFER", &(generic_transfer_src()).to_string())]),
            ),
        ],
    );
    match common::drive(Mode::Check, &dir, "Main.cinch", None) {
        Ok(_) => panic!(
            "sorted-generic-only: expected the generic candidate to reject, but the program checked"
        ),
        Err(e) => {
            let msg = e.to_string();
            assert!(
                msg.contains("Sorted.preserve-<>") && msg.contains("Ordered xs"),
                "sorted-generic-only: error {msg:?} names the preservation law and the conjunct"
            );
        }
    }
}

#[test]
fn incomparable_heads_at_a_common_refinement_are_a_coherence_error() {
    // The coherence rule (D119 extended): two instances at
    // incomparable heads both match a common refinement, so a use there
    // has no most-specific instance and rejects naming both heads.
    expect_err(
        "coherence-two-heads",
        common::cinch_corpus::source("lattice", "incomparable_heads_at_a_common_refinement_are_a_coherence_error"),
        &["Combiner_Long", "Combiner_Ascii", "incomparable"],
    );
}

#[test]
fn using_obligations_discharge_through_the_dec_evidence_path() {
    // An instance method that requires `Ordered xs` is callable when the
    // caller has `Dec` evidence in scope.
    expect_checks(
        "oblig-with-evidence",
        common::cinch_corpus::source("lattice", "using_obligations_discharge_through_the_dec_evidence_path"),
    );
    // A caller without the evidence gets the refusal naming the
    // obligation and its `Dec` discharge path.
    expect_err(
        "oblig-without-evidence",
        common::cinch_corpus::source("lattice", "using_obligations_discharge_through_the_dec_evidence_path_2"),
        &["needs `Dec` evidence", "Ordered a"],
    );
    // Forged evidence (a binder establishing another fact) is refused
    // naming both propositions.
    expect_err(
        "oblig-forged-evidence",
        common::cinch_corpus::source("lattice", "using_obligations_discharge_through_the_dec_evidence_path_3"),
        &["is evidence of", "NotNull a", "Ordered a"],
    );
}

#[test]
fn a_long_collection_fills_dictionary_holes_on_the_cli_stack() {
    let elements = vec!["combine a b"; 256].join(", ");
    let src = common::cinch_corpus::fill(&common::cinch_corpus::source("lattice", "a_long_collection_fills_dictionary_holes_on_the_cli_stack"), &[("elements", &(elements).to_string())]);
    let project = tempfile::tempdir().expect("temporary project");
    std::fs::write(project.path().join("Main.cinch"), src).expect("write source");
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_cinch"))
        .current_dir(project.path())
        .env("CINCH_STORE", project.path().join("store"))
        .args(["check", "Main.cinch", "--dump-core", "checked"])
        .output()
        .expect("run the compiler on its normal process stack");
    assert!(
        output.status.success(),
        "checking the flat list exited with {}: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn signature_obligations_constrain_callers_identically() {
    // A signature's `(Ordered xs, Ordered ys) =>` obligations bind its
    // dependent arguments and constrain callers exactly like the
    // instance form: callable with evidence, refused without it.
    expect_checks(
        "sig-oblig-with-evidence",
        common::cinch_corpus::source("lattice", "signature_obligations_constrain_callers_identically"),
    );
    expect_err(
        "sig-oblig-without-evidence",
        common::cinch_corpus::source("lattice", "signature_obligations_constrain_callers_identically_2"),
        &["needs `Dec` evidence", "Ordered a"],
    );
}

#[test]
fn postcondition_rows_round_trip_through_the_interface() {
    // The manifest's postcondition rows are present and round-tripped
    // through `.cinchif` (the content identity story stays intact: the
    // canonical document re-parses to itself with the same hash).
    let dir = write_project(
        "post-rows",
        common::cinch_corpus::source("lattice", "postcondition_rows_round_trip_through_the_interface"),
    );
    common::drive_with_profile(
        Mode::Check,
        StageMode::Refresh,
        &dir,
        "Main.cinch",
        None,
        &TargetProfile::native(),
    )
    .unwrap_or_else(|e| panic!("post-rows: check run failed: {e}"));
    let manifest = std::fs::read_to_string(dir.join("build/Main.manifest.json"))
        .unwrap_or_else(|e| panic!("post-rows: manifest missing: {e}"));
    assert!(
        manifest.contains("NonEmpty.post-<>") && manifest.contains("derived:"),
        "the manifest carries the postcondition row: {manifest}"
    );
    let text = common::project_interface(&dir, "Main.cinch", "Data.NonEmpty").to_json();
    assert!(
        text.contains("NonEmpty.post-<>"),
        "the interface carries the postcondition row: {text}"
    );
    let iface = cinch::interface::Iface::from_json(&text)
        .unwrap_or_else(|e| panic!("post-rows: interface does not parse: {e}"));
    let canon = iface.to_json();
    assert_eq!(canon, text, "the interface document is canonical");
    let again = cinch::interface::Iface::from_json(&canon)
        .unwrap_or_else(|e| panic!("post-rows: canonical interface does not re-parse: {e}"));
    assert_eq!(
        iface.iface_hash(),
        again.iface_hash(),
        "the content identity survives the round-trip"
    );
}

#[test]
fn baked_length_keeps_list_and_byte_buffer_carriers_distinct() {
    expect_run("two-length-carriers", common::cinch_corpus::source("lattice", "baked_length_keeps_list_and_byte_buffer_carriers_distinct"), 0);
}

#[test]
fn baked_length_checks_polymorphic_list_operands_without_losing_the_carrier() {
    expect_run("polymorphic-baked-length", common::cinch_corpus::source("lattice", "baked_length_checks_polymorphic_list_operands_without_losing_the_carrier"), 0);
}

#[test]
fn an_ordinary_source_length_cannot_replace_the_baked_measure() {
    expect_run("baked-length-authority", common::cinch_corpus::source("lattice", "an_ordinary_source_length_cannot_replace_the_baked_measure"), 0);
}

#[test]
fn baked_length_rejects_a_non_container_index_operand() {
    expect_err("boolean-length", common::cinch_corpus::source("lattice", "baked_length_rejects_a_non_container_index_operand"), &["length index operand needs Bytes or a list-shaped carrier"]);
}

#[test]
fn baked_length_rejects_a_two_field_constructor_with_a_non_list_tail() {
    expect_err("wrong-list-tail", common::cinch_corpus::source("lattice", "baked_length_rejects_a_two_field_constructor_with_a_non_list_tail"), &["length index operand needs Bytes or a list-shaped carrier"]);
}

#[test]
fn baked_length_rejects_an_extra_constructor_outside_the_measured_spine() {
    expect_err("extra-list-constructor", common::cinch_corpus::source("lattice", "baked_length_rejects_an_extra_constructor_outside_the_measured_spine"), &["length index operand needs Bytes or a list-shaped carrier"]);
}

#[test]
fn a_length_witness_keeps_its_operands_and_relation() {
    for predicate in ["length xs == 3", "3 == 3", "length xs >= 2"] {
        let source = common::cinch_corpus::fill(&common::cinch_corpus::source("lattice", "a_length_witness_keeps_its_operands_and_relation"), &[("predicate", &(predicate).to_string())]);
        assert!(
            common::source_frontend::check_sources(&source, "different-length-proposition").is_err(),
            "accepted evidence of {predicate} for length xs == 2"
        );
    }
}

#[test]
fn ascii_decisions_inspect_the_character_and_text_payloads() {
    expect_run(
        "ascii-payloads",
        common::cinch_corpus::source("lattice", "ascii_decisions_inspect_the_character_and_text_payloads"),
        0,
    );
}

#[test]
fn ordered_compares_adjacent_arbitrary_precision_naturals() {
    expect_run(
        "ordered-bignats",
        common::cinch_corpus::source("lattice", "ordered_compares_adjacent_arbitrary_precision_naturals"),
        42,
    );
}
