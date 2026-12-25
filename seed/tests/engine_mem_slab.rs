//! Integration tests for Wave 1 `Engine.Mem.Slab` and `Engine.Mem.Arena`:
//!
//!   1. Stdlib package manifest registration (`packages/stdlib/package.toml`).
//!   2. Native leak-checked (`CINCH_RC_DEBUG=1 CINCH_LEAK_CHECK=1`, `leaked=0`)
//!      execution of `RawSlab`, typed `Slab r a`, and `BumpArena` covering
//!      alloc/free/ABA rejection/double-free rejection/alignment/mark/rewind/reset,
//!      plus `engine-thread-alloc-count () == 0` and
//!      `engine-thread-atomic-rc-count () == 0` across 50,000 `RawSlab`
//!      alloc+free cycles and 50,000 `BumpArena` alloc+reset cycles.
//!
//! Routed through `common::project` and `common::build_executable` so the exact
//! same suite runs against both the Rust seed and the Stage 3 self-hosted compiler.

mod common;

use cinch::driver::Package;
use std::process::Command;

const PRIM_ATOMIC: &str = include_str!("../../packages/stdlib/prim/atomic.cinch");
const ENGINE_TYPES: &str = include_str!("../../packages/stdlib/engine/types.cinch");
const MUT_ARRAY: &str = include_str!("../../packages/stdlib/data/mutable/array.cinch");
const MUT_VAR: &str = include_str!("../../packages/stdlib/data/mutable/var.cinch");
const ENGINE_MEM_SLAB: &str = include_str!("../../packages/stdlib/engine/mem/slab.cinch");
const ENGINE_MEM_ARENA: &str = include_str!("../../packages/stdlib/engine/mem/arena.cinch");
const STDLIB_PKG: &str = include_str!("../../packages/stdlib/package.toml");

fn project_with_mem_slab(tag: &str, main_src: &str) -> std::path::PathBuf {
    common::project(
        tag,
        &[
            ("prim/atomic.cinch", PRIM_ATOMIC),
            ("engine/types.cinch", ENGINE_TYPES),
            ("data/mutable/array.cinch", MUT_ARRAY),
            ("data/mutable/var.cinch", MUT_VAR),
            ("engine/mem/slab.cinch", ENGINE_MEM_SLAB),
            ("engine/mem/arena.cinch", ENGINE_MEM_ARENA),
            ("Main.cinch", main_src),
        ],
    )
}

fn run_leak_checked(tag: &str, dir: &std::path::Path, expected: i32) {
    let exe = common::build_executable(dir, "Main.cinch", "engine-mem-slab-test")
        .unwrap_or_else(|e| panic!("{tag}: build failed: {e}"));
    let out = Command::new(&exe)
        .env("CINCH_RC_DEBUG", "1")
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_HEAP_LIMIT", "64M")
        .output()
        .expect("run built binary");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(expected),
        "{tag}: expected exit {expected}, got {:?};\nstdout:\n{stdout}\nstderr:\n{stderr}",
        out.status.code()
    );
    assert!(
        stderr.contains("cinch-leak: live=0 immortal=0 leaked=0"),
        "{tag}: expected clean leak report; stderr:\n{stderr}"
    );
}

#[test]
fn engine_mem_modules_registered_in_stdlib_package_manifest() {
    let pkg = Package::parse(STDLIB_PKG).expect("parse packages/stdlib/package.toml");
    for (name, path) in [
        ("Engine.Mem.Slab", "Engine/Mem/Slab.cinch"),
        ("Engine.Mem.Arena", "Engine/Mem/Arena.cinch"),
    ] {
        let entry = pkg
            .modules
            .iter()
            .find(|m| m.name == name)
            .unwrap_or_else(|| panic!("{name} missing from packages/stdlib/package.toml modules"));
        assert_eq!(entry.path, path);
    }
}

#[test]
fn raw_slab_typed_slab_bump_arena_functional_and_zero_alloc_hot_loops() {
    let main_src = common::cinch_corpus::source("engine_mem_slab", "raw_slab_typed_slab_bump_arena_functional_and_zero_alloc_hot_loops");

    let dir = project_with_mem_slab("engine-mem-slab-runtime", main_src);
    common::check(&dir, "Main.cinch").expect("Engine.Mem.Slab + Engine.Mem.Arena check");
    run_leak_checked("engine-mem-slab-runtime", &dir, 0);
    common::cleanup(&dir);
}
