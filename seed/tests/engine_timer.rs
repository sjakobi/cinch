//! Integration tests for `Engine.Timer` (4-level hierarchical hashed timer wheel
//! + `CoarseClockCache` RFC 9110 date formatter).
//!
//! Routed through `common::project` / `common::build_executable` so the exact same suite runs against both the
//! Rust seed and the Stage 3 self-hosted compiler.

mod common;

use cinch::driver::Package;
use std::process::Command;

const ENGINE_TYPES: &str = include_str!("../../packages/stdlib/engine/types.cinch");
const PRIM_ATOMIC: &str = include_str!("../../packages/stdlib/prim/atomic.cinch");
const ENGINE_TIMER: &str = include_str!("../../packages/stdlib/engine/timer.cinch");
const DATA_FINITE: &str = include_str!("../../packages/stdlib/data/finite.cinch");
const EFFECT_TEST_PROPERTY: &str = include_str!("../../packages/stdlib/effect/test/property.cinch");
const STDLIB_PKG: &str = include_str!("../../packages/stdlib/package.toml");

fn project_with_timer(tag: &str, main_src: &str) -> std::path::PathBuf {
    common::project(
        tag,
        &[
            ("prim/atomic.cinch", PRIM_ATOMIC),
            ("engine/types.cinch", ENGINE_TYPES),
            ("engine/timer.cinch", ENGINE_TIMER),
            ("data/finite.cinch", DATA_FINITE),
            ("effect/test/property.cinch", EFFECT_TEST_PROPERTY),
            ("Main.cinch", main_src),
        ],
    )
}

fn run_leak_checked(tag: &str, src: &str, expected: i32) {
    let dir = project_with_timer(tag, src);
    let exe = common::build_executable(&dir, "Main.cinch", "engine-timer-test")
        .unwrap_or_else(|e| panic!("{tag}: build failed: {e}"));
    let out = Command::new(&exe)
        .env("CINCH_RC_DEBUG", "1")
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_HEAP_LIMIT", "128M")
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
    common::cleanup(&dir);
}

#[test]
fn engine_timer_registered_in_stdlib_package_manifest() {
    let pkg = Package::parse(STDLIB_PKG).expect("parse packages/stdlib/package.toml");
    let entry = pkg
        .modules
        .iter()
        .find(|m| m.name == "engine/timer")
        .expect("engine/timer listed in packages/stdlib/package.toml modules");
    assert_eq!(entry.path, "engine/timer.cinch");
}

#[test]
fn engine_timer_property_differential_1000_traces() {
    let src = common::cinch_corpus::source("engine_timer", "engine_timer_property_differential_1000_traces");

    run_leak_checked("engine-timer-prop-1024", src, 0);
}

#[test]
fn engine_timer_cascades_coarse_clock_and_zero_alloc_hot_loop() {
    let src = common::cinch_corpus::source("engine_timer", "engine_timer_cascades_coarse_clock_and_zero_alloc_hot_loop");

    run_leak_checked("engine-timer-runtime-50k", src, 0);
}
