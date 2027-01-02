# Inlining an atomic instance

For this relaxed fetch-add loop, forcing inlining gave **the same executable**
as the default policy. The generic executable also matched its counterpart
built by unchanged main. The handwritten implementation matched its own
baseline. These comparisons use SHA-256 over whole executables and client
objects. The generic and handwritten clients differ from each other.

The compiler binary grew by 5,592 bytes (35,672,984 to 35,678,576).
The [raw measurements](instance-inline-samples.json) include the initial
trials, pinned trials, run order and artifact hashes.

## One-worker runtime

Each sample times 12 million increments with the old value discarded.
The program verifies the final count. Rates are millions of operations per
second. The interval spans the 25th to 75th percentiles over 31 runs.
Client code is the sum of text sections of the client object, excluding
the provider and runtime.

| Build | Median | Middle 50% | Client code (bytes) | Executable (bytes) |
| --- | ---: | ---: | ---: | ---: |
| Main generic | 281.6 | 211.0–337.6 | 1,458 | 43,799,784 |
| Candidate generic | 266.1 | 245.9–312.3 | 1,458 | 43,799,784 |
| Candidate forced | 276.0 | 235.0–309.6 | 1,458 | 43,799,784 |
| Candidate noinline | 331.4 | 307.1–367.2 | 1,426 | 43,799,784 |
| Main handwritten | 288.4 | 237.8–319.0 | 1,282 | 43,799,656 |
| Candidate handwritten | 263.6 | 220.9–321.1 | 1,282 | 43,799,656 |
| Rust | 302.4 | 245.3–324.1 | — | — |
| C++ | 290.1 | 234.0–327.5 | — | — |

With the default and forced policies, LLVM emits an unrolled loop of
locked increments. The forced method has `alwaysinline` in the input IR.
With `#[noinline]` the loop calls a separate worker. That variant had the
highest median here. It did not lead in the earlier pinned run during
builds. Even the three identical generic binaries had different medians.
There is no reliable case for forcing all atomic methods from this run,
which measures only one worker.

## Compilation cost

| Program | Measurement | Main median | Candidate median | Median paired change | Candidate slower |
| --- | --- | ---: | ---: | ---: | ---: |
| Generic | Clean | 15.87 s | 14.94 s | −5.8% | 2/8 |
| Generic | Clean CPU | 14.41 s | 14.06 s | −3.3% | 3/8 |
| Generic | Body edit | 334 ms | 344 ms | +6.0% | 4/8 |
| Handwritten | Clean | 13.36 s | 14.18 s | +3.7% | 5/8 |
| Handwritten | Clean CPU | 12.67 s | 13.05 s | +1.6% | 4/8 |
| Handwritten | Body edit | 459 ms | 336 ms | −13.5% | 3/8 |

The last two columns compare within each pair. The initial three unpinned
pairs were slower on the candidate for every clean build (median +15.7%
generic, +23.8% handwritten). The larger pinned run did not reproduce a
consistent slowdown. In that run the handwritten clean build was still
slower in five pairs, with changes from −7.4% to +30.2%. Edit times varied
especially widely. Rust library tests shared the VM during compilation.

## Bootstrap observations

The candidate passed the N−1 fixed point with byte-identical compiler
binaries and compiler interface packages. Its Stage 3 build used 2.44 GiB
peak RSS and 3,754.2 CPU seconds, triggering warnings against the repository
thresholds (historical values 1.08 GiB and 412.4 CPU seconds). The
changed-source probe reached 2.88 GiB. Main was built only to Stage 2 for
the comparison. Its cache reuse and CPU allocation differed, so the two
bootstrap times do not measure the cost of the feature.

## Protocol

* Use main `37a56b19d` and candidate `dc388f05b` with the same N−1 seed,
  without PGO. Compare main Stage 2 to candidate Stage 3, which matches
  candidate Stage 2 byte for byte. Use the same base interfaces, provider
  object, runtime archive and Clang 20.1.8 on both sides.
* Generate the generic and handwritten clients with
  `tooling/bench_dictionaries.py` using
  `atomic(generic, 12000000, 1, "source", "discarded")`. Source mode puts
  the atomic library in the client. For the two policy trials insert
  `#[inline(always)]` or `#[noinline]` immediately before
  `instance AtomicNum_I64:` in the generic source. Leave all other
  instances alone. This measures a known body in the same compilation
  unit. It does not measure import of a separately compiled provider.
* Use the harness's release IR, Clang -O2 compile and link sequence in a
  fresh directory for each build. Time the entire sequence and its child
  CPU time. Measure a separate warm edit with `incremental`, which changes
  the failure return code, checks that IR changes and excludes startup.
  Pin to CPU 2. Run eight blocks, shuffling the two programs and each
  program's compiler order in odd blocks and reversing the previous order
  in even blocks. The exploratory run's CPU field also includes the
  resident session and should only be compared within that run.
* Compile the repository Rust and C++ controls with their window flags and
  the same `window.c` as the Cinch clients. Use Rust 1.100.0 -O and
  Clang++ 20.1.8 -O3. Set `CINCH_THREADS=1`, pin to CPU 2, discard one
  warm-up block and shuffle all eight programs within each subsequent
  block using Python's `random.Random(675)`. The primary runtime run
  follows completion of the Rust suite. Earlier samples were collected
  while other jobs ran.
