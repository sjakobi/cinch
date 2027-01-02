# Termination and complete answers in Cinch

**Design proposal · based on [the tree shipped in #445](https://github.com/iand675/cinch/commit/9c5f2ae8667908a42c4d099aa027540c6c03bcd9)**

Keep Cinch’s size-change checker and infer how a helper’s result relates to its inputs. Use a separate fixed-point algorithm for computations that progress by accumulating information. A resource limit can interrupt either algorithm. It cannot certify either result.

This proposal selects published algorithms and identifies the additional obligations for Cinch. The accompanying [executable model](../tooling/termination_model.py) tests the proposed rules on small inputs. The observations below come from the Stage 3 experiments and a review of the shipped code. The experiment tables describe that original revision. The sections on implementation and the [research log](termination-research.md) track subsequent changes.

| Problem | Algorithm to use | First acceptance test |
|---|---|---|
| Recursive cycles | Retain Lee, Jones and Ben-Amram’s size-change termination (SCT) | Preserve the proof when a mutual call passes the same input along one edge and a tail on the return edge |
| A helper hides a smaller argument | Use the finite refinement solver from *Liquid Types* on result fields | Accept `peel` returning the tail, reject a helper that can return the parent |
| A combinator calls a recursive visitor | Adapt Slind’s contextual call extraction as described by Krauss | Prove the visitor sees only children, including when a fresh list holds them |
| A finite set of facts grows | Use Apt’s generic chaotic iteration algorithm (CI) | Prove termination of the stratifier’s `settle` and compare against full rounds |
| A recursive query keeps a minimum | Use Flix’s lattice semantics and check the actual update operator | Return the stable minimum or report exhaustion. Check aggregate pushdown separately |

## Implementation and limits

The [runtime solver](../packages/stdlib/prim/rel.cinch) distinguishes closure from exhaustion. A native resource failure exits with status 73 and `E-QUERY-CONVERGENCE`. The finite countdown below is a regression for the failure path, even though its mathematical fixed point exists.

The [termination pass](../compiler/cinch/infer/termination.cinch) collects local calls, imported divergence, direct effects and nested groups in one worklist traversal. Path-sensitive call collection visits nested definitions without a depth cutoff. A reverse graph walk starts at actual divergence roots, including unproved annotated components. An annotation outside their reach is an error (`E-REDUNDANT-DIVERGES`). Starting propagation at every annotation would let a redundant annotation justify itself.

The [structural pass](../compiler/cinch/logical.cinch) uses a [finite qualifier solver](../compiler/cinch/logical/results.cinch) for single-clause local helpers with simple value parameters. Recursive singleton components can establish conditional result facts by induction on returning calls. Tuple fields and constructor payloads carry separate comparisons. Each return contributes the comparisons it proves and branches intersect those comparisons. Nullary constructors contribute no field obligations. Unknown expressions lose evidence. A rebuilt result receives no new strict fact. Constructor reconstruction requires matching binders in order, since two siblings may both be strictly smaller than their parent and still differ. The pass uses the existing resolved base combinators and the standard list identity conversion. Inferring arbitrary callback contracts, checking arbitrary helper chains and serializing summaries remain future work.

The [list measure check](../compiler/cinch/infer/termination/list-metrics.cinch) can also prove strict descent through a rebuilt spine or a nested optional result. It checks all recursive calls against a single measure. The [research log](termination-research.md#checking-list-contracts-against-their-definitions) gives the invariants for splitting, compression and row traversal. These arguments establish progress of the recursion. [Callback termination](termination-research.md#should-divergence-be-an-effect) is a separate condition.

The [stratifier](../compiler/cinch/rel/stratify.cinch) uses synchronous batches of invalidated rules. Discovery records each helper's readers at its applied arity. Lookup distinguishes a missing helper from a known helper whose current summary is empty. With discovery fixed, each transfer reads immutable syntax, maps directions over existing facts, unions reads and substitutes actual arguments for formals. Each operation preserves inclusion. A batch uses one snapshot, so a change can first affect a reader in the next batch. A skipped reader would see the same inputs as on its last visit. This gives the same facts and first witnesses as full rounds, including on self-edges.

To compare checking performance, run `python3 tooling/bench_termination.py BASE.cpk BEFORE AFTER --case direct` with equivalent build profiles. The phase timer includes all checking after parse. Use `--case helper` with compilers that accept extracted descent.

### Initial measurements

The Rust seed and the self-hosted compiler now agree on the [structural regressions](../seed/tests/cinch/termination_regressions/structural_results.cinch). Both reject the mixed return, a visitor that receives its parent, a shadowed combinator, a call hidden in a local group, a reconstruction from the wrong sibling and an invalid explicit decrease under 180 nested applications.

The following medians are from a single Linux CPU in the development workspace. Both binaries used the same interface package. The comparison binary already included the query exhaustion fix. Direct runs alternated compiler order over nine samples per size. The helper case used five samples and generates a separate helper for each recursive function. The earlier checker rejected that case.

| Recursive functions | Direct before | Direct after | Extracted helper after |
|---:|---:|---:|---:|
| 32 | 136 ms | 124 ms | 149 ms |
| 128 | 236 ms | 229 ms | 296 ms |
| 512 | 704 ms | 675 ms | 1,095 ms |

Use `taskset -c CPU` on Linux to give both compilers the same single CPU. Measurements include post-parse checking for the module. The direct distributions overlap and shared-CPU timings varied substantially. These results establish a scale for the new cases. A claim about checker speedup would need isolated phase measurements, representative modules and adversarial mutual recursion. The cold 459-module Stage 3 rebuild also exceeded the repository CPU and RSS baselines. Its 1,315 CPU seconds and 2.46 GiB peak RSS include other compiler work. Keep those warnings visible until comparable builds explain the cost.

For real code, use `--module compiler/cinch/parse.cinch --runs 7` with a single interface package containing both base and compiler dependencies. These measurements used the same prebuilt snapshot for both versions, with the entry module omitted. Each test compiled the same source with both binaries on one CPU.

| Compiler module | Before, median ms | After, median ms |
|---|---:|---:|
| `core/sct` | 744 | 773 |
| `parse` | 2,722 | 3,018 |
| `anf/lower` | 1,279 | 1,305 |
| `meta/eval` | 5,366 | 4,980 |
| `temporal-mc` | 2,978 | 2,986 |
| `runtime-ir/expr` | 13,768 | 15,275 |

The largest median increases were about 11% for parsing code and runtime expression lowering. All six pairs had overlapping sample ranges. Profile those two inputs with separate timers for call collection, result inference and SCT closure before attributing the difference to any one pass.

### Follow-up on the two slower modules

Sampling the checker on `parse` and `runtime-ir/expr` pointed to structural multiplicity checks. Each use of a value can ask whether its type permits dropping or duplicating it. In the runtime expression module alone, 2,228 root queries for `Writer` accounted for about 6.7 million visits to type nodes. Repeating that traversal was expensive even though an individual walk already tracks visited nodes.

[The multiplicity index](../compiler/cinch/typing/mult.cinch) computes the result once for each eligible signature domain in a closed typing context. For a nominal type it uses the resolved constructor name. For a unary application of kind `Type -> Type` to a named type it uses both resolved names. `Box Ticket`, `Box Int` and `Label Ticket` therefore have distinct entries even when the last type ignores its parameter. The [positive](../seed/tests/cinch/type_multiplicities/closed_domains.cinch) and [negative](../seed/tests/cinch/type_multiplicities/closed_domains_refused.cinch) fixtures check that only the first requires a linear arrow.

Each entry starts with an empty visited set, the ordinary root budget and no local parameter restrictions. An inner walk can have a different budget or visited set. A uniqueness proof has a different rule for unknown results. These queries bypass the index, as do locally restricted parameters and unindexed forms. The existing certificate for modules with no nominal restrictions still skips the structural walk entirely.

The table compares Stage 3 immediately before this change (`8fef7052a`) and after it (`37a30125c`). Each pair used the same module, interface snapshot, CPU affinity and build profile, alternating compiler order. Other work ran concurrently on separate CPUs. Times are medians for the post-parse checking phase. Compare within each row because system load differed from the earlier measurements.

| Compiler module | Runs per compiler | Before, ms | After, ms |
|---|---:|---:|---:|
| `parse` | 7 | 3,014 | 2,301 |
| `runtime-ir/expr` | 7 | 16,869 | 3,458 |
| `core/sct` | 5 | 702 | 669 |
| `anf/lower` | 5 | 1,460 | 828 |
| `temporal-mc` | 5 | 3,096 | 2,089 |
| `meta/eval` | 5 | 5,000 | 2,615 |

The sample ranges for the two targeted modules were disjoint. A separate instrumented comparison counted roughly 85% fewer type visits in `parse` and 94% fewer in `runtime-ir/expr`. The uninstrumented full Stage 3 rebuild still exceeded the repository CPU and memory baselines at 716.5 CPU seconds and 2.45 GiB peak RSS. Those thresholds are unchanged.

For 512 generated directly recursive functions, the initial seven-run median rose from 598 to 625 ms. An isolated 21-pair repeat gave 472 to 492 ms. The updated compiler was faster in 10 of those 21 pairs and the mean fell from 597 to 582 ms. A smaller structural walk (about 11,800 visits down to 2,600) did not yield a reliable time saving on this workload. With 512 extracted helpers the seven-run median went from 901 to 872 ms. These measurements do not establish a general speedup for size-change termination.

## 1. What the existing checker already proves

At a call from `f` to `g`, a size-change graph records which arguments of `g` are smaller than or equal to arguments of `f` in a well-founded order. Compose graphs along paths. Every idempotent graph from a function to itself in the composition closure must have a strict edge from some position to itself. This allows an equal-size step in a cycle when other steps force descent. The criterion decides the abstract graph problem. Its applicability to a program depends on **complete call coverage and valid edges**. [Lee, Jones and Ben-Amram, *The Size-Change Principle for Program Termination* (POPL 2001)](https://researchprofiles.ku.dk/en/publications/the-size-change-principle-for-program-termination/) · [Ben-Amram and Lee, *Ranking Functions for Size-Change Termination II*, Theorem 2.11](https://lmcs.episciences.org/1000/pdf#page=6)

Cinch’s [`sg-valid-self` and `sct-verify-witness`](https://github.com/iand675/cinch/blob/9c5f2ae8667908a42c4d099aa027540c6c03bcd9/compiler/cinch/core/sct.cinch#L86-L207) implement this test. The module also credits the structural call matrices of [Abel and Altenkirch, *A Predicative Analysis of Structural Recursion*, §3](https://www2.tcs.ifi.lmu.de/~abel/foetuswf.pdf). Keep the existing closure algorithm and its explicit complexity limits. A failed criterion means that these graphs do not prove termination. Even the internal name `SctNonTerminating` should be interpreted with that qualification.

**Fix the input boundary first.** On the reviewed revision, [some reference and call walks](https://github.com/iand675/cinch/blob/9c5f2ae8667908a42c4d099aa027540c6c03bcd9/compiler/cinch/infer/termination.cinch#L372-L450) can return no calls or no evidence of divergence on exhaustion. The empty graph passes SCT. This combination warrants a coverage test. [#417](https://github.com/iand675/cinch/pull/417) removes those cutoffs from several walks. Preserve its coverage improvements and track its new `#[diverges]` visitors as candidates for recovered proofs.

Require a complete walk before issuing a proof. Missing a comparison means retaining the call with fewer edges. Missing a subtree means analysis is incomplete. Unknown reachability keeps both branches. A bounded optimization may stop at the last verified equivalent program. An incomplete proof attempt may defer to an independent proof that covers the entire obligation.

## 2. Infer a result refinement for an extracted pattern match

```cinch
peel: List Nat -> Option (List Nat)
peel xs = case xs of
  Nil -> None
  Cons x rest -> Some rest

walk: List Nat -> Nat
walk xs = case peel xs of
  None -> 0
  Some ys -> 1 + walk ys
```

| Argument of the recursive call | Stage 3 observed | Proposed |
|---|---|---|
| Tail from a direct match | Accepted | Accept |
| Local alias for the tail | Accepted | Accept |
| Payload of `peel xs` above | Rejected | Accept |
| Payload when `peel` returns `Some xs` | Rejected | Reject |
| Payload when it returns `Some (Cons x rest)` | Rejected | Reject |

Matching `Some ys` establishes how `ys` relates to the option. The missing proposition is `peel(xs) = Some(ys) ⇒ ys ≺ xs`. All three helpers terminate. Only the first establishes this postcondition.

### Adopt finite qualifier inference

Use the iterative weakening procedure from [Rondon, Kawaguchi and Jhala, *Liquid Types*, technical report, Figure 5 and “Step 2: Iterative Weakening”](https://goto.ucsd.edu/~rjhala/liquid/liquid_types_techrep.pdf). For numeric measures, follow the decrease obligations in [Vazou et al., *Refinement Types for Haskell*, “Explicit Termination Metrics”](https://goto.ucsd.edu/~rjhala/papers/refinement_types_for_haskell.pdf). The following restricted vocabulary, proof rules and interface to SCT are design choices for Cinch.

1. Begin with first-order, pure, nonrecursive local helpers whose totality is already established independently. For each constructor field in a result, start with every well-typed candidate `field ≺ argᵢ` and `field ≼ argᵢ`. The first denotes a proper structural subterm of a finite inductive value. The second includes equality. Use resolved argument positions after accounting for erased and proof arguments.
2. Generate an implication for each reachable return of that constructor. Its premises are the branch facts, checked helper contracts and constructor equalities. Its conclusion is the unknown conjunction of predicates on the returned field. A `None` return creates no `Some` obligation.
3. Start with all candidates. For each implication, remove every conclusion its premises cannot establish. Revisit dependent implications when a premise weakens. Each change removes a candidate from a finite set. Check the surviving implications again before exposing a summary. Check the helper’s termination separately. Only an inductively validated postcondition for returning calls may contribute to a later call. Inconclusive entailment loses the candidate. A partially processed solution is unsafe because it may still contain unchecked claims.
4. Instantiate the contract at the caller’s actual arguments, restricted to the matching result arm. Feed only validated comparisons into SCT. Keep the witness for diagnostics separate from the logical fact. A helper whose body changes must invalidate dependent proofs.

The first implementation can discharge structural implications by reachability. Collapse proved equalities between values, add a strict arc from each matched inductive parent to each actual child and close under transitivity. A path containing a strict arc proves descent. Use only facts justified on that path through the program. Refuse inconsistent or unsupported facts in this initial fragment. No general theorem prover is needed for the example. Cinch already has [measure and guard reasoning](https://github.com/iand675/cinch/blob/9c5f2ae8667908a42c4d099aa027540c6c03bcd9/compiler/cinch/infer/termination/arith.cinch#L723-L748) for the separate arithmetic obligations.

For `Some rest`, matching `Cons x rest` proves both candidates. For the parent and its exact reconstruction, only the weak candidate survives. A single reachable return of the parent eliminates strictness for that result field everywhere. No rule refers to the spelling `peel`. An explanation can point to the exact branch that defeated strict descent.

Keep the order consistent across composed edges. A freshly built list may be shorter without being a subterm. Such a proof needs a common length measure on the relevant cycle. Treat arithmetic as a separate domain with explicit range and overflow obligations. Never mix incomparable measures on the same thread of descent. Exclude cyclic data and codata from the inductive rule.

**Why this algorithm first?** The experiment loses information at a function result. Hyvernat’s constructor-sensitive SCT tracks more structure *inside recursive call arguments*, using bounded depths and weights. That is a good next experiment for failures involving nested projections and reconstruction. It still needs a way to interpret opaque helper results. Full sized types are also attractive if size bounds become part of the public type system, with additional admissibility obligations for higher-order types. [Hyvernat, *The Size-Change Termination Principle for Constructor Based Languages*, §1.3](https://lmcs.episciences.org/1003) · [Abel, *Semi-continuous Sized Types and Termination*](https://lmcs.episciences.org/1236)

## 3. Prove what a visitor can be called on

In a binary tree experiment, Stage 3 accepted `walk x && walk y` inside the branch arm. It rejected both `list/all walk [x, y]` and `list/all walk (children t)`. The freshly allocated list can be large. The relevant claim concerns each element sent to the callback.

Slind’s extraction algorithm, as presented by Krauss, derives recursive calls in a context supplied by proved congruence rules. Isabelle gives an unusually close example with `map` over subtrees. Its rule introduces membership in the input collection as a local assumption. [Krauss, *Automating Recursive Definitions and Termination Proofs in Higher-Order Logic*, §2.5](https://www21.in.tum.de/~krauss/papers/krauss-thesis.pdf#page=30) · [Isabelle function package, §§10–10.1](https://isabelle.in.tum.de/dist/Isabelle2025-2/doc/functions.pdf#page=19)

For Cinch, require two separately checked facts.

* **Producer.** Every member of `children(t)` is a proper subterm of `t`. Prove the element refinement for both `x` and `y`. The empty list discharges it vacuously. Returning `[t,y]` or returning `[Leaf]` from `Leaf` fails.
* **Consumer.** Every execution of `list/all f xs` invokes `f` only on elements of `xs`. Check the resolved implementation, including its recursive tail case. For a fold, distinguish the element and accumulator positions. Predicate-polymorphic contracts provide a way to express the element property once for all callers. [Vazou, Rondon and Jhala, *Abstract Refinement Types*, fold example](https://goto.ucsd.edu/~rjhala/papers/abstract_refinement_types.pdf)

Combining the two facts yields a strict self-edge for `walk`. Adapt the extraction procedure to **actual evaluation**. A function could evaluate `f parent`, discard the result and then return the same Boolean as `all f xs`. Equality of returned values alone misses that call. Check every possible invocation, including discarded computations. Reject unsupported escaping callbacks from this proof route. Key contracts by [the resolved binding and instance](https://github.com/iand675/cinch/blob/9c5f2ae8667908a42c4d099aa027540c6c03bcd9/compiler/cinch/logical.cinch#L545-L666). A user-defined function named `all` gets no privilege.

**First compiler test.** [`term-children`](https://github.com/iand675/cinch/blob/9c5f2ae8667908a42c4d099aa027540c6c03bcd9/compiler/cinch/core/syntax.cinch#L1124-L1194) can synthesize local references from index arguments. Those references are leaves, yet need not be literal subterms. Process them directly as leaves, or verify a rank that puts them below the producing nodes. Check coverage independently. A visitor returning an empty list everywhere terminates and misses every call. For deep inputs use an explicit stack and prove descent by the sum of remaining subtree sizes, without recomputing that sum at runtime.

## 4. Use a published worklist algorithm for finite saturation

[`settle` in the stratifier](https://github.com/iand675/cinch/blob/9c5f2ae8667908a42c4d099aa027540c6c03bcd9/compiler/cinch/rel/stratify.cinch#L51-L139) currently grows helper summaries in synchronous rounds. Use this as the first application of **generic chaotic iteration**. The domain is a product of ordered cells. Every update must be total, monotone and inflationary, meaning that the update can only add information. Apt proves least-fixed-point correctness for terminating executions and termination when the component orders have the finite chain property. [Apt, *The Essence of Constraint Propagation*, algorithm CI and Theorem 11, pp. 187–189](https://ir.cwi.nl/pub/17342/17342A.pdf#page=9)

For each already discovered helper and arity, use a set of facts keyed by `(formal, key, direction)`. Bound the possible formals and captured keys from the finite input bodies. There are four directions. The diagnostic path and source span are witnesses. Including either in identity would defeat the argument for a fixed finite set of facts.

```text
cells   ← bottom for each component
pending ← all transfer rules
while pending is nonempty
    take one rule out of pending
    compute its update on the current cells
    if any components strictly improve
        install the update
        enqueue every rule depending on a changed component
return Converged(cells)
```

Include the current rule if it depends on its own result. Use a set of pending rules. A no-change step removes one pending item. A changed step spends at least one previously missing fact. The lexicographic measure is `(number of missing facts, pending count)`. This specializes Apt’s proof. The measure is a proof device. The implementation need never enumerate missing facts or recompute their count.

**Before changing execution order**, prove that each transfer preserves inclusion, including argument substitution, captured reads and direction composition. Prove discovery and the local body walk terminate separately. Compare the new solver with the current full rounds on the same input. A different first witness can change diagnostic text. If diagnostics must be stable, choose a deterministic witness after solving or retain the existing round order. A proof of finite growth already helps the existing implementation even if scheduling stays unchanged.

## 5. Recursive minima need an order and a completion test

The [planner](https://github.com/iand675/cinch/blob/9c5f2ae8667908a42c4d099aa027540c6c03bcd9/compiler/cinch/rel/plan.cinch#L210) currently supplies 65,536 iterations. The [runtime solver](https://github.com/iand675/cinch/blob/9c5f2ae8667908a42c4d099aa027540c6c03bcd9/packages/stdlib/prim/rel.cinch#L1332-L1346) proves descent on fuel and returns the current cells when it runs out. With the compiler built from #445, [this example](termination-examples/runtime-convergence.cinch) returned `Some 2` for `countdown 65537`. Its minimum is `Some 0`.

```cinch
query countdown: Int -> Option Int
countdown n = q/min $
  q/singleton n <> do
    x <- countdown n
    q/guard (x > 0)
    pure (x - 1)
```

For each recursive group, establish a finite universe of demand keys and a finite ascending chain of improvements per key. Even Boolean cells can require unbounded work if recursion keeps creating new keys. A single key can also support unbounded improvement in an infinite value domain. For a finite universe, represent demand as an additional monotone presence bit per key. A lazy implementation must show that activating a key schedules its rules and all affected readers, matching the fixed product used in the proof.

For sets use inclusion and union. For a minimum use an empty cell below all answers and reverse numerical order on populated cells. A changed lattice cell contributes its new joined value to the next delta. Keep absence and completed aggregates behind the relevant stratum boundary. [Madsen, Yee and Lhoták, *From Datalog to Flix*, lattice evaluation and incremental relations](https://cs.au.dk/~magnusm/papers/pldi16/paper.pdf)

### A proof for this particular query

Fix nonnegative `n`. The only key is `n`. On the reachable domain the order is `empty ⊏ n ⊏ n−1 ⊏ … ⊏ 0`. After joining the old answer with the new candidates, the update sends `empty` to `n`, each positive value to its predecessor and zero to zero. This whole update is monotone and inflationary. The mathematical rank is `n+1` for empty and `x` for a populated cell. Each strict improvement lowers it. Only zero is stable.

With full rounds, insertion takes one step, decrements take `n` steps and checking stability takes one more. For 65,537 this gives 65,539 rounds. At round 65,536 the stored two still admits a smaller answer. The proof uses mathematical naturals and requires no machine calculation of `n+1`.

### A separate test for moving an aggregate

If a planner wants to replace a set of candidates by its minimum before applying a recursive rule, check pre-mappability. Write `γ` for retaining the minimum and `T` for the precise relation transformer. Require `γ(T(I)) = γ(T(γ(I)))` for every interpretation in scope. The paper’s equivalence result also has fixed-point hypotheses. This is a sufficient test for the rewrite, independent of the termination argument above. [Zaniolo et al., *Fixpoint Semantics and Optimization of Recursive Datalog Programs with Aggregates*, Definition 1 and Theorem 1](https://arxiv.org/pdf/1707.05681#page=5)

Take `n = 3`, `I = {0,1}` and the bare rule `T(I) = {3} ∪ {x−1 | x ∈ I, x > 0}`.

| Input to the rule | Candidates it emits | Minimum |
|---|---|---|
| All of `{0,1}` | `{3,0}` | 0 |
| Only `{0}` | `{3}` | 3 |

The bare rule fails the test. For the accumulating transformer `U(I) = I ∪ T(I)`, the old zero survives. In fact, for nonempty subsets of `0…n` with minimum `m`, the new minimum is `max(0,m−1)` on either side of the equation. For empty input both sides produce `n`. This calculation shows why the compiler must state exactly which transformer it is analyzing. It makes no claim that Cinch currently performs the invalid rewrite.

## 6. Delivery order and acceptance criteria

1. **Protect observable results.** Distinguish `Converged(value)` from `Exhausted(reason)` inside every solver, including traced and mutual paths. Require closure before projecting an ordinary answer. Report a resource failure on an incomplete solve. Keep `None`, empty relations, unit and false guards as valid domain values. [#445](https://github.com/iand675/cinch/pull/445) repaired the initial approximation on a recursive back edge. The user-visible exhaustion issue is separate.
2. **Protect call coverage.** Inject a low traversal budget and put a recursive call past it. No proof may succeed by truncation. Test erased arguments, local recursion, same-named combinators and ignored callback results.
3. **Implement finite result inference.** Use the five list cases, a helper with mixed returns, and the five tree cases. Require identical outcomes after aliasing and helper extraction. Recover a real visitor proof without `#[diverges]` before adding public annotations or serialized evidence.
4. **Verify the finite iteration instance.** Start with `settle`. Compare full rounds and worklist results in both orders. Exercise budgets below, at and above convergence. All successes must agree. Keep explicit resource controls even for provably finite computations.

### Reproduce the small models

Run `python3 tooling/termination_model.py` from the repository root. See the [Cinch fixtures](termination-examples/) for the source programs. The script checks seven refinement cases in both clause orders, 36 systems of two monotone Boolean transfers against exhaustive least fixed points under two schedules, five countdown seeds and the aggregate counterexample. It also checks all 16 subsets of `0…3` for the accumulating transformer.

The model takes hand-supplied branch entailments. It exercises weakening and rescheduling, leaving the proof of those entailments from Core to the compiler work. The Boolean experiments test the CI implementation on a finite sample of domains. The general argument comes from the theorem and its hypotheses. The `shapes-*` and `trees-*` Cinch programs are **compile-only** fixtures, including intentionally nonterminating negative cases. Only `runtime-convergence.cinch` is intended as a runtime regression.

The [research and implementation record](termination-research.md) tracks follow-up proof obligations and regression cases.
