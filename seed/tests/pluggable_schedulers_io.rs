//! End-to-end integration tests for pluggable schedulers, `!Share` unscheduled
//! fibers (`prim/fiber`), universal `Waker`, M:N `EPOLLET` readiness reactor,
//! cancel-safe `io_uring`/pool async FS, `LoweringWhole` runtime-latch DCE,
//! formal kernels/specs (`CINCH_MODEL_FAIL_ON_CAPPED=1`), and pure-Cinch
//! custom runtimes (`engine/scheduler/local`, `engine/sim/runtime`).
//!
//! All Cinch programs live in `seed/tests/cinch/pluggable_schedulers_io/` and
//! run through `common::source_frontend` / `common::build` /
//! `common::compiler_executable` so both Seed and Stage 3 execute identically.

mod common;

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

fn build_case(tag: &str, case: &str, subs: &[(&str, &str)]) -> (std::path::PathBuf, std::path::PathBuf) {
    let raw = common::cinch_corpus::source("pluggable_schedulers_io", case);
    let mut rendered = raw.to_string();
    for (k, v) in subs {
        rendered = rendered.replace(k, v);
    }
    let dir = common::project(tag, &[("Main.cinch", &rendered)]);
    let exe = common::build(&dir, "Main.cinch", "prog")
        .unwrap_or_else(|e| panic!("{tag}: build failed:\n{e}"));
    (dir, exe)
}

fn run_checked(exe: &std::path::Path, envs: &[(&str, &str)]) -> (i32, String, String) {
    let mut cmd = Command::new(exe);
    cmd.env("CINCH_RC_DEBUG", "1")
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_HEAP_LIMIT", "128M");
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let out = cmd.output().expect("execute compiled program");
    let code = out.status.code().unwrap_or(-1);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    (code, stdout, stderr)
}

fn expect_refused(case: &str, needles: &[&str]) {
    let src = common::cinch_corpus::source("pluggable_schedulers_io", case);
    match common::source_frontend::check_sources(src, case) {
        Ok(()) => panic!("{case}: expected refusal matching {needles:?}, but checked cleanly"),
        Err(err) => assert!(
            needles.iter().any(|n| err.contains(n)),
            "{case}: error did not contain any of {needles:?}:\n{err}"
        ),
    }
}

#[test]
fn verified_waker_poll_and_uring_slot_kernels_pass_and_run() {
    let (dir, exe) = build_case("psio_kernels", "proofs_and_kernels", &[]);
    let (code, stdout, stderr) = run_checked(&exe, &[]);
    assert_eq!(code, 0, "stdout={stdout}\nstderr={stderr}");
    common::cleanup(&dir);
}

#[test]
fn negative_mutation_waker_arm_rejected() {
    expect_refused("mut_waker_arm", &["bv_decide", "counterexample", "SAT", "falsif", "proof"]);
}

#[test]
fn negative_mutation_slot_generation_rejected() {
    expect_refused("mut_slot_gen", &["bv_decide", "counterexample", "SAT", "falsif", "proof"]);
}

#[test]
fn negative_mutation_uring_detach_rejected() {
    expect_refused("mut_uring_detach", &["bv_decide", "counterexample", "SAT", "falsif", "proof"]);
}

#[test]
fn direct_mode_fs_roundtrip_and_zero_leak() {
    let tmp = std::env::temp_dir().join(format!("cinch_direct_fs_{}.txt", std::process::id()));
    let tmp_s = tmp.display().to_string();
    let (dir, exe) = build_case("psio_direct_fs", "direct_fs_roundtrip", &[("__TMP_FILE__", &tmp_s)]);
    let (code, stdout, stderr) = run_checked(&exe, &[]);
    let _ = std::fs::remove_file(&tmp);
    assert_eq!(code, 0, "stdout={stdout}\nstderr={stderr}");
    common::cleanup(&dir);
}

fn ir_mentions_c_symbol(ir: &str, sym: &str) -> bool {
    let hex_escaped: String = sym.bytes().map(|b| format!("\\{b:02X}")).collect();
    ir.contains(sym) || ir.contains(&hex_escaped)
}

#[test]
fn lowering_whole_folds_inactive_runtime_latch_while_module_keeps_it() {
    let raw = common::cinch_corpus::source("pluggable_schedulers_io", "runtime_latch_dce_probe");
    let rendered = raw.replace("__TMP_FILE__", "/tmp/cinch_dce_probe.txt");
    let dir = common::project("psio_dce", &[("Main.cinch", &rendered)]);

    let whole_path = dir.join("whole.ll");
    let mut whole_opts = cinch::driver::DriverOptions::default();
    whole_opts.lowering_scope = Some(cinch::interface::LoweringScope::Whole);
    common::drive_opts(
        cinch::driver::Mode::EmitIr,
        &dir,
        "Main.cinch",
        Some(whole_path.clone()),
        &whole_opts,
    )
    .unwrap_or_else(|e| panic!("emit-ir whole failed:\n{e}"));
    let whole_ir = std::fs::read_to_string(&whole_path).expect("read whole.ll");
    assert!(
        !ir_mentions_c_symbol(&whole_ir, "cinch_runtime_is_active"),
        "LoweringWhole must fold away cinch_runtime_is_active"
    );
    assert!(
        !ir_mentions_c_symbol(&whole_ir, "cinch_driver_fs_read"),
        "LoweringWhole must DCE cinch_driver_fs_read"
    );
    assert!(
        !ir_mentions_c_symbol(&whole_ir, "cinch_driver_fs_write"),
        "LoweringWhole must DCE cinch_driver_fs_write"
    );

    let module_path = dir.join("module.ll");
    let mut module_opts = cinch::driver::DriverOptions::default();
    module_opts.lowering_scope = Some(cinch::interface::LoweringScope::Module);
    common::drive_opts(
        cinch::driver::Mode::EmitIr,
        &dir,
        "Main.cinch",
        Some(module_path.clone()),
        &module_opts,
    )
    .unwrap_or_else(|e| panic!("emit-ir module failed:\n{e}"));
    let module_ir = std::fs::read_to_string(&module_path).expect("read module.ll");
    assert!(
        ir_mentions_c_symbol(&module_ir, "cinch_runtime_is_active"),
        "LoweringModule must preserve cinch_runtime_is_active for separate compilation"
    );
    common::cleanup(&dir);
}

#[test]
fn prim_fiber_yield_resume_and_cancel_unwind_zero_leak() {
    let (dir, exe) = build_case("psio_fiber", "fiber_yield_and_unwind", &[]);
    let (code, stdout, stderr) = run_checked(&exe, &[]);
    assert_eq!(code, 0, "stdout={stdout}\nstderr={stderr}");
    common::cleanup(&dir);
}

#[test]
fn prim_fiber_is_not_share_across_spawn() {
    expect_refused("fiber_not_share_refused", &["shareable evidence", "Share", "LocalManaged", "cannot cross"]);
}

#[test]
fn os_threads_fast_cancellation_on_blocked_tcp_read() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port().to_string();
    let stop = Arc::new(AtomicBool::new(false));
    let stop_srv = Arc::clone(&stop);
    let srv = std::thread::spawn(move || {
        if let Ok((stream, _)) = listener.accept() {
            while !stop_srv.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(10));
            }
            drop(stream);
        }
    });

    let (dir, exe) = build_case("psio_osthreads", "os_threads_fast_cancel", &[("__PORT__", &port)]);
    let (code, stdout, stderr) = run_checked(&exe, &[]);
    stop.store(true, Ordering::Relaxed);
    let _ = srv.join();
    assert_eq!(code, 0, "stdout={stdout}\nstderr={stderr}");
    common::cleanup(&dir);
}

#[test]
fn mn_reactor_handles_concurrent_tcp_sockets() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port().to_string();
    listener.set_nonblocking(true).unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let stop_srv = Arc::clone(&stop);
    let srv = std::thread::spawn(move || {
        while !stop_srv.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    std::thread::spawn(move || {
                        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                        let mut buf = [0u8; 2];
                        if stream.read_exact(&mut buf).is_ok() {
                            let _ = stream.write_all(&buf);
                        }
                    });
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(1));
                }
                Err(_) => break,
            }
        }
    });

    let (dir, exe) = build_case(
        "psio_mn_sockets",
        "mn_reactor_thousand_sockets",
        &[("__PORT__", &port), ("__COUNT__", "128")],
    );
    let (code, stdout, stderr) = run_checked(&exe, &[("CINCH_THREADS", "4")]);
    stop.store(true, Ordering::Relaxed);
    let _ = srv.join();
    assert_eq!(code, 0, "stdout={stdout}\nstderr={stderr}");
    common::cleanup(&dir);
}

#[test]
fn mn_single_worker_mixed_tcp_file_and_timer() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port().to_string();
    let srv = std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf = [0u8; 4];
            if stream.read_exact(&mut buf).is_ok() {
                assert_eq!(&buf, b"ping");
                let _ = stream.write_all(b"pong");
            }
        }
    });

    let tmp = std::env::temp_dir().join(format!("cinch_single_worker_{}.bin", std::process::id()));
    let tmp_s = tmp.display().to_string();
    let (dir, exe) = build_case(
        "psio_single_worker",
        "mn_single_worker_mixed_io",
        &[("__PORT__", &port), ("__TMP_FILE__", &tmp_s)],
    );
    let (code, stdout, stderr) = run_checked(&exe, &[("CINCH_THREADS", "1")]);
    let _ = srv.join();
    let _ = std::fs::remove_file(&tmp);
    assert_eq!(code, 0, "stdout={stdout}\nstderr={stderr}");
    common::cleanup(&dir);
}

#[test]
fn async_file_io_passes_with_uring_and_pool_fallback() {
    let tmp1 = std::env::temp_dir().join(format!("cinch_async_f1_{}.bin", std::process::id()));
    let tmp2 = std::env::temp_dir().join(format!("cinch_async_f2_{}.bin", std::process::id()));
    let t1 = tmp1.display().to_string();
    let t2 = tmp2.display().to_string();
    let (dir, exe) = build_case(
        "psio_async_fs",
        "async_file_io_and_cancel",
        &[("__TMP_FILE_1__", &t1), ("__TMP_FILE_2__", &t2)],
    );

    let (code_u, out_u, err_u) = run_checked(&exe, &[]);
    assert_eq!(code_u, 0, "io_uring run failed: stdout={out_u}\nstderr={err_u}");

    let (code_p, out_p, err_p) = run_checked(&exe, &[("CINCH_DISABLE_URING", "1")]);
    let _ = std::fs::remove_file(&tmp1);
    let _ = std::fs::remove_file(&tmp2);
    assert_eq!(code_p, 0, "fs_pool run failed: stdout={out_p}\nstderr={err_p}");
    common::cleanup(&dir);
}

#[test]
fn custom_local_scheduler_runs_share_nothing_fibers() {
    let (dir, exe) = build_case("psio_local_sched", "custom_local_scheduler", &[]);
    let (code, stdout, stderr) = run_checked(&exe, &[]);
    assert_eq!(code, 0, "stdout={stdout}\nstderr={stderr}");
    common::cleanup(&dir);
}

#[test]
fn custom_sim_runtime_is_bit_for_bit_deterministic() {
    let (dir, exe) = build_case("psio_sim_rt", "custom_sim_deterministic", &[]);
    let (code, stdout, stderr) = run_checked(&exe, &[]);
    assert_eq!(code, 0, "stdout={stdout}\nstderr={stderr}");
    common::cleanup(&dir);
}
