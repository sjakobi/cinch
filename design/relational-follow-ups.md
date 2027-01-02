# Recursive rules and indexed lookups after #428

[Relational IR design](typed-relational-ir.md) · [Datalog corpus](../seed/tests/cinch/cinch_datalog) · [Integration tests](../seed/tests/cinch_datalog.rs)

The short revisions below identify the local snapshots used for measurement before integration with #429. The integrated compiler calls the private `prim/rel` operations and keeps the public `[indexed]` editor badge. The measurements compare the same standard library on both sides.

## Which rules can grow safely?

Suppose `present rows = q/any? rows`. A rule that inserts `1` when `not (present entries)` holds starts by inserting `1` into an empty table. The insertion invalidates its own premise. An insertion-only solver keeps the unsupported row and can incorrectly report convergence on the next pass.

The compiler now checks the direction in which a read affects the result. The following examples assume the rule writes to `entries`.

| Rule expression | Decision | Reason |
| --- | --- | --- |
| `if present entries then [1] else []` | Accept | More rows can make the condition true and preserve prior contributions. |
| `if not (present entries) then [1] else []` | Reject | More rows can invalidate the only contribution. |
| `let found = q/any? entries in if not found then [1] else []` | Reject | The use of `found` reverses the direction of the initializer. |
| `if q/any? entries then [] else [1]` | Reject | Only the false arm contributes. |
| `if not (not (q/any? entries)) then [1] else []` | Accept | Two reversals restore the direction of existence. |
| `if q/any? entries then [1] else [2]` | Reject | The rule could withdraw `2`. |
| `if q/none? lower then [1] else []` | Accept | The lower stratum finishes before this rule runs. |

[Elaboration](../compiler/cinch/rel/elaborate.cinch) retains the defining expression of a local and the formal argument positions of a helper. [Stratification](../compiler/cinch/rel/stratify.cinch) discovers reachable first-order helpers by qualified definition and arity. Starting from empty summaries, it adds facts until stable. Each fact pairs a captured read or a formal position with its direction. A diagnostic path supplies a witness for the fact. Including path text in equality would let recursion generate arbitrarily many facts.

A strict argument still contributes an ordering dependency when the callee ignores its value. Unknown direction, including selection by an arbitrary case expression, requires a completed input. First-row and counting operations retain that requirement through negation. The check is conservative when both conditional arms may contribute. It does not prove equivalence of arbitrary scalar expressions or infer the behavior of arbitrary higher-order functions.

The [Rust checker](../seed/src/rel_engine.rs) and Stage 3 tests exercise both `E-META-STRATIFY` and `E-QUERY-STRATIFY`. The [mutual recursion test](../seed/tests/cinch/cinch_datalog/absence_recursive.cinch) swaps two formals on a back edge. A single pass would miss the dangerous argument. The [capture test](../seed/tests/cinch/cinch_datalog/absence_capture.cinch) reads the table from the helper's defining scope.

## What happens when evaluation stops early?

The expression evaluator records the first failure with its operation and span. Guards, local bindings, recursive demands, tracked rows and legacy facts carry that state to the point where a result would become visible. A failed evaluation cannot publish a table constant or derivation. A guard returning false, an empty table and a successful unit result are ordinary values.

The [low-budget test](../tooling/test_relational_fuel.py) rebuilds a private compiler with the expression and fact limits set to 24. It expects `E-META-FUEL` and no emitted IR for a guard that would contribute no rows, a recursive demand and a fact field. A unit-valued program succeeds. The unbounded table grows past the separate 128-round limit and produces `E-META-CONVERGENCE`. Production limits are unchanged.

## When may a probe return early?

The [planner](../compiler/cinch/rel/physical.cinch) requires a static table, declared key fields in the requested order, a supported equality operation and evidence for the projection. An implicit sequencing operation has its own IR reference. A local parameter called `pure` may change the result. An imported function renamed to `pure` may discard the row. Both calls must run. A guard that rejects the first candidate must let the next candidate through.

The [paired programs](../seed/tests/cinch/cinch_datalog/probe_equivalence.cinch) force a scan by passing the table as an argument. They check order, multiplicity, empty input, computed projections, a rejected first candidate and both pair orders. The tests inspect calls in the emitted functions, including the number of calls to the key producer. The [collision workload](../seed/tests/cinch/cinch_datalog/first_and_membership.cinch) also compares first and membership with scans.

The [editor test](../tooling/tests/test_stage3_lsp.rs) runs `meta stats --explain-plan` on the same module and checks the exact explanation for both a fused pair probe and a table parameter. Clients can use `kind` and `reason`. The badge reads `[indexed]`. Candidate equality checks and collision chains make a constant-time promise misleading.

## Where did solver time go?

[The profiler](../tooling/bench_relational_demands.py) instruments a private link of the compiler's retained LLVM. It counts calls to the interner, entries on the new-slot path, complete demand sweeps and new derivations. Thread CPU clocks measure time inside the interner and the enclosing solver. Timings include instrumentation. Each compiled program runs and checks its final row count with leak checking enabled.

Each root requests one chain per key. A chain of depth `d` visits `d + 1` calls. The outer rule evaluates once for growth and once for stability, with a fresh memo each time. The table counts distinct registrations summed over both solves. Each case took two demand sweeps, had as many repeat visits as distinct registrations and recorded one provenance entry per key.

| Depth | Keys | Registrations | Interner CPU, list → keyed (ms) | Solver CPU, list → keyed (ms) |
| ---: | ---: | ---: | ---: | ---: |
| 2 | 1 | 8 | 0.009 → 0.021 | 0.20 → 0.21 |
| 2 | 4 | 26 | 0.042 → 0.058 | 0.53 → 0.50 |
| 2 | 16 | 98 | 0.459 → 0.206 | 1.84 → 1.58 |
| 8 | 1 | 20 | 0.027 → 0.046 | 0.31 → 0.34 |
| 8 | 4 | 74 | 0.253 → 0.276 | 1.07 → 1.82 |
| 8 | 16 | 290 | 3.370 → 0.688 | 7.20 → 4.04 |
| 24 | 1 | 52 | 0.122 → 0.139 | 0.71 → 0.79 |
| 24 | 4 | 202 | 1.804 → 0.808 | 4.18 → 3.93 |
| 24 | 16 | 802 | 24.174 → 2.128 | 37.01 → 10.46 |

At depth 24 with 16 keys, interning accounted for 65% of measured solver CPU. [The new interner](../compiler/cinch/meta/demands.cinch) indexes common scalar arguments, then checks the defining module, name and ordered argument tuple structurally within each bucket. The [delimiter collision test](../seed/tests/cinch/cinch_datalog/query_argument_identity.cinch) forces distinct calls into one bucket. Structured arguments alone can still produce long buckets. A separate count assigns dense slots. Prepending visits and reversing the snapshot at the start of a round preserves discovery order independently of hash layout.

Small solves sometimes became slower. These are single instrumented measurements on Linux x86-64 during other work. The measurements support the change on larger scalar workloads and do not establish a general speedup.

## What do first and membership each cost?

[The full measurements](relational-probes.csv) include compilation and linking time, per-process CPU, peak RSS, heap allocation, peak live bytes and the size of the encoded index alone. Each program checks the exact hit count. The [harness](../tooling/bench_relational_probes.py) checks the selected LLVM calls, the presence of the index and a separate leak-checked execution. The measurements used the per-module self-hosted compiler during development and Clang at `-O2` for the generated programs. Other builds were active, so prefer the CPU measurements to elapsed time.

Each cell below gives median **process CPU milliseconds per 20,000 lookups** over five runs. First-scan passes the table as an argument. First-all produces all indexed matches before taking the first. First-fused projects the first matching row directly. Membership tests a table of integers. Uniform cycles through a range with 80% hits, miss has no hits, hot repeats the last stored key, and collide alternates the last hit with a miss among keys sharing an initial bucket.

| Rows | Workload | First-scan | First-all | First-fused | Member scan | Member index |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 16 | uniform | 16.43 | 9.12 | 3.29 | 5.57 | 3.04 |
| 16 | miss | 15.23 | 4.16 | 2.38 | 8.69 | 1.07 |
| 16 | hot | 13.63 | 6.21 | 3.48 | 14.72 | 3.44 |
| 16 | collide | 18.00 | 5.59 | 6.56 | 9.12 | 3.67 |
| 128 | uniform | 104.61 | 5.37 | 5.31 | 38.29 | 1.49 |
| 128 | miss | 109.55 | 5.45 | 2.42 | 58.74 | 1.29 |
| 128 | hot | 94.89 | 6.54 | 5.89 | 56.22 | 4.94 |
| 128 | collide | 132.41 | 14.03 | 36.07 | 61.72 | 8.14 |

For 128 rows and uniform keys, first-scan allocated 109,986,592 bytes. First-all used 4,162,688 bytes and first-fused used 1,154,688. Membership went from 24,706,592 to 1,154,688 bytes. Both indexed operations beat the corresponding scans on all eight workloads. Fusion reduced allocation even when first-all ran faster on the collision workloads. Keep the equality checks and the scan fallback. These measurements do not support a universal choice of plan for every key distribution.

## What changed in index compilation?

The original compiler built a 4,624-byte index for a 128-row table, converted it into 4,624 integer expressions and checked a call to `from-u8s`. Runtime IR generation reconstructed the same buffer. The original matrix measured 93.9 frontend CPU seconds for indexed first-row lookup and 8.3 for a scan. An earlier private Base64 experiment isolated that cost by producing identical LLVM in 6.89 seconds. That experiment recognized a call to an ordinary library function and required a decoder.

The [relational emitter](../compiler/cinch/rel/engine.cinch) now creates one internal `ELitBytes` node per finished index. The checker gives it type `Bytes` and Core carries it as `CBytes`. [Immutable storage](../compiler/cinch/binary.cinch) lets compiler workers share the contents safely. The stage evaluator makes a private mutable copy. Equality compares bytes directly. Text formats that need to preserve the value use hexadecimal encoding, including the serialized Core body. No new source syntax or library dependency is required. User-written byte lists still undergo ordinary checking.

[Runtime IR](../compiler/cinch/runtime-ir/alloc.cinch) emits the same immortal read-only object as before. The program performs no decoding or index construction at startup. The Rust seed lowers its generated literal to the existing `ConstBytes` node.

### Which buffers may live in read-only storage?

A constant initializer tells us what the bytes contain when the program creates a buffer. It says nothing about who can write to it later. Two evaluations of `bytes/from-u8s [97]` must produce independent buffers. Two names for one of those buffers must observe the same edits. This also applies to a list literal typed as `Bytes` and to a buffer nested inside a record or array.

The compiler can store the initial bytes in a private constant and copy them with `cinch_bytes_from_data` on each evaluation. The surrounding aggregate then contains a runtime value. The [mutation tests](../seed/tests/cinch/safe_bytes/fresh_bytes_from_constant_lists.cinch) check both sharing and independence.

For an index, [`prim/rel`](../packages/stdlib/prim/rel.cinch) keeps the table constructors private. Clients can project the rows and probe the index without obtaining its backing buffer. Trying to [extract and edit that buffer](../seed/tests/cinch/cinch_datalog/sealed_index_bytes.cinch) fails during name resolution, even if the eventual write would occur in another function.

As a backstop, the self-hosted compiler rejects an immortal result from a folded mutable constructor and a known static destination at a byte write. For `copy-range`, only the destination needs this check. A zero-length copy can return without touching its destination, so a successful copy alone cannot prove writability.

### What can a write through an opaque pointer prove?

A scalar store that returns normally establishes that its destination was a writable heap buffer. The buffer keeps that storage kind for its lifetime, even as the reference count changes. The [self-hosted backend](../compiler/cinch/runtime-ir/prim.cinch) remembers the evidence for the exact SSA operand in that basic block. It also knows the results of `bytes/new`, the private copy of a constant initializer and `bytesEnsureUnique` are writable. A private worker then skips the storage-kind check while keeping bounds, byte range and ownership handling intact.

In the [regression test](../seed/tests/cinch/safe_bytes/writable_storage_evidence.cinch), the writes to `a, a, b, a` need checks on the first `a` and the first `b`. Neither tells us whether the arguments alias. At a control-flow join the compiler forgets the evidence, because an arm that skipped the first write may reach the second. A callee with an opaque parameter still needs its own check. An opaque read-only destination retains the runtime's `ReadOnly` fault.

On x86-64, Clang 20.1.8 at `-O2` retained these numbers of write-side storage-kind checks in the fixture, comparing the previous compiler (`33974c5a7`) with block-local evidence. These are counts in optimized LLVM IR. They do not measure elapsed time.

| Stores | Before | With evidence |
| --- | ---: | ---: |
| Two writes to the same fresh allocation | 2 | 0 |
| Four writes through two opaque arguments | 4 | 2 |
| One conditional write followed by an unconditional write | 2 | 2 |

**Writability and uniqueness answer different questions.** `bytes/set` returns `Unit` and other names for the buffer observe the write. Detaching a local copy would lose the edit. Changing the backing in place could invalidate immutable views of mapped package data. [`with-mut`](../packages/stdlib/data/mutable/bytes.cinch) has a different contract. It returns the resulting buffer, so it can reuse unique heap storage or copy shared or read-only storage once on entry. The [snapshot test](../seed/tests/cinch/safe_bytes/writable_storage_snapshot.cinch) checks that the original still contains its old bytes after two edits to the copy.

[Lean arrays](https://lean-lang.org/doc/reference/latest/Basic-Types/Arrays/) likewise return an updated value, and [Rust’s `Cow::to_mut`](https://doc.rust-lang.org/std/borrow/enum.Cow.html#method.to_mut) updates a handle through an exclusive reference.

### When can we skip the initial copy?

[Go’s escape analysis](https://go.dev/src/cmd/compile/internal/escape/escape.go#L362) lets a conversion from a string to a byte slice share storage when the result cannot be mutated. Cinch's [escape analysis](../compiler/cinch/runtime-ir/bytes-readers.cinch) checks the uses of a buffer in the residual Core that the backend is about to lower. It follows direct aliases by binder identity, including through nested scopes. Every branch must be safe.

A fully applied byte read consumes its argument without retaining it or exposing its address. This covers length, indexing, fixed-width loads, content comparison and the source of a range copy. Each argument is checked independently. In `bytes/copy-range b b 0 1 1`, the destination still requires a private buffer. Returning the buffer, putting it in an aggregate, capturing it, using it in a partial application or passing it to an unknown function also keeps the copy. A function can write through a borrowed argument even when its effect row is empty.

The [tests](../seed/tests/cinch/safe_bytes/constant_bytes_escape.cinch) exercise two ways to share storage.

* A constant `bytes/from-u8s` initializer or a list literal typed as `Bytes` can use the same immutable data-section layout as an index. A literal passed directly to a known reader needs no further analysis.
* For a local `to-bytes` binding the compiler checks the library's string layout, evaluates the string once and retains its backing before releasing the wrapper. Even a temporary string stays valid through the last read. A write through an alias still requires a copy, so the string cannot change.

On x86-64, compiling the same fixture against the same library with Clang 20.1.8 at `-O2` reduced calls to `cinch_bytes_from_data` from nine to four and calls to `data/string.to-bytes` from three to one compared with `757d6b239`. The runtime allocation counter fell from 29 blocks to 20. The remaining copies include the destination of an overlapping copy, a returned buffer and a string conversion passed to a mutator.

### What if the read is inside another function?

For each visible function, the compiler records which `Bytes` parameters it can pass [shared storage](../compiler/cinch/runtime-ir/bytes-escape.cinch). Take `edit target src`, which writes to `target` and reads `src`. The caller can share the second buffer. In `edit b b` the first argument still forces a copy, and both arguments must see the edit.

The analysis starts with every plain byte parameter as a possible reader. It checks every clause against the current summaries and removes permissions for writes, escapes and calls to unproved parameters. It repeats until no permissions change. This computes a greatest fixed point. Each changed round removes at least one permission, so the analysis needs no recursion limit. A recursive loop that only reads keeps its permission. If the loop swaps its arguments before eventually writing to the first, both lose permission.

Only saturated direct calls can use these summaries. Local lowering disables them. Module lowering keeps them within the defining module. Whole-program lowering can also use visible bodies in other modules. An imported signature, a callback type or a partial application supplies no evidence. The [worker cache](../compiler/cinch/runtime-ir/post-pass.cinch) compares the summaries before reusing code, so changing a helper from a reader to a writer invalidates callers.

The [interprocedural fixture](../seed/tests/cinch/safe_bytes/interprocedural_bytes.cinch) keeps the helpers out of line. Compared with the local analysis in `72930e18f`, the same x86-64 build at `-O2` removed three calls to `cinch_bytes_from_data` and one call to `data/string.to-bytes`. Runtime allocations fell from 29 blocks to 25. The two arguments of the recursive swapping helper still require separate copies.

There is no runtime ownership test, pointer-identity assumption or new public way to extract string storage. The [copy-on-write fixture](../seed/tests/cinch/cow_sequences/run_mut_and_bytes_with_mut_are_pure_and_leak_free.cinch) separately checks that editing a shared snapshot preserves its predecessor and returns the previous byte.

[Compiling Cinch Datalog into native compiler analyses](compiled-relational-analyses.md) proposes generating these summaries from rules and compares three native execution plans.

### How the planner and encoder preserve meaning

A request names a table and a key. The planner distinguishes a whole row from a field and retains the owner and both field names in projection order for pairs. An empty field name no longer stands for membership. The seed also keeps pairs structured through planning. Both compilers require evidence for the hash function from the declared type. The [alias test](../seed/tests/cinch/cinch_datalog/unspecialized_key.cinch) checks that the planner falls back to a scan for both an empty table and a populated one when it cannot resolve the alias. The existing library ABI still accepts textual labels.

The [encoder](../compiler/cinch/rel/index.cinch) used to search the growing list of hash groups for each input row. With distinct hashes, that required quadratic comparisons. It now writes into the final open-addressed bucket array in two passes.

1. Hash each row once. Probe for an empty slot or the same full hash, count the rows for that slot and keep its location in four scratch bytes per row.
2. Visit rows in source order. On the first visit to a slot, reserve a contiguous range using its count. Append each row ID to the next position in that range.

The 16-byte XIDT header, 16-byte buckets and four-byte row IDs keep their little-endian layout. First-seen groups retain their original order even when probing wraps around. A hash match only selects candidates. The query checks actual equality before returning rows. Missing evidence, an unsupported key or an unrepresentable capacity leaves the scan available.

Construction takes expected linear time for well-distributed hashes and one key extraction per row. Distinct hashes with the same initial bucket can still force quadratic probing. The compiler also checks and emits the table rows themselves. The size sweep below measures that work together with the index.

### What still cost memory after removing the byte lists?

At 1,024 rows, both first-row plans peaked near 1.4 GiB even with native constants. A separate program with the same table and an unused result still reached 1,360 MiB. Two changes address different causes of work shared by scans and indexes.

**First discovery.** The [provenance recorder](../compiler/cinch/rel/provenance.cinch) used to reconstruct and search all previous rows to decide if an insertion succeeded. It then searched and appended to two lists. The table now reports whether it inserted a row. Facts have an index by value within a table and a second index by ID. When a diagnostic needs a witness, the compiler follows only the necessary premises and sorts their IDs in discovery order. The first derivation still wins.

Rows, keyed conflicts, derivations and recursive demands now use [structural buckets](../compiler/cinch/meta/types.cinch). A bucket narrows the search. Equality of the underlying values decides every hit. Records use canonical field order, and equal `Int` and `Nat` values share a bucket. The [demand test](../seed/tests/cinch/cinch_datalog/query_argument_identity.cinch) covers both ambiguous printed argument tuples and opposite signs with the same hash. A missing qualified table cannot borrow rows from a populated [namesake](../seed/tests/cinch/cinch_datalog/imported_relations.cinch).

At 1,024 rows the compiler's allocation counter fell from 314.6 million to 307.2 million blocks. Peak live bytes stayed at 1,382,845,419. That result ruled out provenance as the cause of the peak in this example.

**Constructor lowering.** With a 1,250 MiB heap cap, the allocation that exhausted the heap came from a column copy in [ANF lowering](../compiler/cinch/anf/lower.cinch). Descending a long chain of nested two-argument constructors kept previous builders live. A write to a shared buffer had to copy it. The compiler now saves only the parent node's metadata and first child ID when it descends the second child. It emits the parents in reverse stack order. This preserves post-order IDs, argument order, spans and effect flags without recognizing a particular list constructor by name.

### Measurements

**At 128 rows, indexed first-row compilation used 92.2% less CPU and 92.3% less peak memory.** With native constants and the two-pass encoder, frontend CPU fell from 90.12 to 8.50 seconds. The final compiler took 6.99 seconds. The new indexed and scan programs took about the same resources to compile.

[All 98 compilations](relational-index-compilation.csv) used Linux x86-64, the same base interfaces and objects, and Clang at `-O2` for the generated programs. The CSV identifies the per-module compilers as `expressions` at `d79bbab42`, `binary-only` at `536fac360` and `native` at `df1462ae1`. Each cell below gives median frontend CPU and peak RSS across three compilations with uniform keys, except for the single 1,024-row run. Other builds and tests ran concurrently. Treat small timing differences as noise.

| Rows | Index bytes | Old first index (s / MiB) | Final first index (s / MiB) | First scan (s / MiB) | Final membership (s / MiB) | Membership scan (s / MiB) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 16 | 592 | 10.42 / 543 | 7.09 / 248 | 7.09 / 250 | 7.20 / 249 | 7.21 / 249 |
| 128 | 4,624 | 90.12 / 3,244 | 6.99 / 250 | 6.68 / 251 | 6.76 / 250 | 6.62 / 250 |
| 512 | 18,448 | — | 8.87 / 270 | 8.63 / 271 | 8.12 / 252 | 8.09 / 251 |
| 1,024 | 36,880 | — | 21.93 / 368 | 21.80 / 368 | 12.55 / 266 | 13.37 / 256 |

At 1,024 rows, peak RSS for indexed first-row lookup fell from 1,393 MiB in the intermediate compiler to 368 MiB with the constructor change. Membership went from 760 to 266 MiB. Both indexed programs also compiled, linked and ran with `CINCH_HEAP_LIMIT=512M`. A process's peak RSS and the runtime's live heap measure different things.

For the 128-row uniform workload, 20,000 first-row probes used 3.06 ms of process CPU with the index and 120.62 ms with a scan. Membership used 3.20 and 53.35 ms respectively. These are medians of five-run medians from the three compilations. When every key started in one bucket, the corresponding indexed operations took 9.58 and 19.35 ms in a separate five-run sample. The layout and runtime algorithm are unchanged. The improvement measured against the old compiler is in compilation.

The [harness](../tooling/bench_relational_probes.py) checks every byte of the emitted integer index against an independent grouping and probing implementation before it links the program. It checks the selected calls, expected hit count and leaks on every build. The sweep includes misses, repeated hits and deliberate collisions. A separate comparison with the previous compiler produced identical LLVM for all five programs, including all 11 indexes. It used the 128-row first-row program and the `probe_equivalence`, `equiv_union_find`, `rodata_csr_lookup` and `first_and_membership` fixtures.

Set `OLD` and `NEW` to the old and final compiler executables. Use the same Stage 2 base for both. Run the following from the new checkout. To measure the intermediate compiler, repeat just the `NEW` commands with that executable.

```sh
for i in 1 2 3
do
  python3 tooling/bench_relational_probes.py "$OLD" --matrix --sizes 16 128 --patterns uniform --strategies first-fused --queries 20000 --runs 5
  python3 tooling/bench_relational_probes.py "$NEW" --matrix --sizes 16 128 512 --patterns uniform --strategies first-scan first-fused member-scan member-index --queries 20000 --runs 5
done
python3 tooling/bench_relational_probes.py "$NEW" --matrix --sizes 128 --patterns miss hot collide --strategies first-fused member-index --queries 20000 --runs 5
python3 tooling/bench_relational_probes.py "$NEW" --matrix --sizes 1024 --patterns uniform --strategies first-scan first-fused member-scan member-index --queries 20000 --runs 5
```

## What changed in bootstrap?

The host was Linux x86-64 with four cores. The isolated runs used two jobs, 24 shards, `-O2` and the same PGO profile (`18a1c8fba74f`). Each revision used its own Stage 2 compiler built with the verified #428 seed. No other builds or tests were running.

For Stage 3, start with an empty stage directory except for an identical copy of the previously discovered module roots. Disable the shared module cache, retain the same profile and point `CINCH_SHARD_CACHE` at the populated object cache. Run `tooling/bootstrap.sh --seed-stage3 /path/to/seed -j 2 --stage 3 build`. Check the reuse counts in the log and read `build/bootstrap/stage3/telemetry.json`. Every measured run compiled all frontend modules and reused all object files. A preliminary run that discovered a root and repeated part of the build was excluded.

| Revision | Modules built | Objects reused | CPU (s) | Wall (s) | Peak RSS (MiB) | Frontend peak (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Parent `b530e5d9a` | 451 | 464 | 938.0 | 490.4 | 2,419.2 | 1,189.6 |
| #428 `64ee40de5` | 456 | 469 | 1,041.1 | 541.2 | 2,421.6 | 1,189.5 |
| Follow-up `a58093488` | 457 | 470 | 986.2 | 511.9 | 2,422.1 | 1,189.7 |

The follow-up used 5.3% less CPU than #428 and 5.1% more than the parent. Frontend work accounted for over 99% of CPU in each run. These are single builds, so the difference cannot be attributed to an individual change.

A separate warm Stage 2 comparison primed each revision, removed only the stage receipt between three builds and verified zero frontend and object compilations. Median CPU was 2.783, 3.092 and 3.536 seconds respectively. Median peak RSS was 2,420.3, 2,423.0 and 2,423.8 MiB. This measures cache reuse and linking. The follow-up's CPU samples ranged from 2.873 to 3.728 seconds.

**Bootstrap now compares CPU and RSS on matching configurations.** The [stored baseline](../compiler/evidence/other/bootstrap-telemetry-baseline.json) originally compared these Linux runs to a 12-job macOS arm64 build. All three revisions exceeded its Stage 3 CPU and memory thresholds. Even a warm Stage 2 relink exceeded the macOS RSS threshold.

The Linux references below come from the follow-up at `a58093488`. Both optimized builds started with empty frontend caches and reused all 470 objects. The separate changed-source check compiled 25 modules and 17 objects without PGO at `-O0`. It runs the Stage 2 compiler, so its report also says Stage 3. The configuration now identifies that workload explicitly.

| Linux reference | CPU (s) | Peak RSS (MiB) |
| --- | ---: | ---: |
| Stage 2 | 1,029.0 | 2,422.6 |
| Stage 3 | 986.2 | 2,422.1 |
| Changed-source check | 94.5 | 2,960.0 |

The [bootstrap tool](../tools/cinch-bootstrap/src/bootstrap.rs) selects a performance profile by stage, OS, architecture, core count and exact build settings. Unmatched runs retain the original comparison. The +20% CPU, +30% RSS, +25% artifact size and 5 MiB function limits still apply. The last two checks are independent of the selected profile. Cache hits and processor model are outside the match, so check the build log before interpreting a warning. A full rebuild of native objects can take substantially more CPU.

**The startup reading depends on the launcher.** The highest RSS in all three Stage 3 logs belonged to `startup_check`, which invokes the compiler without arguments and expects exit 1. In a separate Linux control the same executable ran five times per condition. A Python parent launched it with `subprocess.Popen` and read `os.wait4` just as the [bootstrap process](../tools/cinch-bootstrap/src/sys.rs) collects child usage. The median reported peak was 11 MiB with a small parent, 139.5 MiB with 128 MiB of additional resident parent memory and 525 MiB with 512 MiB added. The readout includes memory associated with process creation. It cannot establish that the compiler itself allocated 2.37 GiB at startup. Keep collecting per-step figures and compare on the baseline host before adjusting any limit.

## Verification

### Metamorphic tests

The [Datalog suite](../seed/tests/cinch_datalog.rs) varies one property of a program at a time. Each test checks the result against a known answer so that two implementations cannot pass by making the same mistake.

| Change | What must stay the same | Control |
| --- | --- | --- |
| Swap import order or consistently rename both aliases | Reading an eastern row and applying the western query gives 13 | Redirect just the table or just the query. The answer becomes 33 or 12. |
| Rename a strict let binder to match the destination table | The initializer still reads the outer binding | Redirect the absence check from a lower table to the destination. Only the latter must produce `E-META-STRATIFY`. |
| Reverse record field initializers or shadow the table name inside a projection | A scan and an indexed lookup both return ticket 17. The emitted XIDT bytes are identical. | Change the first key from 7 to 9. The next match is ticket 31, past a colliding row keyed by −7. |
| Start a recursive solve from the other argument pair and repeat an insertion | Both compile-time tables and the runtime query contain exactly `["b|c", "c"]` | Merging the two argument pairs into a single demand loses one of the strings. |

The [recursive case](../seed/tests/cinch/cinch_datalog/metamorphic_demand.cinch) exposed an empty result in the self-hosted evaluator. While evaluating `pure row <> visit next`, a call back to an active demand could arrive before the first result was stored. Returning unit made the union discard its known row. The evaluator now uses the query summary to choose the initial value. A relation starts with no rows and an optional summary starts with `None`.

Run just these cases with a checked Stage 3 compiler and the Rust seed.

```sh
tooling/run-stage-targets.sh --stage 3 --filter metamorphic_ cinch_datalog
(cd seed && cargo test --test cinch_datalog -- metamorphic_)
```

### Native constants and structural indexes

The final compiler at `df1462ae1` passed the layout check. The module builder reached a byte-for-byte fixed point across 459 modules with the shared cache disabled. Its second pass compiled all 459 modules and 454 native objects. The optimized bootstrap passed the Stage 2 and Stage 3 smoke tests, checked the compiler entry against the emitted interfaces and rebuilt a changed source file with the expected change in behavior. No telemetry warnings were reported.

| Final Linux build | Modules compiled | Objects compiled | CPU (s) | Peak RSS (GiB) |
| --- | ---: | ---: | ---: | ---: |
| Stage 2 | 53 | 6 | 124.8 | 2.38 |
| Stage 3 | 459 | 0 | 978.7 | 2.52 |
| Changed-source check | 25 | 6 | 74.1 | 2.92 |

Only the Stage 3 build has the same cache conditions as the original Linux reference. Tests and measurements ran alongside this build. The telemetry thresholds and compiler pins stayed unchanged.

In a separate check, the optimized Stage 3 compiler compiled both indexed workloads under a 512 MiB heap cap. At 1,024 rows the compiler's peak RSS was 402 MiB for first-row lookup and 376 MiB for membership. Reproduce this check with the optimized bootstrap artifacts.

```sh
CINCH_HEAP_LIMIT=512M python3 tooling/bench_relational_probes.py build/bootstrap/stage3/cinch --base build/bootstrap/stage3 --matrix --sizes 128 1024 --patterns uniform --strategies first-fused member-index --queries 20000 --runs 5
```

| Check | Passed |
| --- | ---: |
| Rust library | 856 |
| Rust Datalog across focused runs | 35 |
| Stage 3 Datalog | 35 |
| Stage 3 byte safety | 9 |
| Stage 3 meta CLI and quotation capabilities | 31 |
| Stage 3 record fields, resource management and recursive bindings | 38 |
| Stage 3 language server | 17 |
| Low-budget compiler | 5 |

The [shared tests](../seed/tests/cinch_datalog.rs) check the entire 160-byte Boolean index and round-trip all 256 byte values through the compiler's binary codec. They also check malformed input and verify that changing a mutable copy leaves the stored constant unchanged. The [seed encoder test](../seed/src/rel_engine.rs) pins bucket wraparound, first-seen group order and the order of rows with equal hashes.

### Earlier verification

The implementation at `a58093488` passed the compiler layout check and two independent fixed-point checks. The module builder reproduced all 457 modules byte for byte. The optimized bootstrap used the verified compiler from #428 as its seed. Stages 2 and 3 agreed, the smoke and interface checks passed, and changing a source file changed the rebuilt executable's behavior.

| Check | Result |
| --- | ---: |
| Rust library tests | 855 passed |
| Datalog corpus through the Rust checker and runner, across focused runs | 33 passed |
| Stage 3 Datalog | 33 passed |
| Stage 3 meta CLI and quotation capabilities | 31 passed |
| Stage 3 record fields, resource management and recursive bindings | 38 passed |
| Stage 3 language server | 17 passed |
| Private low-fuel compiler | 5 passed |

The two compiler implementations share the corpus. Assertions about specialized calls run only with Stage 3. The Rust seed checks semantics. Neither the compiler pins nor the regression thresholds changed.

## Reproducing the measurements

Run these commands from the repository root with the usual compiler build prerequisites. The demand profiler uses the retained per-module build products.

```sh
tooling/check-compiler-layout.sh
tooling/module-build.sh --fixpoint --opt-level 1 -j 2
tooling/bootstrap.sh --seed-stage3 auto -j 2 check
(cd seed && cargo test --lib && cargo test --test cinch_datalog)
tooling/tests/run_stage3_lsp.sh
tooling/run-stage-targets.sh --stage 3 --jobs 2 cinch_datalog safe_bytes meta_cli meta_quote_capabilities record_fields using_resources letrec
tooling/module-build.sh -j 2
python3 tooling/test_relational_fuel.py -j 2
python3 tooling/bench_relational_demands.py --depths 2 8 24 --widths 1 4 16
python3 tooling/bench_relational_probes.py build/modules/cinch --matrix --sizes 16 128 --queries 20000 --runs 5
```

Keep guard movement, join reordering and implicit triangle-solver selection deferred. Each would need its own evidence about equality, effects, order and the point at which a value is evaluated.
