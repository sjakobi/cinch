# Compiler scaling

> Historical measurements and commands for the pre-merge compiler. See
> [the merge notes](compiler-performance-merge.md) for current paths and probes.

The baseline is `32ec95d4`. Two compilers participate in a bootstrap. The Rust
seed produces Stage 1. Stage 1 then compiles the Cinch implementation, and
Stage 2 repeats that build. The bootstrap pins its Rust sources independently
of this checkout. Optimizations in `seed/src` affect a locally built Rust
compiler immediately and require a future pin update to affect the ladder.

## Measured results

Both Stage 2 binaries were compiled by the same Stage 1 executable, with
identical base package and runtime hashes, four LLVM shards and no PGO.
Each time below is the median of five uninstrumented runs in milliseconds,
alternating order. CPU time includes parallel workers. Allocation totals
come from a separate run. All instrumented runs reported zero leaks.
The generated source modules produced byte-identical packed interfaces
or LLVM IR for each respective emission test.

| Workload | Wall before | Wall after | CPU before | CPU after | Allocated MB before | Allocated MB after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Check 256 functions | 139.0 | 112.8 | 213.7 | 181.4 | 59.09 | 59.11 |
| Check 512 functions | 259.2 | 227.6 | 394.4 | 374.1 | 119.13 | 119.17 |
| Check 1,024 functions | 753.7 | 535.3 | 999.7 | 845.7 | 240.38 | 240.47 |
| Export 256 functions | 188.1 | 187.3 | 261.5 | 263.5 | 85.10 | 84.58 |
| Export 512 functions | 396.2 | 373.6 | 549.7 | 505.8 | 172.86 | 170.30 |
| Export 1,024 functions | 814.6 | 755.3 | 1,084.2 | 1,040.5 | 354.49 | 343.16 |
| Emit IR for 256 data types | 291.5 | 248.4 | 323.3 | 296.3 | 129.78 | 129.77 |
| Export a record with 67,108,865 array elements | 27.5 | 10.6 | 25.5 | 7.2 | 0.65 | 0.65 |

The largest generated check took 29% less wall time. Allocated bytes on
that check rose by 0.04%. For the largest export, allocation fell by
11.3 MB while peak live storage increased by about 23 kB. Small changes,
especially on short inputs, can fall within scheduling noise.

In one uninstrumented check of the original compiler source bundle, wall
time fell from 81.90 s to 72.19 s and CPU time from 124.71 s to 113.67 s.
This is one before-and-after pair, with the original first, and may include
cache and scheduling effects. A separate instrumented check of the same
source with the same base interfaces gave a more modest memory result. Total allocation fell from 36.205 GB to
35.996 GB, about 209 MB or 0.58%. Allocation count fell from 1,275,645,507
to 1,261,080,418. Peak live storage stayed at 668 MB. These are runtime
allocator counters, separate from process RSS. Both runs reported zero
leaks.

## Verification

* The bootstrap passed the stage smokes, byte comparison of Stage 2 and
  Stage 3 executables, LLVM IR and interfaces, interface self-check and
  changed-source probe. Both executables had SHA-256 digest
  `7c4ae098315397998a459b9c17da64a6f3472010a4ee0f6e874da47312a58ccf`.
* All 418 Rust library tests passed. The Rust and Stage 3 frontends passed
  all 34 tests in `alloc_fip_bounded`, `unboxed_ptr` and `tail_calls`.
  Aggregate ABI tests retain direct constructor calls and additionally
  supply arguments through non-inlined helpers, keeping unspecialized
  entry points observable even when partial evaluation creates scalar
  workers. Their original signature checks remain in place.
* The broader Rust runs still failed 9 of 53 tests in `simplify`, 2 of 23
  in `core_output`, and 3 of 11 in `laws`. The same test names failed on
  the unmodified baseline. The failures include optimizer tick and shape
  expectations, golden dumps and law checking. No expected outputs were
  regenerated.

## Self-hosted compiler

| Path | Previous cost | Change and remaining cost |
| --- | --- | --- |
| Global binding lookup in `Cinch.Infer` | After finding a name's ordinal, a second balanced tree required a branch and pointer chase at each level. The tree contained another internal node per split. | Freeze the binding references in ordinal order in an immutable array once per body context. The second lookup is a bounds-checked array read. Name lookup and local shadowing still run first. |
| Allocation and value checks in `Cinch.ValueRules` | Four declaration searches per definition and additional searches per annotated call. Most declarations contain no applicable hint. | One scan per declaration snapshot builds a sparse table. Check a definition by name and a callee by its dotted suffixes. The prelude's hash map uses an ordered index over hashes, so lookup still involves tree operations. |
| Interface generation in `Cinch.Export` and `Cinch.ExportNominal` | Repeated constructor, annotation and opaque declaration searches for each exported name. Insertion sorting extracted JSON keys repeatedly and copied list prefixes. | Build the indexes once for a batch. Key the rows once and merge-sort in O(r log r) comparisons for r rows. A batch with no safety hints skips the assertion walk. Some smaller incremental row builders still insert individually. |
| Fixed array and record layout | Computing a remainder by subtracting alignment a from offset n took up to floor(n/a) recursive calls. One 64 MiB field could trigger millions of steps. | Use Nat remainder and share alignment rounding in `Cinch.Layout`. Zero and unit alignment bypass division. Work depends on integer width and the number of fields. |

### Invariants

* Registration remains mutable in the sense that it can acquire more names.
  Its temporary trie is separate from the frozen array. Only the references
  are contiguous. The binding payloads and syntax trees are still heap objects.
* Allocation checking and export use the same hint parser. The first matching
  bound wins across qualified spellings, using its declaration ordinal.
  A zero bound alone does not grant the guarantees of `fip` or `no-alloc`.
* The old sort inserted after equal keys while consuming rows from the right.
  Feeding the stable sort reversed rows preserves that order. String sets
  remove duplicates. The opaque index preserves the first declaration and
  the first identity error, including successful lookups before the error.
* The array layout test checks both an interior alignment gap and tail padding,
  without allocating a 64 MiB program value. The wide module test crosses
  the registration threshold and verifies names, facts and local shadowing.

### Backend layout lookup

While a Stage 1 compiler was emitting the original compiler's IR, 379 of
720 sampled thread stacks contained `Cinch.Layout.data-for`. This was a
short interval in worker generation. It does not measure total compilation
time. Looking up the layout of a type traversed the declaration list even
for a miss, including the common case of deciding whether an ordinary word
is a value aggregate. The backend already indexes these declarations by
name. Size and alignment classification and field-path resolution now use
that index. The index is constructed from the tail first, preserving the
first occurrence of each name, and the original list still controls emission
order. A separate benchmark emits LLVM IR for workers taking distinct
nominal types and requires identical output bytes.

### Constructed sum results

This follow-up uses `a860282e` as its baseline. After indexing layouts,
364 of 595 sampled runnable stacks in a worker-generation interval included
`Cinch.RuntimeIr.csr-plan-depth`. The planner checks whether a function can
return a two-constructor sum in registers. Every return path must qualify.
Calls can forward another worker's result through at most four edges.

The original planner evaluated both sides of each branch before merging
their results. A single invalid path could make every sibling irrelevant.
With b branches forwarding to the same worker at each level, a single
request could still visit 1 + b + b² + b³ + b⁴ definitions. It also kept
a list of every forwarded plan and compared them at the end.

The planner now threads the two constructor samples, one agreed plan and a
table of completed calls through the branches. A failed branch or conflicting
plan stops the request. Evidence and dictionary checks run only if the
return paths qualify. Constructor samples still come from the rightmost
occurrence of each name, and final arms are ordered by tag.

The table belongs to a single root request. Each entry is indexed by worker
name and checked against the exact class vector and remaining depth.
`definition-context` derives fresh bounds and rigids for that callee.
The program and target are fixed during a request. Caching by name alone
would let a shorter path incorrectly authorize a longer one. Failed results
need no storage because their first use terminates the search. No shared
mutable state or invalidation across incremental builds is required.

| Input | Planner calls before | After |
| --- | ---: | ---: |
| Eight branches per level, two constructors | 15,374 | 100 |
| Eight branches per level, one constructor | 4,681 | 5 |
| Compiler source, root requests | 25,510 | 25,510 |
| Compiler source, recursive calls | 1,559,608 | 8,358 |
| Compiler source, total | 1,585,118 | 33,868 |

The counts come from temporary entry probes in the LLVM IR for both
boxed and register-returning variants of `csr-plan-depth`, linked at
`-O0`. Grouping by definition object identity, class vector contents and
remaining depth gave 5,547 distinct combinations in the original build.
Of the original recursive calls, 1,548,138 returned no plan. The 97.9%
reduction in planner calls includes both early termination and reuse.
Early termination avoids even the lookup for the skipped branches.

For the whole compiler, use the same Stage 3 base package and the
`stage1/compiler.cinch` bundle from `a860282e` with both optimized Stage 3
executables. Set `BASELINE` to the saved Stage 3 directory. The input
bundle and library object referenced by its configuration must remain
available.

```sh
ulimit -s 262144
CINCH_HEAP_LIMIT=2G "$COMPILER" --emit-ir-only \
  --interfaces "$BASELINE/base.cpk" --objects "$BASELINE/base-objects.json" \
  "$BUNDLE" out.ll
```

All runs emitted identical LLVM IR with SHA-256
`47e5c98ed70beb11fb3f4cc362c52de209bb195d424ea7e8f0537f9b07fa41ed`.
Separate runs with `CINCH_ALLOC_STATS=1` and `CINCH_LEAK_CHECK=1` reported
zero leaks. Cumulative allocation fell from 51.242 GB to 37.038 GB
(27.7%), with 1,204,526,942 allocations instead of 1,675,944,434.
Peak live storage stayed at 748 MB. These measurements cover the full
source-to-IR pipeline and exclude the native link and the bootstrap ladder.

| Uninstrumented run order | Wall before (s) | Wall after (s) | CPU before (s) | CPU after (s) |
| --- | ---: | ---: | ---: | ---: |
| Revised first | 98.291 | 73.226 | 201.129 | 141.668 |
| Original first | 97.036 | 64.386 | 198.334 | 124.537 |

Mean wall time fell from 97.66 to 68.81 seconds, about 30%. With only
two pairs and visible run-to-run variation, the magnitude is approximate.

The generated forwarding modules use two-variant sums. Each branch calls
the same next function with a different argument. The negative case
reaches just one constructor. Vary `--branches` on
`tooling/bench_compiler_scaling.py` to reproduce the scaling test.

| Branches per level | Allocated MB before, eligible | After | Allocated MB before, rejected | After |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 1.553 | 1.558 | 1.594 | 1.593 |
| 2 | 2.261 | 2.007 | 2.090 | 2.040 |
| 4 | 6.569 | 2.974 | 3.674 | 2.970 |
| 8 | 56.033 | 5.042 | 15.330 | 4.958 |
| 12 | 254.347 | 7.210 | 58.116 | 6.954 |
| 16 | 773.721 | 9.622 | 168.809 | 9.117 |

These are cumulative runtime allocations in decimal MB for the whole
emission. With equal-length executable paths, peak live storage was
unchanged at each width. On a single successful path, the table added
4,656 allocated bytes. At each width both compilers emitted identical IR
and reported zero leaks. At eight branches the median wall time over five
alternating runs fell from 171.33 to 27.15 ms for the eligible case and
from 54.71 to 23.36 ms for the rejected case.

The follow-up passed the bootstrap fixed point, smoke tests, interface
self-check and changed-source probe. The Stage 2 and Stage 3 executable
SHA-256 was `8a509f90e8931114a18792b55d489976028614aaa3c06ca739d1db2ad024b20c`.
All 418 Rust library tests passed. Both frontends passed all 39 tests in
`csr`, `alloc_fip_bounded`, `unboxed_ptr` and `tail_calls`. The previous
`csr` signature fixture failed on both self-hosted builds. Its two direct
self calls use tail workers. The fixture retains both paths and now
also checks the named register workers for two nonrecursive producers.
Another test reaches one callee at different depths and checks that
exhausting the budget still prevents a register return. In a separate
differential check, 64 generated modules with nested branches, shared
calls and recursion emitted byte-identical IR.

### Type reduction and runtime representation

This comparison starts at `a00e2446`. The cost of the old type-family
path depended on what was in scope. All 19,099,458 backend calls to
`reduce-types` while emitting the compiler's own IR had an empty family
list and a nonempty promoted-function list. Each request built a fresh
solver store, even when the input needed no normalization. Meanwhile
`value-word-class` checked individual scalar names by stripping the same
refinements for each candidate, even on functions and applied types.

* Each program now prepares a reduction store from the elaboration's
  immutable rules, name index and promoted functions. It starts with no
  solver cells or errors. Bounds, rigids, target size and foreign layouts
  still come from the current runtime context.
* Reduction reports when it skipped normalization. Only then can layout
  classification reuse the input directly. A pass that spent its 64 steps
  may still leave a reducible type, so the existing second layout pass
  remains available. The no-rules, no-promotions path still returns the
  original type.
* Scalar classification unwraps a type once and checks the constructor
  name only for a constructor of kind Type. The complete type remains
  available for foreign ABI and immediate-range checks.
* The normalization precheck used to walk back to the head from each
  nested application to recognize promoted calls. For a spine with n
  arguments this could visit O(n²) nodes. The recursive check now examines
  the head on the innermost application, giving O(n) spine visits.
* Inference and emission share the existing immutable family index.
  Finding an applied family now returns its rule set directly. The old
  lookup walked the rule list for every miss and walked it twice on a hit.
  The prelude hash map uses an ordered index over hashes. The declaration
  list remains the source of equation order and apartness checks. One-off
  callers that have only the list can still use it without building a map.

Temporary counters at call sites in the backend's LLVM IR produced
these counts for the same compiler bundle. Both instrumented modules
were linked at `-O0`. The rows overlap and measure calls. Timings use separate runs.

| Calls from Cinch.RuntimeIr | Before | After |
| --- | ---: | ---: |
| Reduction requests | 19,099,458 | 11,768,186 |
| `refinement-view` | 211,584,306 | 44,663,800 |
| `named` | 131,509,140 | 363,652 |
| Data declaration lookups | 14,951,976 | 14,951,976 |

The drop in `named` counts reflects moving comparisons onto the extracted
name. Scalar names are still compared. The 7,331,272 avoided reduction
requests reflect skipping the redundant layout precheck. The self-host
workload does not measure lookup speed with actual family rules in scope.

An intermediate build introduced 30,734 extra allocations while checking
1,024 functions. The helper wrapping a store update held a second reference
to the input across the call. Its generated uniqueness check therefore
could not reuse the original block. Destructuring the store in the update
function itself restored reuse. The check went from 8,624,083 allocations
to 8,654,817 in the intermediate build and back to 8,624,083 after the fix.

The family workload holds 64 non-inlined functions and eight nested
applications of a box type constant. Only one family is referenced when
rules are present. Use `--families N` on `tooling/bench_compiler_scaling.py`
to compare N families and the no-family control. These are whole-module
timings including the cost of checking the declarations.

| Families | Wall ms before | Wall ms after | CPU ms before | CPU ms after | Allocated MB before | Allocated MB after |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 66.71 | 63.25 | 85.07 | 85.47 | 21.14 | 20.46 |
| 1 | 93.79 | 83.65 | 131.07 | 141.32 | 24.78 | 24.08 |
| 8 | 104.09 | 92.04 | 167.18 | 154.07 | 25.10 | 24.40 |
| 32 | 165.02 | 93.52 | 301.93 | 171.02 | 26.39 | 25.69 |
| 64 | 236.51 | 126.80 | 477.04 | 229.94 | 28.43 | 27.73 |

Times are medians of five alternating runs with optimized Stage 3
executables. Allocation counters and leak checks ran separately. The
largest two workloads improved by 43% and 46% in wall time. Small inputs
gave mixed results. With one family the median CPU time rose by 10 ms.
Across the unrelated 256 to 1,024 function checks and exports, allocation
counts and bytes were identical and wall times varied in both directions.
For example, the 512-function check went from 254 to 328 ms while the
1,024-function check went from 542 to 508 ms.

For the full source-to-IR comparison, use the same command as for
constructed sum results, with the bundle and base package from
`a00e2446`. Both compilers used LLVM 20, four shards, `-O2` and no PGO.
The timer covers the whole self-hosted pipeline through LLVM IR emission,
excluding native compilation and linking.

| Uninstrumented run order | Wall before (s) | Wall after (s) | CPU before (s) | CPU after (s) |
| --- | ---: | ---: | ---: | ---: |
| Revised first | 78.812 | 75.164 | 154.610 | 140.488 |
| Original first | 86.220 | 71.131 | 163.314 | 132.922 |

Mean wall time fell from 82.52 to 73.15 seconds (11.4%) and mean CPU time
fell from 158.96 to 136.71 seconds (14.0%). The two pairs give a rough
estimate. Machine load and the input bundle differ from the earlier
comparison, so compare only within each table. Separate instrumented
runs showed 37.040 GB versus 34.185 GB allocated (7.7% less) and
1,204,594,986 versus 1,160,033,650 allocation requests. Peak live storage
remained about 748 MB and both leak reports were clean. Every full run
emitted identical IR with SHA-256
`d12c65532fb98fb4d29390b50d54dc6293628f8aaefe00f127503bb0fcbaa4b0`.

The bootstrap passed its smoke tests, interface self-check, changed-source
probe and fixed point. Both executables had SHA-256
`b16925ca43ba0977d0720a70a87141cd81781d70fef99e785346a8e738406e30`.
All 418 Rust library tests and 71 targeted Rust integration tests passed.
Both Stage 3 builds passed the same 63 of 71 tests. All tests passed in
`type_data_families`, `repr_classes`, `unboxed_ptr` and `csr`. Seven
existing failures in `wide` cover dictionaries, temporary buffers, tail
returns, foreign exports, conversions, numeric indices and closures.
The existing failure in `opt_elision_and_niche` concerns allocation in a
loop over polymorphic sums and products. No expected output was changed.

The new calling-convention regression test checks a nested family that
selects a nullary family returning I128 and a catch-all equation returning
Bool. It checks both LLVM signatures and runs the result. Across 42
additional generated cases with varying declaration order, family counts
and nesting, both compilers produced identical IR or rejection diagnostics.

### Named value layouts

The input for this comparison is the compiler bundle from `a7c2bce6`.
The previous table used an earlier source snapshot. Temporary probes at
`data-declaration` call sites recorded the caller, result tag and name
bytes. Adjacency below means successive probes on the same thread.
The probes were linked at `-O0` and excluded from timing runs.

| Caller | Declaration found | Missing | Total |
| --- | ---: | ---: | ---: |
| `normalized-layout` | 6,650,222 | 1,401,646 | 8,051,868 |
| `structural-word-class` | 6,031,042 | 2,012 | 6,033,054 |
| All other callers | 808,156 | 63,618 | 871,774 |

Of the 14,956,696 requests, 4,577,772 layout probes were immediately
followed by structural classification looking up the same name.
`String`, `UType` and `Span` account for 46.8% of the layout probes.
A successful lookup still had to inspect the declaration to discover
whether it had a by-value layout. Caching the last declaration would still
require a layout check. The program already has an immutable index shared
by its workers, so it can store the answer directly.

The pass that identified unpacked records now also prepares a size and
alignment map for named `ValueData` records. Only those candidates need
a lookup in the completed declaration index. This preserves first-name
precedence even if an earlier ordinary declaration hides a value record.
Emission still follows the original list. Field paths still resolve full
declarations. The extra space is proportional to the number of distinct
visible value records. The scan now runs to the end even when an unpacked
record appears early.

After the fixed-array and bound or rigid variable cases, an empty map
skips both the type-head walk and the name search. Otherwise only heads
of kind `Type` query the smaller map. This leaves the second normalization
pass intact. Pattern matching borrows the map directly. In the generated
IR the equivalent chain of field projections added two reference-count
increment/decrement pairs on this path.

The new count on this bundle is 6,904,828 full declaration lookups, down
53.8%. Structural and other callers retained the same hit and miss counts.
The type checks on this workload need no named value records. To exercise
both branches, `layout_module` generates 256 records, each with two U64
fields and separate non-inlined producer and consumer functions. Direct
constructor arguments let the optimizer specialize away some of the very
calls being measured. The table counts only the name probes inside
`normalized-layout`. The two indexes answer different questions, so a
former hit on a boxed record becomes a miss in the new index.

| By-value records | Old probes | Old hits | New probes | New hits |
| ---: | ---: | ---: | ---: | ---: |
| 0 | 27,661 | 8,192 | 0 | 0 |
| 1 | 27,628 | 8,184 | 27,628 | 24 |
| 128 | 23,310 | 7,168 | 23,310 | 3,072 |
| 256 | 18,958 | 6,144 | 18,958 | 6,144 |

With any by-value records the number of probes stays the same. The
ordered hash index searches among value records only and a hit reuses
the stored pair. The all-value case pays for a second index as large as
the first one. These counts do not measure hardware cache misses.

The following are medians in milliseconds of 20 alternating pairs per
record mix on the optimized binaries. The first five-sample run suggested
a slowdown with one by-value record (400.49 to 452.68 ms), so the longer
run included the half-value mix as well. Each pair compiles the entire
module, including parsing, checking and lowering. Allocation and leak
measurements run separately.

| By-value records | Wall before | Wall after | CPU before | CPU after | Allocated bytes saved |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 541.98 | 513.82 | 690.55 | 664.37 | 131,024 |
| 1 | 478.51 | 505.33 | 624.72 | 649.39 | 132,632 |
| 128 | 464.48 | 473.09 | 615.49 | 620.83 | 291,824 |
| 256 | 558.55 | 571.53 | 722.56 | 729.57 | 439,296 |

The empty case was 5.2% faster on wall time. One value record was 5.6%
slower. The other mixed and all-value medians rose by 1.9% and 2.3%.
All four workloads allocated less overall. The largest increase in peak
live storage was 20,504 bytes with 256 value records.

A second 20-pair comparison pinned both compilers to one CPU with
`taskset -c 2`. For 0, 1, 128 and 256 value records the median wall
changes were respectively −1.3%, +0.3%, +4.4% and −1.3%. Median CPU
changes were +0.7%, +1.7%, +0.9% and −1.4%. Scheduling and load affect
these short runs. The savings in allocation bytes were identical in both
comparisons. The results support skipping empty maps and leave mixed
programs as a performance concern.

For full LLVM IR emission, both optimized Stage 3 compilers read the
same baseline source, interfaces and object configuration. Native
compilation and linking are excluded. All runs produced IR with SHA-256
`0a3566163924d335b31cd8df90fe664b60027752fabffd427ef68e824c9792b0`.

| Run order | Wall before (s) | Wall after (s) | CPU before (s) | CPU after (s) |
| --- | ---: | ---: | ---: | ---: |
| Revised first | 69.561 | 70.444 | 127.231 | 125.738 |
| Original first | 69.731 | 67.694 | 126.362 | 122.808 |

Mean CPU time fell from 126.80 to 124.27 seconds (2.0%). Wall time
averaged 69.65 versus 69.07 seconds. The wall-time differences went in
opposite directions, so two pairs do not establish a reliable speedup.
Separate runs with allocation counters recorded 1,160,560,507 versus
1,153,910,287 requests and 34,216,105,672 versus 34,109,702,160 bytes.
This saves 106.4 MB of cumulative allocation (0.31%). Peak live storage
was effectively unchanged at 748 MB. Both runs reported zero leaks.

The bootstrap smoke tests, interface self-check and changed-source
probe passed. The Stage 2 and 3 executable SHA-256 was
`0aac4d0405fcd9ead34405c045102fc8d666e91c3fedd7513b49d3cb2d3b52ad`.
The Rust seed passed 418 library and 88 integration tests. Both Stage 3
builds passed the same 80 of 88 integration tests, with the same seven
failures in `wide` and one in `opt_elision_and_niche` described above.
The two additions exercise distinct boxed and by-value calling conventions
for records with identical fields, and a fixed-array return buffer in a
module without named value records. The compilers also agreed on emitted
IR and rejection diagnostics in 42 generated family cases and 48 record
and array cases covering order, alignment and bounds.

### Global identities and wide scalar checks

[Compiler profiling](compiler-profiling.md) describes the two captures on
the 7,061,856-byte source bundle from `a96e3a6e7`. The workload was
`--emit-ir-only` with that build's packed base and object manifest. Stage 1
compiled both source trees with the same provider. The comparison uses the
baseline Stage 2 and the revised Stage 3. Both used four shards, LLVM 20
at `-O2` and no PGO. The revised Stage 2 and Stage 3 executables matched.

The automatic differentiation prepass walks ordinary programs too. It
classified each global use with three predicates that could each decode
the same string. `ad-call` now decodes once and dispatches in both the
prepass and the lowering pass. Exporting a name used to build and reverse
character lists. The exporter now scans byte ranges for the owner and
member, writes each decoded component to one buffer and validates UTF-8
once. An escaped dot stays inside the component. Object admission still
rejects escaped plain bytes such as `$41` even though export accepts them.

The other frequent question was whether a type travels as `i128`. For an
ordinary bare or unary nominal type, the layout lookup can distinguish GC
classes or return a by-value layout, but cannot yield the wide scalar
class. The width test still runs the reducer because a family or promoted
call can reduce to a wide scalar. Borrowed types, singleton types and
representation variables retain the full classification path.

| Inclusive frame | Before, CPU samples | After, CPU samples |
| --- | ---: | ---: |
| `ExportType.export-global` | 996 (6.97%) | 209 (1.48%) |
| `Ad.term-mentions-ad` | 367 (2.57%) | 37 (0.26%) |
| `RuntimeIr.word-class` | 728 (5.09%) | 484 (3.42%) |
| `RuntimeIr.wide-type` | 337 (2.36%) | 61 (0.43%) |
| `RuntimeIr.data-declaration` | 163 (1.14%) | 95 (0.67%) |

The gperftools captures contained 14,292 and 14,148 samples at a
nominal 150 Hz. Rows overlap. The new `nominal-wide-type` helper appears
in 27 samples. Tail calls, inlining and shard placement can change which
frames appear. The recorder from PR #409 estimated 3.39 GB versus 0.29 GB
of allocations on stacks containing `export-global`. Its sampling interval
was 16 MB. Both CPU captures and both allocation captures reproduced the
ordinary compiler's output exactly.

| Ordinary compiler counters | Before | After | Change |
| --- | ---: | ---: | ---: |
| Allocation requests | 1,153,957,078 | 979,826,994 | −15.09% |
| Cumulative bytes | 34,110,885,340 | 30,007,998,636 | −12.03% |
| Peak live bytes | 748,477,963 | 748,477,980 | +17 bytes |

Both instrumented runs reported zero leaks. Four pairs of uninstrumented
runs emitted the same 79,933,854 bytes of LLVM. Execution order was
new/old, old/new, old/new, new/old. Mean wall time fell from 87.27 to
82.84 seconds (5.1%) and mean process CPU time from 158.31 to 148.14
seconds (6.4%). CPU time fell in all four pairs. Wall-time changes were
+0.7%, −11.1%, −6.3% and −3.5%. The second batch ran more slowly for
both builds, so compare within pairs.

In the 16-sample alternating run of `bench_compiler_scaling.py`, every
case used fewer bytes (4.1% to 19.3% less), 13 of 16 had lower median
wall time and 11 had lower median CPU time. The median wall-time change
across workloads was −4.8%. Three wall-time regressions were visible.

| Workload, LLVM emission | Before (ms) | After (ms) | Change |
| --- | ---: | ---: | ---: |
| 1 of 256 records by value | 756.27 | 778.66 | +3.0% |
| 64 workers, no type families | 100.56 | 110.58 | +10.0% |
| 8 branches, ineligible for CSR | 36.51 | 37.97 | +4.0% |

The first two were also slower in a five-sample run. The third changed
direction. Repeated timings varied on the shared host. The builds used
the same shard policy but emitted different numbers of internal function
copies, so the timings include code placement effects. Cache misses were
not measured. All compared output bytes matched and the allocation probes
reported no leaks.

The bootstrap smokes, interface self-check and changed-source probe
passed. The two self-hosted compilers agreed on all 105 test outcomes
across 12 suites, with 91 passes and the same 14 failures in
`primitive_length_identity` (6), `wide` (7) and `opt_elision_and_niche` (1).
The Rust seed passed all 418 library tests and 104 of 105 integration
tests. The `effect_identity` failure at line 135 reproduced on the
original tree. The new identity fixture passed in both frontends. Another
42 generated family cases agreed on diagnostics, exit status and LLVM.

## Rust seed

### Product parameter specialization

Sampling a live Stage 1 build repeatedly found `has_matching_ctor_call`.
In one 120-sample window, 102 instruction pointers were in that function
and 16 in child enumeration. This describes the sampled optimizer interval,
not the fraction of total compile time.

For C candidates and N Core nodes, the earlier pass could visit O(C × N)
nodes and repeat the process for rewrites. The new pass indexes candidates
by global identity, marks matching saturated calls in a single walk, emits
workers in definition order, and rewrites all eligible calls in a second
walk. The same predicate checks arity, tag, field count and layout in both
walks. Traversal includes application heads. Read-only enumeration uses
the existing callback visitor directly. Moving fields avoids deep copies of
nested calls. Worker generation retains its existing cost for binder renaming.

A generated chain of 1,024 single-argument functions destructuring a pair
produced byte-identical LLVM IR before and after the change. Median time
between `optimization.begin` and `optimization.end` fell from 1.705 s to
0.525 s across three runs per binary. The measurements used debug builds,
jemalloc, and `CINCH_TRACE_DRIVER_PHASES=1` on Linux x86-64. Other jobs
shared the machine. Checking and loading the prelude dominate this small
end-to-end workload, so this measurement applies to the optimization phase.

### Staging inputs

A jemalloc cumulative allocation profile of the pinned seed checking
`Cinch.Layout` and its dependencies attributed about 28% of sampled
allocations to stacks containing `fold_constant`. About 25% included
cloning module fixity tables. These categories overlap. Previously the
checker copied its staging configuration for each evaluation, then the
interpreter copied the fixity tables and replay inputs again.

A checker now holds a shared handle to immutable settings and each evaluator
borrows them. Step budgets, generated declarations, captured inputs and
child process cleanup remain per evaluation. With 32 imported modules and
256 closed list literals, median jemalloc allocation requests fell from
10.66 million to 8.98 million over three runs per build. These are allocator
requests, not live bytes, resident memory or measured hardware cache misses.

### Rewrite matching

The Core driver used to construct a set of pattern holes for every rule at
every visited node. A later CPU sample showed both the rule matcher and hash
table allocation in the driving phase. The optimizer now builds one hole set
per rule for the entire program. It keeps rule order, fuel, and the per-match
substitution environment unchanged. Primitive folding also borrows constructor
identities directly from the optimization context.

### Tail calls and representation boundaries

A length-n chain ending at a non-tail callee could require n scans of the
remaining graph. The backend now numbers functions, counts outgoing edges
and propagates removals through reverse edges in O(vertices + edges) time
after graph construction. Unknown tail calls contribute a permanent edge.
Cycles, duplicate edges and callers of cycles have direct regression coverage.

Two assumptions about calling conventions surfaced while testing. A tail
apply stub must decode wide values exactly as the regular apply stub does.
A scalar tail entry cannot also define a function with an aggregate return
buffer. Similarly, a product worker that only records word classes cannot
replace a function with value-layout parameters, fields or results. The
backend now excludes these cases from the respective scalar paths.

## Reproduction

The measurements used Linux x86-64, LLVM 20.1.8 and the repository's
pinned seed and base source revisions. The pinned seed still has the old
worker search. It spent more than nine minutes in optimization before the
first build was stopped. With inlining and argument specialization disabled,
Clang 20 rejected a required tail call in `Cinch.BenchRunner.eval-filter-expr`
at `-O2`. Stage 1 linked at `-O0` with byte-identical input IR. The flags
below affect the seed build of Stage 1 only. Stages 2 and 3 use `-O2`.

```sh
ulimit -s 262144
CINCH_SEED_FLAGS='--no-inline --no-specialise-arguments --opt-level 0' \
  tooling/bootstrap.sh check --no-pgo -j 4
```

The base object root list includes `Data.HashMap.hash-map-is-empty` with
two object classes for the safety table. Rebuild the base artifact if using
one produced without that specialization.

Use two builds with matching target, allocator and optimization settings.
For Stage 2 comparison build the old and new sources with the same Stage 1
binary, base package and compiler flags. Run on an idle host when measuring
timings. The script alternates execution order, records median wall and
child CPU time, and checks allocations and leaks outside the timed runs.
It rejects mismatched packed interface and LLVM IR bytes.

```sh
python3 tooling/bench_compiler_scaling.py old/cinch new/cinch --samples 5
python3 tooling/bench_compiler_scaling.py --write-seed-inputs /tmp/cinch-seed-probes
```

For the compiler-source check, use one fixed baseline bundle for both
binaries. Set `BASELINE` to the original Stage 2 output directory and
`COMPILER` to each executable in turn. Run in separate scratch directories.
For the allocation run set `CINCH_ALLOC_STATS=1` and `CINCH_LEAK_CHECK=1`.

```sh
CINCH_HEAP_LIMIT=2G "$COMPILER" --check --interfaces "$BASELINE/base.cpk" \
  "$BASELINE/compiler.cinch" out
```

With `SEED` set to the absolute path of each Rust compiler, run the following
from the generated directory. Compare emitted IR with `cmp`. The two
`optimization` timestamps in the trace give the duration of that phase.
On Linux with jemalloc, read the first `total` row's `nrequests` column
for the allocator comparison.

```sh
(cd workers && CINCH_TRACE_DRIVER_PHASES=1 "$SEED" emit-ir Main.cinch -o worker.ll)
(cd folds && LD_PRELOAD=libjemalloc.so.2 MALLOC_CONF=stats_print:true "$SEED" check Main.cinch)
```

## Parallel parsing

The previous profile attributed 7.14% of CPU samples to
`Parse.parse-program-with-index-tuned` and 6.86% to its parallel module
worker. Another 3.92% included `Parse.parse-scheme`. These inclusive
shares can overlap. The original implementation
lexed the whole bundle for headers, copied the entire source once per
chunk and lexed each module again. The existing runtime could steal
chunks during the second pass. It could not steal the initial lex or
header scan.

The new path hands individual module candidates to `parMap`. The runtime
publishes ranges on demand when workers are idle. Each worker owns a
source window and scans it once. Header parsing and body parsing share
the same local token list. This keeps mutable byte buffers inside the job.
Spans stay absolute, including byte offsets after multibyte characters.
Only source text extraction translates the span into window coordinates.

A column-one `module ` line only proposes a cut. The lexer must finish
cleanly and layout must close the module before the next keyword. Both
parser passes must consume exactly that module. A worker first resolves
operators against its own header and the supplied interfaces. An ordered
join builds the complete module index and verifies every ordered fixity
table. Explicit fixity declarations, different tables, ambiguous cuts
and errors use the original whole-source path. This preserves diagnostics
and forward imports but can duplicate work on those inputs.

Bundles under 4 KiB bypass the scan. The first implementation in
`e0d6278cb` also split raw lexing for modules over 64 KiB, then joined
the tokens before layout. The declaration benchmark below measures the
subsequent change to process layout and declarations in parallel too.

### Module and lexer benchmark

Run `python3 tooling/bench_compiler_parsing.py --workers 1 2 4 --samples 3`
after bootstrap. The script builds a parser-only executable with the
selected stage and its pinned library. Save a probe with `--save-probe`
and supply it via `--baseline` on the next revision to alternate the
two builds against identical inputs. Use `--source` to replay a saved
bundle. Timed runs disable allocation and leak counters and compare
module names, order and spans. They include process startup, reading the
input, writing a small report and releasing the syntax tree.

Both probes used the same Stage 3 compiler from `16b0e60b4`, the same
library and runtime, and Clang at `-O2`. The table gives median elapsed
seconds. Runs alternated revisions on a host with a four-CPU quota. The
first two inputs have seven samples per configuration. The third has five
and uses the original 7,063,769-byte compiler bundle from that revision.
The last column compares one and four workers on the new parser.

| Parser input | Old 1 | Old 2 | Old 4 | New 1 | New 2 | New 4 | Scaling |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 128 modules, 120 functions each | 2.737 | 2.040 | 2.144 | 1.248 | 0.985 | 0.565 | 2.21× |
| One module, 12,000 functions | 1.287 | 1.354 | 1.228 | 1.287 | 0.911 | 0.672 | 1.92× |
| Compiler, 87 modules | 17.075 | 11.870 | 11.466 | 8.917 | 5.116 | 3.857 | 2.31× |

Separate four-worker runs with runtime allocation and leak counters showed
cumulative parser allocations falling from 6.58 GB to 3.20 GB on the
compiler and from 1.02 GB to 497 MB on the balanced input. The large
single module rose from 453 MB to 459 MB. A diagnostic build logged
`par::stats()` after the runtime's parallel array map. It observed 18
successful steals on the compiler input, 12 on the balanced input and 6
across the 27 lexical windows of the single module. Counts depend on
scheduling and include nested jobs.

For a separate end-to-end check, the old and new Stage 3 executables
compiled the same original bundle with `--emit-ir-only`, the same base
interfaces and four workers. LLVM IR matched byte for byte. Cumulative
allocations fell from 30.02 GB to 26.65 GB, with zero leaked blocks.
Peak live memory remained about 749 MB. The parser timings above exclude
type checking, lowering and code generation. They do not predict scaling
of the full compilation or of hosts with more than four cores.

### Work stealing within a module

For modules larger than 64 KiB, the parser proposes cuts before words at
column three. It looks for the first cut after 8 KiB and subsequent cuts
after 32 KiB. Parsing the first window establishes the module name, imports
and provisional operator scope. A nested `parMap` gives each remaining
window to the same worker pool for lexing, layout and declaration parsing.
Each worker can release its tokens when it finishes. The join builds the
declaration spine in source order without concatenating token streams.

A cut must pass three checks.

1. The lexer finishes outside a comment, literal or primitive fragment.
   The preview of the next word supplies the exact byte range for virtual
   delimiters and rules out `in`, which has special layout behavior.
2. The normal indentation rules insert a virtual semicolon with only
   the implicit module block left on the stack. No opener can be pending
   and no attribute can be waiting for its target.
3. The worker consumes its entire group. Only declarations known to leave
   the header unchanged are accepted. A late import, export, operator
   declaration or recovery node triggers whole-module parsing. The original
   parallel lexer remains available on that path.

The initial source scan, the first window, final assembly and fixity
validation still impose serial work. One long declaration cannot be split
by this scheme. Speculation can duplicate work when a later window fails.

#### Declaration benchmark

The baseline is `e0d6278cb`, which already parallelized lexing. Both
parser probes were built with its Stage 3 compiler, pinned runtime and
Clang at `-O2`. The table shows median elapsed seconds on a four-CPU
quota. Each worker count had 21 paired trials for the single module
and five for each other input. The compiler input is the 7,074,218-byte
bundle from that revision. The last column compares one and four workers
on the new parser.

| Parser input | Old 1 | Old 2 | Old 4 | New 1 | New 2 | New 4 | Scaling |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| One module, 12,000 functions | 1.087 | 0.849 | 0.668 | 1.217 | 0.779 | 0.492 | 2.47× |
| 128 modules, 120 functions each | 1.166 | 0.779 | 0.432 | 1.131 | 0.814 | 0.424 | 2.66× |
| Compiler, 87 modules | 8.539 | 5.086 | 3.465 | 8.125 | 5.032 | 3.302 | 2.46× |

For the single module, the new parser finished sooner in 18 of 21 pairs
at four workers and 13 of 21 at two. Its one-worker median regressed
by 12%, and it won only 5 of those 21 pairs. On four workers the median
fell by 26%. The balanced modules were individually below the size
threshold. Their two-worker median rose by 4.5%. Differences of a few
percent on these short runs should be interpreted cautiously.

Separate instrumented runs at four workers recorded six steals across
27 declaration jobs for the single module. Peak live parser memory on
that input fell from 52.6 MB to 25.6 MB. Cumulative allocations remained
about 459 MB. On the compiler bundle, peak live parser memory fell from
148 MB to 126 MB and cumulative allocations increased by about 5 MB
out of 3.20 GB. The counts depend on scheduling.

### Removing redundant parser passes

The initial scan now records module boundaries and candidate declaration
cuts together. Each worker builds its windows backwards from those cuts,
attaching the next word's span while constructing the job list in source
order. This removes a second byte scan of large modules.

Layout emits a reversed token list. The parser checks its closing suffix
and validates brace depth and fixity keywords as it restores source order.
The same keyword predicate drives declaration parsing. Any fixity keyword
forces whole-source parsing, including in quoted syntax. An accepted
window therefore cannot contribute a fixity conflict or ownership error.
The fallback still checks both, and the join still checks imported
operator tables. Workers check for recovery nodes while checking whether
declarations can affect the header.

The larger cost was inside the lexer. It built a list of characters for
each identifier and operator, reversed it and encoded it again. It now
copies the spelling from the source range. Identifier scanning advances
one column per ASCII byte, preserves the previous character for signed
literals and looks ahead only at a dash or bang. UTF-8 decoding resumes
at the first byte outside the run.

Across ten single-worker runs of the 12,000-function input, the inclusive
share of CPU samples in `lex-word` fell from 32.8% to 13.0%. The runtime
release walk went from 40.0% to 35.5%. The samples overlap. These separate
gperftools runs used frame pointers and an 800 Hz sampling frequency
(3,611 samples before, 2,628 after).

#### Paired timings

All probes used the same Stage 3 compiler from `8e8940069`, pinned library
and Clang at `-O2`. The table compares that revision with the changes above.
The host had a four-CPU quota. Times are median seconds, including process
startup, input, module span reporting and teardown. Probe order rotated
between trials and worker order alternated. Each run checked module names,
order and spans.

| Input | Trials per cell | Old 1 | Old 2 | Old 4 | New 1 | New 2 | New 4 | 1→4 speedup, old → new |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 12,000 functions in one module | 21 | 1.036 | 0.691 | 0.439 | 0.703 | 0.468 | 0.309 | 2.36× → 2.28× |
| 128 modules of 120 functions | 7 | 0.880 | 0.574 | 0.375 | 0.678 | 0.439 | 0.325 | 2.35× → 2.09× |
| Compiler, 87 modules | 5 | 6.319 | 4.378 | 2.431 | 3.867 | 2.595 | 1.609 | 2.60× → 2.40× |

For the single module we also included `e0d6278cb`, before declaration
jobs, in the same trials. Its medians were 0.916, 0.837 and 0.530 seconds
(1.73×). At one worker the new parser beat that version in 20 of 21 pairs
and the declaration version in all 21. At four workers it beat them in
21 and 19 pairs respectively.

The compiler input was the frozen 7,081,470-byte bundle from `8e8940069`.
All five pairs improved at every worker count. Across all three inputs
one worker improved more than four, so the four-worker speedup relative
to one worker fell compared with the declaration version. These results
do not establish near-linear scaling or performance beyond four CPUs.

In a separate 13-pair check on the single module, median process CPU time
divided by elapsed time at four workers was 3.03 before and 3.04 after.
The new parser used 0.663 CPU seconds at one worker and 0.817 at four.
The remaining gap includes both time with idle cores and extra CPU work.
These process totals include setup and teardown. They cannot isolate
scheduler overhead from memory contention or serial parsing.

Separate four-worker runs with counters enabled recorded six steals across
27 jobs for the single module. Cumulative allocations fell from 459 MB to
291 MB for that input and from 3.21 GB to 1.73 GB for the compiler bundle.
Peak live memory changed little, staying near 26 MB and 126 MB respectively.

For an end-to-end check, the old and new Stage 3 compilers emitted identical
LLVM IR for the frozen compiler bundle at four workers. With allocation
and leak counters enabled, cumulative allocation fell from 26.80 GB to
24.46 GB. Peak live memory remained 751 MB and both runs reported zero leaks.

### Reference counting and serial work

The release walk used to spread each pointer mask into two-bit scan codes
and then search those codes. A shaped block always uses the same code for
all counted fields. Fixed blocks with inline masks have at most one
counted field. The runtime now stores one mask and its common code,
covering up to 64 fields before using the wide path. This preserves the
order of destruction, closure fill bounds, pointer tags and the atomic
protocol for shared blocks. On Linux, workers now look up their heap
directly through thread-local storage. The linker can turn that into a
direct load. Other platforms retain the previous main-thread fast path.

Before publishing jobs, the parser searches eight bytes at a time for
CR or LF using a little-endian word. Only the earliest match matters.
The scalar tail handles short reads. The first declaration window still
targets 8 KiB. Subsequent windows target 16 KiB, down from 32 KiB.

A 2 KiB first window cut through imports and exports on large compiler
modules. That can invalidate speculative parses and force a retry. The
following four runs on the same compiler input isolate the two settings.
They measured cumulative parser allocations with counters enabled.

| Initial window | Subsequent windows | Allocated |
| ---: | ---: | ---: |
| 2 KiB | 16 KiB | 2.680 GB |
| 2 KiB | 32 KiB | 2.679 GB |
| 8 KiB | 16 KiB | 1.732 GB |
| 8 KiB | 32 KiB | 1.731 GB |

#### Measuring parse time separately

Run `python3 tooling/bench_compiler_parsing.py --phase-times --workers 1 2 4`.
The two monotonic samples bracket `parse-program` with the input already
loaded and the AST still live. The process wall and CPU columns include
startup, input, reporting and teardown. CPU time sums across all threads.
An older saved probe has no parse timestamp, so its parse column is blank.

The baseline was `8b3092559`. Both versions used the same timed driver,
the same baseline Stage 3 compiler and base object, and the respective
release runtimes. The compiler source was a fixed 7,081,470-byte bundle.
Tests alternated worker counts and probe order on a four-CPU quota. Cells
report median seconds. Speedup divides the one-worker median by the
four-worker median.

| Parse only | Pairs | Old 1 | Old 2 | Old 4 | New 1 | New 2 | New 4 | 1→4 speedup, old → new |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 12,000 functions in one module | 21 | 0.673 | 0.425 | 0.233 | 0.564 | 0.384 | 0.221 | 2.89× → 2.56× |
| 128 modules of 120 functions | 11 | 0.646 | 0.411 | 0.242 | 0.665 | 0.420 | 0.232 | 2.67× → 2.87× |
| Compiler, 87 modules | 7 | 3.715 | 2.392 | 1.341 | 3.234 | 2.116 | 1.230 | 2.77× → 2.63× |

The four-worker median fell on every input. The one-worker improvement
was larger on the compiler and the large module, reducing their scaling
ratios. On the balanced modules, one worker took 2.9% longer in this run.
A follow-up fixed both probes to the same CPU for each pair, with ten
pairs on each of five available logical CPUs. The one-worker medians were
0.729 seconds before and 0.716 after, with 25 wins each. The small
one-worker difference on this input was inconclusive.

#### Rebuilt toolchain

Refreshing both bootstrap pins also rebuilds the base library. A second
set of trials used each revision's own Stage 3 compiler, library and
runtime. This measures the combined effect. Compare within each pair of
columns because timing varied between runs.

| Parse only | Pairs | Old 1 | Old 2 | Old 4 | New 1 | New 2 | New 4 | 1→4 speedup, old → new |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 12,000 functions in one module | 11 | 0.610 | 0.406 | 0.253 | 0.560 | 0.396 | 0.219 | 2.41× → 2.56× |
| 128 modules of 120 functions | 7 | 0.731 | 0.513 | 0.343 | 0.738 | 0.474 | 0.310 | 2.13× → 2.38× |
| Compiler, 87 modules | 5 | 3.885 | 2.391 | 1.395 | 3.559 | 2.301 | 1.278 | 2.78× → 2.78× |

The compiler bundle improved in all five pairs at four workers and
only two of five at one. Treat the single-worker median cautiously.
For the full process on that input, median wall time went from 4.266
to 3.824 seconds with one worker and 1.674 to 1.581 with four.

Both Stage 3 compilers emitted identical LLVM IR with the same frozen
input, interfaces and object configuration. Both reported zero leaks,
24.45 GB of cumulative allocations and 750 MB peak live memory. These
are allocation counters across the compile, separate from the parser
timings.

#### What remains serial

The large single module produced 53 declaration jobs, up from 27. In
13 separate paired runs, a wrapper timed the declaration `parMap`
inside the main call. At four workers the median time before it fell
from 12.64 to 10.76 ms, time inside fell from 214.90 to 203.24 ms, and
time after it fell from 35.56 to 32.41 ms. The latter includes assembly,
reporting and tree release. Each interval has its own median.

In the main timing runs, median CPU time divided by wall time at four
workers rose from 2.97 to 3.18 on that input. Four workers still consumed
0.812 CPU seconds versus 0.603 for one worker across the whole process.
More workers staying busy does not guarantee proportional speedup.

Across ten paired single-worker gperftools runs with frame pointers,
`release_graph` appeared in 598 of 1,601 samples before (37.35%) and 497
of 1,517 after (32.76%). This is an inclusive CPU share. It includes
releases inside the worker, so it cannot be treated as a serial fraction.
A separate experiment batching cross-thread frees provided no consistent
benefit and was discarded.

## Remaining costs

The native reference-count release walk still appears in 22.61% of CPU
samples across many different callers.

The sum planner still starts a fresh request at each consumer. This
avoids retaining plans across workers. The table uses an ordered index over
hashes and a linear scan of the successful specializations of one name.
Inputs with many different class vectors for the same worker merit separate
measurement before changing that representation.

After sharing reduction state, 289 of 1,731 runnable stacks containing
a runtime IR frame had `data-declaration` as the innermost Cinch frame.
With the sparse layout index this was 307 of 3,801. These were separate
Stage 1 runs at `-O0` with different levels of contention. Their overall
sample counts were 6,023 and 10,528. These counts include time in native
callees. Use the matched optimized runs above for timing comparisons.

The structural lookup remains frequent. It found
a declaration in 6,031,042 of 6,033,054 calls. Of those hits, 1,074,830
were for String, 1,062,048 for List and 872,104 for UType. Possible costs
include computing the string hash, following the balanced tree over
hashes, constructing the result option and inspecting the layout. Class
selection for polymorphic niches depends on the argument representations,
so a final class cached solely by name would be unsound.

Another candidate is temporary vectors in mutable Core visitors. To isolate
locality from algorithmic effects, compare hardware cache misses and
instructions for the binding change alone on a host with performance
counters available.
