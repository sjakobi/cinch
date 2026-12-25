# Compilation, interfaces, and performance

This document covers Cinch's compiled module interfaces (`.cinchif` and `.cpk`), executable library objects, incremental and modular compilation, and the architectural choices that govern compilation speed.

Normative module rules live in [`specifications/modules-and-compilation-specification.md`](../specifications/modules-and-compilation-specification.md). Compilation modes and compile-time vs. runtime tradeoffs live in [`compilation-modes.md`](compilation-modes.md). User documentation lives in [`reference/07-modules-and-packages.md`](../reference/07-modules-and-packages.md) and [`reference/18-artifacts-and-incremental.md`](../reference/18-artifacts-and-incremental.md).

---

## 1. Compiled interfaces (`.cinchif` and `.cpk`)

The seed (`seed/`) writes and reads **interface schema 12**; the self-hosted compiler (`compiler/`) still writes **schema 10** until its side of schema 12 lands ([`interface-checking.md`](interface-checking.md) section 3.1), so neither reads the other's interface packages in the meantime. Both use **runtime ABI 10**.

### Contract vs implementation separation
A `.cinchif` file records a module's complete checked public contract in canonical JSON:
- Module identity, imports, parameter signatures, and instantiation units (`unit_id`).
- Exported types, constructors, schemes (including Rank-N polytypes, refinements, and dependent indices), fixity tables, classes/signatures, and instances (with cross-module coherence metadata).
- Verified contracts: safety assertions (`#[no-alloc]`, JPL profile), class laws, assumptions (`assumptions.declared`), foreign ABI contracts, and data-parallel kernel eligibility (`cpu_parallel`/`gpu_metal`).
- `iface_hash`: a 64-bit FNV-1a digest over the canonical contract projection with `source_hash`, `compiler`, and `units` cleared. Body-only edits that preserve the contract keep the same `iface_hash`, enabling early-cutoff incremental builds.

### Packed interface closures (`.cpk`)
Loading hundreds of individual JSON `.cinchif` files per invocation dominated cold frontend startup. A `.cpk` file packs an entire transitive dependency closure into a single memory-mapped binary archive with an indexed header table and canonical payloads, validated up front before parsing so operator fixities and dependency hashes are authenticated in one pass.

---

## 2. Executable library objects

Cinch supports two distinct object-linkage mechanisms so clients do not re-compile and re-emit the entire base library or installed dependencies on every build:

1. **Installed package objects (`--package-object`):** `cinch build`, `cinch run`, and `cinch jit` accept prebuilt `package.o` artifacts produced by `cinch pkg install`. The compiler validates the package's checked execution interface (`build/package.cpk` / `.cinchif`), emits external declarations for imported symbols, and links `package.o` directly.
2. **Standalone closed library objects (`cinch emit-object`):** emits a closed native object (`library.o`), its LLVM IR (`library.ll`), physical ABI manifest (`library.abi.json`), and packed interface closure (`.cpk`).
   - Because Cinch specializes generic functions by representation-class vector on demand, a library object cannot anticipate every concrete instantiation a future client might need.
   - `--object-roots roots.json` specifies the concrete specialization and dictionary roots to include in the object. If a downstream build requests a variant absent from the provider object, the compiler reports the missing roots in `requested-roots.json` (used by `compiler/pins/library-object-roots.json` and `compiler/pins/module-object-roots.json`).
   - Because ABI 10 uses self-describing block headers (no layout tables), library objects link with zero layout registration or cross-object numbering conflicts.

---

### Returned callbacks in object summaries

A self-hosted library can report where an exported factory gets the
environment of a returned partial application. The optional
`lss.ret_capture_params` array has one row per `ret_targets` triple, in
the same order. Each row lists zero-based factory parameter indices in
closure slot order. For a factory that returns either `shift delta` or
`scale factor`, with parameters `flag delta factor`, targets sorted as
`scale` then `shift` have rows `[[2], [1]]`.

The compiler checks every exit of a direct conditional tree. Each leaf
must name an eligible exported target and each captured value must come
directly from a parameter. If two exits use the same target and prefix
length, their ordered indices must agree. This follows by induction on
the conditional tree. Each leaf identifies its slots by binder identity,
and joining branches retains a projection only when either branch
returning that target guarantees the same projection. An unknown exit,
computed capture or conflicting projection prevents a closed summary.
This argument covers recognition of the projection. It grants no right
to duplicate effects, skip factory evaluation or borrow beyond a lifetime.

The existing target triples and calling convention are unchanged. Older
objects have no projection. Malformed projection lengths or indices
discard the optional summary. The relation belongs to the checked
object and its interface identity. A changed implementation can change
this relation even when every public type stays the same. Consumers
must use the matching object package and keep generic dispatch when
the relation or target is unavailable.

The `imported_callback_capture` tests in `seed/tests/fold_loops.rs`
exercise target order, reversed slots, ambiguous and computed captures,
a renamed client and a rebuild that swaps the parameter indices.
The seed runs the client checks. The selected self-hosted compiler
also emits the package whose metadata the tests inspect.

### Calling an imported callback after a join

An imported monomorphic factory call contributes a finite set of pairs
`(worker, captured prefix length)`. The analysis unions whole pairs at a
join. The worker's exported word ABI determines the layout of its prefix.
A nonempty prefix requires a complete capture projection. A missing row
widens the result to unknown. The projection is evidence about the closure
already returned by the factory. The caller still evaluates the factory.

For a closed set, evaluate the closure and arguments once in source order.
Select the worker by code pointer, also testing the prefix length if a
worker occurs with multiple lengths. Within the selected arm only, pass
the captured prefix followed by the new arguments. This is the ordinary
saturated application rule for that closure. Exhaustiveness justifies
using the last arm without another test. A worker need not occur in the
client source, so the generated call requests its base runtime unit and
checks arity and word classes using the existing external call lowering.

The ordinary closed dispatch limit is four targets. Existing closed webs
can admit twelve. Joining more than sixteen pairs discards the entire set.
Open sets containing captured imports, unsupported layouts and unsaturated
captured imports keep generic dispatch. These checks assume the producer
describes its returned closures truthfully and the runtime object matches
its checked interface. The argument leaves verification of the abstract interpreter
and ownership lowering open.

The `imported_layout_join` regression builds two factories separately.
It checks each branch's direct callee and slot indices for one versus two
captures and zero versus two captures, including renamed variants. The
seventeen-target fixture must still use generic application. None of these
rules permits removing the factory allocation itself.

### Invariant captures in recursive workers

A specialization key describes the callback code and prefix length. Values
in the prefix are runtime inputs. In particular, two calls with different
offsets can enter the same worker. The existing specialization pass already
produces one recursive worker for this case.

For a borrowed callback parameter in a single-clause word loop, the LLVM
emitter checks each self call for the identical binder at the same argument
position. It admits other uses of the binder only as direct closure slot
reads. Testing the layout, passing an alias, changing the argument or
calling through checked evidence prevents this optimization. The scan
relies on the preceding closure analysis to justify the field reads. A
guarded dispatch uses the callback in its guard and fails the scan.

Let `c₀` be the incoming closure. On the first iteration the argument
is `c₀`. If it is `c₀` on iteration i, every admitted back edge passes
that same value on iteration i + 1. The caller keeps this borrowed object
alive, and its captured words are immutable while it is live. Therefore
reading a slot at worker entry gives the value at every later use. The
read copies a word without taking ownership, even on an empty traversal.
Retains and releases still happen at the original uses. The cache belongs
to the current worker invocation and is keyed by the resolved LLVM operand
and slot. A different tail callee enters its own worker with a fresh cache.

The `recursive_callback_shape` test checks the loop and the result for
4,096 different offsets. Its controls replace the callback on each step
and join two layouts with different widths. The seed checks the programs
and Stage 3 additionally checks placement of the slot reads. The argument
above assumes correct closure analysis, ownership and lowering of the
back edges. It does not prove those compiler components.

### When a callback target set is complete

A helper can return a callback from an option even when its callers and
the two callback factories live in separate modules. In the
`lambda_targets` fixture the empty arm creates a one-word capture. The
other arms can supply that same target or a target with two captures.
Once the solver stabilizes, the consumer can branch on those two labels
and call each worker with its own layout. A third factory with an unknown
capture source forces generic application. None of these decisions depend
on the names of the factories.

Each round joins newly discovered flows into the current approximation.
An unchanged round establishes closure under the transfer rules, assuming
sound inputs and transfer functions. An iteration limit alone provides
no such evidence. A long chain of helpers can still add a target or reveal
a call through a parameter. Reversing the declarations can change how
many rounds that takes. Dispatching on a partial set can select a worker
with the wrong environment.

The self-hosted compiler checks convergence before specializing and
again after rewrites that invalidate the analysis. It discards tentative
rewrites that depend on unfinished analysis. If the final web analysis
runs out of rounds, earlier independently justified rewrites still stand.
Both compilers omit summaries for the analysis unit on export exhaustion.
Importers then lack permission to assume a closed return set or an
uncalled parameter. This can cost optimization opportunities for unrelated
functions in the same unit. The limit bounds analysis work and has no
bearing on the order or number of evaluations in the source program.

### Selecting a callback worker at loop entry

A factory can return a partial application of another module's public
worker. For monomorphic external uses, the summary writer checks the
provider's exported object symbol, single-word ABI and positive prefix
shorter than the worker arity. The same parameter projection check used
for local factories must succeed on all exits. The existing target record
carries the worker's original public identity, arity, width and parameter
indices. A private target or a computed prefix loses this fact. The object
ABI and CPK schema are unchanged.

After specialization, consider a monomorphic single-clause function with
variable patterns or ignored `Unit` arguments. Suppose its callback parameter has exactly two possible
code identities, both valid for a unary call, and every saturated self
call passes the identical variable at that position. The compiler builds
one entry test and two fresh copies of the body. It redirects self calls
in each copy to that same copy, then reruns flow analysis. The true and
false edges carry distinct singleton sets. Ordinary call lowering can now
select a direct target and the borrowed-loop rule above can load that
target's fields after the entry test.

The test observes the immutable code pointer of an already evaluated
argument, including when a traversal is empty. The exhaustive pair makes
the false edge unambiguous. Induction on the self calls preserves that
choice. Only the selected copy runs, with the original arguments, effects
and exit paths. Ownership analysis runs on the resulting program. This
argument assumes sound flow sets and valid closure representations.

A changing argument, open set or partial self reference prevents the
split. The pass skips opaque definitions and rounds where contification
invalidated the flow facts. It considers one parameter per definition
and caps duplication at eight splits per pass and 96 Core nodes per
original body. No split depends on a library name.

The `recursive_callback_shape` cases cover distinct layouts, alternating
targets and a producer, callback module and consumer compiled separately.
The rebuild test changes only the producer, forcing an unchanged consumer
through direct, generic and direct calls again in the same project.

### Versioning after a tag becomes static

Partial evaluation may specialize a tag while keeping an ignored `Unit`
parameter in the calling convention. The dispatcher can forward the sole
value of that type. The caller has evaluated the argument already, and
the wildcard introduces no binding, so no expression is replayed and no
resource needs to be duplicated. A wildcard of any other type still stops
the split. The callback itself must still be a named invariant variable.

In `version_pair`, both the callback and a tag pass into the fold. A
static tag in one caller context leaves a `Unit` slot. The other context
still takes a tag. Both can now enter distinct loop headers for the two
possible targets. The compiler does not assume that the tag determines
the callback. Only a separate proof of that correlation would allow a
single test to stand in for both decisions. The same size and clone
budgets apply across both contexts.

In `version_transfer` a back edge replaces the callback and flips the
tag. The identical-binder check fails, so the ordinary loop checks the
current closure on each trip. The callback and tag for this step still
come from the previous iteration. Both variants check the final sum and
run with renamed bindings in `versioned_callback`.

## 3. Incremental, parallel, and modular compilation

### Query-based incremental checking (`seed/src/query.rs`, `seed/src/incremental.rs`)
- Module compilation keys on source hashes, transitive dependency `iface_hash` values, target profile, and compiler/ABI versions in the local content-addressed store (`$CINCH_STORE`).
- Early cutoff: when a module's source changes without changing its `iface_hash`, downstream modules reuse their cached `.cinchif` and object artifacts without rechecking.
- Persistent server mode (`--serve-ir` in `compiler/`, `cinch jit --native-stage --serve` in `seed/`) keeps decoded contracts and validated object metadata resident in memory across edit-save cycles.

### Modular parallel compiler builds (`tooling/module-build.sh`)
For rapid iteration on the self-hosted compiler without running the full single-module bootstrap chain, `tooling/module-build.sh` compiles the `compiler/*.cinch` module graph one module at a time in parallel against its imports' interfaces, caching per-module objects by content and discovering missing specialization roots automatically. Its implementation is the std-only Rust `tools/cinch-tooling` crate, sharing packed interfaces and IR sharding with `cinch-bootstrap`.

### Deterministic IR sharding and PGO (`tooling/shard_ir.py`, `tooling/bootstrap.py`)
Compiling a monolithic multi-hundred-megabyte LLVM `.ll` file sequentially in `clang` was the primary wall-time bottleneck of the bootstrap chain:
- **Deterministic IR sharding:** above `-j 1`, `tooling/shard_ir.py` partitions functions by module prefix into `K` balanced shards (grouping `.app`/`.clo`/`.blk`/`#tail` companions together, inserting `declare`/`external` stubs and duplicating `internal` definitions as needed), compiles shards in parallel, and links objects in deterministic shard order. Because the partition is a pure function of IR text and `K`, Stage 2 and Stage 3 remain byte-identical.
- **Profile-guided optimization (PGO):** Stages 2 and 3 link with `-fprofile-generate` -> toolkit training workload -> `llvm-profdata merge` -> `-fprofile-use` by default (`--no-pgo` disables). Shards compile from content-addressed paths (`build/bootstrap/shards/<ir-digest>/`) so Clang's path-sensitive profile matching reproduces byte-identical binaries between Stage 2 and Stage 3.

---

## 4. Compilation performance architecture

Key algorithmic improvements that brought self-compilation down by more than an order of magnitude (from ~28 minutes to ~2–3 minutes per stage):

- **Undo-log unification:** replaced quadratic snapshot-copying during trial unification in `seed/` with a rollback trail.
- **Decision-tree pattern compilation:** eliminated fallthrough-row duplication across constructor branches (cutting compiler IR size by ~6x).
- **Direct AST/Type carriers & interning:** eliminated repeated JSON serialization round-trips in `compiler/` (giving `Kind` a direct `UType` field via mutual data groups), interned names (`Symbol`), and indexed per-module unit/export symbol tables instead of linear scans.
- **Per-thread small-object runtime & release-profile linking:** linking the `--release` `cinchruntime` with size-classed thread-local heaps cut runtime allocation cost from ~1,800 to ~118 instructions per block and dramatically lowered peak live memory.
- **Compact per-function apply stubs:** replaced per-arity apply-stub fan-out with one stub per closure-taken unit.

### Direct Native SoA & `RAGreedy` fast path
For sub-15 ms self-compilation and sub-70 ms cold stdlib compilation without invoking Clang, `ld64`, or `codesign`, Cinch also includes a flat Structure-of-Arrays (SoA) native pipeline (`tools/cinch-stage4/` and pure-Cinch `compiler/selfhost/`) using LLVM `RAGreedy`-style register allocation, stack-slot coloring, direct AArch64/x86-64 emission, and in-process Mach-O/ELF64 linking (plus `MAP_JIT`). See [`compilation-modes.md`](compilation-modes.md) for the exact pipeline breakdown and tradeoffs against LLVM `-O2`/`-O3` + PGO release builds.

### Remaining speed work
- Porting full type/effect/verification/interface passes and multi-core `par-for` dispatch into `compiler/selfhost/`, and unifying the `compiler/cinch/` and `compiler/selfhost/` trees.
- Resident frontend (`.cpk` in-RAM) and binary-IR LLVM release daemons to eliminate per-module process churn on full LLVM release builds.
- Keeping `tooling/profile-build.sh` and `tooling/bench-compiler.sh` as the reproducible measurement harnesses across `hello`, `graph`, `symbols`, and `self` workloads.
