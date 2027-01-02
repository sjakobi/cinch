# Effects, handlers, capabilities, and sequencing

When a function prints to stdout, reads a config value, or aborts with an error, Cinch tracks that authority directly in its type signature. Four distinct tools do the work without stepping on one another:

- **Effect rows (`[E]`)** declare *what* a computation may do on its return type.
- **Capabilities** (`[IO r]` runtime evidence and `#[capability]` types such as `effect/reader`) grant lexical *access* to runtime identities or scoped environments.
- **Effect handlers** (`effect` and `handle ... with`) interpret custom operations and discharge their labels from a row.
- **Sequencing** (`do`, `<-?`, and `do (Provider)`) controls how statements chain and short-circuit inside a function body without leaking into its signature.

Each stays independent: supplying a capability never removes an effect from a row, and handling an effect never alters how `do` sequences statements.

# Effect rows and computation types

## Effect row aliases

A module can name a closed row with `effects` and include it in another row
with `..`. The alias expands at the signature, so `Full Int` in the
example means `[IO, STM] Int`. The usual effect checks apply after expansion.
Alias declarations can appear in either order. Cycles are rejected.

<!-- cinch:run exit=42 -->
```cinch
effects Full = [..Base, STM]
effects Base = [IO]
identity: Int -> Full Int
identity x = x
main: Int
main = 42
```

Use `export Full` and an unqualified import such as `import Api (Full)`
to share a closed row across a module or package boundary. Clients can
use `Full Int` or include `..Full` in another row. The interface contains
the expanded labels, including those from private aliases.
Use a lowercase row variable
such as `..e` in a polymorphic signature. A closed alias declaration
cannot contain an open tail. Duplicate declarations and cycles are errors.
An alias can also appear in a callback type such as
`(Request -> Full Response) -> Full Unit`. At a module boundary the
consumer checks the expanded row.

## Writing a row directly

Every effectful result carries a prefix effect row `[...]` directly before its return type. Pure functions omit the brackets:

| Syntax | Meaning |
| --- | --- |
| `A -> B` | Pure function (empty row `[]`). |
| `[] B` | Pure deferred computation (suspended `B`). |
| `A -> [Poke] B` | Closed row containing exactly `Poke`. |
| `A -> [..e] B` | Open row consisting solely of row variable `e`. |
| `A -> [Poke, ..e] B` | Open row containing `Poke` plus tail variable `e`. |

Multiple labels inside brackets are comma-separated (for example `[Async r, IO r, Cancel r]`). An open tail such as `..e` must be a row variable. A spread such as `..Base` expands a closed effect alias in place.

Row variables have kind `Row`. Unconstrained row variables in a signature generalize automatically, or you can bind `(e: Row)` explicitly in `forall`. Annotating a row variable with another kind fails checking:

<!-- cinch:reject contains="incompatible kind or non-row use" -->
```cinch
callback: forall (e: Type). ([..e] Unit) -> [..e] Unit
callback f = f

main: Int
main = 0
```

In a curried function signature, effects belong on the final return type (`Int -> Int -> [Poke] Int`). Placing an effect row on an intermediate parameter arrow fails row unification against `[]`.

A declared row acts as an upper bound on the function body and an exact contract for callers. A body may perform fewer effects than declared, never more; omitting a performed label fails with `effect rows do not match`:

<!-- cinch:run exit=42 -->
```cinch
effect Poke
  poke: [Poke] Int

plain: Int -> Int
plain n = n + 1

poke-plus: Int -> [Poke] Int
poke-plus n = poke + n

main: Int
main = plain 41
```

<!-- cinch:reject contains="effect rows do not match" -->
```cinch
effect Poke
  poke: [Poke] Int

fired: [] Int
fired = poke

main: Int
main = 0
```

## Bidirectional auto-thunking (`[E] T`)

Writing `Unit -> [E] T` and wrapping arguments in `(\() -> ...)` adds noise wherever a function accepts a delayed or effectful action. In Cinch, a computation type `[E] T` suspends and forces automatically based on context:

- **In a `[E] T`-expecting position** (such as passing an argument to `catch` or `handle`), Cinch automatically wraps the expression (including a multi-line `do` block) into a suspended computation without double-thunking an existing computation value.
- **In a value-expecting position**, referencing a binding or nullary operation of type `[E] T` forces it immediately and adds `E` to the enclosing row.
- **Explicit pure thunks** use an empty row (`[] T`), carrying zero runtime overhead beyond a suspended closure.

## Row polymorphism and row properties

Quantifying over a row variable lets a higher-order helper accept both pure and effectful callbacks without duplication. Each call site instantiates the row variable to whatever effects its callback performs:

<!-- cinch:run exit=8 -->
```cinch
effect Poke
  poke: [Poke] Int

twice: ([..e] Int) -> [..e] Int
twice action = action + action

pure-call: Int
pure-call = twice 4

effectful-call: Int -> [Poke] Int
effectful-call n = twice (poke + n)

main: Int
main = pure-call
```

In this example, the pure call instantiates `e` to `[]` so `main` stays pure, while `effectful-call` keeps the Poke effect.

Higher-order concurrency and FFI combinators also check three structural properties on row variables:

- **`Direct e`:** Every effect in `e` resumes in tail position (never aborts or captures a multi-shot continuation). Foreign callbacks and cleanup brackets require `Direct` rows.
- **`Concurrent e`:** Implies `Direct e` and requires thread-shareable (`Share`) handler evidence for combinators such as `spawn`.
- **`ParSafe e`:** Implies `Concurrent e` and restricts effects to order-independent operations (required by `par-map` and `par-both`).

Each property lifts elementwise over rows: `P []` holds unconditionally, and `P [E, ..e]` holds when both `P E` and `P e` hold.

## Default totality and `#[diverges]`

Functions in Cinch are **total by default**, so recursion must terminate structurally or cite an explicit measure via `#[decreases(expr)]`. Functions that intentionally loop forever (servers, event loops, interpreters) carry the `#[diverges]` attribute instead of polluting caller effect rows:

```cinch
#[diverges]
loop-forever: Nat -> Nat
loop-forever x = loop-forever x
```

The checker proves most loops terminating without an annotation. It accepts:

- **Structural descent**, including through the base library's list and array combinators (`map`, `foldr`, `foldl`, `any`, `all`, `find`, `filter`, `filter-map`, `concat-map` and their relatives), whose callback only ever receives elements of the container. A module's own combinator is not trusted this way.
- **Structural descent through a local helper.** If the only way `peel xs` returns `Some ys` is by matching `Cons x ys` against `xs`, then `walk ys` in the `Some` arm descends. A branch returning `Some xs` invalidates that proof. A visitor can also use `list/all visit [left, right]` when both children are proper subterms of the tree. Every element has to satisfy the comparison.
- **A bound stated by a guard.** `if i < bytes/len b then go b (i + 1) else ...` states the measure `bytes/len b - i`; so do `i + 16 <= len`, a `case` on a comparison, and a guard inside a `do` block or under `with (add = WrappingAddI64) in`. The checker derives the measure and proves it decreases, with the overflow conditions a wrapping step needs.
- **Mutual recursion over a shared measure.** When two or more functions hand an advancing cursor to each other, one measure read from any member's guards must not rise on any call, and the calls that strictly lower it must cut every cycle.

- **A halving interval.** A quotient by a constant may sit anywhere in the step, so `let mid = lo + (hi - lo) / 2` proves both halves of a binary search smaller. On a machine word the same midpoint, `wrapping-add-u32 low (wrapping-shr-u32 (wrapping-sub-u32 high low) 1)`, is read as exact because neither step can wrap under `low < high`. The shorter `(low + high) / 2` can wrap, so it proves nothing.
- **A checked step.** In the `Some next` arm of `case checked-add-i64 e 1 of`, `next` is the exact sum, and the room left below the top of the carrier is the measure. `checked-sub-*` falls towards the bottom the same way.
- **A callee's refined result.** The arithmetic checker reads the helper's result type, which the helper's own body was checked against. `step: (i: Nat) -> { r: Nat | i < r }` lets `walk n (step i)` advance, and `Option (Char, { w: Nat | 1 <= w })` lets a decoder loop move by the width it was handed. When the type also says the width fits the buffer (`{ w: Nat | 1 <= w && i + w <= bytes/len b }`), the loop needs no bound check of its own: the room left in the buffer is the measure. The promise is read at the arguments the call passed, so it bounds the caller's cursor only when that cursor is the one handed over. The helper builds that pair with its second component checked against the refinement where it stands, so `Some (c, w)` needs `1 <= w` and `i + w <= bytes/len b` to hold on that branch.

A derived measure is checked by the same proof as a written `#[decreases(expr)]`. When a loop's progress is a fact about a helper's result, state that fact as a refinement on the helper's result type; write `#[decreases(expr)]` when the measure itself is something the guards do not show. Every parameter name mentioned in `#[decreases(...)]` must identify a single, consistent parameter position across the function's type signature (`(x: T) -> ...`) and all defining clauses: naming the same variable at different positions across clauses (or disagreeing with a named binder in the signature) is rejected at compile time, while clauses that make no recursive calls may omit or wildcard unused positions (`_`).

`#[diverges]` is non-viral on callers by default, stays opaque to the type and proof kernel, and records transitively in compiled `.cpk` interfaces. Its return type must be provably inhabited (`Nonempty`, a type with at least one value such as `Int`, never an empty type) so a diverging function cannot forge impossible evidence. Emptiness is structural: a data type with no constructors is empty, and so is one each of whose constructors needs a value of an empty type; a bare type variable `a` needs a `Nonempty a =>` constraint or an unrestricted argument of type `a`. The self-hosted compiler accepts two things that the seed refuses. It reads a type that comes from a compiled interface as inhabited, because an abstract export shows it no constructors. And it counts every argument in the type, where the seed counts only those that the clauses take: `spin: Nat -> a -> a` with the clause `spin n = spin n`.

The compiler rejects an unnecessary `#[diverges]` with `E-REDUNDANT-DIVERGES`. Remove the marker when the compiler proves the function and its local recursive groups terminate and finds no path to a potentially divergent operation. A wrapper around a genuinely divergent function can still carry the marker. In a mutual cycle the compiler checks the group together. Warning settings, including `#[allow(redundant-diverges)]`, cannot suppress this error.

A module or a definition can ask for the viral reading with `deny(undeclared-diverges)`. Where it is in force, a definition that reaches a `#[diverges]` one, directly or through unmarked callers, must carry the marker itself:

```cinch
#![deny(undeclared-diverges)]

#[diverges]
spin: Nat -> Nat
spin n = spin n

-- error: `twice` may diverge through `spin` but is not marked `#[diverges]`
twice: Nat -> Nat
twice n = spin (spin n)
```

`#[deny(undeclared-diverges)]` on one definition asks it of that definition alone, and `#[allow(undeclared-diverges)]` exempts one inside a module that denies. The check is off unless denied. It follows calls across modules: each interface records, as the assertion fact `diverges=uncancellable`, every exported definition that carries the marker or reaches one that does (`diverges=cancellable` where the seed finds every path checkpointed), so an importer answers for a call into a compiled module without seeing its body. The reading is on the marker, not on cancellation: a definition that calls a diverging one owes the marker whether or not a cancellation checkpoint sits on the way, because a checkpoint bounds how long a caller waits and says nothing about the loop ending on its own. Both compilers agree on this. The Rust seed, which also tracks cancellation, records a definition that reaches divergence only past a checkpoint as `diverges:reached`, a fact that carries no cancellation status and that only this check reads.

Under `#![profile("jpl")]`, `#[diverges]` is rejected outside bounded run-loop patterns. Inside structured concurrency, diverging tasks must pass through explicit `Cancel r` checkpoints (see [Chapter 13](13-concurrency-and-runtime.md)).

# Capabilities and runtime identities

Effect labels may carry a region-like identity `r` that ties operations to a specific runtime or memo scope:

| Label | Identity | Origin |
| --- | --- | --- |
| `IO r`, `Fs r`, `Net r`, `Clock r` | runtime identity | Evidence-carrying host and OS effects |
| `Log r`, `Trace r` | runtime identity | `effect/log`, `effect/trace` |
| `Async r`, `Cancel r` | runtime identity | Structured concurrency ([Chapter 13](13-concurrency-and-runtime.md)) |
| `Eval r` | memo region | Local `~` memo groups ([Chapter 11](11-laziness-and-codata.md)) |
| `Foreign`, `Global`, `Blocking`, `Fail`, `Reentrant`, `ThreadAffine` | boundary name on `Foreign` | `foreign import` declarations ([Chapter 15](15-ffi-layout-and-attributes.md)) |

Effect labels such as `[IO r]` carry their lexical runtime evidence directly. Host boundaries (`main` and `foreign export ccall`) introduce root runtime authority automatically, while pure capability factories constrain `Runtime r =>`.

## Constraints (`=>`), `with`, and `@{...}`

Type-class and capability constraints use Haskell-style `C => T` (or `(C1, C2) => T`) syntax. Binder names are optional: omit them when only the constraint is needed (`Read Config => Int`), or name them (`(cfg: Read Config) => Int`) when forwarding or overriding explicitly.

Annotating a `data` type with `#[capability]` makes it a **lexical capability**: the checker resolves it from an enclosing `with` scope, constraint, or explicit `@{...}` argument, never from global instances.

Callers supply lexical capabilities either over a dynamic scope with `with (...) in body` or at a single call site with `@{...}`:

<!-- cinch:run stdout="direct\ninside\n" exit=0 -->
```cinch
#[capability]
data Printer = { tag: String }

emit-line: (p: Printer) => String -> [IO r] Unit
emit-line s = ioWrite (string/to-bytes s)

main: [IO r] Int
main = do
  emit-line @{p = Printer { tag = "cli" }} "direct\n"
  with (Printer { tag = "log" }) in emit-line "inside\n"
  0
```

Because capability bindings are lexically scoped values, an inner `with` shadows an outer one for the same type. Supplying a capability grants lexical access to that environment or device, without removing `[IO r]` from the effect row.

Omitting a required capability fails checking at the call site:

<!-- cinch:reject contains="capability in scope" -->
```cinch
import data/string as string

#[capability]
data Printer = { tag: String }

emit-line: (p: Printer) => String -> [IO r] Unit
emit-line s = ioWrite (string/to-bytes s)

main: [IO r] Int
main = do
  emit-line "missing\n"
  0
```

Passing a non-capability value to `with` or naming a nonexistent parameter in `@{...}` is likewise rejected at check time.

## User-defined lexical capabilities and `effect/reader`

Annotating any `data` declaration with `#[capability]` promotes it to a lexical capability. Ordinary `data` types without `#[capability]` cannot be bound with `with`:

<!-- cinch:reject contains="checked signature" -->
```cinch
data Plain | Plain Int

main: Int
main = with (p = Plain 1) in 0
```

Capability constraints also work in higher-rank callbacks such as `((inner: Read a) => [..e] b)`. Because a lexical capability passes as a regular value rather than an effect, functions taking `Read a =>` stay pure, keep LLVM pure attributes, and compose freely with parallel combinators, `STM`, and proofs.

Pairing `#[capability]` with `#[repr(transparent)]` removes the wrapper representation at runtime.

The standard library module `effect/reader` builds zero-overhead reader environments on top of `#[capability]`:

| Declaration | Role |
| --- | --- |
| `Read a` | Lexical read-only environment capability carrying a value of type `a`. |
| `TaggedRead tag a` | Tag-indexed reader capability for distinguishing multiple environments of the same payload type. |
| `ask`, `asks` | Read or project from the active `Read a` capability. |
| `local` | Run a computation with a transformed environment (`a -> a`), restoring the outer binding on exit. |
| `with-reader` | Run a computation with a transformed environment of a different type (`a -> b`). |
| `reader/run` | Introduce an initial `Read a` scope for a computation. |
| `ask-tagged`, `asks-tagged`, `local-tagged`, `with-tagged-reader`, `reader/run-tagged` | Tagged counterparts operating on `TaggedRead tag a`. |

Multiple readers of distinct types or tags coexist in one constraint list, and nested `local` or `with-reader` scopes restore the outer environment on exit:

<!-- cinch:run exit=42 -->
```cinch
import effect/reader

data AppConfig = { base: Int, db-port: Int }
data DbConfig = { port: Int }

data Primary | Primary
data Secondary | Secondary

read-db: Read DbConfig => Int
read-db = asks (\d -> d.port)

read-primary: TaggedRead Primary Int => Int
read-primary = ask-tagged

read-secondary: TaggedRead Secondary Int => Int
read-secondary = ask-tagged

compute: (Read AppConfig, TaggedRead Primary Int, TaggedRead Secondary Int) => Int
compute =
  let base0 = asks (\c -> c.base)
      inner = local (\c -> AppConfig { base = c.base + 10, db-port = c.db-port }) (asks (\c -> c.base))
      port = with-reader (\c -> DbConfig { port = c.db-port }) read-db
      tagged = local-tagged (\n -> n + 3) (read-primary + read-secondary)
  in base0 + inner + port + tagged + 3

main: Int
main =
  reader/run (AppConfig { base = 2, db-port = 5 }) do
    with (p = (TaggedRead 7: TaggedRead Primary Int)) in
      with (s = (TaggedRead 10: TaggedRead Secondary Int)) in
        compute
```

Borrowed references (`Ref r a`) may live inside `Read (Ref r a)` and remain subject to region-escape checking: returning a borrow obtained via `ask` past its owning region fails at compile time.

## Runtime identity isolation

Each runtime identity `r` is a rigid parameter of kind `Region`. Distinct identities never unify, so a capability or handle indexed by one region cannot satisfy an effect tagged with another:

<!-- cinch:reject contains="effect rows do not match" -->
```cinch
effect Mark (r: Region)
  mark: [Mark r] Unit

confused: forall r s. [Mark s] Unit -> [Mark r] Unit
confused action = action

main: Int
main = 0
```

Here `confused` promises `[Mark r]` while executing an action whose row carries `[Mark s]`. Compiled `.cpk` interfaces preserve these region identities across module and task boundaries.

## Memo regions

A `~` memo binding block introduces a fresh region `r` and effect label `Eval r` for lazy, block-scoped caching. Demanding a memo cell performs `Eval r`. A cell's own body cannot perform `Eval r` on its own group, ruling out self-referential black holes statically:

<!-- cinch:reject contains="memo cell cannot demand its own group" -->
```cinch
f: Int -> Int
f _ =
  let ~x = copyOut (demand y) + 1
      ~y = copyOut (demand x) + 1
  in x

main: Int
main = f 1
```

`Eval r` discharges automatically when the memo block exits. Explicit deferred and memoized types are covered in [Chapter 11](11-laziness-and-codata.md).

# Algebraic effects and handlers

When an application wants to swap out logging, error handling, or state without threading callbacks through every helper, **algebraic effects** separate *what* an operation asks for from *how* a caller interprets it.

An `effect` block declares operations without `where`, placing the effect label on each operation's result:

```cinch
effect Poke
  poke: [Poke] Int
```

An inline `handle expr with Effect` block discharges the effect from `expr` and replaces it with any effects performed by the handler's clauses. When a clause simply passes the final value through, you can omit `return x -> x`:

```cinch
handle poke + 10 with Poke
  return x -> x * 2
  poke resume k -> k 5
```

Handlers can also be stored in first-class variables with `handler Effect` when you want to pass or reuse an interpreter across call sites (see [Handler boundaries](#handler-boundaries) for current cross-call limits on first-class handler values).

## Handler semantics

| Case | Behavior |
| --- | --- |
| Direct operation in handled expression or `do` block | Dispatched to its matching handler clause. |
| Operation inside a called helper function | Inline `handle ... with Eff` blocks dispatch across arbitrary call depths, recursion, and higher-order combinators via evidence passing; first-class `handler Eff` values currently dispatch operations only directly inside the handled expression. |
| Clause resumes once (`k v`) | Continues the handled computation, then runs `return` (or returns the final value directly when `return` is omitted). |
| Clause aborts (drops `k`) | Unwinds immediately with exact Perceus reference-count cleanup on every popped frame; neither the remainder nor `return` runs. |
| Clause resumes more than once | Rejected on ordinary operations (`k` is one-shot by default); allowed on operations marked `#[multishot]`. |
| Clause performs other effects | Those effects join the `handle` expression's output row. |

Resuming once finishes `poke + 10` (yielding `15`) and then applies `return x -> x * 2` (yielding `30`):

<!-- cinch:run exit=30 -->
```cinch
effect Poke
  poke: [Poke] Int

main: Int
main = handle poke + 10 with Poke
  return x -> x * 2
  poke resume k -> k 5
```

Binding a named handler value to a local variable works identically:

<!-- cinch:run exit=42 -->
```cinch
effect Ask
  ask: [Ask] Int

answer: Int
answer =
  let h = handler Ask
        ask resume k -> k 41
  in handle ask + 1 with h

main: Int
main = answer
```

Handler clauses may perform other effects. Handling `Ask` removes `Ask` from the row while propagating `[IO r]` outward:

<!-- cinch:run stdout="asked\n" exit=7 -->
```cinch
import data/string as string

effect Ask
  ask: [Ask] Int

greet: [IO r] Int
greet = handle ask with Ask
  ask resume k -> do
    ioWrite (string/to-bytes "asked\n")
    k 7

main: [IO r] Int
main = greet
```

## One-shot resumptions

Handler continuations are one-shot by construction:

- By default, `k` has multiplicity `%aff` (usable at most once). Resuming twice fails checking even without linear captures:

<!-- cinch:reject contains="must be used at most once" -->
```cinch
effect Poke
  poke: [Poke] Int

main: Int
main = handle poke with Poke
  poke resume k -> k 1 + k 2
```

- When the handled computation captures a `%1` linear value, the checker promotes `k` to `%1` (exactly once), rejecting both dropping `k` and calling `k` twice. Resuming once consumes the linear capture cleanly:

<!-- cinch:run exit=6 -->
```cinch
effect Poke
  poke: [Poke] Int

consume: Int %1 -> Int
consume x = x

run: Int %1 -> Int
run lin = handle poke + consume lin with Poke
  poke resume k -> k 1

main: Int
main = run 5
```

## Region-parameterized effects

User effects can take a region parameter `(r: Region)`. The matching `handle ... with Mark r` or `handler Mark r` header repeats `r`:

<!-- cinch:run exit=9 -->
```cinch
effect Mark (r: Region)
  mark: [Mark r] Int

main: Int
main = handle mark with Mark r
  mark resume k -> k 9
```

Omitting `r` in the handler header is rejected.

## Type-parameterized effects, cross-call handlers, and `effect/throw`

User effects may also take a type parameter `(e: Type)` (the kind defaults to `Type` when inferred). Each concrete instantiation produces a distinct label identity, so `Throw ParseErr` and `Throw IoErr` compose cleanly under nested handlers.

Cross-call handlers whose clauses are **tail-resumptive** (`op args resume k -> k expr`) or **abortive** (`op args -> expr`) run across arbitrary call depths and higher-order combinators with zero yield checks on pure functions, exact Perceus cleanup on unwind, and monomorphized evidence per concrete error type.

The standard library module `effect/throw` defines typed short-circuiting errors:

```cinch
effect Throw e
  throw: e -> [Throw e] a

catch: ([Throw e, ..r] a) -> [..r] Result e a
try-throw: Result e a -> [Throw e] a
```

Nested `catch` prompts dispatch distinct error types independently (and auto-thunk their body arguments without `(\() -> ...)`):

<!-- cinch:run exit=42 -->
```cinch
import data/result
import effect/throw

data ParseErr | BadSyntax Int
data IoErr | Disconnected Int

ensure: Bool -> e -> [Throw e] Unit
ensure ok err = if ok then () else throw err

work: Bool -> Bool -> [Throw ParseErr, Throw IoErr] Int
work ok-parse ok-io = do
  ensure ok-parse (BadSyntax 4)
  ensure ok-io (Disconnected 9)
  29

run-both: Bool -> Bool -> Result IoErr (Result ParseErr Int)
run-both ok-parse ok-io = catch (catch (work ok-parse ok-io))

main: Int
main =
  let a = case run-both False True of
            Ok (Err (BadSyntax code)) -> code
            _ -> 0
      b = case run-both True False of
            Err (Disconnected code) -> code
            _ -> 0
      c = case run-both True True of
            Ok (Ok v) -> v
            _ -> 0
  in a + b + c
```

Aborting guards also narrow refinement facts: after `if n <= 0 then throw 99 else ()`, subsequent code knows `0 < n` (see [control-flow facts](06-refinements.md#control-flow-facts)). For `O(1)` out-of-memory recovery and byte-budget bounds in pure sub-computations, see [`mem/heap` (`try-with-heap`, `heap/fixed`, `heap/limit`)](25-allocators.md#single-heap-scopes-budgets-telemetry-and-loops). The planned paired `try ... catch` syntax, `Throwable` evidence, and structured trace format are described under [paired try catch, traces, and streaming serde](#paired-try-catch-traces-and-streaming-serde).

## Handler boundaries

- **Polymorphic operations.** Type parameters on an operation are universally quantified inside the handler clause, preventing an operation-local type variable from escaping into the handler's result.
- **Linear (`%1`) values across abort.** A `%1` binding cannot remain live across an aborting operation such as `throw`, because unwinding skips its consumption. Operations on a `#[direct]` effect cannot abort, so they can be interleaved with live linear handles. Scoped cleanup via `using`/`bracket` (coming soon) will discharge the obligation for aborting effects when the resource is guarded.

<!-- cinch:reject contains="must be used exactly once" -->
```cinch
import effect/throw

consume: Int %1 -> Int
consume x = x

bad: Int %1 -> [Throw Int] Int
bad lin = do
  throw 1
  consume lin

main: Int
main = 0
```

- **Non-tail-resumptive cross-call handlers.** Inline `handle ... with Eff` blocks whose clauses compute around a continuation (`k 10 + 1`) or resume `k` multiple times (on `#[multishot]` operations) dispatch across arbitrary helper calls via evidence passing:

<!-- cinch:run exit=11 -->
```cinch
effect Shift
  shift: [Shift] Int

helper: [Shift] Int
helper = shift

main: Int
main = handle helper with Shift
  shift resume k -> k 10 + 1
```

- <span class="support-tag support-tag--planned">Coming soon</span> **First-class handler values across helper calls.** Passing a bound `handler Eff` variable to `handle` currently supports operations performed directly in the handled expression only; invoking the handled effect through a helper function is rejected:

<!-- cinch:reject contains="is performed through a called computation" -->
```cinch
effect Shift
  shift: [Shift] Int

helper: [Shift] Int
helper = shift

main: Int
main =
  let h = handler Shift
        shift resume k -> k 10 + 1
  in handle helper with h
```

- **Multi-shot (`#[multishot]`) operations and escaping continuations.** Annotating an operation with `#[multishot]` lets its handler clause invoke `k` more than once for backtracking or search. Because replaying a captured continuation duplicates its live frame, linear or affine values, exclusive `Mut r` borrows, task scopes, and memo groups cannot remain live across a multi-shot operation.

# Sequencing (`do` notation)

Ordinary `do` blocks bind statements directly without wrapper overhead. When chaining fallible steps, short-circuiting with `<-?` or selecting a local `do (Provider)` keeps sequencing details inside the function body rather than leaking constraints into the public signature.

## Direct `do`, `<-?` short-circuiting, and local `do (...)` providers

| Form | Behavior | Signature impact |
| --- | --- | --- |
| `do` (default) | Direct value sequencing (`x <- e` binds `e`'s value). | None |
| `x <-? e` | Unwraps `Ok`/`Some` and short-circuits immediately on `Err`/`None` via a flat `case` (zero closures). | None; return type is `Result e b` or `Option b` |
| `do (Result)`, `do (Option)`, `do (Stm)` | Selects that module's `Sequencing` provider locally for `<-` and `pure` inside the block. | None |
| `Sequencing m =>` | Generic sequencing constraint for container-polymorphic helpers. | Explicit `Sequencing m =>` constraint |

Returning a `Result` with plain `<-` inside an unqualified `do` block leaves direct sequencing active, so `x <- r` binds the result value itself rather than unwrapping it:

<!-- cinch:reject contains="integer literal cannot have type Result Int Int" -->
```cinch
step: Result Int Int -> Result Int Int
step r = do
  x <- r
  pure (x + 1)

main: Int
main = 0
```

## Elaboration of `do` blocks

| Statement | Desugaring |
| --- | --- |
| `x <- e` followed by `rest` | Direct `let x = e in rest` (or `bind e (\x -> rest)` under `do (Provider)` / `Sequencing m =>`) |
| `x <-? e` followed by `rest` | Flat `case e of Ok x -> rest; Err err -> Err err` (or `Some`/`None`) with zero closures |
| `e` followed by `rest` | Evaluates `e` for its result/effects and discards it before `rest` |
| `let ...` | Pure, strict local binding group |
| Final statement | Expression producing the block's result |
| `pure x` | Calls the active local provider's `pure` (or `x` under direct `do`) |

Local `let` bindings inside `do` must be pure, patterns on the left of `<-` and `<-?` must be irrefutable, and effects performed in the block propagate to the enclosing signature as usual.

<span class="support-tag support-tag--planned">Coming soon</span> A `using pat <- action [with close_fn]` statement is a `do`/`try` statement rather than an expression; see [cleanup on exit](#cleanup-on-exit-using-dispose-and-bracket) for its scoping and unwind rules.

## Built-in sequencing forms

**Direct `do`** evaluates statements sequentially with zero wrapper overhead:

<!-- cinch:run exit=7 -->
```cinch
main: Int
main = do
  x <- 3
  y <- 4
  x + y
```

**Flat `<-?` and `do (Result)`** unwrap `Ok` payloads and short-circuit on `Err` without exposing sequencing constraints in the signature:

<!-- cinch:run exit=45 -->
```cinch
import data/result

step: Result e Int -> Result e Int
step r = do
  x <-? r
  let y = x + 1
  Ok y

step-block: Result e Int -> Result e Int
step-block r = do (Result)
  x <- r
  let y = x + 1
  pure y

main: Int
main = case (step (Ok 41), step-block (Err 3)) of
  (Ok n, Err m) -> n + m
  (Ok n, Ok m) -> n + m
  _ -> 0
```

**`<-?` on `Option` and `do (Option)`** unwrap present payloads and short-circuit on `None`:

<!-- cinch:run exit=5 -->
```cinch
import data/option

step: Option Int -> Option Int
step o = do
  x <-? o
  Some (x + 1)

main: Int
main = case (step (Some 4), step None) of
  (Some n, None) -> n
  (Some n, Some m) -> n + m
  _ -> 0
```

**`do (Stm)`** (from `effect/stm`) sequences transactional steps locally inside `atomically` without polluting signatures. Because a transaction may retry, continuations inside the block cannot capture `%1` linear values; see [software transactional memory](13-concurrency-and-runtime.md#software-transactional-memory).

## `pure` resolution

Inside a local provider block, bare `pure` resolves to that provider unless an in-scope `Applicative` constraint takes precedence. Target the `category/applicative` method explicitly as `applicative/pure`:

```cinch
import category/applicative

wrap: Applicative f => Int -> f Int
wrap n = applicative/pure n
```

`Monad` has no `return` method; `return` is reserved for handler clauses.

## Module-level provider parameters

Imported library modules may accept signature or value parameters in their module headers (see [module parameters](07-modules-and-packages.md#module-parameters)), though an entry module declaring `main` cannot take module parameters. Use `<-?` or `do (Provider)` inside function bodies.

# Cleanup on exit: using, Dispose, and bracket

<span class="support-tag support-tag--planned">Coming soon</span> **Scoped disposable resources.** `using` binds a resource for the remainder of the enclosing `do` or `try` block and guarantees cleanup on every exit:

```cinch
using x <- acquire
using x <- acquire with close_fn
```

The resource type supplies a `Dispose` dictionary or an explicit `close_fn`. Both forms surround the remaining statements with cleanup that runs in strict LIFO order when control leaves the block, whether by normal completion, `Throw`, `Cancel`, or an abortive handler. If a linear resource is explicitly consumed before block exit, its state moves to `Consumed` and normal-exit disposal is statically omitted; no runtime drop-flag boolean is emitted.

```cinch
signature Dispose a (e: Row)
  dispose: Direct e => a %1 -> [..e] Unit
```

`Dispose` requires a `Direct e` cleanup row: cleanup cannot itself abort or capture a multi-shot continuation. Symmetric resource handles (`File`, `sql/Stmt`, `sql/Rows`, `Socket`, `Pty`) declare `Dispose`; asymmetric commit/rollback handles (`Tx`) deliberately do not, so forgetting `commit-tx!` is a compile error rather than a silent rollback. Provide `with-tx!` over `bracket`:

```cinch
bracket: Direct clean =>
  [..e] a ->
  (a %1 -> [..clean] Unit) ->
  (a %1 -> [..e] Unit) ->
  (forall s. Mut s a -> [..e, ..clean] b) ->
  [..e, ..clean] b
```

Here the first callback releases on failure and the second on success; both run in the `Direct clean` row, and the callback receives `Mut s a` without consuming the handle. The single `using` rule also discharges `check_no_live_linear_across_abort`: a `%1` local may stay live across an aborting call when it is guarded by `using` or `bracket`. Until this slice lands, use `#[direct]` effects for operations that must overlap live linear handles.

# Paired try catch, traces, and streaming serde

<span class="support-tag support-tag--planned">Coming soon</span> **`try ... catch` layout and multi-error row discharge.** `try` opens an implicit `do`-statement block paired with `catch`; no explicit `try do` or `with` is needed. The layout pass tracks `try` and `catch` at the enclosing statement column, so `catch` never collides with a column-1 declaration and single-line `try (fetch! id) catch ...` forms work.

```cinch
try
  using f <- file/open! path
  file/read-bytes! f
catch
  NotFound -> None
  e: fs/Error -> throw (BatchCacheCorrupt path e)
```

Catch arms group by thrown error type `E`. An exhaustive arm set for `E` discharges `Throw E` from the body's effect row; a partial arm set leaves `Throw E` in the row and re-throws unmatched values with their original trace intact. An arm may bind the captured trace (`pat with tr -> rhs`). Any `using` bindings inside `try` dispose before the matching `catch` arm runs.

<span class="support-tag support-tag--planned">Coming soon</span> **Constrained `throw` and `Throwable` evidence.** `throw` is planned to require `Throwable e =>` evidence and `%many` value data, preventing `%1` handles from being smuggled inside a thrown error. Extra witnesses can be supplied at the call site (`throw @{Retryable, ToGrpcStatus} err`). The existing `effect/throw` `catch` helper remains available; its planned name when the `try ... catch` syntax lands is `try-result`, with a targeted diagnostic for bare `catch expr`.

<span class="support-tag support-tag--planned">Coming soon</span> **Traces, cold-pad `meta`, and streaming `SerSink`.** Aborting call sites emit a static `.rodata` `CallSiteMeta` table indexed by `u32` `CallSiteId` so traces survive stripped builds and `wasm32`. A `meta expr` or `meta @{C1, C2} expr` statement emits zero instructions on the happy path; only the cold abort pad evaluates its payload and attaches an `ErasedAttachment` to the unwinding frame. `#[trace]` captures parameters on abort, `#[redact]` masks annotated values, and `using` appends a `CleanupReceipt`. Causal chaining records the inner `(ErasedAttachment, TraceSegment)` automatically when a catch arm throws a translated error, and an online period-1..8 cycle folder bounds recursive traces to `O(1)` memory while retaining the entry and innermost frames. `Serialize` targets a monomorphic streaming `SerSink (r: Region) err` callback record, so user formats stream error and `meta` ADTs directly without intermediate `value/Value` trees; `deserialize-caught` uses a `TypeRegistry` populated from `meta rule` over `Deserialize` instances to reconstruct typed causes and metadata.

# Entry points and boundaries

Executable entry points admit two signatures, `main: Int` (pure) and `main: [E] Int` (effectful), where the declared row sets the program's root effect envelope and grants root I/O, async, and cancellation authority automatically. See [entry points and exit statuses](01-using-the-compiler.md#entry-points-and-exit-statuses) and [entry points, exit statuses, and runtime diagnostics](13-concurrency-and-runtime.md#entry-points-exit-statuses-and-runtime-diagnostics) for runtime exit codes.

Compile-time metaprogramming runs in a pure sandbox without runtime I/O (see [relational metaprogramming, macros, and wrapping](14-staging-and-macros.md)).

- <span class="support-tag support-tag--planned">Coming soon</span> **Handler specialization.** Statically known handlers currently lower as clause-closure dictionaries at runtime; specializing known `handle ... with` sites into direct calls is a planned optimization that leaves typing rules unchanged.

For guided walkthroughs, see [effects and I/O](../learn/10-effects-and-io.md) and [handlers and sequencing](../learn/11-handlers-and-sequencing.md).
