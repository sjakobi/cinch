//! Wave 7 Protocol Conformance, Fuzzing, Chaos & Interop Orchestrator (`cinch-http-conformance`).

use crate::json::JsonValue;
use crate::util::{
    canonicalize_or_self, exit_code_from_status, host_kernel_release, host_machine_name,
    host_system_name, logical_cores, resolve_cinch_bin_optional, round_digits, run_cmd,
    run_cmd_timeout, utc_timestamp_z, which, TempDir,
};
use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy)]
pub struct SuiteSpec {
    pub index: usize,
    pub domain: &'static str,
    pub target: &'static str,
    pub rfc_scope: &'static str,
    pub vectors_and_chaos: &'static str,
}

pub const SUITES: &[SuiteSpec] = &[
    SuiteSpec {
        index: 1,
        domain: "HTTP/1.1 Smuggling & Fuzzing",
        target: "net_http_v1",
        rfc_scope: "RFC 9112",
        vectors_and_chaos: "35 attack vectors, 1,000-trial Property fuzz, loopback pipelining, 50k zero-alloc",
    },
    SuiteSpec {
        index: 2,
        domain: "HPACK Header Compression",
        target: "net_http_hpack",
        rfc_scope: "RFC 7541 Appendix A/B/C",
        vectors_and_chaos: "C.1-C.6 exact wire vectors, 256B Huffman, DoS/padding rejection, 50k zero-alloc",
    },
    SuiteSpec {
        index: 3,
        domain: "QPACK Header Compression",
        target: "net_http_qpack",
        rfc_scope: "RFC 9204 Appendix A/B",
        vectors_and_chaos: "99 static entries, B.1-B.5 wire vectors, attack rejection, 50k zero-alloc",
    },
    SuiteSpec {
        index: 4,
        domain: "HTTP/2 & Rapid-Reset Defense",
        target: "net_http_v2",
        rfc_scope: "RFC 9113, RFC 9218, CVE-2023-44487",
        vectors_and_chaos: "Preface, CONTINUATION lock, ENHANCE_YOUR_CALM, 1,000-trial Property torture, 25k zero-alloc",
    },
    SuiteSpec {
        index: 5,
        domain: "QUIC Crypto & Wire Framing",
        target: "net_quic_crypto",
        rfc_scope: "RFC 9000, RFC 9001 Appendix A",
        vectors_and_chaos: "A.2-A.5 bit-for-bit vectors, varint boundaries, all frames, 50k 1-RTT zero-alloc",
    },
    SuiteSpec {
        index: 6,
        domain: "QUIC Recovery, BBRv2 & CUBIC",
        target: "net_quic_recovery",
        rfc_scope: "RFC 9002",
        vectors_and_chaos: "ACK map, PTO backoff, 10 Gbps / 20 ms BBRv2 + CUBIC + pacer, 50k zero-alloc",
    },
    SuiteSpec {
        index: 7,
        domain: "QUIC Connection & Migration Chaos",
        target: "net_quic_conn",
        rfc_scope: "RFC 9000 §9, RFC 9221",
        vectors_and_chaos: "Retry/0-RTT/KeyUpdate/DATAGRAM/GSO, 1,000-seed 5%-loss + NAT migration chaos, 20k zero-alloc",
    },
    SuiteSpec {
        index: 8,
        domain: "HTTP/3 & RFC 9297 Datagrams",
        target: "net_http_v3",
        rfc_scope: "RFC 9114, RFC 9218, RFC 9297",
        vectors_and_chaos: "Critical streams, SETTINGS-first, forbidden H2 rejection, GREASE, e2e QUIC H3, 25k zero-alloc",
    },
    SuiteSpec {
        index: 9,
        domain: "WebSockets & Autobahn Corpus",
        target: "net_http_ws",
        rfc_scope: "RFC 6455, RFC 8441, Autobahn",
        vectors_and_chaos: "Handshake vector, UTF-8 1007 & protocol 1002 corpus, 4-core SPSC fanout, 50k zero-alloc",
    },
    SuiteSpec {
        index: 10,
        domain: "Static Traversal & sendfile",
        target: "net_http_static",
        rfc_scope: "RFC 9110 Range/ETag, sendfile(2)",
        vectors_and_chaos: "29 traversal vectors, MIME, .zst/.br/.gz, 304/206/416, 256 KiB sendfile, 25k zero-alloc",
    },
    SuiteSpec {
        index: 11,
        domain: "gRPC over HTTP/2 (4 Modes)",
        target: "net_http_grpc",
        rfc_scope: "gRPC HTTP/2 Spec",
        vectors_and_chaos: "5B framing, 6 timeout units, Unary/Server/Client/Bidi + Trailers-Only, 50k zero-alloc",
    },
    SuiteSpec {
        index: 12,
        domain: "Unified Single-Port Server",
        target: "net_http_unified",
        rfc_scope: "H1+H2+H3+WS+Static+gRPC+Compat",
        vectors_and_chaos: "Single-port multi-protocol loopback, http-world-record example, 25k zero-alloc",
    },
    SuiteSpec {
        index: 13,
        domain: "Storage WAL Chaos",
        target: "store_wal",
        rfc_scope: "F_NOCACHE",
        vectors_and_chaos: "10,000-seed power-loss & 512B torn-sector chaos, live recovery, 50k zero-alloc",
    },
    SuiteSpec {
        index: 14,
        domain: "KV RESP2/RESP3 Security & Fuzz",
        target: "store_kv_resp",
        rfc_scope: "RESP2 / RESP3",
        vectors_and_chaos: "36 DoS attack vectors, 1,000-trial Property differential fuzz, 100k pipelined zero-alloc",
    },
    SuiteSpec {
        index: 15,
        domain: "KV Multi-Core Linearizability",
        target: "store_kv_engine",
        rfc_scope: "SwissTable, TTL, WAL",
        vectors_and_chaos: "SwissTable + TTL + WAL, pinned-core linearizability, loopback RESP, 100k zero-alloc",
    },
    SuiteSpec {
        index: 16,
        domain: "LSM Crash & Compaction Chaos",
        target: "store_lsm_engine",
        rfc_scope: "LSM L0-L2, Bloom, S3-FIFO, CRC32C",
        vectors_and_chaos: "5,000-seed crash + torn-WAL + compaction chaos vs linear model, 50k zero-alloc",
    },
    SuiteSpec {
        index: 17,
        domain: "Stream Log Broker & sendfile",
        target: "stream_log",
        rfc_scope: "Partitioned Log, sendfile(2)",
        vectors_and_chaos: "Group-commit, sparse index, torn-tail recovery, multi-core sendfile broker, 50k zero-alloc",
    },
    SuiteSpec {
        index: 18,
        domain: "Aeron Reliable UDP Chaos",
        target: "net_aeron",
        rfc_scope: "Aeron DATA/SM/NAK/SETUP, CRC32C",
        vectors_and_chaos: "2,000-msg 5%-loss / 10%-reorder / 5%-dup UDP sim, Disruptor IPC, live UDP, 50k zero-alloc",
    },
    SuiteSpec {
        index: 19,
        domain: "Consensus VSR 10M-Tick Chaos",
        target: "consensus_vsr",
        rfc_scope: "JPL Profile",
        vectors_and_chaos: "View-change torture, tamper/WAL recovery, 10,000,000-tick VSR chaos, 50k zero-alloc",
    },
];

const EXTERNAL_TOOLS: &[(&str, &[&str])] = &[
    ("curl", &["--version"]),
    ("h2spec", &["--version"]),
    ("h2load", &["--version"]),
    ("wrk", &["--version"]),
    ("redis-benchmark", &["--version"]),
];

const LIVE_CURL_PROBE_CINCH: &str = r#"-- Short-lived live Net.Http.Server probe for external `curl` interop testing.
module Main where

  import data/bytes as bytes
  import data/string as string
  import engine/reactor/darwin as darwin
  import net/http/router as router
  import net/http/server as server
  import Data.Bool
  import Data.Bytes
  import Data.Core
  import Data.Nat
  import Data.Result
  import Data.String
  import Engine.Reactor.Darwin
  import Engine.Types
  import Net.Http.Router
  import Net.Http.Server
  import Prim.Sys.Io.Darwin

  foreign import ccall "usleep" c-usleep :: U32 ->{IO} I32

  u16-digit-byte :: U16 -> U8
  u16-digit-byte d = wrapping-i64-to-u8 (wrapping-add-i64 48 (wrapping-u64-to-i64 (u16-to-u64 d)))

  write-port-file :: String -> U16 ->{IO, MVar} Bool
  write-port-file path port =
    let pb = string/to-bytes path in
    case darwin/open-direct pb (wrapping-i64-to-i32 (bit-or-i64 (bit-or-i64 o-rdwr o-creat) o-trunc)) of
      Err _ -> False
      Ok fd ->
        let buf = bytes/new 8 in
        let d4 = div-u16 port 10000 in
        let r4 = rem-u16 port 10000 in
        let d3 = div-u16 r4 1000 in
        let r3 = rem-u16 r4 1000 in
        let d2 = div-u16 r3 100 in
        let r2 = rem-u16 r3 100 in
        let d1 = div-u16 r2 10 in
        let d0 = rem-u16 r2 10 in
        let _0 = if 0 < bytes/len buf then bytes/set-u8 buf 0 (u16-digit-byte d4) else () in
        let _1 = if 1 < bytes/len buf then bytes/set-u8 buf 1 (u16-digit-byte d3) else () in
        let _2 = if 2 < bytes/len buf then bytes/set-u8 buf 2 (u16-digit-byte d2) else () in
        let _3 = if 3 < bytes/len buf then bytes/set-u8 buf 3 (u16-digit-byte d1) else () in
        let _4 = if 4 < bytes/len buf then bytes/set-u8 buf 4 (u16-digit-byte d0) else () in
        let _5 = if 5 < bytes/len buf then bytes/set-u8 buf 5 10 else () in
        let wr = sys-held buf (darwin/pwrite-dma fd (bytes-data buf) 6 0) in
        let _cl = darwin/close-fd fd in
        eq-i32 wr 6

  build-probe-router :: Unit ->{IO, MVar} Result String router/Frozen
  build-probe-router _ =
    let b0 = router/builder-new () in
    case router/add b0 route-method-get "/plaintext" 1 of
      Err e -> Err e
      Ok b1 -> case router/add b1 route-method-get "/json" 2 of
        Err e -> Err e
        Ok b2 -> case router/add b2 route-method-get "/users/:id" 3 of
          Err e -> Err e
          Ok b3 -> router/freeze b3

  drain-ticks :: server/Server -> U32 ->{IO, MVar} Unit
  drain-ticks srv n =
    if eq-u32 n 0 then ()
    else
      let _tk = server/worker-tick srv 0 0 in
      let _sl = c-usleep 1000 in
      drain-ticks srv (wrapping-sub-u32 n 1)

  serve-loop :: server/Server -> U64 -> U32 ->{IO, MVar} Bool
  serve-loop srv target-reqs rem-ticks =
    let st = server/stats srv in
    let total = wrapping-add-u64 st.stats-h1-requests st.stats-h2-requests in
    if ge-u64 total target-reqs then
      let _dr = drain-ticks srv 80 in
      True
    else if eq-u32 rem-ticks 0 then
      False
    else
      let _tk = server/worker-tick srv 0 0 in
      let _sl = c-usleep 1000 in
      serve-loop srv target-reqs (wrapping-sub-u32 rem-ticks 1)

  main :: Unit ->{IO, MVar} Int
  main _ =
    case build-probe-router () of
      Err _ -> 10
      Ok router ->
        let cfg = server/config-with-alt-svc 1 86400 (http-server-config-default ()) in
        case server/new cfg router of
          Err _ ->
            let _fr = router-destroy router in
            11
          Ok srv ->
            let _r1 = server/bind-inline-route srv 1 200 "text/plain" "Hello, World!" in
            let _r2 = server/bind-inline-route srv 2 200 "application/json" "{\"message\":\"Hello, World!\"}" in
            let _r3 = server/bind-param-route srv 3 200 "text/plain" "user:" "" in
            let port = server/port srv in
            let ok-port = write-port-file "__PORT_FILE__" port in
            let ok-served = if ok-port then serve-loop srv __TARGET_REQS__ 10000 else False in
            let _fs = server/destroy srv in
            let _fr = router-destroy router in
            if ok-served then 0 else 12
"#;

#[derive(Debug, Clone)]
pub struct ConformanceConfig {
    pub repo_root: PathBuf,
    pub suites: Vec<String>,
    pub release: bool,
    pub timeout_secs: u64,
    pub cinch: Option<String>,
    pub skip_curl_probe: bool,
    pub only_curl_probe: bool,
    pub json_mode: bool,
    pub json_out: Option<PathBuf>,
}

fn get_repo_revision(repo_root: &Path) -> JsonValue {
    let mut git_commit = "unknown".to_string();
    let mut jj_change_id = "unknown".to_string();
    let mut jj_parent_commit = "unknown".to_string();

    if which("jj").is_some() {
        let root_s = repo_root.to_string_lossy().into_owned();
        if let Ok(p) = run_cmd(
            "jj",
            &[
                "-R".to_string(),
                root_s.clone(),
                "log".to_string(),
                "-r".to_string(),
                "@".to_string(),
                "--no-graph".to_string(),
                "-T".to_string(),
                "commit_id ++ \"\\n\" ++ change_id ++ \"\\n\"".to_string(),
            ],
            None,
            &[],
        ) {
            if p.returncode == 0 {
                let lines: Vec<&str> = p
                    .stdout
                    .lines()
                    .map(|l| l.trim())
                    .filter(|l| !l.is_empty())
                    .collect();
                if lines.len() >= 2 {
                    git_commit = lines[0].to_string();
                    jj_change_id = lines[1].to_string();
                }
            }
        }
        if let Ok(p2) = run_cmd(
            "jj",
            &[
                "-R".to_string(),
                root_s,
                "log".to_string(),
                "-r".to_string(),
                "@-".to_string(),
                "--no-graph".to_string(),
                "-T".to_string(),
                "commit_id ++ \"\\n\"".to_string(),
            ],
            None,
            &[],
        ) {
            if p2.returncode == 0 {
                if let Some(first) = p2.stdout.lines().find(|l| !l.trim().is_empty()) {
                    jj_parent_commit = first.trim().to_string();
                }
            }
        }
    } else if which("git").is_some() {
        if let Ok(p) = run_cmd(
            "git",
            &[
                "-C".to_string(),
                repo_root.to_string_lossy().into_owned(),
                "rev-parse".to_string(),
                "HEAD".to_string(),
            ],
            None,
            &[],
        ) {
            if p.returncode == 0 && !p.stdout.trim().is_empty() {
                git_commit = p.stdout.trim().to_string();
            }
        }
    }

    JsonValue::object(vec![
        ("git_commit", JsonValue::from(git_commit)),
        ("jj_change_id", JsonValue::from(jj_change_id)),
        ("jj_parent_commit", JsonValue::from(jj_parent_commit)),
    ])
}

fn get_host_environment() -> JsonValue {
    let sys_name = host_system_name();
    let release = host_kernel_release();
    let arch = host_machine_name();
    let mut cpu = arch.clone();
    let mut mem_gib = JsonValue::Null;

    if sys_name == "Darwin" {
        if let Ok(p) = run_cmd(
            "sysctl",
            &["-n".to_string(), "machdep.cpu.brand_string".to_string()],
            None,
            &[],
        ) {
            if p.returncode == 0 && !p.stdout.trim().is_empty() {
                cpu = p.stdout.trim().to_string();
            }
        }
        if let Ok(p) = run_cmd(
            "sysctl",
            &["-n".to_string(), "hw.memsize".to_string()],
            None,
            &[],
        ) {
            if p.returncode == 0 {
                if let Ok(b) = p.stdout.trim().parse::<u64>() {
                    mem_gib = JsonValue::Float(round_digits(b as f64 / (1024.0 * 1024.0 * 1024.0), 1));
                }
            }
        }
    }

    JsonValue::object(vec![
        ("os", JsonValue::from(format!("{sys_name}-{release}-{arch}"))),
        ("kernel", JsonValue::from(format!("{sys_name} {release}"))),
        ("arch", JsonValue::from(arch)),
        ("cpu", JsonValue::from(cpu)),
        ("logical_cores", JsonValue::from(logical_cores())),
        ("memory_gib", mem_gib),
        ("runner", JsonValue::from("cinch-http-conformance (rust-std)")),
        ("timestamp_utc", JsonValue::from(utc_timestamp_z())),
    ])
}

fn parse_test_line(line: &str) -> Option<(String, String)> {
    let rest = line.trim().strip_prefix("test ")?;
    let (name, status) = rest.rsplit_once(" ... ")?;
    let name = name.trim();
    let status = status.trim();
    if name.is_empty()
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | ':' | '.' | '-'))
    {
        return None;
    }
    if matches!(status, "ok" | "FAILED" | "ignored") {
        Some((name.to_string(), status.to_string()))
    } else {
        None
    }
}

fn parse_summary_line(stdout: &str) -> Option<(usize, usize, usize, f64)> {
    for line in stdout.lines() {
        let Some(idx) = line.find("test result:") else {
            continue;
        };
        let rest = &line[idx + "test result:".len()..].trim_start();
        let after_status = rest
            .strip_prefix("ok.")
            .or_else(|| rest.strip_prefix("FAILED."))?;
        let parts: Vec<&str> = after_status.split(';').map(|s| s.trim()).collect();
        if parts.len() < 6 {
            continue;
        }
        let passed = parts[0].strip_suffix(" passed")?.trim().parse::<usize>().ok()?;
        let failed = parts[1].strip_suffix(" failed")?.trim().parse::<usize>().ok()?;
        let ignored = parts[2].strip_suffix(" ignored")?.trim().parse::<usize>().ok()?;
        let finished = parts[5]
            .strip_prefix("finished in ")?
            .strip_suffix('s')?
            .trim()
            .parse::<f64>()
            .ok()?;
        return Some((passed, failed, ignored, finished));
    }
    None
}

fn sum_nonzero_leaks(combined: &str) -> u64 {
    let mut total = 0u64;
    let mut rest = combined;
    while let Some(idx) = rest.find("leaked=") {
        let after = &rest[idx + "leaked=".len()..];
        let end = after
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(after.len());
        if end > 0 {
            if let Ok(n) = after[..end].parse::<u64>() {
                if n > 0 {
                    total += n;
                }
            }
        }
        rest = &after[end..];
    }
    total
}

fn detect_exit_73(combined: &str) -> bool {
    combined.contains("Some(73)")
        || combined.contains("status=73")
        || combined.contains("exit 73")
        || combined.contains("exit code 73")
        || combined.contains("exited with 73")
        || combined.contains("exited with code 73")
}

fn detect_fault(combined: &str) -> bool {
    let lower = combined.to_lowercase();
    for pat in [
        "sigsegv",
        "sigbus",
        "sigabrt",
        "sigill",
        "segmentation fault",
        "bus error",
        "abort trap",
    ] {
        if lower.contains(pat) {
            return true;
        }
    }
    for sig in ["signal: 4", "signal: 6", "signal: 10", "signal: 11"] {
        if let Some(idx) = lower.find(sig) {
            let after = &lower[idx + sig.len()..];
            if !after
                .chars()
                .next()
                .map(|c| c.is_ascii_alphanumeric())
                .unwrap_or(false)
            {
                return true;
            }
        }
    }
    false
}

fn run_suite(suite: &SuiteSpec, repo_root: &Path, release: bool, timeout_s: u64) -> JsonValue {
    let seed_dir = repo_root.join("seed");
    let manifest = seed_dir.join("Cargo.toml");
    let mut args = vec![
        "test".to_string(),
        "--manifest-path".to_string(),
        manifest.to_string_lossy().into_owned(),
        "--test".to_string(),
        suite.target.to_string(),
    ];
    if release {
        args.push("--release".to_string());
    }
    let min_stack = env::var("RUST_MIN_STACK").unwrap_or_else(|_| "67108864".to_string());
    let extra_env = [
        ("CINCH_RC_DEBUG", "1"),
        ("CINCH_LEAK_CHECK", "1"),
        ("RUST_MIN_STACK", min_stack.as_str()),
    ];

    let proc = run_cmd_timeout(
        "cargo",
        &args,
        Some(&seed_dir),
        &extra_env,
        Some(Duration::from_secs(timeout_s)),
    );
    let (returncode, stdout, stderr, timed_out, elapsed_s) = match proc {
        Ok(p) => (p.returncode, p.stdout, p.stderr, p.timed_out, p.elapsed_secs),
        Err(e) => (-1, String::new(), e, false, 0.0),
    };

    let mut tests_detail: Vec<JsonValue> = Vec::new();
    let mut passed_count = 0usize;
    let mut failed_count = 0usize;
    let mut ignored_count = 0usize;
    for line in stdout.lines() {
        if let Some((name, status)) = parse_test_line(line) {
            match status.as_str() {
                "ok" => passed_count += 1,
                "FAILED" => failed_count += 1,
                "ignored" => ignored_count += 1,
                _ => {}
            }
            tests_detail.push(JsonValue::object(vec![
                ("name", JsonValue::from(name)),
                ("status", JsonValue::from(status)),
            ]));
        }
    }

    let mut harness_elapsed: Option<f64> = None;
    if let Some((p, f, i, secs)) = parse_summary_line(&stdout) {
        passed_count = p;
        failed_count = f;
        ignored_count = i;
        harness_elapsed = Some(round_digits(secs, 3));
    }

    let combined = format!("{stdout}\n{stderr}");
    let leaks_detected = sum_nonzero_leaks(&combined);
    let exit_73_detected = detect_exit_73(&combined) || returncode == 73;
    let fault_detected = detect_fault(&combined) || (returncode < 0 && !timed_out);

    let suite_passed = !timed_out
        && returncode == 0
        && failed_count == 0
        && passed_count > 0
        && leaks_detected == 0
        && !exit_73_detected
        && !fault_detected;

    let mut entries = vec![
        ("index", JsonValue::from(suite.index)),
        ("domain", JsonValue::from(suite.domain)),
        ("target", JsonValue::from(suite.target)),
        ("rfc_scope", JsonValue::from(suite.rfc_scope)),
        ("vectors_and_chaos", JsonValue::from(suite.vectors_and_chaos)),
        ("passed", JsonValue::Bool(suite_passed)),
        ("returncode", JsonValue::from(returncode)),
        ("timed_out", JsonValue::Bool(timed_out)),
        ("tests_passed", JsonValue::from(passed_count)),
        ("tests_failed", JsonValue::from(failed_count)),
        ("tests_ignored", JsonValue::from(ignored_count)),
        (
            "tests_total",
            JsonValue::from(passed_count + failed_count + ignored_count),
        ),
        ("wall_seconds", JsonValue::Float(round_digits(elapsed_s, 3))),
        (
            "harness_seconds",
            harness_elapsed.map(JsonValue::Float).unwrap_or(JsonValue::Null),
        ),
        ("leaks_detected", JsonValue::from(leaks_detected)),
        ("exit_73_detected", JsonValue::Bool(exit_73_detected)),
        ("fault_detected", JsonValue::Bool(fault_detected)),
        ("rc_leak_checked", JsonValue::Bool(true)),
        ("tests", JsonValue::Array(tests_detail)),
    ];
    if !suite_passed {
        let tail = |s: &str| {
            let lines: Vec<&str> = s.lines().collect();
            let start = lines.len().saturating_sub(40);
            lines[start..].join("\n")
        };
        entries.push(("stdout_tail", JsonValue::from(tail(&stdout))));
        entries.push(("stderr_tail", JsonValue::from(tail(&stderr))));
    }
    JsonValue::object(entries)
}

fn detect_external_tools() -> Vec<JsonValue> {
    let mut tools = Vec::new();
    for &(name, ver_args) in EXTERNAL_TOOLS {
        let Some(path) = which(name) else {
            tools.push(JsonValue::object(vec![
                ("tool", JsonValue::from(name)),
                ("available", JsonValue::Bool(false)),
                ("path", JsonValue::Null),
                ("version", JsonValue::Null),
                ("features", JsonValue::Array(vec![])),
            ]));
            continue;
        };
        let args: Vec<String> = ver_args.iter().map(|s| s.to_string()).collect();
        let mut version_line = String::new();
        let mut features: Vec<JsonValue> = Vec::new();
        match run_cmd_timeout(
            &path.to_string_lossy(),
            &args,
            None,
            &[],
            Some(Duration::from_secs(10)),
        ) {
            Ok(p) => {
                let out = format!("{}\n{}", p.stdout, p.stderr);
                let lines: Vec<&str> = out
                    .lines()
                    .map(|l| l.trim())
                    .filter(|l| !l.is_empty())
                    .collect();
                if let Some(first) = lines.first() {
                    version_line = first.to_string();
                }
                if name == "curl" {
                    for ln in &lines {
                        if let Some(rest) = ln.strip_prefix("Features:") {
                            features = rest
                                .split_whitespace()
                                .map(JsonValue::from)
                                .collect();
                        }
                    }
                }
            }
            Err(e) => {
                version_line = format!("error probing version: {e}");
            }
        }
        tools.push(JsonValue::object(vec![
            ("tool", JsonValue::from(name)),
            ("available", JsonValue::Bool(true)),
            ("path", JsonValue::from(path.to_string_lossy().into_owned())),
            ("version", JsonValue::from(version_line)),
            ("features", JsonValue::Array(features)),
        ]));
    }
    tools
}

struct CurlProbeSpec {
    name: &'static str,
    protocol: &'static str,
    args: &'static [&'static str],
    path: &'static str,
    expect_status: &'static str,
    expect_substrings: &'static [&'static str],
}

fn run_live_curl_probe(
    repo_root: &Path,
    cinch_bin: Option<&str>,
    curl_info: Option<&JsonValue>,
) -> JsonValue {
    let curl_avail = curl_info
        .and_then(|c| c.get("available"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    if !curl_avail {
        return JsonValue::object(vec![
            ("executed", JsonValue::Bool(false)),
            ("passed", JsonValue::Bool(true)),
            ("skipped", JsonValue::Bool(true)),
            ("reason", JsonValue::from("curl not found in PATH")),
            ("checks", JsonValue::Array(vec![])),
        ]);
    }
    let Some(cinch_bin) = cinch_bin else {
        return JsonValue::object(vec![
            ("executed", JsonValue::Bool(false)),
            ("passed", JsonValue::Bool(false)),
            ("skipped", JsonValue::Bool(false)),
            (
                "reason",
                JsonValue::from("cinch compiler binary not found (build seed first)"),
            ),
            ("checks", JsonValue::Array(vec![])),
        ]);
    };

    let curl_path = curl_info
        .and_then(|c| c.get("path"))
        .and_then(|v| v.as_str())
        .unwrap_or("curl");
    let supports_h2 = curl_info
        .and_then(|c| c.get("features"))
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().any(|x| x.as_str() == Some("HTTP2")))
        .unwrap_or(false);

    let mut probe_specs = vec![
        CurlProbeSpec {
            name: "curl_http1_1_plaintext",
            protocol: "HTTP/1.1",
            args: &["-sS", "-i", "--max-time", "5", "--http1.1"],
            path: "/plaintext",
            expect_status: "HTTP/1.1 200 OK",
            expect_substrings: &["Hello, World!", "Alt-Svc: h3=", "Date: "],
        },
        CurlProbeSpec {
            name: "curl_http1_1_json",
            protocol: "HTTP/1.1",
            args: &["-sS", "-i", "--max-time", "5", "--http1.1"],
            path: "/json",
            expect_status: "HTTP/1.1 200 OK",
            expect_substrings: &["application/json", "{\"message\":\"Hello, World!\"}"],
        },
        CurlProbeSpec {
            name: "curl_http1_1_radix_param",
            protocol: "HTTP/1.1",
            args: &["-sS", "-i", "--max-time", "5", "--http1.1"],
            path: "/users/42",
            expect_status: "HTTP/1.1 200 OK",
            expect_substrings: &["user:42"],
        },
    ];
    if supports_h2 {
        probe_specs.push(CurlProbeSpec {
            name: "curl_http2_prior_knowledge_plaintext",
            protocol: "HTTP/2 (h2c)",
            args: &["-sS", "-i", "--max-time", "5", "--http2-prior-knowledge"],
            path: "/plaintext",
            expect_status: "HTTP/2 200",
            expect_substrings: &["Hello, World!"],
        });
    }

    let t0 = Instant::now();
    let tmp = match TempDir::new("cinch_w7_curl_probe_") {
        Ok(t) => t,
        Err(e) => {
            return JsonValue::object(vec![
                ("executed", JsonValue::Bool(false)),
                ("passed", JsonValue::Bool(false)),
                ("skipped", JsonValue::Bool(false)),
                ("reason", JsonValue::from(e)),
                ("checks", JsonValue::Array(vec![])),
            ]);
        }
    };
    let port_file = tmp.path().join("probe.port");
    let main_cinch = tmp.path().join("Main.cinch");
    let probe_bin = tmp.path().join("curl-probe-server");

    let src = LIVE_CURL_PROBE_CINCH
        .replace("__PORT_FILE__", &port_file.to_string_lossy())
        .replace("__TARGET_REQS__", &probe_specs.len().to_string());
    if let Err(e) = fs::write(&main_cinch, src) {
        return JsonValue::object(vec![
            ("executed", JsonValue::Bool(false)),
            ("passed", JsonValue::Bool(false)),
            ("skipped", JsonValue::Bool(false)),
            ("reason", JsonValue::from(format!("write Main.cinch: {e}"))),
            ("checks", JsonValue::Array(vec![])),
        ]);
    }

    let build_args = vec![
        "build".to_string(),
        main_cinch.to_string_lossy().into_owned(),
        "-o".to_string(),
        probe_bin.to_string_lossy().into_owned(),
    ];
    let build_res = run_cmd_timeout(
        cinch_bin,
        &build_args,
        Some(repo_root),
        &[("RUST_MIN_STACK", "67108864")],
        Some(Duration::from_secs(120)),
    );
    match build_res {
        Ok(bp) if bp.returncode == 0 && probe_bin.is_file() => {}
        Ok(bp) => {
            let trimmed = bp.stderr.trim();
            let tail_start = trimmed.len().saturating_sub(1000);
            return JsonValue::object(vec![
                ("executed", JsonValue::Bool(true)),
                ("passed", JsonValue::Bool(false)),
                ("skipped", JsonValue::Bool(false)),
                (
                    "reason",
                    JsonValue::from(format!(
                        "failed to build live curl probe server (exit {})",
                        bp.returncode
                    )),
                ),
                ("build_stderr", JsonValue::from(&trimmed[tail_start..])),
                ("checks", JsonValue::Array(vec![])),
                (
                    "wall_seconds",
                    JsonValue::Float(round_digits(t0.elapsed().as_secs_f64(), 3)),
                ),
            ]);
        }
        Err(e) => {
            return JsonValue::object(vec![
                ("executed", JsonValue::Bool(true)),
                ("passed", JsonValue::Bool(false)),
                ("skipped", JsonValue::Bool(false)),
                ("reason", JsonValue::from(e)),
                ("checks", JsonValue::Array(vec![])),
                (
                    "wall_seconds",
                    JsonValue::Float(round_digits(t0.elapsed().as_secs_f64(), 3)),
                ),
            ]);
        }
    }

    let mut srv = match Command::new(&probe_bin)
        .env("CINCH_RC_DEBUG", "1")
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_HEAP_LIMIT", "128M")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            return JsonValue::object(vec![
                ("executed", JsonValue::Bool(true)),
                ("passed", JsonValue::Bool(false)),
                ("skipped", JsonValue::Bool(false)),
                ("reason", JsonValue::from(format!("spawn probe server: {e}"))),
                ("checks", JsonValue::Array(vec![])),
                (
                    "wall_seconds",
                    JsonValue::Float(round_digits(t0.elapsed().as_secs_f64(), 3)),
                ),
            ]);
        }
    };

    let mut srv_out_pipe = srv.stdout.take().unwrap();
    let mut srv_err_pipe = srv.stderr.take().unwrap();
    let out_handle = thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = srv_out_pipe.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    });
    let err_handle = thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = srv_err_pipe.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    });

    let mut port: Option<u16> = None;
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if port_file.is_file() {
            if let Ok(raw) = fs::read_to_string(&port_file) {
                if let Ok(p) = raw.trim().parse::<u16>() {
                    if p > 0 {
                        port = Some(p);
                        break;
                    }
                }
            }
        }
        if let Ok(Some(_)) = srv.try_wait() {
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }

    let Some(port) = port else {
        let _ = srv.kill();
        let _ = srv.wait();
        let srv_out = out_handle.join().unwrap_or_default();
        let srv_err = err_handle.join().unwrap_or_default();
        return JsonValue::object(vec![
            ("executed", JsonValue::Bool(true)),
            ("passed", JsonValue::Bool(false)),
            ("skipped", JsonValue::Bool(false)),
            (
                "reason",
                JsonValue::from("live probe server did not publish bound loopback port"),
            ),
            ("server_stdout", JsonValue::from(srv_out.trim())),
            ("server_stderr", JsonValue::from(srv_err.trim())),
            ("checks", JsonValue::Array(vec![])),
            (
                "wall_seconds",
                JsonValue::Float(round_digits(t0.elapsed().as_secs_f64(), 3)),
            ),
        ]);
    };

    let mut checks: Vec<JsonValue> = Vec::new();
    let mut all_checks_ok = true;
    for spec in &probe_specs {
        let url = format!("http://127.0.0.1:{port}{}", spec.path);
        let mut cargs: Vec<String> = spec.args.iter().map(|s| s.to_string()).collect();
        cargs.push(url);
        let (rc, stdout, stderr) = match run_cmd_timeout(
            curl_path,
            &cargs,
            None,
            &[],
            Some(Duration::from_secs(10)),
        ) {
            Ok(p) => (p.returncode, p.stdout, p.stderr),
            Err(e) => (-1, String::new(), e),
        };
        let status_ok = stdout.contains(spec.expect_status);
        let missing: Vec<JsonValue> = spec
            .expect_substrings
            .iter()
            .filter(|s| !stdout.contains(**s))
            .map(|s| JsonValue::from(*s))
            .collect();
        let chk_ok = rc == 0 && status_ok && missing.is_empty();
        if !chk_ok {
            all_checks_ok = false;
        }
        checks.push(JsonValue::object(vec![
            ("name", JsonValue::from(spec.name)),
            ("protocol", JsonValue::from(spec.protocol)),
            (
                "url",
                JsonValue::from(format!("http://127.0.0.1:<ephemeral>{}", spec.path)),
            ),
            ("returncode", JsonValue::from(rc)),
            ("status_matched", JsonValue::Bool(status_ok)),
            ("missing_substrings", JsonValue::Array(missing)),
            ("passed", JsonValue::Bool(chk_ok)),
            ("stderr", JsonValue::from(stderr.trim())),
        ]));
    }

    let wait_deadline = Instant::now() + Duration::from_secs(10);
    let srv_rc = loop {
        match srv.try_wait() {
            Ok(Some(st)) => break exit_code_from_status(&st),
            Ok(None) => {
                if Instant::now() >= wait_deadline {
                    let _ = srv.kill();
                    break srv
                        .wait()
                        .map(|s| exit_code_from_status(&s))
                        .unwrap_or(-1);
                }
                thread::sleep(Duration::from_millis(20));
            }
            Err(_) => {
                let _ = srv.kill();
                break -1;
            }
        }
    };
    let _srv_out = out_handle.join().unwrap_or_default();
    let srv_err = err_handle.join().unwrap_or_default();

    let leak_clean = srv_err.contains("cinch-leak: live=0 immortal=0 leaked=0");
    let exit_73 = srv_rc == 73 || detect_exit_73(&srv_err);
    let overall_ok =
        all_checks_ok && checks.len() == probe_specs.len() && srv_rc == 0 && leak_clean && !exit_73;

    JsonValue::object(vec![
        ("executed", JsonValue::Bool(true)),
        ("passed", JsonValue::Bool(overall_ok)),
        ("skipped", JsonValue::Bool(false)),
        ("server_returncode", JsonValue::from(srv_rc)),
        ("server_leak_clean", JsonValue::Bool(leak_clean)),
        ("server_exit_73", JsonValue::Bool(exit_73)),
        ("server_stderr", JsonValue::from(srv_err.trim())),
        ("checks", JsonValue::Array(checks)),
        (
            "wall_seconds",
            JsonValue::Float(round_digits(t0.elapsed().as_secs_f64(), 3)),
        ),
    ])
}

pub fn print_human_report(summary: &JsonValue) {
    println!("Cinch High-Throughput Engine — Wave 7 Protocol Conformance, Fuzzing & Chaos Suite");
    println!("{}", "=".repeat(116));
    println!(
        "{:>2}  {:<20} {:<34} {:>9} {:>9} {:>6} {:>6} {:>8}",
        "#", "Suite Target", "Domain", "Tests", "Time(s)", "Leaks", "Faults", "Status"
    );
    println!("{}", "-".repeat(116));
    if let Some(suites) = summary.get("suites").and_then(|v| v.as_array()) {
        for r in suites {
            let idx = r.get("index").and_then(|v| v.as_u64()).unwrap_or(0);
            let target = r.get("target").and_then(|v| v.as_str()).unwrap_or("");
            let domain = r.get("domain").and_then(|v| v.as_str()).unwrap_or("");
            let tp = r.get("tests_passed").and_then(|v| v.as_u64()).unwrap_or(0);
            let tt = r.get("tests_total").and_then(|v| v.as_u64()).unwrap_or(0);
            let tests_str = format!("{tp}/{tt}");
            let wall = r.get("wall_seconds").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let leaks = r
                .get("leaks_detected")
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
            let faults = usize::from(
                r.get("fault_detected")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
            ) + usize::from(
                r.get("exit_73_detected")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
            );
            let passed = r.get("passed").and_then(|v| v.as_bool()).unwrap_or(false);
            let timed_out = r
                .get("timed_out")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let status = if passed {
                "PASS"
            } else if timed_out {
                "TIMEOUT"
            } else {
                "FAIL"
            };
            println!(
                "{idx:>2}  {target:<20} {domain:<34} {tests_str:>9} {wall:>9.2} {leaks:>6} {faults:>6} {status:>8}"
            );
        }
    }
    println!("{}", "-".repeat(116));
    if let Some(tot) = summary.get("totals") {
        let sp = tot.get("suites_passed").and_then(|v| v.as_u64()).unwrap_or(0);
        let st = tot.get("suites_total").and_then(|v| v.as_u64()).unwrap_or(0);
        let suites_str = format!("{sp}/{st} suites passed");
        let tp = tot.get("tests_passed").and_then(|v| v.as_u64()).unwrap_or(0);
        let tt = tot.get("tests_total").and_then(|v| v.as_u64()).unwrap_or(0);
        let tests_tot_str = format!("{tp}/{tt}");
        let wall = tot
            .get("wall_seconds")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0);
        let leaks = tot
            .get("leaks_detected")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let faults = tot
            .get("faults_detected")
            .and_then(|v| v.as_u64())
            .unwrap_or(0)
            + tot
                .get("exit_73_detected")
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
        let overall = if summary
            .get("passed")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            "PASS"
        } else {
            "FAIL"
        };
        println!(
            "    {:<20} {:<34} {:>9} {:>9.2} {:>6} {:>6} {:>8}",
            "TOTAL", suites_str, tests_tot_str, wall, leaks, faults, overall
        );
    }
    println!("{}", "=".repeat(116));

    println!("\nExternal Interop Tool Availability:");
    if let Some(tools) = summary.get("external_tools").and_then(|v| v.as_array()) {
        for t in tools {
            let tool = t.get("tool").and_then(|v| v.as_str()).unwrap_or("");
            if t.get("available").and_then(|v| v.as_bool()).unwrap_or(false) {
                let path = t.get("path").and_then(|v| v.as_str()).unwrap_or("");
                let ver = t.get("version").and_then(|v| v.as_str()).unwrap_or("");
                println!("  [FOUND]   {tool:<16} {path} ({ver})");
            } else {
                println!("  [MISSING] {tool:<16} not installed in PATH");
            }
        }
    }

    if let Some(probe) = summary.get("live_curl_probe") {
        println!("\nLive External `curl` Interop Probe:");
        if probe.get("skipped").and_then(|v| v.as_bool()).unwrap_or(false) {
            let reason = probe.get("reason").and_then(|v| v.as_str()).unwrap_or("");
            println!("  [SKIP] {reason}");
        } else {
            if let Some(reason) = probe.get("reason").and_then(|v| v.as_str()) {
                println!("  [INFO] {reason}");
            }
            if let Some(b_err) = probe.get("build_stderr").and_then(|v| v.as_str()) {
                if !b_err.is_empty() {
                    println!("  [BUILD STDERR] {b_err}");
                }
            }
            if let Some(chks) = probe.get("checks").and_then(|v| v.as_array()) {
                for chk in chks {
                    let ok = chk.get("passed").and_then(|v| v.as_bool()).unwrap_or(false);
                    let st = if ok { "PASS" } else { "FAIL" };
                    let name = chk.get("name").and_then(|v| v.as_str()).unwrap_or("");
                    let proto = chk.get("protocol").and_then(|v| v.as_str()).unwrap_or("");
                    let url = chk.get("url").and_then(|v| v.as_str()).unwrap_or("");
                    let extra = if ok {
                        String::new()
                    } else {
                        format!(
                            " rc={} status_ok={} missing={}",
                            chk.get("returncode").and_then(|v| v.as_i64()).unwrap_or(-1),
                            chk.get("status_matched")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false),
                            chk.get("missing_substrings")
                                .map(|v| v.to_string_compact())
                                .unwrap_or_else(|| "[]".to_string())
                        )
                    };
                    println!("  [{st}] {name:<38} {proto:<14} {url}{extra}");
                }
            }
            let leak_str = if probe
                .get("server_leak_clean")
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
            {
                "leaked=0"
            } else {
                "LEAK/MISSING"
            };
            let rc = probe
                .get("server_returncode")
                .map(|v| v.to_string_compact())
                .unwrap_or_else(|| "null".to_string());
            let wall = probe
                .get("wall_seconds")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0);
            println!(
                "  Server teardown: exit={rc} CINCH_RC_DEBUG=1 CINCH_LEAK_CHECK=1 ({leak_str}) in {wall:.2}s"
            );
            if !probe.get("passed").and_then(|v| v.as_bool()).unwrap_or(false) {
                if let Some(se) = probe.get("server_stderr").and_then(|v| v.as_str()) {
                    if !se.is_empty() {
                        println!("  [SERVER STDERR] {se}");
                    }
                }
            }
        }
    }

    let overall = summary
        .get("passed")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    println!(
        "\nOverall Wave 7 Conformance Gate: {}",
        if overall { "PASS" } else { "FAIL" }
    );
}

pub fn run_conformance(cfg: &ConformanceConfig) -> i32 {
    let repo_root = canonicalize_or_self(&cfg.repo_root);
    let selected: Vec<SuiteSpec> = if cfg.only_curl_probe {
        Vec::new()
    } else if !cfg.suites.is_empty() {
        let known: BTreeSet<&str> = SUITES.iter().map(|s| s.target).collect();
        let want: BTreeSet<&str> = cfg.suites.iter().map(|s| s.as_str()).collect();
        let unknown: Vec<&str> = want.difference(&known).copied().collect();
        if !unknown.is_empty() {
            eprintln!("error: unknown suite target(s): {}", unknown.join(", "));
            return 2;
        }
        SUITES
            .iter()
            .copied()
            .filter(|s| want.contains(s.target))
            .collect()
    } else {
        SUITES.to_vec()
    };

    let overall_t0 = Instant::now();
    let mut suite_results: Vec<JsonValue> = Vec::new();
    for spec in &selected {
        if !cfg.json_mode {
            eprintln!(
                "[{:02}/{:02}] Running {} ({})...",
                spec.index,
                SUITES.len(),
                spec.target,
                spec.domain
            );
        }
        let res = run_suite(spec, &repo_root, cfg.release, cfg.timeout_secs);
        if !cfg.json_mode {
            let st = if res.get("passed").and_then(|v| v.as_bool()).unwrap_or(false) {
                "PASS"
            } else {
                "FAIL"
            };
            eprintln!(
                "        -> {st}: {}/{} passed in {:.2}s (leaks={}, exit73={})",
                res.get("tests_passed").and_then(|v| v.as_u64()).unwrap_or(0),
                res.get("tests_total").and_then(|v| v.as_u64()).unwrap_or(0),
                res.get("wall_seconds").and_then(|v| v.as_f64()).unwrap_or(0.0),
                res.get("leaks_detected").and_then(|v| v.as_u64()).unwrap_or(0),
                res.get("exit_73_detected")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false)
            );
        }
        suite_results.push(res);
    }

    let external_tools = detect_external_tools();
    let curl_info = external_tools
        .iter()
        .find(|t| t.get("tool").and_then(|v| v.as_str()) == Some("curl"));
    let cinch_bin = resolve_cinch_bin_optional(cfg.cinch.as_deref(), &repo_root);

    let live_probe = if cfg.skip_curl_probe {
        JsonValue::object(vec![
            ("executed", JsonValue::Bool(false)),
            ("passed", JsonValue::Bool(true)),
            ("skipped", JsonValue::Bool(true)),
            ("reason", JsonValue::from("skipped via --skip-curl-probe")),
            ("checks", JsonValue::Array(vec![])),
        ])
    } else {
        if !cfg.json_mode {
            eprintln!("[INTEROP] Running live external curl probe against Net.Http.Server...");
        }
        run_live_curl_probe(&repo_root, cinch_bin.as_deref(), curl_info)
    };

    let total_wall = round_digits(overall_t0.elapsed().as_secs_f64(), 3);
    let suites_total = suite_results.len();
    let suites_passed = suite_results
        .iter()
        .filter(|r| r.get("passed").and_then(|v| v.as_bool()).unwrap_or(false))
        .count();
    let suites_failed = suites_total - suites_passed;
    let sum_u64 = |k: &str| -> u64 {
        suite_results
            .iter()
            .filter_map(|r| r.get(k).and_then(|v| v.as_u64()))
            .sum()
    };
    let tests_total = sum_u64("tests_total");
    let tests_passed = sum_u64("tests_passed");
    let tests_failed = sum_u64("tests_failed");
    let tests_ignored = sum_u64("tests_ignored");
    let probe_skipped = live_probe
        .get("skipped")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let probe_leak_clean = live_probe
        .get("server_leak_clean")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let leaks_detected =
        sum_u64("leaks_detected") + if probe_skipped || probe_leak_clean { 0 } else { 1 };
    let exit_73_detected = suite_results
        .iter()
        .filter(|r| {
            r.get("exit_73_detected")
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
        })
        .count() as u64
        + if live_probe
            .get("server_exit_73")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            1
        } else {
            0
        };
    let faults_detected = suite_results
        .iter()
        .filter(|r| {
            r.get("fault_detected")
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
        })
        .count() as u64;

    let overall_passed = suites_failed == 0
        && tests_failed == 0
        && leaks_detected == 0
        && exit_73_detected == 0
        && faults_detected == 0
        && live_probe
            .get("passed")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

    let totals = JsonValue::object(vec![
        ("suites_total", JsonValue::from(suites_total)),
        ("suites_passed", JsonValue::from(suites_passed)),
        ("suites_failed", JsonValue::from(suites_failed)),
        ("tests_total", JsonValue::from(tests_total)),
        ("tests_passed", JsonValue::from(tests_passed)),
        ("tests_failed", JsonValue::from(tests_failed)),
        ("tests_ignored", JsonValue::from(tests_ignored)),
        ("leaks_detected", JsonValue::from(leaks_detected)),
        ("exit_73_detected", JsonValue::from(exit_73_detected)),
        ("faults_detected", JsonValue::from(faults_detected)),
        ("wall_seconds", JsonValue::Float(total_wall)),
    ]);

    let summary = JsonValue::object(vec![
        ("schema_version", JsonValue::from(1)),
        ("wave", JsonValue::from("W7-conformance")),
        ("passed", JsonValue::Bool(overall_passed)),
        ("repo_root", JsonValue::from(repo_root.to_string_lossy().into_owned())),
        ("revision", get_repo_revision(&repo_root)),
        ("environment", get_host_environment()),
        (
            "cinch_bin",
            cinch_bin
                .map(JsonValue::from)
                .unwrap_or(JsonValue::Null),
        ),
        ("release_mode", JsonValue::Bool(cfg.release)),
        ("totals", totals),
        ("suites", JsonValue::Array(suite_results)),
        ("external_tools", JsonValue::Array(external_tools)),
        ("live_curl_probe", live_probe),
    ]);

    if let Some(ref out_path) = cfg.json_out {
        if let Some(parent) = out_path.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = fs::create_dir_all(parent);
            }
        }
        let _ = fs::write(out_path, format!("{}\n", summary.to_string_pretty()));
    }

    if cfg.json_mode {
        println!("{}", summary.to_string_pretty());
    } else {
        print_human_report(&summary);
    }

    if overall_passed {
        0
    } else {
        1
    }
}
