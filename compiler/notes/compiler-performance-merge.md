# Compiler performance on the split compiler

The merge joins the performance history through `c01b89937` (including
the previously uncommitted parser changes) with `4c816d18e` on main.
The old benchmark numbers describe the pre-merge compiler. Rerun them
on matching snapshots before drawing performance conclusions.

| Performance commits | Resolution on the current compiler |
| --- | --- |
| `3b2d4a95f`, `807b9e032` | Keep main's batched product-call discovery, interned identifiers, shared staging owner and value-record calling convention. Borrow immutable staging inputs, reuse the rule tree's hole sets, retire terminal calls through reverse edges and exclude aggregate workers. |
| `57caf4fda`, `46f407efc` | Use the current binding and export indices and the existing HashMap object roots. Index allocation hints for the in-place and bounded analyses. Keep direct-name facts distinct from suffix matches and preserve first-bound order. Share alignment arithmetic across layout and lowering. |
| `fbb7bd1c9`, `a96e3a6e7` | Keep the current RuntimeIr value-layout index and field-path code. Exercise value and boxed records, standalone arrays and large offsets in the shared test corpus. |
| `a860282e3`, `16b0e60b4` | Retain historical measurements, adapt workloads to the current grammar and use the in-tree differential flamegraph viewer from PR #409. |
| `a00e24469` | Keep main's recursive scalar and mutual-cycle guards. Cache successful forwarding plans among siblings in the same definition walk. Never reuse a plan at another depth or under another ancestor set. |
| `a7c2bce6a`, `16f4d0d6b` | Keep the prepared type-family index (`74ed504ed`) and direct identity decoder (`8bfa02d30`). Decode each AD reference once and retain the calling-convention and malformed-identity tests. |
| `e0d6278cb`, `8e8940069`, `8b3092559`, `a73c5e983` | Keep the SIMD lexer, layout-aware token table and current header pass. Use the work-stealing pool for source bundles and large simple declaration blocks. Split after layout, avoiding speculative raw cuts through comments, strings and syntax islands. Keep the current bootstrap pins. |
| `6fcb83558` | Walk compact runtime masks directly and inline Linux worker heap access while retaining the generated-code sole-heap ABI. |
| `c01b89937` | Store the parser's declaration list directly in each module. Keep nested declaration spines, share short identifier spellings and measure tree release separately. |

The parser still returns a structured `Program`. The token columns and
the AST arena API on main do not place all syntax nodes in a disposable
arena. Sharing the module list removes a repeated conversion. It does
not eliminate the cost of dropping child nodes.

## Comparing parser snapshots

Use a built stage with its frozen inputs and pinned library available.
On a modular stage the benchmark reads the sources listed by
`modules.json`, compiles just the probe entry against the stage's
interface layers and links the corresponding object shards in build order.
Older stages use their `sources/` snapshot. Both runs must use the same
probe source and inputs.
The phase columns separate parsing, process CPU time and tree release.
The report compares module names and spans. Use the parser and contract
tests for declaration and recovery checks.

```sh
python3 tooling/bench_compiler_parsing.py --stage /path/to/main/stage3 \
    --workers 1 2 4 --samples 3 --phase-times --save-probe /tmp/main-parser
python3 tooling/bench_compiler_parsing.py --stage build/bootstrap/stage3 \
    --workers 1 2 4 --samples 3 --phase-times --baseline /tmp/main-parser
python3 tooling/bench_compiler_parsing.py --stage build/bootstrap/stage3 \
    --workers 1 4 --samples 1 --alloc-stats --baseline /tmp/main-parser
```

The allocation run enables runtime counting and leak checks separately
from timing. Counts cover the whole probe, including I/O and reporting.
`header_blocks` counts allocations with runtime headers, including blocks
freed before the parser returned. It does not count reference operations.

The pinned library and runtime are independent inputs to the ladder.
Use a matching local library artifact when measuring changes under
`packages/stdlib` or `seed/runtime`. Do not attribute those changes to a
build linked with the earlier pinned artifact.

## What survives parsing

`token-table-from-list` builds tag and flag columns alongside an array
of boxed tokens. The parser still constructs a recursive `Program`.
`ast-flatten-expr` takes an existing expression and maps unsupported
constructors to `ast-tag-other`. Running it after parsing would add a
traversal and lose syntax needed by later passes. Bulk reclamation
requires a lossless representation and a lifetime for anything shared
with interfaces or retained by a caller.

With the same 445-file input from `c7a065394` (16,114,152 bytes), the
bounded token scans and declaration reuse in `a184894ac` removed
12,180,850 allocations at both worker counts. Both probes exited with
zero leaked blocks.

| Workers | Blocks before | Blocks after | Allocated bytes before | Allocated bytes after |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 76,929,269 | 64,748,419 | 2,014,897,503 | 1,721,856,788 |
| 4 | 76,930,990 | 64,750,140 | 2,433,941,856 | 2,140,901,141 |

A separate Linux diagnostic sampled the runtime's live header count
at the probe's clock calls. Both versions had 6 live blocks before
parsing, 8,410,519 at return and 10 after releasing the result. These
are process counts and include the input and reporting state. Peak
live memory at one worker stayed near 588 MB. The savings came from
temporary allocations, leaving the output tree and its release cost
to address separately.

The pinned lexer is a further source of temporary objects. Counting
constructor allocations by caller during the new one-worker parse
attributed 7.48 million to `text/lex/layout.note-tok`, 6.80 million to
`text/lex.scan-loop` and 5.87 million to `text/lex.shift-ltokens`.
`source-slice` currently rebuilds the token list to put spans in bundle
coordinates. Emitting those coordinates during lexing would avoid that
copy if layout, diagnostics and source indexing preserve their current
file-relative behavior.

## Timing the same two parsers

The timing run used the newer 445-file snapshot (16,115,304 bytes) for
both parsers, with allocation and leak reporting disabled. The table
shows medians in seconds for five alternating pairs on a Linux host
with a four-CPU quota. CPU covers the full process across all threads.

| Workers | Parse before | Parse after | CPU before | CPU after | Teardown before | Teardown after |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 9.025 | 7.694 | 9.343 | 8.170 | 0.307 | 0.328 |
| 2 | 6.013 | 5.289 | 11.207 | 9.900 | 0.322 | 0.339 |
| 4 | 4.653 | 4.333 | 11.328 | 11.817 | 0.398 | 0.351 |

Parse time fell in all 15 pairs. Four-worker speedup over one worker
went from 1.94× to 1.78× because the one-worker run improved more.
Four-worker CPU rose 4.3% and teardown varied in both directions. The
single 12,000-definition input still took longer with four workers
(409 ms) than with one (310 ms). The 128-module synthetic input took
551 ms and 540 ms respectively.

## Parser task balance and runtime contention

The next comparison uses the same frozen 445-file input and a bundle
of 256 files with 32 large files at the front. Those 32 files accounted
for 92.5% of the definitions and previously went to a single task at
four workers. Grouping by remaining source bytes gives thieves more
useful work while preserving source order. The parser also skips ordinary
16-byte runs during island masking and avoids a second private copy of
the source for each header task when masking left the input unchanged.

To reproduce the uneven workload with a saved probe from the earlier
stage, run the following against the new stage.

```sh
python3 tooling/bench_compiler_parsing.py --skewed --workers 1 2 4 \
    --samples 5 --phase-times --baseline /tmp/main-parser
```

These are median parse seconds over five alternating pairs per worker
count on Linux with a four-CPU quota. Each cell compares `f3140433f`
to `dfc72a996`. The pinned rows keep the bootstrap runtime constant.
The local rows link each parser against its own revision's release
runtime. Compare revisions within a row, since the runs were separate.

| Input | Runtime | 1 worker | 2 workers | 4 workers |
| --- | --- | ---: | ---: | ---: |
| Compiler | Pinned | 8.210 → 6.967 | 5.165 → 4.917 | 3.876 → 3.803 |
| Compiler | Local | 8.301 → 8.512 | 5.230 → 5.046 | 4.445 → 3.723 |
| Uneven | Pinned | 3.437 → 2.916 | 2.997 → 2.080 | 2.433 → 1.606 |
| Uneven | Local | 2.733 → 2.666 | 3.127 → 1.959 | 2.706 → 1.419 |

At four workers, median process CPU time for the uneven input grew
42% with the pinned runtime and 2.8% with local runtimes. On the
compiler input with local runtimes, CPU time fell from 10.52 to
9.66 seconds. A separate leak-checked run reduced total allocation
from 2.141 GB to 1.996 GB at four workers. One-worker allocation
stayed at 64,749,910 blocks and 1.722 GB. This still leaves the
recursive tree to release.

### Sensitivity to CPU placement

Repeating five pairs with local runtimes on CPU 0 for one worker and
CPUs 0–3 for four workers reversed the direction of both compiler
results. Median parse time went from 7.619 to 7.138 seconds at one
worker and from 3.792 to 4.286 at four. Across both runs the new parser
won seven of ten pairs at one worker and five of ten at four. The
four-worker speedup over one worker was 2.29× in the first run and
1.67× in the repeat. There is no reliable compiler-wide timing win
here. The uneven input improved in all five four-worker pairs with
each runtime configuration.

Single-file parsing still starts with serial lexing and layout. With
the same CPU placement and 11 pairs, four-worker medians grew from
309 to 328 ms for 12,000 definitions and from 551 to 587 ms for
128 modules in one file. One-worker medians were 274 → 277 ms and
540 → 555 ms respectively. The N-1 bootstrap reached a fixed point
with the pinned runtime but warned about CPU and peak RSS relative
to the stored baseline. These measurements cover the parser only.

### Page geometry and idle workers

The page size stays fixed at 64 KiB. Alignment lets `page_of` recover
the header by masking the block address. How many pages to claim from
the shared pool at once is a separate choice. A worker now takes up to
four fresh pages within the current committed range and returns unused
pages when it exits. In a separate instrumented four-worker compiler
parse, batching cut shared pool visits during parsing from 9,233 to
2,560. Eight pages reduced visits further but failed the worker-exit
reuse test (44,800 of 50,000 blocks reused against a minimum of 45,000).
Four passed 12 consecutive runs. Keep this as an internal constant until
there is evidence for a different tradeoff across workloads.

Tracing the parser showed no timed sleeps. The work-stealing pool used
to yield to the OS after a bounded search. In three traces the workers
made 512 yields per run and the allocator made 42 to 92,431 additional
yields waiting for the page lock. Idle workers now park after searching
and recheck retirement while registering for a wakeup. Linux page-lock
waiters use a futex-backed mutex. Three repeat traces recorded no yields.
The fiber scheduler's timer handling is independent of these waits.

## Returning remote blocks and emitting spans at the lexer

A join can leave one thread releasing tokens and trees made by several
heaps. In an instrumented four-worker parse of the frozen 445-file input,
the number of publications to other heaps during parsing fell from
9,162,178 to 849,908. During teardown it fell from 5,549,917 to
2,706,760. These counts measure pushes, excluding retries. Work
distribution can change which heap allocated a block. One worker made
zero remote pushes in both versions.

The RC walk in `d8dec454b` links up to 64 dead small blocks for one
owner before publishing them. The pending chain holds at most 32 KiB.
Switching owners and leaving the walk both flush it. Reference counts
and finalizers still run at their original positions. A stress test
released 1,024 lists of 1,024 pairs of constructor blocks allocated by
one thread. Median release time over 11 pairs fell from 46.3 to 15.3 ms
with four other threads releasing the lists. The allocating thread
releasing its own lists took 24.9 and 28.1 ms respectively. Local
releases merit separate measurement.

The scanner in `7044d0385` keeps byte indexing local to the slice and
adds the origin when constructing successful token spans. Lexical errors
are shifted once on return. Layout sees the final spans and copies them
to virtual tokens. Extremely large line origins retain the old path so
wrapping cannot change layout decisions. The new path avoids rebuilding
the entire list after layout. Moving just the list reversals had left
allocation counts unchanged.

### Measuring changes outside the pinned provider

Both the runtime and lexer are normally pinned inputs. For local
comparisons, build both probes with the same Stage 3 executable and the
same options, pointing at the two checkouts. The following measures the
compiler snapshot in that stage plus the two synthetic inputs.

```sh
# Set old and new to the two checkout directories.
for tree in "$old" "$new"; do
    cargo build --locked --release --manifest-path "$tree/seed/runtime/Cargo.toml"
done
python3 tooling/bench_compiler_parsing.py --lexer-root "$old/packages/stdlib" \
    --runtime-archive "$old/seed/runtime/target/release/libcinchruntime.a" \
    --workers 1 --samples 1 --save-probe /tmp/old-parser
python3 tooling/bench_compiler_parsing.py --lexer-root "$new/packages/stdlib" \
    --runtime-archive "$new/seed/runtime/target/release/libcinchruntime.a" \
    --workers 1 2 4 --samples 5 --phase-times --baseline /tmp/old-parser
```

The lexer option recompiles the parser entry, scanner and layout
together. Other modules use the stage's token vocabulary and compiled
dependencies. This changes inlining opportunities, so compare two
similarly built probes. Use `--alloc-stats` separately to count
allocations and check leaks.

### Matched local probes

The following measurements use the same Stage 3 compiler, 445 files
(16,115,304 bytes) and Linux host with a four-CPU quota. Each comparison
changes only the inputs named in its row. The first two rows are medians
of five alternating pairs, in seconds. The runtime run retains the
pinned lexer. The scanner run builds both versions of `source-slice`
from source against the updated runtime.

| Change | 1 worker | 2 workers | 4 workers |
| --- | ---: | ---: | ---: |
| RC batching | 7.708 → 7.448 | 4.746 → 4.748 | 4.129 → 3.428 |
| Direct spans | 8.435 → 6.644 | 5.178 → 4.949 | 3.957 → 3.662 |

Using both options on the same input, `9c0d3bcbc` versus `7044d0385`
saved 8,805,866 allocations and 282 MB of cumulative allocation at
both one and four workers. Four-worker peak live bytes were similar
(593 MB and 594 MB). Leak checks were clean. A separate token-by-token
comparison over 445 compiler files and 11 lexer fixtures matched
spellings, virtual flags, spans and lexical or layout errors.

The combined comparison used the two saved probes above and seven
alternating pairs per worker count. Each child inherited an affinity
mask of CPUs 0 through N−1 for N workers. Medians are in seconds.
CPU includes teardown and all threads. The last column counts pairs
with a shorter parse in the new version.

| Workers | Parse before → after | Process CPU | Tree teardown | Faster pairs |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 8.425 → 7.800 | 8.750 → 8.099 | 0.332 → 0.277 | 6/7 |
| 2 | 5.156 → 4.706 | 9.484 → 8.944 | 0.355 → 0.310 | 5/7 |
| 4 | 3.948 → 3.590 | 10.069 → 8.993 | 0.356 → 0.309 | 6/7 |

The four-worker parse was 9.1% faster. Speedup over one worker moved
from 2.13× to 2.17×. Most of the gain also benefited one worker.
At this revision the parser still published the token groups to workers
after indexing headers and released the retained groups after the join.
The figures describe parsing the compiler sources, not an end-to-end
bootstrap.

### Worker-local bundle tokens and shared fixity walks

In `033a1a885` a worker parses its own token groups and returns the
headers, provisional bodies and operator scopes. The coordinator checks
each raw module's ordered scope against the complete index, including
forward imports and reexports. Changed scopes, recoveries and sections
without a single raw root go through the full parser again. Only their
source ranges go back on the queue. A bundle with many such sections can
pay for two parses. One worker uses the original header-first algorithm.
Both paths reuse completed export lookups across roots, excluding
cycle-dependent results and falling back to independent walks when
the graph traversal could exhaust its budget.

The comparison against `116399d27` used the same frozen 445-file input,
checkout lexer and release runtime as above. Each probe used its own
fixed-point Stage 3 compiler. Seven alternating pairs per worker count
ran with the same CPU affinity convention. The new parser won all seven
pairs at each count. Medians are in seconds.

| Workers | Parse before → after | Process CPU | Tree teardown | Whole probe |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 6.671 → 5.815 | 7.022 → 6.113 | 0.300 → 0.265 | 7.073 → 6.142 |
| 2 | 4.492 → 3.027 | 8.306 → 6.139 | 0.269 → 0.318 | 4.816 → 3.552 |
| 4 | 3.223 → 1.828 | 8.390 → 5.819 | 0.261 → 0.277 | 3.569 → 2.144 |

Four-worker parse speedup rose from 2.07× to 3.18×. Separate allocation
runs showed peak live memory falling from 591 to 381 MB at four workers
and holding near 551 MB at one. Four-worker allocations fell from
64.67 to 58.15 million. Final tree teardown still took longer with two
and four workers. Reports matched and leak checks passed.

With `--skewed` (32 adjacent large files among 256), five pairs gave
2.391 → 2.273 seconds at one worker (3/5 faster) and 1.492 → 1.256 at
four (5/5 faster). That leaves a 1.81× four-worker speedup on this input.

### Stealing work behind a slow callback

With four items and two participants, the caller used to publish items
2 and 3 together and start item 0. A worker that finished 2 and 3 could
sit idle while item 1 remained private to the caller. In `87ebba6df`
the first split still requires demand. Once a range with at most two
items per participant has split, each participant makes its remaining
siblings stealable before entering the callback. Large ranges retain
lazy splitting throughout. The one-worker path bypasses this logic.

The comparison against `d27407f2b` links the same Stage 3 parser objects
and checkout lexer with two local runtime archives. The bootstrap pin
is unchanged. Build both runtimes from the same working directory with
the same Cargo configuration. Running Cargo inside `seed/runtime` picks
up extra flags from nested configuration files. These measurements
use the release profile with no extra rustflags. Each process used the
first N CPUs for N workers on a four-CPU quota. Times are medians of
alternating pairs in seconds. Compare within rows because the host's
performance varied between runs.

| Input | Workers | Parse before → after | Process CPU | Faster pairs |
| --- | ---: | ---: | ---: | ---: |
| 445 compiler files | 1 | 5.239 → 5.426 | 5.477 → 5.667 | 3/9 |
| 445 compiler files | 2 | 3.334 → 3.303 | 6.480 → 6.576 | 4/9 |
| 445 compiler files | 4 | 2.320 → 1.846 | 6.578 → 6.397 | 6/9 |
| `--skewed` | 1 | 2.277 → 2.318 | 2.434 → 2.441 | 5/9 |
| `--skewed` | 2 | 1.525 → 1.462 | 2.980 → 2.882 | 5/9 |
| `--skewed` | 4 | 0.991 → 0.934 | 3.343 → 3.289 | 6/9 |
| `--short-range` | 4 | 0.667 → 0.447 | 1.454 → 1.586 | 7/7 |

Use `--short-range --workers 4 --samples 7 --phase-times` to exercise
eight individual jobs, four files with 11,000 functions each followed
by four with 30 each. With half as many files of each size and two
workers, the median fell from 0.592 to 0.332 seconds (7/7 faster).
The eight-file run traded more simultaneous work for lower latency.
In a separate leak-checked four-worker run peak live bytes rose from
124 to 136 MB, with the same 14,253,831 allocations.

The alternating runs showed a 3.6% slower one-worker compiler median
despite the unchanged sequential path. A separate control ran both
one-worker probes concurrently on CPUs 1 and 2, swapping assignments
each pair to reduce sensitivity to changes in host load. Over 12 pairs
the compiler medians were 6.184 and 6.192 seconds (6/12 faster), and
the skewed medians were 3.056 and 3.067 (2/12 faster). These paired
controls share machine resources and are separate from the scaling runs.

## Source preparation before parallel parsing

In `0f571fd37` the Unicode normalizer and island masker share a 16-byte
search for quotes, comment openers and pass-specific bytes. A second
load offset by one checks the dash after a dash or opening brace,
including at the last lane. Each caller still interprets quotes and
handles the short tail using its own rules. The section splitter searches
for a newline followed by a file marker, with a separate check at byte
zero. It counts line feeds in blocks between markers. The newline after
a header can also introduce the next header of an empty file.

The comparison against `f2991fdd2` uses the same checkout lexer, local
runtime archive, CPU affinity and frozen 445-file input (16,115,304 bytes)
as the preceding scheduler experiment. The rebuilt compiler itself has
446 files. The bootstrap pins are unchanged. Each row gives the medians
of alternating pairs in seconds. Process wall time includes I/O, reporting
and tree release. The last column counts pairs with a faster parse.

| Input | Workers | Parse before → after | Process wall | Faster pairs |
| --- | ---: | ---: | ---: | ---: |
| Compiler | 1 | 6.066 → 6.210 | 6.463 → 6.591 | 4/7 |
| Compiler | 2 | 3.372 → 3.192 | 3.838 → 3.572 | 4/7 |
| Compiler | 4 | 2.003 → 1.748 | 2.366 → 2.285 | 6/7 |
| `--skewed` | 1 | 2.553 → 2.612 | 3.027 → 2.794 | 3/5 |
| `--skewed` | 4 | 1.278 → 1.134 | 1.469 → 1.270 | 4/5 |

The alternating compiler medians give 3.55× from one to four workers.
That ratio benefits from a slow one-worker median. A second control
ran one worker per binary simultaneously on CPUs 1 and 2, swapping CPUs
each pair. Compiler medians were 6.458 → 6.116 seconds (12/12 faster),
and skewed medians were 3.017 → 2.970 seconds (9/12 faster). These
concurrent controls share resources and are excluded from scaling ratios.

In separate four-worker probes, monotonic timestamps around the three
calls at the start of `parse-program-with-index-tuned` gave these medians
in milliseconds. The total is the median of per-run sums. Both inputs
improved in all seven pairs for that total. The larger differences in
whole-parser medians also include variation in parallel execution.

| Input | Unicode | Island masking | Section boundaries | Total |
| --- | ---: | ---: | ---: | ---: |
| Compiler | 86.7 → 67.6 | 93.3 → 72.6 | 74.7 → 24.2 | 256.7 → 163.4 |
| `--skewed` | 1.0 → 2.0 | 0.5 → 0.7 | 27.8 → 10.4 | 29.6 → 13.4 |

In the new compiler probe, thread CPU clocks inside the eight section
callbacks attributed a median 53% of callback CPU to lexing and header
construction, 40% to bodies and under 1% to local scope construction.
Between the first callback starting and the last finishing, 4.5% of
available worker time fell outside callbacks. This includes scheduling
and time waiting for the final jobs. These clocks were added to probe
IR only. The table of whole-parser times uses uninstrumented callbacks.

Module names, byte ranges and line numbers matched across all runs.
Separate leak-checked runs of the compiler input saved 1,334 allocations
and 32,023 allocated bytes at both one and four workers. Four-worker
peak live bytes varied from 405 to 409 MB across those two runs.

## Layout state and lookahead ownership

The checkout layout pass in `00f8f6938` keeps one previous input token.
It appends a token and updates that reference together. Virtual
punctuation and leading inner attributes only change the output stack.
The pass now inspects the remaining input directly for field and header
lookahead, skips resetting flags that are already clear and avoids
counting delimiter frames when there are no active handlers or tries.

The frozen input, runtime archive and affinity policy match the preceding
experiment. These probes use `--lexer-root packages/stdlib` with the same
Stage 3 compiler. The library provider pin is unchanged, so a compiler
linked solely against that pin still uses its bundled lexer.

### Layout alone

Nine alternating pairs against `0040681ec` gave these medians in seconds.
Each worker count had eight faster parses. On `--skewed`, five pairs
gave 2.023 → 1.948 seconds at one worker and 0.784 → 0.669 at four.

| Workers | Parse before → after | Process CPU | Process wall |
| ---: | ---: | ---: | ---: |
| 1 | 5.067 → 4.588 | 5.336 → 4.847 | 5.401 → 4.882 |
| 2 | 3.092 → 2.626 | 6.037 → 5.270 | 3.449 → 2.948 |
| 4 | 1.894 → 1.532 | 6.246 → 5.417 | 2.197 → 1.930 |

In seven additional four-worker pairs, thread CPU clocks around the
calls in `source-slice` and `lex-and-header-sections` measured each
phase across 445 files. Median layout CPU fell from 1.722 to 1.106
seconds. Scanning took 0.597 → 0.657 seconds and building token columns
took 0.115 → 0.123. The timers were confined to the instrumented probes.

### Leak checks and scanner coverage

A temporary Stage 3 harness ran both layout implementations on the same
raw tokens. It compared token values, byte and line coordinates, virtual
flags and layout errors across the frozen compiler, checkout compiler,
546 standard-library files and 8,877 test inputs. Of the test inputs, 22
failed in the common scanner before layout, and 42 produced matching
layout errors. The previous lookahead rebuilt a list to skip an effect
argument. For a matched parenthesis the specialized drop loop kept a
reference to the first token. The new path uses the existing tail and
advances through qualified names once. The 128 cases that tripped leak
checks in the combined harness were clean with the new layout alone.

The Stage 3 lexer tests now compile the checkout scanner and layout as
separate modules and check for leaks when comparing rendered tokens.
This exposed another lifetime issue on large radix literals. For example,
`0x9E3779B9` leaked one block in the modular build. In that IR the
borrowed scan loop overwrote its high digits with a fresh carry list.
The combined parser probe emitted an owning loop and passed. In
`5078b65e1` the scanner returns the digits for formatting by its caller.
The modular lexer passed checks for 252 spellings up to 1,024 bits and
seven malformed inputs. These fixes change the lexer source. The general
compiler question of when a specialized loop can safely borrow an
argument that changes across iterations remains open.

The final checkout lexer saved 10,263,745 allocations and 254,332,648
cumulative bytes at both one and four workers. One-worker peak live
memory stayed at 551 MB. Four-worker peaks varied with scheduling.

### Both lexer changes

Seven new pairs against the same baseline gave the following compiler
medians. Compare within each run because absolute timings varied across
runs. The four-worker parse speedup relative to a single worker rose
from 2.88× to 3.02×. Including tree release and the rest of the probe,
the new process wall speedup was 2.55×.

| Workers | Parse before → after | Process CPU | Process wall | Faster parses |
| --- | ---: | ---: | ---: | ---: |
| 1 | 4.933 → 4.405 | 5.287 → 4.705 | 5.329 → 4.737 | 6/7 |
| 2 | 2.944 → 2.529 | 5.938 → 5.093 | 3.301 → 2.851 | 7/7 |
| 4 | 1.712 → 1.457 | 5.901 → 5.306 | 2.018 → 1.857 | 6/7 |

The four-worker release interval went from 275 to 358 ms in this run.
In 11 additional four-worker pairs it moved from 270 to 282 ms, with
six faster releases. Parsing improved from 1.580 to 1.407 seconds
(10/11 faster) and process wall time from 1.863 to 1.810 (9/11 faster).
The parser gain repeated, while the magnitude of the teardown cost varied.

## Returning inline byte storage

The allocator trace on the frozen 445-file compiler input found a single
walk releasing 8,336,934 small blocks. Constructor blocks could return
to another thread's heap in batches. Most strings still required an
individual return. The checkout runtime now uses the byte destructor's
storage check to let inline buffers join the existing batch. A buffer
owning an external allocation still runs its destructor.

In a two-worker trace there were exactly 4,108,195 remote blocks in both
runs. Individual remote frees fell from 683,457 to 938. Including batches,
the total number of publications to remote lists fell from 736,969 to
65,114 (91.2% fewer). The module and span report matched. These counts
measure teardown only.

In a stress test, one thread allocated 1,024 lists of 1,024 constructor
cells, each with a 1–32 byte inline buffer. Four other threads released
the lists. Median time over 11 pairs fell from 29.0 ms to 9.4 ms,
including synchronization and excluding the owner's subsequent drain.
In 12 paired single-worker runs of the compiler parser on separate cores
with placement swapped, medians were 3.754 s and 3.762 s. Timing noise
exceeded the difference. The prototype measurements used the
same parser object linked against each checkout runtime. The bootstrap
pins are unchanged.

## Source scans and task sizes

When both passes agree on comment and quote boundaries, the parser can
often establish in one scan that neither Unicode normalization nor island
masking will change the source. Ambiguous apostrophes, dash operators and
unquoted special bytes still take the original ordered passes. Line
comments use bounded byte search for LF.

A model of the section partitioner used 334 compiler sources (14.24 MB
including bundle framing). The sample follows imports from the 37 changed
modules under `compiler/cinch/` on the performance lane at `9cb8c138a`
relative to `4c816d18e`, excluding three imports absent from the checkout. All 334
files qualified individually for skipping both rewrites in the model.
The partitioner keeps files in source order and compares the distances
to the boundaries before and after the target, breaking ties early.

| Tasks | Largest group / mean before | After |
| ---: | ---: | ---: |
| 4 | 1.019 | 1.007 |
| 8 | 1.035 | 1.021 |
| 16 | 1.176 | 1.041 |
| 32 | 1.605 | 1.108 |
| 64 | 2.149 | 1.391 |

The largest byte group was unchanged on the 256-file skewed workload.
On the eight-file short-range workload at two workers, four groups had
a largest-to-mean ratio of 1.995 before and 1.008 after. At four workers
each of the eight files already gets its own task. File sizes are a
proxy for work. Parser timings and process CPU are still needed to
quantify the impact on scaling.

## Structural views and proof contexts

Shape expansion sees string labels before symbol interning. Local views
already have their labels in canonical order. For batches requesting at
least 16 labels in total, the parser builds a 64-bit mask and a sorted
field list once per candidate record. A missing bit rejects a candidate.
A hit still requires an exact ordered scan. The index preserves record
layout and the order of the class arguments. Noncanonical imported keys
use direct lookup. The cutoff is a performance choice. Sorting 128 fields
for three single-label requests cost 20.9 ms in the prototype, compared
with 5.8 ms for direct lookup.

These are median process wall times for nine alternating Stage 3 probe
pairs on one CPU. The probe constructs declarations with descending
numbered labels, calls `expand-shapes` and checks output counts. Each
successive view shifts the requested label range by one. The measurement
includes teardown and excludes lexing and type checking.

| Case | Records × fields | Views × labels | Before (ms) | After (ms) |
| --- | ---: | ---: | ---: | ---: |
| Few requests | 400 × 128 | 3 × 1 | 6.14 | 5.54 |
| Matching views | 200 × 48 | 10 × 24 | 43.66 | 19.68 |
| Mostly missing | 500 × 24 | 96 × 10 | 302.16 | 37.22 |
| Wide records | 250 × 128 | 12 × 96 | 376.46 | 90.58 |

For a source workload, save a probe built against the old Stage 3 with
`--save-probe` and pass it as `--baseline` after rebuilding. Each of eight
files contains 96 records with 24 fields and 64 ten-field views. Fifteen
views match every record in the file.

```sh
python3 tooling/bench_compiler_parsing.py --shapes --workers 1 4 --samples 7 --phase-times
python3 tooling/bench_compiler_parsing.py --shapes --workers 1 4 --samples 1 --alloc-stats
```

The eight-file source workload (358,135 bytes) gave these medians over
seven alternating pairs. The two probes used the same compiler modules
apart from shape expansion. Allocation stats came from separate leak
checks. Wall time includes startup and teardown.

| Runtime workers | Parse (ms) | Wall (ms) | Teardown (ms) | Allocated (MB) |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 441.9 → 167.7 | 494.4 → 209.3 | 43.9 → 37.3 | 285.3 → 97.2 |
| 4 | 227.2 → 88.9 | 276.5 → 137.3 | 44.4 → 34.6 | 288.7 → 100.5 |

Four workers now parse this input 1.89 times as fast as one. Most of
the improvement came from doing less work per record at both widths.

In inference, `proof-env-after-term` can return immediately for a local,
a literal or a lambda because evaluating these terms cannot write. Only
`ref-set` can add a postcondition. It uses the pre-write context to derive
the new fact and adds it to the environment after invalidation. Other
terms with live evidence still use normalized Core to discover writes,
including those through calls and implicit arguments.

A separate Stage 3 probe applied the helper 5,000 times to one local in
a scope of 64 locals and one live proof. Runtime allocation counts fell
from 1,775,238 to 238 blocks. A tuple containing the local still takes
the general path and fell from 1,800,241 to 30,241 blocks. Both versions
returned 65 bindings with zero reported leaks. These counts isolate
proof bookkeeping. They do not predict whole-compiler speedups.

A cache of arbitrary refinement implications keyed only by two type
IDs would lose information here. The checker uses `UType`, a store with
mutable metavariables, and local assumptions that can be invalidated.
The packed type pool currently serves ANF passes. Reuse in inference
needs a restricted closed domain or keys that account for those inputs.

## Comparing Stage 3 checkers

Use the same stage's base package for both executables. Save the old
binary before rebuilding. The timing command starts a new process for
each sample. It uses the default compiler tuning with a runtime thread
budget set by `CINCH_THREADS`. In particular a one-thread run still
includes any work needed to prepare parallel batches. To vary compiler
batch sizes too, use `--explicit-jobs`. That mode uses the regular
`--check-types --jobs N` path for process wall time or allocation counts.
At 96 definitions the default tuning uses one item per batch, while
explicitly selecting four workers targets three items per batch in
`tuning-chunk-size` when all 96 belong to one work list.

```sh
node tooling/bench_compiler_checking.mjs --baseline "$old" --workers 1,2,4 --samples 7
node tooling/bench_compiler_checking.mjs --baseline "$old" --workers 1,4 --alloc-stats --samples 1
node tooling/bench_compiler_checking.mjs --baseline "$old" --workers 1,2,4 --explicit-jobs --case skewed
```

Select a workload with `--case` and vary the number of generated
definitions with `--count`. Compare median `check_ns` separately from
`parse_ns` and whole-process `wall_ns`. The checker interval includes
overlays, elaboration and diagnostics. Allocation counts include startup.
The runner fails on a refused program or missing counters. Run negative
tests for invalidated evidence and mismatched calls separately.

| Workload | What to look for |
| --- | --- |
| `facts` | Tuple components read a local under a live bound. The last component uses the bound. |
| `callbacks` | A later list argument determines which of two record types supplies a field to a lambda. |
| `lattice` | Separate functions weaken the same pair of refinements under different local binders. |
| `skewed` | A block of expensive tuple checks precedes many trivial definitions. Compare the tail at several worker counts. |
| `positivity` | Each recursive type has a field under a list. Checking that field needs the checked declaration of the enclosing type. |

### Where the shortcuts fit

* `infer/bisim.prime-lambda-domains` already probes later monomorphic
  arguments before checking a lambda. Its eligibility scan and the
  subsequent trial unifications inspect some arguments twice. A fused
  walk must use the original store to locate ordinary arrows. An earlier
  trial can solve a result variable and expose an arrow the original
  check would never reach. Keep actual argument checks in source order.
* `proof.search` prepares ordered normalized hypotheses once. Ordinary
  and integer search now share `search-normal`. Exact sibling goals in a
  conjunction can use the same proof. Alternatives, negated goals and
  derived rows stay local to each branch. The kernel checks the result
  against the original hypotheses and goal, including both siblings.
* `infer/laws.check-body-work-parallel` already starts each definition
  from an independent logical store. `finish-body-items` threads a
  dictionary table in source order and stops at the first fatal error.
  Moving work across that boundary must preserve both properties.
* The modular builder already sends a checked interface before code
  generation. With shared module caching and prebuilt inputs disabled,
  compare cold builds with `CINCH_MODULE_OVERLAP=0` and the default
  using the same worker count above one. The consumer may have one
  unfinished producer. It must wait for the final ABI and the preview
  must match the completed row. Signature-only publication would need
  a separate contract for transparent bodies, proofs and inferred facts.
* The payloads of `List`, `Option` and both `Result` parameters in
  `data/core` occur positively. A variance mask alone cannot authorize
  generic weakening. `core/reduce.forgotten` checks carrier, tuple and
  qualified-closure projections. Generic application would need a new
  checked Core rule and matching interface evidence. Function inputs
  reverse polarity and writable payloads must remain invariant.

### Measuring proof reuse

A native probe called the ordinary and integer provers directly. Each
run counted successful proofs. The direct and mixed inputs put 24
unrelated bounds before `x <= y` and `y <= z`. The transitive inputs
used just those two bounds to prove `x <= z` once or twice in the same
goal. Times are median process milliseconds over nine alternating pairs.
Block counts came from separate leak-checked runs.

| Goal | Searches | Before → after (ms) | Blocks before → after |
| --- | ---: | ---: | ---: |
| Direct | 15,000 | 124.54 → 125.25 | 4,185,176 → 4,170,176 |
| Two conjuncts | 10,000 | 125.89 → 120.03 | 5,710,176 → 4,660,176 |
| Four mixed conjuncts | 5,000 | 128.73 → 97.70 | 5,755,178 → 4,190,178 |
| One transitive goal | 1,000 | 11.90 → 11.94 | 428,194 → 421,194 |
| Repeated transitive goal | 1,000 | 39.70 → 24.49 | 861,195 → 511,195 |
| Repeated goal with omega | 1,000 | 48.11 → 29.90 | 993,195 → 577,195 |

For whole-checker comparisons, the control was a relink of the same
Stage 2 objects. Rebuilding an unchanged proof module reproduced its IR
and the control binary byte for byte. Swapping one module at a time
isolated the two changes below. The table shows median `check_ns` in
milliseconds over seven paired runs of 144 definitions. Block counts
use a separate 96-definition run with one worker.

| Change and case | One worker | Four workers | Blocks |
| --- | ---: | ---: | ---: |
| Deferred proof context, `facts` | 361.7 → 352.0 | 956.3 → 703.5 | 9,011,395 → 8,418,787 |
| Local proof reuse, `lattice` | 591.9 → 558.5 | 966.3 → 967.2 | 12,455,997 → 12,440,924 |

Single-worker checker time fell in five of seven pairs in each case.
Four workers were still slower than one. The separate scopes in
`lattice` limit the effect of reuse within a single search.

### Checking nested parameters

`infer/alloc.checked-positive-data` can rebuild a complete declaration
and recheck its constructors for each lookup. `positivity.nested-positive`
already needs the definition to check the kind and arity. Passing that
definition to the parameter checks avoids another lookup at each level.
The recursion guard still uses the nominal name and parameter position.
The tests cover a two-parameter wrapper with an argument in a negative
position, including a case where its other argument was already accepted.

With 192 recursive types in `positivity`, one worker allocated 6,704,803
blocks, down from 6,860,515 (811 fewer per type). Checker time fell in
five of seven pairs, with medians of 225 and 156 ms. This workload selects
the expensive path deliberately. It measures strict positivity checking,
which provides no authority to weaken an applied type in Core.

### Experiments left out

* **Call hints.** A fused scan leaked 672 blocks for 96 callbacks. A
  second version saved the inferred hints for the existing second pass
  and passed leak checks. It saved only 288 of 6,337,853 blocks. With
  144 callbacks it won three of five checker timings on one worker and
  two of five on four workers. Keep the existing source-order checks.
* **Worker stores.** Moving the clean starting store into a batch
  closure leaked 4,318 blocks on 96 skewed definitions. Preparing the
  store once before dispatch and passing it directly avoided that leak,
  saving 192 of 6,408,492 blocks. With explicit jobs and 192 definitions,
  four-worker wall time fell from 1,012 to 960 ms in the median of five
  pairs. This small change left most of the cost of sharing the input
  graph in place. The runtime experiment below isolates that cost.
* **Header overlap.** Three alternating cold pairs built the 12-module
  import closure of `cinch/parse/shapes` with four jobs and no shared
  module cache, prebuilt modules or final link. The existing preview
  let one or two consumers check ahead in each enabled run. All module
  digests and entry IR hashes matched. Median elapsed time was 15.04 s
  disabled and 15.27 s enabled, with only one faster pair. This small
  graph gives no evidence for relaxing the final ABI barrier.

### Sharing checker inputs

The four-worker CPU profile for 240 `facts` definitions put 324 of
994 sampled milliseconds in `rc::mark_mt_pointer_reversal`. The usual
mark stack had already filled on deep inputs. Returning from a child of
a wide block then scanned down from the top to find its tagged link, for
quadratic work across the block. The fallback now keeps eight return
cursors for blocks wider than 16 words. Longer chains still have the
original scan. There is no heap allocation or change to destruction order.
The same routine accounted for 18 of 742 sampled milliseconds in the
follow-up profile. These two profiles used Stage 2 objects.

To isolate the runtime in the final build, relink Stage 3 using its
`link-objects.json` order, base object and pinned archive first. This
reproduced the bootstrap binary byte for byte. Then swap only the archive
for a release build of the checkout runtime before and after the cursor
change. The bootstrap pin itself is unchanged. The table gives medians
of 11 alternating pairs on this four-core quota with 240 definitions.
Checker time comes from `--time-check-types`. Process CPU and wall time
include startup, loading the base package and teardown.

| Case | Workers | Check (ms) | Process CPU (ms) | Wall (ms) | Faster checks |
| --- | ---: | ---: | ---: | ---: | ---: |
| Facts | 1 | 474 → 510 | 788 → 832 | 789 → 833 | 4/11 |
| Facts | 4 | 825 → 357 | 1,862 → 1,068 | 1,432 → 688 | 9/11 |
| Callbacks | 1 | 152 → 157 | 440 → 442 | 441 → 443 | 3/11 |
| Callbacks | 4 | 639 → 168 | 1,002 → 540 | 931 → 469 | 11/11 |

With four workers, checking `facts` now beats one worker. Callbacks
still cost more in parallel. In separate leak-checked runs of all five
cases with 144 definitions, both runtime versions allocated the same
number of blocks at each worker count.

Single-worker observations varied widely. In a separate 31-pair run
pinned to one CPU, checker medians were 470 → 489 ms for `facts` and
152 → 154 ms for `callbacks`. The new runtime won 16 and 15 pairs
respectively. The samples do not establish a single-worker improvement
and a small regression remains possible.

## Reusing work in the checker and editor

### Editor requests

`reanalyze` bundles the open source files on a semantic edit. A completion
request already uses the saved analysis. It previously split the file into
lines separately for attributes and dot completion, then walked from the
beginning of the file to the enclosing equation.

The server now keeps the last queried document's lines in one array.
Completion, hover, definition and elaboration queries share that array.
Opening, changing or closing any file drops it, even when the semantic
fingerprint allows reuse of the checked program. A request for another
open document replaces the array. The first request after a change still
pays for splitting the text. Ordinary parameter lookup walks backward to
the enclosing equation. An adjacent signature in the current text can
recover the receiver type while the editor holds an incomplete program.
This is a source heuristic. The server still checks whole bundles on edits,
and uses the full set of facts when simulating a meta rule.

Interface schemes are indexed once per loaded interface snapshot. The
parser's type members are indexed only if expansion fails. Successful
expansion already supplies the declarations to index.

```sh
taskset -c 3 python3 tooling/bench_compiler_lsp.py --baseline /path/to/old/cinch --rounds 4
python3 tooling/bench_compiler_lsp.py --baseline /path/to/old/cinch --alloc-stats
```

On this Linux x86-64 host, four alternating pairs compared the previous
Stage 3 binary at `047c6ab50` with `18a51f8f8`, including the
`b530e5d9a` main merge. Both used the same base package. Each process
opened a 4,004-line file, made four full-buffer edits and requested 13
completions per version. The driver checked every response as the
signature alternated between two receiver types. The table shows medians
over 20 versions per build. Each warm sample is the median of 12 requests.

| Operation | Previous (ms) | Rebuilt (ms) |
| --- | ---: | ---: |
| Open or change through diagnostics | 69.86 | 58.52 |
| First completion after edit | 2.184 | 0.591 |
| Repeated completion | 2.010 | 0.042 |

These are end-to-end stdio measurements under concurrent build load.
Edit times overlapped substantially. The result is specific to a short
equation after a long comment prefix. A separate allocation run reported
916,369,389 versus 745,920,697 cumulative bytes and zero leaked blocks for
both processes. Peak live bytes stayed near 143 MB.

### Scheme opening

`cinch/instantiate` handles missing native variants from imported bodies.
Inference opens schemes in `cinch/type`. There the identity of a new meta
or skolem depends on the store. A cache of opened types across independent
calls would couple constraints. A scheme with no quantifiers can return
its existing body and requirements directly. For a polymorphic scheme,
the output substitution and the environment for later dependent kinds
share each binding. The last binder needs no temporary environment.
The order of the substitution and the allocation of fresh IDs are unchanged.

In a single-worker experiment replacing only `type` and `type/subst` in
the previous Stage 3 link, the five 144-definition cases in
`tooling/bench_compiler_checking.mjs --alloc-stats` saved 1,105 to 15,793
allocated blocks per process. On `facts` the count went from 9,776,311
to 9,760,518. The process includes package loading. These small changes
do not establish a wall-time improvement.

With all changes through `18a51f8f8` included, the same workloads saved
1,028 to 15,716 blocks at both one and four workers. The largest saving
was 419,836 bytes in the single-worker `facts` run. These figures compare
whole binaries and include the intervening main changes.

### Error recovery

A failed projection that returned `CError` and added a diagnostic can
propagate through further projections. This keeps the original error for
`p.nmae.tls.port` and skips two follow-up complaints about unknown
receivers. Treating every `UError` as evidence would be unsound. Some
inference paths also use it to indicate the absence of an expected type.

Record initializers retain the field labels around newly added errors.
The old log tail is shared. Rendering the path waits until the checker
reads the diagnostics, so failed trials can discard their errors without
formatting types. For a nested literal, the message retains its leaf
span and describes the path, for example `tls.port`. This applies where
the initializer still has source labels. Shape adapters lower to ordinary
instance methods. A general fix for a missing shape field would need both
the source location and a well-typed value to insert.

### Failed constraints and method evidence

An effectful arrow has three checks in order. If its domain adds an
error, unifying the effects could still bind a label argument. If its
effects fail, unifying the result could bind another unrelated variable.
The checker now stops at each of those boundaries. It compares diagnostic
counts with the incoming store so a previous error does not disable a
later check. This leaves successful earlier bindings intact. A speculative
caller that needs full rollback must still keep the input store.

The proof checker consults the selected method body first. Some bounded
integer types have no representation in the total-function evaluator.
For those calls the fallback trusts the standard library layout. It
requires a canonical imported dictionary from `data/machine` or
`data/wide`, a matching class, selector, slot, carrier, factory and method
type, and no selected body for that slot. It cannot certify a replacement
library's implementation from its name. The instance runner checks
rejected evidence alongside valid `I64` and `U8` calls.

Instance overlap checking now filters ordinary instances and reverses
their order in one fold. The indexer walks backwards, so each bucket
contains later candidates and the first diagnostic follows source order.

### Package and pool boundaries

* The binary package reader in `cinch/package/lazy` selects a transitive
  module closure. `cinch/load` indexes accepted value entries by identity.
  To isolate the additional cost of preparing display records, a local
  experiment omitted `read-values` for a type check importing `data/list`
  and calling `map`. Allocated bytes dropped from 389,386,520 to
  389,185,633. This measures only the display records. It leaves contract
  decoding and validation in place. A symbol-level format should first
  account for signature dependencies, instance selection, native bodies
  and validation of the enclosing contract.
* The current ANF pool stores rows, head symbols, extra payloads and a
  deduplication index. Its conversion strips `URequire` and uses the same
  refinement tag for a predicate ID and a former's symbol ID. Copying and
  rebasing those rows cannot reconstruct a checked scheme. An interface
  encoding needs lossless tags and an explicit ID remapping contract.
* Dictionary trials use the inference store. A failed trial can continue
  with the original store. A high-water mark on the ANF pool would miss
  this work. A future mutable pool would also have to undo deduplication
  entries and side tables before reusing IDs.
* The shape pass constructs readers and, for updates, writers using
  labels. A byte offset alone cannot specify the value representation,
  ownership transfer or reconstruction of an updated record. Inspect
  the specialized entry point before attributing runtime allocations to
  a generic adapter that remains elsewhere in the module. On the first
  Stage 2 build, `direct_read`'s reader and the entry points of `inline`,
  `local_partial`, `open` and `two_shapes` in `seed/tests/cinch/shape_syntax`
  had no heap allocation or indirect apply. The top-level `partial`
  entry allocated a one-field constructor and called specialized readers
  directly.

## Scaling the parser after contextual queries

A CPU profile of a file containing 12,000 functions showed why dividing
a file among four workers appeared to produce a tenfold speedup.
Before dispatching each declaration, the parser searched the entire
prefix for a signature named `query`. Splitting the work also shortened
those searches. The checker for that contextual keyword now runs only
when the declaration begins with `query`. The token partitioner keeps
such a block together because a signature in an earlier group can
change the meaning of the final equation.

For large files of simple signatures and equations, workers now lex
and parse their own ranges on the existing `parMap` pool. The layout
wrapper around a sequence of modules used to hide those modules from
the token range splitter. Whole modules with simple members can also
use the new path. Proposed cuts start at column one after LF. Each
worker checks its bounds, token classes, layout and declaration kinds.
All ranges must finish at EOF with a compatible operator environment.
If any fails, the normal parser handles the original file and diagnostics.
Block-wide lowering and the final module order remain deterministic.
The fast path begins at 128 KiB and targets at least 64 KiB per task.

### Paired Stage 3 measurements

Six alternating pairs per worker count compared `4dc132fae` with
`da485510f` on Linux x86-64 with a four-CPU quota. Both probes used
the same pinned library and runtime. The compiler input is the frozen
16,432,674-byte bundle from the earlier stage, including its entry.
Each pair produced identical module names, order and source coordinates.
The table reports median seconds inside the parser. Speedups compare
one worker with four on the same revision.

| Source | Revision | 1 worker | 2 workers | 4 workers | Speedup |
| --- | --- | ---: | ---: | ---: | ---: |
| 12,000 functions | Before | 3.839 | 0.721 | 0.377 | 10.17× |
| 12,000 functions | After | 0.217 | 0.163 | 0.104 | 2.09× |
| 128 modules in one file | Before | 0.608 | 0.548 | 0.554 | 1.10× |
| 128 modules in one file | After | 0.261 | 0.185 | 0.128 | 2.04× |
| Compiler bundle | Before | 4.223 | 2.298 | 1.923 | 2.20× |
| Compiler bundle | After | 4.096 | 2.443 | 1.616 | 2.53× |

Both generated files improved in all six pairs at every worker count.
The bundle still uses its existing file-level scheduling. Only two
one-worker and four four-worker pairs favored the new parser, and the
two-worker median grew. The bundle evidence is inconclusive. Including
startup, input and tree release, the new bundle medians were 4.50 and
2.24 seconds on one and four workers. None of these ratios measures a
complete compilation.

A separate leak-checked run on 12,000 functions reduced four-worker
peak live bytes from 51,076,084 to 28,087,972. Cumulative allocated
bytes increased from 105,998,869 to 110,250,821. Each range still needs
its own byte copy of the input. The one-worker run reduced peak bytes
from 45,340,582 to 41,404,182 and cumulative bytes from 87,584,588 to
84,415,924.

## Removing unnecessary work after parsing

The parser and resolver both reach `expand-shapes`. For modules without
imported structural declarations, the compiler now checks whether a local
shape or effect alias, a spread field or a literal shape domain can require
expansion. A partial application drops leading arguments, so the signature
scan must include later domains. It follows quantifiers and effectful arrows
and leaves recovery types on the diagnostic path. The pass returns the
original list if no rewrite can apply. Fixity validation also skips operator
ownership checks when the module declares no fixities.

### Measuring the serial work

On Linux, build a probe on each revision with
`python3 tooling/bench_compiler_parsing.py --map-times --samples 6 --workers 1 2 4`.
Use `--save-probe` on the first revision and `--baseline` on the second.
The optional linker wrappers time top-level `parMap` calls on the initiating
thread through the join. The map interval includes scheduling, copying and
waits. It cannot tell how many workers were busy. Time between several
maps is still part of the parse interval. With no maps, the before and
after columns stay empty. A saved probe without the wrappers leaves all
four map columns empty. The wrappers verify the clock boundaries against
the parser's own elapsed time.

### Paired results

Six pairs compared the Stage 3 compiler at `acabe4330` with the shape
and fixity changes in `d8101dfc3`, before integrating the later Datalog
rewrite. Both probes included the same timing wrappers. They used the
previous section's frozen inputs and pinned provider, with the same four
CPU quota. Each pair alternated execution order. Entries are independent
medians in milliseconds. The last column covers only the final serial
part of the parse, before reporting and dropping the tree.

| Input | Probe | 1 worker | 2 workers | 4 workers | After last map at 4 |
| --- | --- | ---: | ---: | ---: | ---: |
| 12,000 functions | Before | 232 | 133 | 110 | 24.1 |
| 12,000 functions | After | 189 | 114 | 86 | 4.4 |
| 128 modules | Before | 267 | 155 | 120 | 25.2 |
| 128 modules | After | 228 | 130 | 102 | 5.4 |
| 456 compiler files | Before | 4,236 | 2,285 | 1,631 | 74.0 |
| 456 compiler files | After | 4,416 | 2,171 | 1,720 | 56.3 |

Both generated inputs improved in every four-worker pair. The compiler
bundle took longer at the median on one and four workers. Only one
one-worker pair and three four-worker pairs favored the new code on that
input. The shorter serial tail did not consistently improve the whole
parse. At four workers the new bundle spent 147 ms before the first map
and 1,515 ms inside it. Overall process time including startup and release
went from 4.68 s on one worker to 2.03 s on four, a 2.31× speedup.

In a separate leak-checked run the function file allocated 240,007
fewer blocks at both one and four workers. Four-worker cumulative
allocation dropped from 110.3 MB to 103.8 MB, while peak live bytes rose
from 28.8 MB to 32.1 MB. The 128-module file allocated 308,868 fewer
blocks. The structural adapter workload still exercised expansion.

A separate task-count experiment compared two with four groups per
worker. Four groups helped the compiler bundle in a five-sample run
but the advantage disappeared in a six-pair repeat, and each extra group
copies the input. The parser still targets two groups per explicit worker.

### Remaining source preparation cost

The x86-64 Stage 3 code for `parse/source.source-candidate` calls the
provider for each SIMD splat, compare and movemask. With separate object
files the compiler cannot see through those calls. In a scratch IR
experiment on the 456-file bundle, local inline bodies for those three
operations and U32 bitwise AND and OR reduced median thread CPU to the
first map from 180 to 60 ms over ten alternating runs. That diagnostic
stopped at the map entry. It establishes neither a whole-parse speedup
nor a safe way to inline arbitrary imports. The provider and generated
code are unchanged by this experiment. A production solution would need
to carry checked, target-compatible bodies across the interface boundary.

### Integration with main

Main's shared relational plan now builds final modules in a new location.
Both query lowering and the final rewrite pass keep their declaration
lists directly. After merging `64ee40de5`, the N-1 self-hosted build
produced identical Stage 2 and Stage 3 binaries across 461 modules.
The interface self-check, changed-source check and smoke tests passed.
Peak Stage 3 RSS was 2.46 GiB. CPU and memory exceeded the repository's
stored telemetry thresholds on this Linux build without PGO.

The post-merge check passed 856 seed unit tests and 72 Stage 3 tests
across `bootstrap_parse`, `shape_syntax`, `fixity_interfaces` and
`cinch_datalog`. The stage runner's CLI tests now select its matched
standalone executable. The package test checks the actual serialized
declarations, since the compatibility reader drops legacy bodies on
migration. The producer's packed output matched byte for byte before
and after the shape change.

Five fresh `--map-times` samples per worker count on `63feaaf9b` gave the
following parse medians in milliseconds. This bundle contains 461
compiler modules plus Main (462 files, 16,443,666 bytes). Use these
ratios for scaling within the merged revision. The earlier paired
experiment used a different input.

| Input | 1 worker | 2 workers | 4 workers | 4-worker speedup |
| --- | ---: | ---: | ---: | ---: |
| 12,000 functions | 193.0 | 115.5 | 100.4 | 1.92× |
| 128 modules | 241.1 | 137.9 | 103.9 | 2.32× |
| Compiler bundle | 3,763 | 2,179 | 1,484 | 2.54× |

The four-worker bundle spent a median 150 ms before the map, 1,209 ms
in the map and 57 ms afterward. Tree release took a further 286 ms.
Individual parse times ranged from 3.34 to 4.65 s on one worker and
1.31 to 1.70 s on four. Wall time for the parser process fell from
4.09 to 1.86 s (2.20×). These measurements exclude checking and code
generation. They do not establish linear scaling of the compiler.

## Shortening serial work in parsing and structural checks

### Source preparation

The first unquoted exclamation mark in the frozen 462-file bundle is
a negation in a target condition, more than 16 MB into the input. It
used to restart both Unicode normalization and island masking at byte
zero. Preflight now shares the opener test with the masker. It skips
ordinary negations and identifier suffixes, and returns the first byte
where the two scans might disagree.

Both passes can resume at that boundary on unchanged input. A real
Unicode substitution preserves the original prefix and restarts masking
at zero, since an alias can change an earlier delimiter. An invalid
UTF-8 sequence still cancels normalization. A differential probe compared
both buffers before and after the change on 551 inputs, including the
compiler, syntax fixtures, delimiter alignments and malformed byte
sequences. Both probes reported zero leaked blocks and all buffers matched.

### Structural dependencies

The existing nested Boxed workload has 64 functions. Each calls its
predecessor. A four-worker CPU profile attributed 4,495 of 4,501
samples to the initiating thread. Reconstructing each root revisited
already registered dependencies, converted them to JSON and checked
their entire closures again. The release walk alone accounted for
1,246 samples.

Registration still visits children before the parent. A dependency
with an existing name can supply a missing child. After that traversal,
a hit in the structural binding table makes the parent's insertion
redundant. For an equal binding the old operation returned the same
context, and on a conflict the caller kept that same context. The
shortcut is local to this caller. It neither caches a validity judgment
by name nor changes conflict checking in other callers. New bodies
still require scheme and dependency checks, and the independent final
validation still reconstructs bodies from Core.

### Reproducing the measurements

Run these commands from the repository root with a built Stage 3.
The compiler benchmark sets both the runtime budget and the explicit
compiler job count. It compares emitted bytes and checks for leaks in
separate instrumented runs. Wall and process CPU medians use fresh,
uninstrumented processes. The speedup column compares wall times
against one worker for the same executable.

```sh
c=build/bootstrap/stage3/cinch
python3 tooling/bench_compiler_scaling.py "$c" --workers 1 2 4 --case ir \
    --samples 7 --types 640 --widths 640
python3 tooling/bench_compiler_scaling.py "$c" --workers 1 2 4 --case nested --samples 5
python3 tooling/bench_compiler_scaling.py "$before" "$c" --workers 4 --case nested --samples 3
```

Use the saved pre-registration Stage 3 executable from `9a7ad6cad`
as `$before`. The builds used the same pinned runtime and library on
Linux x86-64 with a four-CPU quota. The following full-process wall times
include checking, IR emission and release, and exclude linking and LLVM
optimization. The first two cases use seven samples per worker count,
the nested cases five. Each row produced byte-identical LLVM IR across
the three worker counts.

| Standalone input | 1 worker (ms) | 2 workers (ms) | 4 workers (ms) | 1→4 speedup |
| --- | ---: | ---: | ---: | ---: |
| 640 exported functions | 531.72 | 533.71 | 503.30 | 1.06× |
| 640 data types and a typed call chain | 2,327.15 | 1,994.58 | 1,787.30 | 1.30× |
| 64 nested functions, no families | 799.62 | 933.47 | 883.19 | 0.91× |
| 64 nested functions, 32 families | 905.87 | 867.91 | 1,046.36 | 0.87× |

The four-worker process used 576 ms of CPU for 503 ms of wall time on
the exports and 2,664 ms for 1,787 ms on the typed chain. That averages
only 1.14 and 1.49 busy CPUs. Both nested cases remained effectively
serial. Removing work from the registry helps every worker count but
leaves ample scope for parallelism elsewhere.

Three alternating pairs per input at four workers directly compared the
pre-registration build and the new build. Both produced identical LLVM
IR and zero leaked blocks on the instrumented run.

| Nested chain | Wall time (s) | Speedup at fixed jobs | Blocks allocated | Cumulative bytes |
| --- | ---: | ---: | ---: | ---: |
| No families | 14.497 → 0.893 | 16.2× | 422,456,410 → 20,850,142 | 9.75 GB → 0.50 GB |
| 32 families | 14.069 → 0.891 | 15.8× | 423,114,483 → 21,508,215 | 9.77 GB → 0.52 GB |

Peak live storage stayed near 33 MB. The large reductions are in
allocation traffic and repeated validation. They are specific to these
dependency chains.

### Parser scaling on the same host

Eight alternating pairs per worker count compared `2249c3793` with
the new parser on the same 16,443,666 bytes and pinned provider.
The compiler bundle contains 461 modules plus Main. Each pair returned
the same module order and source coordinates. Times below are parser
medians in milliseconds, with the old measurement first.

| Input | 1 worker | 2 workers | 4 workers | New 1→4 speedup | Faster pairs at 4 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 12,000 functions | 178 → 185 | 112 → 117 | 89 → 86 | 2.16× | 5/8 |
| 128 modules | 210 → 216 | 125 → 124 | 95 → 103 | 2.10× | 3/8 |
| Compiler bundle | 4,767 → 3,954 | 2,313 → 2,236 | 1,773 → 1,666 | 2.37× | 4/8 |

At four workers, median preparation before the first map fell from
151 to 68 ms. Nine separate alternating pairs measuring initiating
thread CPU to that point gave 159 and 73 ms. The new map took 1,516 ms,
the work after it 58 ms and release another 272 ms. Whole parser process
time fell from 4.24 s on one worker to 2.01 s on four (2.11×).

The preparation saving is clearer than the change in overall speed.
Four-worker parsing ranged from 1.16 to 2.22 s before and 1.19 to
2.23 s after. The one-worker median improved by more than the saved
scan time, and the measured ratio on this input fell from 2.69× to
2.37×. The smaller controls contain no special syntax. The samples
do not establish an improvement on either control or linear scaling.

### Worker distribution

A separate diagnostic build timed the eight group callbacks on four
participants. It linked the same instrumented parser objects against
the pinned runtime and a release build of the checkout runtime. In ten
repeat runs the pinned runtime assigned three groups to one participant
and one to another four times. The checkout runtime ran two groups per
participant all ten times. Median map time was 1,286 ms with the pin
and 966 ms with the checkout. Group counts alone cannot explain this
difference. The runtimes also differ in allocation and release behavior.

A third scratch build prefetched the next parent header on the way back
up the release walk. Median teardown declined from 261 to 244 ms but
the parser median went from 1,104 to 1,110 ms. No prefetch or provider
pin changes were made.

### Verification and limits

Both N-1 self-hosted rebuilds reached a byte-identical Stage 2/3 fixed
point. The final Stage 3 compiled 461 modules in 267 s and reused 474
native objects. Layout, smoke, interface and changed-source checks passed.
Stage 3 used 896 CPU seconds and 2.39 GiB peak RSS. The changed-source
probe peaked at 2.86 GiB. CPU and memory exceeded the repository's stored
thresholds. This Linux run used four jobs without PGO.

All 18 Stage 3 tests in `bootstrap_parse`, `syntax_sigil_identifiers`,
`syntax_islands`, `syntax_island_mask` and `structural_dependencies`
passed. The export fixture now supplies the filename `Main.cinch`
to match the qualified name it asserts. The old and new compilers
both used the supplied filename as the module name. The seed passed
the four island mask tests and the shared-dependency test.

Five of seven `proof_guarded_lets` tests failed identically on the
original and final Stage 3 binaries. Four existing Rust-only
`structural_checked_source` tests stopped in seed termination checking,
before their structural certificate assertions. The seed checker and
those fixtures are unchanged.

## Column construction and return ownership

### Removing per-row copies

A consuming arrow on `cbuild-push` did not stop callers from copying an
unrestricted builder before calling it. The builder type itself now has
multiplicity `%1`. Its constructor is private. The first write to an
empty builder allocates fresh storage, and growth copies the live prefix.
Writes with spare capacity go straight to the buffer. A temporary
reference introduced by lowering can make a runtime reference count
greater than one even when the caller has given up its last use.

The distinction matters in ANF lowering and compaction. A diagnostic
Linux link wrapped `cinch_bytes_ensure_unique` and counted the input
length whenever the result pointer changed. These are cumulative bytes
copied by that operation with one worker. They exclude explicit copies
during capacity growth. Persistent `PackedCol` updates retain the check.

| Input | Rows | Bytes before | Bytes with linear builders |
| --- | ---: | ---: | ---: |
| Exports | 160 | 58,304,236 | 2,107,508 |
| Exports | 320 | 230,981,676 | 7,588,788 |
| Exports | 640 | 919,478,956 | 28,688,948 |
| Typed chain | 160 | 134,965,784 | 6,455,584 |
| Typed chain | 320 | 537,087,064 | 24,886,624 |
| Typed chain | 640 | 2,142,814,424 | 97,691,104 |

The remaining copy volume still grows roughly fourfold when the input
doubles. These measurements give no basis for dropping the persistent
column checks. The growth test builds 4,097 rows, checks the first and
last values, exercises both valid and out-of-bounds sets and verifies
a live persistent snapshot. The self-hosted run has a 16 MiB allocation
budget. A separate negative test tries to reuse a builder after freeze.

### Propagating lost return uniqueness

In a chain of calls that ends in a shared return, one function can
lose its unique-return guarantee per round. The old ANF pass walked all
survivors and rebuilt their symbol set every round. A CPU profile with
private function names recovered from the linker map showed repeated
visits to `node-is-unique-alloc-anf`.

The first round still checks every candidate against the same optimistic
set. After each round the pass clears rejected local symbols, preserves
imported facts and uses the existing reverse call graph to queue callers.
When several callees fail together a bitset deduplicates the next queue.
A single rejection can reuse its caller list directly. Before publishing
the result, a full pass validates survivors against the settled set.
The 4,096-round limit still drops local guarantees on exhaustion.

The shared-return test passes an argument through two calls that join
at a conditional. The caller retains the original across an update.
The test checks the result and requires a runtime uniqueness guard in
the updater. An explicit non-inlined checksum function keeps partial
evaluation from replacing the second read with a constant.

Across the six inputs above, the old and new compilers emitted identical
IR with zero leaks. On the typed chain, adding the worklist after the
builder change reduced allocations from 41,481,687 to 33,916,069 blocks
at 640 types. On the export case the extra queue bookkeeping increased
allocations slightly, from 6,577,444 to 6,589,262 blocks.

### Measuring scaling through IR emission

Compare a snapshot of `931bc7fdc` with `d56e0fb83` on the same host.
Keep `base.cpk` beside each executable. The second command needs
the full stage directory, including its link manifest and object files.

```sh
c=build/bootstrap/stage3/cinch
python3 tooling/bench_compiler_scaling.py "$before" "$c" --case ir \
  --workers 1 2 4 --widths 640 --types 640 --samples 7
python3 tooling/bench_compiler_scaling.py "$c" --case ir --map-times \
  --workers 1 2 4 --widths 640 --types 640 --samples 5
```

On a four-CPU Linux quota, the first command measures median wall time
in milliseconds from startup through writing LLVM IR. It excludes native compilation and
linking. Runs alternate and rotate the compiler and worker order.
Allocation and leak checks run separately and compare emitted bytes.

| Input and revision | 1 worker | 2 workers | 4 workers | 1→4 speedup |
| --- | ---: | ---: | ---: | ---: |
| 640 exports before | 602.70 | 578.72 | 502.83 | 1.20× |
| 640 exports after | 354.10 | 372.70 | 388.74 | 0.91× |
| 640 typed calls before | 2,275.63 | 2,107.36 | 1,820.61 | 1.25× |
| 640 typed calls after | 1,675.38 | 1,446.25 | 1,185.32 | 1.41× |

At four workers the typed case took 35% less time and the export case
took 23% less time than the previous compiler. The export case still
finished fastest at one worker. Its four-worker median was 10% slower
than the new single-worker result. Process timing varied between runs,
so the smaller differences between job counts warrant repeated trials.

The second command relinks the same stage objects with a Linux
`--wrap=cinch_par_map_array` timer. It compares the probe's output with
the original compiler's and checks both for leaks. It measures the first
participant's outermost calls, including work on the initiating thread,
stolen work and joins. CPU time covers the process. The script subtracts
each sample's map interval before taking medians. Startup, teardown and
any other concurrency remain in the outside interval.

| Workers | Input | Map wall (ms) | Map CPU (ms) | Outside wall (ms) | Outside CPU (ms) |
| ---: | --- | ---: | ---: | ---: | ---: |
| 2 | Exports | 47.68 | 82.19 | 307.98 | 307.46 |
| 4 | Exports | 33.02 | 96.63 | 288.68 | 295.78 |
| 2 | Typed chain | 632.23 | 1,239.33 | 741.26 | 744.23 |
| 4 | Typed chain | 412.88 | 1,597.20 | 765.53 | 766.54 |

The four-worker typed case averaged about 3.87 busy CPUs inside these
calls and one outside. Increasing the worker count from two to four
also increased CPU cost within the calls by 29%. CPU samples in the
parallel checker repeatedly reached `core-source-proof-status` from
`core-definition-typed-contracts-closed`. Investigate repeated walks of
the same source dependencies before increasing the worker count.
Single-worker compilation bypasses some maps entirely, so its intervals
do not represent the same phase split.

### Constructor reuse checks

The expanded test run exposed two older reference counting problems.

* A `; cinch.ctor` comment separated the last constructor store from a
  drop. Treating the comment as a pure line lets the optimizer cancel a
  retain and a drop across it. In `share-three-ways`, a batch of three
  retains and a drop became a batch of two retains. Comparing the same
  461 module IR files produced by the previous compiler and its first
  self-rebuild, 353 differed. There were 3,618 fewer calls to
  `cinch.typed.rc.dup*` and 2,149 fewer calls to `cinch.typed.rc.drop*`.
  These counts are static call sites. Batching can reduce the number of
  calls without removing the equivalent number of increments.
* The Rust seed compiled a constant `Leaf 20` to an immortal read-only
  block and passed it through several functions to an unchecked update.
  The original executable faulted on the store. The seed records which
  releases can skip the uniqueness check without retaining the origin
  of every allocation. When that table is nonempty, direct non-nullary
  constructors now retain writable storage. This conservative choice
  can cost allocations elsewhere in a seed program. Explicit static
  tables and their nested literals still use constant storage. The new
  constant-return and shared-return tests both exit 42 and the seed's
  static table IR test passes.
* The affine ticket fixture now declares that `redeem` consumes its
  argument. The borrow test stops its signed countdown at zero or
  below so the termination checker can verify it. Both failures also
  occurred with the original Stage 3 compiler.

### Verification

The N-1 self-hosted rebuild took one extra convergence pass after the
generated reference counting instructions changed. The final Stage 2
and Stage 3 executables matched byte for byte. Layout, smoke, interface
and changed-source checks passed. The full Stage 3 build recompiled
461 modules and 358 native objects. Its 1,143 CPU seconds and 2.43 GiB
peak RSS exceeded the stored thresholds. The convergence pass reused
461 modules and peaked at 2.52 GiB. The changed-source check peaked at
2.87 GiB. This Linux build ran with four jobs without PGO alongside
Rust tests. Its wall time is unsuitable for a speed comparison.

All 856 Rust library tests passed. The final Stage 3 passed all 47 tests
in `stage4_soa`, `type_multiplicities`, `structural_dependencies`,
`perceus_reuse_elision`, `borrow_inference` and `perceus_coalesce_moves`.
For each of the six export and typed inputs above, one and four workers
both produced the original IR with zero leaks.

## Ruling out inherited proof holes

A CPU profile led from `core-definition-typed-contracts-closed` to
`core-source-proof-status`. The latter walks transitive dependencies,
including erased witnesses. Repeating that search for every root of a
chain revisits the same prefixes. Only `Some True` changes the contract
checker selected here. `None` and `Some False` both require strict checking.

`TotalCoreSources` now records whether any indexed definition might
contain a proof `todo`. Compute the bit during indexing and extension,
and preserve a positive result across duplicates and replacements.
This adds a local inspection when a definition enters the index. It can
leave a false positive after replacement, which costs a search. The
root itself still needs inspection because it can be outside the index.
An empty index bit skips only the search for inherited assumptions.
The strict checker, structural authorization and proof audits still run
where required. The bit carries no authority and stays out of packages.

### Proof checks and timing

The N-1 rebuild of `c4b63dde1` from `93cb6214b` passed layout, smokes,
interface and changed-source checks and produced byte-identical Stage 2
and Stage 3 executables. Stage 3 rebuilt 461 modules and reused 474
objects. Peak RSS was 2.40 GiB and aggregate CPU was 852 seconds. Both
exceeded the stored limits. The changed-source probe peaked at 2.85 GiB.
The build used four jobs on Linux without PGO and overlapped other tests.

The new forwarding regression passed on both the seed and Stage 3. It
counts the original obligation once even when two more lemmas forward
it. The seed also lists the forwarding lemmas. A separate invalid use
of the assumed lemma in a refinement constructor was refused by both
Stage 3 revisions.

The six Stage 3 proof suites passed 20 of 26 tests. All 12 erased-term
cases, structural dependencies and the proof-term scope test passed.
The remaining failures also occurred before the change.

* Three `gradual_todo` tests failed on a refinement witness, resolution
  of `Proof`, and the position of the JPL profile annotation. Both
  compilers gave the same diagnostics.
* `bootstrap_source_proofs` rejected a returned byte-comparison proof.
  The other test's driver could not resolve `elaboration-core`. Compiling
  that entry directly against the same interface layers with both
  executables reproduced the missing name.
* The `bootstrap_proof_arrows` executable exited 13 for an empty nonce.
  Rebuilding the fixture with the old compiler and the compiler sources
  from `93cb6214b` also produced exit 13.

Using the two IR benchmark commands above, the typed chain's median
fell from 1,763 to 839 ms at one worker and from 1,250 to 833 ms at
four. Allocations dropped from 33,916,069 to 13,009,203 blocks and
from 1.428 GB to 0.761 GB at one worker. The output was byte-identical
and the leak checks passed. The wide export control was noisy. Its
one-worker median increased from 401 to 449 ms and its four-worker
median fell from 587 to 396 ms. The reduction in allocated blocks for
exports was only 1.1%.

The typed chain now spent 19 ms inside three outer maps and 807 ms
outside at four workers in a separate five-sample run. Outside the
maps it consumed 813 ms of CPU. The avoided walks had been running in
parallel. Although both configurations are faster, the four-worker
speedup over one worker fell from 1.41× to 1.01×. A chain also puts
one body in each successive dependency wave and one new worker in
each successive code generation frontier.

## Indexing function hints and building ANF child ranges

### Parser history

A large block of functions with `#[inline(never)]` repeatedly reached
`prior-function-hint-matches` in CPU samples. Every attribute used to
search the full reversed list of preceding declarations. For N functions
with one hint and distinct names, the work grew quadratically.

The parser now maintains a per-block map from owner to earlier hints.
Only the entries for that owner need family classification. Hints from
the same stack still check against one another before the stack enters
the index. Inserting the actual declarations also covers hints synthesized
by the parser, including those for query, hotpatch and static declarations.
The reversed declaration list still determines order and recovery.
Blocks with no hints pay for the history wrapper. A block that repeats
the same name many times can still require long searches within that name.

### ANF variable-length children

The slow path of `cinch_slots_ensure_unique` was copying the live prefix
of a growing array. Stack samples at the call associated most elements
in the independent-call workload with the fold over `arraylist-push`.
Dropping the registration table's second reference did not change the
counts. Replacing the fold with a recursive push through `ExtraPool`
actually increased the count from 24 to 33 million elements. Neither
experiment was retained.

During lowering, `AnfBuilder` now appends child IDs, binders and parameter
triples to a consuming `ColBuilder U64 U64`. Lengths before and after the
append give the range without counting the input list separately. No
client reads these words until the slab is complete. At publication a
single tabulation copies the live prefix to the existing persistent
`ExtraPool`. This still costs one linear copy, temporarily holds both
buffers and leaves the shared representation and its update rules intact.

The Linux `--map-times` probe also counts backing store replacements in
the separate allocation run. `slot_elements` sums live elements whenever
the runtime returns a different backing pointer. It includes capacity
growth and counts moves as well as copies. It excludes same-buffer
moves and direct writes. Allocation bytes below include the entire
compiler process, in decimal MB. A one-worker comparison using identical
stage objects except for `cinch/anf/lower` gave these results.

| 640 items | Elements before | Elements after | MB before | MB after |
| --- | ---: | ---: | ---: | ---: |
| Exports | 4,342,537 | 1,268,297 | 391.8 | 234.1 |
| Typed chain | 13,178,182 | 3,345,866 | 761.5 | 446.2 |
| Independent typed calls | 24,003,672 | 3,551,697 | 902.2 | 482.0 |

The three pairs produced identical IR and reported zero leaks. Separate
stack traces still showed copies in binding registration, symbol interning
and ownership analysis. The check for persistent snapshots remains
necessary in those paths.

### Verification

The parser and ANF changes each reached an N-1 fixed point. Each pair
of Stage 2 and Stage 3 executables matched byte for byte. Compiler layout,
smokes, the interface self-check and changed-source probes passed.
The final Stage 3 build recompiled 462 modules and reused 475 native
objects. At 922 CPU seconds and 2.42 GiB peak RSS it still exceeded
the stored thresholds. The changed-source probe peaked at 2.86 GiB.
These four-job Linux builds used no PGO. They overlapped other tests
and are unsuitable for comparing wall times.

All 28 Stage 3 cases in `bootstrap_parse`, `stage4_soa`, `unroll_hint`,
`perceus_reuse_elision` and `perceus_coalesce_moves` passed. The ANF
growth test exercises nested eight-argument calls, a tuple and case
binders. Both the seed and Stage 3 returned 42 with no leaks.

The additional `attributes` tests matching `hint` passed two of five on
both the original and the new compiler. The new cross-declaration test
passed on both and on the seed. Two older tests use unsupported
clause-level `#[likely]` or `#[weight]` syntax. The third failed to find
the LLVM definition for `Main.a`.

A separate differential run used 203 files from the corpus as standalone
inputs without loading base interfaces. It excluded templates and files
importing compiler modules. Exit statuses, diagnostics and emitted bytes
from the original compiler at one worker matched the new Stage 2 at one
and four workers. Only 27 produced IR. This checks equivalence on those
inputs, including refusals. It does not establish that all 203 programs
passed their intended tests.

### Measuring independent calls

The typed chain exposes one callee at a time. The new `fanout` case
makes every typed function directly reachable from a balanced sum in
`main`. It checks that each distinct noinline body survived in the IR.
This exposes work to both parallel inference and parallel emission.
The root itself is larger, so the two workloads differ in total work.

```sh
for workload in ir fanout
do
  python3 tooling/bench_compiler_scaling.py "$before" "$proof" "$c" \
    --case "$workload" --types 640 --widths 640 --workers 1 2 4 --samples 7
  python3 tooling/bench_compiler_scaling.py "$c" --case "$workload" \
    --types 640 --widths 640 --workers 1 2 4 --samples 5 --map-times
done
```

Here `before` is the compiler from `93cb6214b`, `proof` includes the
source index bit and `c` includes both the parser and ANF changes.
Times are process wall medians in milliseconds, including startup and IR
output and excluding Clang and linking. On a four-CPU Linux quota all
nine configurations per workload produced identical IR with zero leaks.

| 640 items and compiler | 1 worker | 2 workers | 4 workers | 1→4 speedup |
| --- | ---: | ---: | ---: | ---: |
| Exports before | 406.26 | 358.56 | 366.24 | 1.11× |
| Exports with proof change | 418.84 | 398.21 | 362.71 | 1.15× |
| Exports final | 361.28 | 385.44 | 362.06 | 1.00× |
| Typed chain before | 1,764.84 | 1,538.59 | 1,223.97 | 1.44× |
| Typed chain with proof change | 841.77 | 808.50 | 838.49 | 1.00× |
| Typed chain final | 780.83 | 771.95 | 808.06 | 0.97× |
| Independent calls before | 879.03 | 929.31 | 932.95 | 0.94× |
| Independent calls with proof change | 847.59 | 903.98 | 950.24 | 0.89× |
| Independent calls final | 738.66 | 799.67 | 812.01 | 0.91× |

The typed chain improved by 56% on one worker and 34% on four.
Independent calls improved by 16% and 13%, respectively. Four workers
still took 10% longer than one for independent calls. On exports the
two-worker median rose 7% and the four-worker improvement was small
relative to the variation between runs.

The instrumented four-worker runs help explain the limit. The typed
chain spent 20 ms inside outer maps and 713 ms outside them. Independent
calls reached five maps, including body inference and IR emission. The
five maps used 138 ms of CPU over 56 ms of wall time. Outside those maps
the process used 759 ms of CPU over 741 ms of wall time. Even eliminating
the measured map intervals entirely would save only about 7% on this
workload if the other work stayed fixed. Time outside the maps includes
other forms of concurrency. The CPU measurements indicate that this
part of the run mostly used one core.

### Isolated parser timing

The parser probes used the same pinned runtime. The earlier probe came
from the proof-only build, the later one from the final Stage 3. Each
alternating pair read the same bytes and produced matching module names,
order and source coordinates. Times are medians inside `parse-program`,
excluding process startup and tree release.

| Single module, 1 worker | Before (ms) | After (ms) | Faster pairs |
| --- | ---: | ---: | ---: |
| 640 exports | 16.0 | 13.9 | 8/9 |
| 640 typed functions without hints | 26.6 | 20.9 | 7/9 |
| 320 typed functions with hints | 35.0 | 15.2 | 9/9 |
| 640 typed functions with hints | 119.7 | 32.2 | 9/9 |
| 1,280 typed functions with hints | 396.2 | 76.7 | 9/9 |

The typed inputs use `backend_module` from the IR driver, stripping
the inline attribute lines for the control. Quadrupling the size with
hints took 11.3× as long before and 5.0× after the change.

| Bundle | 1 worker (ms) | 2 workers (ms) | 4 workers (ms) | Faster pairs at 4 |
| --- | ---: | ---: | ---: | ---: |
| 128 modules × 120 definitions | 226 → 262 | 147 → 149 | 120 → 143 | 3/5 |
| Compiler and generated host | 4,879 → 4,414 | 2,622 → 2,602 | 1,778 → 1,985 | 2/5 |

The compiler bundle contained 463 modules and 16,449,678 bytes. Its
one-worker parse improved in all five pairs, but its four-worker median
regressed 12%. The ranges at four workers overlapped substantially
(1.57–2.68 s before and 1.40–2.40 s after). The new parser achieved
2.22× speedup at four workers. Including startup and release, the
parser process achieved 1.85×. The smaller balanced input also showed
a regression at one worker in four of five pairs. These tests establish
a gain on long blocks with hints and leave the general parallel result
uncertain.

### Runtime sensitivity

The pinned Stage 3 checker slowed down markedly with more than one
worker. Five samples of the `facts` case with 96 definitions gave median
check times of 223, 667 and 645 ms at one, two and four workers.

To isolate the runtime, relink the final Stage 3 objects in manifest
order with the same base object. Using the pinned archive reproduced
the bootstrap binary byte for byte. The other link used the release
archive from `seed/runtime`. The two executables used the same
`base.cpk`. The bootstrap pin remains unchanged.

```sh
node tooling/bench_compiler_checking.mjs --stage "$checkout_stage" \
  --baseline "$pinned_stage/cinch" --case facts --count 96 \
  --workers 1,2,4 --samples 7
```

This comparison uses `CINCH_THREADS` and `--time-check-types` with
default compiler tuning. The seven alternating pairs per worker count
gave the following medians.

| Workers | Pinned check (ms) | Checkout check (ms) | Faster checks | Pinned wall (ms) | Checkout wall (ms) |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 229 | 224 | 3/7 | 567 | 589 |
| 2 | 757 | 232 | 7/7 | 1,125 | 569 |
| 4 | 768 | 189 | 7/7 | 1,128 | 520 |

Replacing the runtime cut four-worker check time by 75%. This measures
all runtime differences together. The checkout runtime itself achieved
only 1.19× speedup from one to four workers in checking and 1.13× for
the process. Package decoding alone still took 242 ms at four workers.

For a second comparison, link two probes with
`tooling/bench_compiler_parsing.py --map-times`, saving the pinned
probe with `--save-probe` and passing it to `--baseline` on the run with
`--runtime-archive seed/runtime/target/release/libcinchruntime.a`.
Both used the same compiler sources, parser and base. Each cell gives
the median parse time in milliseconds over five alternating pairs.

| Input and runtime | 1 worker | 2 workers | 4 workers | 1→4 speedup |
| --- | ---: | ---: | ---: | ---: |
| 128 modules, pinned | 232 | 187 | 124 | 1.87× |
| 128 modules, checkout | 230 | 184 | 110 | 2.09× |
| Compiler bundle, pinned | 4,751 | 3,076 | 1,976 | 2.40× |
| Compiler bundle, checkout | 4,757 | 2,787 | 1,600 | 2.97× |

The checkout runtime won all five four-worker pairs on the compiler
bundle and four of five on the smaller input. On the compiler bundle
it won only two of five at both one and two workers. The four-worker
map interval fell from 1,841 to 1,471 ms. The latter run still took
69 ms before the map, 59 ms after and 263 ms releasing the parsed
program. Including startup and teardown, process wall time with the
checkout runtime fell from 5,046 to 1,922 ms (2.63×). The VM reports
five logical CPUs across three L2 caches and a four-CPU quota. These
ratios describe worker counts on this machine. Measuring physical
core efficiency would require controlled placement on dedicated cores.

For the 640 independent calls, seven alternating samples through IR
emission gave 883, 855 and 929 ms on the pin versus 884, 842 and 924
ms with the checkout runtime. Outputs matched and leak checks passed.
The small differences here do not establish an improvement. The
four-worker result was still slower than one worker with either runtime.

A separate scratch build sampled instruction pointers outside the five
outer maps using `ITIMER_PROF` and the Linux map wrapper. Ten four-worker
compilations of the same input produced identical IR. Among 1,963 samples,
26% landed in reference counting, including 12% in `release_graph`.
String equality and list searches also stood out. One identifiable
predicate was `mutation-selector-symbol`. The resolver scans every
declaration for each exported binding, then scans the declarations again
for opaque constructors. Most modules contain neither. This suggests
indexing the two kinds of hidden symbol once per module. Instruction
pointers alone cannot attribute the generic list and string operations
to a specific caller.

## Indexing hidden symbols in the resolver

The resolver now walks the renamed declarations once to collect the
definition-site symbols for opaque constructors and mutation helpers.
An empty index returns the original export surface unchanged. Otherwise
a single stable filter checks the target symbol of each binding. Testing
the visible name instead would let an alias escape or hide a same-named
binding from another module. Only string-valued helper fields in
`#mutation-targets` metadata contribute to the index.

This removes two full declaration scans per exported binding in the
common case with no hidden symbols. Excluding the cost of hashing and
equality, expected work is linear in the declarations, hidden symbols
and bindings. The table occupies space proportional to the number of
distinct hidden symbols and is local to the module.

A temporary link replacing only the resolver scope object in the
previous Stage 3 reduced allocation on 640 independent typed calls from
14,042,351 to 7,472,102 blocks at one worker. Bytes fell from 482.0 to
376.7 MB. Five alternating samples gave wall medians of 942 → 649 ms
at one worker and 1,120 → 697 ms at four. Both executables produced the
same IR at both worker counts with clean leak checks.

### Checking export visibility

The new `bootstrap_resolve` case passed on the seed and Stage 3. It
uses a module with two opaque constructors. Importing the public factory under an alias returns 42.
Importing the second constructor under an alias must give a diagnostic
naming that constructor. A separate local fixture linked against the
Stage 2 compiler modules checked repeated aliases, unrelated symbols,
multiple opaque types, mutation helpers, malformed metadata and the
relative order of surviving bindings. It exited zero without leaks.

A nine-case differential run combined implicit exports, explicit exports
and an explicit constructor export with factory use, direct construction
and aliased construction. The old compiler at one worker and the new
Stage 2 at one and four workers agreed on the three successes and six
refusals. Another run expanded the earlier standalone comparison to 262
inputs, including 30 that produced IR. Exit statuses, diagnostics and
emitted bytes still matched `93cb6214b`.

A separate ten-run sample of code outside the maps with the new Stage 2
found 31% of 1,831 instruction pointers in reference counting, including
17% in `release_graph`. These are shares of the remaining work. An
increase in share alone does not establish an increase in absolute cost.

The N-1 rebuild from the previous Stage 3 compiled 462 Stage 3 modules
and reused 475 native objects. Layout, smoke, interface and changed-source
checks passed. The two compiler executables matched byte for byte.
Stage 3 still exceeded the stored CPU and memory thresholds at 1,106
CPU seconds and 2.39 GiB peak RSS. The changed-source probe peaked at
2.86 GiB. Other tests overlapped this four-job Linux build without PGO.

### Scaling through IR emission

The following runs used the pinned provider. They compare `93cb6214b`,
`65820dba8` and the rebuilt resolver in that order. The earlier commands
were repeated with five samples and `--workers 1 4`. Compare columns
within this run since timings varied significantly between runs.

| 640 items | Workers | Original (ms) | Before resolver (ms) | Final (ms) | Final 1→4 speedup |
| --- | ---: | ---: | ---: | ---: | ---: |
| Exports | 1 | 363.20 | 378.03 | 296.38 | |
| Exports | 4 | 368.59 | 344.31 | 262.02 | 1.13× |
| Typed chain | 1 | 1,619.99 | 728.18 | 456.42 | |
| Typed chain | 4 | 1,107.65 | 715.07 | 468.68 | 0.97× |
| Independent calls | 1 | 947.75 | 1,461.76 | 537.62 | |
| Independent calls | 4 | 1,016.57 | 839.97 | 594.40 | 0.90× |

Every configuration passed the leak and IR equivalence checks. The
one-worker median for independent calls before the resolver change is
unusually high compared with both earlier measurements. Results with
the instrumented executable also varied, giving 815 and 552 ms at one
and four workers. The evidence for reduced allocation is more stable.
The final compiler allocated 341 MB for the typed chain at one worker
versus 1,428 MB originally, and 377 MB versus 906 MB for independent calls.

The instrumented four-worker independent case spent 47 ms in five maps
and 506 ms outside them. The work outside consumed 519 ms of CPU.
Widening parallel coverage and eliminating more serial work still
matter much more on this input than faster stealing between maps.

## Shortening serial layout and Core checks

The independent-call workload gives each function a distinct nominal
input and keeps it reachable through a balanced sum. Before these changes
one worker repeatedly walked the declarations for each function, even
though no source record qualified for automatic unpacking.

* Inference already puts runtime data in a name-to-slot map and an array.
  Keep a lookup into the completed array through automatic layout
  selection. The last registered slot has the same precedence as the
  first matching entry in the reversed list. This includes replacements
  made during interface completion. Explicit layout validation still
  uses the ordered rows.
* Index labels of monomorphic source records once. A right fold keeps
  the first applicable declaration. When the index is empty, skip the
  automatic pass including its local-name and export scans. Explicit and
  imported requests still run first.
* Core used to look up the constructor in a pattern such as
  `Tag x -> x + 1` before discovering that addition cannot be a field
  projection. Reject computed results by following the single-arm case
  spine to its leaf. For total bodies, screen the signature first. Every
  successful path retains the closure, result-type and full semantic
  checks. True projections can still require declaration scans.

The Linux trace wrapped calls to `cinch/core/syntax.core-data-name.lent`
at link time on a one-worker stage and checked its IR against the
unmodified executable. The baseline trace covered multiple symbols.
The event buffer filled on the largest input, so that count is a lower
bound. These counts describe calls through the wrapped symbol, excluding
inlined work. They do not measure elapsed time.

| Independent calls | Before (`3f2ff790e`) | Layout (`85f095e36`) | With Core (`b5e122540`) |
| ---: | ---: | ---: | ---: |
| 320 | 259,360 | 53,920 | 2,560 |
| 640 | 1,030,720 | 210,240 | 5,120 |
| 1,280 | ≥4,100,480 | 830,080 | 10,240 |

At 640 calls, the first change removed 819,840 visits in automatic
layout selection and another 640 in automatic unpacking. The next
change avoided 205,120 visits during projection lookup. This is linear
growth in one operation on this workload. Other passes and other shapes
of input have different costs.

### Reproducing the measurements

On Linux, point `old` at a saved copy of the previous Stage 3 executable
with its adjacent `base.cpk`. Use the same library provider for both.

```sh
new=build/bootstrap/stage3/cinch
bench=tooling/bench_compiler_scaling.py
python3 "$bench" "$old" "$new" --case fanout --types 640 --workers 1 2 4 --samples 5
python3 "$bench" "$old" "$new" --case ir --types 640 --widths 640 --workers 1 4 --samples 5
python3 "$bench" "$old" "$new" --case layout --types 160 --workers 1 --samples 5
python3 "$bench" "$new" --case fanout --types 640 --workers 1 2 4 --samples 5 --map-timeline
```

The optional timeline uses `objcopy` to tag references to the runtime map
entry in temporary copies of the calling shards. Each outer call on the
initiating thread reports its module, duration, and the preceding gap.
Nested work stays inside its parent interval. A separate final gap ends
at the probe destructor. This omits some process startup and shutdown
and includes the cost of logging the previous interval. Gap time can
include other kinds of parallel work. The probe only combines intervals
across samples that visited modules in the same order. Repeated visits
have separate rows. Medians need not sum to the median total.

### How much work became cheaper

The table shows wall medians in milliseconds over five alternating
samples through IR emission on Linux with a four-CPU quota. Both
compilers used the pinned provider. All benchmark runs checked for
leaks and compared output in separate allocation runs.

| Input | Workers | Before (ms) | After (ms) | Blocks before | Blocks after |
| --- | ---: | ---: | ---: | ---: | ---: |
| 320 independent calls | 1 | 250 | 349 | 3,179,449 | 2,704,860 |
| 640 independent calls | 1 | 609 | 564 | 7,472,102 | 5,703,753 |
| 640 independent calls | 2 | 803 | 697 | 7,480,365 | 5,712,016 |
| 640 independent calls | 4 | 685 | 691 | 7,480,377 | 5,712,028 |
| 1,280 independent calls | 1 | 1,574 | 1,222 | 19,225,166 | 12,411,697 |
| 640 typed chain | 1 | 473 | 384 | 6,461,469 | 4,705,219 |
| 640 typed chain | 4 | 505 | 389 | 6,465,898 | 4,709,648 |
| 640 exports | 1 | 285 | 282 | 4,776,399 | 4,775,762 |
| 640 exports | 4 | 262 | 263 | 4,780,114 | 4,779,477 |
| 160 uniform records | 1 | 170 | 191 | 2,151,195 | 2,126,619 |
| 160 by-value records | 1 | 136 | 136 | 2,003,773 | 2,005,277 |

The 1,280-call run allocated 1,031 MB after the change versus 1,144 MB
before. A 35% reduction in allocation count saved 10% of allocated
bytes. For by-value records the label index added about 73 KB.

Timings varied enough to warrant a second run with nine samples. The
320-call single-worker slowdown did not repeat (254 to 237 ms). At
four workers the same case took 242 and 226 ms respectively. For 640
independent calls the one-worker median went from 641 to 537 ms and
the four-worker median from 779 to 613 ms. That gives the final compiler
a 1→4 speedup of 0.88×. Both runs show a single-worker improvement on
640 calls. Neither establishes effective scaling.

In the nine-sample layout repeat, the medians for 0, 1, 80 and 160
by-value records went from 198, 197, 187 and 158 ms to 193, 216, 179
and 167 ms respectively. Record-heavy results are mixed, including a
10% slowdown with one by-value record.

### What runs between parallel phases

For 640 independent calls the final instrumented compiler took 470,
505 and 501 ms at one, two and four workers. With four workers, five
outer calls occupied 49 ms of wall time and consumed 118 ms of CPU.
Outside them the process took 453 ms of wall time and 466 ms of CPU.
The table reports medians of five samples at four workers.

| Outer call | Preceding gap (ms) | Map wall (ms) | Map CPU (ms) |
| --- | ---: | ---: | ---: |
| Body inference | 151.1 | 8.4 | 18.0 |
| Core checks | 116.7 | 17.2 | 49.3 |
| Partial evaluation, first visit | 29.6 | 5.2 | 7.4 |
| Partial evaluation, second visit | 5.3 | 4.8 | 6.3 |
| Runtime IR emission | 114.5 | 11.1 | 32.5 |
| End | 11.0 | | |

In this run removing all five maps' elapsed time would leave about
453 ms, barely below the 470 ms one-worker total. The largest remaining
opportunities lie before body inference, between body inference and
Core checks, and before runtime IR emission. The first gap includes
source preparation and resolution. A gap does not attribute all of
that time to the following module.

### Verification and rejected experiments

* Two N-1 rebuilds separated the layout and Core changes. The first
  used Stage 3 from `3f2ff790e` and the second used the output of the
  first. In each rebuild the Stage 2 and Stage 3 binaries matched byte
  for byte. Layout, smoke, interface and changed-source checks passed.
  The final four-job build without PGO compiled 462 Stage 3 modules
  and reused 475 objects. Stage 3 exceeded the stored CPU and memory
  thresholds with 1,052 CPU seconds and 2.39 GiB peak RSS. The
  changed-source check reached 2.84 GiB. Other checks overlapped
  these builds.
* With the previous compiler at one worker as the reference, we compared
  the final compiler at one and four workers. Across 702 standalone
  inputs, all exit codes, diagnostics and generated bytes matched for
  both IR and packed interface emission. Of these, 67 emitted IR and
  110 emitted an interface. The rest were diagnostic comparisons.
  Repeating IR comparison on a selection of 64 inputs with the base
  interfaces also matched, including a nested field projection paired
  with a computed result. Thirteen of these produced IR.
* All three filtered seed attribute tests and the focused corpus test
  passed. The new mixed-layout fixture ran under Stage 3. The first
  Stage 3 rebuild passed both positive unpack tests and both
  `niche_multi_check_specialize` tests. The negative attribute test
  `unpack_rejects_sum_and_recursive_layouts` failed because the resolver
  rejects `open data` before unpack checking. Running all three negative
  inputs directly with `--check-types` and the base interfaces produced
  the same refusals and diagnostics on the original and both rebuilds.
  This mismatch with the seed remains. On the final Stage 3, the mixed
  record case, both niche specialization tests, automatic niche and
  the tier 4 CSR and automatic unpack allocation test all passed.
* All 18 Python parsing and scaling benchmark tests passed. A separate
  native probe with two recursively nested calls registered two outer
  events in each probe mode.
* A scratch variant distributed frame-safety checks over another
  `parMap`. The four-worker median on 640 independent calls went from
  543 to 614 ms in the instrumented five-sample run. Uninstrumented
  repeats were inconsistent. Filtering candidates before distributing
  the work still went from 482 to 616 ms in a seven-sample instrumented
  run. These experiments used an earlier layout prototype. Neither
  variant was retained.

## Profiling work between parallel calls

The map timeline on `f7bdeda17` showed long intervals before body
inference and before the parallel Core checks. To find the callers we
used [the CPU profile importer](compiler-profiling.md) and Cinch's
differential flamegraphs. The input was the fanout benchmark with 1,280
reachable functions and four workers. Both scratch executables used
the same provider and runtime. We recompiled the module IR at O2 with
frame pointers and internal symbols, replacing only the five changed
compiler units for the second build. The emitted IR matched the original.

In the scratch link, the timeline wrapper stopped gperftools at the
start of each outer map and restarted it in a new file on return.
The first recording began at startup. We combined eight compiles per
build at a requested 1,000 Hz. These are sample counts, with timers
limited by the host. The interval boundaries include other compiler
work, and the profiles exclude time inside the maps.

| Interval | Original samples | Updated samples | Selected stacks |
| --- | ---: | ---: | --- |
| Startup to body inference | 1,046 | 512 | 323 in `data-group-members`, 76 in `binding-table-push`, 45 in `unknown-type-names` |
| After inference to Core checks | 909 | 235 | 249 in `all-ctors-exported`, 138 in `auto-niche-candidates`, 115 in `try-auto-unbox-rank-n` |
| After the second specialization map to runtime IR emission | 763 | 800 | 326 updated samples include `lower-core-defs-to-anf` |

The first two rows assign each original sample to the innermost resolved
`cinch/` frame, including time in runtime and library callees. The last
row counts the entire lowering subtree. We saw no improvement there.

* Data registration now computes strongly connected components once
  with the existing graph traversal. Only nontrivial components need
  membership entries. The final occurrence of a repeated name sets its
  position and each lookup puts its owner last. Registration and body
  checking share this graph.
* The proof precheck looks up module types by name while keeping each
  declaration's parameters local. Layout decisions use a single export
  index and check arity before testing constructor visibility.
* Extending the body environment now builds one array of sealed bindings
  and appends it once. Skipped markers consume no slot and the most
  recent named binding still wins. Changing the pattern match alone
  left a reference to the old array live across every push.

### Remaining array traffic

We attributed backing store replacements by recording a stack whenever
`cinch_slots_ensure_unique` returned a new pointer. Each row counts live
elements in those calls, including both moves and copies. The totals
match the regular map probe. The builds emitted identical IR with one
worker.

| Caller | 640 before | 640 after | 1,280 before | 1,280 after |
| --- | ---: | ---: | ---: | ---: |
| Binding table push | 1,648,656 | 823,686 | 6,574,096 | 3,285,766 |
| Symbol interning | 855,735 | 855,735 | 3,349,815 | 3,349,815 |
| All callers | 3,551,697 | 2,726,727 | 14,104,973 | 10,816,643 |

The remaining binding pushes happen during incremental registration,
where lookup sees the preceding declarations. The code still uses
persistent snapshots. A separate scratch change returned the IDs
directly from interning to avoid repeated lookups. It saved 17,918
allocation blocks on the 640 case but left all 2,726,727 elements in
the count. These measurements exclude that experiment.

### Elapsed time and scaling

We compared the uninstrumented executables with the same provider on
a Linux host limited to four CPUs. The commands in
[Reproducing the measurements](#reproducing-the-measurements) use the
same workloads. We took seven samples per configuration for 640
independent calls and five for 1,280, the typed chain and wide exports.
Wall times are medians in milliseconds. Each comparison also checked
for leaks and identical IR in separate instrumented runs.

| Input | Old 1 | New 1 | Old 4 | New 4 | New 1 to 4 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 640 independent calls | 511 | 412 | 654 | 451 | 0.91× |
| 1,280 independent calls | 1,119 | 908 | 1,318 | 855 | 1.06× |
| 640 typed chain | 392 | 314 | 421 | 309 | 1.02× |
| 640 wide exports | 364 | 300 | 276 | 299 | 1.00× |

Two workers on 640 independent calls went from 512 to 506 ms.
On 1,280 calls the one-worker allocation count went from 12.41 to
10.79 million blocks and allocated bytes from 1,031 to 953 MB.

A separate five-sample `--map-timeline` run on 1,280 independent calls
with four workers measured 98 ms inside the five outer maps and 719 ms
outside. The two longest gaps were 223 ms before body inference and
258 ms before the runtime IR map. The outside intervals used 727 ms
of process CPU. The maps used 252 ms. Most elapsed time still goes
to work with little parallelism. Medians are taken independently.

The first wide-export comparison showed a four-worker slowdown. A
15-sample repeat on that input gave 268 to 271 ms at four workers,
with overlapping interquartile ranges of 255–285 and 262–307 ms.
The one-worker repeat went from 302 to 282 ms. The four-worker result
does not establish an improvement on wide exports.

On `tooling/bench_compiler_checking.mjs --case positivity --count 240`
the first five-sample medians for the check phase went from 115 to
124 ms with one worker and 129 to 119 ms with four. An eleven-sample
repeat gave 120 to 102 ms and 130 to 104 ms respectively. The
one-worker direction changed across runs. These are check-phase
times with the base library loaded, separate from the end-to-end IR
measurements above.

### Verification

* The four-job N-1 rebuild used the prior Stage 3 executable from
  `f7bdeda17` without PGO. Stages 2 and 3 matched byte for byte and
  passed their smoke tests. Stage 3 rebuilt 462 modules, reused 475
  native objects and exceeded the stored thresholds at 893 CPU seconds
  and 2.42 GiB peak RSS. The build overlapped other checks.
* Across 376 standalone inputs, the previous compiler with one worker
  and Stage 2 with one and four workers returned the same exit codes,
  diagnostics and bytes in both emission modes. Of those, 49 emitted
  IR and 77 emitted a packed interface. Most comparisons exercised
  diagnostics. Another 128 generated data graphs with reordered
  declarations, cycles and negative fields matched in IR mode, with
  38 successes and 90 refusals.
* The new interleaved recursion fixture places a one-way negative
  reference between two cycles. Merging their components would reject
  it. The focused seed corpus passed. The importer and the parsing and
  scaling benchmark harnesses passed all 21 Python tests.
* The interface self-check and changed-source probe passed. The latter
  peaked at 2.85 GiB RSS. The new fixture and all four other positive
  mutual-data tests passed on the seed and Stage 3. Stage 3 also passed
  automatic niche selection, the CSR and automatic unpack case, and
  both `niche_multi_check_specialize` tests.
* `mutual_data_rejections_remain` failed on both the seed and Stage 3.
  Its second case expects a positivity refusal for recursion through
  `List`. Both accept it. With the base interfaces loaded, we checked
  all four fixtures individually against `f7bdeda17` at one worker
  and the rebuilt compiler at one and four workers. All three runs
  accepted the second and refused the others with identical diagnostics.
  The fourth case reports positivity. Neither of the
  expected refinement diagnostics appeared. The assertions are unchanged.

## Avoiding repeated array copies before parallel emission

We traced the remaining array traffic on `a7b72eeb5` with the same
`cinch_slots_ensure_unique` probe. A one-worker compile of the fanout
input produced the following counts. Each count is a sum of live
elements when the backing store changed. It includes capacity growth
and copy-on-write. It excludes other allocations, including the linear
column builders themselves.

| Source of slot traffic | 640 before | 640 after | 1,280 before | 1,280 after |
| --- | ---: | ---: | ---: | ---: |
| Symbol interning including builtin seeds | 856,086 | 0 | 3,350,166 | 0 |
| Registration snapshots | 823,686 | 0 | 3,285,766 | 0 |
| Reverse caller index | 615,360 | 0 | 2,459,520 | 0 |
| Initial runtime carriers | 204,480 | 0 | 818,560 | 0 |
| Runtime demands | 204,480 | 0 | 818,560 | 0 |
| Ownership bitsets | 22,635 | 22,635 | 84,071 | 84,071 |
| Total | 2,726,727 | 22,635 | 10,816,643 | 84,071 |

* During ANF lowering, the symbol builder records names in reverse
  order, looks up IDs by name and appends flags to a linear column.
  It freezes once when publishing the slab. The lowering pass also
  keeps the symbol and type IDs returned by interning.
* For each callee, one packed word holds the latest caller and an
  optional link to the previous word. All references from a caller
  are visited together. This keeps the current caller at the head
  even if other callees intervene, so a duplicate takes one comparison.
  Scanning definitions backwards and prepending during lookup preserves
  the order seen by the ownership worklists.
* Registration needs only the latest sealed binding per name. The
  dense binding table is still available for body checking. Initial
  runtime carriers now populate a dense array in one operation.
* The demand queue pushes at the head. Serial emission takes the
  newest demand first. Parallel emission reverses each frontier once
  so workers receive demands in discovery order.

### CPU samples between parallel calls

We kept the earlier four-worker profile of `a7b72eeb5` and captured
eight new compiles of 1,280 independent calls with the same profiler
and map boundaries. All eight produced identical IR to the baseline.
The counts include nested callees. Rows within an interval can overlap.

| Interval or stack | Before | After |
| --- | ---: | ---: |
| Startup to body inference | 512 | 405 |
| Between body inference and Core checks | 235 | 247 |
| After the second specialization map to runtime IR emission | 800 | 393 |
| ↳ `lower-core-defs-to-anf` | 326 | 108 |
| ↳ `dispatch-demand-with-source` | 177 | 72 |
| ↳ `anf-compute-all-ownership` | 105 | 58 |

The largest reduction was in ANF lowering. A preliminary capture
before removing an exported type alias recorded 525 samples in the
last interval and 137 in lowering. The corresponding first interval
had 550 samples. Both captures overlapped other checks, so the first
interval gives no clear signal. We measured wall time separately.

### Scaling on a four-CPU quota

We repeated the [scaling commands](#reproducing-the-measurements)
with the uninstrumented Stage 3 executables from `a7b72eeb5` and
`6d831b431`. Wall times are medians in milliseconds, with seven
samples per configuration for 640 independent calls and five for
the other inputs. Each pair passed the separate output and leak checks.

| Input | Old 1 | New 1 | Old 4 | New 4 | New 1 to 4 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 640 independent calls | 466 | 423 | 430 | 414 | 1.02× |
| 1,280 independent calls | 965 | 801 | 1,048 | 813 | 0.99× |
| 640 typed chain | 305 | 308 | 321 | 257 | 1.20× |
| 640 wide exports | 338 | 309 | 304 | 278 | 1.11× |

With two workers the 640 independent calls took 486 ms before and
487 ms after. For 1,280 calls the one-worker allocation count fell
from 10,785,687 to 10,671,558 blocks. Allocated bytes fell from
953,295,161 to 687,526,477. Peak live bytes stayed near 18 million.

We repeated the 1,280-call comparison with the compiler arguments
reversed and nine samples per configuration. One worker improved
from 838 to 751 ms and four from 896 to 718 ms. Both comparisons
show lower elapsed time, with the new compiler achieving 0.99×
and 1.05× speedup from one to four workers.

The separate four-worker map timeline on the updated compiler
reported 609 ms outside outer maps (619 ms CPU) and 97 ms inside
them (248 ms CPU). The two longest gaps were 189 ms before body
inference and 205 ms before parallel runtime emission. Work outside
maps averaged about one CPU. Work inside the maps averaged 2.55.
The timing probe and the uninstrumented comparison are separate runs.

As a control, we ran four whole 640-function fanout compiles, each
with one worker, separate directories and distinct constants in
`f0`. We warmed each once, then ran six repetitions covering all
orders of the concurrency limits. Each output matched its reference
hash. Median elapsed time for all four jobs fell from 1,419 ms
sequentially to 823 ms with two concurrent processes and 498 ms
with four (2.85× throughput). This measures independent jobs. A
single compile still has long stretches where only one core is busy.
The largest remaining stacks in those gaps include parsing one
module, ANF lowering and emitting the initial demand before its
children can run in parallel.

### Verification

* The four-job N-1 bootstrap used the previous Stage 3 from
  `a7b72eeb5` without PGO. Stages 2 and 3 matched byte for byte,
  passed the smoke tests and passed the interface and changed-source
  checks. The first attempt exposed an unsupported exported alias.
  The final signatures use the existing map type directly.
* Stage 3 rebuilt 463 modules and reused 476 native objects. Bootstrap
  telemetry exceeded the stored limits for total CPU (1,027 seconds)
  and peak RSS (2.40 GiB). Stage 2 peaked at 2.40 GiB and the
  changed-source probe at 2.86 GiB. Profiling and output comparisons
  overlapped the rebuild. These timings do not isolate build cost.
* For 892 standalone inputs the previous Stage 3 at one worker and the
  rebuilt compiler at one and four workers agreed on exit status,
  diagnostics and bytes in both emission modes. Most cases tested
  diagnostics. There were 248 successful IR outputs and 278 successful
  interface outputs. Another 128 generated data graphs matched in IR
  mode, including 38 successes and 90 refusals.
* The same IR comparison covered 11 fanout sizes from 169 through 513
  functions, with two duplicate-name errors per size in separate runs.
  These exercise both sides of the 512-declaration registration cutoff.
* The focused seed column and caller tests passed with leak checking.
  The caller fixture moves the linear builder with explicit case arms.
  The seed failed a reference-count check with the original sequence
  of tuple let bindings. The self-hosted run accepted both forms.
  The seed code generator is unchanged.
* All 21 profiler importer and benchmark harness tests passed.
* All 20 tests passed on Stage 3 across `stage4_soa`,
  `perceus_coalesce_moves` and `perceus_reuse_elision`.

## Lexing and parsing one large layout module

The CPU profile for the 1,280-function fanout case put parsing in
the long interval before the body checker. The outer-call timeline
showed no parser map there. A file starting with `module Main` and
containing data types, inline hints and cases missed both existing
shortcuts. Splitting declarations after lexing left most of the cost
on one core. In a four-worker trial the parser took 79 ms against
80 ms on fanout and 71 ms against 63 ms on the typed chain. We
dropped that version.

### What can run independently

* Try a single named layout module of at least 64 KiB with members
  indented by spaces. The header has to fit on its own first line.
  Exclude imports, exports, masked source and common markers of
  syntax with state that might carry across a cut.
* Look for the next declaration at the body's original indentation.
  Give the preceding range the spaces up to that token so its EOF
  has the right byte offset. The next lexer starts at the beginning
  of that same line. Its first real token must have the expected
  column and offset. A candidate cut alone proves nothing.
* A single worker parses the body directly. With more workers,
  target two ranges per worker with a minimum target of 24 KiB.
  Schedule the ranges on the existing work-stealing pool with
  `parMap`. Each worker lexes and parses a range with the file's
  operator scope. It must consume the block through EOF, balance
  parentheses and return only supported declarations.
* Reassemble results in source order. Local parser history detects
  conflicting hints within one range. If a target appears more than
  once after the join, retry the whole file to distinguish duplicates
  from independent hint families. Every failed check delegates to
  the ordinary parser, which keeps charge of diagnostics.

### Measuring parallel calls

On Linux with `objcopy`, use the temporary relink to time the
outer calls on the initiating thread. It counts nested or stolen
work inside the enclosing interval. A gap can also contain work
that doesn't use any of the three primitives. CPU time is for the
whole process.

```sh
python3 tooling/bench_compiler_scaling.py build/bootstrap/stage3/cinch \
  --case fanout --types 1280 --workers 1 4 --samples 5 --parallel-timeline
```

The same probe helped rule out another change. Running frame
safety alongside reverse-index construction and initial borrow
analysis gave 50 ms CPU in 30 ms wall time inside `parBoth`.
The four-worker instrumented compile went from 879 to 937 ms.
The prototype gave mixed results on smaller cases and was dropped.

### Where the CPU samples went

We used the existing CPU importer and differential flamegraph viewer
on eight four-worker runs per build. The frame-pointer builds differed
only in `cinch/parse/plain`. Each produced the reference IR. The first
interval covers the entire time before the body checker, including
the parser workers. Later intervals start after the previous outer
map returns. Here each stack contributes once to every subsystem it
contains, so the counts overlap. These are sample counts, not times.

| Interval and subsystem | Base | Updated |
| --- | ---: | ---: |
| Before body inference, all stacks | 620 | 550 |
| Parsing | 230 | 111 |
| Name resolution | 134 | 153 |
| Declaration planning | 72 | 75 |
| Before runtime emission, all stacks | 523 | 593 |
| ANF | 229 | 260 |

The fraction of samples with parser frames fell from 37% to 20%.
Name resolution and ANF are both still prominent. Sampling overlapped
bootstrap work. Use the separate elapsed-time tests below to compare
speed, and use the profiles to locate work.

### Reproducing the workload

For parser comparisons save a probe with `--save-probe` on the
baseline checkout first. Both versions use the same generator as
the whole compiler harness.

```sh
PYTHONPATH=tooling python3 -c \
  'import bench_compiler_scaling as b; print(b.backend_module(1280, fanout=True), end="")' > /tmp/fanout.cinch
python3 tooling/bench_compiler_parsing.py --source /tmp/fanout.cinch \
  --workers 1 2 4 --samples 11 --phase-times --baseline /tmp/previous-probe
python3 tooling/bench_compiler_scaling.py /tmp/previous/cinch build/bootstrap/stage3/cinch \
  --case fanout --types 1280 --workers 1 4 --samples 7
```

### Results

Compare `e676e2384` with `5e05ab319` on Linux with a four-CPU
quota. Times are medians in milliseconds. Alternate executable
order and reverse worker order on successive parser trials. The
parser probe checks module names and spans. It times the parse
separately from process startup and tree reclamation. The first
four rows use 11 trials per configuration and the controls use five.

| Parser input | Base 1 | Base 4 | Updated 1 | Updated 2 | Updated 4 | Updated 1 to 4 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 640 independent functions | 39.26 | 42.39 | 24.47 | 20.02 | 10.94 | 2.24× |
| 1,280 independent functions | 75.23 | 72.67 | 50.53 | 32.28 | 21.65 | 2.33× |
| 2,560 independent functions | 160.28 | 156.30 | 102.01 | 85.61 | 54.43 | 1.87× |
| 1,280 functions in a chain | 60.25 | 72.47 | 37.93 | 27.11 | 21.39 | 1.77× |
| 12,000 functions without a module header | 194.19 | 86.58 | 201.80 | 109.05 | 79.42 | 2.54× |
| 464-module compiler bundle | 4,528.90 | 1,511.11 | 4,211.70 | 2,371.84 | 1,576.09 | 2.67× |

On the 1,280-function case the four-worker improvement against the
previous parser is 3.36×. Of that gain, a factor of 2.33 comes from
using four workers instead of one on the new parser. The middle half
of its four-worker times fell between 18.6 and 22.6 ms, compared with
70.7 to 77.7 ms on the previous parser. Tree teardown stayed small at
1.44 ms with four workers, up from 1.26 ms.

The leak-checked parser run for this input allocated 980,908 blocks
at one worker and 997,980 at four, down from about 1.50 million in
both configurations. With four workers, allocated bytes fell from
40.48 MB to 29.53 MB and peak live bytes from 11.27 MB to 6.61 MB.
Private worker inputs and the hint check still cost allocations.

Both controls had mixed timings. On the same 16.46 MB compiler
bundle, the updated four-worker median was 4.3% slower. The middle
half of those five samples spanned 1,342 to 1,625 ms against 1,481 to
1,847 ms before. The allocation counts matched exactly at each tested
worker count. The bundle already distributes source sections across
workers and bypasses the new path for individual files.

The whole compiler measures cold `--emit-ir-only` processes.
The independent cases use seven trials, the others five.
Timings exclude the additional allocation and leak checks.

| Whole compile | Base 1 | Base 4 | Updated 1 | Updated 4 |
| --- | ---: | ---: | ---: | ---: |
| 640 independent functions | 435.49 | 370.94 | 346.43 | 362.86 |
| 1,280 independent functions | 996.36 | 844.61 | 706.98 | 719.51 |
| 640 functions in a chain | 287.02 | 304.20 | 300.68 | 256.01 |
| 640 exports | 306.03 | 279.69 | 308.50 | 273.37 |

Because the whole-compile results varied, we repeated the
1,280-function case with both binaries on the same tmpfs, identical
base interfaces and affinity restricted to CPUs 0–3. The 13-trial
medians below show smaller changes. The middle half of the four-worker
times spanned 771–1,032 ms before and 723–986 ms after. The ranges
overlap substantially. Both experiments put the new four-worker
compile slightly behind its own one-worker result.

| Whole compile, repeated | 1 worker | 2 workers | 4 workers |
| --- | ---: | ---: | ---: |
| Base | 796.49 | 814.22 | 833.29 |
| Updated | 753.05 | 733.78 | 770.75 |

In the separate five-trial instrumented run, the four-worker
compiler now enters `cinch/parse/plain/parMap` before the body
checker. The new interval took 27.8 ms wall and 73.1 ms CPU. Across
six outer calls the median was 139 ms wall and 306 ms CPU. Outside
them it was 884 ms wall and 878 ms CPU. Individual medians need not
sum to the median total. This leaves long intervals averaging a
single core, including 132 ms before body inference and 219 ms before
parallel runtime emission.

### Verification

* The four-job N-1 bootstrap used the previous Stage 3 from
  `e676e2384` without PGO. Stages 2 and 3 passed the smoke tests
  and matched byte for byte. The emitted-interface and changed-source
  checks passed. Stage 3 rebuilt 463 modules and reused 476 native
  objects. The bootstrap exceeded its stored thresholds for Stage 3
  CPU (1,051 s) and memory (2.40 GiB for both stages and 2.86 GiB
  for the changed-source probe). Verification overlapped the
  rebuild. The elapsed-time measurements above ran separately.
* Compared 74 boundary inputs against the previous compiler at one
  worker. The new build matched at one, two and four workers in exit
  status, diagnostics, IR and interface bytes. There were 44 successes
  and 30 refusals in each mode. A prototype accepted conflicting hints
  across ranges. The repeated-target check restored the diagnostic.
* The same comparisons on 892 standalone inputs at one and four
  workers produced 248 successful IR outputs and 278 successful
  interfaces. The other cases exercised diagnostics.
* The seed needed a concrete `List U8` type for the marker check.
  Its focused parser test then passed. Stage 3 passed all three
  `bootstrap_parse` tests, including the new ordered layout and
  duplicate-hint cases with leak checks at one, two and four workers.
* All 24 profiler importer and benchmark tests passed. The native
  probe test checks the three return values and excludes nested maps
  when their enclosing fork is timed.

## Shortening serial work between parallel calls

The previous CPU capture put 153 of 550 samples before body inference
in name resolution. The interval before runtime emission included
260 ANF samples out of 593. The work below targets repeated index
construction, graph passes and the frame checks before ownership analysis.
All measurements use the 1,280-function fanout unless noted.

### Which work can we skip?

* The resolver now skips the declared and imported binding index when
  there are no implicit constructors to disambiguate. Its name index
  still gives the first binding precedence. Reference sets check
  membership before inserting so a repeated use of the same symbol
  avoids copying a path through the persistent map.
* Body scheduling checks duplicate identities first. If every local
  dependency points backward, each component consists of one body and
  the usual dependency-first traversal visits them in declaration
  order. The scheduler computes each body's level as it reads its
  dependencies and appends it to the corresponding wave. A runtime
  self-call leaves the level unchanged. Forward references and
  signature self-references go through the full component and
  diagnostic passes.
* The tail-call graph keeps isolated vertices in traversal order but
  omits empty adjacency lists. With no edges there are no cyclic
  groups to record. Otherwise the traversal retains the original
  component numbering.
* With multiple workers and at least 256 definitions, the compiler
  checks frame borrowing in batches of 48 via the work-stealing pool.
  Each batch builds a private writer from the shared program plan.
  The caller merges the unsafe names in definition order. Smaller
  inputs and single-worker runs use the original serial fold.

### Isolated measurements

Temporary entry and exit timers in the affected Stage 3 modules
recorded these median wall times in milliseconds. The first three
rows come from five trials of the resolver and scheduler changes.
The last two come from seven trials of tail grouping and frame checks.
The timers can nest. Each trial checked the emitted IR against the
previous single-worker compiler.

| Operation | Workers | Before | After |
| --- | ---: | ---: | ---: |
| Resolve context | 1 | 54.23 | 45.27 |
| Build reference index | 1 | 8.66 | 4.53 |
| Schedule body waves | 1 | 11.48 | 2.36 |
| Plan tail groups | 4 | 6.02 | 3.01 |
| Check frame safety | 4 | 19.53 | 12.10 |

A separate experiment split renaming into 256-declaration batches.
It added 10,353 allocations to the otherwise serial variant and
increased the four-worker median from 665 to 743 ms. Its effect
alongside parallel frame checks was small and inconsistent. Renaming
stays serial.

### What remains between parallel calls?

The CPU profiler sampled eight four-worker compiles. The probe stopped
sampling on entry to each outer parallel call and restarted on return.
Each run produced the same IR as the baseline. This capture overlapped
verification. Sample counts describe the work inside each interval,
and the elapsed-time benchmark runs separately.

| Between outer calls | Samples | Examples of inclusive counts |
| --- | ---: | --- |
| Parsing and body inference | 370 | 143 resolution, 55 declaration planning |
| Body inference and Core checking | 298 | Core operations, dictionaries and inferred expressions |
| Core checking and first specialization | 213 | Termination and Core operations |
| Specialization calls | 40 | Specialization and its environment |
| Specialization and frame checks | 257 | 166 building ANF, including 141 lowering Core |
| Frame checks and runtime IR emission | 227 | 67 ANF ownership, 29 processing function lines |

The ANF builder still interns symbols and types and writes the slab
in a single pass. Parallel lowering needs to account for the cost of
merging local IDs and rebasing child ranges. A change that only moves
that work into a serial merge could make the frontiers wider without
reducing elapsed time.

### Verification

* The four-job N-1 self-hosted bootstrap used Stage 3 from
  `2fbbfba7e` with PGO disabled. Stages 2 and 3 passed the smoke
  tests and produced byte-identical executables. The interface and
  changed-source probes passed. Stage 3 checked 463 modules and
  reused all 476 native objects. Bootstrap exceeded its historical
  telemetry thresholds for Stage 3 CPU time (1,038 s) and memory
  (2.39 GiB for Stage 2, 2.40 GiB for Stage 3, 2.94 GiB for the
  changed-source probe). Verification overlapped the rebuild.
* Compared both schedulers in one executable across all 262,144
  directed three-vertex graphs with independent signature and runtime
  edges, including self-edges. The ordered waves or exact diagnostic
  agreed in every case. The runtime reported no leaks. The committed
  fixture adds external names, duplicate references and duplicate
  declarations. It passed via the Rust seed. An initial concurrent
  build ran out of memory. Building from `seed/` picked up its
  32-codegen-unit Cargo setting and succeeded.
* Compared 892 standalone inputs against the previous one-worker
  compiler at one and four workers. Exit status, diagnostics and
  outputs matched, including 248 emitted IR files and 278 emitted
  interfaces. The other inputs exercised refusals.
* For 14 fanout sizes from 46 to 512, compiled both plain functions
  and a variant with mutually recursive functions of different
  arities. These 28 cases span the frame batch and dispatch
  boundaries. IR matched the previous compiler at one, two and
  four workers, and all leak checks passed.
* The profiler importer and benchmark harnesses passed all 24 tests.
* Six of nine `tail_calls` tests failed on both builds with matching
  first diagnostic lines. Four lacked termination proofs, one had
  a type mismatch for a returned function and one could not find
  the recursive group for `Main.fingerprint`. As a separate runtime
  check, added explicit `#[diverges]` annotations to a temporary copy
  of the mixed-arity mutual recursion example. It completed a million
  calls on an 8 MiB stack with no leaks both alone and with 300
  independent functions. Both variants retained two `musttail` calls
  and matched baseline IR at one, two and four workers.
* The Stage 3 runner passed all 15 tests across `order_independence`,
  `perceus_coalesce_moves` and `perceus_reuse_elision`. Two of three
  `bootstrap_resolve` tests passed, including the new wave test.
  The namespace runner at `Run.Resolve.cinch:200` matched `None` on
  a list-valued row tail. Replaying the entry via both compilers
  produced the identical diagnostic. Changing only the two row
  patterns in a scratch copy exposed additional entry point type
  errors. The pre-existing fixtures are unchanged.

### Whole-compile results

Compared `2fbbfba7e` with `a3206663d` using
`tooling/bench_compiler_scaling.py`. After the tests finished,
both binaries ran on the same tmpfs with identical base interfaces,
affinity restricted to CPUs 0–3 and a four-CPU quota. Thirteen trials
per configuration rotated and reversed execution order. Timed runs
used no allocation or leak instrumentation. Separate runs verified
identical IR and zero reported leaks at all worker counts.

| 1,280 independent functions | 1 worker | 2 workers | 4 workers |
| --- | ---: | ---: | ---: |
| Baseline median wall ms | 727.51 | 758.98 | 753.86 |
| Updated median wall ms | 704.11 | 736.94 | 706.23 |
| Baseline allocation count | 10,150,179 | 10,179,538 | 10,178,466 |
| Updated allocation count | 9,635,789 | 9,669,463 | 9,668,391 |

The four-worker median fell by 6.3% against the previous build.
The middle half of the times overlapped substantially (616–787 ms
before and 644–1,004 ms after). The allocation reduction of 5.0%
was more consistent. Peak live bytes stayed near 18 MB. Four
workers took about as long as one on the updated build (1.00×).

The separate run below used the Stage 3 path and default CPU
affinity. Times are median milliseconds for seven trials of each
fanout and five of each other input. The mixed direction of the
timing changes warrants caution about the size of any speedup.

| Workload | Baseline 1 | Baseline 4 | Updated 1 | Updated 4 |
| --- | ---: | ---: | ---: | ---: |
| 1,280 independent calls | 701.51 | 626.10 | 725.62 | 603.03 |
| 640 independent calls | 358.51 | 299.85 | 329.83 | 349.23 |
| 640 exports | 313.13 | 306.61 | 400.90 | 330.48 |
| 640 functions in a chain | 363.95 | 314.32 | 321.94 | 266.20 |

Repeated the 640-function fanout and typed chain with both binaries on
tmpfs, affinity restricted to CPUs 0–3 and a warmup. Each pair ran
the compilers back to back with the order reversed on alternating
trials. The last column is the median of the 20 within-pair changes.

| Workload | Workers | Baseline ms | Updated ms | Updated faster | Paired change ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Independent calls | 1 | 381.70 | 377.07 | 10/20 | −1.61 |
| Independent calls | 4 | 330.62 | 361.83 | 9/20 | +10.82 |
| Chain | 1 | 306.67 | 291.48 | 15/20 | −28.98 |
| Chain | 4 | 277.67 | 264.86 | 13/20 | −16.29 |

The repeated chain measurements also favored the updated build.
The four-worker independent case remains a possible regression. To
isolate the frame checks, we compared two relinked probe builds
with the other changes held fixed. On the same 640 independent
calls, four workers took a median 326 ms with serial frame checks
and 316 ms with parallel frame checks. The latter won 12 of 20
pairs (median paired change −11.6 ms). This does not isolate a
reliable cause for the end-to-end slowdown.

### Interpreting the worker timeline

In a separate five-trial run with `--parallel-timeline`, the seven
outer calls on four workers took a median 159 ms wall and 404 ms
CPU. Outside those calls, 655 ms wall corresponded to 658 ms CPU.
The frame checks consumed 11.3 ms wall and 29.2 ms CPU. The gaps
between parsing and body inference (124 ms), body inference and
Core checks (106 ms), and Core checks and specialization (188 ms)
all averaged roughly one core. The gaps include setup and teardown
and may include other forms of parallelism. Individual medians need
not sum to the median total.

To collect the unpinned timings and timeline, use a previous Stage 3
compiler with its own adjacent `base.cpk` for `$before`.

```sh
c=build/bootstrap/stage3/cinch
bench=tooling/bench_compiler_scaling.py
python3 "$bench" "$before" "$c" --case fanout --types 1280 --workers 1 4 --samples 7
python3 "$bench" "$before" "$c" --case fanout --types 640 --workers 1 2 4 --samples 7
python3 "$bench" "$before" "$c" --case ir --types 640 --widths 640 --workers 1 4 --samples 5
python3 "$bench" "$c" --case fanout --types 1280 --workers 1 4 --samples 5 --parallel-timeline
```

## Indexing divergence hints and call edges

The gap between parallel Core rechecking and the first specialization
call contained two quadratic searches. Building the graph compared
each local callee against every earlier callee of the same caller.
Checking inhabited return types also searched the entire declaration
list for each definition, even when there were no divergence markers.
The independent-call benchmark exercises both cases because its
entry calls every generated function and every function has an
inlining hint.

* Keep the reversed list of edges for traversal and diagnostics. The
  first distinct callee needs no map. On seeing a second distinct
  callee, start a per-caller membership index. Later duplicates leave
  the list and the index unchanged. This applies to imported edges too.
* While collecting termination attributes, index the defining names
  of `#[diverges]` hints. Look up both the full defining name and its
  last dotted component. A qualified hint can only match the former.
  Retain the original ordering of decreases and module attributes.
* Reuse that index for recursive groups, reachability roots and the
  inhabitedness check. The last check still sees every Core definition
  and checks all `Nonempty` evidence, including in definitions left out
  of the runtime graph.

### CPU samples

Captured only the interval between Core rechecking and specialization
on eight four-worker compiles of 2,560 independent functions. The
baseline was `6b79a18ed`. The two probes used the same frame-pointer
build except for the three affected modules. Each run produced the
same IR as the baseline. Counts are inclusive, so rows overlap.
Verification overlapped sampling. Timed runs were separate.

| Stack includes | Before | After |
| --- | ---: | ---: |
| Entire interval | 574 | 250 |
| Termination module | 400 | 82 |
| Recording call edges | 176 | 7 |
| Scanning declarations in `collect-initial-div` | 155 | 0 |
| List membership in `total-core-has` | 173 | 2 |
| Inhabitedness module | 10 | 9 |

The removed `collect-initial-div` function no longer appears in
profiles. Its work now falls within the termination module. An
earlier probe using a partially applied `filter-map` crashed in a
relinked compiler. That experiment did not establish the root cause.
The shipped traversal builds the ordered list directly.

### Regression checks

* All 11 Rust seed tests for divergence marking passed. The two new
  fixtures check that duplicate edges yield one diagnostic mention
  per callee and that a marker on one module's function cannot
  exempt another module's function of the same name.
* Compared 1,239 standalone inputs with the prior one-worker compiler.
  Stage 2 at one and four workers matched exit status, diagnostics,
  emitted IR and packed interfaces. There were 303 successful IR
  outputs and 337 successful interfaces. Other inputs tested refusals, including missing imports in
  the standalone harness.
* Tested all 363 nonempty call sequences of length at most five over
  three names. Each diagnostic listed the same distinct names in
  first-use order at one and four workers. Compared another 12 cases
  with 2, 17, 257 and 1,024 marked functions, including JPL and
  unmarked recursion refusals. Outputs matched in both modes and
  accepted cases passed leak checks.
* All 24 profiler importer and benchmark harness tests passed.
* The four-job N-1 bootstrap used the prior Stage 3 from `6b79a18ed`
  without PGO. Stages 2 and 3 passed all smokes and matched byte for
  byte. The emitted-interface and changed-source checks passed. Stage 3
  rechecked 463 modules and reused 476 native objects. Telemetry still
  exceeded the historical thresholds for CPU time (1,071 s in Stage 3)
  and peak memory (2.39 GiB for Stage 2, 2.43 GiB for Stage 3 and
  2.93 GiB for the changed-source probe).
* The Stage 3 runner passed 70 of 71 tests. All 11
  `divergence_marking`, 9 `viral_diverges` and 39
  `termination_synthesis` tests passed. Both builds passed 11 of
  12 `sct_termination` tests. The remaining test expects structural
  descent through higher-order `foldr` in the `tree-count` spec.
  Both compilers refused it with the same diagnostic, also verified
  directly with the standard library interfaces and objects loaded.

### End-to-end timing

Nine pairs per configuration compared the previous compiler with
`d71f4ac25` through IR emission on a four-CPU quota. Both binaries
and inputs were on tmpfs with affinity restricted to CPUs 0–3.
Compiler order alternated within pairs and configurations rotated.
Separate warmups compared emitted IR across builds, checked for
leaks and measured allocations. Pairs compare builds at the same
worker count. Speedup compares the new build to its own one-worker
median at the same size.

| Calls | Workers | Before ms | After ms | Faster pairs | Speedup |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 640 | 1 | 385.27 | 380.70 | 4/9 | 1.00× |
| 640 | 4 | 346.44 | 338.04 | 7/9 | 1.13× |
| 1,280 | 1 | 796.21 | 717.75 | 7/9 | 1.00× |
| 1,280 | 2 | 861.89 | 742.29 | 6/9 | 0.97× |
| 1,280 | 4 | 726.51 | 671.88 | 7/9 | 1.07× |
| 2,560 | 1 | 1874.60 | 1804.77 | 8/9 | 1.00× |
| 2,560 | 4 | 1704.82 | 1557.46 | 7/9 | 1.16× |

At 2,560 calls, the four-worker median improved by 8.6% over the
previous build. Four workers were 1.16× as fast as one on the new
build. At 1,280 calls the change improved single-worker time more
than four-worker time, so that scaling ratio fell. The 640-call
single-worker result was essentially unchanged.

Membership indexing increased allocations on wide graphs. At 2,560
calls and four workers, allocations rose from 19,633,938 blocks
to 19,668,552 (+0.18%). Peak live memory stayed near 36 MB. The
additional index is temporary and its size depends on the number
of distinct callees.

A separate five-trial check with `--case ir --types 640 --widths 640`
showed mixed results. The four-worker median for exported functions
fell from 277 to 269 ms. The typed chain increased from 285 to
300 ms. The corresponding one-worker medians fell from 334 to
292 ms and from 339 to 305 ms. These smaller differences are within
the variability observed in earlier runs, and the typed chain
remains a possible regression.

### Remaining serial work

The four-worker timeline for 2,560 calls measured 353 ms wall and
836 ms CPU in seven outer parallel calls. Outside them, 1,459 ms
wall corresponded to 1,460 ms CPU. The gap after Core rechecking
was 85 ms. Longer intervals remain after parsing (299 ms), after
body inference (226 ms), before the frame checks (289 ms) and
before runtime IR emission (194 ms). Individual medians need not
sum to the median total. All timing runs used the four-CPU quota
after the tests had finished.

```sh
c=build/bootstrap/stage3/cinch
bench=tooling/bench_compiler_scaling.py
taskset -c 0-3 python3 "$bench" "$c" --case fanout --types 2560 --workers 1 4 --samples 5 --parallel-timeline
```

## Building ANF type and ownership columns under one owner

The four-worker timeline put a long serial interval between specialization
and the frame checks. Sampling inside that interval pointed to type
interning during ANF lowering. Counting replacements in
`cinch_bytes_ensure_unique` showed why a flat type pool still moved so
much data. On the 2,560-call fanout case, all 10,240 writes of new
type rows and nominal heads replaced their buffers. With spare capacity
for 10,244 entries, each row and head together copied 204,880 bytes.
Just marking the append helper's pool parameter linear and avoiding
unused result indices left the copy count unchanged.

`TypeBuilder` now owns linear columns through seeding, collision checks,
child reads and appends. ANF freezes the builder once after lowering
the last definition. The 16-byte type rows, parallel four-byte nominal
heads, builtin numbering, extra ranges and full-key comparison within
each hash bucket are unchanged. `cbuild-to-packed` transfers the storage
and capacity. Published columns still check uniqueness on writes.
The borrow, frame-borrow and consumption tables now use the same
construction path before worklist settlement.

### Copy volume

The Linux scaling probe now reports `cow_buffers` and `cow_bytes` with
`--map-times`, `--map-timeline` or `--parallel-timeline`. Only the separate
allocation run counts replacements. The byte count uses the returned
buffer's length because the runtime consumes its input. It excludes
explicit capacity growth, slot replacements and other copies. These
are cumulative bytes copied through this entry point, not peak memory.

One-worker fanout through IR emission gave the following totals.
The middle column of measurements isolates the type builder before
changing ownership initialization. These runs used a temporary
link wrapper with phase counters.

| Calls | Previous bytes | With type builder | With both changes |
| ---: | ---: | ---: | ---: |
| 640 | 80,786,512 | 13,968,672 | 820,480 |
| 1,280 | 320,495,952 | 55,790,112 | 3,279,360 |
| 2,560 | 1,276,689,232 | 222,991,392 | 13,112,320 |

The remaining 5,120 replacements at 2,560 calls occurred during
ownership settlement. Their volume still grows quadratically with
this input. The change removes repeated copies during initialization.
It does not change the worklist's update or convergence rules.

### CPU profiles

I relinked with frame pointers and used the compiler profiling tools
to compare eight fanout runs per binary at 2,560 calls and four workers.
The profiles include samples from all threads. The bootstrap was also
active, so use the paired runs below for timing.

| Interval and inclusive stack | Before samples | After samples |
| --- | ---: | ---: |
| Specialization to frame checks | 718 | 614 |
| ↳ ANF bundle construction | 471 | 380 |
| ↳ Type pool | 170 | 88 |
| ↳ Packed column fast append | 87 | 0 |
| Frame checks to IR emission | 580 | 644 |
| ↳ Ownership analysis | 203 | 166 |
| ↳ Packed column fast append | 23 | 0 |

Inclusive counts overlap. The second interval had fewer samples in
ownership analysis but more overall. Its time includes other passes.

### Seed correctness

The new builder test also exposed an unsound optimization in the Rust
seed. A tuple can retain a builder while a projection passes another
reference to a function taking a linear parameter. Checking the
reference count at each supposed unique free caught three shared
objects in the failing program. Linearity still constrains source use.
The seed now requires a post-RC call-site proof before eliding the
runtime uniqueness check for a parameter. This change affects the
Rust seed separately from the self-hosted compiler measurements.

### Dictionary search on a real compiler module

To check whether fanout represented normal workloads, I used
`tooling/profile_compiler.py` and `tooling/cinch_profile.py` on a
frame-pointer build compiling `cinch/parse/expr` with four workers.
I switched on gperftools after the first `--serve-object` request and
stopped it after three more requests. This profile includes the linear
builders and precedes the dictionary change. It had 1,832 CPU samples
across all threads. The profiled build emitted identical IR and
interface bytes to the ordinary Stage 3 compiler.

* 154 samples included `is-many-handle-head`. A prototype using byte
  length to filter the builtin names left allocation counts unchanged
  and showed no clear elapsed time improvement. I dropped it.
* 114 samples included `decode-identity`. The two most common caller
  paths alone accounted for 69 of these, both rendering enriched
  mismatches under `dictionary.matching-heads`. Those messages never
  reach the user. Rejected candidates just cause search to continue.
* 41 samples included `pcol-push-fast`. They include scratch columns
  in `anf/opt`, outside the two construction paths changed here.

`try-unify` now calls the same inner unifier as `unify`, including
type index validation and normalization. It returns a store only if
its total error count is zero, matching the old `clean` test even for
an incoming store with errors. Each candidate starts with the same
persistent store. Successful trials still run the scope, goal and
resolve ladder checks. Ordinary unification retains mismatch enrichment.

I compared temporary relinks with and without this change to isolate
its contribution. Four requests including warmup at four workers
went from 184,475,999 to 126,254,923 allocated blocks and from
12,873,159,276 to 11,465,070,733 cumulative bytes. Peak live bytes
stayed near 271 MB. Both runs reported zero leaks. This comparison
used allocation instrumentation and overlapped other tests.

Repeating the profile with the rebuilt dictionary and substitution
modules gave 1,995 samples. Across all callers, mismatch enrichment
appeared in 19 samples, down from 269 of 1,832. Identity decoding
appeared in 11, down from 114. I used the same frame-pointer objects
for the unchanged modules and verified both outputs against Stage 2.
These profiles show where CPU time went. Their overall sample counts
vary with scheduling, so they cannot measure the wall-time gain.

### End-to-end timing

Nine pairs per configuration compared the previous compiler with
`d3340d7cb` through IR emission on a four-CPU quota. Both binaries
and inputs were on tmpfs with affinity restricted to CPUs 0–3.
Compiler order alternated within pairs and configurations rotated.
Separate warmups compared emitted IR across builds, checked for
leaks and measured allocations. Pairs compare builds at the same
worker count. Speedup compares the new build to its own one-worker
median at the same size.

| Calls | Workers | Before ms | After ms | Faster pairs | Speedup |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 640 | 1 | 311.31 | 306.39 | 6/9 | 1.00× |
| 640 | 4 | 271.10 | 275.03 | 6/9 | 1.11× |
| 1,280 | 1 | 712.69 | 756.75 | 5/9 | 1.00× |
| 1,280 | 2 | 747.89 | 752.05 | 5/9 | 1.01× |
| 1,280 | 4 | 668.98 | 662.53 | 6/9 | 1.14× |
| 2,560 | 1 | 1734.78 | 1527.75 | 7/9 | 1.00× |
| 2,560 | 2 | 1588.74 | 1614.08 | 4/9 | 0.95× |
| 2,560 | 3 | 1628.56 | 1434.54 | 7/9 | 1.06× |
| 2,560 | 4 | 1359.47 | 1365.66 | 6/9 | 1.12× |

At 2,560 calls and one worker, allocated bytes fell from 1,949,556,886
to 685,608,789. Peak live bytes stayed near 36 MB. The median wall time
fell 11.9% at one worker. At four workers the two medians differed by
less than 1%, although the new compiler won six of nine pairs. The
median of the paired differences was −122 ms. The two-worker median
rose 1.6%. At 1,280 calls the one-worker median also rose 6.2%. The
timing results are mixed despite the consistent drop in allocation.

A separate five-sample `--parallel-timeline` run on the new compiler
counted 5,120 byte buffer replacements totalling 13,112,320 bytes at
both one and four workers. At four workers the seven outer parallel
calls took 296 ms wall and 756 ms CPU. The remaining 1,151 ms wall used
1,124 ms CPU. That leaves about 80% of elapsed time outside those calls.
The largest gaps were 269 ms after parsing, 206 ms after body inference,
198 ms before frame checks and 182 ms before IR emission. These gaps
include all intervening work. They do not measure blocked worker time.

The shorter 640-function cases were sensitive to sampling. Five samples
showed a four-worker slowdown on the typed chain from 264 to 320 ms.
A 15-sample repeat measured 257 to 244 ms. In that repeat one-worker
chain time fell from 294 to 281 ms. Exported functions went from 332
to 300 ms with one worker and 284 to 285 ms with four workers. These
short cases do not establish a consistent four-worker win.

### Warm object requests

I also measured the 1,947-line `cinch/parse/expr` module, compiling it
through object IR and interface emission. Four resident `--serve-object`
processes used the same base and upstream layers, one request at a time.
I excluded startup and one warmup per process, rotated the order for
five measured requests each and checked for leaks on shutdown. All
requests returned identical IR (1,450,337 bytes) and CPK (695,436 bytes).

| Build | One worker ms | Four workers ms | Speedup |
| --- | ---: | ---: | ---: |
| `15e488832` | 2,566.91 | 1,624.30 | 1.58× |
| `d3340d7cb` | 2,018.79 | 1,607.78 | 1.26× |

One-worker time fell 21.4%, with the new build winning all five pairs.
The four-worker median fell 1.0% and the new build won three pairs.
The one-worker gain reduced the measured scaling ratio. There is no
clear four-worker improvement on this module.

A separate three-sample probe of the same four-worker request spent
438 of 1,510 ms inside outer parallel calls. The gap between the last
temporal check map and the first runtime post-pass map took 659 ms
wall and 659 ms CPU. That gap alone accounts for 44% of request time.
This probe starts timing at the request write and stops on its reply.
It groups work before the first and after the last parallel call into
one residual to exclude client idle time.

The final CPU profile points to a specific repeated pass to investigate.
Excluding stacks with runtime parallel frames left 1,129 samples.
Of those, 206 included `index-bindings-and-anf`, 194 included
`anf-build-bundle`, and 105 included `runtime-library-unit-roots`.
Counts overlap. Root discovery calls `index-bindings`, which constructs
an ANF bundle and drops the bundle after deriving the index. Emission
constructs another bundle. Before sharing it, check whether the
definitions have changed during specialization and inlining. A smaller
index for root discovery could avoid that dependency entirely.

### Verification and interpretation

The N-1 self-hosted bootstrap from `15e488832` reached a fixed point.
Stages 2 and 3 of `d3340d7cb` were byte-identical. Both passed the
fib, precedence and refusal smokes. The interface self-check and
changed-source rebuild also passed.

The bootstrap warned about CPU time and peak RSS relative to the stored
telemetry baseline. Stage 2 compiled 254 modules and reused 209. Stage 3
compiled all 463 and reused 476 objects. Stage 3 took 369.5 seconds wall
and 1,015.3 seconds CPU with peak RSS of 2.40 GiB. Its stored reference
values were 412.4 CPU seconds and 1.08 GiB. The changed-source probe
peaked at 2.87 GiB. Other verification ran concurrently. These are
resource warnings to investigate with equivalent cache states and
workloads. The paired measurements above cover individual compiles.

I compared the prior compiler at one worker with the rebuilt compiler
at one and four workers on 1,402 standalone fixture inputs. Exit codes,
diagnostic files and emitted bytes all matched. There were 346 successful
IR emissions and 396 successful interface emissions. This comparison
also includes refusals and inputs missing their normal project context.
It checks equivalence, not that every fixture is a valid standalone
program.

The earlier builder revision passed all 21 Stage 3 tests across
`stage4_soa`, `perceus_coalesce_moves` and `perceus_reuse_elision`.
The Rust seed passed the new builder test, all nine multiplicity tests
and five focused RC unit tests. The profiling and benchmark tooling
passed 24 tests.

On the combined build 38 of 40 Stage 3 tests passed across
`type_multiplicities`, `resolve_instance`,
`bootstrap_instance_resolution`, `native_dictionary_checks` and
`stage4_soa`. I reran both failures with the previous compiler
(`15e488832`) and the same base and runtime.

* `extend_policy_from_package_without_source` failed at line 12 with
  `unknown resolve instance parent` on both builds.
* `self_values_initialize_once_and_survive_escaping_methods` returned
  239 instead of zero in the C probe, with zero leaks. Both compilers
  emitted identical `program.ll` bytes for this probe.

These two baseline failures remain open.

## Removing redundant ANF construction and column copies

The object server used to construct an ANF bundle for library root discovery
and discard it before emission. Root discovery needs opaque pointer types
from the foreign ABI plans to classify values. It can collect those types
in order without the worker table, ownership plans or ISA propagation.
Emission still computes its full index on the actual definitions after
specialization and inlining.

In the optimizer, seven constant scratch columns now start with a single
encoded row and copy the initialized prefix into the remaining storage.
The last copy can be shorter. The identity remap uses a linear column
builder. No mutation escapes the construction of the initial columns.

### Profiles of a warmed object server

These profiles cover a full object request for `cinch/parse/expr`,
including checking, interface production and IR emission. The comparison
is between `2461cec75` and `82c5e5e5e`. Both ran with four workers.

* Across two requests including warmup and process setup and teardown,
  the runtime recorded 225,564 byte-buffer replacements copying
  3,698,419,448 bytes before and 18,270 copying 108,631,548 bytes after
  (97.1% fewer bytes). Cumulative allocation fell from 6,190,846,691 to
  2,461,620,151 bytes. Peak live allocation stayed at 270,826,069 bytes.
  Both processes reported zero leaks.
* Separate CPU profiles used frame pointers and gperftools at 997 Hz
  for three requests after warmup. The compiler profiler and viewer
  counted 1,995 and 1,782 samples. Of these, 1,129 and 896 had no
  recognized parallel runtime frame. The counts below are inclusive
  and can overlap. Concurrent verification was active during sampling.

| Stack outside recognized parallel frames | Before | After |
| --- | ---: | ---: |
| ANF bundle construction | 194 | 50 |
| ANF bundle under library root discovery | 95 | 0 |
| Fast packed column push | 51 | 0 |
| ANF ownership | 109 | 82 |
| Termination and redundant divergence checking | 155 | 145 |
| Interface export | 122 | 134 |

Of the remaining 145 termination samples, 127 passed through
`check-mutual-explicit` and 88 through `collect-calls-in-term`.
A large mutually recursive group can dominate one module even when
other groups can run independently. Independent proofs within the
group are a candidate for parallel work, with diagnostics selected
in the original group traversal order.

### Reproducing the timings

Keep the previous binary and build a modular Stage 3 from the same
source used for the reference artifacts. On Linux, keep the modular
object files beside a compiler when using the timeline probe.

```sh
ulimit -s 262144
python3 tooling/bench_compiler_resident.py "$old" build/bootstrap/stage3/cinch \
  --module cinch/parse/expr --workers 1 2 3 4 --samples 7
python3 tooling/bench_compiler_resident.py --module cinch/parse/expr \
  --workers 4 --samples 5 --parallel-timeline
```

The benchmark starts one resident server per configuration, warms each
once, then rotates and reverses the order of sequential requests. Only
the request and reply are timed. Every warmup and measured request must
reproduce the reference IR and interface byte for byte. Shutdown must
pass the leak check. The measurements used four available CPUs, with
other compiler tests paused.

| Module | Workers | Before ms | After ms | Change | Faster pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| expr | 1 | 1,914.54 | 1,758.99 | -8.1% | 6/7 |
| expr | 2 | 1,823.99 | 1,745.56 | -4.3% | 5/7 |
| expr | 3 | 1,635.53 | 1,507.36 | -7.8% | 5/7 |
| expr | 4 | 1,585.02 | 1,485.19 | -6.3% | 5/7 |
| dictionary | 1 | 3,545.22 | 3,455.04 | -2.5% | 3/5 |
| dictionary | 4 | 2,362.67 | 2,499.80 | +5.8% | 2/5 |
| storable | 1 | 589.86 | 570.31 | -3.3% | 4/5 |
| storable | 4 | 510.87 | 558.52 | +9.3% | 2/5 |

The rows are medians, with the final column counting how many times
the new compiler was faster in the same round. The parser module's
one-to-four-worker speedup changed from 1.21× to 1.18×. Absolute time
fell at every worker count, with the larger gain at one worker.

At four workers both shorter comparisons changed direction on a repeat
with nine samples and the build order reversed. Dictionary went from
2,349 to 2,272 ms (6/9 pairs faster) and storable went from 400 to
396 ms (5/9 faster). Neither shows a consistent four-worker gain.
The synthetic 2,560-call fanout case also had mixed results. Over
seven samples its median fell from 1,401 to 1,328 ms at one worker
and rose from 1,234 to 1,290 ms at four.

Separate instrumented runs, with five warm samples per build at four
workers, showed the gap after the temporal Core checks and before
the first runtime post-pass map shrinking from 648.46 to 497.99 ms.
CPU time in that interval was 648.43 and 497.98 ms, respectively.
The new median request took 1,386 ms with 508 ms inside outer parallel
calls. The 498 ms gap alone still accounts for about 36% of that
request. Intervals are medians and need not sum to the request median.

### Verification

The N-1 self-hosted bootstrap from `2461cec75` reached a fixed point.
Stages 2 and 3 passed all three smokes and produced identical executables,
463 IR files, 463 interface layers, 463 deltas and 30 root files.
The emitted interface check and the changed-source rebuild also passed.
The bootstrap reported higher resource usage than the stored baseline.
Stage 2 peaked at 2.39 GiB with 73 modules compiled and 390 reused.
Stage 3 compiled all 463 modules, reused 476 objects and recorded 333.9 s
wall, 932.6 s CPU and 2.44 GiB peak RSS against reference values of
412.4 s CPU and 1.08 GiB. The changed-source probe peaked at 2.91 GiB.
Other tests ran during the bootstrap.

The opaque pointer round trip, library ABI and cross-module dictionary
fixtures produced identical IR and interfaces on the old compiler at
one worker and the new compiler at one and four workers. All 26
profiling and benchmark tooling tests passed.

## Parallel proofs inside a recursive group

The explicit termination checker used to put the entire group on
one worker. With the complete group and hints already in hand,
each member's check can read the same immutable environment. For
groups of at least 16 fully annotated definitions, `2ccc334f3` uses
the existing `parMap` scheduler and tuning for contiguous batches.
Each batch returns its first failure. The parent chooses the first
failure in the original group traversal order. No worker appends
to the diagnostic store. Small groups, one-worker requests, mixed
annotations and inferred descent retain their existing paths.

The four-worker prototype beat the previous build in eight of nine
paired requests for `cinch/parse/expr` (1,328 to 1,236 ms). The
final code also skips counting group members when the worker budget
is one. Between the two builds, the column fill loop was rewritten
to expose its strictly growing prefix to termination checking. The
test now covers overflowing row counts as well as a partial final copy,
empty and singleton columns and snapshot isolation.

The test for a 16-member cycle checks all decreases, one failure
and three competing failures. The Rust seed and self-hosted compiler
already have different traversal orders. With failures at members
2, 7 and 10 the seed picked 2 and the previous self-hosted compiler
picked 10. The shared regression uses members 0, 7 and 10, for which
both pick 0. The independent object-server comparison retains the
2, 7 and 10 case to check that self-hosted diagnostics stay identical.

The bootstrap from the previous verified compiler (`82c5e5e5e`)
also reached a fixed point with the parallel checks. Both stages
passed the smoke tests. Both executables, all 463 IR files, interfaces
and deltas, and all 30 root files were again identical. Checking against
the emitted interfaces and the changed-source probe succeeded. The
bootstrap still warned about CPU and memory against the stored baseline.
Stage 2 peaked at 2.39 GiB (80 modules compiled, 383 reused). Stage 3
compiled 463 modules, reused 476 objects, took 322.6 s wall and 903.5 s
CPU, and peaked at 2.40 GiB. The changed-source probe peaked at
2.86 GiB. These runs overlapped with additional tests.

### Tests and module cache reuse

A separate object-server check used cycles of 15, 16, 17 and 75 members.
Each size had an accepted case, a refusal at the last member and a
refusal with three bad edges. For these 12 inputs the baseline at
one worker and the final compiler at one, two and four workers agreed
on return status, IR, interfaces and diagnostics. All four servers
reported zero leaks. The Rust seed passed the new test.

The Stage 3 `stage4_soa` suite passed all 11 tests. The
`sct_termination` suite passed 12 of 13 on both `2461cec75` and
`2ccc334f3` using the same provider. Both rejected `tree-count`
in `higher_order_map_and_foldr_structural_descent_pass_sct` because
the checker could not establish descent through `foldr`. This open
failure is in the check for a spec definition.

Two runtime-library fixtures needed their IO entry arity corrected.
The test cases now carry the source module names used by their roots,
and the ABI test includes exported lent symbols in its exact public
symbol set. Representation code 3 denotes a wide word. The ABI test
requests an invalid physical shape and the worker test supplies two
representation arguments to a unary worker. The emitters check for
zero leaks, allowing immortal compiler constants. Both linked C callers
still require zero live blocks, including immortals.

The fixtures also exposed a cache invalidation problem in the test
harness. A hash of the temporary project path was embedded in
`cinch/host` as well as the separate `cinch/epoch` leaf. Comparing
two ABI fixture directories, 171 out of 269 dependency keys changed,
yet only `cinch/host` produced different IR. The harness now puts
that hash only in `cinch/epoch`, matching the bootstrap's module split.
Two worker-emitter fixtures with separate directories then matched all
248 dependency keys and IR hashes. On the second build no dependency
was checked and emitted again. These comparisons exclude the test
entry, which is rebuilt. The production compiler already uses the
separate epoch module. The final rerun also matched all 269 ABI
dependency keys and IR hashes and passed both runtime-library tests,
including their C callers. All 28 profiling and benchmark tests passed.

One separate limitation surfaced while choosing the negative cases.
The checked ABI emitter rejects class code 255 for the polymorphic
identity root. The internal raw worker emitter interprets codes above
3 as packed value layouts. Feeding it 255 directly produced a
zero-byte layout with LLVM alignment 251, which is invalid. The
raw worker test now exercises an arity mismatch with valid classes.
Malformed packed layouts on this internal path remain unchecked.

### Final paired runs

A fresh comparison of `2461cec75` and `2ccc334f3` used seven warmed
`cinch/parse/expr` requests per configuration, with the same frozen
Stage 3 inputs and output checks as above.

| Workers | Before ms | After ms | Change | Faster pairs |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 1,990.64 | 1,868.92 | -6.1% | 5/7 |
| 2 | 1,925.27 | 1,641.23 | -14.8% | 5/7 |
| 3 | 1,839.40 | 1,521.45 | -17.3% | 7/7 |
| 4 | 1,616.46 | 1,510.42 | -6.6% | 4/7 |

One-to-four-worker speedup moved from 1.23× to 1.24×. The
four-worker trials varied substantially and the final median was
only 11 ms lower than at three workers. The speedup for this
single object request is far from linear.

A separate instrumented run measured 56.55 ms elapsed and 201.08 ms
of CPU inside the new termination map, about 3.6 cores. The next gap,
before the first parallel IR post-pass, still took 499.19 ms elapsed
and 499.65 ms CPU. The gap now has a different start point
because the termination map splits the old interval. The instrumented
run had a 2,097 ms median request and high variation. Use its timings
to locate work, with the paired runs above for elapsed comparisons.

### Independent modules

The throughput probe uses a fixed batch of 16 real compiler modules
with no imports of one another, even transitively. They were selected
for similar compile times. Every dependency layer is already available.
Each server has one job, as in the bootstrap pool. Warm all 16 modules
on each server first. A shared queue dispatches the same batch to one
through four servers in rotating order, with five samples each. Batch
time includes client dispatch and output comparisons. Each server must
return identical IR and interfaces and report no leaks on shutdown.

```sh
ulimit -s 262144
taskset -c 0-3 python3 tooling/bench_compiler_throughput.py --workers 1 2 3 4 --samples 5
```

This measures ready modules through object IR and interface emission.
A real bootstrap also has dependency chains, uneven module weights,
server startup, native code generation and linking. There is no
before/after claim for the batch. The first run used the prototype.
The repeat uses the checked-in command with the same compiler and modules.

| Servers | First ms | First speedup | Repeat ms | Repeat speedup |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 4,030 | 1.00× | 3,811 | 1.00× |
| 2 | 2,058 | 1.96× | 2,062 | 1.85× |
| 3 | 1,583 | 2.55× | 1,400 | 2.72× |
| 4 | 1,203 | 3.35× | 1,257 | 3.03× |

With four CPUs the batch reached 13.30 and 12.73 modules per second.
The independent workload scales better than a single large request.
A useful next measurement is to split the remaining serial interval
between proof checking and IR work, especially contract validation
during interface export and ownership analysis before emission.

## Precomputing ANF parameter uses and replaying contracts in parallel

**Bootstrap compatibility.** The measurements below describe the
`c1ccdfe9d` prototype. The pinned Stage 0 checker rejects a parallel
callback capturing the frozen ANF mask column. The landing version
fills the same table once with sequential tabulation and keeps retained
contract replay parallel. The parallel ANF timings below apply only to
the prototype.

The four-worker timeline on `cinch/parse/expr` showed a long interval
between termination checking and the first IR emission batch. The CPU
profile put ownership analysis and retained contract replay in this
interval. A scratch build counted calls to `anf-local-use-count` in the
generated LLVM for one warm request. The counters never enter the
compiler build.

| Parameter queries per request | Before |
| --- | ---: |
| Requests from the escape worklist | 1,385 |
| Distinct (body, local) pairs | 527 |
| Node visits across all requests | 134,357 |
| Visits counting each pair once | 39,599 |

All 527 pairs were in 130 clause bodies. Repeating the work accounted
for 70.5% of the visits from this caller. The two other callers, case
aliases and unique allocations, accounted for only 66 visits together.

`2c7e3db53` computes the initial eligible clauses' local bindings and
single-use sets once. The result is a dense array indexed by definition
ID. Workers can read the frozen initial mask column and the ANF slab.
The evolving escape masks and wakeups stay in the ordered worklist.
Below 16 definitions the array is filled sequentially. The local-use
walk skips payload columns on leaves and stops scanning alternatives
when a count saturates at two. A Stage 3 fixture exercises single-use
classification before and after copy propagation, plus the first and
last slots of a sparse eligibility mask.

`c1ccdfe9d` runs retained body contract replay in ordered batches of
definitions, with a sequential path below 16. The first refusal still
comes from the earliest failing definition in the original list. Later
batches can do extra work on invalid input. Interface publication still
waits for the check.

### Measurement

The comparison uses `367357b18` as the baseline, the same Stage 3
source and dependency layers, and four CPUs. One warmed request at a
time measures full object IR and interface emission. The harness rotates
and reverses the order, rejects byte differences, and checks for leaks on
shutdown. The independent batch uses one single-job resident server per
worker. Bootstrap timings include additional work and competing tests.
The sampling runs are separate from all wall-time trials.

```sh
ulimit -s 262144
taskset -c 0-3 python3 tooling/bench_compiler_resident.py "$old/cinch" \
  build/bootstrap/stage3/cinch --module cinch/parse/expr --workers 1 2 3 4 --samples 7
taskset -c 0-3 python3 tooling/bench_compiler_resident.py \
  --workers 4 --samples 5 --parallel-timeline
taskset -c 0-3 python3 tooling/bench_compiler_throughput.py --workers 1 2 3 4 --samples 5
```

| Workers | Before ms | After ms | Change in median | Before speedup | After speedup |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 1,827 | 1,764 | −3.4% | 1.00× | 1.00× |
| 2 | 1,646 | 1,583 | −3.8% | 1.11× | 1.11× |
| 3 | 1,420 | 1,348 | −5.1% | 1.29× | 1.31× |
| 4 | 1,337 | 1,241 | −7.1% | 1.37× | 1.42× |

The four-worker median saved 95 ms. The candidate was faster in five
of seven paired rounds at one and four workers. At two workers it was
faster in only three of seven rounds. Treat small shifts cautiously.
At four workers, one module still achieved only 36% parallel efficiency.

### Where the workers ran

The separate five-sample timeline run measures the outer parallel
regions. Its instrumented wall median was 2,423 ms. Compare process
CPU time with elapsed time within the same region. Timing variation
and instrumentation mean these intervals cannot be subtracted from
the uninstrumented request medians.

| Region | Preceding gap ms | Elapsed ms | Process CPU ms | CPU / elapsed |
| --- | ---: | ---: | ---: | ---: |
| Retained contract replay | 43.86 | 21.43 | 75.78 | 3.54 |
| ANF parameter uses | 313.39 | 11.36 | 35.27 | 3.10 |
| First IR emission batch | 20.24 | 6.59 | 15.11 | 2.29 |

The 313 ms gap consumed 316 ms of CPU time. It includes finishing
interface export and preparing the package, plus ANF construction and
early ownership work. A separate 161 ms gap precedes parallel Core
checking. Neither gap can be assigned entirely to a single function.

### CPU samples

The gperftools comparison interleaved nine warmed requests per compiler
at four workers and 997 Hz. Each sampled executable retained local
symbols and frame pointers. The requests reproduced the ordinary
compiler's IR and interface. All three processes reported zero leaks.
The new `tooling/profile_compiler.py cpu --parallel-frames outside`
filter selects whole stacks with no visible parallel runtime frame.
`inside` selects the complementary set, including work on the initiating
thread. Inlining and incomplete traces can obscure frames. Counts are
inclusive across all threads and do not measure elapsed time.

| Stack selection | Before | After | Before outside | After outside |
| --- | ---: | ---: | ---: | ---: |
| All samples | 3,891 | 3,788 | 1,711 | 1,483 |
| ANF, including ownership | 365 | 276 | 365 | 245 |
| Local-use count | 124 | 31 | 124 | 0 |
| Contract verification | 107 | 76 | 107 | 1 |
| ANF bundle summary | 141 | 142 | 141 | 142 |

Local-use counting still costs CPU, but the worker phases now cover
all 31 observed samples. ANF bundle construction remains serial.
Further changes should keep interface preview publication ahead of
object work and preserve the order of dictionary evidence resolution.

### Throughput and validation

The independent 16-module batch took 4,222, 2,575, 1,853 and 1,400 ms
on one through four single-job servers (3.02× at four). A second run
paired the same inputs and worker counts on both compilers, alternating
which went first. This comparison doubles resident processes and keeps
each measured batch isolated.

```sh
taskset -c 0-3 python3 tooling/bench_compiler_throughput.py \
  --baseline "$old/cinch" --workers 1 4 --samples 6
```

| Servers | Before ms | After ms | Before modules/s | After modules/s |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 4,059 | 4,009 | 3.94 | 3.99 |
| 4 | 1,205 | 1,292 | 13.27 | 12.38 |

At four servers the new batch median was 7.2% slower despite improved
latency on the larger parser module. The candidate lost four of six
rounds. Throughput on smaller modules remains a regression risk.
A separate experiment moving sealing after ordered dictionary resolution
saved only 7 ms on a 1,195 ms median. That change was left out.

The no-PGO bootstrap reached a fixed point with identical executables,
464 sets of IR, interface and delta files, and 30 root manifests. The
changed-source smoke test passed. Stage 3 used 907 CPU seconds, 339 s
wall time and 2.40 GiB peak RSS, compared with 933 CPU seconds, 334 s
wall and 2.44 GiB for the preceding run. Both exceeded the historical
CPU and memory references.

The Rust library suite passed 856 tests. The Stage 3 SoA, Perceus
coalescing, Perceus reuse and total-body interface suites passed 22 tests
after correcting the test lookup for `data/string.utf8-encode-into`.
For 1,402 standalone fixtures the one- and four-worker runs matched the
prior compiler's diagnostics, status and output bytes. The IR comparison
included 346 successful compilations and the interface comparison 396.
The remaining fixtures exercised matching failure paths.
