# Implementing effect refinements

This is the engineering record for the [design](effect-refinements.md).
The source language and runtime ABI stay unchanged.
This record describes the first pass. See [higher-order effects](higher-order-effects.md) for positional contracts, invocation costs and nested cancellation.

## Reading the implementation

Start with the paired [integration cases](../seed/tests/effect_refinements.rs).
For example, the same looping callback is harmless when passed to an
empty list and necessary when the caller provides an arbitrary list.
The function's row is identical in both calls. To account for this
difference the checker asks which actions can run in each application.

| Judgment | Checked Core | Seed ECore |
|---|---|---|
| Application demand and conditional results | [Invocation](../compiler/cinch/infer/effects/invocation.cinch) and [reachability](../compiler/cinch/infer/effects/reach.cinch) | [Invocation](../seed/src/check_invocation.rs) |
| Fold element origin | [Logical call extraction](../compiler/cinch/logical.cinch) | [Termination checks](../seed/src/check_decls.rs) |
| Finite stream | [Producer](../compiler/cinch/infer/effects/producer.cinch) | [Producer](../seed/src/check_producer.rs) |
| Pending cancellation and waits | [Progress](../compiler/cinch/infer/effects/progress.cinch) | [Progress](../seed/src/check_progress.rs) |
| Export and replay | [Effect contracts](../compiler/cinch/effect-contract.cinch) | [Native witness](../seed/src/native_wire/effects.rs) |

The implementation specializes the design in two ways. It queries
individual candidate edges on demand instead of materializing a general
predicate transformer per definition. It uses existing size-change
checks, concrete constructor predicates and a finite control traversal.
It introduces no public computation type or additional solver calls.
The results give the compiler permission to refine runtime diagnostics
only. A positive proof supplies no new optimization rule.

## Measurements

The baseline is `cacf10b5c`. Both frontends checked the same 13 programs,
with each frontend's existing spelling of the cancellation primitive
and entry row. The harness launches a fresh process for every program.
The seed uses its cached library artifact and the self-hosted build
reads the packed base interfaces. These are separate baselines. Compare
like frontend and cache conditions when measuring changes.

| Baseline cases | Seed | Self-hosted |
|---|---|---|
| Ignored, empty, forwarded empty, unused let, immediately ignored lambda | undeclared-diverges | undeclared-diverges |
| Strict argument, unknown list, forwarded unknown | undeclared-diverges | undeclared-diverges |
| Total callback, worker exits on true | Accepted | Accepted |
| Worker discards result, recurs on both arms | Accepted | Accepted |
| Worker never polls | Missing checkpoint | Accepted |
| Sum of process CPU seconds | 242.863 | 12.501 |
| Maximum process RSS in KiB | 359104 | 60356 |

Run the following on Linux to reproduce the measurements. The harness
outputs JSON lines with elapsed time, CPU, peak RSS and the diagnostic.
Omit `--record` to enforce the expected decisions on a candidate.

```sh
python3 tooling/effect-refinements.py "$SEED" --record
python3 tooling/effect-refinements.py "$STAGE" --interfaces "$BASE_CPK" --record
```

## Proof boundaries

* The SCC graph contains every original reference. An unproved component
  contributes all its members as roots. The second graph answers the
  narrower runtime question of which values a calling context can use.
  Unknown calls and escapes preserve their obligations.
* Shape facts belong to immutable binders. A result case holds conditional
  on returning. The independent demand traversal checks evaluated arguments
  and reachable callback bodies. The left fold and list instance of
  `fold-until` give the second callback argument the element origin.
* The task checker visits ordinary successors and restarts the pending
  check at reachable recursive entries. A saved false read cannot
  establish a fresh true observation at a later call. A successful poll
  cuts a cycle only when the pending branch excludes that cycle.
* The legacy divergence assertion continues to protect older readers and
  logical opacity. Runtime demand never supplies an unfolding permission.

## Portable evidence

The optional `exports.effect_refinements` array starts with
`cinch/invocation/1`. Its remaining entries are pairs of canonical
export symbol and rule, in public value order. The first release handles
two explicit value parameters. The `unused` rule returns the second
argument. The `foldl` rule calls the resolved list fold with the first
argument, a zero seed and the second argument. A qualified symbol denotes
a direct delegate with both arguments in order. Cycles, missing delegates
and other versions provide no discharge.

The checker compares the entire known-version section to replay over
the portable declarations and public resolved schemes. The portable
binding table already checks the defining identity and scheme. A
consumer does not accept a replacement signature, seed expression,
callback position or extra evaluated clause by matching its hash.
The existing complete projection of ordinary export fields in both
the interface and package encoders covers the normalized array. The
implementation projection retains the body and source identity. The
contract projection includes the selected identities, schemes and import
contract hashes. Alpha-renaming a formal preserves the public rule.

## What the proof checks

For each candidate edge, ask whether the target occurs in an executable
position. An application checks its head and strict arguments. A value
argument may be erased from this query only if constructing it is inert
and its formal is unused under the argument facts. A let follows the
same rule. The query substitutes constructor facts for the callee's
binders, including true aliases. A repeated question on an active
callee, an unknown formal or an escaped closure retains the edge. The
finite reverse reachability closure on the remaining edges supplies
the runtime diagnostic. This is a conservative specialization of the
design's finite domain. It makes no new SMT calls.

For an explicit list spine the checker checks a literal consumer under
the head element and accumulator facts. It carries a fact about a normal
left fold's result to the next iteration. For a stopping fold only a
verified `Halt` can skip the suffix. A discarded call before constructing
that `Halt` still contributes an edge. On an arbitrary list the size
change judgment knows the element origin and leaves the accumulator
unconstrained. The selected list dictionary matters. Option and Result
binding similarly depend on the resolved implementation, slot and
`None` or `Err` argument.

The stream proof replays both sides of the protocol. On `Nil` the
producer must return `Done`. On `Cons x xs` it must return `Yield x xs`.
The driver must return the accumulator on completion, pass exactly the
yielded item to the consumer, propagate `Halt`, and pass the tail and
new accumulator to the recursive call on `More`. This is sufficient
for a strict decrease on the list. An arbitrary `Step` function may
skip forever. Its type alone cannot discharge the application.

A fresh delayed background task can be discharged only with the
independent scope check enabled. The foreground and a timeout's duration
are still evaluated. The timer rule assumes scheduler and timer progress.
A race can use an immediately returning branch as a witness. Two looping
branches that each stop on cancellation have no such witness. The same
rule does not apply to a bare spawn. No proof changes resource transfer,
logical unfolding, masking or scheduler behavior.

### Forwarding a task

The callee can see that a parameter carries a `Concurrent` computation.
The caller can see the actual body. Use the same positions and call
stage as the task capture check. Check the caller's supplied computation
even if the forwarder only passes it on. This can conservatively reject
an argument that a particular forwarder never starts. The self-hosted
checker uses the global scheme and visible arity. The seed retains
the elaborated argument at capture checking time and discards it on a
speculative rollback or in an erased argument. Inferring the position
again from the final ECore application missed the negative
[wrapper test](../seed/tests/cinch/effect_refinements/forward_worker.cinch).

## Differential checks

In the first self-hosted run against the rebuilt Stage 2, the five
overly conservative callback rejections disappeared. The three
previously accepted nonresponsive workers were rejected. The remaining
five original decisions stayed the same. Six additional stopping-fold
cases and six additional worker cases brought the total to 25.
The worker expectations come from the independent finite graph oracle.
Its explicit-path comparison covers 1,024 two-node graphs and the
named examples now include delayed delivery and looping cleanup.

On this compiler build, 29 of 467 modules carried 44 exported rules.
The canonical arrays occupied 3,289 bytes in total, excluding field
names, framing and package compression. Many direct delegates simply
forward to another binding. A delegate can discharge demand only when
the chain ends at a replayed rule. A count of rules is not a count of
newly proven calls.

The seed checks the current JSON schema directly. The self-hosted
compiler still emits schema 10 packages. The package reader verifies
the original claim against its witness before migration. Migration
drops the old native body and its rule together. Using that migrated
object as a new producer loses precision. The self-hosted reader
checks the original artifact, as does a seed reading a current-schema
interface. Schema 10 identities still include the native body, so a
body-only edit can cause extra cache misses there. Schema 12 splits
contract and body identities.

To compare decisions and run the runtime matrix on Linux, use the same
base package and matching library objects for both builds.

```sh
python3 tooling/effect-refinements.py "$BEFORE" --interfaces "$BASE_CPK" --record > before.jsonl
python3 tooling/effect-refinements.py "$AFTER" --interfaces "$BASE_CPK" --compare before.jsonl
python3 tooling/effect-refinements.py "$AFTER" --interfaces "$BASE_CPK" --objects "$BASE_OBJECTS"
python3 tooling/termination_model.py
```

The runtime command emits IR from the actual row-polymorphic stream
and cancelled-resource fixtures. It links each at Clang `-O0` and
`-O2` and runs it with `CINCH_THREADS=1` and `4` under a 20-second
watchdog. The callback trace must be exactly `xyxxxyxx`. The resource
case must exit with 7, which requires the expected winner and exactly
one release visible by the time the join returns. The test changes
backend optimization only. These observations test the semantics of
the lowering and runtime under these schedules. They provide no
general scheduling guarantee.

## Build and policy audit

The compiler and library keep their existing public effect rows. No
standard-library annotation was removed. Comparing lines consisting of
a standalone `#[diverges]` against `cacf10b5c` gives 1,605 in the
library in both trees and 2,055 to 2,057 in the compiler. The additions
are the demand traversal and the pending-task traversal. They recurse
through indexed definitions as well as syntactic children. Both use
cycle guards, but the language's descent proof does not establish a
decrease across those lookups. The interface delegate traversal uses
the number of available contracts as a proved bound on a simple path.
Exhausting it retains the obligation.

The Stage 2 and Stage 3 compiler binaries were byte-identical.
Stage 3 checked all 467 modules and reused all 480 object files. Its
wall time was 521.0 seconds, CPU time 1,095.1 seconds and peak RSS
2.40 GiB. CPU and memory exceeded the checked-in baselines of 412.4
seconds and 1.08 GiB. The [preceding termination run](termination-research.md#reproducing-the-final-checks)
reported 887.9 CPU seconds and 2.39 GiB on 462 modules. The new run
overlapped Rust builds and tests. The data does not isolate a causal
effect or justify raising either threshold.

### Comparing the same 13 probes

| Metric | Baseline seed | Final seed | Baseline self-hosted | Final Stage 3 |
|---|---:|---:|---:|---:|
| Rejected programs | 9 | 6 | 8 | 6 |
| Cumulative CPU seconds | 242.863 | 341.419 | 12.501 | 16.999 |
| Peak process RSS in KiB | 359,104 | 363,140 | 60,356 | 59,396 |

Both frontends now accept the five previously rejected safe callback
cases. The seed already refused the worker with no poll. Both reject
that worker and the two that poll without stopping. The remaining
rejections are the strict argument and the two unknown-list calls.
All 25 probes, including the extended cases, produced the expected
decisions and diagnostic categories on both frontends. Each accepted
12 and rejected 13.

The table uses the warm library cache. The first seed invocation for
`ignore` built the base artifact and took 266.995 CPU seconds with
635,596 KiB peak RSS. The same check repeated warm took 36.737 CPU
seconds and 363,140 KiB. Including that cold start instead gives
571.677 CPU seconds for the seed suite of 13. The original self-hosted
binary lacked the PGO profile used for the rebuilt compiler. An earlier
PGO Stage 2 run took 7.149 CPU seconds over the same probes. The
variation and different acceptances matter. An accepted seed case
performs later checks that a rejected one can skip. To attribute the
increase to the analysis itself, measure repeated runs with the same
build flags and cache state, separating unchanged cases and time spent
after the diagnostic.

## Validation and limits

Both the seed and Stage 3 passed all eight groups in `effect_refinements`. Besides
the differential probes these cover the element and accumulator cases,
constructor short-circuiting, the real stream driver and its mutation,
direct and forwarded task launches, and the portable contract round trip.
A client consumes a re-export through a module alias. For the tampered
package the test recomputes the outer identity before checking the
contradictory rule. This exercises the replay check itself.

The bootstrap used an existing self-hosted seed and the existing PGO
profile. The resulting Stage 2 and Stage 3 executables had SHA-256
`44fef1c5c3f9bf06d322b8ad506d1a35187aa434f91fa92bcd66642c8e54361f`.
Both passed the Fibonacci, precedence and refusal smokes. The self-built
compiler checked its entry against the emitted interfaces. The source
change probe compiled 25 modules, reused 442 and changed the resulting
executable's behavior. Its separate peak RSS warning was 2.85 GiB.

An independent `tooling/module-build.sh --fixpoint` compiled 467 modules
in each of two passes. All 467 matched byte for byte. The compiler layout
check reported zero problems. The regression runs covered the following cases.

* Both frontends passed all 13 size-change tests. The seed regression
  run covered 11 selected termination cases. The original seed
  size-change run preceded the final worker-forwarding change.
* The Stage 3 harness passed all 13 selected termination cases for
  aggregates, structural recursion, case fallthrough, redundant
  annotations and total tasks. Two older tests in that selection call
  the seed CLI directly. Checking the corresponding sources with
  Stage 3 separately accepted the structurally total task and refused
  a user-defined class method named `map` as evidence of descent.
  Replacing the total task with a looping one produced `E-TASK-SHUTDOWN`.
* The Stage 3 harness also passed the callback-order case in
  `fold_loops` and the cleanup case in `using_resources` with both
  one and four scheduler threads.

The `stream`, `elements`, `short_circuit` and `demand` cases had
byte-identical Core and LLVM IR on the baseline and rebuilt Stage 3.
For this comparison both binaries used the same base package. The
lint-denial directives were omitted so both compilers could emit code.
These fixtures have trivial entry points. The separate runtime matrix
above exercises live callbacks and cleanup. All eight executions met
their expectations. Clang reported a target triple override and the
linker warned about text relocations in the library object when
producing the test executables.

The implementation does not infer general handler laws or a protocol
for arbitrary streams. It does not derive invariants for mutable state,
prove scheduler fairness or give a bound on response time. The portable
rules cover fewer forms than the local analysis. In particular a
separately compiled helper can lose a local proof when its contract is
inexpressible in version 1. A failure to discharge a task obligation
means the checker could not establish shutdown under these rules.
It does not establish that the task necessarily hangs.
