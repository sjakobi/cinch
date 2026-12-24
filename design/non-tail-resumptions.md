# Stack-safe non-tail resumptions

The native backend uses an iterative driver for captured resumptions.
Direct replies and aborts retain their evidence dispatch paths. This
covers direct calls of a known resumption binder in supported expression
contexts. The compiler still needs a control summary for opaque calls.

## Reproducer before the change

In the local tree-fold lane, I compiled the following shape with the
rebuilt Stage 3 compiler, current separately compiled library and runtime,
and linked with clang -O2 on arm64 macOS. The operation has the default
one-shot discipline. Only the clause changes between the two runs.

```cinch
import data/nat
effect Ask
  ask: Nat -> [Ask] Nat

#[decreases(n)]
walk: (n: Nat) -> Nat -> [Ask] Nat
walk n x = if n == 0 then x else do
  y <- ask x
  walk (n - 1) y

main: Int
main =
  let result = handle (walk 100000 7) with (handler Ask
        return x -> x
        ask a resume k -> 1 + k a)
  in if result == 100007 then 0 else 1
```

I set `CINCH_STACK_SIZE=256K` and enabled leak and allocation checks.

| Clause | Requests | Observed |
| --- | ---: | --- |
| `k (a + 1)` | 100,000 | Returns 100,007, no leaks, 100,011 allocation blocks |
| `1 + k a` | 64 | Returns 71, no leaks |
| `1 + k a` | 100,000 | Stack exhausted, exit 73 |

Both emit a self loop for `walk`. The tail case installs a direct slot.
The second installs a capturing slot, even though it calls the
resumption only once. The two programs give equal answers **here**.
They supply different replies to the computation. A general rewrite
from the second to the first would be unsound. A program that branches
on its reply distinguishes them.

## Two continuations

The old runtime iterated ordinary frames and concatenations. However,
`cinch_ev_resume_apply` entered `run_under_handler`, which could call
`apply2` to dispatch a newly caught operation. Its clause called the
next resumption before returning. Also, the rehandle node recursively
entered another prompt. The frame that remembers the pending addition
belongs to the **clause invoking** the resumption. It is absent from
the captured chain of the **computation being resumed**. Replacing
just the chain walker cannot recover this pending work.

Use the handler and local continuation pairing in section 6 of
[Effect handlers via generalised continuations](https://homepages.inf.ed.ac.uk/slindley/papers/ehgc.pdf)
as the semantic model. The implementation can specialize it for Cinch's
existing deep handlers. Preserve the fast paths of
[Generalized Evidence Passing](https://www.microsoft.com/en-us/research/wp-content/uploads/2021/08/genev-icfp21.pdf).

## Counting resumes on a clause path

The self-hosted classifier uses the resolved resumption binder. Along a
sequence, add the direct uses from each part. For a conditional, add the
test's uses to the minimum and maximum across the two branches. A guarded
case may continue to a later alternative after evaluating the guard.
A call that receives the binder as data can store it and call it later,
so an escape makes the invocation count unknown. The source usage check
still counts consumption separately. Passing a value to a function once
cannot establish that the function invokes it once.

The `resume_paths` fixture compiles the retaining helper separately. These
are normal-path facts and residual calls in the handler's own Stage 3 IR.
The capture mask uses bit zero for transfer to the iterative driver and
bits one and above for operation slots.

| Handler | Demand | Abort / capture masks | Caught test | Take continuation |
| --- | --- | --- | --- | --- |
| Direct reference, exclusive branches | Exactly once, tail | 0 / 0 | 0 | 0 |
| Discarded | Zero | 2 / 0 | 1 | 0 |
| Optional | Zero or one | 0 / 3 | 1 | 1 |
| Pending addition | Exactly once, pending work | 0 / 3 | 1 | 1 |
| Sequential | May repeat | 0 / 3 | 1 | 1 |
| Stored by imported helper | Unknown | 0 / 2 | 1 | 1 |
| Mixed operations | Zero on slot 1, pending work on slot 2 | 2 / 5 | 1 | 1 |

A strict `let r = e in r` evaluates `e` once and returns the same value.
If it suspends, the only pending action is returning the result unchanged.
Both compilers therefore recognize a tail resumption through this binding
and remove the binding when stripping the tail call. The result reference
must name that binder. Any arithmetic on the result still needs a frame.
The test distinguishes the two paths by weighting successive replies and
by applying a nonidentity return clause on each replay.

The emitter consults the masks only after the yield marker matches this
prompt. A matching abort-only prompt needs just the identity closure.
A matching capture-only prompt always takes the continuation. A mixed
prompt checks the runtime yield kind. A yield for an outer prompt still
runs the full propagation path, even across a shadowing handler. The
argument assumes correct effect masks and marker matching. It does not
prove that a clause returns, that effects cannot abort earlier, or that a
retained callback is linear.

## A driver with explicit returns

Use one driver per active execution boundary, with state belonging to
the fiber. Store stable prompt records. The current evidence list points
to stack-local entries, so never suspend with a pointer into an unwound
Rust frame or a relocatable vector. Store the following logical data.

* A captured value owns the delimited computation, handler environment
  and intervening prompt descriptions.
* A pending return owns the code and live variables after a particular
  invocation of that value, plus the caller's dynamic context.
* The driver owns the active prompt and pending return stacks. They must
  participate in cancellation, unwinding and collection.

| Event | Machine transition |
| --- | --- |
| Operation | Split at the matching prompt. Run its clause outside the prompt with the operation argument and captured computation. Preserve intervening handlers in order. |
| Resume | Save the caller's remaining clause when it has work left. Install a fresh deep prompt and replay the captured computation with the reply. Transfer control to the driver. |
| Body completes normally | Pop its prompt and evaluate its return clause in the outer context. Deliver the resulting value to the pending caller. |
| Operation clause completes | Deliver its answer directly. Applying the same handler's return clause here would apply it twice. |
| Another yield or nonlocal exit | Locate its target in the current dynamic context. Capture or discard exactly the intervening frames, including outstanding clause returns if crossed. |
| Rehandle or drop | Install or release frames iteratively. Never recurse through an arbitrarily long prompt chain during replay or teardown. |

For `k 1 + k 2`, the first pending return retains the original
resumption. When the first answer arrives, the next return retains
that answer while the second invocation runs. Each invocation gets its
own cursor. Effects before, between and after invocations remain ordered.
Only duplicate values the type and ownership rules allow. Sharing a
continuation does not by itself specify whether a mutable cell is shared
or restored.

## Compiler contract

[Seed](../seed/src/check_terms.rs) and [self-hosted lowering](../compiler/cinch/runtime-ir/resume.cinch)
identify applications by local binder identity. They mark a suspension
point for the existing evidence splitter without changing the source type.
Bit zero of the capture mask certifies the handler. Operation slots start
at one. If a capturing clause might pass its resumption through an
unrecognized context, the handler keeps synchronous application.

The first synchronous application enters [Driver](../seed/runtime/src/effects.rs).
During certified dispatch inside this driver the closure stub parks its
owned resumption and reply in fiber-local state. A private capture with
reserved marker zero makes the caller save its pending work. The driver
consumes the transfer before processing any ordinary yield, saves the
caller below a fresh prompt and restarts the captured computation.
An empty prompt pops its evidence before running the return or operation
clause. Each rehandle pushes a stable evidence entry and a stack depth.

A single pending return can bypass the linked capture node. For consecutive
copies of the very same closure above the current prompt, store a count.
Each occurrence owns one reference and still invokes the closure once.
On a new capture, materialize the suffix in execution order. On abort,
drop the outstanding references. This needs no assumption about addition
or any other source operation. Distinct closures still take linear space.

The bounded-stack argument covers repeated requests through this
protocol. Each direct call returns to the dispatch loop before the next
prompt is installed. Opaque calls, fresh nested synchronous entries and
independently recursive user code can still grow the native stack.

### Further work

Generalize with a separate internal control-transfer summary. A
function argument can be a resumption even when its visible effect row
is empty. An escaping closure, an imported higher-order helper or
overapplication can hide pending work. Carry the summary through
specialization and interfaces, with a conservative entry for unknown
calls. Use an explicit internal transfer result or out-parameter.
Never interpret an ordinary result word as a driver command. Normal
calls proven unable to transfer retain their ABI. At a foreign boundary
require an explicit adapter before promising stack safety across it.

This is selective continuation-passing, following the general direction
of [Type Directed Compilation of Row-Typed Algebraic Effects](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/12/algeff.pdf).
The new control summary and ABI are Cinch design proposals. Source
effect rows alone do not prove this optimization sound.

## Storage and specialization

1. Preserve direct replies and aborts. A mostly ordinary fold should
   have no per-element driver dispatch. The handler application now passes
   the complete argument vector in one call.
2. Start with immutable frames and explicit cursors. For unique,
   nonescaping one-shot paths, use packed frames in chunks and move
   fields out on pop. A one-shot resumption can still be nested inside
   a shared outer segment. Check ownership before destructive reuse.
   [Multiple Resumptions and Local Mutable State, Directly](https://steuwer.info/files/publications/2025/ICFP-Multiple-Resumptions-and-Local-Mutable-State-Directly.pdf)
   develops a reference-counted approach to avoiding unnecessary copies.
3. Defunctionalize known continuations into a label and their live
   fields. A closed finite set of labels can become a local loop.
   Arbitrary pending work may take linear live space in the nesting
   depth even when native stack use is bounded.
4. Compress a run of pure frames if it denotes a proven composable
   action. For pending contexts `x <> [ ]`, the outermost operand
   comes first. Maintain `apply(pending, r) = acc <> r`. Appending an
   inner frame with operand `x` changes the accumulator to `acc <> x`
   by associativity. Use an empty state and peel the first operand for
   a semigroup. For `[ ] <> x` reverse the update order. Require the
   actual checked operation, purity, totality and no observable change
   to evaluation, faults or cleanup. Flush or preserve the summary at
   boundaries where the frames can be observed separately. A multi-shot
   invocation needs its own logical snapshot. This connects
   [issue 41](https://github.com/iand675/cinch/issues/41) to
   [Tail Recursion Modulo Context, section 4.5](https://antonlorenzen.de/papers/trmc-jfp.pdf).

Compare stack switching if the captured path dominates real workloads.
[Virtualizing Continuations](https://pldi26.sigplan.org/details/pldi-2026-papers/46/Virtualizing-Continuations)
uses virtual addresses for lexical handlers. Cinch would need an
account of dynamic evidence lookup, native pointers and cleanup before
adopting that design. Switching stacks alone does not compress pending
additions.

## Proof and acceptance gates

Define a reference evaluator for the handler fragment. Plugging the
local continuation into its prompt and then into all pending returns
must reconstruct the source evaluation context. Show each transition
preserves the answer and ordered operation/reply trace up to
administrative steps. Prove a separate ownership invariant for moves,
sharing and drop. Require each unbounded cycle to return to the driver
or jump locally with bounded native call depth. Local algebraic proofs
alone do not establish this last property.

Run the paired probe, a nonassociative pending computation, deep
rehandling across distinct labels, an outer abort during replay, and
two sequential resumptions with distinguishable replies and a
nonidentity return clause. Include a resumption passed through an
imported helper. Check release on cancellation and abandoned captures.
Compare both compilers on 256 KiB with leak and reference-count checks.
Measure peak live bytes, allocation counts, IR back edges and paired
timings against a manual accumulator for compressible work and a
manual frame stack for irreducible work. Benchmark repeated capture
and replay of a shared prefix to detect accidental quadratic copying.

## What is checked

[The inductive proof](continuation-replay.cinch) uses a free syntax of
invocations. A token stands for a closure and its environment. For all
prefixes, suffixes and replies it proves

```
replay (attach prefix suffix) x = replay suffix (replay prefix x)
```

The empty prefix is immediate. For each of the two nonempty cases,
the first invocation updates the trace and the induction hypothesis
applies to the remaining frames. The file also proves the one-step
equations for extending and consuming a repeated run and for finishing
a prompt. Check it with the Rust seed's `cinch check`. Swapping the
two invocations in the final equation fails with an index mismatch.
[The shared proofs](../seed/tests/cinch/cross_call_effects/continuation_laws.cinch)
unfold the recursive definitions in both compilers. They check the empty
prefix and both inductive steps separately, plus the local laws for runs, prompts and singleton frames.
Only the two step cases take an induction hypothesis. Negative tests
reverse the calls and discard an unknown suffix. The self-hosted checker
still struggles to elaborate the single recursive proof term above.

The self-hosted reducer matches typed constructor indices against Core
patterns and reconstructs constructor applications from the checked body.
A decision on an unknown constructor must block. For a monomorphic call
with a direct case on a symbolic input, the reducer can preserve the
application as an index, including its qualified identity, arguments and
result carrier. That lets reduction continue around the unknown call.
The rule uses no source names and grants no equation for the unknown
suffix.

These proofs cover the order of application in the model. They do
not verify the compiler's suspension analysis, runtime pointers, RC,
cancellation, or the correspondence of all runtime transitions to
the model.

[The executable fixture](../seed/tests/cinch/cross_call_effects/continuation_machine.cinch)
checks deep requests, distinct captured values, weighted multi-shot
branches, nonidentity returns, outer recapture and abandonment. The
runtime unit test also builds 10,000 nested rehandle nodes. The
integration test limits the fiber to 256 KiB and checks peak allocations
separately because RC debugging quarantines freed memory.

## Measuring the remaining gap

Set `CINCH_BENCH_RESUMPTIONS=1 RUST_TEST_NOCAPTURE=1` when running
the `cross_call_effects` integration target. Use the same separately
built base and native runtime as the compiler under test. Each mode
runs one million requests. The harness warms both modes, records
allocation counters separately and alternates launch order over 20
pairs. Timings include process startup. Ratios are medians of paired
ratios. The accumulator is a lower bound for this particular answer.
It would change the replies of the pending clause. The order-sensitive
reference builds and consumes a Cinch list of frames.

### Which allocations disappear

* The vtable call and captured dispatcher already have the evaluated
  operands and the final resumption. Each supplies a single argument
  vector to the normal apply stub. This preserves operand order and
  eliminates the intermediate partial application. An arbitrary curried
  source call can run code between arguments and has no such guarantee.
* A capture keeps its last frame separately. A second frame spills the
  previous one. Splicing or crossing a prompt flushes the slot before
  manipulating the chain. For a singleton the resumption owns the closure
  directly. Its block kind distinguishes it from a chain. The bare-frame
  proof checks that this representation invokes the frame before the suffix.
* On a unique local resumption the driver moves the vtable, dispatcher
  and continuation out of their counted slots, zeroes the slots and
  keeps the empty block until another dispatch or driver exit. Shared
  resumptions retain their fields and duplicate references for replay.
* While applying a unique inline frame with only immediate counted
  values, the fiber can hold one extra reference. During capture the
  next closure allocation can take it exactly once if its reference
  count has returned to one and both layout and payload size match.
  The old stub has then consumed its reference and there are no owned
  children to release. Ordinary return drops an unused reservation.
  Scoped allocators, arenas, shared frames and boxed captures bypass
  this optimization. No global pool or free-list accounting is involved.

The allocation regression compares 100,000 with 1,000,000 requests.
The direct and repeated-addition cases must stay flat within startup
slack. The order-sensitive test allows one additional block per request
for the caller payload. These are bounds on the specific workloads.
A boxed environment or several intervening calls may still need a chain.

### Before handler specialization on arm64 macOS

Separate runs of the filtered integration test after the suites finished.
The Stage 3 compiler reached the bootstrap fixed point. Each row compares
modes of the same executable. Blocks and peak live bytes cover the whole
effectful process, including startup.

| Compiler | Work | Effect ms | Handwritten ms | Paired ratio | Previous blocks | Blocks | Peak bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Stage 3 | Direct reply | 17.01 | 9.44 | 1.80× | 1,000,024 | 24 | 2,694 |
| Stage 3 | Pending addition | 78.82 | 9.68 | 8.12× | 4,000,028 | 32 | 3,183 |
| Stage 3 | Ordered frames | 104.75 | 23.29 | 4.50× | 5,000,045 | 1,000,049 | 56,780,295 |
| Seed | Direct reply | 17.53 | 6.72 | 2.58× | 26 | 26 | 2,633 |
| Seed | Pending addition | 70.13 | 7.27 | 9.48× | 3,000,030 | 32 | 2,914 |
| Seed | Ordered frames | 95.00 | 20.95 | 4.56× | 4,000,047 | 1,000,049 | 56,780,026 |

Previous blocks were measured with the iterative driver before batching
handler arguments and reusing continuation storage. The Stage 3 pending
case went from 184,003,089 cumulative bytes to 3,331. Ordered replay
still peaked at 56.8 MB compared with 24.0 MB for the manual list.

## Specializing a known handler

The [self-hosted pass](../compiler/cinch/runtime-ir/handler-loop.cinch)
works on checked Core before partial evaluation. The
[seed pass](../seed/src/check_handler_loop.rs) works on elaborated bodies
after lambda lifting and before evidence lowering. Both keep the original
callee for other callers. They use the effect label, operation slot,
binder identities and checked call structure. Neither needs a particular
function, operation or effect name.

The current entry is a monomorphic definition with a single clause
handling a saturated call, an identity return clause and a visible
recursive callee. The seed retains previously checked bodies with a
request and self-reference. The self-hosted pass indexes the definitions
available in its lowering scope. Both bound candidate size. An imported
signature alone cannot supply a loop body.

### Following a callback

At a saturated call to a monomorphic wrapper, match its variable
parameters against the actual operands. The wrapper must handle a call
through one of those parameters. Substitute a known function definition
for that parameter and forward only values such as local variables and
integer literals. Reuse the wrapper's checked label and clauses. This
avoids moving computations across the point where the handler is
installed. In particular a partial application can have observable
behaviour. Reject it, unknown callbacks and clauses capturing other
wrapper parameters.

The release compiler requests the needed bodies from the provider's
portable syntax table and rechecks them before lowering the client.
The scope of a do binder starts after its right-hand side. Operation
parameters and the resumption binder are confined to their own clause.
A missing or rejected body leaves the ordinary call available.
The seed uses previously checked definitions and records reads of both
the wrapper and the computation. The module regression changes only the
provider's reply and checks the result and local loop back edges in both
builds.

### Choosing a handler at run time

For a conditional between two literal handlers of the same simple
effect, elaborate the selector outside the prompt. Place a separate
handle in each branch. The selector executes once and only the selected
computation runs. This rule duplicates only an application spine of
variables and integer literals, so it cannot duplicate nested handles.
Ordinary conditional checking still checks both arms, including their
effect, usage and proof obligations.

At a checked conditional entry, specialize the arms independently. Keep
the original selector. Commit the pair only when both specialize, with
one split per entry. In the module fixture one choice generates a single
loop and the other generates a forward and a counted replay loop.
The `select-left` and `select-right` equations check selection on replay
traces, and a negative test swaps the selected arm. An unknown handler
value has no such finite set of bodies available to this pass.

### Direct reply

For a terminal resumption, the clause classifier already exposes the
reply expression. Bind the payload in order, even when the clause ignores
or repeats an argument. Freshen local binders before inserting the reply
at the operation site. Redirect saturated tail calls to a private worker
only if the transformation discharges all yielding paths. The original
evidence lookup, slot-mode check, application and yield tests disappear
from this worker. A call to the original function under a different
handler continues to use its original calling convention.

### One closed return frame

Suppose an edge always performs one request and then recurs. The clause
computes a reply `r(a)` and returns `F(k(r(a)))`. The suffix `F` must
have no free local except the result of the resumption. The self-hosted
pass accepts an explicit strict binding or a checked binary method with
a literal left operand. The seed sees the strict binding after elaboration.
Moving an arbitrary partly applied function across a resumption would
change evaluation order.

For this case the two workers have the following shape.

```text
forward(depth, state)
    if finished(state) then replay(depth, result(state))
    else let reply = r(payload(state))
         in forward(depth + 1, next(state, reply))

replay(depth, answer)
    if depth == 0 then answer
    else replay(depth - 1, F(answer))
```

The invariant at entry to `forward` is a stack of exactly `depth` copies
of the same closed frame. A recursive edge pushes one, and termination
transfers the original result to `replay`. The zero case returns it
unchanged. Each positive step applies one frame and decrements the count.
Both compilers use mathematical Nat operations, so the counter has no
machine-word wraparound. The existing `extend-run` and `resume-once` laws
and the new `drain-empty` and `drain-step` equations check these transitions
in the trace model. The step proof takes the induction hypothesis for
the shorter run. A negative fixture drops an invocation. The proofs
assume the pass has correctly established the edge and closure conditions.

No associativity or commutativity is required. The `deferred` fixture
doubles the input at each request, then applies a conditional update
once per saved return. On four requests the forward result is 16 and
the successive replay values are 21, 0, 5 and 10. The regression checks
both this outcome and loop back edges in the linked program's IR.

### One varying field

For `combine a (k (a + 1))` the saved field changes at each request.
Use the same typed list as the handwritten version. Bind the payload
once, compute the reply and push the original payload. A strict binding
around the resumption exposes the suffix directly. For the application
form the self-hosted pass also verifies that the head is a visible
two-parameter definition with variable patterns. That excludes a curried
function that could run code when given only its first argument.

The invariant is that restoring the list from head to tail reconstructs
the pending frames from newest to oldest. At the base case the result
is the initial answer. Popping `a` runs the original suffix on `a` and
the answer, then continues with the remaining list. The laws
`unwind-empty`, `unwind-step` and `unwind-order` check this simulation on
invocation traces. The negative test swaps two distinct tokens. These
are proofs of the model equations.

For escaping resumptions, `move-field` and `retain-field` model one
live field of a resume shell with an arbitrary number of other edges
to the field. A unique shell transfers its edge to the prompt. After
the prompt releases it, only the external edges remain. A shared
shell retains its edge throughout, so installation must add one for
the prompt. Negative tests swap each transfer policy independently.
These equations assume a live field and correct uniqueness information.
The compiler's recognition checks, emitted ownership operations and
runtime pointer manipulations remain outside the proof.

The self-hosted worker takes the stack last. This keeps the original
operand order and lets the final constructor consume its inputs after
their last uses. Putting the stack first generated two redundant
retain/release pairs per request despite identical allocation counts.

The module fixture compares a named helper with an inline subtraction.
For a dependent arrow the lifting check verifies its original scheme at
empty scope. A parameter introduced inside the arrow can occur in a
later obligation. A free outer index would prevent lifting. The original
branch and discharged call travel together into the replay worker.
Both the local and imported tests require loop back edges for the
inline form. Reversing the guard must fail to establish `a <= r`.

One node per request is still linear space. There is no per-frame code
pointer, partial application or evidence lookup. The generated list
uses ordinary ownership lowering. Escaping or repeated resumptions
remain on the general driver. The fixture keeps a nonidentity return on
that path for 100,000 requests with RC debugging and a 256 KiB stack.

### Resuming an escaped continuation

The first prompt and work item live inline in the driver. Entries
linked into the dynamic evidence chain need stable addresses. The apply
stub owns an outer cell for the entire synchronous run and lends it to
the driver. Nested prompts use individual heap cells. Moving the driver
or growing the spill vectors moves only handles to these cells. A pop
unlinks the entry before reusing its storage. The captured continuation
itself still owns its fields between calls. Shared captures keep their
original replay semantics.

A prompt records the work depth on entry. Only the element above that
depth can coalesce with another return. Runtime tests exercise this
boundary across vector growth and check that singleton replay has no
spill capacity, including when a shared continuation becomes unique.

The closure ABI borrows the ordinary word argument buffer until the
call returns. The self-hosted backend brackets that allocation with
LLVM stack save and restore after evaluating the arguments. Earlier
allocations and caller-owned return buffers keep their lifetimes.
The seed already allocates these slots at function entry. The escaped
loop regression consumes 100,000 suspended values in order on a
256 KiB stack and checks runtime allocation counts and live blocks.

In an isolated runtime comparison, the same Stage 2 release object and
base library were linked twice. The runtime source inventories differed
only in `effects.rs`. Both versions used the stack buffer fix. Over 20
alternating pairs after two warmup pairs the median times were 21.02 ms
before and 19.29 ms after. Total allocations fell from 600,012 to
300,012. Both runs allocated 300,002 Cinch heap blocks and finished with
zero live blocks. This measures driver overhead separately from the
cost of retaining the continuation and the step returned to its caller.

### Comparing the generated loops

The direct reference is an accumulator. The pending case has two
references. The accumulator is a lower bound that changes intermediate
replies. The handwritten `save-returns` loop preserves them and explicitly
counts then drains the pending work. The ordered reference saves a list.
The ordered handler now performs proof-constrained subtraction directly
inside the captured suffix.

One million requests per process on arm64 macOS, 20 alternating pairs
per row, separately compiled base and the usual startup costs included.
The two pending rows are separate runs of the same workload. Times are
medians. Each ratio is the median of the individual pair ratios. Local
build activity varied during sampling, so compare within pairs.

| Compiler | Work | Reference | Effect ms | Handwritten ms | Paired ratio | Effect blocks |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| Stage 3 | Direct | Accumulator | 13.03 | 12.74 | 1.05× | 23 |
| Stage 3 | Pending | Accumulator | 19.61 | 13.42 | 1.37× | 23 |
| Stage 3 | Pending | Save and replay | 19.68 | 18.92 | 1.06× | 23 |
| Stage 3 | Ordered | Manual list | 31.88 | 32.72 | 0.98× | 1,000,023 |
| Seed | Direct | Accumulator | 10.97 | 11.16 | 1.05× | 25 |
| Seed | Pending | Accumulator | 18.90 | 10.57 | 1.75× | 25 |
| Seed | Pending | Save and replay | 18.93 | 15.41 | 1.23× | 25 |
| Seed | Ordered | Manual list | 32.72 | 30.80 | 1.01× | 1,000,025 |

Each workload allocated the same number of blocks as its reference.
On Stage 3 the ordered case previously took 4.27× the manual list time
and peaked at 56.8 MB. Both implementations now peak at 24.0 MB. The
first version of the generated list worker took 1.15× the manual time
with the same block count. Moving the stack to the final parameter
removed two retain/release pairs from the forward edge. Near-equal
timings do not establish a speedup or identical code.

The seed still has a measurable gap on counted replay. The pending
workload also illustrates the cost of preserving the actual replies.
Replacing replay with a forward accumulator requires an additional
argument that changing those replies preserves all observations.
