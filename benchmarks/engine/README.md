# Cinch Engine Benchmark, LLVM IR Audit & Formal-Gate Harness (Waves 1–7)

Reproducible Wave 1–6 microbenchmark suite, pure-Cinch LLVM IR & native Mach-O/ELF machine-code register-spill auditor (`Engine.Audit` / `seed/tests/engine_codegen_audit.rs`), Linux hardware-counter capture, external HTTP/KV load-generator driver, baseline regression checker, world-record performance report (`world_record_report.md`), and unified formal-verification gate sweep for the Cinch high-performance engine (`Engine.*`, `Net.*`, `Store.*`, `Stream.*`, `Consensus.*`).

## 1. Prerequisites

Build the release Cinch compiler and runtime:

```bash
cargo build --release --manifest-path seed/Cargo.toml --bin cinch
cargo build --release --manifest-path seed/runtime/Cargo.toml
```

(Or pass `--compiler build/bootstrap/stage3/cinch` once the Stage 3 self-hosted compiler is built.)

## 2. Running Wave 1–6 Microbenchmarks

`benchmarks/engine/microbench.cinch` is a pure Cinch executable that times all Wave 1–6 primitives and protocol/storage/consensus/HTTP-client hot paths (21 metrics) using `Effect.Clock.clock-monotonic-ns` and enforces `engine-thread-alloc-count () == 0` and `engine-thread-atomic-rc-count () == 0` on every single hot loop:

| Metric | Module | Workload | Invariant |
| --- | --- | --- | --- |
| `slab_alloc_free` | `Engine.Mem.Slab.RawSlab` | 500,000 alloc/write/read/free cycles | `allocs == 0`, `atomic_rc == 0` |
| `bump_arena_alloc_reset` | `Engine.Mem.Arena.BumpArena` | 500,000 aligned alloc + 1-write reset cycles | `allocs == 0`, `atomic_rc == 0` |
| `dma_pool_acquire_release` | `Engine.Mem.DmaPool` | 500,000 `%1` linear acquire/touch/release cycles | `allocs == 0`, `atomic_rc == 0` |
| `spsc_ring_batch_push_pop` | `Engine.Ring.Spsc` | 1,000,000 64B `MsgEnvelope`s (64-msg batches) | `allocs == 0`, `atomic_rc == 0` |
| `timer_wheel_sched_cancel` | `Engine.Timer` | 500,000 hierarchical schedule + cancel cycles | `allocs == 0`, `atomic_rc == 0` |
| `simd_scan_crlf` | `Engine.Simd.Scan` | 250,000 × 4 KiB (~1.024 GB) DMA CRLF scan | `allocs == 0`, `atomic_rc == 0` |
| `simd_crc32c_4k` | `Engine.Simd.Crc32c` | 250,000 × 4 KiB (~1.024 GB) HW Castagnoli CRC32C | `allocs == 0`, `atomic_rc == 0` |
| `simd_ws_mask_4k` | `Engine.Simd.Mask` | 250,000 × 4 KiB (~1.024 GB) 128-bit SIMD WS XOR | `allocs == 0`, `atomic_rc == 0` |
| `http_router_lookup` | `Net.Http.Router` | 500,000 static + `:param` radix trie lookups | `allocs == 0`, `atomic_rc == 0` |
| `http1_parse_request` | `Net.Http.V1.Parser` | 500,000 SIMD RFC 9112 request-line + 6-header parses | `allocs == 0`, `atomic_rc == 0` |
| `hpack_encode_decode` | `Net.Http.Hpack.Codec` | 200,000 steady-state 5-header encode + decode cycles | `allocs == 0`, `atomic_rc == 0` |
| `qpack_zero_hol` | `Net.Http.Qpack.Codec` | 200,000 Zero-HOL 5-header encode + decode cycles | `allocs == 0`, `atomic_rc == 0` |
| `tls_aes128_gcm_inplace` | `Net.Tls.Fast` | 2,000 × 16 KiB in-place AES-128-GCM seal + open | `allocs == 0`, `atomic_rc == 0` |
| `quic_varint_and_1rtt` | `Net.Quic.Varint` + `Packet` | 10,000 varint + 1-RTT packet protect + unprotect | `allocs == 0`, `atomic_rc == 0` |
| `resp3_pipeline_parse` | `Store.Kv.Resp` | 100,000 × 16-cmd RESP3 batch parse + resp encode | `allocs == 0`, `atomic_rc == 0` |
| `lsm_blocked_bloom_probe` | `Store.Lsm.Bloom` | 2,000,000 512-bit cache-line Bloom probes | `allocs == 0`, `atomic_rc == 0` |
| `maglev_lookup` | `Net.Http.Proxy.Maglev` | 2,000,000 O(1) consistent-hash lookups (`M=65537`) | `allocs == 0`, `atomic_rc == 0` |
| `wal_crc32c_frame` | `Store.Wal.Format` | 125,000 × 4 KiB hash-chained CRC32C record frames | `allocs == 0`, `atomic_rc == 0` |
| `vsr_header_codec` | `Consensus.Vsr.Protocol` | 1,000,000 64B header + CRC32C encode/validate cycles | `allocs == 0`, `atomic_rc == 0` |

Run the suite and save a structured JSON report (backed by pure-Rust `tools/cinch-gates-bench` via `cinch-engine-bench`):

```bash
./benchmarks/engine/run-suite.sh --out build/engine-bench-report.json
```

Compare against `benchmarks/engine/baselines.json` (exits non-zero if any zero-alloc/atomic-RC invariant fails or throughput regresses beyond threshold):

```bash
./benchmarks/engine/compare-baseline.sh build/engine-bench-report.json
```

To refresh `baselines.json` after intentional performance improvements (refuses if any zero-alloc check failed):

```bash
./benchmarks/engine/compare-baseline.sh build/engine-bench-report.json --update-baseline
```

### Automated Pure-Cinch LLVM IR & Native Binary Register-Spill Audit (`Engine.Audit`)

`packages/stdlib/Engine/Audit.cinch` provides a pure-Cinch, zero-external-tool auditor over `Data.Bytes`, `Data.MachO`, `Data.Elf`, and `Effect.Test` that verifies BOTH:

1. **LLVM IR Hot-Loop & Cold-Path Outlining Audit (`audit-llvm-ir-default`):** **0** `cinch_alloc*`/`cinch_bytes_new` calls, **0** atomic RC ops (`cmpxchg`/`atomicrmw`/`cinch_*_mt`), **0** indirect `cinch_apply`/`__apply` dispatches, and **0** `.shared` cold-path outlining stubs or calls across all 185 hot inner functions in 16 active engine/protocol/storage/consensus/HTTP-client modules (plus optional `Net.Http.Client*` targets), alongside all 4 native hardware/SIMD IR checks (`crc32cb/w/x`, NEON `tbl`/`pshufb`, 128-bit LLVM vector IR, and AES/CLMUL capability).
2. **Native Mach-O/ELF Machine-Code Spill Audit (`audit-native-binary`):** parses the compiled `-O3` binary directly in Cinch and decodes ARM64 (AArch64) and x86_64 machine instructions to enforce **0** vector (`Q`/`D` or `XMM`/`YMM`/`ZMM`) stack spills and **0** `.shared` stubs across the SIMD, HTTP/1.1 response/request, and TLS 1.3 AES-128-GCM/GHASH hot loops.

Run the full pure-Cinch stdlib audit suite (with `CINCH_RC_DEBUG=1 CINCH_LEAK_CHECK=1`, `leaked=0`):

```bash
cargo test --manifest-path seed/Cargo.toml --test engine_codegen_audit -- --nocapture
```

For a small real ARM64 ELF object consumer with positive budgets and independent
vector-spill, GP-spill, call, cold-stub, and missing-symbol refusals, run
`cargo test --manifest-path seed/Cargo.toml --test engine_codegen_audit engine_audit_arm64_elf_fixture_positive_and_refusal_budgets -- --exact`.
This does not replace the full emitted-microbenchmark, Mach-O, ELF image-kind,
or function-section audits above.

See [world_record_report.md](world_record_report.md) for the complete measured Apple M5 Max performance report, LLVM IR audit breakdown, and native ARM64 register-spill counts.

### Linux Hardware Counters (`perf stat`)

On Linux hosts with `perf` installed, pass `--perf` to capture `cycles`, `instructions`, `IPC`, `L1-dcache-load-misses`, `LLC-load-misses`, `branch-misses`, and context switches (`cs`):

```bash
./benchmarks/engine/run-suite.sh --perf --out build/engine-bench-linux.json
```

On macOS or hosts without `perf`, `--perf` reports `status: "skipped"` gracefully without failing the run.

## 3. External HTTP / QUIC / KV / WAL Benchmarks (Waves 3–7)

Target baselines in `benchmarks/engine/baselines.json` track parity with H2O (HTTP/1.1 & HTTP/2), `http.zig` (zero-alloc HTTP/1.1), Cloudflare `quiche` (HTTP/3 & QUIC), and DragonflyDB (share-nothing RESP3 KV).

Pass `--external` along with running server endpoints to invoke installed external load generators (`wrk`, `wrk2`, `h2load`, `redis-benchmark`). Missing tools are reported cleanly as `skipped: tool not installed`:

```bash
# HTTP/1.1 (wrk + wrk2) & HTTP/2 (h2load)
./benchmarks/engine/run-suite.sh --external \
  --http1-url http://127.0.0.1:8080/plaintext \
  --http2-url https://127.0.0.1:8443/plaintext \
  --threads 4 --connections 64 --duration 15 \
  --out build/engine-http-report.json

# Share-nothing RESP3 KV (redis-benchmark)
./benchmarks/engine/run-suite.sh --external \
  --kv-host 127.0.0.1 --kv-port 6379 \
  --connections 64 \
  --out build/engine-kv-report.json
```

## 4. Unified Formal-Verification Gate Sweep

Run the 128-byte cache-line isolation audit (`Engine/Ring/Spsc.cinch`), JPL-strict LRAT primitive proof checks (`Prim/SimdExt.cinch`, `Prim/Wide.cinch`, `Text/Crc64.cinch`), implementation-attached proofs, `verify-codegen` translation validation, and unsafe boundary contract audits (`Prim/Atomic.cinch`, `Prim/Sys/Io/{Linux,Darwin}.cinch`) in a single command:

```bash
./tooling/verification/run-formal-gates.sh --wave-sweep
```

Emit pure machine-readable JSON for CI artifacts:

```bash
./tooling/verification/run-formal-gates.sh --wave-sweep --json
```

The sweep fails closed (exit code 1) if any primitive, cache-line, or syscall boundary audit reports a violation.
