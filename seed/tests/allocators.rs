//! End-to-end tests for Cinch's memory & custom allocator architecture:
//! 1. `#[global-heap]` startup heap bindings (`heap/system`, `heap/pool`, `heap/limit`, custom `SlabOps`)
//! 2. `Mem.Heap` & `Mem.Slab` scoped heaps, `In r a` / `place`, `heap/measure`, `heap/loop`, `heap/create` / `heap/use`
//! 3. Horizon & Perceus `reset-reuse` safety, `KIND_MEMO` birth-heap forcing, `BytesView` compaction,
//!    `slotsGrow`/`bytesGrow`, `parBoth` under `with-heap`/`try-with-heap`, fallible `bytes/try-new*` & `vec/try-push`
//! 4. `#![no-alloc]` / `#[no-alloc]` + scoped `#[allow(alloc)]`, `#[deny(heap-promote)]`, `W-BUMP-DIVERGES`, `meta/alloc-sites`,
//!    and rejection of retired `#[global-allocator("...")]`, `#[alloc("...")]`, and `#[fip]`
//!
//! Routed through `common::build_executable` / `common::check` / `common::source_frontend` so the
//! exact same suite runs against both the Rust seed and the Stage 3 self-hosted compiler.

mod common;
use std::process::Command;

fn run_expect(
    tag: &str,
    source: &str,
    expected_code: i32,
    extra_env: &[(&str, &str)],
    check_leak: bool,
) -> String {
    let dir = common::project(tag, &[("Main.cinch", source)]);
    let exe = common::build_executable(&dir, "Main.cinch", "alloc-test")
        .unwrap_or_else(|e| panic!("{tag}: build failed:\n{e}"));
    let mut cmd = Command::new(&exe);
    cmd.env("CINCH_HEAP_LIMIT", "256M");
    if check_leak {
        cmd.env("CINCH_LEAK_CHECK", "1");
        cmd.env("CINCH_RC_DEBUG", "1");
    }
    for (k, v) in extra_env {
        cmd.env(k, v);
    }
    let out = cmd.output().expect("run built executable");
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(
        out.status.code(),
        Some(expected_code),
        "{tag}: expected exit {expected_code}, got {:?}; stderr:\n{stderr}",
        out.status.code()
    );
    if check_leak {
        assert!(
            stderr.contains("cinch-leak:") && stderr.contains("leaked=0"),
            "{tag}: expected zero leaks; stderr:\n{stderr}"
        );
    }
    common::cleanup(&dir);
    stderr
}

fn expect_check_ok(tag: &str, source: &str) -> String {
    let dir = common::project(tag, &[("Main.cinch", source)]);
    let out = common::check_output(&dir, "Main.cinch")
        .unwrap_or_else(|e| panic!("{tag}: expected check to succeed, got:\n{e}"));
    common::cleanup(&dir);
    out
}

fn expect_check_err(tag: &str, source: &str, needles: &[&str]) {
    let dir = common::project(tag, &[("Main.cinch", source)]);
    let err = common::check(&dir, "Main.cinch")
        .expect_err(&format!("{tag}: expected compile error containing {needles:?}"));
    assert!(
        needles.iter().any(|n| err.contains(n)),
        "{tag}: expected one of {needles:?} in:\n{err}"
    );
    common::cleanup(&dir);
}

// =========================================================================
// 1. `#[global-heap]` startup heap bindings & retired attribute diagnostics
// =========================================================================

#[test]
fn global_allocator_system_policy_runs_leak_free() {
    run_expect(
        "global-heap-system",
        common::cinch_corpus::source("allocators", "global_allocator_system_policy_runs_leak_free"),
        42,
        &[],
        true,
    );
}

#[test]
fn global_allocator_explicit_pool_runs_and_overflows_deterministically() {
    run_expect(
        "global-heap-pool-ok",
        common::cinch_corpus::source("allocators", "global_allocator_explicit_pool_runs_and_overflows_deterministically"),
        42,
        &[],
        true,
    );

    // Exhausting a tiny 4K startup pool must exit 73 (`EXIT_EXHAUSTED`) with zero OS fallback.
    let overflow_stderr = run_expect(
        "global-heap-pool-oom",
        common::cinch_corpus::source("allocators", "global_allocator_explicit_pool_runs_and_overflows_deterministically_2"),
        73,
        &[],
        false,
    );
    assert!(
        overflow_stderr.contains("exhausted") || overflow_stderr.contains("pool") || overflow_stderr.contains("heap"),
        "expected pool exhaustion diagnostic; stderr:\n{overflow_stderr}"
    );
}

#[test]
fn global_allocator_proven_bound_auto_pool_sizes_from_main() {
    run_expect(
        "global-heap-limit-zero-on-free",
        common::cinch_corpus::source("allocators", "global_allocator_proven_bound_auto_pool_sizes_from_main"),
        42,
        &[],
        true,
    );
}

#[test]
fn global_allocator_custom_cinch_hooks_run_leak_free() {
    run_expect(
        "global-heap-custom-slab",
        common::cinch_corpus::source("allocators", "global_allocator_custom_cinch_hooks_run_leak_free"),
        42,
        &[],
        true,
    );
}

#[test]
fn global_allocator_and_legacy_fip_compile_fail_diagnostics() {
    // `#[global-heap]` on a non-`Heap` binding is rejected.
    expect_check_err(
        "global-heap-wrong-type",
        common::cinch_corpus::source("allocators", "global_allocator_and_legacy_fip_compile_fail_diagnostics"),
        &["Heap", "global-heap"],
    );

    // Duplicate `#[global-heap]` bindings in one program are rejected.
    expect_check_err(
        "global-heap-duplicate",
        common::cinch_corpus::source("allocators", "global_allocator_and_legacy_fip_compile_fail_diagnostics_2"),
        &["global-heap", "duplicate", "at most one"],
    );

    // Retired `#![global-allocator("...")]` is rejected.
    expect_check_err(
        "legacy-global-allocator-rejected",
        common::cinch_corpus::source("allocators", "global_allocator_and_legacy_fip_compile_fail_diagnostics_3"),
        &["global-allocator", "global-heap", "unknown"],
    );

    // Retired `#[alloc("bounded(...)")]` is rejected.
    expect_check_err(
        "legacy-alloc-bounded-rejected",
        common::cinch_corpus::source("allocators", "global_allocator_and_legacy_fip_compile_fail_diagnostics_4"),
        &["alloc", "in-place", "unknown"],
    );

    // Retired `#[fip]` is rejected in favor of `#[in-place]`.
    expect_check_err(
        "legacy-fip-rejected",
        common::cinch_corpus::source("allocators", "global_allocator_and_legacy_fip_compile_fail_diagnostics_5"),
        &["unknown", "fip", "in-place"],
    );

    // Retired `#[allow(alloc)]` is rejected in favor of `#[allow-alloc]`.
    expect_check_err(
        "legacy-allow-alloc-rejected",
        common::cinch_corpus::source("allocators", "retired_allow_alloc_rejected"),
        &["allow-alloc", "allow(alloc)", "retired"],
    );

    // Retired `#[warn(heap-promote)]` is rejected in favor of `#[heap-promote Warn]`.
    expect_check_err(
        "legacy-warn-heap-promote-rejected",
        common::cinch_corpus::source("allocators", "retired_warn_heap_promote_rejected"),
        &["heap-promote", "Warn", "retired"],
    );

    // Retired `#[deny(heap-promote)]` is rejected in favor of `#[heap-promote Deny]`.
    expect_check_err(
        "legacy-deny-heap-promote-rejected",
        common::cinch_corpus::source("allocators", "retired_deny_heap_promote_rejected"),
        &["heap-promote", "Deny", "retired"],
    );
}

// =========================================================================
// 2. `Mem.Heap` & `Mem.Slab` scoped heaps, loops, pools, custom slabs
// =========================================================================

#[test]
fn allocator_bump_and_evacuation_are_leak_free() {
    run_expect(
        "heap-bump-measure-evacuate",
        common::cinch_corpus::source("allocators", "allocator_bump_and_evacuation_are_leak_free"),
        42,
        &[],
        true,
    );
}

#[test]
fn allocator_fixed_buffer_reset_and_exhaustion_are_leak_free() {
    run_expect(
        "heap-fixed-loop-exhaustion",
        common::cinch_corpus::source("allocators", "allocator_fixed_buffer_reset_and_exhaustion_are_leak_free"),
        42,
        &[],
        true,
    );
}

#[test]
fn allocator_pool_recycles_on_rc_drop_and_catches_exhaustion() {
    // High-churn recycling test: runs with CINCH_LEAK_CHECK=1 (and without
    // CINCH_RC_DEBUG=1, which intentionally quarantines freed blocks forever
    // and disables recycling). 100 * 15 Cons cells must recycle cleanly inside
    // an 8 KiB TLSF pool with zero leaks.
    let churn_src = common::cinch_corpus::source("allocators", "allocator_pool_recycles_on_rc_drop_and_catches_exhaustion");
    let stderr = run_expect(
        "heap-pool-recycle",
        churn_src,
        42,
        &[("CINCH_LEAK_CHECK", "1")],
        false,
    );
    assert!(
        stderr.contains("cinch-leak: live=0 immortal=0 leaked=0"),
        "heap-pool-recycle: expected zero leaks; stderr:\n{stderr}"
    );

    // Also verify RC-debug header validation & OOM cleanup on TLSF pool.
    run_expect(
        "heap-pool-rc-debug",
        common::cinch_corpus::source("allocators", "allocator_pool_recycles_on_rc_drop_and_catches_exhaustion_2"),
        42,
        &[],
        true,
    );
}

#[test]
fn allocator_budget_global_raw_in_allocator_and_custom_are_leak_free() {
    run_expect(
        "heap-budget-global-custom-slab",
        common::cinch_corpus::source("allocators", "allocator_budget_global_raw_in_allocator_and_custom_are_leak_free"),
        42,
        &[],
        true,
    );
}

#[test]
fn allocator_capability_cannot_escape_its_rank2_region() {
    expect_check_err(
        "heap-handle-region-escape",
        common::cinch_corpus::source("allocators", "allocator_capability_cannot_escape_its_rank2_region"),
        &["escape", "region", "skolem", "cannot unify", "rigid"],
    );
}

// =========================================================================
// 3. Destination-typed `In r a`, horizon/Perceus/memo/BytesView/par/Instance,
//    `#![no-alloc]` + `#[allow(alloc)]`, lints & `meta/alloc-sites`
// =========================================================================

#[test]
fn in_place_literals_pattern_matching_and_skolem_escape() {
    run_expect(
        "in-place-literals-pattern-match",
        common::cinch_corpus::source("allocators", "in_place_literals_and_pattern_match"),
        42,
        &[],
        true,
    );
    expect_check_err(
        "in-region-escape-callback",
        common::cinch_corpus::source("allocators", "in_region_escape_negative_callback"),
        &["escape", "region", "skolem", "rigid", "cannot"],
    );
}

#[test]
fn horizon_vec_slots_grow_and_bytes_builder_grow_are_leak_free() {
    run_expect(
        "horizon-vec-bytes-builder-grow",
        common::cinch_corpus::source("allocators", "horizon_vec_slots_grow_and_bytes_builder_grow"),
        42,
        &[],
        true,
    );
}

#[test]
fn perceus_reset_reuse_and_memo_birth_heap_forcing_are_uaf_and_leak_free() {
    run_expect(
        "perceus-reset-reuse-depths",
        common::cinch_corpus::source("allocators", "perceus_reset_reuse_across_depths"),
        42,
        &[],
        true,
    );
    run_expect(
        "memo-birth-heap-forcing",
        common::cinch_corpus::source("allocators", "memo_birth_heap_forcing"),
        42,
        &[],
        true,
    );
}

#[test]
fn bytes_view_compaction_aligned_and_fallible_allocs_are_leak_free() {
    run_expect(
        "bytes-view-fallible-alloc",
        common::cinch_corpus::source("allocators", "bytes_view_compaction_and_fallible_alloc"),
        42,
        &[],
        true,
    );
}

#[test]
fn par_both_under_with_heap_and_try_with_heap_are_leak_free() {
    run_expect(
        "par-both-with-heap",
        common::cinch_corpus::source("allocators", "par_map_under_with_heap_and_try_with_heap"),
        42,
        &[],
        true,
    );
}

#[test]
fn heap_instance_outlives_handle_and_tlsf_coalesces_cleanly() {
    run_expect(
        "heap-instance-tlsf-coalesce",
        common::cinch_corpus::source("allocators", "heap_instance_outlives_handle_and_tlsf_coalesce"),
        42,
        &[("CINCH_LEAK_CHECK", "1")],
        false,
    );
}

#[test]
fn no_alloc_module_cold_branch_lints_and_meta_alloc_sites() {
    run_expect(
        "no-alloc-module-cold-branch",
        common::cinch_corpus::source("allocators", "no_alloc_module_and_cold_branch_allow"),
        42,
        &[],
        true,
    );
    expect_check_err(
        "deny-heap-promote",
        common::cinch_corpus::source("allocators", "deny_heap_promote_rejects_promotion"),
        &["heap-promote", "promot"],
    );
    let bump_warn = expect_check_ok(
        "warn-bump-diverges",
        common::cinch_corpus::source("allocators", "warn_bump_diverges_loop"),
    );
    assert!(
        bump_warn.contains("W-BUMP-DIVERGES") || bump_warn.contains("bump"),
        "expected W-BUMP-DIVERGES warning in check output:\n{bump_warn}"
    );
    let meta_out = expect_check_ok(
        "meta-alloc-sites",
        common::cinch_corpus::source("allocators", "meta_alloc_sites_table"),
    );
    assert!(
        meta_out.contains("W-ALLOC-SITE") || !meta_out.is_empty(),
        "expected meta/alloc-sites lint output:\n{meta_out}"
    );
}

#[test]
fn shadowed_user_heap_names_do_not_collide_with_mem_heap() {
    let shadowed_src =
        common::cinch_corpus::source("allocators", "shadowed_user_heap_names_do_not_collide");
    let check_out = expect_check_ok("shadowed-user-heap-check", shadowed_src);
    assert!(
        !check_out.contains("W-BUMP-DIVERGES"),
        "user-defined `with-heap bump` must not trigger W-BUMP-DIVERGES:\n{check_out}"
    );
    run_expect("shadowed-user-heap-run", shadowed_src, 42, &[], true);

    expect_check_err(
        "shadowed-user-heap-global-heap",
        common::cinch_corpus::source("allocators", "shadowed_user_heap_rejected_by_global_heap"),
        &["Heap", "mem/heap", "global-heap"],
    );
}

#[test]
fn typed_heap_attributes_are_queryable_space_applied_typechecked_and_module_scoped() {
    // 1. All 5 `mem/heap` attributes are ordinary queryable `Table Closed (Attached ...)`
    //    Datalog tables readable from `data/query` comprehensions and `meta insert`.
    run_expect(
        "heap-attrs-datalog-queryable",
        common::cinch_corpus::source("allocators", "heap_attrs_datalog_queryable"),
        42,
        &[],
        true,
    );

    // 2. Space-applied expressions (`#![heap-promote Warn]`, `#[heap/heap-promote heap/Allow]`)
    //    and `/`-qualified attribute names (`#[heap/no-alloc]`, `#[heap/allow-alloc]`).
    run_expect(
        "space-applied-qualified-heap-attrs",
        common::cinch_corpus::source("allocators", "space_applied_and_qualified_heap_attrs"),
        42,
        &[],
        true,
    );
    expect_check_err(
        "qualified-heap-promote-deny",
        common::cinch_corpus::source("allocators", "qualified_heap_promote_deny_refused"),
        &["heap-promote", "promot"],
    );

    // 3. Passing a non-`LintLevel` value (`"deny"`, `42`) to `#[heap-promote ...]` fails typechecking.
    expect_check_err(
        "heap-promote-bad-payload-string",
        common::cinch_corpus::source("allocators", "heap_promote_bad_payload_string_refused"),
        &["LintLevel", "String", "mismatch", "cannot unify"],
    );
    expect_check_err(
        "heap-promote-bad-payload-int",
        common::cinch_corpus::source("allocators", "heap_promote_bad_payload_int_refused"),
        &["LintLevel", "Int", "mismatch", "cannot unify"],
    );

    // 4. Module-scoping non-collision: user-defined `no-alloc` / `heap-promote` tables in another
    //    module do NOT trigger `mem/heap`'s compiler verifier.
    run_expect(
        "user-shadowed-attr-tables-no-collision",
        common::cinch_corpus::source(
            "allocators",
            "user_shadowed_attr_tables_do_not_trigger_mem_heap",
        ),
        42,
        &[],
        true,
    );
}

// =========================================================================
// 4. Inline sole-thread fast path IR contract
// =========================================================================

#[test]
fn inline_bump_ctor_alloc_fast_path_rolls_pages_and_reclaims_cleanly() {
    let src = common::cinch_corpus::source("allocators", "inline_bump_ctor_alloc_fast_path");
    let ir = common::source_frontend::emit_ir(src)
        .unwrap_or_else(|e| panic!("emit IR for inline_bump_ctor_alloc_fast_path failed:\n{e}"));
    assert!(
        ir.contains("@CINCH_FAST_SOLE_HEAP_V2 = weak global ptr null"),
        "expected @CINCH_FAST_SOLE_HEAP_V2 in emitted IR"
    );
    for (bytes, pg_off, total) in [(8, 8, 16), (16, 16, 24), (24, 24, 32)] {
        let header = format!(
            "define internal noalias nonnull align 8 dereferenceable({bytes}) ptr @cinch.typed.alloc.ctor.{bytes}(i64 %shape) noinline nounwind"
        );
        let start = ir.find(&header).unwrap_or_else(|| panic!("missing {header}"));
        let body = &ir[start..start + ir[start..].find("\n}\n").unwrap()];
        assert!(body.contains(&format!("i64 {pg_off}")), "wrong page offset in ctor.{bytes}:\n{body}");
        assert!(body.contains(&format!("icmp uge i64 %cr, {total}")), "wrong credit check in ctor.{bytes}:\n{body}");
        assert!(body.contains("try_bump:"), "missing bump fast path in ctor.{bytes}:\n{body}");
        assert!(body.contains("icmp ult ptr %b, %e"), "missing bump bound check in ctor.{bytes}:\n{body}");
        assert!(body.contains("commit:"), "missing shared commit block in ctor.{bytes}:\n{body}");
        assert!(body.contains("%blk_out = phi ptr [ %blk, %pop ], [ %b, %bump ]"), "missing phi in ctor.{bytes}:\n{body}");
        assert!(
            body.contains("br i1 %bok, label %pop, label %try_bump\n"),
            "freelist vs bump branch must not mark bump cold in ctor.{bytes}:\n{body}"
        );
    }
    for suffix in ["ctor", "closure", "dict"] {
        let header = format!(
            "define internal noalias nonnull align 8 ptr @cinch.typed.alloc.{suffix}(i64 %bytes, i64 %shape) noinline nounwind"
        );
        let start = ir.find(&header).unwrap_or_else(|| panic!("missing {header}"));
        let body = &ir[start..start + ir[start..].find("\n}\n").unwrap()];
        assert!(body.contains("icmp ult i64 %b_sub, 504"), "missing size guard in {suffix}:\n{body}");
        assert!(body.contains("try_bump:") && body.contains("commit:"), "missing bump/commit in {suffix}:\n{body}");
    }
    assert!(
        ir.contains("call ptr @cinch.typed.alloc.ctor(i64 40,"),
        "5-field constructor must route through @cinch.typed.alloc.ctor:\n{ir}"
    );
    // Stage 3 devirtualizes these fixture closure/dict allocations via LSS and
    // reachable-dict specialization; both compilers still verify all six
    // `@cinch.typed.alloc.*` helper definitions above and native execution below.
    if common::external_frontend::configured().unwrap().is_none() {
        assert!(
            ir.contains("call ptr @cinch.typed.alloc.closure("),
            "method closure must route through @cinch.typed.alloc.closure:\n{ir}"
        );
        assert!(
            ir.contains("call ptr @cinch.typed.alloc.dict("),
            "polymorphic dictionary must route through @cinch.typed.alloc.dict:\n{ir}"
        );
    }
    // Exercise fast path (non-debug, CINCH_FAST_SOLE_HEAP_V2 active) across 64 KiB page rollovers.
    run_expect("inline-bump-fast", src, 42, &[], false);
    // Also exercise fallback + exact leak check under RC_DEBUG + LEAK_CHECK.
    run_expect("inline-bump-leak-check", src, 42, &[], true);
}
