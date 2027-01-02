# A typed relational IR for Cinch

[Follow-up measurements and decisions](relational-follow-ups.md) cover the recursive absence check, evaluator exhaustion, projection evidence and demand indexing.

## Why introduce a relational IR?

**Compiler architecture · Implementation and verification**

Original baseline [6988cb1c7](https://github.com/iand675/cinch/commit/6988cb1c73d4ef8973d9d22bd88a61997590bf23) · Builds on [Cinch-syntax Datalog](cinch-datalog.md)

A local list called `entries` once made a legal table rule look recursive. Renaming only the list made the error disappear. The dependency analyzer had drawn an edge to a table with the same spelling. The evaluator understood that the list was local. Both passes were looking at the same program and answering different questions about what it meant.

**Decision.** Resolve relational references at the boundary with the source language. Carry each operation and its operands in a per-body intermediate representation (IR). A graph edge needs a definition, a recursive call needs a demand cell, and a probe needs a declared key and a compatible index. Each decision has different evidence requirements.

Stage 3 now uses this representation for dependency analysis, recursive lowering, compile-time queries, table producers and static probes. The IR operates before full type checking. It retains declared types, nominal record owners, typed keys, lexical binding information and source locations. General scalar expressions still belong to the host evaluator and the ordinary checker validates generated declarations. [Implementation details and limits](#migration-in-six-increments) describe the boundary.

### What has already landed

| Change | Result on main |
| --- | --- |
| [#422 · Datalog](https://github.com/iand675/cinch/pull/422) | Ordinary Cinch syntax expresses tables, recursive queries, typed attributes and compile-time insertion. Static tables can carry indexes. |
| [#423 · Semantics](https://github.com/iand675/cinch/pull/423) | Separate builder recognition from planning. Preserve argument boundaries and field equality. Require stable table contents before emission. Keep source order when a rewrite lacks evidence. |
| [#424 · Bindings](https://github.com/iand675/cinch/pull/424) | Use defining modules and lexical scopes for graph construction and evaluation. Use declared and expected types to reconstruct records. |
| [#425 · Documentation](https://github.com/iand675/cinch/pull/425) | Added the tutorial, reference and generated library pages. The migration updates their promises about allocation, membership and convergence. |
| [#427 · Extended Datalog](https://github.com/iand675/cinch/pull/427) | Added provenance, finite total tables, equivalence classes, composite indexes and editor information. These features landed during the migration. |

### What changed after the initial fixes

At the baseline, query definitions still carried general expression bodies. Graph construction and optimization walked those expressions independently. Today the [query definition](../compiler/cinch/rel/types.cinch) retains an elaborated program. A new application form needs one interpretation of the binding and argument structure. Changing a diagnostic spelling can no longer select a different solver.

## One query through the compiler

The following example uses two nominal types with the same fields. Two people commented on post 7. The program checks that the query counts two distinct authors.

```cinch
import data/query as query
import data/table (Open, Table, open)

data PostId = { id: Int } deriving (Eq)
data UserId = { id: Int } deriving (Eq)
data Comment = { post: PostId, author: UserId } deriving (Eq)

comments: Table Open Comment
comments = open

meta insert comments
  [ Comment { post = PostId { id = 7 }, author = UserId { id = 21 } }
  , Comment { post = PostId { id = 7 }, author = UserId { id = 34 } }
  ]

query authors-of: PostId -> query/Query UserId
authors-of post = do
  comment <- query/by (.post) post comments
  pure comment.author

main: Int
main =
  let authors = authors-of (PostId { id = 7 })
  in if query/count authors == 2 then 0 else 1
```

### The logical plan

```text
$0 = parameter post                               PostId
%0 = scan @comments                               rows of Comment
%1 = restrict %0 where Comment.post equals $0      rows of Comment
%2 = project %1 through Comment.author             rows of UserId
```

The plan above is illustrative. The example itself ran on the self-hosted Stage 3 compiler. For post 7 the two projected values are `UserId 21` and `UserId 34`, written here in abbreviated form. Neither author can serve as the post argument simply because both types contain an integer field called `id`.

A renamed import of `data/query.by` should elaborate to the same restriction. A local function named `by` remains an ordinary call. This plan has one positive dependency on `comments`. The caller applies `count` after the query. No index is implied by the equality predicate.

## Compilation stages and their contracts

A derive rule can generate an instance that ordinary type checking needs. Requiring a fully checked program before running that rule would introduce a cycle. The compiler needs an early, restricted elaboration step for inputs to generation and a later check of the expanded program.

```text
Source declarations and imported interfaces
  -> resolve headers, binders and relational signatures
  -> elaborate the relations needed for generation
  -> collect declared row and key types and check dependency cycles
  -> evaluate strata and reify generated declarations
  -> select static probes and retain type-checking witnesses
  -> resolve and check the expanded program, then lower to Cinch Core
```

| Stage | What the next stage may assume |
| --- | --- |
| Resolve declarations | A resolved reference names its owner or local binder. Unresolved references retain source syntax and locations. |
| Elaborate operations | Each recognized operator has a declared meaning. Unknown helpers retain ordinary call semantics. Each scalar expression has an explicit scope. |
| Check dependencies | A negative observation cannot depend on its own recursive component. The graph includes reads through first-order helpers. |
| Schedule and evaluate | Every required lower stratum has completed. Each recursive component has an accumulation rule and a convergence policy. |
| Reify and plan | A specialized probe requires a declared key and an emitted index. The compiler retains ordinary calls when evidence is missing. |
| Check and lower | The ordinary checker validates generated code, original table initializers and insertion witnesses before lowering. |

### When information is missing

An unknown row schema blocks the static probe. Guessing a constructor from field names would turn a missing fact into an incorrect one. The final checker still needs the original expressions. Otherwise, a table that evaluated to an empty list could hide a type error in its initializer.

Future caching across rounds of generation would need to account for new declarations, invalidate affected summaries and preserve checks on generated code, ownership, effects and proofs.

## Identity and storage

**Incidental representation** is information that happens to be available, such as a printed spelling or field order, but cannot establish the identity a particular decision requires. A diagnostic can display a short name. A graph edge needs the declaration that name selected.

| Compiler question | Evidence to carry |
| --- | --- |
| Which table or query is this? | Resolved definition, including its owner, mapped to a typed local handle. |
| What does this variable denote? | A lexical binder ID or a resolved global reference. Qualified names retain their owners. |
| Which field is projected? | Declaring type, field name and declared field type. |
| Are two recursive demands equal? | Defining module, query name and an ordered tuple of argument values. The evaluator compares the tuple before assigning a memo slot. |
| Are these rows equal? | The equality required by the operation. For structural records, compare corresponding fields independently of presentation order. |
| Which index matches a probe? | Table identity and a whole-row, single-field or ordered pair key. Render a label only when calling the table library or explaining a plan. |
| What identifies a generated binary literal? | Its exact bytes, including embedded zeros. The [index encoder](../compiler/cinch/rel/index.cinch) freezes the finished buffer once. [Measurements](relational-follow-ups.md#what-changed-in-index-compilation) compare it with the former list of integer expressions. |
| What would a persistent cache need? | Stable interface identity, dependency versions and applicable check results. Rebuild local handles on import. |

### Two cases that a printed key cannot distinguish

The calls `labels "a|b" "c"` and `labels "a" "b|c"` both produce `a|b|c` if their arguments are joined with a bar. A worklist keyed that way silently loses reachable rows. The [regression program](../seed/tests/cinch/cinch_datalog/query_argument_identity.cinch) needs both calls in one solve. Structural keys preserve arity, argument order and value boundaries.

### Physical layout inside the compiler

Each [program](../compiler/cinch/rel/ir.cinch) numbers its nodes in post-order. A child ID always precedes its parent. Recursive calls point to query definitions, so cycles live in the dependency graph. Table and query IDs wrap qualified definition keys. Binder IDs count outward from the innermost binder. Node IDs are local to the body.

Following the [compiler storage design](compiler-soa-architecture.md), the builder appends operand ranges to a packed column and child IDs to a shared pool. It freezes the column at the end of elaboration. Operations and original expressions occupy separate immutable arrays. The span table supplies diagnostics. The compiler retains source expressions for scalar evaluation, unspecialized calls and type-checking witnesses.

## Dependencies and fixed points

A dependency edge points from a consumer to the relation it reads. Attach the source occurrence, the operation that determined the edge and its polarity. A diagnostic can then explain the path through a cycle, including the original import alias.

```text
unreachable  -- negative through none? -->  reachable
reachable    -- positive --------------->  edges
reachable    -- positive --------------->  reachable
```

Compute strongly connected components (SCCs) and schedule dependencies first. The positive self-edge permits recursive reachability. If `reachable` also depends on `unreachable`, the negative edge falls inside the component. Reject that cycle with `E-QUERY-STRATIFY` for queries or `E-META-STRATIFY` for compile-time rules.

### What happens when inputs grow?

| Operation | Condition for recursive evaluation |
| --- | --- |
| Union, projection, positive join | Adding rows preserves prior results under set inclusion when the scalar operations are stable. |
| Filter or helper call | Account for every relation the predicate or helper reads. A filter that tests absence can invalidate prior rows. |
| Existence and absence | `any?` increases and `none?` decreases as rows arrive. Negation reverses a known direction. Only increasing observations may depend on the same component. |
| `one`, `count`, grouping and collection | Evaluate the observed relation to completion in a lower stratum. Negation cannot remove this requirement. |
| Lattice summary | Carry the ordering, identity and merge operation. A decreasing numerical minimum can represent increasing information under a reversed order. |

A wrapper around `none?` can conceal a negative edge. Analysis follows saturated first-order source helpers in their defining module. It carries the caller’s reads through formal parameters and adds reads captured by the body. The [capture](../seed/tests/cinch/cinch_datalog/helper_capture.cinch) and [forwarding](../seed/tests/cinch/cinch_datalog/helper_parameter.cinch) tests show both cases. For a recursive group, [stratification](../compiler/cinch/rel/stratify.cinch) solves the summaries together until no argument or captured read gains a new direction. Opaque higher-order calls remain outside this analysis.

### Completion is a separate obligation

Monotonicity alone does not ensure finite convergence. Both the compile-time query memo and the outer table loop require a stable round. If rows are still being added at round 128, it reports `E-META-CONVERGENCE` and emits no partial table. A long finite chain can hit this limit. The [finite recursive demand](../seed/tests/cinch/cinch_datalog/query_finite.cinch) requires more than the former 64 rounds. The [unbounded version](../seed/tests/cinch/cinch_datalog/query_unbounded.cinch) must be refused. Runtime library solvers have separate budgets.

Within a round, running out of expression fuel reports `E-META-FUEL` at the operation that failed. The evaluator preserves the first diagnostic through guards, demand calls and tracked rows. A failed solve discards its pending table changes and derivations. Empty lists and unit values retain their ordinary meaning.

## Evaluation and physical planning

The logical program supports a compile-time interpreter and runtime planning. Both use the same operation names and resolved table identities. The interpreter compares compile-time values. The runtime probe checks candidate keys with the ordinary equality operation.

### A small logical vocabulary

| Operation family | Information the IR retains |
| --- | --- |
| Scan, singleton, union | Source identity and known row schema for table reads, with operand order preserved. |
| Restrict, project, bind | Input expression, scalar expression or projection, introduced binder and captured references. |
| Query call | Target definition and argument slice. Recursive calls refer to a definition, never a rendered call string. |
| Aggregate, existence, negation | Operation kind, input IDs and dependency behavior. The enclosing program can also carry a declared signature. |

The interpreter evaluates a stratum to completion and reifies its rows using the declared schema. For the example, `Comment.post` expects a `PostId` and `Comment.author` expects a `UserId`. The ordinary checker supplies the expected types for nested literals.

### Choosing a plan for the consumer

| Candidate | Eligibility and cost |
| --- | --- |
| Sequential scan | The reference path visits all n comments. It preserves the original evaluation order. |
| Indexed lookup | Requires a compatible index on the resolved field and matching equality and hash behavior. Expected work is proportional to one lookup plus candidate rows, including collision checks. |
| Fused first result | Only a consumer that requests the first row can qualify. Preserve ordering, emptiness, projection behavior and evaluation of the key exactly once. |

The example calls `count`. Stopping after the first match would return 1 instead of 2. Its nominal post key also needs suitable index support. The compiler may safely choose a scan even though the predicate is equality.

The [planner](../compiler/cinch/rel/physical.cinch) can select `by-index` for all matching rows, `one-by-index` for the first row or `member-index` for scalar membership. It preserves guards and leaves a computed projection in the original computation. A triangle shape alone cannot justify a solver that requires three keys to share one ordered domain. The [heterogeneous triangle](../seed/tests/cinch/cinch_datalog/heterogeneous_triangle.cinch) stays on the ordinary path.

### Composite keys and provenance

A composite lookup needs two ordered field identities. For example, `(method, path)` and `(method, tier)` are different projections of the same endpoint. The planner records each field and its declared type. Only the storage layer needs the encoded label `method+path`. A fused first match evaluates the pair once, checks both fields on each candidate and projects only the first matching row. The [composite test](../seed/tests/cinch/cinch_datalog/composite_csr_lookup.cinch) also checks a multi-row count and a manually written guard. The guard stays in source order.

A [total table](../seed/tests/cinch/cinch_datalog/total_table_finite.cinch) can use a dense ordinal only after validating its finite domain, coverage and uniqueness. [Equivalence tables](../seed/tests/cinch/cinch_datalog/equiv_union_find.cinch) use a separate index on canonical pairs. A change of representative matters even when the row count is unchanged.

[Provenance](../compiler/cinch/rel/provenance.cinch) follows the generator’s resolved table or query ID through restrictions. It records the first derivation of a fact, including the rule label and premise IDs. A round must stabilize the recorded facts as well as the table contents. Derived [diagnostics](../seed/tests/cinch/cinch_datalog/provenance_diag_witness.cinch) can then point back to the contributing facts. The editor and CLI derive probe descriptions from the same access decisions as lowering.

## Migration in six increments

| Increment | Implementation and boundary |
| --- | --- |
| 1. Resolve references | [Elaboration](../compiler/cinch/rel/elaborate.cinch) distinguishes table and query IDs, imported definitions, lexical binder distances and helper operands. Strict initializers see the preceding scope. Recursive groups see their own bindings. |
| 2. Elaborate operations | [The logical program](../compiler/cinch/rel/ir.cinch) stores operations and source expressions in separate immutable arrays. A frozen operand-range column indexes a shared pool of child IDs. Spans live in a separate table. A saturated library call has one operation regardless of `$`, `\|>` or curried syntax. |
| 3. Check recursion | [Stratification](../compiler/cinch/rel/stratify.cinch) derives positive and negative edges and runs Tarjan. [Recursive lowering](../compiler/cinch/rel/plan.cinch) selects a summary from the operation producing the result. Semi-naive variants redirect resolved recursive generators by node ID. |
| 4. Evaluate and reify | [The interpreter](../compiler/cinch/meta/eval.cinch) threads query state through generators. [The engine](../compiler/cinch/rel/engine.cinch) schedules inserts, closed tables and list initializers, checks for stability and reifies rows. The original initializer and insert witnesses remain available to the checker. Legacy rule bodies retain their rule-specific interpreter. |
| 5. Plan physical execution | [Runtime preparation](../compiler/cinch/rel/runtime.cinch) prepares each clause once. The same candidate requests the column, checks that the slab was actually emitted and explains the choice. [Residualization](../compiler/cinch/rel/residual.cinch) restores source syntax around replacements. |
| 6. Inspect and measure | [Plan inspection](../compiler/cinch/meta/schema.cinch) reports the chosen access and fallback reasons. The [benchmark](../tooling/bench_relational_probes.py) checks the computed total and measures time and allocation traffic. |

### Inspecting a choice

Run these commands from the repository root with a built Stage 3 compiler.

```sh
casefile=seed/tests/cinch/cinch_datalog/first_and_membership.cinch
build/modules/cinch meta stats --explain-plan projected "$casefile"
build/modules/cinch meta stats --explain-plan filtered "$casefile"
build/modules/cinch meta stats --explain-plan scan "$casefile"
build/modules/cinch meta stats --explain-plan contains "$casefile"
```

`projected` can read only the first matching row. `filtered` must test the guard on subsequent candidates, so its inner probe returns all matches. `scan` takes the table as an argument and lacks static evidence. `contains` has a whole-row key. Standalone inspection sees the file and its direct library imports. A dependency supplied only by an external package can lack the evidence available during a full build.

### What the representation does not prove

The early IR preserves known declarations and obligations. Full type, effect and ownership proofs still come from the normal compiler. The planner uses a small set of direct, side-effect-free projections and requires successful slab emission. It does not infer a key type from observed rows, move guards, lift arbitrary equalities into joins or select the triangle solver automatically. Cross-compilation caching of relational programs and summarized effects of opaque imported helpers require additional work.

## Verification and release criteria

The most useful regression tests vary one irrelevant detail while holding the intended computation fixed. Pair each with a control that changes meaning. This catches implementations that become so permissive that they lose real dependencies.

| Test | Required observation |
| --- | --- |
| [Local binder](../seed/tests/cinch/cinch_datalog/lexical_edges.cinch) and [strict initializer](../seed/tests/cinch/cinch_datalog/lexical_initializer.cinch) | Renaming the local list preserves results. A table read in its own shadowing initializer still creates a real edge. |
| [Imported definitions](../seed/tests/cinch/cinch_datalog/imported_relations.cinch) and [renamed calls](../seed/tests/cinch/cinch_datalog/renamed_relations.cinch) | Aliases preserve ownership. Two modules exporting the same member remain distinct. |
| [Renamed negation](../seed/tests/cinch/cinch_datalog/renamed_negative_cycle.cinch) and [ordinary count](../seed/tests/cinch/cinch_datalog/ordinary_count.cinch) | The alias retains its negative edge. The user function gains no aggregate behavior from its spelling. |
| [Nominal fields](../seed/tests/cinch/cinch_datalog/nominal_fields.cinch) and [reordered fields](../seed/tests/cinch/cinch_datalog/open_keyed_idempotent.cinch) | Same-shaped types remain distinct. Equivalent inserts remain idempotent. |
| [Finite chain](../seed/tests/cinch/cinch_datalog/meta_finite_chain.cinch) and [unbounded chain](../seed/tests/cinch/cinch_datalog/meta_unbounded_chain.cinch) | The first yields every reachable row. The second reports exhaustion without emitting partial results. |

### Differential testing

The [lookup corpus](../seed/tests/cinch/cinch_datalog/first_and_membership.cinch) compares indexed and generic paths on hits, misses, duplicate keys and deliberately colliding hashes. The Stage 3 test checks the actual calls in the user functions. For additional operators, run the same program through the interpreter, the generic runtime path and each eligible optimized plan. Compare typed results, multiplicity, observable order, diagnostics and effect traces. Normalize order only where the language permits it. Exercise empty inputs, duplicate keys, collisions, skewed joins and helpers that capture other relations.

### Measured lookup behavior

The [reproduction script](../tooling/bench_relational_probes.py) builds the [same workload](../benchmarks/stdlib/relational-probes.cinch) with each supplied compiler. It makes 100,000 first-row lookups and 100,000 membership tests over 32 rows, including 20% misses. It checks the full result, samples allocations in a separate process, and reports medians over nine timed executions for this run.

```sh
python3 tooling/bench_relational_probes.py --runs 9 /path/to/previous/cinch build/modules/cinch
```

| Local Linux x86-64 run | Previous planner | New planner |
| --- | ---: | ---: |
| Fused first and indexed membership in LLVM | Neither | Both |
| Allocated bytes | 80,802,661 | 11,522,661 |
| Allocation blocks | 3,520,015 | 720,015 |
| Peak live bytes | 2,673 | 2,541 |
| Median process CPU time | 96.4 ms | 22.7 ms |
| Median elapsed time | 120.9 ms | 23.3 ms |
| Compiler emission, single run | 16.7 s | 22.0 s |

The pre-migration compiler and the merged implementation both used the revised standard library including #427, the same base objects and Clang at `-O2`. The new compiler selected both specializations together, so this measurement cannot separate their individual contributions. The combined workload allocated 85.7% fewer bytes. Both runs reported zero leaked blocks. Timings varied under concurrent compiler builds and tests. This workload ran faster in this sample. Recheck timing in isolation before drawing conclusions about runtime or compiler performance. The workload does not measure large joins or demand growth.

### Evidence for the starting point

The [#424 tree](https://github.com/iand675/cinch/commit/43e0e2de5e4328a07e844c1c20543e4f05727d9c) passed 855 Rust library tests, 20 seed Datalog tests and 77 targeted Stage 3 tests with no reported leaks in the targeted runs. Bootstrap reached a Stage 2–3 fixed point and passed smoke, interface and changed-source checks. Repeat these checks for each relevant change. These results establish the starting point. Each new pass needs its own equivalence tests.
