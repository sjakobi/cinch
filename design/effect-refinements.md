# Effect refinements in Cinch

**Status** · Design proposal based on the compiler at `e252e8f5e`. The examples
use existing Cinch syntax. Formulas and summary records are compiler notation.
This document proposes no grammar changes. See the
[implementation record](effect-refinement-implementation.md) for the
subset checked by both frontends and its validation.

## Decision

Keep effect rows as the public description of the operations a computation
may perform. Infer **checked, erased contracts for applications** alongside
those rows. A contract relates the inputs, the callbacks that may run, the
possible outcomes and the conditions sufficient for progress. Use the same
contract at a direct call, through a wrapper and across a module boundary.

Start with two questions that the current compiler answers imprecisely.

1. Can this application actually invoke a potentially divergent callback?
2. Can this background task keep running after its own cancellation request?

The first deliverable is a local analysis of `fold-until` with diagnostics
in comparison mode. The first enforcement change should concern a worker
whose shutdown proof fails. These changes have different compatibility risks.
Removing a false positive about a fold can make an existing `#[diverges]`
annotation redundant. Rejecting a previously admitted worker can break a
build that relied on an unsound shutdown assumption.

**The syntax budget is zero for this proposal.** Keep `[..ef]`, `[Cancel r]`,
`#[diverges]`, `#[decreases(...)]`, the existing refinement syntax, and the
existing rules for implicit suspension and forcing. Do not revive a public
`Diverge` label, require effect indices on user functions, pass evidence at
runtime or insert cancellation polls. Reconsider explicit contracts only
after measuring which useful facts cannot be inferred.

[Existing mechanisms](#1-what-cinch-already-knows) ·
[Research](#2-is-this-liquid-types-for-effects) ·
[Semantics](#3-semantics-of-a-checked-contract) ·
[Inference](#4-representation-and-inference) ·
[Cancellation](#5-cancellation-is-a-protocol) ·
[Integration](#6-compiler-integration-and-compatibility) ·
[Plan](#7-implementation-plan)

## 1. What Cinch already knows

The [Foldable signature](../packages/stdlib/category/foldable.cinch#L28)
already distinguishes ordinary folds from a row-polymorphic fold.

```cinch
foldl: forall a b. (b -> a -> b) -> b -> t a -> b
fold-until: forall a b ef. (b -> a -> [..ef] FoldStep b) -> b -> t a -> [..ef] b
```

The same `ef` appears on the final application of the callback and the
result of the fold. A caller can supply a callback with effects and see
those effects in the enclosing computation. [Binary search](../packages/stdlib/data/search.cinch#L11)
does this for its predicate. [Mutable map traversal](../packages/stdlib/data/mutable/map/optional.cinch#L31)
adds its own `Mut r` to the callback row. The proposed analysis preserves
both patterns.

Here is the [list implementation](../packages/stdlib/data/list.cinch#L743).

```cinch
list-until: forall a b ef. (b -> a -> [..ef] FoldStep b) -> b -> List a -> [..ef] b
list-until f acc xs = case xs of
  Nil -> acc
  Cons x rest -> case f acc x of
    Halt result -> result
    More next -> list-until f next rest
```

The signature permits the effects of `f` even on `Nil`. The body tells us
much more. An empty list returns `acc` without invoking `f`. Each invocation
receives an actual member of the input. The first `Halt` prevents all later
invocations. The accumulator passed to a later call comes from `More` and
can be larger than any input element.

The compiler can use these facts for verification while preserving the
declared row. In particular, proving the absence of an invocation does not
make an effectful expression acceptable where the type checker requires a
pure expression. This avoids changing overload resolution, capability
requirements or when a computation is forced.

| Existing mechanism | What the design reuses | What is missing |
|---|---|---|
| [Row inclusion](../compiler/cinch/type/subst.cinch#L1406) and [Core effect checking](../compiler/cinch/typing/context.cinch#L310) | Resolved effects, row tails and regions | Conditions on individual invocations |
| [Structural result inference](../compiler/cinch/logical/results.cinch) and [list measures](../compiler/cinch/infer/termination/list-metrics.cinch) | Qualifier weakening, projections, checked origins and ranks | A description of the operations that led to a result, including discarded calls |
| [Branch and arithmetic proofs](../compiler/cinch/infer/termination/arith.cinch) | Constructor tests, equalities, inequalities, aliases and contradiction checks | Proof obligations about a continuation under a particular outcome |
| [Runtime termination](../compiler/cinch/infer/termination.cinch#L1175) and [size change](../compiler/cinch/core/sct.cinch) | Coverage of recursive references, cycle checks and explicit measures | Separation of a function value from the work done by applying it |
| [Imported divergence](../compiler/cinch/infer/termination.cinch#L1209) | A conservative `diverges=uncancellable` assertion | A conditional fact parameterized by arguments and task identity |
| [Task capture](../compiler/cinch/task-capture.cinch) and [scope exit](../seed/runtime/src/abi.rs#L1923) | Capture restrictions, linear resources, cancellation and joining | Evidence that cancellation actually leads through cleanup to completion |

The [termination experiments](termination-research.md#the-experiment)
show the current precision problem. Under `deny(undeclared-diverges)`
a reference to a looping function can be enough to reject both
`foldl spin 0 Nil` and `ignore spin 0`, even when `ignore f x = x`.
Conservative reference coverage is valuable for finding recursive cycles.
We need a second judgment about execution before using those references
to propagate divergence.

## 2. Is this Liquid Types for effects?

**Yes for inference.** Liquid inference chooses predicates from a finite
vocabulary and solves the constraints that make them sound. One can choose
predicates about calls, returned values and resource states just as one
can choose predicates about numbers. Kawaguchi et al. use first-order
formulas to describe memory effects in [*Deterministic Parallelism via
Liquid Effects*](https://goto.ucsd.edu/~rjhala/papers/deterministic_parallelism_via_liquid_effects.html).
Vazou et al. use refinements to express Hoare-style reasoning about a state
monad and to track capabilities in refined I/O in
[*Bounded Refinement Types*](https://arxiv.org/abs/1507.00385).

**Dijkstra monads answer the composition question.** A useful way to
read a Dijkstra monad is as a family of computations indexed by their
specifications. A specification describes what a computation must
establish for its continuation. Sequencing two computations determines
how to compose their specifications. A predicate transformer is one
particularly useful choice of specification. A Dijkstra monad can work
with an explicit specification even when there is no inference engine.

These ideas occupy different parts of the compiler.

| Question | Mechanism | Example |
|---|---|---|
| What operations are permitted? | Row polymorphism | `fold-until` shares `ef` with `f`. |
| What must hold for this continuation to be safe? | Predicate transformation | After `More next`, the next accumulator must satisfy the loop invariant. |
| Which facts can we discover automatically? | Finite qualifier inference | A callback argument belongs to the original input. |
| Can a path continue forever? | Well-founded descent or a progress check | The recursive fold consumes a proper tail. |

The distinction is important for implementation. A logical formula saying
“a call may occur” loses order and multiplicity. It cannot explain why a
poll followed by an unconditional jump back to the loop fails to stop.
Preserve the control flow needed by the proof. Project to a small formula
only after establishing the relevant property.

### Algorithms to adopt

| Work | Decision for Cinch |
|---|---|
| Leijen, [*Koka*, §§2.3 and 2.7](https://arxiv.org/pdf/1406.2061#page=4) | Reuse the idea of sharing a latent effect variable with the callback. Let termination analysis supply information about divergence. Cinch already shares ordinary row variables. |
| Rondon, Kawaguchi and Jhala, [*Liquid Types*](https://goto.ucsd.edu/~rjhala/liquid/liquid_types_techrep.pdf) | Generate implications over a finite qualifier basis and iteratively discard unsupported guarantees. |
| Vazou, Rondon and Jhala, [*Abstract Refinement Types*](https://goto.ucsd.edu/~rjhala/liquid/abstract_refinement_types.pdf) | Parameterize a fold by a predicate on the accumulator. Instantiate the predicate at the caller. |
| Ahman et al., [*Dijkstra Monads for Free*](https://www.microsoft.com/en-us/research/wp-content/uploads/2017/08/paper.pdf) | Give return, sequencing and branches compositional verification rules. Start with a small checked set of rules. Deriving rules by CPS translation for arbitrary user effects is a later project. |
| Maillard et al., [*Dijkstra Monads for All*](https://www.microsoft.com/en-us/research/publication/dijkstra-monads-for-all/) | Separate runtime computations from their specification semantics. Require a justification for each abstraction of an operation and for how it composes. |
| Lee, Jones and Ben-Amram, [*The Size-Change Principle for Program Termination*](https://researchprofiles.ku.dk/en/publications/the-size-change-principle-for-program-termination/) | Keep the existing cycle criterion. Supply it with better callback edges and branch facts. |
| Amadio and Dal Zilio, [*Resource Control for Synchronous Cooperative Threads*](https://arxiv.org/abs/cs/0512057) | Prove progress between opportunities to relinquish control separately from a resource bound. Cinch uses asynchronous fibers, so the paper's synchronous scheduling assumptions do not transfer. |

## 3. Semantics of a checked contract

A row is an upper bound. An inferred application contract refines behavior
inside that bound. Its meaning must survive elaboration, separate compilation
and erasure.

For the initial fragment, let `Q(v)` describe a normal result. We use two
judgments, following [F*'s treatment of total and partial correctness](https://fstar-lang.org/tutorial/book/part4/part4_div.html).

* `WLP(c, Q)` requires every normal return of `c` to satisfy `Q`. A path
  that loops forever contributes no returned value.
* `WP(c, Q)` additionally requires every execution to reach a normal
  return. This is a stronger obligation.

For example, “if splitting returns, its prefix is no longer than the
input” is a valid partial guarantee. It says nothing about whether the
splitter returns. The caller can use the length fact in the branch that
has actually received the prefix. Kernel reduction and logical definitions
still require the existing purity, totality and trust checks.

For strict evaluation in this fragment, either transformer `T` obeys the
following equations. Here `p` is an already evaluated Boolean.

```text
T(return v, Q)             = Q(v)
T(let x = c in k x, Q)     = T(c, λx. T(k x, Q))
T(if p then a else b, Q)   = (p ⇒ T(a, Q)) ∧ (¬p ⇒ T(b, Q))
```

These are the [F* sequencing and conditional rules](https://fstar-lang.org/tutorial/book/part4/part4_pure.html).
The compiler may compute a stronger sufficient precondition than the
mathematical weakest one. It must never accept a weaker one. An
unproved implication remains an outstanding obligation.

For a stateful or aborting operation, extend the postcondition to
`Q(outcome, finalState)`. The precondition is a predicate on the initial
state. Bind passes the new state and a normal value into the continuation.
An abort takes its declared exit and cleanup path. It cannot establish the
continuation's precondition by pretending to return a value. A normal
`Err e` or `None` is an ordinary value unless the selected
[sequencing interpretation](../specifications/runtime-capabilities-effects-and-sequencing.md)
gives it a short-circuit rule.

The initial state vocabulary consists of immutable input facts and, in
the task analysis, the cancellation state of the executing task. Forget
a mutable fact across an unknown write, alias, callback or suspension
unless a checked frame condition proves it stable. General heap reasoning
is outside the first implementation.

### A stateful example with an unchanged signature

The [optional map traversal](../packages/stdlib/data/mutable/map/optional.cinch#L31)
shows what an effect refinement buys beyond termination. Its result has
row `[Mut r, ..ef]`. The absent case returns `True` immediately. For
already evaluated arguments, let σ be the portion of the map state
owned by the computation and let `Q` observe both result and final state.

```text
WP(map-all None action, Q)(σ)     = Q(True, σ)
WP(map-all (Some m) action, Q)(σ) = WP(map/all m action, Q)(σ)
```

The first equation proves that this call neither visits an entry nor
changes the owned map state. The second delegates to the actual traversal.
Without a contract for it, the checker must forget affected mutable facts.
The returned Boolean by itself cannot justify a frame condition. An
implementation that writes an entry before returning `True` has the same
result and a different transformer. This example motivates later state
support. Version one can already infer absence of callback invocation on
`None` without attempting to model a heap.

### A concrete inference problem

Consider the callback `f` in `list-until`. Use a candidate predicate
`allowed(x)` for the domain on which `f` is proved to finish. If an
application can reach a call to `f`, the checker must establish
`allowed(x)` at that site. A naive unconditional obligation would
require proving it for every value of the element type.

Instead, the `Cons` arm binds `x` to the head and `rest` to a proper
suffix. Here are the three local implications for a proposed input
invariant `P`. These particular implications assume that the callback
finishes for any accumulator once `allowed(x)` holds.

```text
callerFacts                          ⇒ P(xs)
P(xs) ∧ xs = Cons(x, rest)           ⇒ allowed(x)
P(xs) ∧ xs = Cons(x, rest) ∧ step = More(next) ⇒ P(rest)
```

The last premise refers to the result of that invocation. There is no
callback obligation in the `Nil` arm and no recursive obligation after
`Halt`. One solution is `P(xs) = every element of xs satisfies allowed`.
For a known empty list even a callback with an empty domain works.
An unknown list with an unknown callback leaves an explicit condition
for the caller. A qualifier solver can discover a solution only if the
vocabulary contains an adequate invariant. The sequencing rule explains
where the obligations came from even when inference fails.

### Worked derivation for a fold

Suppose a caller wants the final accumulator to satisfy `I`. For a known
list `xs`, prove that the seed satisfies `I`. For every reachable pair of
accumulator and input element, check the following obligation.

```text
I(acc) ∧ member(x, xs) ⇒
  WP(f acc x, λstep.
    case step of
      Halt done → I(done)
      More next → I(next))
```

The empty arm follows from `I(acc)`. The `Halt` arm establishes the
desired result immediately. In the `More` arm the continuation receives
`I(next)`, and the recursive call consumes `rest`. Induction on the
remaining spine proves the fold's result and termination. Replacing
`WP` by `WLP` establishes the result invariant alone.

This is a sufficient rule. It quantifies over all members and may reject
a callback that would only loop after an inevitable early halt. Start
with this approximation. A later refinement can retain a proved
`Halt` branch to exclude unreachable suffixes.

As a concrete application, suppose a callback is proved to finish on
nonnegative elements for every accumulator satisfying `I`. A list whose
elements are all nonnegative suffices. A proof about the list length
alone does not. In the first release, support constructor and member
origins. Add numeric element predicates only once the producer of a list
can establish them for every element.

For the coarser question of possible divergence, once the callee and the
three arguments have been evaluated and the traversal itself has a descent
proof, the fold contributes at most

```text
mayBeNonempty(xs) ∧ mayDivergeWhenApplied(f)
```

A strict argument such as `spin 0` can still loop before an empty fold
begins. A bare function value carries its latent obligation to the
application that actually invokes it. Each curried application can do
work. Never assume that only the last arrow matters.

### A control that must fail

The [stream fold](../packages/stdlib/stream/fold.cinch#L18) calls its
consumer only on `Yield`. A total producer can return `Skip s` forever.
Even a [take adapter](../packages/stdlib/stream/fold.cinch#L62) preserves its
remaining quota on `Skip`. The row and the callback's totality cannot
justify this cycle. An application to `list-step` has a stronger producer
contract because every `Yield` returns the tail and `Skip` is impossible.
Proving that specialization is a useful second milestone.

## 4. Representation and inference

### A summary for each application stage

Use formal positions in the elaborated calling convention, resolved
constructor identities, dictionary slots and region binders. Number type
openings separately from value arguments. A summary is attached to one
resolved binding and one application stage. Returned closures and deferred
computations may carry further summaries. An implementation of a class
method earns its own summary. A comment stating a class law cannot certify
an arbitrary instance.

A first summary for the list instance could print as follows. The names
in this display stand for stable indices in the stored form.

```text
list-until(f, acc, xs)
  when Nil(xs)
    invokes    ∅
    returns    result = acc
    progress   finishes
  when Cons(xs)
    invokes    f(accumulator, element) where member(element, xs)
    progress   finishes if every reachable application of f finishes
    descent    tail(xs) < xs
```

The two cases must cover every well-typed input. In the second case the
accumulator is unconstrained until an invariant has been checked. The
summary does not promise that `f` runs on every element. Scope a
`returns` fact to the matching outcome. Keep an unproved progress field
unknown. Do not silently interpret an omitted field as a guarantee.

Internally keep four components.

1. **Possible actions** record direct operations, calls of formal
   parameters with argument origins, and escapes through results, storage
   or opaque callees. Keep the guard under which each action may occur.
2. **Guaranteed facts on return** describe the result or a projection,
   conditional on the input case and output constructor.
3. **Progress obligations** give sufficient conditions for returning,
   yielding control and finishing shutdown. Keep a reason for each
   unresolved premise so diagnostics can point to it.
4. **Control edges** preserve order, exits and recursive calls locally.
   A compact exported summary may hide these edges only when its proof
   covers every path they represent.

A summary describes behavior before lowering. Its presence must not
change representation, evaluation order, worker specialization, allocation
or closure capture.

### Generating and solving constraints

Run on checked, resolved Core before optimizations. Use the existing
reference graph to find strongly connected components (SCCs). Keep this
graph conservative even for a callback that appears unused. Build a
separate graph of operations that can execute, with edges for forcing,
application, branch selection and return.

**Collect.** Walk all strict subexpressions, including discarded results,
guards, arguments and local recursive groups. Record a lambda's body at
its application stage. At construction, charge only the work actually
performed. A partial application of a curried function may itself execute
a call. Distinguish storing a callback from invoking it. If an unknown
consumer might invoke it immediately, retain that possibility too.
Follow Core's actual erasure and forcing rules. A proof-only term must
not introduce a fictitious runtime poll.

**Instantiate.** Substitute actual origins into a known summary, add
the current path condition and discard a branch only with a checked
contradiction. Preserve the identity of the collection producing an
element. A fact about one array cannot bound an index into another.
Share this substitution logic between direct calls, selected method
implementations and known closures. For unresolved dispatch take the
union of possible actions and only common guarantees, or use an opaque
summary when the possible targets are unknown.

**Solve.** Fix the candidate vocabulary before iteration. Start with
constructor tags, Boolean tests, identities, projection origins, member
origins, and comparisons already understood by the arithmetic checker.
Use a finite partition of input cases, initially the outer constructors
and Boolean outcomes tested by the body. Project new expressions back
into that vocabulary instead of recursively expanding formulas.

| Information | Initial approximation | Update within an SCC |
|---|---|---|
| Possible calls and operations | Empty for known bodies, all permitted possibilities at opaque sites | Add direct and substituted possibilities until stable. Merge alternative paths by union. |
| Guarantees on returning evaluations | All candidate qualifiers for each case | Remove any qualifier that a feasible return cannot establish. Merge overlapping alternatives by intersection. |
| Progress | No certificate | Require a separate proof over all remaining paths. A circular assumption about finishing cannot justify itself. |

Compute return guarantees by induction on **finite returning
evaluations**. A recursive result may assume a candidate only for that
induction. Then compute possible actions to a fixed point, using only
established return facts to exclude paths. A callback return needed to
prove a guarantee becomes an explicit premise of that guarantee.
Never assume a callback returns simply because its result type is inhabited.

Each possible-action bit can be added once and each candidate guarantee
removed once per case. Process changes with a dependency worklist. Charge
a requeue to a change in a finite domain. Keep a distinct outcome for
exhaustion. On a partition limit merge cases conservatively. On an
unsupported transfer or incomplete fixed point retain the old conservative
behavior and discard any provisional proof. In particular a partially
grown set of calls is unsafe to publish. Solver timeouts mean unknown.

**Check progress last.** Supply verified call origins to the existing
size-change and arithmetic checks. Every recursive route must be covered,
including calls made by callbacks. The equation `d = d` admits false as a
solution even for `spin x = spin x`. Solving that equation for a minimal
effect would be unsound. A fold recursing on a child may justify a strict
edge. A fold recursing on its accumulator may revisit the parent.

**Check the abstraction.** For each primitive rule state which concrete
executions it covers. Each transfer must overapproximate actions, preserve
the truth of guaranteed facts on every matching return, and justify every
claimed progress certificate. A separate checker should replay the final
implications and cycle witnesses without trusting the inference worklist.
A failed replay invalidates the dependent summary.

### Handlers and other control effects

A closed residual row alone cannot establish that a handler returns.
Its return clause may call a callback, an operation clause may abandon a
continuation, or a resumption may replay it. Account for the handler
clauses as well as the handled body, as in the existing
[reasoning about captured continuations](contained-effects.md).
Until an interpretation has a checked rule, preserve row checking and
return unknown for any proof that depends on its resume behavior. In
particular, absence of an escaping operation does not authorize deleting,
reordering or duplicating the handled computation.

## 5. Cancellation is a protocol

Cinch's [concurrency specification](../specifications/concurrency-specification.md#4-cancellation-and-resource-completion)
distinguishes a request, its observation, cleanup and completion. The
[native poll](../seed/runtime/src/abi.rs#L1974) gives the scheduler an
opportunity to run another fiber and reads the current task's cancellation
flag. It returns a Boolean. A task may discard it.

Consider these two bodies for the same `#[diverges]` worker, written
with the self-hosted builtin spelling.

```cinch
worker n = if pollCancel () then 0 else worker n
```

```cinch
worker n = do
  _ <- pollCancel ()
  worker n
```

Both can keep running without a request. Both give the scheduler control.
Only the first reaches a return once it observes cancellation. The
[previous check-only experiments](termination-research.md#what-the-green-thread-scheduler-needs)
found that the self-hosted checker accepted both as background tasks.
The seed rejected a missing checkpoint but also accepted a discarded
poll. The compiler change should close this gap without requiring users
to change the worker signature.

### Three proof obligations

| Obligation | Meaning under the stated runtime assumptions |
|---|---|
| Return | Every execution reaches a normal result. For a task with multiple legal outcomes use a completion postcondition covering each permitted outcome. |
| Cooperation | Every infinite active execution offers the scheduler control repeatedly. A finite computation satisfies this qualitatively but may still run for a long time. |
| Shutdown of task `t` | From any reachable point where cancellation of `t` becomes pending, every continuation eventually completes the required exit, resource cleanup and joins. |

A region parameter alone does not identify which child is running.
Associate a fresh symbolic task identity with a launch and instantiate
the poll against the current task. A parent, a sibling or another task
sharing a runtime region cannot discharge this obligation. A check on
the main thread must respect the runtime's documented behavior there.

### The poll rule

For a running unmasked child `t` with a pending, sticky request, and
assuming the poll resumes, the total obligation on the continuation
reduces to `Q(True)` when `Q` observes only the Boolean. Before a request
the scheduler may let a requester run during the poll. In that case the
checker must cover both possible readings. In the first worker, assuming
a pending request reduces the obligation to the one for `return 0`.
In the second worker the continuation ignores its argument and generates
the original obligation again. This is the link between the predicate
transformer and the cycle check.

### Checking the control graph

The [executable model](../tooling/termination_model.py) provides an oracle
for finite graphs. Its nine workers and exhaustive two-node comparison
exercise the graph rules. Extracting a sound graph from arbitrary Core
remains implementation work.

1. Establish entry states and all states reachable before a request.
   Keep the state following a poll that read false. A request can arrive
   immediately after that read. Model the saved Boolean separately from
   the current flag.
2. Build the product of those control states with a sticky pending bit for
   this task. Allow a transition into the pending mode at every reachable
   point. After delivery, a fresh unmasked poll of the same task yields
   true. A masked poll or a poll of unknown identity cannot give that fact.
3. To prove cooperation, cut paths at genuine scheduler opportunities
   and prove that every remaining segment finishes or reaches such a cut.
   Start the check again at every successor of a cut. A poll before a
   call to an unbounded pure loop is insufficient.
4. To prove shutdown, start the pending-mode check from every reachable
   pre-request state. Keep yield edges. Verify that every cycle is
   impossible or well-founded under the pending facts, and every terminal
   path meets the cleanup postcondition. Use the ordinary descent checker
   for finite loops inside a segment. Preserve outstanding waits as
   possible noncompletion unless their wakeup protocol is proved.
5. For the first worker, the true branch under the pending assumption
   returns zero. In the second worker, substituting true for the result
   leaves the same recursive call. The unsolved cycle explains the error.

The proof assumes fair scheduling of runnable tasks, delivery of the
request and the documented guarantees of any blocking operation. A
non-interruptible foreign call can prevent shutdown. A masking section
needs a proof that it exits. No reasoning here promises a wall-clock
deadline. Even a total fold over a large list may monopolize a worker.
A latency guarantee would require a cost bound, explicit yielding or a
different scheduling contract.

### Discharging a child at a scope boundary

For `with-background child foreground`, retain the effects of constructing
the arguments, starting the child, running the foreground, requesting
cancellation and joining. The child's possible infinite lifetime can be
discharged only if it cooperates, every relevant foreground exit requests
cancellation or has already joined the child, and shutdown and cleanup
are proved. Continue to enforce the existing one-shot, capture, borrow
and linear-transfer rules on every exit. A parent waiting for a child
that is waiting for the parent needs an independent progress argument.

For `race`, at least one branch must eventually complete and the losing
branch must shut down. For `timeout`, require timer progress, an opportunity
for the timer to run, and shutdown of the timed-out computation. A bare
`spawn` creates an obligation owned by the scope. It cannot discharge its
own obligation. None of these rules permits the proof kernel to unfold an
indefinite worker.

## 6. Compiler integration and compatibility

### Where the analysis belongs

In [the self-hosted driver](../compiler/cinch/infer.cinch#L649), global Core
checking and logical declarations precede the runtime termination pass.
Begin inside the runtime pass. Consume checked Core, imported contracts
and resolved instance evidence. Add no dependency from type inference
back into unfinished termination analysis. Keep the existing logical
checker authoritative. Any future use in logical definitions needs an
earlier independent verification step and a separate soundness review.

Introduce small modules under `compiler/cinch/infer/` for the summary
domain and substitution, Core traversal, fixed-point solver, and task
progress respectively. Keep the domain independent of the driver.
Pass immutable environments to each component. Reuse
[Core syntax](../compiler/cinch/core/syntax.cinch) for coverage,
[logical call extraction](../compiler/cinch/logical.cinch) for callback
provenance and [the arithmetic environment](../compiler/cinch/infer/termination/arith.cinch)
for path implications. The reference fold visits more than executable
children. Reconcile the two walks explicitly for binding spines, erased
arguments, evidence, handlers and local recursion.

The [Rust seed](../seed/src/check_decls.rs) consumes elaborated ECore
and already maintains [result facts](../seed/src/check_result_facts.rs),
[list metrics](../seed/src/check_list_metrics.rs) and
[task checks](../seed/src/check_terms.rs). Implement the same semantic
rules over its own representation. Share fixtures, normalized summaries
and expected counterexamples between the frontends. Do not compare
transient binder numbers or require identical intermediate trees.

### Interfaces and invalidation

Keep the first experiments local. Before enabling modular proofs define a
versioned contract section and update the
[writer](../compiler/cinch/export.cinch), [reader](../compiler/cinch/load.cinch),
[contract projection](../compiler/cinch/interface.cinch#L530),
[package projection](../compiler/cinch/package.cinch) and
[seed format](../seed/src/interface.rs) together.

* Identify an export by canonical binding, checked scheme, application
  stage and resolved instance where relevant. Encode predicates over formal
  positions, constructor symbols and abstract task parameters. Never
  serialize an address, allocation order, local task ID or source span.
* Include the normalized public guarantee, analysis version, required
  primitive semantics and dependency contract identities in the checked
  contract digest. Bind its verification receipt to the producing artifact.
  Keep private derivations and diagnostic spans outside the public digest.
  The current `call_summary` projection preserves only its digest. Adding
  fields there without changing what is checked would be insufficient.
* Trust an imported guarantee only under the same verified artifact
  policy as other proof-bearing facts. A digest identifies a claim.
  It cannot establish the claim. Until validation and replay or an
  accepted producer receipt exist, a summary may inform diagnostics only.
* Old artifacts without the section retain their current conservative
  behavior. An unknown optional rule yields no evidence. Reject corrupt
  or contradictory claims. Keep the legacy divergence assertion whenever
  an older reader would need it. If the older format cannot express a
  safe approximation, require a schema transition and rebuild.
* A body edit preserving the normalized public contract should preserve
  downstream checking caches. Weakening a guarantee, changing a guard,
  changing the selected method or changing task semantics must invalidate
  every check that consumed it. Recheck re-exports and compare cold,
  incremental and parallel builds.

### Policy and diagnostics

Ordinary runtime functions keep the current source policy. A recursive
component still needs a descent proof or an explicit `#[diverges]`
opt-out. A conditional callback obligation can be forwarded. A caller
that requires totality must discharge it. Preserve `deny(undeclared-diverges)`
as the opt-in check for ordinary callers. Keep the existing hard error
for redundant `#[diverges]`. Trigger it only when the replacement proof
is complete under the declaration's actual assumptions. A caller-specific
proof cannot make a generic annotation redundant.

Use a separate diagnostic for shutdown. An illustrative diagnostic for
the discarded poll is

```text
The background worker may continue after cancellation.
  pollCancel returns true for this task after a request.
  The result is discarded before the recursive call to worker.
  The call repeats with unchanged arguments.
  Return or finish cleanup on the cancellation branch.
```

When a proof fails because a callback or imported body is opaque, identify
the missing contract and the application that needs it. Distinguish a
witnessed cycle from insufficient evidence and analysis exhaustion.
Retain existing errors for ownership, purity, inhabitation, handler usage
and restricted profiles. A proof of eventual return is insufficient for
a profile that also requires a work bound.

## 7. Implementation plan

Each increment has a falsifiable exit condition. Ship enforcement changes
separately from inference infrastructure.

| Increment | Work | Exit condition |
|---|---|---|
| 0. Baseline | Capture the [existing probes](termination-research.md#the-experiment) as paired seed and Stage 3 tests. Record frontend differences, accepted programs, diagnostics, check time and peak memory. | Reproduce the empty-fold and ignored-poll cases. The new analysis changes no decisions. |
| 1. Local invocation summaries | Analyze strict application, let, constructors, ordered cases, closures, callback forwarding and the concrete list fold. Run alongside current divergence propagation. | Explain the difference between `ignore spin 0` and `ignore spin (spin 1 1)`. Retain the callback in an unknown list and eliminate it for a proved empty list. |
| 2. Conditional return and descent | Add the two verification judgments, checked fold invariants and origin substitution. Feed verified edges to size change. | Accept recursion on an actual child, reject recursion on the accumulator, and reject a stream that can skip forever. Reject any proof that omits an evaluated argument. |
| 3. Task progress | Extract the product graph for direct workers, recognized polls and explicit cleanup. Compare with the [finite oracle](../tooling/termination_model.py). | Explain every accepted or rejected worker in section 5 on both frontends. Prove a matching request leads through cleanup. A wrong-task poll, ignored result or hidden loop must fail. |
| 4. Modular contracts | Version the format, validate evidence, preserve conservative fallback and integrate invalidation. | Source and interface checks agree across aliases, wrappers, selected instances and re-exports. Tampered contracts fail. Unsupported contracts supply no proof. |
| 5. Enforcement | Review the diagnostic differences on the library and compiler. Enable shutdown checking, then separately switch eligible divergence diagnostics to the refined summaries. | No unexplained acceptance changes. Both compilers pass the regression corpus and bootstrap. Every removed annotation has a recorded positive proof and a failing mutation. |
| 6. Extensions | Add element predicates, checked producer contracts, and rules for additional sequencing interpretations one at a time. | Each extension has a semantics, a replayable justification, a motivating program and a negative control. |

**First patch.** Implement only increments 0 and the smallest part of 1.
Use a closed local module with `ignore`, `forward`, `list-until` and a
looping callback. Infer the cases shown in section 4 and print them in
a test-only comparison report. Compare the direct and wrapped forms.
This tests the central claim before touching the interface schema,
changing an error or introducing a new effect.

### Validation matrix

| Preserve this behavior | Mutation that must lose the proof |
|---|---|
| An empty fold skips its already evaluated callback | A strict argument calls the looping function before the fold starts |
| A known `Halt` skips the remainder | The consumer executes a discarded callback first |
| Every callback input comes from a smaller subtree | Supply the parent as an element or recurse on the accumulator |
| A resolved method has a verified invocation contract | Select a different dictionary with the same method spelling |
| A closure captures a callback for later invocation | Apply the closure, force its thunk, or pass it to an unknown consumer |
| Branch facts survive a true alias | Shadow the binder, write through an alias, or resume after an unverified mutation |
| A worker exits after observing its own request | Ignore the result, poll once before an inner loop, or observe another task |
| Every child is joined after bounded cleanup | Insert a blocking foreign call without a wakeup guarantee or a join cycle |
| A handler has a verified one-shot continuation contract | Resume twice or diverge inside its return clause |

Run each case with direct bodies, extracted helpers, alpha-renaming and
equivalent wrappers. Require the same decisions after harmless source
changes. Check the optimized program against the unoptimized one for
callback order, `Halt` behavior, evaluation count and cleanup. Exercise
one-worker and multi-worker schedulers. Use bounded traces and an
external watchdog for negative runtime tests. A timeout is a test
outcome, never a proof of divergence or termination.

Use the existing [termination regressions](../seed/tests/termination_regressions.rs)
and [size-change suite](../seed/tests/sct_termination.rs) for compiler
acceptance, and extend the finite oracle with branch, delivery and
cleanup mutations. Run the compiler layout check, module fixed point,
bootstrap check and Stage 3 test targets. Before enforcement, measure
summary size, solver calls, unresolved obligations, cache invalidations,
CPU time and peak memory on identical inputs and cache states. Confirm
that verification alone leaves generated code unchanged for programs
accepted by both configurations.

## 8. Boundaries and future decisions

The first analysis does not infer a general trace language, exact callback
counts, arbitrary mutable invariants or scheduler deadlines. If a concrete
API needs a proof about event order across calls, evaluate symbolic
automata such as Zhou et al.'s [*A HAT Trick*](https://www.cs.purdue.edu/homes/suresh/papers/pldi24.pdf)
against that API. Finite trace properties alone cannot establish eventual
shutdown.

Three measurements should guide a future syntax decision. How many useful
proofs fail because a public function hides an invariant? How many would
survive separate compilation with an inferred summary? How often would a
user need to stabilize or deliberately weaken an exported guarantee?
A recurring need for stable user-written guarantees would justify a
separate syntax proposal. Try the existing refinement and contract
facilities first.
