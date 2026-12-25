//! Cross-target Linux x86_64/aarch64 LLVM IR + `clang -O2 -c` assembly, and
//! live host-OS DMA ring/SQE/CQE/cmsg/BPF bytecode tests for
//! `Engine.Reactor.Linux`.
//!
//! Routed through `common::project`, `common::drive_with_profile`, and
//! `common::build_executable` so the exact same suite runs against both the
//! Rust seed and Stage 3 compiler.

mod common;

use cinch::check::StageMode;
use cinch::core::TargetProfile;
use cinch::driver::{target_profile, DriverOptions, Mode, Package};
use std::process::Command;

const STDLIB_PKG: &str = include_str!("../../packages/stdlib/package.toml");
const ENGINE_REACTOR_LINUX: &str = include_str!("../../packages/stdlib/engine/reactor/linux.cinch");
const ENGINE_MEM_DMA: &str = include_str!("../../packages/stdlib/engine/mem/dma-pool.cinch");
const ENGINE_TYPES: &str = include_str!("../../packages/stdlib/engine/types.cinch");
const PRIM_ATOMIC: &str = include_str!("../../packages/stdlib/prim/atomic.cinch");
const PRIM_SYS_IO_LINUX: &str = include_str!("../../packages/stdlib/prim/sys/io/linux.cinch");

fn profile_for(triple: &str) -> TargetProfile {
    target_profile(&DriverOptions {
        target: Some(triple.to_string()),
        ..DriverOptions::default()
    })
    .unwrap_or_else(|e| panic!("target profile {triple}: {e}"))
}

fn run_leak_checked(tag: &str, files: &[(&str, &str)], expected_code: i32) {
    let dir = common::project(tag, files);
    let exe = common::build_executable(&dir, "Main.cinch", &format!("reactor-linux-{tag}"))
        .unwrap_or_else(|e| panic!("{tag}: build failed:\n{e}"));
    let out = Command::new(&exe)
        .env("CINCH_RC_DEBUG", "1")
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_HEAP_LIMIT", "64M")
        .output()
        .expect("run built binary");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let stdout = String::from_utf8_lossy(&out.stdout);
    common::cleanup(&dir);

    assert_eq!(
        out.status.code(),
        Some(expected_code),
        "{tag}: expected exit {expected_code}, got {:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
        out.status.code()
    );
    assert!(
        stderr.contains("cinch-leak: live=0 immortal=0 leaked=0"),
        "{tag}: expected clean leak check (`leaked=0`), got stderr:\n{stderr}"
    );
}

// =========================================================================
// 1. Stdlib package manifest registration
// =========================================================================

#[test]
fn engine_reactor_linux_registered_in_stdlib_manifest() {
    let pkg = Package::parse(STDLIB_PKG).expect("parse packages/stdlib/package.toml");
    let entry = pkg
        .modules
        .iter()
        .find(|m| m.name == "engine/reactor/linux")
        .expect("engine/reactor/linux missing from packages/stdlib/package.toml modules");
    assert_eq!(entry.path, "engine/reactor/linux.cinch");

    // Verify direct stdlib resolution through packages/stdlib/package.toml (without copying modules).
    let dir = common::project(
        "reactor-linux-stdlib-resolve",
        &[(
            "Main.cinch",
            common::cinch_corpus::source("engine_reactor_linux", "engine_reactor_linux_registered_in_stdlib_manifest"),
        )],
    );
    let code = common::drive_with_profile(
        Mode::Run,
        StageMode::Refresh,
        &dir,
        "Main.cinch",
        None,
        &TargetProfile::native(),
    )
    .expect("direct stdlib import of Engine.Reactor.Linux must pass");
    common::cleanup(&dir);
    assert_eq!(code, 0);
}

// =========================================================================
// 2. Cross-target check + LLVM IR emission + `clang -O2 -c` assembly for
//    BOTH `x86_64-unknown-linux-gnu` AND `aarch64-unknown-linux-gnu`
// =========================================================================

#[test]
fn cross_target_linux_x86_64_and_aarch64_emit_ir_and_assemble_o2() {
    let linux_main = common::cinch_corpus::source("engine_reactor_linux", "cross_target_linux_x86_64_and_aarch64_emit_ir_and_assemble_o2");

    let clang = std::env::var("CINCH_CLANG").unwrap_or_else(|_| "clang".to_string());

    for (triple, expected_asm, expected_setup_nr, expected_enter_nr, expected_reg_nr) in [
        (
            "x86_64-unknown-linux-gnu",
            "syscall",
            "mov rax, 425",
            "mov rax, 426",
            "mov rax, 427",
        ),
        (
            "aarch64-unknown-linux-gnu",
            "svc #0",
            "mov x8, #425",
            "mov x8, #426",
            "mov x8, #427",
        ),
    ] {
        let lp = profile_for(triple);
        let dir = common::project(
            &format!("reactor-linux-emit-{triple}"),
            &[
                ("prim/atomic.cinch", PRIM_ATOMIC),
                ("prim/sys/io/linux.cinch", PRIM_SYS_IO_LINUX),
                ("engine/types.cinch", ENGINE_TYPES),
                ("engine/mem/dma-pool.cinch", ENGINE_MEM_DMA),
                ("engine/reactor/linux.cinch", ENGINE_REACTOR_LINUX),
                ("Main.cinch", linux_main),
            ],
        );

        let ll = dir.join("reactor_linux.ll");
        common::drive_with_profile(
            Mode::EmitIr,
            StageMode::Refresh,
            &dir,
            "Main.cinch",
            Some(ll.clone()),
            &lp,
        )
        .unwrap_or_else(|e| panic!("{triple}: EmitIr failed:\n{e}"));

        let ir = std::fs::read_to_string(&ll).expect("read emitted LLVM IR");
        assert!(ir.contains(expected_asm), "{triple}: IR missing `{expected_asm}`");
        assert!(ir.contains(expected_setup_nr), "{triple}: IR missing `{expected_setup_nr}`");
        assert!(ir.contains(expected_enter_nr), "{triple}: IR missing `{expected_enter_nr}`");
        assert!(ir.contains(expected_reg_nr), "{triple}: IR missing `{expected_reg_nr}`");

        let obj = dir.join("reactor_linux.o");
        let asm = Command::new(&clang)
            .arg("-O2")
            .arg("-c")
            .arg(format!("--target={triple}"))
            .arg(&ll)
            .arg("-o")
            .arg(&obj)
            .output()
            .expect("run clang -O2 -c");
        assert!(
            asm.status.success(),
            "{triple}: clang -O2 -c failed:\n{}",
            String::from_utf8_lossy(&asm.stderr)
        );
        let obj_size = std::fs::metadata(&obj).expect("stat .o").len();
        assert!(obj_size > 1000, "{triple}: expected non-empty object file, got {obj_size} bytes");
        eprintln!("[Linux cross-assemble] target={triple} opt=-O2 obj_bytes={obj_size} PASS");

        common::cleanup(&dir);
    }
}

// =========================================================================
// 3. Live host-OS DMA verification:
//    - Exact 64B SQE & 16B CQE byte layouts (`linux-write-sqe-slot` / `linux-read-cqe-slot`)
//    - All 14 SQE prep builders + generic `linux-reactor-submit-sqe` + ring wraparound + reap
//    - UDP GSO (`UDP_SEGMENT`), `SO_TXTIME`, `UDP_GRO` cmsg + `msghdr` + `sockaddr_in` + `timespec`
//    - `linux-build-quic-cid-bpf` bytecode verification + classic BPF VM simulation
//    - Zero-alloc steady-state loop (`allocs=0`, `atomic_rc=0`) + `leaked=0`
// =========================================================================

#[test]
fn native_host_sqe_cqe_cmsg_bpf_and_zero_alloc_ring_verification() {
    let main_src = common::cinch_corpus::source("engine_reactor_linux", "native_host_sqe_cqe_cmsg_bpf_and_zero_alloc_ring_verification");

    run_leak_checked(
        "host-dma-sqe-cqe-bpf",
        &[
            ("prim/atomic.cinch", PRIM_ATOMIC),
            ("prim/sys/io/linux.cinch", PRIM_SYS_IO_LINUX),
            ("engine/types.cinch", ENGINE_TYPES),
            ("engine/mem/dma-pool.cinch", ENGINE_MEM_DMA),
            ("engine/reactor/linux.cinch", ENGINE_REACTOR_LINUX),
            ("Main.cinch", main_src),
        ],
        0,
    );
}
