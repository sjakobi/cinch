# 15. Productive streams and partial producers

An infinite sequence cannot finish evaluating upfront. Cinch separates two kinds of streams by what they guarantee: a productive `Stream` promises that every next step arrives in finite time, while a partial producer (`PStream` or `Producer`) handles searches that might take unbounded steps or never match. The compiler checks productivity on `Stream`, so an unbounded filter cannot masquerade as a productive stream.

Prerequisites: [recursion and collections](05-recursion-and-collections.md) for totality and `#[diverges]`, and [ownership and regions](12-ownership-and-regions.md) for usage multiplicities. Explicit `delay` and memo cells are in [explicit laziness](16-explicit-laziness.md), and the full rules are in [explicit laziness, memoization, and codata](../reference/11-laziness-and-codata.md).

# Declare observations, not constructors

A `codata` type defines a lazy value by its **observations** (fields you project) rather than constructors you pattern-match. A `corec` definition guarantees productivity by building one observation layer per step.

<!-- cinch:run exit=0 -->
```cinch
import data/nat
import algebra/arithmetic

codata Stream a = {
  head: a,
  tail: Later (Stream a),
}

corec from: Nat -> Stream Nat
from n = Stream { head = n, tail = delay (\() -> from (n + 1)) }

nth: Nat -> Stream Nat -> Nat
nth k s = if k == 0 then s.head else nth (k - 1) (force s.tail)

main: Int
main =
  if nth 0 (from 5) == 5 then (if nth 3 (from 5) == 8 then 0 else 1) else 2
```

- `codata Stream a = { head: a, tail: Later (Stream a) }` declares two projections: `s.head` reads the current element, and `force s.tail` steps to the next `Stream`.
- `Later` is a guarded step modality. Placing `delay (from (n + 1))` inside `tail` tells the compiler that the recursive call only runs when a caller forces `s.tail`.
- `corec` requires every recursive call to sit inside `delay` under a `Later`-typed field.
- `nth` is an ordinary recursive function, not `corec`: it terminates because `k` decreases by `1` on each step, using the branch fact `k /= 0` from [chapter 13](13-refinements-and-safe-operations.md).
- Codata values can only be observed via `.field` projections. Pattern matching `case s of Stream { head = h } -> h` fails with ``a codata value is observed, not destructured: use `.field` projection (codata has no constructor patterns)``.

# Guarded production is checked on the source

The checker verifies productivity syntactically on every `corec` body. An unguarded self-call with no observation layer fails immediately:

<!-- cinch:reject contains="unguarded recursive call to `loop`" -->
```cinch
codata Stream a = {
  head: a,
  tail: Later (Stream a),
}

corec loop: Stream Nat
loop = loop

main: Int
main = 0
```

Three related errors follow the same rule: placing a recursive call inside `head`, returning without constructing `Stream { ... }`, or delegating construction to an unguarded helper function all fail checking.

A `delay` producing a `Later` must also be pure and total. Effectful or potentially non-terminating deferred work uses `[] a` or `Thunk [e] a` instead.

<a id="later-is-not-a-convenient-thunk"></a>
# Later guards pure steps; Thunk defers computations

`Later a` represents one pure, guarded coinductive step, whereas `Thunk [e] a` represents an arbitrary deferred computation carrying effect row `[e]`. The two types never unify:

<!-- cinch:reject contains="type mismatch" -->
```cinch
run: Later Int -> Int
run t = force t

leak: Thunk [..e] Int -> Int
leak t = run t

main: Int
main = 0
```

`Later` also obeys the affine multiplicity rules from [chapter 12](12-ownership-and-regions.md). Forcing consumes it, so forcing a `Later` parameter twice fails with `multiplicity %aff: t must be used at most once, but is used 2 time(s)`, and annotating a `Later` parameter as `%many` is rejected:

```text
cinch: 2:8: a Later-typed parameter must be used at most once: %many would give Later unrestricted-thunk semantics, which the laziness specification forbids (annotate %aff or %1)
```

# A producer that may not answer

Filtering an infinite stream by an arbitrary predicate can loop forever if no remaining element satisfies `p`. Because the skip branch recurses without producing a `Stream` layer, marking `filter` as `corec` fails:

<!-- cinch:reject contains="unguarded recursive call to `filter`" -->
```cinch
codata Stream a = {
  head: a,
  tail: Later (Stream a),
}

corec from: Nat -> Stream Nat
from n = Stream { head = n, tail = delay (\() -> from (n + 1)) }

corec filter: (Nat -> Bool) -> Stream Nat -> Stream Nat
filter p xs = if p xs.head
  then Stream { head = xs.head, tail = delay (\() -> filter p (force xs.tail)) }
  else filter p (force xs.tail)

main: Int
main = 0
```

To write an unbounded search honestly, replace `Later (Stream a)` with a suspended computation `[] (PStream a)` in a `PStream` codata type, and annotate `filter` with `#[diverges]`:

<!-- cinch:run exit=0 -->
```cinch
codata Stream a = {
  head: a,
  tail: Later (Stream a),
}

codata PStream a = {
  head: a,
  tail: Thunk {} (PStream a),
}

corec from: Nat -> Stream Nat
from n = Stream { head = n, tail = delay (\() -> from (n + 1)) }

#[diverges]
filter: (Nat -> Bool) -> Stream Nat -> PStream Nat
filter p xs = if p xs.head
  then PStream { head = xs.head, tail = delay (\() -> filter p (force xs.tail)) }
  else filter p (force xs.tail)

main: Int
main = 0
```

`PStream` stores `[] (PStream a)` as its `tail` field, which Cinch automatically suspends at the record literal and forces whenever a caller accesses `.tail`. Unlike `corec`, `#[diverges]` tells the compiler that `filter` may search indefinitely; callers can still invoke it without polluting their effect rows, though `#[diverges]` functions stay opaque to totality proofs and are disallowed under `#![profile("jpl")]`.

# Compositional infinite streams with clocked `Later k`

`corec` requires recursive calls to appear inside `delay` in one function. `Later k a`, where `k: Region` acts as a logical clock for one step, lets you build infinite streams from reusable combinators instead:

| Combinator | Type | What it does |
| --- | --- | --- |
| `laterPure` | `a -> Later k a` | Lifts a ready value into the next step of clock `k`. |
| `laterAp` | `Later k (a -> b) -> Later k a -> Later k b` | Combines two values on the same clock `k`. |
| `laterFix` | `(Later k a -> a) -> a` | Builds a productive recursive value from a delayed handle to itself. |
| `forceClock` | `(forall (k: Region). Later k a) -> a` | Extracts a value once polymorphic over any clock `k`. |

<!-- cinch:run exit=0 -->
```cinch
codata CStream (k: Region) a = {
  head: a,
  tail: Later k (CStream k a),
}

ones: Unit -> CStream k Nat
ones _ = laterFix (\self -> CStream { head = 1, tail = self })

add-later: Later k Nat -> Later k Nat -> Later k Nat
add-later x y = laterAp (laterAp (laterPure (\a b -> a + b)) x) y

run-closed: (forall (k: Region). Later k Nat) -> Nat
run-closed lx = forceClock lx

main: Int
main =
  let s = ones ()
      v = run-closed (laterPure (40 + s.head))
  in if v == 41 then 0 else 1
```

Mixing values from different clocks `k1` and `k2` in `laterAp` or calling `forceClock` on a fixed clock `k` fails typechecking:

<!-- cinch:reject contains="regions do not match" -->
```cinch
bad-mix: Later k1 (Nat -> Nat) -> Later k2 Nat -> Later k1 Nat
bad-mix lf lx = laterAp lf lx

main: Int
main = 0
```

<!-- cinch:reject contains="forceClock requires a clock-polymorphic" -->
```cinch
bad-force: Later k Nat -> Nat
bad-force lx = forceClock lx

main: Int
main = 0
```

See [explicit laziness, memoization, and codata](../reference/11-laziness-and-codata.md#clocked-later-k-and-compositional-guarded-recursion) for the full clocked `Later` rules.

# Converting production into consumption

For finite or bounded pipelines where steps may skip elements without promising a fixed cadence, `data/producer` offers a step-machine representation with three constructors:

| Constructor | Meaning |
| --- | --- |
| `Done` | The producer has finished |
| `Skip s` | Nothing to yield from this state; continue with `s` |
| `Yield a s` | Emit value `a`, then continue with state `s` |

`vec-stream` wraps a borrowed vector as a `Producer`, and `prod-fold` drives it to a final value:

<!-- cinch:run exit=0 -->
```cinch
import data/producer
import algebra/arithmetic

total: Ref region (Vec n Nat) -> Nat
total xs = prod-fold 0 (\acc x -> acc + x) (vec-stream xs)

main: Int
main = if total (borrow (Cons 1 (Cons 2 (Cons 3 Nil)))) == 6 then 0 else 1
```

`prod-map` and `prod-take` transform producers cleanly before `prod-fold` consumes the pipeline. Unlike `Stream`, `Producer` carries no step-bound guarantee, making it suited to finite filtered sequences.

# Proving two streams equal with `Bisim`

Comparing infinite streams for equality requires a **bisimulation proof**: a coinductive proof that both streams yield equal observations at every step. In Cinch, `Bisim xs ys` is an erased proposition in `Prop` over any `codata` type, distinct from `Eq`.

Write a bisimulation proof with `corec proof`, building a `Bisim { ... }` observation record at each step. Non-`Later` fields (`head`) require an `Eq` proof, while `Later` codata fields (`tail`) wrap the recursive `Bisim` proof in `delay`:

<!-- cinch:run exit=0 -->
```cinch
codata Stream (a: Type) = {
  head: a,
  tail: Later (Stream a),
}

corec from: Nat -> Stream Nat
corec from n = Stream { head = n, tail = delay (\() -> from (n + 1)) }

corec smap: forall a b. (a -> b) -> Stream a -> Stream b
corec smap f xs = Stream { head = f xs.head, tail = delay (\() -> smap f (force xs.tail)) }

corec proof map-id: (xs: Stream Nat) -> Bisim (smap (\x -> x) xs) xs
corec proof map-id xs = Bisim {
  head = refl,
  tail = delay (\() -> map-id (force xs.tail)),
}

use-verified: (xs: Stream Nat) -> (ys: Stream Nat) -> Bisim xs ys -> Nat
use-verified xs ys _ = xs.head + ys.head

main: Int
main =
  let r = use-verified (smap (\x -> x) (from 5)) (from 5) (map-id (from 5))
  in if r == 10 then 0 else 1
```

Built-in combinators provide `bisim-refl`, `bisim-sym`, `bisim-trans`, and `eq-to-bisim`. You can also project fields from a `Bisim` proof `h`: `h.head` gives `Eq xs.head ys.head`, and `force h.tail` gives `Bisim (force xs.tail) (force ys.tail)`.

Like `corec`, `corec proof` rejects unguarded recursion, including self-loops, recursive calls in `head`, or recursive calls wrapped in eliminators like `force bogus.tail`:

<!-- cinch:reject contains="guarded" -->
```cinch
codata Stream a = {
  head: a,
  tail: Later (Stream a),
}

corec proof bogus: (xs: Stream Nat) -> (ys: Stream Nat) -> Bisim xs ys
bogus xs ys = bogus xs ys

main: Int
main = 0
```

# What the compiler enforces

- A `corec` body must construct its `codata` record at every step, placing every recursive call inside `delay` in a `Later`-typed field.
- A `delay` building a `Later` must be pure and total; effectful or `#[diverges]` deferred work belongs in `[] a` or `Thunk [e] a`.
- `Later` and `Thunk [e]` are distinct types and never unify.
- `Later` is affine (`%aff` or `%1`): `%many` annotations and double forces are rejected.
- Codata values are projected with `.field` (pattern matching is rejected) and are never `Copy`, so `~` memo cells cannot cache them.
- Productivity comes either from syntactic `corec` or clocked `Later k` combinators (`laterPure`, `laterAp`, `laterFix`, `forceClock`, covered in [the section above](#compositional-infinite-streams-with-clocked-later-k) and [the codata reference](../reference/11-laziness-and-codata.md#clocked-later-k-and-compositional-guarded-recursion)). Unproductive stream functions must be annotated `#[diverges]` and return a `[] (PStream a)` type rather than `Later`.
- `Bisim` applies only to `codata` types, erases at runtime, and requires guarded `corec proof` recursion without mixed cycles with ordinary `proof` declarations.

# Diagnostics you will meet

| You wrote | The compiler says |
| --- | --- |
| `corec loop` with `loop = loop` | ``unguarded recursive call to `loop`: a `corec` definition must place every recursive call under `delay` in a `Later`-typed observation`` |
| A `corec` body delegating to a helper | ``a `corec` body must build its codata type at every step (an observation layer per recursion level)`` |
| `delay ping` at `Later Int` | ``a `delay` building a `Later` must be pure: `Later` is a logical modality with no effect row`` |
| `Thunk [e] Int` used at `Later Int` | `Later and Thunk are distinct types; a Later is a guarded observation, not a deferred computation` |
| `dup t = force t + force t` | `multiplicity %aff: t must be used at most once, but is used 2 time(s)` |
| `corec proof bogus` without `Bisim { ... }` | ``unguarded recursive call to `bogus` in `corec proof`...`` |
| Mixing `Later k1` and `Later k2` | `regions do not match` |
| `forceClock` on a fixed clock `k` | `forceClock requires a clock-polymorphic` |
| `proof bad xs = refl` at `Bisim xs xs` | ``kernel `refl` proves `Eq`, not `Bisim`; use `bisim-refl` or a `Bisim { ... }` proof`` |

`unguarded recursive call` flags a recursive call outside `delay`, while `must build its codata type` flags a body that omits the `codata` record layer altogether.

# Exercises

**Exercise 1.** Write `corec repeat: Nat -> Stream Nat` to repeat the same value forever, and explain why it passes the guard check.

<details><summary>Answer</summary>

Write `repeat n = Stream { head = n, tail = delay (repeat n) }`. Each step constructs `Stream { ... }` immediately and guards the recursive call inside `delay` in the `Later` field `tail`. Writing `repeat n = repeat n` fails as an unguarded recursive call.

</details>

**Exercise 2.** Why does `filter` succeed with `#[diverges]` and `PStream` (whose `tail` is `[] (PStream a)`) while `corec filter` returning `Stream` fails?

<details><summary>Answer</summary>

`Stream` guarantees that every observation finishes in finite steps, so `corec` rejects the unguarded skip branch `filter p (force xs.tail)`. Switching to `PStream` moves the tail into `[] (PStream a)` (a suspended computation that can skip arbitrarily many elements) and marks `filter` with `#[diverges]`. Because `#[diverges]` functions are honest about unbounded loops, callers can use `filter` without effect-row pollution, though `filter` cannot be proved productive with `corec`/`Bisim` or called freely under `#![profile("jpl")]`.

</details>

Next: [delay work and memoize deliberately](16-explicit-laziness.md).
