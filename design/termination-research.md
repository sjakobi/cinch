# Preserving evidence for termination

Companion to [the termination design](termination.md). This is the working record for
the next rounds of implementation. The baseline is c39c7b751. Reproduce the misses
by dropping the relevant annotations in a temporary module and checking it with
Stage 3. Count rejected recursive components separately from annotated callers.

## Proof obligations and order of work

1. **Recursive helper results.** Infer conditional postconditions for tuple
   components and constructor fields. Start with the finite weak and strict
   subterm qualifiers over formals. Retain a conjecture only if every return
   establishes it assuming it for smaller evaluation derivations of recursive
   calls. This proves partial correctness independently of termination. Check
   termination of the helper and all calls as usual. In data/list, the second
   field of span is at most the input. In group-by that input is already the
   tail. Test aliases, changing parameter positions, opaque branches, rebuilt
   lists, empty results and returning the original argument. Follow
   [Liquid Types](https://goto.ucsd.edu/~rjhala/papers/liquid_types.pdf)
   for qualifier weakening and [the existing design](termination.md#2-infer-a-result-refinement-for-an-extracted-pattern-match)
   for the interface to size-change graphs.
2. **Arithmetic and primitive postconditions.** Use checked dependent result
   refinements where possible. A successful immutable array lookup implies
   an index bound on that particular array in that arm. The decreasing measure
   of prepend-reversed is length minus index. A saturated subtraction of a
   positive amount from positive fuel is strict in find-scc-path. Zero fuel,
   wrapping words, mismatched arrays, shadowed names and the failure arm
   must supply no such proof. For decimal use absolute value of a nonzero
   signed dividend and a divisor greater than one. For split-half and sort-by
   prove both length bounds under the two-element guard. For sconcat prove
   the pairwise compression bound. For repeat-prefix use positivity of the
   minimum and the remaining space. Keep signed countdowns such as int-pow10
   partial unless their domain is restricted. Follow [Vazou et al.](https://goto.ucsd.edu/~rjhala/papers/refinement_types_for_haskell.pdf)
   on well-founded metrics and keep the arithmetic obligations in the solver.
3. **Constructor-sensitive recursion.** Retain resolved constructor information
   on call edges. In logical.source-remember the synthetic PVar reaches a base
   arm. Check all nested calls, reject a reconstructed value reaching another
   recursive arm, and drop evidence for opaque dispatch. Start with a depth-one
   specialization of [Hyvernat](https://lmcs.episciences.org/1003). Preserve
   the size-change criterion on the remaining possible cycles.
4. **Aggregate measures.** Model the pending forest in collect-refs by the
   multiset of remaining trees. Replacing a tree by finitely many proper
   children decreases the [Dershowitz and Manna multiset order](https://doi.org/10.1145/359138.359142).
   For transpose and transpose-rows, removing a successful column decreases
   the sum of row lengths even when the row count stays constant. Reject
   reinsertion of the parent and returning unchanged rows. For sct-loop use
   unused insertion capacity plus pending length. For graph
   closure use unseen nodes followed by pending work. For settle use the
   finite set of missing facts, requeueing only on actual growth. See
   [finite saturation](termination.md#4-use-a-published-worklist-algorithm-for-finite-saturation).
   Exhaustion must remain a distinct outcome from convergence.

## Evidence and validation

Keep witnesses in the checker's environment keyed by resolved identities.
Instantiate at saturated calls and carry facts through aliases and existing
eliminators. No extra source destructuring, runtime pairs, fields, allocation
or ABI changes. Expose facts across module boundaries only via checked
contracts or the existing trusted primitive boundary. Keep callback descent
conditional on the existing visitor contracts. Never use an unresolved
conjecture as evidence of totality.

For each step, pair a positive fixture with mutations that invalidate just
one premise. Exercise the seed and self-hosted compiler, recheck affected
library and compiler modules, and retire proven redundant annotations.
Verify compiler layout, fixed point and Stage 3 tests. Record results below.

## Implementation log

### Local result facts, guarded operations, constructor dispatch and worklists

The self-hosted [result solver](../compiler/cinch/logical/results.cinch)
uses a column per *value* formal. Type openings carry no runtime positions.
The initial transfer discovers a common constructor or tuple shape. For a
recursive helper, initialize every field with all strict comparisons. Evaluate
returns under this hypothesis, substitute actual origins for formal columns
at saturated recursive calls, and intersect with the current candidate.
A field can lose strictness and then lose the comparison. The weight counts
strict as two and weak as one. Equal weight after intersection implies the
same qualifiers. Empty or unsupported results confer no evidence. The
hypothesis is local to this transfer and is never a call graph exemption.
A helper returning through an opaque call, or a mutually recursive helper,
still needs a richer summary.

The [arithmetic pass](../compiler/cinch/infer/termination/arith.cinch)
uses the foreign primitive identity as well as the base definition for
immutable array reads. The arm contributes a proposition. The measure
generator proposes the gap even if the body uses a wildcard payload.
The solver must prove the gap decreases under the actual branch conditions.
Saturated subtraction receives a weak edge, strengthened when both
operands are known positive.

[Call collection](../compiler/cinch/logical.cinch) specializes direct
self-calls to an unguarded base arm of an immediate single-clause case.
It collects every argument first. A prior arm for that constructor, a
catch-all or a payload test blocks this shortcut. These restrictions
keep the dispatch decision independent of subsequent matches.

For a pending list, one step may pop a node and put a sequence of its
matched children before the *same* tail. Order list values by the multiset
extension of the element order. This extends ordinary descent because a
nonempty list dominates its proper tail and each element. One concrete
common rank uses ordinal zero for empty lists, natural ranks for scalars,
one plus the maximum field rank for other constructors and the natural
sum of omega raised to each element rank for lists. Replacing the leading
element by any finite number of smaller ones strictly decreases this
rank. The compiler only needs binder identities, never ordinal arithmetic.
An element from an unrelated match, the original parent or the original
pending list is insufficient. Extending this to opaque children helpers
requires checked element provenance across module boundaries.

The first integrated self-hosted run accepted all five positive cases
and rejected the thirteen mutations in the structural induction and
branch witness tests. The polymorphic prefix test caught an initial
restriction to monomorphic helpers. Whole-module probes with the original
bodies reported redundant markers on prepend-reversed, source-remember,
find-scc-path and try-path-edges. The seed also diagnosed group-by.
The compiler sources share the variable-binding operation and use exact
subtraction under the positive fuel guard so the previous compiler can
still compile them. Tests retain the original proof challenges.

### Numeric measures and compiler migration

For the resolved signed division primitive, take the rank of an integer
to be its absolute value. Truncation toward zero makes a positive literal
divisor weakly decreasing. For strict descent require both a divisor of
at least two and evidence that the dividend is nonzero. This proves
`decimal` in data/big-decimal, including negative coefficients. Dividing
by one and recursing on zero are separate negative tests. The signed
countdown in that module still admits negative inputs.

The arithmetic pass used to recognize any binary function named
`saturating-sub`. Defining it locally to return its first argument made
an infinite loop pass. Both passes now require a resolved library operation
for that rule. A separate mutation replaces array lookup with a local
function that always succeeds.

The size of a qualifier set gives the result solver its own checked
termination argument. On every recursive call the new weight must be
strictly smaller. The transfer computes the next weight once. If a change
ever violates monotonicity the solver discards the summary.

The old self-hosted compiler still has to build these sources. The
literal checker and contract checker share natural exponentiation and
digit counting with signed boundary checks. The module resolver scans
waiting modules backwards into an accumulator in original order.
The code-pointer provenance walk subtracts one only after excluding
zero. Its failure at the explicit traversal limit remains observable.

### Length measures and finite graph closure

A `List` length now follows the same formal through a recursive call to
another clause or function. A newly constructed list cannot inherit the
length of its tail. A conversion from I64 to U64 preserves the mathematical
value if its argument is nonnegative. The byte-length contract supplies
this evidence in `repeat-prefix`. The two branches of the minimum establish
a positive step at most the remaining gap, which also proves the addition
cannot wrap. The source of the loop is unchanged.

The [size-change worklist](../compiler/cinch/core/sct.cinch) consumes a
potential equal to unused insertion capacity plus pending length.
For capacity C, count N and queue length Q this is C − N + Q. Initially
N = Q, including after seeding. A previously unseen graph increments
both N and Q. Duplicate insertion changes neither. Removing a graph
decrements Q alone. The bound is the existing graph limit, with no second
limit on the number of compositions. Check for an empty queue first.
A nonempty queue with zero potential would violate N ≤ C and fails closed.
The [native rung](../compiler/programs/Run.SizeChange.cinch) runs the actual
closure with 511 inputs plus one new composition, 512 unique inputs plus
a duplicate, a 513th graph produced by composition and a cyclic failure.

### Proof obligations at 99045c896

| Case | Necessary evidence | Mutation the proof must refuse |
|---|---|---|
| `sort-by` | On `split-at n xs = (a,b)`, derive `length a = min(n,length xs)` and `length b = length xs - length a`. Instantiate with the midpoint after the two-cell guard. | Recursing on the full input at length one |
| `sconcat` | A round produces a spine of length at most `ceil(length xs / 2)`. Use a separate spine measure because the combined element may grow. | An arm that emits both inputs unchanged |
| `transpose` | On a successful peel, a nested tuple projection contains a strict multiset decrease. Each retained row is a tail of a distinct input row. | Returning the input rows on a successful peel |
| `transpose-rows` | The row mapper is weak on empty input and strict on nonempty input. Establish the latter at the call. | Using the weak empty-input result for strict descent |
| `collect-refs` | Carry verified element origins for the imported child enumerator through append to the exact pending tail. | An imported enumerator that includes the parent |
| `settle` | Rank by remaining facts in a finite universe, then by pending length. Check containment, strict growth on requeue and duplicate handling. | Requeueing work on an unchanged set |

These obligations include conditions on when a result may be used. An
unconditional weak comparison on a returned field alone cannot express
them. The multiset comparison and the spine measure must remain separate
unless there is a proof that every edge respects their common order.

### Audit at 99045c896

At that checkpoint there were 18 fewer standalone top-level
`#[diverges]` lines relative to c39c7b751. The count in compiler/cinch
falls from 2,071 to 2,057 and in packages/stdlib from 1,614 to 1,610.
This measures annotations removed, including refactors for the previous
compiler. It does not measure distinct recursive components.

The four library bodies that lost their annotations are `group-by`,
`prepend-reversed`, `decimal` and `repeat-prefix`. The two relational
frontier walks, `collect-prov-ancestor-ids` and `collect-reachable-meta-nodes`,
also combine a fixed fuel argument on already visited nodes with a strictly
smaller pending tail. A new node consumes positive fuel and may grow the queue.

The regression set has nine positive cases and twenty negative mutations.
One pair saves an immutable array lookup in a local variable before
matching it. The seed stores a conditional proposition, invalidates it
on shadowing and follows the alias chain to propose the index gap.
The self-hosted compiler uses resolved local identities. Rebinding the
name to `Some i` must break the proof. Neither compiler may use this
bound on a failed lookup or on another array.

The unmodified `span` and `group-by` bodies now check together. At this checkpoint
the original extracted-body experiment still rejected the two transpose
variants, `sort-by`, `sconcat` and `unfold`. The first four were proof gaps.
An unrestricted `unfold` callback can always return the same seed.

### Ordered matches and higher-order calls

Running the existing Stage 3 tests exposed two further misses. When a
literal arm for zero fails to match, subsequent arms can assume the
scrutinee differs from zero. A variable pattern in a later arm also
names that same value. A guard on the zero arm invalidates the first
deduction because the guard itself may have failed. The checker carries
these facts in the same environment for proposing and checking measures.

A call through the prelude's fold method can carry the same element
contract as a direct list fold. Resolve the instance and method slot,
then propagate descent to the callback's element parameter. It is the
first parameter for a right fold and the second for a left fold. The
accumulator can be the entire original tree. The three additional
[callback and branch fixtures](../seed/tests/cinch/sct_termination)
pair a left-fold traversal with recursion on the accumulator and a
guarded zero arm that admits a loop.

### Reproduction notes for 99045c896

Run the layout check and `python3 tooling/termination_model.py`, followed
by `tooling/module-build.sh --fixpoint` with the lane's builder and base,
and `tooling/bootstrap.sh --seed-stage3 auto -j 3 check`. The two builds
were verified sequentially on Linux with a 64 MiB process stack. All
461 module outputs matched, and the bootstrap produced identical Stage 2
and Stage 3 executable digests after convergence. Smoke tests, the
interface self-check and the changed-source probe passed. The native
`Run.SizeChange` program returned zero.

The Stage 3 rebuild checked all 461 modules with 474 cached objects.
It used 807.7 CPU seconds and peaked at 2.42 GiB, exceeding the stored
baseline values of 412.4 CPU seconds and 1.08 GiB.
The cache state and bootstrap path matter. These are whole-build
measurements and cannot establish the incremental cost of the new rules.
Keep the existing baseline for comparison.

Run `tooling/run-stage-targets.sh --stage 3` on `sct_termination`, then
on `termination_regressions` with each of the filters `structural_`,
`a_case_fallthrough` and `redundant_diverges`. All 13 size-change tests
and the 7, 1 and 1 filtered tests passed. The seed also passed the
focused tests covering the new fixtures. The 169-test regression target
was not run to completion. The final regression results cover the named
filters only.

The numeric helper migration was checked by comparing emitted IR with
the previous compiler. The literal-only rounding and signed-zero cases,
the subnormal boundary program and the implication lattice program
produced identical IR. The broader dependent-literal program still
failed to prove `NotNaN infinity64` on both compilers in the direct
emission probe.

## Acceptance checks after 99045c896

These were the six unresolved items at the previous checkpoint. The
following sections record the actual proofs and negative controls.

- [x] `sort-by` with a checked splitter and midpoint wrapper
- [x] `sconcat` with a spine bound independent of element size
- [x] `transpose` with a success-dependent nested result projection
- [x] `transpose-rows` with a nonempty-input precondition
- [x] `collect-refs` with a checked child traversal
- [x] `settle` with a finite growth proof and no truncated summaries

### Checking list contracts against their definitions

The [list metric pass](../compiler/cinch/infer/termination/list-metrics.cinch)
tries one parameter and one rank for a complete self cycle. It runs only
when the structural and arithmetic checks have failed. Every use of the
recursive binding must supply the entire argument list. Calls buried in
arguments still need their own proof. An opaque use of the recursive
binding fails the trial.

The two natural-valued measures are spine length and, for lists of lists,
the sum of one plus the length of each row. This is the use of measures
in [Refinement Types for Haskell](https://goto.ucsd.edu/~rjhala/papers/refinement_types_for_haskell.pdf).
The abstract values are a finite set of comparisons against suffixes
named by the matches in this body. A pattern records a lower bound on
the input length and the identity of the corresponding row or tail.
Bindings can carry a comparison through a tuple or a successful option
projection. The pass reads existing eliminations. No caller needs to
destructure an extra pair to obtain a proof.

For a recursive helper, check the weak bound on all inputs by induction
on returning evaluations. A recursive result on a particular suffix
gets that suffix's bound. Check strictness again under the actual minimum
length established by the caller, still using only the weak recursive
hypothesis. This proves pairwise compression on lists of at least two
elements even if the combining operation builds a much larger element.
A zero or one element call cannot borrow that precondition. Strict
descent is all the caller needs. The stronger exact ceiling formula is
unnecessary for this proof.

For row reconstruction, the output head must come from row i and the
output tail must be bounded by the input suffix beginning at i+1.
Taking the tail of row i gives strictness. Consuming the same row twice
fails the suffix condition. For an optional pair, prove the property
only for the second field on success. A recursive success on the
remaining rows supplies the same conditional hypothesis. A failure
supplies no usable result. This treats the cases for a rectangular
matrix and a ragged list of lists separately.

For the split, the invariant states that the two lengths are min(n,L)
and L minus min(n,L). Zero count returns an empty prefix and the input.
An empty input yields two empty lists. For positive count and nonempty
input, the induction hypothesis applies at (n-1,L-1). Prepending one
cell to the prefix and returning the second field unchanged establishes
the equations. A wrapper using floor(L/2) for the *same* list gives
two strict bounds when L is at least two. The proof checks resolved
operations, binder identities and each return of the splitter. Neither
a familiar helper name nor an unverified external summary suffices.

### Structural traversal and finite growth

An audit of `term-children` found a problem with the first proposed
proof. For references it can manufacture index terms from implicit
arguments. Claiming that every output is a proper subterm would give
the imported helper an unjustified contract. The explicit syntax fold
in [core/syntax](../compiler/cinch/core/syntax.cinch) keeps recursive
binding spines as real children and visits them in the required order.
The collector needs no implicit terms. The checker verifies the local
child enumerator on every return and instantiates its element relation
at the popped node. Append must preserve the identical pending tail.
Callers import the checked fold, avoiding a new interface trust rule.

In [stratification](../compiler/cinch/rel/stratify.cinch), let A be the
number of active summaries and N the total number of IR nodes in the
discovered bodies. Only read nodes introduce an origin. Substitution
selects a capture or actual that already has an origin. The four
directions give at most 4AN possible facts across the whole system.
Neither paths nor source locations participate in equality. A batch
has unique keys and reads one snapshot. It wakes another batch only
after inserting a previously absent fact. Thus at most 4AN transitions
can lead to another nonempty batch. Check stability even at zero
remaining transitions. A violation produces `E-REL-CONVERGENCE` and
the engine refuses to solve from partial dependencies. This is a
derived bound for this finite computation. It introduces a counter in
the compiler and no evidence in a user's compiled program.

### Verification of the six obligations

Each of the five library definitions now checks with its original
body. The check used verbatim definitions with their helpers for
`sort-by`, `sconcat` and `transpose`, and the entire `data/matrix`
module. Restoring each marker caused `E-REDUNDANT-DIVERGES`, including
on the additional `column-widths` definition. The isolated `data/list`
module could not resolve the prelude's `Add Int` against the pinned
interface by itself. The extracted definitions use the ordinary
prelude. The unrestricted `unfold` control still failed termination
checking.

The two compiler definitions are checked in the self-hosted build.
The native [fold test](../compiler/programs/Run.ExplicitFold.cinch)
visited the erased argument, refinement witness and recursive group
members in the expected order. The [dependency test](../compiler/programs/Run.HelperClosure.cinch)
checked a cyclic helper with no reads, a cycle with negation and repeated
reads of the same key. Both polarities reached the root exactly once.
A separate mutation removed the unchanged-set return from `transfer`
in a temporary copy of `cinch/rel/stratify`. Requeueing the empty
self-cycle returned the expected `E-REL-CONVERGENCE` diagnostic.
The native [size-change tests](../compiler/programs/Run.SizeChange.cinch)
also returned zero.

The three `aggregate_` tests exercise five accepted cases and fourteen
refusals. They include mutations to the midpoint, split fields, minimum
length, a nested call on the original input, an unchanged or duplicated
row, a parent reinserted into its own child list and the wrong pending
tail. The Rust seed passed all three tests. The library definitions have
no added arguments, proof data or new matches.

Relative to 99045c896 this removes seven top-level markers. Relative
to c39c7b751 the compiler goes from 2,071 to 2,055 and the library from
1,614 to 1,605. These counts include the refactored traversals.
The checks are deliberately limited to the supported local definitions,
operators and projections. Arbitrary relational postconditions, imported
helper summaries and arbitrary higher-order wrappers remain separate work.

### Reproducing the final checks

Use a 64 MiB process stack on Linux. For the bootstrap, first build an
intermediate compiler with the checked child-list rule before switching
the reference traversal to the new fold. Commit 29d258162 isolates
the prerequisite for rebuilding from the previous checkpoint. This allows the previous
compiler to verify the fold. Pass that intermediate executable to
`tooling/bootstrap.sh --seed-stage3 <path> -j 3 check`. Stage 2 and
Stage 3 matched byte for byte. The smoke tests, interface check and the
probe that changes compiler behavior by changing its source passed.
Stage 3 checked 462 modules and reused 475 objects. It used 887.9 CPU
seconds and peaked at 2.39 GiB. Both exceeded the stored baselines of
412.4 CPU seconds and 1.08 GiB. This run overlapped the Rust tests.
These are whole-build observations. The baseline was left unchanged.

The independent `tooling/module-build.sh --fixpoint --no-shared-cache`
run used Stage 3 as the builder, its base interfaces and the matching
library object and runtime archive. Pass 2 compiled all 462 modules.
Every module matched byte for byte, and all three smoke tests passed.
The discovered roots matched those of the previous build.

Run `tooling/check-compiler-layout.sh`, `python3 tooling/termination_model.py`
and `tooling/run-stage-targets.sh --stage 3`. All 13 tests in
`sct_termination` passed. For `termination_regressions` the Stage 3
filters were `aggregate_`, `structural_`, `redundant_diverges` and
`a_case_fallthrough`. These passed 3, 7, 1 and 1 tests respectively.
Another 34 source tests passed using the same Stage 3 frontend wrapper.
The seed regression binary passed 105 fixture tests and eight additional
tests covering tasks, IR emission, local recursion and dispatch. The
three aggregate tests passed independently on the seed too. The union
is 159 distinct passing regression tests out of 172. This run omitted
the thirteen groups named `round6_` through `round18_`.

## Should divergence be an effect?

The [effect refinement design](effect-refinements.md) develops this
proposal into verification rules and an implementation plan. The
experiments below record the behavior that motivated it.

**Design proposal, pending implementation.** Give function types an
inferred termination effect that has no handler. Keep it independent of the
choice to suspend a computation. Preserve the existing source signatures
and the explicit opt-out for a recursive definition whose own progress
cannot be established.

Cinch previously retired the visible `Diverge` label. The reasons in
[the surface design, §7.7](surface-syntax-v2-proposal.md#77-totality-diverges-cancellation-guarded-concurrency-and-blocking-ffi)
still matter. Requiring every caller to write the label imposes a
migration cost. Also, `[e] T` can denote a deferred computation, with
rules for implicit forcing. Inferred divergence must never introduce a
thunk, change the calling convention, require a handler or alter when a
function runs. It should be visible in inspection tools and diagnostics.

The precedent for higher-order inference is Leijen's
[Koka, §§2.3 and 2.7](https://arxiv.org/pdf/1406.2061#page=4).
A function such as map can share an effect variable with its callback.
F*'s [Tot and Dv](https://fstar-lang.org/tutorial/book/part4/part4_div.html)
give the relevant distinction for proofs. A partial computation can
satisfy a postcondition whenever it returns. Such a postcondition gives
no license to normalize the computation in the kernel.

### The experiment

With a looping binary function `spin` marked `#[diverges]`, a total
binary function `plus` and `ignore f x = x`, put
`#[deny(undeclared-diverges)]` on each test caller. Use the same
resolved `data/list.foldl` in all the list cases.

| Expression | Current self-hosted checker | Required under the proposal |
|---|---|---|
| `foldl plus 0 xs` | Accepts | Accept |
| `foldl spin 0 xs` | Rejects | Reject unless the list is proved empty |
| `foldl spin 0 Nil` | Rejects | Accept |
| `ignore spin 0` | Rejects | Accept |
| `ignore spin (spin 1 1)` | Rejects | Reject because evaluating the second argument loops |
| `forward spin xs` where `forward f xs = foldl f 0 xs` | Rejects | Preserve the condition through the wrapper |
| `foldl (\a x -> spin a x) 0 xs` | Rejects | Reject when a callback invocation is possible |

The ordinary runtime caller without the lint passes today. The current
[call graph](../compiler/cinch/infer/termination.cinch) follows a reference
to `spin` in all these positions. Its exported flag
`diverges=uncancellable` cannot describe a condition on an argument.
Keep conservative reference collection for checking recursive cycles.
Changing that graph to omit function values would miss higher-order
recursion.

### A propagation rule

For a saturated fold over an already evaluated finite list, the intrinsic
loop decreases the length. The remaining obligation is that each
reachable invocation of the callback returns. In the simplest conservative
abstraction the result may diverge when the list may be nonempty and the
callback may diverge. Union this with the effects of evaluating the callee
and all strict arguments. Plain effect polymorphism handles an unknown
list. Accepting the known empty case additionally needs a guard from the
constructor analysis. A returned closure carries its own condition until
application. In a curried function each application can itself do work.

1. Infer invocation conditions per value parameter from the checked body.
   Track direct application, forwarding, partial application, returns and
   discarded results. Propagate these conditions to a fixed point across
   a recursive component. An unresolved escape requires conservative
   treatment. Absence of a summary cannot establish totality.
2. Instantiate at calls using resolved arguments. A recursive callback
   that visits a child still needs the element provenance proof in the
   size-change pass. Recursing on the accumulator can revisit the entire
   input. Unconditional self-recursion can never discharge itself by
   solving the circular equation `d = d` with `d` set to false.
3. Export the checked conditions, version their representation and include
   them in interface invalidation. Retain the conservative flag for old
   consumers. Test import, re-export, aliases, genuinely unknown function
   values and wrappers. The same test must pass through both compilers.
4. Require the instantiated effect to be empty where termination is
   mandatory. Ordinary callers can inherit the inferred effect silently.
   A timeout may let a caller return a timeout result under a separately
   checked cancellation contract. It cannot certify termination of the
   interrupted computation.

A useful control is `unfold`. A total callback can return
`Some (x, seed)` forever. Proving the callback total leaves an independent
obligation to show that the producer eventually stops.

### How the conditions compose

A useful second lesson from F* is to give sequencing a proof rule.
In the [F* account of effect refinements](https://fstar-lang.org/tutorial/book/part4/part4_pure.html),
a weakest precondition maps a desired result predicate to what must
hold on entry. Start with two judgments for a computation `c` and
result predicate `Q`.

* `returns(c, Q)` requires every returned value to satisfy `Q`.
* `finishes(c, Q)` additionally requires evaluation to finish.

For strict sequencing `let x = c in k x`, use
`finishes(c, λx. finishes(k x, Q))` for the total judgment. The
corresponding partial rule uses `returns` in both places. The result
qualifiers in the list checker are instances of the partial judgment.
A call can reuse them after matching its result. A logical definition
still needs the total judgment. This lets a merge sort prove progress
of both recursive calls independently of whether a comparator returns.

Use Koka's shared variable for a callback's latent effect. For a finite
list of evaluated values the fold contributes the guarded condition
`nonempty(xs) ∧ mayDiverge(step)` once its own descent is proved.
For an unknown list this simplifies conservatively to the callback
effect. For `Nil` it vanishes. The strict sequence that evaluates
`step`, the initial accumulator and the list is checked separately.
A wrapper exports the condition on its own formals. A returned closure
retains the condition on the application that invokes it.

For a poll in scope r, a shutdown proof substitutes true in the
continuation when cancellation in r is already pending. With an ignored
Boolean that continuation is identical on both outcomes. If it invokes
the worker again on unchanged state the total judgment fails.
A general effect row describes possible operations. It cannot by itself
prove how their return values control the next recursive call.

### What the green-thread scheduler needs

A major reason for retiring the old label was structured cancellation.
A single bit could make the entire foreground computation look divergent
when its background task was designed to run until cancelled. An
imprecise termination checker magnified that problem. We should exploit
the stronger proofs before deciding how much information to expose in
signatures.

The runtime implementation of
[`cinch_task_poll_cancel`](../seed/runtime/src/abi.rs) calls
[`yield_now`](../seed/runtime/src/sched/fiber.rs) and returns the
current task's cancellation flag. No exit is forced. Consider these
workers in `with-background`, with the recursive definitions marked
`#[diverges]`. The table assumes terminating work between polls.

| Worker body | Always returns | Offers the scheduler control on every infinite run | Stops after a request |
|---|---|---|---|
| A finite fold with a total callback | Yes | Vacuously | Eventually |
| `worker n` | No | No | No |
| `do { _ <- pollCancel () ; worker n }` | No | Yes | No |
| `if pollCancel () then 0 else worker n` | No | Yes | Yes |
| `if pollCancel () then worker n else worker n` | No | Yes | No |

The direct self-hosted type check accepted all four recursive variants.
Use `worker: Runtime r => Nat -> [Cancel r] Int` and
`main: [Async r, Cancel r, IO r] Int`, with
`main = with-background (do { _ <- worker 0 ; () }) 0`.
The seed's regression syntax uses `poll-cancel` and `main: [IO r] Int`.
The seed refused the worker with no poll and accepted the discarded
poll and the worker that exits on cancellation. These are check-only
experiments. No infinite worker was run.
The two frontends also differ on the retired label. The seed rejected
`step: Nat -> [Diverge] Nat` with `step x = x`. The self-hosted
frontend accepted the signature, charged the row to a caller and still
rejected `step x = step x` without `#[diverges]`. Reusing the spelling
alone would leave the two policies inconsistent.

The [executable model](../tooling/termination_model.py) tests three
properties on nine workers. An independent path enumeration agrees on
all 1,024 two-node graph and yield-set combinations. Each node describes possible next
steps both before and after a sticky cancellation request. Mark a yield
only when the scheduler really gets control. Collapse a segment of work
only after proving its termination and accounting for its exits. Keep
unknown callbacks and blocking waits explicit. The distinction between
termination of a segment and the resource bound for that segment also
appears in [Resource Control for Synchronous Cooperative Threads](https://arxiv.org/abs/cs/0512057).
Cinch does not have the synchronous round semantics of that paper.

* **Return.** Every execution finishes. To reason about callbacks use
  the conditional effect at each application. A well-founded recursion
  proof discharges a cycle, leaving the obligations of its callees.
* **Cooperation.** Cut the graph at scheduler opportunities and prove
  termination between them, including the portion reached after a cut.
  This permits an infinite sequence of finite steps. Even a total fold
  over an arbitrarily large input can occupy one worker for an arbitrarily
  long time. A latency guarantee needs a work bound or additional yields.
* **Shutdown in scope r.** Start from every reachable state, including
  the instruction after a poll returned false. Assume future polls of
  this scope return true. Prove that all paths finish under that
  assumption, including cleanup and child joins. A poll of another
  scope supplies no such fact. A blocking call also needs a guarantee
  of returning or waking on cancellation. The argument assumes fair
  scheduling of runnable fibers and delivery of the request.

For `with-background child foreground`, preserve the foreground's
termination condition. Discharge the child's possible infinite lifetime
only if it cooperates, receives the matching request when the foreground
exits and finishes shutdown. The same proof must cover join and cleanup.
A race still needs a reason for at least one branch to finish. A timeout
needs a running timer and a way to regain control. None of these facts
permits unfolding the child as a total function in a proof.

The next compiler experiment should infer this information alongside
the existing interface flag and compare diagnostics in both frontends.
Start with strict calls and the two branches of a resolved poll. Exercise
an ignored result, nested callbacks, masked cancellation, distinct scope
identities, mutual recursion and cross-module calls before changing
admission of structured tasks. Preserve the existing linear cleanup
checks at each real cancellation point.
