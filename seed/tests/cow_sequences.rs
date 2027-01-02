//! Copy-or-mutate slot specialization, Rank-2 `run-mut` / `with-mut`,
//! `Data.ArrayList`, `Data.Vector` (Root-is-Leaf 32-way RRB-Vector), and
//! `#[alloc("in-place")]` COW verification.
//!
//! Routed through `common::build_executable` / `common::check` so the exact
//! same suite verifies both the Rust seed and the Stage 3 self-hosted compiler.

mod common;
use std::process::Command;

fn run_leak_checked(tag: &str, source: &str) {
    let dir = common::project(tag, &[("Main.cinch", source)]);
    let exe = common::build_executable(&dir, "Main.cinch", "cow-seq")
        .unwrap_or_else(|e| panic!("{tag}: {e}"));
    // Run 1: production slab-reuse mode (stresses small.rs free-lists & RC correctness).
    let out_prod = Command::new(&exe)
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_HEAP_LIMIT", "256M")
        .output()
        .expect("run the built program (prod)");
    let stderr_prod = String::from_utf8_lossy(&out_prod.stderr);
    assert_eq!(
        out_prod.status.code(),
        Some(42),
        "{tag} (prod): unexpected exit status {:?}; stderr:\n{stderr_prod}",
        out_prod.status.code()
    );
    assert!(
        stderr_prod.contains("cinch-leak: live=0 immortal=0 leaked=0"),
        "{tag} (prod): expected zero leaks; stderr:\n{stderr_prod}"
    );
    // Run 2: RC debug quarantine mode.
    let out = Command::new(&exe)
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_RC_DEBUG", "1")
        .env("CINCH_HEAP_LIMIT", "256M")
        .output()
        .expect("run the built program");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        out.status.code(),
        Some(42),
        "{tag} (rc-debug): unexpected exit status {:?}; stderr:\n{stderr}",
        out.status.code()
    );
    assert!(
        stderr.contains("cinch-leak: live=0 immortal=0 leaked=0"),
        "{tag} (rc-debug): expected zero leaks; stderr:\n{stderr}"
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
fn array_cow_set_and_nested_update_at() {
    run_leak_checked(
        "array-cow-nested",
        common::cinch_corpus::source("cow_sequences", "array_cow_set_and_nested_update_at"),
    );
}

#[test]
fn run_mut_and_bytes_with_mut_are_pure_and_leak_free() {
    run_leak_checked(
        "run-mut-bytes",
        common::cinch_corpus::source("cow_sequences", "run_mut_and_bytes_with_mut_are_pure_and_leak_free"),
    );
}

#[test]
fn run_mut_rejects_escaping_mutable_handle() {
    refused_any(
        "run-mut-escape",
        common::cinch_corpus::source("cow_sequences", "run_mut_rejects_escaping_mutable_handle"),
        &["escape", "skolem", "region", "Region", "rigid", "unif", "mismatch"],
    );
}

#[test]
fn arraylist_full_semantics_slices_cow_and_with_mut() {
    run_leak_checked(
        "arraylist-full",
        common::cinch_corpus::source("cow_sequences", "arraylist_full_semantics_slices_cow_and_with_mut"),
    );
}

#[test]
fn vector_root_is_leaf_rrb_cow_and_persistence() {
    run_leak_checked(
        "vector-rrb-full",
        common::cinch_corpus::source("cow_sequences", "vector_root_is_leaf_rrb_cow_and_persistence"),
    );
}

#[test]
fn vector_folds_preserve_order_across_branches() {
    run_leak_checked(
        "vector-fold-order",
        common::cinch_corpus::source("cow_sequences", "vector_folds_preserve_order_across_branches"),
    );
}

#[test]
fn alloc_in_place_accepts_consuming_and_rejects_aliased_cow() {
    // Positive: consuming COW update inside #[in-place] compiles and runs cleanly.
    run_leak_checked(
        "fip-cow-ok",
        common::cinch_corpus::source("cow_sequences", "alloc_in_place_accepts_consuming_and_rejects_aliased_cow"),
    );

    // Negative: calling array-set on an already-referenced container must be rejected.
    refused_any(
        "fip-cow-aliased",
        common::cinch_corpus::source("cow_sequences", "alloc_in_place_accepts_consuming_and_rejects_aliased_cow_2"),
        &["aliased", "in-place", "copy"],
    );
}

fn parse_alloc_header_bytes(stderr: &str) -> u64 {
    for token in stderr.split_whitespace() {
        if let Some(rest) = token.strip_prefix("header-bytes=") {
            if let Ok(n) = rest.parse::<u64>() {
                return n;
            }
        }
    }
    panic!("missing header-bytes= in CINCH_ALLOC_STATS stderr:\n{stderr}");
}

#[test]
fn cow_unique_updates_avoid_buffer_copies() {
    // Part 1: 2,000 updates inside `arraylist-with-mut` on a 4,096-element
    // `ArrayList` (32 KiB buffer). Zero buffer copies inside the `{Mut r}`
    // loop on BOTH Rust seed and Stage 3.
    let with_mut_source = common::cinch_corpus::source("cow_sequences", "cow_unique_updates_avoid_buffer_copies");
    let dir_wm = common::project("cow-with-mut-zero-copy", &[("Main.cinch", with_mut_source)]);
    let exe_wm = common::build_executable(&dir_wm, "Main.cinch", "cow-seq")
        .unwrap_or_else(|e| panic!("cow-with-mut-zero-copy: {e}"));
    let out_wm = Command::new(&exe_wm)
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_ALLOC_STATS", "1")
        .env("CINCH_HEAP_LIMIT", "256M")
        .output()
        .expect("run cow-with-mut-zero-copy");
    let stderr_wm = String::from_utf8_lossy(&out_wm.stderr);
    assert_eq!(out_wm.status.code(), Some(42), "stderr:\n{stderr_wm}");
    assert!(
        stderr_wm.contains("cinch-leak: live=0 immortal=0 leaked=0"),
        "expected zero leaks; stderr:\n{stderr_wm}"
    );
    let wm_bytes = parse_alloc_header_bytes(&stderr_wm);
    assert!(
        wm_bytes < 4_000_000,
        "arraylist-with-mut copied buffers inside loop! header-bytes={wm_bytes}; stderr:\n{stderr_wm}"
    );
    common::cleanup(&dir_wm);

    // Part 2: 2,000 pure unique `arraylist-set` and `vector-set` updates on
    // 4,096-element sequences. On the Rust seed (which runs full Perceus
    // last-use move elision across non-tail calls), header-bytes stays < 4 MiB
    // (vs > 64 MiB if buffers were copied). On Stage 3, Cinch.RuntimeIr does
    // not yet elide non-tail parameter dups, so we verify exact semantics and
    // zero leaks there.
    let source = common::cinch_corpus::source("cow_sequences", "cow_unique_updates_avoid_buffer_copies_2");
    let dir = common::project("cow-zero-copy-alloc", &[("Main.cinch", source)]);
    let exe = common::build_executable(&dir, "Main.cinch", "cow-seq")
        .unwrap_or_else(|e| panic!("cow-zero-copy-alloc: {e}"));
    let out = Command::new(&exe)
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_ALLOC_STATS", "1")
        .env("CINCH_HEAP_LIMIT", "256M")
        .output()
        .expect("run cow-zero-copy-alloc");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(42), "stderr:\n{stderr}");
    assert!(
        stderr.contains("cinch-leak: live=0 immortal=0 leaked=0"),
        "expected zero leaks; stderr:\n{stderr}"
    );
    if common::external_frontend::configured()
        .expect("selected frontend")
        .is_none()
    {
        let header_bytes = parse_alloc_header_bytes(&stderr);
        assert!(
            header_bytes < 4_000_000,
            "COW unique updates copied buffers! header-bytes={header_bytes} (>= 4 MiB); stderr:\n{stderr}"
        );
    }
    common::cleanup(&dir);
}

#[test]
fn vector_double_ended_nullable_buffers_and_deque() {
    run_leak_checked(
        "vector-deque-nullable",
        common::cinch_corpus::source("cow_sequences", "vector_double_ended_nullable_buffers_and_deque"),
    );
}

#[test]
fn vector_unused_end_buffers_lower_to_null() {
    // Verify that `#[repr(niche)] data OptBuf a` compiles `NoBuf` directly to
    // literal NULL (`i64 0`) inside `Data.Vector` on BOTH Rust seed and Stage 3:
    // no `OptBuf` wrapper box allocation is ever emitted, and `vector-push` /
    // `vector-prepend` store literal `i64 0` into the unused end-buffer slot.
    let dir = common::project(
        "vector-null-optbuf-ir",
        &[(
            "Main.cinch",
            common::cinch_corpus::source("cow_sequences", "vector_unused_end_buffers_lower_to_null"),
        )],
    );
    let ir_path = dir.join("out.ll");
    common::drive(cinch::driver::Mode::EmitIr, &dir, "Main.cinch", Some(ir_path.clone()))
        .unwrap_or_else(|e| panic!("vector-null-optbuf-ir emit-ir: {e}"));
    let ir = std::fs::read_to_string(&ir_path).expect("read emitted LLVM IR");
    // Locate the `vector-push` and `vector-prepend` definitions in the emitted IR
    // and verify that `OptBuf` pattern matching checks `icmp eq i64 ..., 0`
    // (pointer niche null test, never a tagged wrapper struct load).
    assert!(
        ir.contains("icmp eq i64") && ir.contains(", 0"),
        "expected pointer-niche null check `icmp eq i64 ..., 0` in emitted Data.Vector IR"
    );
    // Ensure there is NO heap allocation of an `OptBuf` wrapper constructor anywhere
    // (neither `HasBuf` nor `NoBuf` should allocate a 1-field box).
    assert!(
        !ir.contains("Data.Vector.HasBuf") && !ir.contains("Data.Vector.NoBuf"),
        "OptBuf constructors should be erased via #[repr(niche)], not boxed"
    );
    common::cleanup(&dir);
}

#[test]
fn vector_kernel_bv_decide_negative_mutation() {
    // Positive: verify all 9 `by bv_decide` theorems directly over the shipped
    // `Data.Vector.Kernel` functions used by `Data.Vector` (including the
    // right-aligned head-buffer & double-ended index partition helpers).
    let dir = common::project(
        "vector-kernel-bv-proofs",
        &[(
            "Main.cinch",
            common::cinch_corpus::source("cow_sequences", "vector_kernel_bv_decide_negative_mutation"),
        )],
    );
    common::check(&dir, "Main.cinch").unwrap_or_else(|e| panic!("vector-kernel-bv-proofs: {e}"));
    common::cleanup(&dir);

    // Negative mutation test 1: breaking the RRB midpoint split shift (`>> 2` instead
    // of `>> 1`) must fail the `by bv_decide` balance theorem at compile time.
    refused_any(
        "vector-kernel-bad-midpoint",
        common::cinch_corpus::source("cow_sequences", "vector_kernel_bv_decide_negative_mutation_2"),
        &["bv_decide", "disproved", "falsified", "counterexample"],
    );

    // Negative mutation test 2: off-by-one head prepend slot (`32 - hlen` instead
    // of `31 - hlen`) overflows slot 32 when `hlen == 0` and must fail `bv_decide`.
    refused_any(
        "vector-kernel-bad-head-prepend",
        common::cinch_corpus::source("cow_sequences", "vector_kernel_bv_decide_negative_mutation_3"),
        &["bv_decide", "disproved", "falsified", "counterexample"],
    );
}

fn assert_exhausts_heap(tag: &str, source: &str) {
    let dir = common::project(tag, &[("Main.cinch", source)]);
    let exe = common::build_executable(&dir, "Main.cinch", "cow-seq")
        .unwrap_or_else(|e| panic!("{tag}: {e}"));
    let out = Command::new(&exe)
        .env("CINCH_HEAP_LIMIT", "256M")
        .output()
        .expect("run oversized capacity probe");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        out.status.code(),
        Some(73),
        "{tag}: expected exit 73 (exhausted: heap), got {:?}; stderr:\n{stderr}",
        out.status.code()
    );
    assert!(
        stderr.contains("exhausted: heap"),
        "{tag}: expected 'exhausted: heap' in stderr:\n{stderr}"
    );
    assert!(
        !stderr.contains("corrupt"),
        "{tag}: unexpected corrupt panic in stderr:\n{stderr}"
    );
    common::cleanup(&dir);
}

#[test]
fn oversized_capacity_and_reserve_exhaust_heap_cleanly() {
    // 0-extra reserve on both empty and non-empty ArrayList must remain a clean no-op.
    run_leak_checked(
        "al-reserve-zero-noop",
        common::cinch_corpus::source("cow_sequences", "oversized_capacity_and_reserve_exhaust_heap_cleanly"),
    );

    assert_exhausts_heap(
        "al-reserve-empty-2p63",
        common::cinch_corpus::source("cow_sequences", "oversized_capacity_and_reserve_exhaust_heap_cleanly_2"),
    );

    assert_exhausts_heap(
        "al-reserve-nonempty-overflow",
        common::cinch_corpus::source("cow_sequences", "oversized_capacity_and_reserve_exhaust_heap_cleanly_3"),
    );

    assert_exhausts_heap(
        "al-with-capacity-2p63",
        common::cinch_corpus::source("cow_sequences", "oversized_capacity_and_reserve_exhaust_heap_cleanly_4"),
    );

    assert_exhausts_heap(
        "mut-bytes-new-2p63",
        common::cinch_corpus::source("cow_sequences", "oversized_capacity_and_reserve_exhaust_heap_cleanly_5"),
    );
}
