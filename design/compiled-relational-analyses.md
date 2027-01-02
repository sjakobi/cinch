# Compiling Cinch Datalog into native compiler analyses

**Proposed design.** Write the byte escape rules once in Cinch's existing `meta insert` dialect. At compiler build time, specialize their joins and fixed points into private Cinch functions that go through normal type checking, Core, LLVM and native compilation. When that compiler runs, it supplies the program's facts as packed columns. The rules are static. The program being analyzed is dynamic.

The first deliverable is a generated replacement for the [byte reader summaries](../compiler/cinch/runtime-ir/bytes-readers.cinch). Keep the existing lowering decisions and worker ABI. Adopt the replacement only after differential testing and end-to-end performance measurements. Writability comes next.

[Executable rules](../benchmarks/stdlib/relational-byte-rules.cinch) · [Native plan experiment](../benchmarks/stdlib/relational-byte-plans.cinch) · [Measurements](relational-byte-plans.csv) · [Reproduction](#reproduction)

## What exists today

This design compares published main at `3eabd82d1` with the local compiler at `594dc92f0`. It builds on the [typed relational IR](typed-relational-ir.md) and [effect refinement design](effect-refinements.md).

* [Meta expansion](../compiler/cinch/meta/driver.cinch) already populates reflection tables and runs the [relational engine](../compiler/cinch/rel/engine.cinch). The resolution lint pass adds facts from checked Core later. That is a precedent for supplying facts at a phase boundary. Byte analysis needs the residual definitions that will actually be lowered.
* [Query lowering](../compiler/cinch/rel/plan.cinch) already emits calls compiled to native code. Even the semi-naive path can spend its time building row lists, testing list membership and appending deltas in [prim/rel](../packages/stdlib/prim/rel.cinch). [Physical planning](../compiler/cinch/rel/physical.cinch) already specializes probes into static tables. The missing case is a **known rule over changing inputs** with specialized storage and iteration.
* The [current pass](../compiler/cinch/runtime-ir/bytes-readers.cinch) repeatedly checks eligible parameters against every clause until no more reader permissions disappear. The [ownership pass](../compiler/cinch/anf/ownership.cinch) already has dense IDs, masks and reverse caller queues. Reuse those representations where their identities match.

Soufflé lowers rules into a relational algebra machine and synthesizes C++ for the selected operations. Adopt that separation between logical rules, physical execution and native code. Cinch can use its own backend and pay the code-generation cost once per compiler build. [Soufflé synthesis](https://souffle-lang.github.io/translate) · [Scholz et al., CAV 2016](https://souffle-lang.github.io/cav-paper)

## Two compilation times

```text
Building cinch
  trusted Cinch rule module + input/output schema
    → existing resolver, relational IR and stratifier
    → validated finite plan → private Cinch source → Core → LLVM → cinch

Running cinch
  residual Core + ANF → checked fact columns
    → linked native function → replay obligations → immutable worker summaries
```

A compiler build registers an exact rule module, input table identities, output identities and their schemas. Input tables are ordinary open table declarations with no producers in the rule module. Test modules populate them with `meta insert`. In a production plan they become function arguments. An attempt to redefine an input or select an analysis by unqualified name fails generation. A user's program cannot insert rows into this private namespace or grant itself optimization permissions.

**Bootstrap.** Start with a generator driver built against the existing compiler library. Run it on the registered module, before ordinary meta evaluation would close its tables. Check in its deterministic private Cinch output alongside the rule source to let an older seed build the compiler. CI regenerates into a temporary directory with Stage 3, compares bytes and verifies the normal Stage 2/3 fixed point. Include a digest of normalized rules, schema, planner version and physical policy. Exclude spans, absolute paths and hash iteration order. Any difference requires regeneration. The generated module imports only column and arithmetic primitives. It has no dependency on the planner, parser or meta evaluator. No JIT, per-user C++ build or external solver is required.

This is an internal build target. Public `query` and `meta` semantics, syntax, diagnostics, interface format and observable row order stay unchanged.

## 1. Specify the result before selecting a plan

Assign a dense slot to each eligible byte formal, keyed by definition and runtime argument position. A clause maps its own binder IDs to those slots. Merge uses from **all** clauses. Keep the existing checks for plain byte patterns, erasure, dictionaries, arity and visibility. Follow direct aliases by binder identity. An unused, fully inspected parameter is eligible.

| Relation | Meaning | Physical input |
| --- | --- | --- |
| `Candidate(x)` | Slot with a complete classification of its uses | Domain or eligibility bitmap |
| `Use(x,y)` | Value in caller slot x flows to callee slot y | Parallel columns of slot IDs |
| `Sink(x)` | A write, retention, returned alias or opaque use can observe x | Initial mark plus optional reason |
| `Blocked(x)` | A sink can be reached from x | Growing mark set |
| `Reader(x)` | Sharing is permitted for this parameter | Final per-definition mask |

An intrinsic's exact saturated operand contract can discharge a read. For example, the source of a range copy qualifies, the destination does not. A visible, fully applied call adds one edge per argument occurrence. Passing one buffer twice can introduce two different obligations. Unknown callbacks, unavailable bodies, truncated applications, captures, aggregates, unsupported uses and calls outside the lowering scope are sinks. A missing formal mapping at a call is a sink for its actual. Never represent an unknown use by omitting the edge.

The recursive rule in the [runnable example](../benchmarks/stdlib/relational-byte-rules.cinch) is ordinary Cinch.

```cinch
meta insert blocked $ do
  bad <- blocked
  e <- q/by (.dst) bad uses
  pure e.src
```

Seed `blocked` with the sinks. After closure, compute `Reader = Candidate ∖ Blocked` in a higher stratum. A loop passing its buffer unchanged adds a self-edge and no sink. A recursive swap with a write in one position eventually blocks both. The least set of blocked slots is the complement of the greatest set of allowed readers over the same classified domain. This is the equivalence to test against the current descending solver.

**Extraction is part of the proof.** Start at [ownership planning](../compiler/cinch/runtime-ir/post-pass.cinch) with the same residual Core as the current scanner. Traverse each body once with a binder-to-origin map. Preserve call positions even when other arguments are erased or unsupported, or reject the entire call conservatively. Borrow the existing [ANF slab](../compiler/cinch/anf/slab.cinch) identifiers when a mapping is exact. Do not equate unrelated local ID spaces or assume the slab is a control-flow graph. Keep diagnostics in a separate origin map. Never materialize a database of every possible pair of program nodes.

Keep the local initializer checks, checked string representation, retain/drop order and existing private-copy fallback in [byte lowering](../compiler/cinch/runtime-ir/bytes-escape.cinch). The new result replaces only the interprocedural masks. A reader permission implies neither uniqueness nor writability.

## 2. Lower the rule to a small physical plan

Use resolved [relational operations](../compiler/cinch/rel/ir.cinch) and [stratification](../compiler/cinch/rel/stratify.cinch). Preserve table identity, binder, field owner, projection and argument position. Validate every participating row and scalar against the registered schema. The early IR can contain unknown rows. Require concrete domains and checked builtin equality for this path. Unknown row types, custom equality, ambiguous projections and opaque helper calls fail generation. Normal Cinch checking also applies to the emitted code.

For the first rule, the private interface and its plan would look like this. The names below describe the generated interface, with no new language syntax.

```text
ByteInputs
    slotCount      bounded Nat
    eligible       bitmap[slotCount]
    sinks          bitmap[slotCount]
    caller, callee equal-length packed columns of SlotId

solve-byte-readers    ByteInputs → Complete(BlockedBitmap) | Unknown(Reason)
check-byte-readers    ByteInputs × SlotMap × BlockedBitmap → Accepted(ReaderMasks) | Rejected

stratum 0   seed Blocked from sinks
            repeat Blocked(x) from Blocked(y) join Use(x,y) on callee = y
            access scan twice, then build callee → caller ranges if still growing
barrier     verify closure on the original input columns
stratum 1   emit eligible minus Blocked, grouped by definition and formal position
```

The extractor owns the mapping from dense slots back to definition and parameter. Pass this map to the checked output adapter. The solver gets no authority to name a worker or change code. In the example rule, `.dst` maps to the callee column and `.src` to the caller column. The benchmark stores the lookup key first. Reversing the logical edge by accident would propagate a caller's writes into its readers and miss a writing callee. Include a one-way edge with a sink at only one end in every adapter test.

The first planner accepts set-valued projection, equality restriction, guards, union, positive **linear** recursion over a finite domain and absence over a completed lower stratum. Every recursive head value must be copied from an existing domain or a finite literal. Exclude fresh terms, unbounded arithmetic, recursive aggregation, ordering, arbitrary effects and provenance-sensitive consumers. A positive SCC alone does not establish finiteness. Compile the one unary closure shape first. Surface a plan explanation with the chosen key, storage, loop bound, restart policy and unresolved obligations. Unsupported plans are explicit build diagnostics for registered rules. Other queries continue down their existing path.

| Logical operation | Generated operation |
| --- | --- |
| Read seeds | Mark slot IDs, enqueue on first insertion |
| Recursive join on `uses.dst` | Read one contiguous range of predecessor IDs |
| Project `uses.src` and union | Test and set a mark, append once on a miss |
| Stable absence over `blocked` | Mask subtraction restricted to eligible slots |
| Optional explanation | Keep one reason or predecessor on first insertion |

The physical IR needs only counted scans, indexed ranges, guards, column loads, mark insertion, a queue loop and a stratum barrier for this case. Specialize row widths and column numbers at generation. Emit ordinary private functions with explicit buffer operands and decreasing loop bounds. The hot loop has no query AST, boxed tuples, dictionary dispatch, per-row closure construction or string keys. Inspect optimized LLVM and allocation counts to verify this.

For `N` slots and `M` edges, count edges by destination, prefix-sum the counts and scatter sources into a compressed sparse row index. Reuse the cumulative ends as insertion cursors. The final offsets have length `N + 1`. Reuse an existing index only if its keys include **both** formal positions and exact call targets. A function-level caller graph alone loses argument permutations.

```text
for each x in Sink
    if mark_if_new(x) then enqueue(x)
while queue is nonempty
    y = dequeue()
    for i in offsets[y] ..< offsets[y + 1]
        x = sources[i]
        if mark_if_new(x) then enqueue(x)
seal Blocked
```

Each slot enters the queue once, so at most N pops are possible. Each edge participates in at most one range visit. Building and draining the index costs O(N + M). With a byte per mark, U32 offsets, queue and source IDs, auxiliary payload is `9N + 4M + 4` bytes excluding the input, output, optional witnesses and allocator overhead. Validate IDs, shape, capacities and all size products before allocating or narrowing. If the representation cannot fit, return unknown. Do not silently truncate at a mask word boundary.

Start with a single destination index. For more complex programs, collect actual equality search patterns and share prefix-compatible indexes. Consider minimum chain cover only once multiple competing indexes show up in measured workloads. [Subotić et al., Automatic Index Selection for Large-Scale Datalog Computation](https://www.vldb.org/pvldb/vol12/p141-subotic.pdf)

## 3. Pay for an index only when it helps

The proposed default for this rule is **two in-place scans, then an indexed restart**. End on the first scan that inserts nothing. If both scans changed the set, discard provisional marks and restart from the original seeds using the indexed loop. Restarting avoids losing work from early marks whose edges have yet to be visited. The two scans add at most 2M edge visits. If a compatible index already exists, go directly to the queue. An empty seed set needs neither scan nor index.

### Measured native experiment

The [Cinch benchmark](../benchmarks/stdlib/relational-byte-plans.cinch) hand-writes the intended generated code. It compares three native implementations of the same closure on identical dynamic edge buffers. One edge per slot, one initial sink. Forward and reverse are the same cycle in opposite storage orders. The star reaches every slot from the seed. Split has two cycles, only one reachable. Every run checks the entire result against the expected membership pattern and against the other two implementations.

Median elapsed milliseconds, including mark allocation and any index construction. [Raw medians in nanoseconds](relational-byte-plans.csv)

| Graph | Slots | Scan to stability | Always index | Two scans then index |
| --- | ---: | ---: | ---: | ---: |
| Reverse | 1,024 | 24.000 | 0.104 | 0.108 |
| Reverse | 2,048 | 107.679 | 0.249 | 0.275 |
| Forward | 65,536 | 3.431 | 9.489 | 3.492 |
| Star | 65,536 | 3.301 | 9.813 | 3.299 |
| Split | 65,536 | 2.973 | 7.382 | 3.001 |

On the reverse cycle each full scan adds at most one new slot. Doubling the graph roughly quadrupled scan time. Always indexing cost 2.5–3 times as much as scanning on the three easy cases. The hybrid stayed within 2% of their scan medians on this run. Treat two scans as a tunable hypothesis.

These are synthetic loop timings. They exclude input extraction, validation of compiler semantics, proof replay, worker emission and compilation of the analysis itself. The scan is a packed reference loop. The numbers give **no measured speedup over the current compiler or generic query runtime**. The executable meta example checks a separate small set of facts. Running the actual generator against the same facts as the reference is an implementation milestone.

## 4. Authorize an optimization only after checking the result

An unfinished relation is dangerous precisely because a missing fact looks like permission. The [meta engine](../compiler/cinch/rel/engine.cinch) enforces a 128-round limit. [Runtime query lowering](../compiler/cinch/rel/plan.cinch) supplies a different bound of 65,536. In published main's [semi-naive loop](https://github.com/iand675/cinch/blob/3eabd82d1d57e11b61c23f7e4cb3226fdc6378d8/packages/stdlib/prim/rel.cinch#L941-L948), exhaustion can return accumulated rows. The local branch distinguishes convergence from exhaustion internally. The new private path must preserve this distinction all the way to its consumer.

The contract is `Complete(result)` or `Unknown(reason)`. A checked bound on distinct insertions supplies the termination measure. A separate resource budget can still interrupt the operation. Invalid input, overflow, exhausted budget or failed replay disables every dependent permission. Cancellation aborts the request. Never publish provisional rows to a negative stratum, cache or worker. Keep the existing checked call and private copy when evidence is unavailable.

For a proposed blocked set B, a small independent checker reads the **original** facts, without trusting the generated index or queue.

1. Check all seed slots are in B.
2. For every original use edge x → y, check that y in B implies x in B.
3. Recompute the permitted subset from eligible slots outside B. Reject any extra permission or out-of-domain ID.

This O(N + M) replay proves that B contains the least fixed point. Excess marks lose optimization opportunities only. Differential tests must also check equality to catch those losses. A missing edge in extraction would fool both solvers. Keep the existing Core walker as an independent oracle during rollout, require exhaustive use classification and test deliberately omitted and misdirected edges. Include replay in the performance budget.

Record one predecessor per inserted mark only when explanations are requested. Reconstruct a finite path to a sink, for example `caller.b → swap.arg2 → swap.arg1 → bytes/set.dst`. A path or span must never participate in fact identity. In diagnostic mode use canonical seed and edge order so repeated builds produce the same witness.

### Scope and incremental builds

Run after specialization and ownership input construction, before parallel worker emission. Local lowering supplies no interprocedural permissions. Module lowering restricts both summary edges and uses to the defining module. Whole-program lowering still requires visible bodies. The private analysis returns a frozen map keyed by the existing definition identities. Do not retain local dense IDs across edits.

Initially recompute the relation once per changed lowering unit. Include the normalized rule and extractor versions, scope, residual body identities, primitive contracts and relevant visibility in cache validity. Keep [ownership-plan equality](../compiler/cinch/runtime-ir/post-pass.cinch) as the last check before worker reuse. On deletion of a sink or edge, recompute the affected closure from seeds. An insertion-only update cannot retract a self-supporting cycle. Add per-component reuse only after measuring invalidation costs. Never share a mutable queue across worker threads.

## 5. Extend to writability

The [second example](../benchmarks/stdlib/relational-byte-rules.cinch) propagates missing proof **forward**. Each node represents a worker context, program point and exact buffer identity. Seed every unproved entry and unknown definition. Include every reachable predecessor. Carry missing evidence along an edge unless that edge establishes writability for that exact value. At a join, one incoming path without evidence defeats the permission.

* Generate a sparse graph of relevant definitions, block parameters and stores. Translate incoming SSA operands to their corresponding join parameters on each edge. Validate predecessor coverage independently against the control-flow graph. Missing coverage forces a check. The current [block facts](../compiler/cinch/runtime-ir/plan.cinch) do not themselves contain this graph.
* Fresh writable allocations and a successful scalar store establish writability. The latter establishes it only on normal continuation. A skipped write, a zero-length copy, a possibly resumed continuation or a different argument supplies no evidence. Keep byte-range, bounds and ownership checks. Writability says nothing about uniqueness.
* Start with a generic checked entry and at most one private variant per definition for a selected subset of writable formals. A direct call may select that variant only when it proves every assumed argument. Recursive calls must re-establish the mask after substitution, including permutations. Otherwise call the generic entry. Include the mask in the worker key. Public and indirect entries remain checked. Never eagerly check an argument on a path that might perform no write.
* Replay all entry seeds and edge implications before removing a guard. A checked store whose guard is itself removed must have independent incoming evidence. Reject reasoning that depends on a loop proving its own first iteration. Initially propagate no return facts between callers. When adding returned aliases, match call and return sites with summaries to avoid impossible paths. [Reps, Horwitz and Sagiv, POPL 1995](https://research.cs.wisc.edu/wpis/papers/popl95.pdf)

The same machinery can propagate possible mutation, retention and callback invocation. Absence of a derived divergence fact can never establish termination. The [effect system](effect-refinements.md) still requires a separate progress proof.

## 6. Implementation and acceptance

| Increment | Deliverable | Gate |
| --- | --- | --- |
| 1. Extract | A private `cinch/analysis/byte-facts` module, normalized dumps, the existing walker and small meta fixtures | Compare every formal on real residual Core. Classify every mismatch. No codegen change. |
| 2. Generate | A finite plan validator, generator, private native module and plan explanation | Regeneration is byte-stable. Compare exact answers on the same facts across the meta evaluator, an independent graph traversal and generated code. |
| 3. Shadow | Run both implementations in a test mode, replay answers, time extraction through mask materialization | Zero unexplained differences, deterministic IR across worker counts and the performance gates below. |
| 4. Switch | Use generated reader masks with a conservative fallback | Stage 2/3 fixed point, smokes, changed-source check, Stage 3 regression suites and leak checks. |
| 5. Extend | Writability across joins, then private workers | Measure eliminated storage checks, dispatch costs, variant count, native text growth and execution time separately. |

**Correctness matrix.** Exhaust all directed graphs and sink subsets through three slots. Add deep chains beyond 128 and 65,536, self-loops, permutations, fan-in, duplicates, disconnected components and empty domains. Feed the same normalized columns back into ordinary `meta insert` fixtures on small cases. Use independent traversal for cases exceeding evaluator limits. Vary declaration order and binder spelling. Remove a write in an incremental edit and compare with a cold build. Inject truncated facts, bad offsets and interrupted evaluation. Mutating a formerly read-only helper must invalidate every affected caller. Run [safe bytes](../seed/tests/safe_bytes.rs), [copy-on-write](../seed/tests/cow_sequences.rs), [Datalog](../seed/tests/cinch_datalog.rs) and the existing [metamorphic cases](relational-follow-ups.md#metamorphic-tests).

**Proposed performance gates.** Compare current walker, generated scan, generated index and hybrid on identical extracted fact sets. Also compare complete compiler builds with and without the selected replacement. Use the same host, seed, compiler flags, PGO profile, worker count and cache state. Alternate order, collect at least 11 paired runs for representative compiler jobs, and report paired ratios, median, p95 and bootstrap confidence intervals. Separate cold builds, warm no-op, single-helper edits and large recursive modules. Use [bench-compiler](../tooling/bench-compiler.sh), the compiler compiling itself and representative byte-heavy standard-library modules. Store baseline artifacts alongside the candidate. Treat unresolved noise as inconclusive.

* Count slots, edges, sinks, worklist pops, range visits, solver passes and fallback reasons. Require at most two speculative sweeps, N pops and M indexed edge visits for this plan. No quadratic allocation or heap object per derivation.
* Measure extraction, index build, solve, replay and materialization separately. Target at least 2× lower combined median analysis time on deep or cyclic workloads versus the current walker. On representative workloads require combined cost within 5% of the walker or an absolute regression under 0.1 ms per module. Include small modules with no byte parameters.
* Target at most 1% median end-to-end compiler CPU regression, 3% p95 wall-time regression and 3% peak RSS growth. Cap compiler text growth at 1%. Inspect optimized IR for row construction, dynamic dispatch and accidental copying of packed columns. Report bootstrap and regeneration cost separately.
* Hold rollout if correctness, coverage or compiler budgets fail. If solver time is negligible and extraction dominates, retain the current walker and use the relational rules for differential testing. Optimize the dominant phase before broadening the planner.

### Reproduction

The recorded Linux x86-64 run used an AMD EPYC 9V74, a four-CPU quota, Clang 20.1.8 at `-O2` and an existing Stage 3 binary with SHA-256 `0c8b4b905f6771c3821b853a7035a37695293c8d4d74858bad3036d75adb2952`. This was a standalone experiment with the available bootstrap binary. No compiler was rebuilt for these measurements.

```sh
python3 -B tooling/bench_relational_byte_plans.py build/bootstrap/stage3 --runs 9
```

The [driver](../tooling/bench_relational_byte_plans.py) uses the existing relational benchmark bundler and the stage directory's matching library metadata, object and runtime archive. It checks both executables under leak detection before collecting samples. Each of nine fresh benchmark processes runs every graph three times, rotating the order of the three plans. The table reports the median of 27 observations per plan. Monotonic clocks bracket each solve. Graph fabrication, output, answer checking, process startup and the leak-check run are outside the timing interval.
