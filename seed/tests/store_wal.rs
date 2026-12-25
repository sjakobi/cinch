//! Integration tests for Wave 4 `Store.Wal` (`Store.Wal.Format` and
//! `Store.Wal.Engine`):
//!
//!   1. Stdlib package manifest registration (`packages/stdlib/package.toml`),
//!      canonical documentation, `#[no-alloc]` safety, and format tamper checks.
//!   2. **10,000-seed deterministic power-loss & torn-sector chaos suite**:
//!      runs random sequences of `append`, `group_commit`, `crash_clean`,
//!      `crash_torn_512b_sector`, `bit_flip_tail`, and `recover` over
//!      `Engine.Sim`'s fault-injecting virtual disks (plus segment rotation
//!      and `ReactorOps` bridge verification), asserting 100% survival of
//!      acknowledged LSNs with byte-exact payloads and zero phantom/corrupted
//!      records across all 10,000 seeds.
//!   3. Live macOS `F_NOCACHE` 4 KiB-aligned direct-disk WAL test (multi-batch
//!      group commit, on-disk torn tail injection, reopen + `wal-recover`, and
//!      continued append/commit), plus a 50,000-record steady-state `wal-format`
//!      + `crc32c` + group-commit stage loop asserting `allocs == 0`,
//!      `atomic_rc == 0`, and `CINCH_RC_DEBUG=1 CINCH_LEAK_CHECK=1` (`leaked=0`).
//!
//! Routed through `common::drive_with_profile` / `common::check_interfaces` /
//! `common::build_executable` so the exact same suite runs against both the
//! Rust seed and the Stage 3 self-hosted compiler.

mod common;

use cinch::check::StageMode;
use cinch::core::TargetProfile;
use cinch::driver::{Mode, Package};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

const STORE_WAL_FORMAT: &str = include_str!("../../packages/stdlib/store/wal/format.cinch");
const STORE_WAL_ENGINE: &str = include_str!("../../packages/stdlib/store/wal/engine.cinch");
const STDLIB_PKG: &str = include_str!("../../packages/stdlib/package.toml");

fn fresh_dir(tag: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "cinch-store-wal-{tag}-{}-{n}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn build_and_run_leak_checked(tag: &str, src: &str, expected_code: i32) {
    build_and_run_leak_checked_with_heap_limit(tag, src, expected_code, "2048M");
}

fn build_and_run_leak_checked_with_heap_limit(tag: &str, src: &str, expected_code: i32, heap_limit: &str) {
    let dir = fresh_dir(tag);
    std::fs::write(dir.join("Main.cinch"), src).expect("write Main.cinch");
    let exe = common::build_executable(&dir, "Main.cinch", &format!("store-wal-{tag}"))
        .unwrap_or_else(|e| panic!("{tag}: build failed:\n{e}"));

    let out = Command::new(&exe)
        .env("CINCH_RC_DEBUG", "1")
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_HEAP_LIMIT", heap_limit)
        .output()
        .expect("run built binary");
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let _ = std::fs::remove_dir_all(&dir);

    assert_eq!(
        out.status.code(),
        Some(expected_code),
        "{tag}: expected exit {expected_code}, got {:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
        out.status.code()
    );
    assert!(
        stderr.contains("cinch-leak: live=0 immortal=0 leaked=0"),
        "{tag}: expected clean leak report (`leaked=0`), got stderr:\n{stderr}"
    );
}

#[test]
fn store_wal_manifest_docs_no_alloc_and_format_tamper_checks() {
    let pkg = Package::parse(STDLIB_PKG).expect("parse packages/stdlib/package.toml");
    for (name, path) in [
        ("store/wal/format", "store/wal/format.cinch"),
        ("store/wal/engine", "store/wal/engine.cinch"),
    ] {
        let entry = pkg
            .modules
            .iter()
            .find(|m| m.name == name)
            .unwrap_or_else(|| panic!("{name} missing from packages/stdlib/package.toml modules"));
        assert_eq!(entry.path, path);
    }

    common::assert_documented("store/wal/format", STORE_WAL_FORMAT);
    common::assert_documented("store/wal/engine", STORE_WAL_ENGINE);

    // Verify `#[no-alloc]` hot-path composition, interface emission, and tamper detection:
    // torn write, single-bit flip, reordered LSN, stale recycled-segment chain CRC,
    // and non-zero block tail padding.
    let src = common::cinch_corpus::source("store_wal", "store_wal_manifest_docs_no_alloc_and_format_tamper_checks");

    let dir = fresh_dir("iface-check");
    std::fs::write(dir.join("Main.cinch"), src).expect("write Main.cinch");
    common::drive_with_profile(
        Mode::Check,
        StageMode::Refresh,
        &dir,
        "Main.cinch",
        None,
        &TargetProfile::native(),
    )
    .expect("Store.Wal.* typechecks cleanly with #[no-alloc]");
    let ifaces = common::check_interfaces(&dir, "Main.cinch").expect("check_interfaces");
    assert!(ifaces.iter().any(|i| i.module == "Main"));
    let _ = std::fs::remove_dir_all(&dir);

    build_and_run_leak_checked("format-tamper", src, 0);
}

#[test]
fn store_wal_10000_seed_power_loss_torn_sector_and_rotation_chaos() {
    let src = common::cinch_corpus::source("store_wal", "store_wal_10000_seed_power_loss_torn_sector_and_rotation_chaos");

    // `CINCH_RC_DEBUG=1` poisons and quarantines every freed block instead of
    // recycling it, and quarantined bytes count against `CINCH_HEAP_LIMIT`, so
    // this run needs a cap above everything the 10,000 seeds ever free, not
    // above what they hold (13 MB resident without `CINCH_RC_DEBUG`).
    //
    // The seed frees 2,298 MB in total. The self-hosted compiler's build
    // frees 2,490 MB: it calls the base library's hash table and checked
    // arithmetic through the library object, where the seed specialises
    // them into the program, and those calls box their `Option` results
    // and apply `==` one argument at a time. 2560M is the smallest 128M
    // step that holds both.
    build_and_run_leak_checked_with_heap_limit("chaos-10000-seeds", src, 0, "2560M");
}

#[cfg(target_os = "macos")]
#[test]
fn store_wal_darwin_f_nocache_live_recovery_and_50000_zero_alloc_hot_loop() {
    let tmp_dir = fresh_dir("darwin-live-wal");
    let wal_path = tmp_dir.join("segment_0000.wal");
    let path_escaped = wal_path
        .to_string_lossy()
        .replace('\\', "\\\\")
        .replace('"', "\\\"");

    let src = common::cinch_corpus::source("store_wal", "store_wal_darwin_f_nocache_live_recovery_and_50000_zero_alloc_hot_loop")
    .replace("__WAL_FILE_PATH__", &path_escaped);

    build_and_run_leak_checked("darwin-f-nocache-and-50k-zero-alloc", &src, 0);
    let _ = std::fs::remove_dir_all(&tmp_dir);
}
