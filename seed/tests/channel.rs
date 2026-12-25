//! End-to-end tests for bounded channels (`Effect.Channel`), atomic
//! multi-channel `select`, and structured task `race` combinators, including
//! reference-count debugging (`CINCH_RC_DEBUG=1`) and leak checks
//! (`CINCH_LEAK_CHECK=1`) across `CINCH_THREADS=1` and `CINCH_THREADS=4`.

use cinch::check::StageMode;
use cinch::core::TargetProfile;
use cinch::driver::Mode;

mod common;
use common::drive_with_profile;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

fn project(tag: &str, src: &str) -> PathBuf {
    static N: AtomicU64 = AtomicU64::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("cinch_chan_{tag}_{}_{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("project directory");
    std::fs::write(dir.join("Main.cinch"), src).expect("write source");
    dir
}

fn build(dir: &Path, debug: bool) -> PathBuf {
    let exe = dir.join(if debug { "prog_dbg" } else { "prog" });
    let profile = TargetProfile {
        reclaim: true,
        rc_debug: debug,
        ..TargetProfile::native()
    };
    drive_with_profile(
        Mode::Build,
        StageMode::Refresh,
        dir,
        "Main.cinch",
        Some(exe.clone()),
        &profile,
    )
    .unwrap_or_else(|e| panic!("build failed: {e}"));
    exe
}

fn run(exe: &Path, debug: bool, threads: usize) -> Output {
    let mut cmd = Command::new(exe);
    cmd.env("CINCH_HEAP_LIMIT", "512M")
        .env("CINCH_LEAK_CHECK", "1")
        .env_remove("CINCH_ALLOC_STATS")
        .env("CINCH_THREADS", threads.to_string());
    if debug {
        cmd.env("CINCH_RC_DEBUG", "1");
    }
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn program");
    let start = Instant::now();
    while child.try_wait().expect("poll program").is_none() {
        if start.elapsed() > Duration::from_secs(30) {
            child.kill().expect("kill hung Channel program");
            panic!("Channel program timed out: {:?}", child.wait_with_output());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    child.wait_with_output().expect("program output")
}

fn leaked(out: &Output) -> u64 {
    let err = String::from_utf8_lossy(&out.stderr);
    let line = err
        .lines()
        .find(|l| l.starts_with("cinch-leak:"))
        .unwrap_or_else(|| panic!("no leak line: {err}"));
    line.split_whitespace()
        .find_map(|w| w.strip_prefix("leaked="))
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| panic!("no leaked= in {line}"))
}

fn expect_clean(tag: &str, src: &str, runs: usize) {
    let dir = project(tag, src);
    for debug in [false, true] {
        let exe = build(&dir, debug);
        for threads in [1, 4] {
            for i in 0..runs {
                let out = run(&exe, debug, threads);
                assert_eq!(
                    out.status.code(),
                    Some(0),
                    "{tag} (debug {debug}, threads {threads}, run {i}): {out:?}"
                );
                assert_eq!(
                    leaked(&out),
                    0,
                    "{tag} (debug {debug}, threads {threads}, run {i}): {out:?}"
                );
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

fn expect_refused(tag: &str, src: &str, needle: &str) {
    let dir = project(tag, src);
    match common::check(&dir, "Main.cinch") {
        Ok(()) => panic!("{tag}: accepted, expected a refusal containing {needle:?}"),
        Err(e) => assert!(
            e.contains(needle),
            "{tag}: refused with {e:?}, expected {needle:?}"
        ),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------------
// Bounded channel core operations, FIFO ordering, backpressure, closure
// ---------------------------------------------------------------------------

#[test]
fn channel_bounded_fifo_try_ops_split_endpoints_and_closure_draining() {
    expect_clean(
        "channel_basic",
        common::cinch_corpus::source("channel", "channel_bounded_fifo_try_ops_split_endpoints_and_closure_draining"),
        1,
    );
}

#[test]
fn channel_mpmc_backpressure_and_counted_values_zero_leaks() {
    expect_clean(
        "channel_mpmc",
        common::cinch_corpus::source("channel", "channel_mpmc_backpressure_and_counted_values_zero_leaks"),
        3,
    );
}

#[test]
fn channel_rendezvous_capacity_zero_and_close_wakes_blocked_senders_with_messages() {
    expect_clean(
        "channel_rendezvous",
        common::cinch_corpus::source("channel", "channel_rendezvous_capacity_zero_and_close_wakes_blocked_senders_with_messages"),
        2,
    );
}

#[test]
fn channel_raw_zero_string_nested_channels_and_drain() {
    expect_clean(
        "channel_reprs",
        common::cinch_corpus::source("channel", "channel_raw_zero_string_nested_channels_and_drain"),
        1,
    );
}

// ---------------------------------------------------------------------------
// Linear ownership preservation and cancellation races (Concurrency Spec §4 & §11)
// ---------------------------------------------------------------------------

#[test]
fn channel_linear_message_preserved_across_full_closed_and_cancelled_sends() {
    expect_clean(
        "channel_linear_msg",
        common::cinch_corpus::source("channel", "channel_linear_message_preserved_across_full_closed_and_cancelled_sends"),
        1,
    );
}

#[test]
fn channel_cancellation_racing_send_never_loses_or_duplicates_message() {
    expect_clean(
        "channel_cancel_race",
        common::cinch_corpus::source("channel", "channel_cancellation_racing_send_never_loses_or_duplicates_message"),
        2,
    );
}

// ---------------------------------------------------------------------------
// Multi-channel atomic `select` combinators
// ---------------------------------------------------------------------------

#[test]
fn select_heterogeneous_recv2_recv3_send_recv_send2_and_recv_any() {
    expect_clean(
        "select_all_forms",
        common::cinch_corpus::source("channel", "select_heterogeneous_recv2_recv3_send_recv_send2_and_recv_any"),
        2,
    );
}

#[test]
fn select_timeout_cancellation_and_self_select_clean_up_losing_registrations() {
    expect_clean(
        "select_timeout_cancel_self",
        common::cinch_corpus::source("channel", "select_timeout_cancellation_and_self_select_clean_up_losing_registrations"),
        2,
    );
}

// ---------------------------------------------------------------------------
// Structured task `race` combinators
// ---------------------------------------------------------------------------

#[test]
fn race_cancels_loser_and_awaits_cleanup_acknowledgment() {
    expect_clean(
        "race_cleanup",
        common::cinch_corpus::source("channel", "race_cancels_loser_and_awaits_cleanup_acknowledgment"),
        3,
    );
}

#[test]
fn race3_race_ok_race_first_race_timeout_and_concurrently() {
    expect_clean(
        "race_combinators",
        common::cinch_corpus::source("channel", "race3_race_ok_race_first_race_timeout_and_concurrently"),
        2,
    );
}

// ---------------------------------------------------------------------------
// Wide scalar payloads (Seed compiler supports U128/I128 boxed-wide bridge)
// ---------------------------------------------------------------------------

#[test]
fn channel_wide_u128_payloads_round_trip() {
    if std::env::var("CINCH_TEST_COMPILER").is_ok() {
        // Self-hosted RuntimeIr currently defers I128/U128 uniform cell boxing
        // (matching MVar/RwLock); test on the Rust seed directly.
        return;
    }
    expect_clean(
        "channel_wide",
        common::cinch_corpus::source("channel", "channel_wide_u128_payloads_round_trip"),
        1,
    );
}

// ---------------------------------------------------------------------------
// Required static refusals (Concurrency Spec §3, §4, §11)
// ---------------------------------------------------------------------------

#[test]
fn channel_of_unshareable_bytes_cannot_cross_into_two_tasks() {
    expect_refused(
        "channel_unshareable",
        common::cinch_corpus::source("channel", "channel_of_unshareable_bytes_cannot_cross_into_two_tasks"),
        "shareable evidence",
    );
}

#[test]
fn channel_access_cannot_be_hidden_in_pure_function() {
    expect_refused(
        "channel_pure",
        common::cinch_corpus::source("channel", "channel_access_cannot_be_hidden_in_pure_function"),
        common::cinch_corpus::source("channel", "channel_access_cannot_be_hidden_in_pure_function_2"),
    );
}

#[test]
fn channel_intrinsic_cannot_be_redeclared_as_pure() {
    expect_refused(
        "channel_pure_intrinsic",
        common::cinch_corpus::source("channel", "channel_intrinsic_cannot_be_redeclared_as_pure"),
        "ChannelCell",
    );
}

#[test]
fn channel_and_select_kernel_carriers_cannot_be_redefined() {
    expect_refused(
        "redefine_channel_cell",
        common::cinch_corpus::source("channel", "channel_and_select_kernel_carriers_cannot_be_redefined"),
        "ChannelCell",
    );
    expect_refused(
        "redefine_select_cell",
        common::cinch_corpus::source("channel", "channel_and_select_kernel_carriers_cannot_be_redefined_2"),
        "SelectCell",
    );
}

#[test]
fn losing_linear_message_on_cancelled_send_is_rejected_at_compile_time() {
    // Concurrency spec §4 & §11:
    // 1. Dropping a linear (%1) message on a cancelled branch is statically refused.
    expect_refused(
        "linear_msg_dropped_branch",
        common::cinch_corpus::source("channel", "losing_linear_message_on_cancelled_send_is_rejected_at_compile_time"),
        "multiplicity %1",
    );
    // 2. Sending the same linear (%1) message twice is statically refused.
    expect_refused(
        "linear_msg_duplicated",
        common::cinch_corpus::source("channel", "losing_linear_message_on_cancelled_send_is_rejected_at_compile_time_2"),
        "multiplicity %1",
    );
    // 3. Discarding the Result (SendError a) Unit of a send without checking it
    //    (JPL rule 7) is statically refused.
    expect_refused(
        "send_result_discarded",
        common::cinch_corpus::source("channel", "losing_linear_message_on_cancelled_send_is_rejected_at_compile_time_3"),
        "Result",
    );
}
