# Compilation modes and tradeoffs

Cinch separates **fast interactive iteration** from **maximum-throughput release builds** while keeping semantic checking and verification boundaries explicit. Rather than forcing every edit-save cycle through monolithic LLVM text emission, Clang, and `ld64`, Cinch provides distinct compilation modes tuned for different points on the compile-time vs. runtime-optimization curve.

Normative module and interface rules live in [`compilation-and-interfaces.md`](compilation-and-interfaces.md). Core representation and LLVM lowering details live in [`layouts-and-codegen.md`](layouts-and-codegen.md).

---

## 1. Mode comparison at a glance

| Mode | Frontend & IR | Register allocator & codegen | Linker & execution | Typical cold latency | Primary strength | Primary tradeoff |
| --- | --- | --- | --- | --- | --- | --- |
| **Direct Native (`dev` / fast SoA)** | Flat SoA arenas (`SourceSlab` → `TokenSlab` → `AstSlab` → `CoreSlab` → `IrBuf`); optional Metal/Vulkan batch lex | LLVM `RAGreedy`-style priority-queue allocator + stack-slot coloring + remat → direct AArch64 / x86-64 words | In-process Mach-O (`LC_DYLD_CHAINED_FIXUPS` + hardware `CC_SHA256` `LC_CODE_SIGNATURE`, APFS `clonefile` patch) or ELF64 (`FICLONE`) | **~1 ms** single file; **~12–14 ms** self-compile (`compiler/selfhost`, 509 fns); **<70 ms** stdlib benchmark target | Sub-15 ms edit-to-binary with zero LLVM, Clang, `ld64`, or `codesign` subprocesses | No LLVM mid-end (auto-vectorization, LICM, LTO, PGO); dynamic C libs native, static `.a` libs require sidecar wrap or release mode |
| **In-Process `MAP_JIT`** | Same flat SoA pipeline as Direct Native | Same `RAGreedy` + direct AArch64 words | Writes words straight into `MAP_JIT` executable memory (`pthread_jit_write_protect_np`, `sys_icache_invalidate`) | **<1 ms** small programs / tests | Zero disk I/O, zero code signing; ideal for unit tests & compile-time `meta` eval | No standalone executable on disk; runs in-process (fault isolation needs a worker process) |
| **Modular Incremental (`local` / `module` scope)** | Full `compiler/cinch/` or `seed/` checker + `.cpk` cached interfaces | Per-module `.o` via LLVM (`--emit-object`), cached in `CINCH_SHARED_CACHE` | Links changed `.o` + cached unchanged `.o` + `base.o` | Seconds on small edits; reuses unchanged `.o` | Full language + verification + early-cutoff rebuilds (`iface_hash`) | Cross-module inlining, unboxing, and devirtualization are intentionally restricted across `local`/`module` ABI boundaries |
| **Release Optimizing (`--opt-level 2\|3`, `whole` scope)** | Full `compiler/cinch/` or `seed/` + Core simplifier (inlining, contification, CPR, stack alloc, Perceus reuse) | Typed LLVM IR (deterministically sharded) → `clang -O2/-O3` + optional PGO (`-fprofile-use`) | System `ld64` / `lld`, full static `.a`/`.o` C/C++ linking, 38 targets incl. `wasm32` | Hundreds of ms (small progs); ~2–3 min cold 222-mod LLVM bootstrap | Peak runtime speed (SIMD, LICM, LTO, PGO), full C/C++ archive compat, all 38 targets | Pays LLVM IR formatting, Clang optimization, and system link/codesign latency |
| **LLVM ORC LLJIT (`cinch jit`)** | Full `seed/` checker + persistent `--serve` interface cache | Full LLVM IR → ORC LLJIT in memory | In-memory LLVM JIT + loaded `cinchruntime` | Tens of ms warm | Full language + LLVM codegen without disk link/codesign | Requires `--features jit` / libLLVM; slower cold startup than `MAP_JIT` |

---

## 2. Direct Native mode (fast SoA + `RAGreedy` + in-process linker)

Implemented in both [`tools/cinch-stage4/`](../tools/cinch-stage4/) (Rust engine with Metal/Vulkan GPU + 18-core SoA + `RAGreedy` + Mach-O/ELF64) and [`compiler/selfhost/`](../compiler/selfhost/) (pure-Cinch 17-module multi-core self-hosting native compiler reaching a bit-for-bit `S2 == S3` fixed point on both macOS ARM64 in `~11–14 ms` and Linux x86-64 in `~13–21 ms`).

### What the stdlib benchmark measures

Run `CINCH_VERIFY_NO_CACHE=1 cargo run --release --manifest-path tools/cinch-stage4/Cargo.toml -- packages/stdlib` to measure the native pipeline with proof reuse disabled. The default run can report proof cache hits even on a line labelled `TOTAL COLD`. Check the coherence and effect error counts alongside the timings. The benchmark can emit a native image with nonzero counts. The full bootstrap independently checks modules and compares the Stage 2 and Stage 3 compiler binaries, module manifests and interface packages.

### Shared parsing work

Both Cinch frontends use [the same delimiter classification, depth update and boundary scan](../compiler/cinch/parse/boundary.cinch). A scan tests its stop condition before applying the delimiter. This lets a caller leave a closing token for its enclosing grammar. The full parser tracks layout braces for module ranges and recognizes quotation delimiters. The native parser uses the same scanner for column-zero declarations, record patterns, tuple recovery, nested types and operator searches. Stage 4 generates Rust and Metal constants from the [full parser’s token tags](../compiler/cinch/parse/token-soa.cinch) and the shared native flag definitions.

The full parser lexes once, fills preallocated tag and flag columns, and indexes the original located tokens. It records fixity candidates during that pass. Parallel module workers reuse those tokens, building bounded lists with an end marker for the existing grammar. When recovering from a malformed declaration or record field, the grammar returns its span and remaining tokens in one pass. The grammar and AST still differ between the two compilers.

Indexed scans terminate by decreasing the distance to the end of the range. Module and header loops check that the next source position advances after skipping layout separators. Those separators can share an offset with the next token. The recursive list grammar still uses a depth budget where the checker cannot establish progress through a returned list tail. Source-backed calls derive that bound from the byte length in constant time. Generated token trees without source bytes use their actual list length.

### Architecture
1. **Zero-copy flat SoA arenas:** All source bytes live in one contiguous buffer (`SourceSlab`); tokens, AST nodes, Core nodes, and per-function IR instructions live in parallel dense `U8`/`U32`/`U64` columns indexed by `u32` (zero pointer chasing, zero per-node heap allocations).
2. **LLVM `RAGreedy`-style register allocation** ([`regalloc.rs`](../tools/cinch-stage4/src/regalloc.rs), [`regalloc.cinch`](../compiler/selfhost/regalloc.cinch)):
   - Computes `[start, end]` live intervals in one linear pass and extends loop-carried intervals across backward branches (self-TCO loops) with a `10×` loop-frequency spill-weight boost.
   - Allocates via a priority queue (longest intervals first, matching LLVM `RAGreedy`) over 15 ARM64 physical registers: 5 zero-prologue-cost caller-saved registers (`x9, x10, x13, x14, x15`) for non-call-crossing ranges and 10 callee-saved registers (`x19..x28`) for call-crossing ranges (saving/restoring only pairs actually used).
   - Performs `IR_MOV` copy-coalescing hints, bounded spill-weight eviction (`tryEvict` cascade), zero-stack rematerialization of small constants (`movz`/`movn`), and greedy `StackSlotColoring` so disjoint spilled ranges share frame slots (with `x17`-indexed addressing beyond 32 KiB — no hard stack-frame or field-index caps).
3. **Direct machine code + self-contained runtime:** Emits ARMv8-A (or x86-64) instruction words directly, with parallel-move self-TCO loops, inline 1–3 instruction `ByteBuf` accessors, inline 5-instruction Perceus header tag loads, and a self-contained runtime linking only `/usr/lib/libSystem.B.dylib` (on macOS) or dynamic ELF libc (on Linux).
4. **In-process Mach-O / ELF64 linker:** Emits a 5-segment PIE Mach-O with `LC_DYLD_CHAINED_FIXUPS` and Apple hardware `CC_SHA256` ad-hoc `LC_CODE_SIGNATURE` (or ELF64 with `DT_NEEDED`), plus APFS `clonefile(2)` / Linux `FICLONE` copy-on-write incremental patching of dirty functions and dirty 4 KiB signature pages.

### Tradeoffs to keep in mind
- **Runtime speed vs. LLVM `-O2`/`-O3`:** Generated code is clean and fast enough that the self-hosted compiler compiles itself in `12–14 ms` with zero frames `> 4080 B`, and runs 1M-iteration TCO loops in single-digit milliseconds. However, it intentionally omits expensive LLVM passes: auto-vectorization (NEON/SVE/AVX2), loop-invariant code motion, alias-analysis-driven GVN/SROA, cross-module inlining/LTO, and PGO branch layout. Use **Release mode** for CPU-bound production binaries and benchmarks.
- **Static C/C++ archives (`.a` / `.o`):** Parsing arbitrary C/C++ static archives (`__eh_frame`, Objective-C metadata, weak/coalesced symbols, C++ static constructors) is deliberately kept out of the in-process linker. Dynamic C libraries (`.dylib` / `.so` / system frameworks) link natively in-process; static `.a` archives are either pre-bundled once per input hash into a cached sidecar `.dylib` for dev builds or statically linked in **Release mode**.
- **Target coverage:** Direct emission currently supports `aarch64-apple-darwin` (Mach-O + `MAP_JIT`), `x86_64-unknown-linux-gnu` (ELF64), and `aarch64-unknown-linux-gnu` (ELF64). WebAssembly (`wasm32`), Windows, and other triples use the LLVM backend.
- **Pure-Cinch `compiler/selfhost/` scope vs. full compiler:** `compiler/selfhost/` is a multi-core (`par-for` pthreads) self-hosting native compiler supporting both macOS ARM64 (Mach-O + hardware `CC_SHA256`) and Linux x86-64 (static zero-libc ELF64) with LLVM `RAGreedy`, HM/dependent/refinement checking (`types.cinch`), typeclass coherence/fundeps/associated types/`Represent` (`classes.cinch`), effect-row & handler checking (`effects.cinch`), Maranget match exhaustiveness/redundancy (`match.cinch`), rewrite rules & DCE (`rewrite.cinch`), `#[fip]`/`#[alloc]`/totality/`bv_decide` verification (`verify.cinch`), and `CINCHPK1` `.cpk` interface emission (`cpk.cinch`). Staging/macros and full 38-target LLVM codegen remain in `compiler/cinch/` and `seed/`.

---

## 3. `LoweringScope` and modular incremental mode

Every optimization and lowering pass in the full compiler respects an explicit `LoweringScope`:

| Scope | Boundary invariant | What is allowed | What is forbidden | Best for |
| --- | --- | --- | --- | --- |
| `LoweringLocal` | Single `DefId` uniform ABI | Intra-function TCO, local contification, local stack alloc, register allocation | Cross-function specialization, changing exported calling conventions | Instant single-function hot-patching / dev incremental builds |
| `LoweringModule` | Opaque module exports | Intra-module inlining, specialization, CPR/WW over private defs | Crossing module boundaries without explicit `.cpk` unfoldings | Parallel per-module `.o` builds (`tooling/module-build.sh`) |
| `LoweringWhole` | Closed-world program | Cross-module/package inlining, devirtualization, whole-program specialization, dead-stripping | Breaking `#[inline(never)]` or `--preserve-wrap-hooks` | `--opt-level 2\|3` release executables |

- **Tradeoff:** `LoweringLocal` and `LoweringModule` guarantee that editing a function body never invalidates downstream `.o` artifacts when its `iface_hash` is unchanged, trading away cross-module unboxing and devirtualization that `LoweringWhole` unlocks.

---

## 4. Release optimizing mode (LLVM + deterministic sharding + PGO)

`cinch build --opt-level 2` (or `3`) runs the full Core optimization pipeline (Flambda-style benefit-vs-size inlining, contification, call-pattern specialization, constructed product results, non-escaping stack allocation, Perceus reuse, and LLVM contract attributes), lowers to typed LLVM IR, compiles deterministically sharded modules via `clang`, and links with the system linker (`ld64` / `lld`).

On macOS, bootstrap uses the same CommonCrypto SHA-256 implementation as the direct Mach-O linker for content hashes. Other bootstrap hosts use portable Rust. Both the modular and sharded LLVM builders hash the profile once per pass or batch and reuse its digest across object keys. Clang receives the original profile path. Changing profile contents between builds invalidates the keys even when the path stays the same.

- **When to use it:** Shipped production binaries, compute kernels needing SIMD/auto-vectorization, PGO-tuned tools (such as the full LLVM bootstrap compiler itself), static C/C++ `.a` linking, and WebAssembly or non-ARM64/x86-64 targets.
- **Tradeoff:** Compile-and-link latency is dominated by LLVM IR parsing, middle-end/backend optimization, and system linking/signing — typically 10×–100× slower than Direct Native mode on small-to-medium edits.
- **Resident daemons (`cinch --serve` & `cinch-llvm-daemon`):**
  - `cinch --serve [--socket <path>]` (and `cinch stage4 serve` / Stage 3 `--serve-object`) keeps the checked base library and decoded `.cpk` interfaces hot in RAM inside one persistent Unix-socket process, avoiding per-module startup and `.cpk` re-decoding across multi-module builds and repeated `cinch check` calls (transparently enabled via `CINCH_SERVE_SOCK`, with automatic local fallback).
  - [`tools/cinch-llvm-daemon/`](../tools/cinch-llvm-daemon/) streams compact binary `IRSLAB1` directly from `IrSlab` over a Unix socket into a resident LLVM backend (`cinch-stage4 build --opt-level 2|3` / `--release`) with content-addressed in-RAM caching, piped zero-disk-`.ll` lowering, and an optional native C++ `libLLVM`+`lld` backend (`cpp/llvm_daemon.cpp`) without linking `libLLVM` into the `cinch` binary.

---

## 5. Verification and soundness across modes

Compilation speed optimizations **must never silently weaken safety or proof obligations**:

- **Never skip core soundness checks in fast modes:** Type checking, ownership/multiplicity checks, exhaustiveness/redundancy checking, effect-row checking, class coherence, and `#[fip]`/`#[alloc]` verification run *before* `LoweringScope` and before backend codegen.
- **Explicit handling of expensive proofs:** Heavy SMT/`bv_decide` obligations may exceed interactive sub-70 ms budgets. They are accelerated via parallel checking and content-addressed sealed receipts (`item_sealed_fact`), and any deferred or assumed obligation is recorded explicitly in the build manifest's trust boundary — never silently dropped.
- **No silent compiler cutoffs:** Recursion and traversal guards use high limits (multiple orders of magnitude above normal programs) and fail loudly on cycle/overflow rather than silently truncating AST, Core, IR, or stack frames.
