//! Integration tests for the self-hosted Cinch Stage 4 SoA slabs (`IrSlab`,
//! `CodeSlab`) and direct AArch64 instruction encoder (`compiler/cinch/stage4/`).
//!
//! Routed through `common::build_executable` so the exact same suite runs
//! against both the Rust seed and the Stage 3 self-hosted compiler via
//! `tooling/run-stage-targets.sh --compiler ... stage4_soa`.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("seed parent is repo root")
        .to_path_buf()
}

fn copy_compiler_module(root: &Path, dst_dir: &Path, rel: &str) {
    let src = root.join("compiler").join(rel);
    let dst = dst_dir.join(rel);
    if let Some(parent) = dst.parent() {
        std::fs::create_dir_all(parent).expect("create module subdir");
    }
    std::fs::copy(&src, &dst)
        .unwrap_or_else(|e| panic!("copy {} -> {}: {e}", src.display(), dst.display()));
}

#[test]
fn self_hosted_stage4_ir_slab_and_aarch64_encoder_zero_leaks() {
    let root = repo_root();
    let dir = std::env::temp_dir().join(format!("cinch-stage4-soa-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp test dir");

    // Copy the actual shipped self-hosted SoA + Stage 4 modules directly!
    for rel in [
        "cinch/soa/index.cinch",
        "cinch/soa/storable.cinch",
        "cinch/stage4/slab.cinch",
        "cinch/stage4/aarch64.cinch",
    ] {
        copy_compiler_module(&root, &dir, rel);
    }

    let main_src = common::cinch_corpus::source("stage4_soa", "self_hosted_stage4_ir_slab_and_aarch64_encoder_zero_leaks");
    std::fs::write(dir.join("Main.cinch"), main_src).expect("write Main.cinch");

    let exe = common::build_executable(&dir, "Main.cinch", "stage4_app")
        .unwrap_or_else(|e| panic!("stage4_soa build failed:\n{e}"));
    let out = Command::new(&exe)
        .env("CINCH_RC_DEBUG", "1")
        .env("CINCH_LEAK_CHECK", "1")
        .output()
        .expect("run stage4_app");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("leaked=0") || !stderr.contains("leaked="),
        "stage4_soa: expected zero leaks, got stderr:\n{stderr}"
    );
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(out.status.code(), Some(0), "stage4_soa program must exit 0");
}

#[test]
fn self_hosted_stage4_x86_64_and_elf64_builder_zero_leaks() {
    let root = repo_root();
    let dir = std::env::temp_dir().join(format!("cinch-stage4-linux-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp test dir");

    for rel in [
        "cinch/soa/index.cinch",
        "cinch/soa/storable.cinch",
        "cinch/stage4/slab.cinch",
        "cinch/stage4/x86_64.cinch",
        "cinch/stage4/elf.cinch",
    ] {
        copy_compiler_module(&root, &dir, rel);
    }

    let main_src = common::cinch_corpus::source("stage4_soa", "self_hosted_stage4_x86_64_and_elf64_builder_zero_leaks");
    std::fs::write(dir.join("Main.cinch"), main_src).expect("write Main.cinch");

    let exe = common::build_executable(&dir, "Main.cinch", "stage4_linux_app")
        .unwrap_or_else(|e| panic!("stage4_soa linux build failed:\n{e}"));
    let out = Command::new(&exe)
        .env("CINCH_RC_DEBUG", "1")
        .env("CINCH_LEAK_CHECK", "1")
        .output()
        .expect("run stage4_linux_app");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("leaked=0") || !stderr.contains("leaked="),
        "stage4_soa linux: expected zero leaks, got stderr:\n{stderr}"
    );
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(out.status.code(), Some(0), "stage4_linux_app must exit 0");
}

#[test]
fn self_hosted_stage4_full_pipeline_all_6_pillars_zero_leaks() {
    let root = repo_root();
    let dir = std::env::temp_dir().join(format!("cinch-stage4-all6-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp test dir");

    for rel in [
        "cinch/soa/index.cinch",
        "cinch/soa/storable.cinch",
        "cinch/stage4/slab.cinch",
        "cinch/stage4/classes.cinch",
        "cinch/stage4/effects.cinch",
        "cinch/stage4/match_spec.cinch",
        "cinch/stage4/verify.cinch",
        "cinch/stage4/bv_dag.cinch",
        "cinch/stage4/rewrite.cinch",
        "cinch/stage4/aarch64.cinch",
        "cinch/stage4/x86_64.cinch",
        "cinch/stage4/macho.cinch",
        "cinch/stage4/elf.cinch",
        "cinch/stage4/pipeline.cinch",
    ] {
        copy_compiler_module(&root, &dir, rel);
    }

    let main_src = common::cinch_corpus::source("stage4_soa", "self_hosted_stage4_full_pipeline_all_6_pillars_zero_leaks");
    std::fs::write(dir.join("Main.cinch"), main_src).expect("write Main.cinch");

    let exe = common::build_executable(&dir, "Main.cinch", "stage4_all6_app")
        .unwrap_or_else(|e| panic!("stage4_soa all6 build failed:\n{e}"));
    let out = Command::new(&exe)
        .env("CINCH_RC_DEBUG", "1")
        .env("CINCH_LEAK_CHECK", "1")
        .output()
        .expect("run stage4_all6_app");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("leaked=0") || !stderr.contains("leaked="),
        "stage4_all6_app: expected zero leaks, got stderr:\n{stderr}"
    );
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(out.status.code(), Some(0), "stage4_all6_app must exit 0");
}

#[test]
fn shared_index_conversions_preserve_signed_range_and_overflow_results() {
    let source = common::cinch_corpus::source("stage4_soa", "index_range");
    let dir = common::project("soa_index_range", &[("Main.cinch", source)]);
    copy_compiler_module(&repo_root(), &dir, "cinch/soa/index.cinch");
    assert_eq!(common::run(&dir, "Main.cinch"), 42);
    common::cleanup(&dir);
}

#[test]
fn self_hosted_stage4_linear_phys_slab_blocks_and_perceus_rc_zero_leaks() {
    let root = repo_root();
    let dir =
        std::env::temp_dir().join(format!("cinch-stage4-phys-slab-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp test dir");

    for rel in [
        "cinch/soa/index.cinch",
        "cinch/soa/storable.cinch",
        "cinch/stage4/slab.cinch",
        "cinch/stage4/verify.cinch",
        "cinch/stage4/rewrite.cinch",
    ] {
        copy_compiler_module(&root, &dir, rel);
    }

    let main_src =
        common::cinch_corpus::source("stage4_soa", "linear_phys_slab_blocks_and_perceus_rc");
    std::fs::write(dir.join("Main.cinch"), main_src).expect("write Main.cinch");

    let exe = common::build_executable(&dir, "Main.cinch", "stage4_phys_slab_app")
        .unwrap_or_else(|e| panic!("stage4_soa phys_slab build failed:\n{e}"));
    let out = Command::new(&exe)
        .env("CINCH_RC_DEBUG", "1")
        .env("CINCH_LEAK_CHECK", "1")
        .output()
        .expect("run stage4_phys_slab_app");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("leaked=0") || !stderr.contains("leaked="),
        "stage4_phys_slab_app: expected zero leaks, got stderr:\n{stderr}"
    );
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(out.status.code(), Some(0), "stage4_phys_slab_app must exit 0");
}

#[test]
fn self_hosted_phase4_anf_opt_cqc3_and_cpk_writer_zero_leaks() {
    let root = repo_root();
    let dir = std::env::temp_dir().join(format!("cinch-phase4-soa-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp test dir");

    for rel in [
        "cinch/soa/index.cinch",
        "cinch/soa/storable.cinch",
        "cinch/soa/type-id.cinch",
        "cinch/soa/sym-pool.cinch",
        "cinch/soa/table.cinch",
        "cinch/anf/slab.cinch",
        "cinch/anf/opt.cinch",
        "cinch/anf/local-uses.cinch",
        "cinch/packed-body.cinch",
        "cinch/document.cinch",
        "cinch/package-write.cinch",
        "cinch/lowering-scope.cinch",
        "cinch/query/types.cinch",
        "cinch/query/codec.cinch",
    ] {
        copy_compiler_module(&root, &dir, rel);
    }

    let main_src =
        common::cinch_corpus::source("stage4_soa", "phase4_anf_opt_cqc3_cpk_zero_leaks");
    std::fs::write(dir.join("Main.cinch"), main_src).expect("write Main.cinch");

    let exe = common::build_executable(&dir, "Main.cinch", "phase4_soa_app")
        .unwrap_or_else(|e| panic!("phase4_soa build failed:\n{e}"));
    let out = Command::new(&exe)
        .env("CINCH_RC_DEBUG", "1")
        .env("CINCH_LEAK_CHECK", "1")
        .output()
        .expect("run phase4_soa_app");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("leaked=0") || !stderr.contains("leaked="),
        "phase4_soa_app: expected zero leaks, got stderr:\n{stderr}"
    );
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(out.status.code(), Some(0), "phase4_soa_app must exit 0");
}

#[test]
fn column_builder_is_consumed_by_freeze() {
    let source = common::cinch_corpus::source("stage4_soa", "reuse_after_freeze");
    let dir = common::project("column_reuse", &[("Main.cinch", source)]);
    let error = common::check(&dir, "Main.cinch").expect_err("reused a frozen builder");
    assert!(error.contains("exactly once") || error.contains("multiplicity %1"), "{error}");
    common::cleanup(&dir);
}

fn check_column_allocations(name: &str, budget: u64) {
    let source = common::cinch_corpus::source("stage4_soa", name);
    let dir = common::project(name, &[("Main.cinch", source)]);
    let exe = common::build_executable(&dir, "Main.cinch", name).unwrap();
    let out = Command::new(exe)
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_ALLOC_STATS", "1")
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(42), "{stderr}");
    assert!(stderr.contains("leaked=0"), "{stderr}");
    if common::external_frontend::configured().unwrap().is_some() {
        let bytes = stderr
            .lines()
            .find(|line| line.starts_with("cinch-alloc:"))
            .and_then(|line| line.split_whitespace().find_map(|s| s.strip_prefix("bytes=")))
            .and_then(|s| s.parse::<u64>().ok())
            .expect("missing allocation count");
        assert!(bytes < budget, "{name} copied on append: {stderr}");
    }
    common::cleanup(&dir);
}

#[test]
fn column_growth_preserves_rows_and_persistent_snapshots() {
    // Copying even just the live prefix on 4096 U64 pushes costs 64 MiB.
    check_column_allocations("column_growth", 16 * 1024 * 1024);
}

#[test]
fn type_builder_preserves_ids_and_heads_across_growth_and_publication() {
    // Copying the live rows and heads on 2048 pushes costs at least 40 MiB.
    // Leave room for hash buckets, boxes and dictionary dispatch.
    check_column_allocations("type_builder", 32 * 1024 * 1024);
}

#[test]
fn anf_extra_ranges_preserve_nested_arguments_after_growth() {
    let source = common::cinch_corpus::source("stage4_soa", "extra_growth");
    let dir = common::project("extra_growth", &[("Main.cinch", source)]);
    let exe = common::build_executable(&dir, "Main.cinch", "extra_growth").unwrap();
    let output = Command::new(exe)
        .env("CINCH_LEAK_CHECK", "1")
        .output()
        .expect("run extra_growth");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(42), "{stderr}");
    assert!(stderr.contains("leaked=0"), "{stderr}");
    common::cleanup(&dir);
}

#[test]
fn packed_callers_preserve_order_and_filter_repeated_edges() {
    let source = common::cinch_corpus::source("stage4_soa", "packed_callers");
    let dir = common::project("packed_callers", &[("Main.cinch", source)]);
    let exe = common::build_executable(&dir, "Main.cinch", "packed_callers").unwrap();
    let output = Command::new(exe)
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_RC_DEBUG", "1")
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(42), "{stderr}");
    assert!(stderr.contains("leaked=0"), "{stderr}");
    common::cleanup(&dir);
}
