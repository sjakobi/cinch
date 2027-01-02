# Linux dictionary specialization measurements

Compared main `4c816d18e` with the compiler change in `8099e01ef`.
Regression test at `336d45dec`. Both compilers used the same pin,
LLVM/Clang 20.1.8, no PGO, and an AMD EPYC 9V74 VM with four CPUs of quota.
The candidate changes only the self-hosted optimizer. It replaces three
whole-program scans per invocation with a scan of the input followed by
batches of newly requested workers. Each batch contains only previously
unseen keys. Memo hits handle both self and mutual recursion, even after
the clone budget is exhausted. Separate name ranges avoid symbol collisions
when the second invocation sees new calls. The pass still takes the supplied
definitions as roots and keeps the existing eligibility and growth limits.

## Validation

* Both `tooling/bootstrap.sh --no-pgo -j 4 check` ladders passed all
  smokes, Stage 2–3 equality, interface consumption and changed-source
  behavior. The candidate also passed `tooling/module-build.sh --fixpoint`
  with 442 modules, plus compiler layout.
* The Rust seed passed all 855 library tests. On the seed and both
  self-hosted compilers, `region_rank2_spec` passed all five cases.
* The nested two-layer instance cycle returned 42 with no leaks on the seed
  and candidate. The same Stage 3 IR assertion fails on main at the edge
  from zeta to eta. Main emits six clones before generic dispatch resumes.
  The candidate emits all eight direct edges including the back edge.
* The unchanged `concurrency_primitives` suite remains red. Both Stage 3
  builds passed 1/4. The atomic fixture lacks an IO effect, the RWLock
  fixture uses an effectful let, and the phase-arena executable terminated
  without an exit code or diagnostics. On the seed, 2/4 passed. It rejected
  the atomic fixture for missing a cancellation checkpoint and the RWLock
  fixture for its effectful let. These failures are outside the measured
  benchmark programs.

| Stage 3 compiler metric | Main | Candidate |
|---|---:|---:|
| Executable bytes | 34,898,440 | 34,889,912 |
| Linked .text bytes | 19,969,326 | 19,962,190 |
| Module IR bytes | 255,490,492 | 255,428,837 |
| Stage 3 wall seconds | 642.6 | 616.0 |
| Stage 3 CPU seconds | 1,197.6 | 1,200.3 |
| Peak RSS GiB | 2.36 | 2.39 |

Both Stage 3 builds compiled 442 modules and reused 455 objects. The
ladders ran concurrently and earlier stages saw different cache hit rates.
Treat these as build observations only. Both ladders triggered telemetry
warnings against the repository's historical reference, including Stage 1
IR size, Stage 2 CPU and peak RSS. The full Stage 3 binary SHA-256 values
were `dbaa681e8293b813a65c0b32b4e2ef91a24441a1c77344899eaafb9d21fd48d0`
and `6ebd5ffa5ff6a5ed7fb5a45f1182fb1b32318faa0a1b0ba3cc023229db01101b`,
respectively. Each matched its own Stage 2 binary.

## Client results

Each run used 8,000,000 steps per worker. The table shows median millions
of steps per second across seven runs, including startup and shutdown.
Rust and C++ columns use native standard-library atomics. All programs
checked their final values. See [raw samples and hashes](samples.json)
and the [measurement protocol](README.md).

| Case | Generic main | Generic new | Mono main | Mono new | Rust | C++ |
|---|---:|---:|---:|---:|---:|---:|
| recursive | 304.21 | 294.49 | 314.81 | 321.73 | – | – |
| nested | 261.44 | 287.40 | 40.11 | 38.88 | – | – |
| chain | 32.27 | 150.89 | 176.01 | 181.48 | – | – |
| mutual | 321.69 | 302.33 | 303.48 | 299.24 | – | – |
| cycle | 72.08 | 327.98 | 307.38 | 317.22 | – | – |
| atomic1 | 219.01 | 212.38 | 211.79 | 208.55 | 359.92 | 401.60 |
| atomic2 | 90.96 | 96.99 | 116.59 | 121.50 | 242.80 | 171.86 |
| atomic4 | 51.80 | 66.72 | 55.05 | 59.43 | 104.03 | 84.76 |

Each pair below shows main → candidate. Clean builds include linking.
Resident edits stop after IR emission. Times are medians of three samples
per variant. Text counts only client machine code. Binary counts include
the linked provider and runtime.

| Case | Variant | Clean ms | Edit ms | Text bytes | Binary bytes |
|---|---|---:|---:|---:|---:|
| recursive | generic | 8,513.3 → 7,706.3 | 92.5 → 91.7 | 386 → 386 | 43,798,880 → 43,798,880 |
| recursive | mono | 7,405.4 → 7,213.1 | 89.5 → 89.9 | 386 → 386 | 43,798,880 → 43,798,880 |
| nested | generic | 7,113.6 → 6,447.7 | 122.7 → 79.4 | 386 → 386 | 43,798,880 → 43,798,880 |
| nested | mono | 6,447.0 → 6,605.2 | 108.6 → 114.4 | 626 → 626 | 43,798,952 → 43,798,952 |
| chain | generic | 6,957.4 → 6,109.5 | 119.5 → 111.3 | 1,490 → 546 | 43,799,896 → 43,799,480 |
| chain | mono | 6,014.8 → 6,429.3 | 95.2 → 89.5 | 546 → 546 | 43,799,416 → 43,799,416 |
| mutual | generic | 6,611.5 → 6,314.1 | 84.8 → 93.3 | 402 → 402 | 43,798,992 → 43,798,992 |
| mutual | mono | 6,226.5 → 7,020.1 | 88.3 → 87.2 | 402 → 402 | 43,798,976 → 43,798,976 |
| cycle | generic | 6,914.6 → 6,498.1 | 117.3 → 120.1 | 2,562 → 690 | 43,800,056 → 43,799,320 |
| cycle | mono | 6,578.9 → 6,597.0 | 142.1 → 122.5 | 690 → 690 | 43,799,272 → 43,799,272 |
| atomic1 | generic | 6,573.2 → 7,027.8 | 99.4 → 106.3 | 1,074 → 1,074 | 43,799,024 → 43,799,024 |
| atomic1 | mono | 6,465.5 → 6,257.1 | 80.0 → 86.0 | 1,074 → 1,074 | 43,799,024 → 43,799,024 |
| atomic2 | generic | 7,694.9 → 7,663.2 | 126.2 → 81.5 | 2,482 → 2,482 | 43,799,608 → 43,799,608 |
| atomic2 | mono | 6,931.8 → 6,742.4 | 101.7 → 101.2 | 2,482 → 2,482 | 43,799,608 → 43,799,608 |
| atomic4 | generic | 7,320.8 → 7,807.3 | 128.6 → 88.8 | 2,882 → 2,882 | 43,799,888 → 43,799,888 |
| atomic4 | mono | 6,675.4 → 7,731.3 | 124.7 → 132.2 | 2,882 → 2,882 | 43,799,888 → 43,799,888 |

## Interpreting the results

The ten-link chain and eight-worker cycle are the two cases where the
compiler changed the client object and executable bytes. Main still issued
indirect calls and retained dictionary reference counting in the chain.
The new generic chain and cycle match their monomorphic client text sizes.
Executable sizes differ by tens of bytes, and equal text length alone says
nothing about instruction scheduling or throughput.

The nested control carries the same two boxes through both variants.
On both compilers the handwritten monomorphic version drops and rebuilds
the boxes each iteration. The specialized generic path eliminates them.
This is a performance problem for the handwritten control and explains why
its result is a poor estimate of the best possible monomorphic throughput.

The baseline already removed dictionary dispatch from typed relaxed
fetch-add. At each worker count both compilers produced identical executable
hashes for a given variant. Generic and monomorphic client object disassembly
also matches before relocation. Their call targets differ by symbol. Both
provider wrappers load the cell and jump to `cinch_atomic_fetch_add`.
The runtime validates alignment and the object header, then dispatches on
memory order before `lock xadd`. There are no reference-count operations
inside the one-worker increment loop. No runtime changes were made.

The result includes scheduling, executable startup and the cost of the
prebuilt provider boundary. One CPU-time / wall-time spot check showed
1.87 and 3.65 CPU equivalents for the two- and four-worker generic runs.
Worker counts specify the concurrency requested, without synchronized
starts or guaranteed simultaneous execution. These numbers cannot directly
reproduce a different VM session's steady-state rates. Rust 1.100.0 and
Clang++ 20.1.8 measure the same relaxed increments with native threads.

## Repeat and regressions

The following medians use a separate 21-run sample on the same binaries,
one warmup and a shuffled order per round (Python random seed 827).
Values are millions of steps per second.

| Case | Generic main | Generic new | Mono main | Mono new | Rust | C++ |
|---|---:|---:|---:|---:|---:|---:|
| recursive | 324.08 | 309.66 | 311.46 | 294.86 | – | – |
| nested | 280.92 | 296.83 | 40.25 | 38.83 | – | – |
| chain | 31.97 | 167.63 | 165.89 | 168.06 | – | – |
| mutual | 293.04 | 283.29 | 269.90 | 267.65 | – | – |
| cycle | 61.44 | 256.02 | 235.49 | 258.89 | – | – |
| atomic1 | 214.36 | 216.86 | 210.27 | 202.80 | 405.23 | 392.20 |
| atomic2 | 119.87 | 116.43 | 114.36 | 87.71 | 238.11 | 134.99 |
| atomic4 | 64.48 | 61.33 | 63.03 | 60.87 | 124.56 | 91.90 |

The repeat confirms the chain improvement (5.24×) and the long cycle
improvement (4.17×). The generic chain reached 99.7% of the handwritten
rate and the cycle reached 98.9%. Simple and two-way recursion showed
lower generic medians on the candidate in both samples despite identical
binaries. Atomic results also varied across repetitions. For example, the
four-worker generic median rose 29% in the first run and fell 5% in the
repeat. The binary hashes rule out a generated-code explanation. The
previously reported 413/148/141 million increments/s was not reproduced.

Build times were noisy. Generic one- and four-worker atomic clean builds
were 6.9% and 6.6% slower, and the two-function generic recursion edit was
10.0% slower. The worst clean-build difference, four-worker monomorphic
atomics (+15.8%), reversed in six follow-up pairs alternating compiler
order in one directory (6,008.2 → 5,948.6 ms). Each follow-up used a
fresh resident session for one edit (143.1 → 93.6 ms). The original
three-sample builds ran in blocks, main first for each variant. These
measurements do not establish a general compilation speedup or exclude
smaller regressions.
