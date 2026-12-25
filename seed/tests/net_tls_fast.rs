//! Differential AEAD parity, Linux kTLS ABI, RFC 9001 QUIC-TLS test vector,
//! 0-RTT anti-replay Bloom filter, and 5,000-record zero-allocation hot-loop
//! tests for `Net.Tls.{Fast,Ktls,QuicBridge}`.
//!
//! Routed through `common::drive_with_profile_opts` so the exact same suite
//! runs against both the Rust seed and the Stage 3 self-hosted compiler.

mod common;

use cinch::check::StageMode;
use cinch::core::TargetProfile;
use cinch::driver::{DriverOptions, Mode, Package};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

const STDLIB_PKG: &str = include_str!("../../packages/stdlib/package.toml");

fn fresh_dir(tag: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "cinch-net-tls-fast-{tag}-{}-{n}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn build_and_run_leak_checked(tag: &str, src: &str, expected_code: i32) -> (String, String) {
    let dir = fresh_dir(tag);
    std::fs::write(dir.join("Main.cinch"), src).expect("write Main.cinch");
    let exe = dir.join(format!("tls-fast-{tag}"));
    let opts = DriverOptions::default();
    let build_res = common::drive_with_profile_opts(
        Mode::Build,
        StageMode::Refresh,
        &dir,
        "Main.cinch",
        Some(exe.clone()),
        &TargetProfile::native(),
        &opts,
    );
    if let Err(e) = build_res {
        let _ = std::fs::remove_dir_all(&dir);
        panic!("{tag}: build failed:\n{e}");
    }

    let out = Command::new(&exe)
        .env("CINCH_RC_DEBUG", "1")
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_HEAP_LIMIT", "128M")
        .output()
        .expect("run built binary");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let _ = std::fs::remove_dir_all(&dir);

    assert_eq!(
        out.status.code(),
        Some(expected_code),
        "{tag}: expected exit {expected_code}, got {:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
        out.status.code()
    );
    assert!(
        // The runtime caches each boxed `Nat`/`Int` literal in an immortal
        // block on first use, so `live` equals `immortal` here, not zero;
        // `leaked` is the live blocks that are not immortal.
        stderr
            .lines()
            .any(|l| l.starts_with("cinch-leak:") && l.split_whitespace().any(|w| w == "leaked=0")),
        "{tag}: expected clean leak check (`leaked=0`), got stderr:\n{stderr}"
    );
    (stdout, stderr)
}

// =========================================================================
// 1. Stdlib manifest registration
// =========================================================================

#[test]
fn net_tls_fast_modules_registered_in_stdlib_package_manifest() {
    let pkg = Package::parse(STDLIB_PKG).expect("parse packages/stdlib/package.toml");
    for (name, rel_path) in [
        ("net/tls/fast", "net/tls/fast.cinch"),
        ("net/tls/ktls", "net/tls/ktls.cinch"),
        ("net/tls/quic-bridge", "net/tls/quic-bridge.cinch"),
    ] {
        let entry = pkg
            .modules
            .iter()
            .find(|m| m.name == name)
            .unwrap_or_else(|| panic!("{name} missing from packages/stdlib/package.toml modules"));
        assert_eq!(entry.path, rel_path);
    }
}

// =========================================================================
// 2. Differential AEAD parity: Net.Tls.Fast vs Crypto.Tls.tls-record-seal/open
//    across AES-128-GCM, AES-256-GCM, and ChaCha20-Poly1305 + tamper zeroing
// =========================================================================

#[test]
fn differential_in_place_aead_matches_crypto_tls_byte_for_byte() {
    let src = common::cinch_corpus::source("net_tls_fast", "differential_in_place_aead_matches_crypto_tls_byte_for_byte");
    build_and_run_leak_checked("diff-aead", src, 0);
}

// =========================================================================
// 3. Linux kTLS ABI layout (40B / 56B) + clean non-Linux IoUnsupported fallback
// =========================================================================

#[test]
fn ktls_abi_layout_and_platform_fallback() {
    let src = common::cinch_corpus::source("net_tls_fast", "ktls_abi_layout_and_platform_fallback");
    build_and_run_leak_checked("ktls-abi", src, 0);
}

// =========================================================================
// 4. RFC 9001 Appendix A.1/A.2 official QUIC v1 Initial Secrets + Header
//    Protection + Transport Params round-trip + 0-RTT AntiReplayFilter
// =========================================================================

#[test]
fn quic_bridge_rfc9001_vectors_transport_params_and_anti_replay() {
    let src = common::cinch_corpus::source("net_tls_fast", "quic_bridge_rfc9001_vectors_transport_params_and_anti_replay");
    build_and_run_leak_checked("quic-bridge", src, 0);
}

// =========================================================================
// 5. Steady-state 5,000-record in-place seal+open hot loop:
//    0 heap allocs, 0 atomic RC ops, CINCH_RC_DEBUG=1 CINCH_LEAK_CHECK=1 (leaked=0)
// =========================================================================

#[test]
fn steady_state_5000_records_zero_heap_allocs_zero_atomic_rc() {
    let src = common::cinch_corpus::source("net_tls_fast", "steady_state_5000_records_zero_heap_allocs_zero_atomic_rc");
    build_and_run_leak_checked("hot-5000-zero-alloc", src, 0);
}

// =========================================================================
// 6. RFC 8446 §5.3 sequence-number exhaustion, §5.4 inner-type=0 refusal,
//    and zero-alloc in-place KeyUpdate rotation
// =========================================================================

#[test]
fn seq_overflow_inner_type_zero_and_in_place_rekey_safety() {
    let src = common::cinch_corpus::source("net_tls_fast", "seq_overflow_inner_type_zero_and_in_place_rekey_safety");
    build_and_run_leak_checked("seq-overflow-rekey", src, 0);
}

// =========================================================================
// 7. End-to-end TLS 1.3 handshake -> real 1-RTT traffic-key handoff into
//    TlsFastConn (both client & server) + bidirectional zero-copy record flow
// =========================================================================

#[test]
fn end_to_end_client_server_fast_handoff_roundtrip() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/tls-vectors.json")).expect("parse tls-vectors");
    let ed = &fixture["certs"].as_array().unwrap()[0];
    let valid_now: i64 = 1700003600;
    let lit = |s: &str| {
        let mut out = String::from("\"");
        for c in s.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\r' => out.push_str("\\r"),
                '\n' => out.push_str("\\n"),
                '\t' => out.push_str("\\t"),
                c => out.push(c),
            }
        }
        out.push('"');
        out
    };
    let src = common::cinch_corpus::fill(&common::cinch_corpus::source("net_tls_fast", "end_to_end_client_server_fast_handoff_roundtrip"), &[("_n_ed_root", &(lit(ed["root_pem"].as_str().unwrap())).to_string()), ("_n_ed_chain", &(lit(ed["chain_pem"].as_str().unwrap())).to_string()), ("_n_ed_key", &(lit(ed["key_pem"].as_str().unwrap())).to_string()), ("_n_valid_now", &(valid_now).to_string())]);
    build_and_run_leak_checked("fast-handoff-e2e", &src, 0);
}

// =========================================================================
// 8. Multi-tier `CINCH_CPU_FEATURES` bit-exact parity across `auto`,
//    lower HW tier (`ArmAes,ArmPmull` / `AesNi,Clmul`), and `baseline`
// =========================================================================

#[test]
fn multi_tier_cpu_features_bit_exact_parity_zero_sigill() {
    let src = common::cinch_corpus::source("net_tls_fast", "multi_tier_cpu_features_bit_exact_parity_zero_sigill");
    let dir = fresh_dir("multi-tier-parity");
    std::fs::write(dir.join("Main.cinch"), src).expect("write Main.cinch");
    let exe = dir.join("tls-fast-multi-tier");
    let opts = DriverOptions::default();
    common::drive_with_profile_opts(
        Mode::Build,
        StageMode::Refresh,
        &dir,
        "Main.cinch",
        Some(exe.clone()),
        &TargetProfile::native(),
        &opts,
    )
    .expect("build multi-tier parity binary");

    let mid_tier = if cfg!(target_arch = "aarch64") {
        "ArmAes,ArmPmull"
    } else {
        "AesNi,Clmul"
    };
    let tiers: [(&str, Option<&str>); 3] = [
        ("auto", None),
        ("mid-hw", Some(mid_tier)),
        ("baseline", Some("baseline")),
    ];
    let mut hashes: Vec<(String, String)> = Vec::new();
    for (label, env_val) in tiers {
        let mut cmd = Command::new(&exe);
        cmd.env("CINCH_RC_DEBUG", "1")
            .env("CINCH_LEAK_CHECK", "1")
            .env("CINCH_HEAP_LIMIT", "128M");
        if let Some(v) = env_val {
            cmd.env("CINCH_CPU_FEATURES", v);
        } else {
            cmd.env_remove("CINCH_CPU_FEATURES");
        }
        let out = cmd.output().expect("run multi-tier parity binary");
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(
            out.status.code(),
            Some(0),
            "tier {label} failed (code {:?}):\nstdout:\n{stdout}\nstderr:\n{stderr}",
            out.status.code()
        );
        assert!(
            // The runtime caches each boxed `Nat`/`Int` literal in an immortal
        // block on first use, so `live` equals `immortal` here, not zero;
        // `leaked` is the live blocks that are not immortal.
        stderr
            .lines()
            .any(|l| l.starts_with("cinch-leak:") && l.split_whitespace().any(|w| w == "leaked=0")),
            "tier {label} leaked:\n{stderr}"
        );
        assert!(!stdout.is_empty(), "tier {label} emitted empty hash");
        hashes.push((label.to_string(), stdout));
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(
        hashes[0].1, hashes[1].1,
        "auto vs mid-hw checksum mismatch: {hashes:?}"
    );
    assert_eq!(
        hashes[0].1, hashes[2].1,
        "auto vs baseline checksum mismatch: {hashes:?}"
    );
}
