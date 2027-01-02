# Dictionary specialization audit

See [instance inlining measurements](instance-inline-results.md) for a
comparison of default, forced and disabled inlining in a typed atomic loop.

Baseline `4c816d18e62cb31d48f46189916c0589c2b9cd80` on GitHub main.

| Requirement | Baseline implementation in compiler/cinch |
| --- | --- |
| Recursive static evidence | `partial-eval/online.cinch` checks instance types, actuals and the full argument spine, substitutes givens recursively and unfolds instance methods with sub-evidence. First-class uses of a non-leaf dictionary still trigger a conservative fallback. |
| Concrete types | `partial-eval/domain.cinch` accepts representation-closed user constructors, applications, tuples, arrows, rows and scoped polymorphism. `dict-spec.cinch` abstracts erased regions, including nested rigid regions. This is general across carriers, with exclusions for unresolved types and some dependent forms. |
| Direct recursion | The original pass builds a worker without givens and walks its body to redirect matching self calls. |
| Transitive and mutual recursion | The memo table can close cycles but only three whole-program scans run per invocation. A clone created on the last scan only gets self redirection. `partial-eval.cinch` invokes the pass again after one online round with fresh memo and name counter. Online unfolding can hide missed edges in small examples. |
| Demand | Concrete qualified global value uses request clones. Each scan visits all supplied definitions, including unrelated ones. There is no independent reachability analysis here. |

Eligibility also requires at least one instance, matching arity and a small body
(up to 220 Core nodes). Private types, value openings, instance methods,
usage arrows and only-quantifiers are excluded. The pass limits growth to
8 clones per base callee and 96 total per invocation. These are optimization
guards. Calls outside them must retain ordinary generic semantics.

## Follow-up audit against main at `548a73bd0`

See the [follow-up measurements and raw trials](reachability-results.md).

That revision already propagates a nested static evidence tree through
new workers until the queue is empty. A worker enters the memo before its
body is visited, so self calls, mutually recursive calls and longer cycles
can reuse it. The restrictions on types and evidence described above
still apply. In particular, a dynamic dictionary remains a generic call.

Two gaps remained. First, every supplied definition could spend the
specialization budget, even an unused private caller. Second, imported
static calls without regions could remain behind the provider ABI.
The follow-up changes address these as follows.

* Start at process entry points and opaque roots supplied by lowering.
  Follow residual global uses, including function values. If an edge
  specializes, visit the new worker. If it stays generic, visit the
  original definition. With no root information visit all definitions.
  Preserve input order for emission. This is conservative reachability,
  so it includes both branches of a residual conditional.
* Share the memo and the limits of 8 workers per callee and 96 overall
  across both rounds of partial evaluation. Recompute the reachable set
  after online evaluation. With more *live* requests than the budget,
  discovery order still determines which requests get workers.
* Request portable provider bodies for static dictionary calls and
  saturated effectful calls with a known nullary constructor. Recheck
  private dependencies against their owning interface. Only recognized
  cell intrinsics can use a private foreign row, and their declared
  scheme and effects must match the compiler's kernel plan. A provider
  with no usable portable body keeps the ordinary calling convention.
* Infer borrowing from checked instance fields and shared builtin call
  metadata. A partial self call may be fused later into a back edge
  carrying a fresh value. Conservatively retain ownership in that case.

The regression cases in `seed/tests/dict_specialization.rs` include both
declaration orders for 16 unused callers and a live seventeenth request,
a separately compiled recursive provider with client-defined nested
instances, and an ownership test that passes a fresh list through a fused
tail call. `seed/tests/atomic_lowering.rs` checks the switch destinations
for each valid order, including all 15 CAS pairs, and the borrowed
generic and direct loops using the standard library import.

## Native concurrency inventory

Paths below are relative to `packages/stdlib`. This is a source inventory,
without claims of progress guarantees beyond the implementations inspected.

* `effect/concurrent/atomic` supplies managed typed word cells, including
  numeric fetch-add, with separate monomorphic entry points. `prim/atomic`
  supplies raw-address operations with explicit alignment and Arm LSE variants.
* `engine/ring/spsc` has an aligned 64-byte envelope ring and mesh with
  explicit DMA lifetime. `engine/ring/disruptor` supports multiple producers
  and sequence gating. A broadcast sequencer has different delivery semantics
  from an MPMC queue with competing consumers.
* `effect/channel` provides bounded FIFO and rendezvous semantics using
  a mutex. `data/concurrent/hash-map` uses 64 MVar shards.
  `data/mutable/deque` is region-local. None establishes a corresponding
  general lock-free queue, concurrent word map or work-stealing deque.
* No matching general native lock-free FIFO/MPMC, mailbox, stack, stealing
  deque, bounded counter, ready set, slot pool, word/radix map or RCU snapshot
  module was located. Check recovered sources before rebuilding these.
* `benchmarks/engine` includes batched SPSC and `seed/tests` has pinned
  worker and leak tests. The 60-case comparison matrix was not found.
  Compare identical payloads, capacities, delivery, producer/consumer splits,
  ordering, contention, lifetime and retry policies before ranking libraries.

See [validation and benchmark results](results.md).

## Paired measurements on Linux

Build two isolated checkouts with `tooling/bootstrap.sh --no-pgo -j 4 check`.
From the candidate checkout run

```sh
python3 tooling/bench_dictionaries.py ../baseline/build/bootstrap/stage3 \
    build/bootstrap/stage3 build/dict-results --builds 3 --runs 7 --count 8000000
```

The baseline provider, interface and runtime stay fixed. Each case directory
retains source, release IR, object, disassembly, executable and JSON samples.
Use `--discard-executables` to remove client binaries after sampling and
retain their sizes and hashes. Each clean build starts in an empty directory
so earlier interface packs and manifests cannot carry across trials.
Clean time includes a fresh compiler process, release IR emission, Clang
-O2 and linking against the prebuilt library. It excludes
rebuilding that library and does not flush filesystem caches. Edit time covers
a resident `--serve-ir` request at the default development profile after
changing the failure return code, through IR emission only. It excludes startup, the initial request, Clang and linking.
Text size sums the client's executable text sections before linking.

The generic and monomorphic variants use the same recurrence or shared atomic
increment count. The chain has ten forwarding functions, mutual recursion
alternates between two functions, the long cycle traverses eight, and the
nested case uses two instance layers.
Checksums and final counts must match. Times are end-to-end including process
and worker startup, with one warmup, randomized paired order and no CPU pinning.
Atomic tests use one relaxed I64 cell and discard the old value. One worker
runs directly. Two and four use scoped Cinch tasks with the corresponding
thread budget or native Rust and C++ threads. Scheduling and start times can
differ. The references measure standard hardware atomics, not queue libraries.

### Atomic lowering controls

For the atomic cases, add `--atomic-mode source` to compile the checked
standard-library implementations in the same unit as the loop, or
`--atomic-mode cell` to exercise the underlying managed cell intrinsics
without a wrapper. Cell mode compares a generic numeric increment through a
local instance with a direct call. The default `--atomic-mode provider`
keeps the normal prebuilt imports. Use separate output directories and
compare compilers within each mode. An older precompiled wrapper cannot
benefit from a change in how its body is compiled.

See the [Stage 3 atomic results](atomic-results.md) for measurements and limitations.

### Synchronized atomic measurements

For an interval spanning just the workers, use

```sh
python3 tooling/bench_dictionaries.py "$BASE" "$NEW" "$OUT" \
    --cases atomic1 atomic2 atomic4 --window returned \
    --count 8000000 --runs 21 --builds 7
```

All three implementations call the same benchmark-only C11 timer. The last
arrival starts a monotonic clock and the last completion stops it. The
interval includes releasing the barrier and scheduling delays. It excludes
thread creation, joins and reporting. A ten-second rendezvous timeout fails
the run if there are too few active workers. Use `--window discarded` to
ignore the old value or `--window returned` to sum it locally and check the
combined sum against n(n−1)/2. This checksum complements the final count.
It cannot prove linearizability. Both modes use relaxed operations.

Each build round now shuffles all four compiler and client combinations.
Edit times use one changed request per freshly warmed resident session.
Raw arrays are paired by round within a case. Use `--own-provider` with
independently built stage directories to link each client against its own
provider. The flag selects artifacts and verifies their manifest hashes.
It does not rebuild them. Identical provider hashes are common with pinned
bootstraps. Keep the shared-provider comparison to isolate client codegen.

To independently compile the atomic provider, pass `--rebuild-atomic` in
place of `--own-provider`. Each compiler runs `--emit-object` on a verbatim
copy of the same standard library source under the fresh module name
`bench/atomic`. Each measured client imports that module from its own new
interface pack. This keeps the rest of the pinned library and runtime and
prevents resolving a call against the atomic module already in the pin.
The one-time module build is recorded separately in `providers/*/rebuild.json`.

Each case also produces `comparisons.json`. Changes in time and throughput
are medians of paired percentage changes. Positive values mean more time or
higher throughput, respectively. Size differences are in bytes. At six or
more pairs the report includes a distribution-free sign-test interval for
the median, with nominal coverage of at least 95% under independent sampling.
Seven pairs use the full observed range. Rounds on a shared VM can be
correlated, and the intervals are per comparison without correction for
multiple cases. Treat small shifts cautiously.
