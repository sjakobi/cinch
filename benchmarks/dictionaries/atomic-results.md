# Native managed atomics in Stage 3

Measured on Linux x86-64, AMD EPYC 9V74, four CPUs of quota, Clang 20.1.8
and rustc 1.100.0. The comparison isolates the changes after dictionary
specialization. The baseline is the lane merged with GitHub main
`97addf682` at `e1bdc8742`. The candidate is `9cefbc2c4`.
See [the earlier comparison](results.md) for dictionary propagation alone.

## What changed

Saturated atomic calls borrow the live cell through the operation, including
the temporary case where the last owner must drop after the call. A partial
application still owns its captures. Closed instance methods can use the
same borrow inference when the only given is their implicit self dictionary.

The native 64-bit backend lowers the checked intrinsic operations to LLVM
atomics. Failure order for compare-exchange is a load order, and success
is promoted if needed. Invalid orders go through the runtime. Allocation
stays in the runtime and `repr(transparent)` makes the existing payload
layout explicit. A separate alias tag distinguishes payload accesses from
the wrapper field holding the pointer.

The one-worker generic and monomorphic source loops each compile to ten
unrolled `lock incq` instructions and loop control on this host. The generic
loop loads the cell pointer before the loop. Neither loop calls a runtime
worker or performs reference counting inside the loop. Cross-compiling
the same LLVM IR with Clang for AArch64 at `-O2` gave `ldadd` for
`-march=armv8.1-a+lse` and an `ldxr` / `stxr` loop for `-march=armv8-a`.
Only the x86-64 binaries ran here.

## Measurement

Each worker performs 8,000,000 relaxed fetch-adds of one on a single shared
cell. Each executable verifies the final count. The one-worker case runs
directly. Parallel Cinch uses scoped tasks with `CINCH_THREADS` set to the
worker count. Rust and C++ use native threads. These end-to-end measurements
include process startup, worker creation and joining. The VM was noisy.
For instance, the middle half of the 21 generic source runs at four workers
spanned 66.6–87.7 Mops/s. The monomorphic range was 61.7–88.3 Mops/s.

Both compilers use the same pinned library object and runtime archive.
Provider mode uses standard imports. Source mode compiles the corresponding
library definitions in the client unit. Cell mode bypasses the wrapper and
compares a local class instance against the direct intrinsic. Each mode
runs its own Rust and C++ controls. Compare within a mode.

The table reports baseline → candidate medians. Clean time covers a fresh
client compiler process, LLVM compilation and linking with the prebuilt
provider. Edit time covers a resident compiler request after an actual
function-body edit, excluding process startup, Clang and linking. There
are three builds and three edits per configuration. The runtime samples
are randomized after one warm-up. Sizes are bytes. Client .text excludes
the separately compiled provider and runtime.

| Mode | Workers | Client | Mops/s | Change | Clean s | Edit ms | Client .text B | Executable B |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| source | 1 | generic | 65.75 → 151.93 | +131.1% | 14.60 → 14.18 | 532.2 → 323.1 | 1,682 → 1,378 | 43,799,520 → 43,799,240 |
| source | 1 | mono | 86.31 → 167.95 | +94.6% | 13.06 → 12.79 | 275.0 → 524.2 | 1,426 → 1,202 | 43,799,288 → 43,799,112 |
| source | 2 | generic | 16.44 → 69.87 | +324.9% | 13.47 → 14.13 | 482.2 → 351.9 | 3,186 → 2,834 | 43,800,128 → 43,799,840 |
| source | 2 | mono | 25.55 → 95.31 | +273.0% | 14.70 → 11.14 | 284.3 → 309.6 | 2,658 → 2,578 | 43,799,800 → 43,799,672 |
| source | 4 | generic | 13.35 → 79.40 | +494.9% | 11.84 → 13.65 | 387.6 → 294.4 | 3,650 → 3,234 | 43,804,488 → 43,800,104 |
| source | 4 | mono | 20.70 → 79.68 | +285.0% | 13.40 → 13.44 | 387.6 → 279.2 | 3,090 → 3,042 | 43,800,080 → 43,799,944 |
| provider | 1 | generic | 159.54 → 166.19 | +4.2% | 10.74 → 10.37 | 140.0 → 165.1 | 1,074 → 1,074 | 43,799,024 → 43,799,024 |
| provider | 1 | mono | 175.97 → 168.64 | -4.2% | 10.27 → 10.57 | 188.8 → 114.8 | 1,074 → 1,074 | 43,799,024 → 43,799,024 |
| provider | 2 | generic | 79.21 → 72.46 | -8.5% | 10.94 → 11.83 | 160.5 → 212.1 | 2,482 → 2,482 | 43,799,608 → 43,799,608 |
| provider | 2 | mono | 78.09 → 71.20 | -8.8% | 10.82 → 11.04 | 133.3 → 133.1 | 2,482 → 2,482 | 43,799,608 → 43,799,608 |
| provider | 4 | generic | 62.90 → 61.79 | -1.8% | 10.54 → 11.25 | 192.7 → 191.3 | 2,882 → 2,882 | 43,799,888 → 43,799,888 |
| provider | 4 | mono | 72.38 → 54.47 | -24.7% | 10.37 → 10.01 | 122.6 → 186.4 | 2,882 → 2,882 | 43,799,888 → 43,799,888 |
| cell | 1 | generic | 83.40 → 151.65 | +81.8% | 10.33 → 12.05 | 304.5 → 127.8 | 1,362 → 1,218 | 43,799,336 → 43,799,136 |
| cell | 1 | mono | 86.52 → 150.09 | +73.5% | 12.91 → 8.33 | 143.7 → 163.0 | 1,314 → 1,074 | 43,799,264 → 43,799,088 |
| cell | 2 | generic | 30.46 → 101.54 | +233.3% | 10.71 → 9.33 | 156.7 → 139.0 | 2,930 → 2,786 | 43,799,960 → 43,799,760 |
| cell | 2 | mono | 30.51 → 97.75 | +220.4% | 9.32 → 9.52 | 154.7 → 157.2 | 2,642 → 2,530 | 43,799,800 → 43,799,672 |
| cell | 4 | generic | 25.55 → 85.18 | +233.4% | 10.43 → 13.20 | 212.2 → 155.1 | 3,362 → 3,186 | 43,800,232 → 43,800,032 |
| cell | 4 | mono | 25.33 → 80.49 | +217.8% | 9.47 → 10.29 | 155.1 → 145.7 | 3,074 → 2,962 | 43,800,080 → 43,799,944 |

| Mode | Workers | Rust Mops/s | C++ Mops/s |
|---|---:|---:|---:|
| source | 1 | 253.74 | 269.98 |
| source | 2 | 132.54 | 116.66 |
| source | 4 | 107.49 | 90.39 |
| provider | 1 | 349.04 | 314.54 |
| provider | 2 | 137.74 | 119.88 |
| provider | 4 | 103.41 | 98.01 |
| cell | 1 | 271.08 | 229.52 |
| cell | 2 | 136.20 | 112.91 |
| cell | 4 | 106.88 | 95.70 |

## Results

The source-built generic four-worker loop improved from 13.35 to 79.40
million operations per second, close to the monomorphic 79.68. Rust and
C++ were faster in all three source-mode comparisons. At two workers the
generic median still trailed the monomorphic one by 27%. The source-built
generic four-worker clean build slowed from 11.84 to 13.65 seconds. The
one-worker monomorphic edit time grew from 275 to 524 ms. Compilation times
varied widely, so three observations cannot establish a stable trend.

**Prebuilt imports did not improve.** Both the object and executable were
byte-identical across compilers in all six provider pairs, even where
wall-clock medians moved by almost 25%. A compiler cannot change the
implementation inside an existing object. None of these measurements
establishes how much a separately rebuilt provider will gain. Full
constant propagation through that boundary remains open.

All 36 Cinch binaries also passed a separate run with RC debugging and
leak checking enabled. The harness checked the final count in every run.

## Validation and costs

Both compilers passed `tooling/bootstrap.sh --seed-stage3 … --no-pgo -j 4 check`,
including smokes, the interface check and the changed-source probe. Each
Stage 2 executable matched its Stage 3 executable byte for byte.

| Stage 3 | Baseline | Candidate |
|---|---:|---:|
| Executable bytes | 35,383,056 | 35,396,608 |
| .text bytes | 20,217,838 | 20,225,214 |

The compiler grew by 13,552 bytes and .text by 7,376 bytes. Bootstrap
telemetry warned about CPU and memory against the checked-in historical
thresholds. For example, the changed-source probe peaked at 2.87 GiB on
the baseline and 2.84 GiB on the candidate. The bootstrap runs reused
different numbers of modules and objects. Their wall times do not give
a controlled rebuild comparison. The table above measures paired client
compilations instead.

* `tooling/check-compiler-layout.sh` reported zero problems.
* The Rust runtime multithreaded fetch-add test passed. The Rust seed and
  Stage 3 passed all three new atomic tests and the dictionary-cycle test.
  The candidate Stage 3 passed all five `region_rank2_spec` cases.
* `concurrency_primitives` passed one of four on both Stage 3 compilers.
  The multithreaded atomic program exceeds its declared effect row, the
  RWLock example has an effectful let, and the phase-arena executable
  terminated without an exit code or diagnostic. These failures limit
  coverage of the concurrency suite.
* The Rust seed library suite passed 854 of 855. The unchanged
  `bench_50k_row_hash_join_under_budget` took 2.091 s against a 2 s limit.
  Individual reruns both passed and failed, including two misses in three
  consecutive runs with no bootstrap competing. The threshold is unchanged.

## Reproduction

Run from the repository root with the two converged Stage 3 directories
and a fresh output directory for each mode.

```sh
for mode in source provider cell
do
  python3 tooling/bench_dictionaries.py "$BASE" "$CANDIDATE" "out-$mode" \
    --atomic-mode "$mode" --cases atomic1 atomic2 atomic4 \
    --count 8000000 --runs 21 --builds 3
done
```

[Raw samples](atomic-samples.json) include compilation, edit and runtime
times in nanoseconds. The compiler source revision, target, toolchain
and repetition counts are given above.
