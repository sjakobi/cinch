//! End-to-end tests for pure-Cinch `Cinch.Query` (Salsa red-green query engine)
//! and `Cinch.LoweringScope`, verifying:
//!   - Content-hash input deduplication (no-op save does not bump revision)
//!   - O(1) durability shortcut (`DurHigh` queries stay fast across `DurLow` edits)
//!   - Early-cutoff backdating (recomputed query with identical hash keeps old
//!     `changed_at`, keeping downstream dependents GREEN without re-execution)
//!   - Bounded LRU payload eviction preserves permanent `MemoMeta` early cutoff
//!   - Active-stack cycle detection (`QueryCycle`) and cooperative cancellation (`QueryCanceled`)
//!   - `LoweringScope` visibility predicates (`LoweringLocal` / `LoweringModule` / `LoweringWhole`)

use cinch::check::StageMode;
use cinch::core::TargetProfile;
use cinch::driver::Mode;

mod common;
use common::drive_with_profile;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn project(tag: &str, main_src: &str) -> PathBuf {
    static N: AtomicU64 = AtomicU64::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!(
        "cinch_query_engine_{tag}_{}_{n}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("project directory");
    std::fs::create_dir_all(dir.join("cinch/query")).expect("create cinch/query");
    let compiler_dir = repo_root().join("compiler");
    for file in [
        "cinch/lowering-scope.cinch",
        "cinch/query/types.cinch",
        "cinch/query/singleflight-kernel.cinch",
        "cinch/query/db.cinch",
    ] {
        std::fs::copy(compiler_dir.join(file), dir.join(file))
            .unwrap_or_else(|e| panic!("copy {file}: {e}"));
    }
    std::fs::write(dir.join("Main.cinch"), main_src).expect("write Main.cinch");
    dir
}

fn build_and_run(tag: &str, main_src: &str, threads: usize) -> Output {
    let dir = project(tag, main_src);
    let exe = dir.join("prog_dbg");
    let profile = TargetProfile {
        reclaim: true,
        rc_debug: true,
        ..TargetProfile::native()
    };
    drive_with_profile(
        Mode::Build,
        StageMode::Refresh,
        &dir,
        "Main.cinch",
        Some(exe.clone()),
        &profile,
    )
    .unwrap_or_else(|e| panic!("build failed: {e}"));

    let mut cmd = Command::new(&exe);
    cmd.env("CINCH_HEAP_LIMIT", "512M")
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_RC_DEBUG", "1")
        .env("CINCH_THREADS", threads.to_string())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().expect("spawn program");
    let start = Instant::now();
    loop {
        if let Some(_) = child.try_wait().expect("poll") {
            let out = child.wait_with_output().expect("output");
            let _ = std::fs::remove_dir_all(&dir);
            return out;
        }
        assert!(start.elapsed() < Duration::from_secs(60), "timeout");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn query_db_red_green_early_cutoff_durability_cycle_and_cancel() {
    let out = build_and_run(
        "red_green",
        &common::cinch_corpus::source(
            "query_engine",
            "query_db_red_green_early_cutoff_durability_cycle_and_cancel",
        ),
        4,
    );
    assert!(
        out.status.success(),
        "query_engine test failed (code {:?}):\nstdout:\n{}\nstderr:\n{}",
        out.status.code(),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
    );
}

#[test]
fn query_db_four_fiber_singleflight_and_cancellation() {
    let out = build_and_run(
        "singleflight_4fiber",
        &common::cinch_corpus::source(
            "query_engine",
            "query_db_red_green_early_cutoff_durability_cycle_and_cancel_2",
        ),
        4,
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "singleflight_4fiber failed (code {:?}):\nstdout:\n{}\nstderr:\n{}",
        out.status.code(),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
    );
}
