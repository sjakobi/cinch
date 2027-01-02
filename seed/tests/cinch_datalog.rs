//! Integration and `.rodata` IR verification suite for native Cinch-Syntax Datalog.
//!
//! Exercises `Table Open` / `Table Closed` phantom capabilities, `meta insert`,
//! `Query` comprehensions (`do`, `<-`, `<>`, `by`, `each`, `guard`, `any?`, `none?`,
//! `count`, `one`, `group-by`, `sort-by`), `query` fixed-point functions (top-level,
//! `where`-local, cyclic Magic-Set demand pruning, 2-relation mutual recursion,
//! stratified negation, `E-QUERY-STRATIFY`, `E-META-STRATIFY`, `E-META-TARGET`,
//! `E-META-CONFLICT`), monotone semilattice summaries (`query/min`, `query/max`),
//! 3-way cyclic triangles, Bancilhon multi-premise semi-naive deltas,
//! zero-keyword typed attributes (`meta/attr`, `meta/attr-defaults`), and immortal
//! `.rodata` `KIND_ARRAY` + `XIDT` CSR hash-index emission.
//!
//! All tests route through `common::source_frontend` so they run unchanged against
//! both the Rust seed and the Stage 3 self-hosted compiler.

mod common;

use common::cinch_corpus::{fill, source};
use common::source_frontend::{check_sources, emit_ir, emit_optimized_ir, run_source};

fn assert_runs_zero(case: &str) {
    let src = source("cinch_datalog", case);
    match run_source(&src) {
        Ok(code) => assert_eq!(code, 0, "case `{case}` exited with {code}"),
        Err(err) => panic!("case `{case}` failed to compile or run:\n{err}"),
    }
}

fn assert_refused_with(case: &str, needle: &str) {
    assert_refused_with_path(case, &[needle]);
}

fn assert_refused_with_path(case: &str, needles: &[&str]) {
    let src = source("cinch_datalog", case);
    match check_sources(&src, "Main.cinch") {
        Ok(()) => panic!("expected case `{case}` to be refused with {needles:?}, but it succeeded"),
        Err(err) => assert!(
            needles.iter().all(|needle| err.contains(needle)),
            "expected case `{case}` diagnostic to contain {needles:?}, got:\n{err}"
        ),
    }
}

#[test]
fn open_and_closed_tables_with_distributed_meta_insert() {
    assert_runs_zero("open_closed_tables");
}

#[test]
fn closed_table_rejects_meta_insert_via_phantom_mode() {
    assert_refused_with("closed_insert_refused", "Closed");
}

#[test]
fn dynamic_meta_insert_target_is_refused() {
    assert_refused_with("dynamic_target_refused", "E-META-TARGET");
}

#[test]
fn open_keyed_table_allows_idempotent_duplicates_and_rejects_conflicts() {
    assert_runs_zero("open_keyed_idempotent");
    assert_refused_with("open_keyed_conflict", "E-META-CONFLICT");
}

#[test]
fn cyclic_reachability_magic_sets_local_query_and_compile_time_eval() {
    assert_runs_zero("cyclic_reachability_and_magic");
}

#[test]
fn mutual_recursion_and_stratified_negation() {
    assert_runs_zero("mutual_recursion_stratified");
    assert_refused_with("unstratified_negation_refused", "E-QUERY-STRATIFY");
    assert_refused_with("meta_unstratified_refused", "E-META-STRATIFY");
}

#[test]
fn monotone_semilattice_shortest_and_longest_paths() {
    assert_runs_zero("semilattice_shortest_path");
}

#[test]
fn triangles_and_bancilhon_multi_premise_seminaive() {
    assert_runs_zero("wcoj_triangles_and_seminaive");
}

#[test]
fn zero_keyword_typed_attributes_and_module_scoping() {
    assert_runs_zero("typed_attributes");
    assert_runs_zero("scoped_module_attributes");
    assert_runs_zero("space_applied_user_attrs");
    assert_refused_with("attr_wrong_target_refused", "audit");
    assert_refused_with("attr_bad_payload_refused", "Int");
}

#[test]
fn binary_constants_preserve_arbitrary_bytes_and_do_not_alias_mutable_buffers() {
    let all: String = (0..=255).map(|byte| format!("{byte:02x}")).collect();
    let main = common::cinch_corpus::fill(source("cinch_datalog", "binary_constants"), &[("all", &all)]);
    let binary = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../compiler/cinch/binary.cinch"),
    ).unwrap();
    let dir = common::project("binary_constants", &[
        ("cinch/binary.cinch", &binary),
        ("Main.cinch", &main),
    ]);
    let exe = common::build_executable(&dir, "Main.cinch", "binary-constants").unwrap();
    let result = std::process::Command::new(exe)
        .env("CINCH_LEAK_CHECK", "1")
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    common::cleanup(&dir);
}

#[test]
fn key_evidence_is_independent_of_sample_rows() {
    assert_runs_zero("unspecialized_key");
    let ir = emit_ir(source("cinch_datalog", "unspecialized_key")).unwrap();
    // The relational planner has no alias expansion proof for RegionId.
    assert!(!ir.contains("\\58\\49\\44\\54") && !ir.contains("XIDT"));
}

#[test]
fn rodata_static_tables_and_xidt_csr_hash_index_emission() {
    assert_runs_zero("rodata_csr_lookup");

    let src = source("cinch_datalog", "rodata_csr_lookup");
    // Inspect the same specialized representations used by executable builds.
    // The seed's raw Core still has unresolved polymorphic layout markers.
    let ir = emit_optimized_ir(&src).expect("emit LLVM IR for rodata_csr_lookup");

    // 1. Precomputed `XIDT` (`\58\49\44\54` in LLVM hex-escaped byte array constants)
    //    open-addressed CSR hash-index slabs must live in `private unnamed_addr constant` `.rodata`.
    assert!(
        ir.contains("\\58\\49\\44\\54") || ir.contains("XIDT"),
        "expected `.rodata` `XIDT` (`\\\\58\\\\49\\\\44\\\\54`) CSR hash-index byte slab in LLVM IR:\n{}",
        &ir[..ir.len().min(3000)]
    );

    // The Boolean field groups rows [0, 1, 3] and [2]. Pin the complete
    // layout, including zero padding, little-endian words and row order.
    // The seed spells printable bytes literally and Stage 3 escapes them.
    let mut expected = Vec::new();
    for word in [0x5444_4958u32, 7, 8, 4] {
        expected.extend(word.to_le_bytes());
    }
    for slot in 0..8 {
        let (hash, start, count): (u64, u32, u32) = match slot {
            4 => (0x89cd_3129_1d2a_efa4, 0, 3),
            5 => (0xa8c7_f832_281a_39c5, 3, 1),
            _ => (0, 0, 0),
        };
        expected.extend(hash.to_le_bytes());
        expected.extend(start.to_le_bytes());
        expected.extend(count.to_le_bytes());
    }
    for id in [0u32, 1, 3, 2] {
        expected.extend(id.to_le_bytes());
    }
    let matches = [true, false].into_iter().any(|escape_all| {
        let data: String = expected.iter().map(|&b| {
            if !escape_all && (32..=126).contains(&b) && !matches!(b, b'"' | b'\\') {
                char::from(b).to_string()
            } else {
                format!("\\{b:02X}")
            }
        }).collect();
        ir.contains(&format!("[160 x i8] c\"{data}\""))
    });
    assert!(matches, "missing or incorrect static Boolean index");

    // 2. Converged table row arrays, index slabs, and `Table` wrappers must be emitted as
    //    immortal static `KIND_ARRAY` (`roarr`), `KIND_BYTES_STATIC` (`robytes`), and
    //    `KIND_CTOR` (`rotable` / `sctor`) `.rodata` constant globals!
    assert!(
        ir.contains("roarr")
            && ir.contains("robytes")
            && (ir.contains("rotable") || ir.contains("roctor") || ir.contains("sctor"))
            && ir.contains("private unnamed_addr constant"),
        "expected static `.rodata` `roarr`, `robytes`, and `rotable`/`roctor`/`sctor` constant globals in LLVM IR"
    );

    // 3. The user `mimes` table definition itself must not call `@cinch_array_from_list`
    //    at runtime (note: stdlib `data/array` itself defines a wrapper calling it when
    //    compiled from source on the seed).
    for chunk in ir.split("define ") {
        let header = chunk.lines().next().unwrap_or("");
        if header.contains("mimes") && !header.contains("__cinch_tbl_init_chk_") {
            assert!(
                !chunk.contains("@cinch_array_from_list"),
                "user table `mimes` must read directly from `.rodata`, not call `@cinch_array_from_list`:\n{chunk}"
            );
        }
    }
}

#[test]
fn meta_tables_must_reach_a_fixed_point() {
    assert_runs_zero("meta_finite_chain");
    assert_refused_with("meta_unbounded_chain", "E-META-CONVERGENCE");
}

#[test]
fn meta_and_runtime_count_the_same_distinct_rows() {
    assert_runs_zero("distinct_meta_count");
}

#[test]
fn ordinary_names_do_not_select_table_constructors() {
    assert_runs_zero("local_table_names");
}

#[test]
fn a_triangle_can_have_three_different_key_types() {
    assert_runs_zero("heterogeneous_triangle");
}

#[test]
fn recursive_arguments_preserve_value_boundaries() {
    assert_runs_zero("query_argument_identity");
}

#[test]
fn index_planning_preserves_ordinary_functions_and_local_binders() {
    assert_runs_zero("local_probe_names");
    assert_runs_zero("shadowed_table");
}

#[test]
fn imported_tables_and_query_calls_keep_their_defining_module() {
    assert_runs_zero("imported_relations");
    assert_runs_zero("renamed_relations");
}

#[test]
fn nested_record_fields_keep_their_declared_types() {
    assert_runs_zero("nominal_fields");
}

#[test]
fn aggregate_edges_follow_the_query_definition() {
    assert_runs_zero("ordinary_count");
    assert_refused_with("renamed_negative_cycle", "E-META-STRATIFY");
}

#[test]
fn lexical_bindings_hide_relations_only_in_their_scope() {
    assert_runs_zero("lexical_edges");
    assert_runs_zero("lexical_operator");
    assert_runs_zero("lexical_parameter");
    assert_refused_with("lexical_initializer", "E-META-STRATIFY");
}

#[test]
fn first_and_negated_existence_are_negative_dependencies() {
    assert_refused_with("one_negative_cycle", "E-META-STRATIFY");
    assert_refused_with("negative_existence", "E-META-STRATIFY");
}

#[test]
fn absence_across_boolean_bindings_and_calls() {
    for (case, via) in [
        ("absence_none", "none?"), ("absence_direct", "not"),
        ("absence_wrapped", "present"), ("absence_local", "found"),
        ("absence_inverted", "else"), ("absence_forward", "flip"),
        ("absence_ambiguous", "both branches"), ("absence_case", "case selection"), ("absence_barrier", "count"),
        ("absence_recursive", "right"), ("absence_capture", "present"),
    ] {
        assert_refused_with_path(case, &["E-META-STRATIFY", "entries", via]);
    }
    for case in ["absence_positive", "absence_double", "absence_lower"] {
        assert_runs_zero(case);
    }
}

#[test]
fn absence_in_runtime_queries() {
    for (case, via) in [
        ("absence_query_none", "none?"), ("absence_query_direct", "not"),
        ("absence_query_wrapped", "present"), ("absence_query_local", "found"),
        ("absence_query_inverted", "else"), ("absence_query_recursive", "right"),
    ] {
        assert_refused_with_path(case, &["E-QUERY-STRATIFY", "cycle", via]);
    }
    assert_runs_zero("absence_query_positive");
    assert_runs_zero("absence_query_double");
}

// Specialization may append an ABI suffix. Exclude lifted lambdas and
// calls from other functions, including the implementation of the helper.
fn main_calls(ir: &str, name: &str, callee: &str) -> bool {
    main_call_count(ir, name, callee) != 0
}

fn main_call_count(ir: &str, name: &str, callee: &str) -> usize {
    let symbol = format!(".Main.{}", name.replace('-', "$2d"));
    let functions: Vec<_> = ir.split("define ")
        .filter(|body| {
            let header = body.lines().next().unwrap_or_default();
            header.split_once(&symbol).is_some_and(|(_, tail)| {
                let tail = tail.strip_prefix("$pe")
                    .map(|s| s.trim_start_matches(|c: char| c.is_ascii_digit()))
                    .unwrap_or(tail);
                tail.starts_with('#') || tail.starts_with('"')
            })
        })
        .collect();
    assert!(!functions.is_empty(), "missing emitted function {symbol}");
    functions.into_iter()
        .flat_map(|body| body.lines().take_while(|line| !line.starts_with('}')))
        .filter(|line| line.contains("call ") && line.contains(callee))
        .count()
}

#[test]
fn indexed_first_and_membership_agree_with_scans() {
    assert_runs_zero("first_and_membership");
    if std::env::var_os("CINCH_TEST_COMPILER").is_none() {
        return; // The seed checks semantics. Only Stage 3 selects these plans.
    }
    let ir = emit_ir(&source("cinch_datalog", "first_and_membership")).unwrap();
    let calls = |name, callee| main_calls(&ir, name, callee);
    let fused = "rel.one$2dby$2dindex";
    assert!(calls("direct", fused) && calls("projected", fused));
    assert!(calls("contains", "rel.member$2dindex"));
    assert!(!calls("generic", "rel.member$2dindex"));
    assert!(!calls("filtered", fused) && !calls("scan", fused));
    assert!(calls("filtered", "rel.by$2dindex"));
}

#[test]
fn helpers_propagate_captured_and_argument_barriers() {
    assert_refused_with("helper_capture", "E-META-STRATIFY");
    assert_refused_with("helper_parameter", "E-META-STRATIFY");
}

#[test]
fn recursive_demand_must_stabilize_before_emitting_the_table() {
    assert_runs_zero("query_finite");
    assert_refused_with("query_unbounded", "E-META-CONVERGENCE");
}

#[test]
fn total_table_over_finite_keys_exhaustiveness_conflicts_and_rodata_lowering() {
    assert_runs_zero("total_table_finite");
    assert_refused_with("total_table_incomplete", "E-TABLE-INCOMPLETE");
    assert_refused_with("total_table_incomplete", "Lower");
    assert_refused_with("total_table_conflict", "E-TABLE-KEY-CONFLICT");

    let src = source("cinch_datalog", "total_table_finite");
    let ir = emit_optimized_ir(&src).expect("emit LLVM IR for total_table_finite");
    assert!(
        ir.contains("roarr") && ir.contains("private unnamed_addr constant"),
        "expected static `.rodata` dense row array for `TotalTable` in LLVM IR"
    );
    for chunk in ir.split("define ") {
        let header = chunk.lines().next().unwrap_or("");
        if header.contains("role_policies") || header.contains("role-policies") {
            assert!(
                !chunk.contains("@cinch_array_from_list"),
                "converged `TotalTable` must lower directly to `.rodata`, not `@cinch_array_from_list`:\n{chunk}"
            );
        }
    }
}

#[test]
fn seminaive_derivation_provenance_explain_and_multispan_diagnostic_witness() {
    assert_runs_zero("provenance_explain");
    assert_refused_with("provenance_diag_witness", "E-TAINT-FLOW");
    assert_refused_with("provenance_diag_witness", "derivation step 1");
    assert_refused_with("provenance_diag_witness", "derivation step 2");
}

#[test]
fn union_find_equivalence_relations_and_rodata_csr_rep_lookup() {
    assert_runs_zero("equiv_union_find");

    let src = source("cinch_datalog", "equiv_union_find");
    let ir = emit_optimized_ir(&src).expect("emit LLVM IR for equiv_union_find");
    assert!(
        (ir.contains("\\58\\49\\44\\54") || ir.contains("XIDT"))
            && ir.contains("roarr")
            && ir.contains("robytes"),
        "expected static `.rodata` `XIDT` `#fst` CSR index and canonical row array for `Table Equiv` in LLVM IR"
    );
}

#[test]
fn composite_two_column_rodata_csr_indexes_and_meta_foreign_key() {
    assert_runs_zero("composite_csr_lookup");
    assert_runs_zero("foreign_key_valid");
    assert_refused_with("foreign_key_dangling", "E-FK-USER");

    let src = source("cinch_datalog", "composite_csr_lookup");
    let ir = emit_optimized_ir(&src).expect("emit LLVM IR for composite_csr_lookup");
    if std::env::var_os("CINCH_TEST_COMPILER").is_some() {
        let first = "rel.one$2dby$2dindex2$2dpair";
        let all = "rel.by$2dindex2$2dpair";
        assert!(main_calls(&ir, "handler-for", first));
        assert!(main_calls(&ir, "handlers-for-method-tier", all));
        assert!(!main_calls(&ir, "cell-weight", first));
    }
    assert!(
        (ir.contains("\\58\\49\\44\\54") || ir.contains("XIDT"))
            && ir.contains("roarr")
            && ir.contains("robytes"),
        "expected static `.rodata` composite `XIDT` CSR hash-index slab in LLVM IR"
    );
}

#[test]
fn sealed_table_surface_hides_constructors_and_raw_probes() {
    assert_refused_with("sealed_surface_refused", "MkTable");
    assert_refused_with("sealed_index_bytes", "MkTable");
    assert_refused_with("sealed_total_index_bytes", "MkTotalTable");
    assert_refused_with("sealed_probe_refused", "probe-csr");
}

#[test]
fn empty_guards_demands_and_unit_are_values_at_the_normal_budget() {
    for case in ["fuel_empty_guard", "fuel_demand", "fuel_unit", "fuel_fact"] {
        assert_runs_zero(case);
    }
}

#[test]
fn projection_requires_the_sequencing_operation() {
    for case in ["shadowed_pure", "imported_pure"] {
        assert_runs_zero(case);
        if std::env::var_os("CINCH_TEST_COMPILER").is_some() {
            let ir = emit_ir(&source("cinch_datalog", case)).unwrap();
            assert!(!ir.lines().any(|line| line.contains("call ") && line.contains("rel.one$2dby$2dindex")));
        }
    }
}

#[test]
fn probe_order_multiplicity_and_key_evaluation_match_scans() {
    assert_runs_zero("probe_equivalence");
    if std::env::var_os("CINCH_TEST_COMPILER").is_none() {
        return;
    }
    let ir = emit_ir(&source("cinch_datalog", "probe_equivalence")).unwrap();
    let pair = "rel.one$2dby$2dindex2$2dpair";
    assert!(main_calls(&ir, "first", pair));
    assert!(main_calls(&ir, "reversed", pair));
    assert!(main_calls(&ir, "matches", "rel.by$2dindex2$2dpair"));
    for name in ["computed", "filtered"] {
        assert!(main_calls(&ir, name, "rel.by$2dindex"));
        assert!(!main_calls(&ir, name, "rel.one$2dby$2dindex"));
    }
    for name in ["scan", "scan-all", "scan-computed", "scan-filtered"] {
        assert!(!main_calls(&ir, name, "rel.by$2dindex"));
        assert!(!main_calls(&ir, name, "rel.one$2dby$2dindex"));
    }
    for name in ["first", "scan", "empty-first"] {
        assert_eq!(main_call_count(&ir, name, ".Main.make$2dkey"), 1, "{name}");
    }
}

#[test]
fn metamorphic_demand_discovery_order() {
    assert_runs_zero("metamorphic_demand");
}

#[test]
fn metamorphic_import_order_and_aliases() {
    let template = source("cinch_datalog", "metamorphic_import");
    // The last two controls change just one defining module at a time.
    for (left, right, a, b, rows, function, expected) in [
        ("east", "west", "a", "b", "a", "b", 13),
        ("west", "east", "b", "a", "a", "b", 13),
        ("east", "west", "b", "a", "b", "a", 13),
        ("east", "west", "a", "b", "b", "b", 33),
        ("east", "west", "a", "b", "a", "a", 12),
    ] {
        let src = fill(template, &[
            ("left", left), ("right", right), ("a", a), ("b", b),
            ("rows", rows), ("fn", function),
        ]);
        assert_eq!(run_source(&src), Ok(expected), "{left} as {a}, {right} as {b}, {rows}/{function}");
    }
}

#[test]
fn metamorphic_absence_uses_the_initializers_scope() {
    let template = source("cinch_datalog", "metamorphic_absence");
    for (predicate, binder) in [("vacant", "found"), ("vacant", "entries"), ("missing", "entries")] {
        let program = |input| fill(template, &[
            ("predicate", predicate), ("binder", binder), ("input", input),
        ]);
        // A read from a lower stratum is legal. Redirecting it to the
        // destination creates a negative edge, even with a namesake binder.
        assert_eq!(check_sources(&program("lower"), "Main.cinch"), Ok(()), "{predicate}/{binder}");
        let err = check_sources(&program("entries"), "Main.cinch").unwrap_err();
        assert!(err.contains("E-META-STRATIFY") && err.contains("entries"),
            "{predicate}/{binder}: {err}");
    }
}

#[test]
fn metamorphic_index_preserves_field_associations_and_row_order() {
    let template = source("cinch_datalog", "metamorphic_index");
    let probe = |left, x, right, y, binder, expected| {
        let src = fill(template, &[
            ("left", left), ("x", x), ("right", right), ("y", y), ("binder", binder),
        ]);
        assert_eq!(run_source(&src), Ok(expected), "first field {left}={x}, binder {binder}");
        let ir = emit_ir(&src).expect("emit indexed lookup");
        if std::env::var_os("CINCH_TEST_COMPILER").is_some() {
            assert!(main_calls(&ir, "first", "rel.one$2dby$2dindex"));
            assert!(!main_calls(&ir, "scan", "rel.one$2dby$2dindex"));
        }

        // Compare only the index payloads. LLVM symbols, addresses and
        // unrelated constants may vary with source positions.
        let mut slabs: Vec<_> = ir.lines()
            .filter_map(|line| line.split_once(" x i8] c\"")?.1.split_once('"').map(|(data, _)| data))
            .filter(|data| data.starts_with("XIDT") || data.starts_with("\\58\\49\\44\\54"))
            .map(str::to_owned)
            .collect();
        assert!(!slabs.is_empty(), "expected a static index for {left}={x}");
        slabs.sort_unstable();
        slabs
    };

    let original = probe("key", "7", "ticket", "17", "row", 17);
    assert_eq!(original, probe("ticket", "17", "key", "7", "row", 17));
    assert_eq!(original, probe("key", "7", "ticket", "17", "entries", 17));
    // Changing the key of the first row makes the last row the first hit.
    assert_ne!(original, probe("key", "9", "ticket", "17", "row", 31));
}

#[test]
fn runtime_convergence_in_the_last_round_still_returns_the_minimum() {
    // Includes the last round, which establishes that the cell no longer changes.
    assert_runs_zero("runtime_convergence_at_limit");
}

#[test]
fn runtime_exhaustion_cannot_publish_an_unstable_minimum() {
    // At 65536 rounds the stored minimum is 2. Returning it would exit 2.
    let src = source("cinch_datalog", "runtime_convergence");
    common::source_frontend::expect_source_object_exit(
        &src,
        &[],
        73,
        "cinch: exhausted: query iterations (E-QUERY-CONVERGENCE)",
    ).unwrap();
}
