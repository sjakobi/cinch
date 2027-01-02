# Ownership, regions, and memory reclamation

Memory leaks, double-frees, use-after-free bugs, and data races share a common root cause: unclear ownership over when a value is copied, borrowed, moved, or destroyed. Cinch prevents all four bugs statically without a tracing garbage collector by splitting memory safety into two layers:

1. **Static usage and region checking (type checking).** Before code runs, the compiler verifies that every binding obeys its multiplicity (erased, linear, affine, or unrestricted), that borrows stay within their region, that exclusive borrows never alias, and that writes invalidate stale facts.
2. **Automatic reference-counted reclamation (code generation).** After type checking and optimization, the compiler inserts retain and release operations (Perceus-style reuse) to free heap storage deterministically when its last reference drops.

Keeping these layers separate ensures reference counting never weakens static linearity: a `%1` value cannot be duplicated just because its heap block carries a reference count, and a program that passes ownership checking remains valid even when built with `--no-reclaim` for benchmarking.

# Multiplicities

Parameter multiplicities sit between the argument type and the arrow (`name: T %1 -> U`):

| Annotation | Name | Rule |
| --- | --- | --- |
| `%0` | Erased | Never used computationally; occupies no runtime storage. |
| `%1` | Linear | Used exactly once along every control-flow path. |
| `%aff` | Affine | Used at most once along every path; may be dropped. |
| `%many` | Unrestricted | Used zero, one, or many times (default for ordinary parameters). |

Unannotated parameters default to `%many`, except deferred computations (`[E] a`) and `Thunk` parameters, which default to `%aff` because forcing consumes them.

<!-- cinch:run exit=0 -->
```cinch
erased-use: Nat %0 -> Nat
erased-use _ = 7

once: Nat %1 -> Nat
once x = x + 1

at-most-once: Bool -> Nat %aff -> Nat
at-most-once b x = if b then x else 0

freely: Nat %many -> Nat
freely x = x + x

main: Int
main =
  if erased-use 1 == 7 && once 2 == 3 && at-most-once False 4 == 0 && freely 5 == 10
  then 0 else 1
```

Violating any multiplicity, directly or through `let` aliases, fails checking immediately:

- **Duplicating a `%1` parameter directly:**

<!-- cinch:reject contains="is used 2 time(s)" -->
```cinch
dup: Nat %1 -> Nat
dup x = x + x

main: Int
main = 0
```

- **Duplicating a `%1` parameter through `let` aliases:**

<!-- cinch:reject contains="is used 2 time(s)" -->
```cinch
duplicate: Nat %1 -> Nat
duplicate value =
  let temporary = value
      alias = temporary
  in alias + alias

main: Int
main = 0
```

- **Dropping a `%1` parameter unused:**

<!-- cinch:reject contains="is never used" -->
```cinch
discard: Nat %1 -> Nat
discard _ = 0

main: Int
main = 0
```

- **Using a `%0` erased parameter in runtime code:**

<!-- cinch:reject contains="is erased and must never be used" -->
```cinch
erase: Nat %0 -> Nat
erase x = x

main: Int
main = 0
```

- **Using an `%aff` parameter twice:**

<!-- cinch:reject contains="is used 2 time(s)" -->
```cinch
twice: Nat %aff -> Nat
twice x = x + x

main: Int
main = 0
```

# Type-level multiplicities

Parameter annotations are not the only place a resource obligation can live. A nominal type can declare its own runtime multiplicity on the declaration header:

```cinch
data %1 Tx
  | MkTx: Int -> Tx

data %aff Ticket
  | MkTicket: Int -> Int -> Ticket

opaque data %1 Conn
  | MkConn: Int -> Conn
```

`%many` is the default. A `%1` type is a linear resource: values of that type must be consumed exactly once on every path. A `%aff` type is affine: values may be dropped but not duplicated. `data %0` is rejected because types are not erased binders, and `Prop`-kind `data` declarations cannot declare a runtime multiplicity. `opaque data %1` hides constructors while exporting `mult: "%1"` in its checked `.cinchif` interface; `opaque type %1 Name: Type` and `opaque type %aff Name: Type` give the same contract to abstract handles.

Multiplicity propagates structurally through every type constructor:

| Type `T` | Effective multiplicity `type_mult(T)` |
| --- | --- |
| Scalars, `Ref r a`, ordinary function types | `%many` |
| `%1 (A -> B)` and `%aff (A -> B)` | The prefix on the closure |
| `Mut r a`, suspended `[E] a`, `Thunk [E] a` | `%aff` |
| `data T ...` / `opaque data T ...` | `join` of `T`'s declared multiplicity and its non-erased fields |
| `(a, b, ...)` / `Sigma` | `join` of the component multiplicities |

Consequently `Option Tx`, a tuple containing `Tx`, a record with a `Tx` field, and a type parameter instantiated with `Tx` are all linear. Pattern matching a linear aggregate consumes it once and transfers the obligation to the payload; a branch such as `Some _ -> 0` that drops a linear payload is rejected. Disjoint field projections of a `%1` record consume it once (`PairRec { tok = ..., extra = ... }`), while projecting only a `%many` field and dropping the `%1` field fails.

The compiler enforces signature honesty and shape-derived sharing:

- **Explicit linear arrows:** If `type_mult(T)` is `%1`, a function taking `T` by value must write `T %1 -> ...` (or borrow `Ref T` / `Mut T`). `bad: Tx -> Int` is rejected, as is passing a `Tx` value to an unrestricted `forall a. a -> Int`.
- **Pattern transfer:** A `%1` scrutinee is consumed once; a branch that binds no payload introduces no obligation, while `Some tx` binds `tx` at `%1`. Wildcards cannot silently drop linear fields.
- **No `Copy` or `Share` on linear/affine types:** `%1` and `%aff` types never satisfy `Copy` or `Share`. They can move into one task or channel as a unique transfer, but sharing the same value across two tasks is rejected.

A generic function taking `a %1 -> ...` must handle a linear instantiation of `a`. Renaming the argument, returning it from a branch, or extracting it from a wrapper preserves its use requirement. An affine parameter permits dropping its argument, so it cannot receive a linear value. An unrestricted parameter can duplicate its argument, so it cannot receive either a linear or an affine value.

<!-- cinch:run exit=0 -->
```cinch
import data/option

data %1 Tx
  | MkTx: Int -> Tx

commit: Tx %1 -> Int
commit (MkTx n) = n

consume-opt: Option Tx %1 -> Int
consume-opt opt = case opt of
  Some tx -> commit tx
  None -> 0

main: Int
main =
  if consume-opt (Some (MkTx 41)) + consume-opt None == 41
  then 0 else 1
```

The checked interface records `%1` and `%aff` multiplicities; `%many` is omitted. Multiplicity annotations on a nominal type are separate from the `%1`/`%aff` arrow annotations on its constructors and methods.

## Partial applications

A local partial application inherits the strongest use requirement of the values it captures. If it holds a linear value, call it exactly once on every path. If it holds only affine and unrestricted values, call it at most once. A closure with only unrestricted captures is reusable. These rules also apply to partially applied constructors.

In this example, `f` owns the ticket. Binding `g = f` moves that obligation to `g`. Each branch calls `g` once. The argument to `g` remains an ordinary `Int`.

<!-- cinch:run exit=0 -->
```cinch
data %1 Ticket
  | Ticket: Int -> Ticket

add: Ticket %1 -> Int -> Int
add (Ticket n) x = n + x

choose: Bool -> Ticket %1 -> Int
choose b t =
  let f = add t
      g = f
  in if b then g 1 else g 2

main: Int
main = choose True (Ticket 3) + choose False (Ticket 2) - 8
```

Replacing the conditional with `g 1 + g 2` would consume the same ticket twice. Applying another argument while the call is still partial carries the obligation forward. When an `if` supplies the closure, its local binding inherits the stricter requirement of the two branches.

The compiler infers these restrictions for strict local bindings. Returning a restricted partial application, putting it in a tuple, or passing it to a callback requires a type that preserves the restriction. A fully applied function can consume the ticket and return an independent reusable function.

If computing the next argument can abort, compute it before transferring the ticket. An abort during a later argument, tuple component, or record initializer can leave an earlier linear value without a consumer. Likewise, after moving part of a guarded record, consume the remaining linear fields before an operation that can abort. The whole-record cleanup would no longer have all its fields.

## Closure multiplicity

Write `%1 (A -> B)` for a function value that must be used exactly once on each path. Write `%aff (A -> B)` if callers may also discard it. Calling the closure consumes it. Returning it or passing it on transfers the obligation to the recipient.

Here `prepare` moves the ticket into a closure. The first `%1` in the signature of `run-once` describes the callback. The second promises that `run-once` uses that callback exactly once. The callback can use its `Int` argument freely.

<!-- cinch:run exit=0 -->
```cinch
data %1 Ticket
  | Ticket: Int -> Ticket

add: Ticket %1 -> Int -> Int
add (Ticket n) x = n + x

prepare: Ticket %1 -> %1 (Int -> Int)
prepare t = add t

run-once: %1 (Int -> Int) %1 -> Int
run-once f = f 40

main: Int
main = run-once (prepare (Ticket 2)) - 42
```

End the equation’s parameter list where the closure is returned. The same signature accepts `prepare t = \x -> add t x`. Changing the result to `%aff (Int -> Int)` would let a caller discard the ticket. An ordinary `Int -> Int` would also let a caller reuse it. Both changes fail checking.

You can pass a reusable function to `run-once`, which promises to call it once. Closure bounds travel through exported signatures, aliases and fields. For example, a value with a `%1 (Int -> Int)` field must itself be consumed exactly once.

Keep a prefix on each returned closure that still owns a restricted value. Here `make` captures the ticket. Applying the first `Int` returns another linear closure because `sum3` still needs its second `Int` before it consumes the ticket.

<!-- cinch:run exit=0 -->
```cinch
data %1 Ticket
  | Ticket: Int -> Ticket

add: Ticket %1 -> Int -> Int
add (Ticket n) x = n + x

sum3: Ticket %1 -> Int -> Int -> Int
sum3 t x y = add t (x + y)

make: Ticket %1 -> %1 (Int -> %1 (Int -> Int))
make t = sum3 t

main: Int
main = make (Ticket 1) 2 3 - 6
```

A plain function result is safe once the first call has consumed the resource. If that call captures a new restricted argument, the next closure inherits the new argument’s bound.

# Path-sensitive usage and place projections

Usage is tracked **per control-flow path**, never summed across mutually exclusive branches. Consuming a `%1` value once in each `if` branch or once per `case` arm satisfies linearity:

<!-- cinch:run exit=0 -->
```cinch
pick-if: Bool -> Nat %1 -> Nat
pick-if b x = if b then x else x

pick-case: Bool -> Nat %1 -> Nat
pick-case b x = case b of
  True -> x
  False -> x

main: Int
main = if pick-if True 3 == 3 && pick-case False 4 == 4 then 0 else 1
```

Consuming a `%1` value on one branch while dropping it on another leaves an unconsumed path and is rejected:

<!-- cinch:reject contains="unused on some path" -->
```cinch
drop-one: Bool -> Nat %1 -> Nat
drop-one b x = if b then x else 0

main: Int
main = 0
```

Usage is also tracked **per field place**, not merely per variable. Reading disjoint fields of a `%1` record consumes the record once, enabling linear functional updates:

<!-- cinch:run exit=0 -->
```cinch
data Counter = { base: Nat, delta: Nat }

increment: Counter %1 -> Counter
increment c = Counter { base = c.base, delta = c.delta + 1 }

main: Int
main =
  let r = increment (Counter { base = 1, delta = 2 })
  in if r.base == 1 && r.delta == 3 then 0 else 1
```

Reading the same field place twice violates `%1`:

<!-- cinch:reject contains="is used 2 time(s)" -->
```cinch
data Counter = { base: Nat, delta: Nat }

twice: Counter %1 -> Nat
twice c = c.base + c.base

main: Int
main = 0
```

# Captures: lambdas, thunks, tasks, and resumptions

Every construct that defers or moves execution respects the multiplicities of captured bindings.

## Lambdas and deferred computations

An ordinary closure may be called zero or many times, so it cannot capture a `%1` value from an enclosing scope, nor may a `%1`-annotated lambda drop its parameter:

<!-- cinch:reject contains="used under a lambda or thunk body" -->
```cinch
data Token | Token Int

main: Int
main = ((\token -> (\_ -> case token of { Token value -> value }) ()): Token %1 -> Int) (Token 42)
```

<!-- cinch:reject contains="is never used" -->
```cinch
data Token | Token Int

main: Int
main = ((\_ -> 0): Token %1 -> Int) (Token 42)
```

A lambda whose own parameter is `%1` may consume it once inside its body:

<!-- cinch:run exit=0 -->
```cinch
data Token | Token Int

main: Int
main =
  let a = ((\token -> case token of { Token value -> value }): Token %1 -> Int) (Token 40)
      b = ((\(Token value) -> value): Token %1 -> Int) (Token 1)
  in if a + b == 41 then 0 else 1
```

A deferred computation `[] T` (or `Thunk [] T`) annotated `%1` must be forced exactly once on every path, whereas an unannotated deferred computation defaults to `%aff`:

<!-- cinch:reject contains="is used 2 time(s)" -->
```cinch
force-twice: [] Nat %1 -> Nat
force-twice t = t + t

main: Int
main = 0
```

<!-- cinch:run exit=0 -->
```cinch
force-branch: Bool -> [] Nat %1 -> Nat
force-branch b t = if b then t else t

main: Int
main = if force-branch True 5 == 5 then 0 else 1
```

## Task boundaries

Spawning a structured task transfers a `%1` value once into the child task:

<!-- cinch:run exit=0 -->
```cinch
import data/bytes as bytes

consume: Bytes %1 -> [IO r] Nat
consume b = bytes/len b

work: Bytes %1 -> [Async r, IO r, Cancel r] Result LoadError Nat
work x = withScope (\s -> do
  h <- spawn s (Ok (consume x))
  joinAllOrCancel s h)

main: [Async r, IO r, Cancel r] Int
main = case work (bytes/new 3) of
  Ok n -> if n == 3 then 0 else 1
  Err _ -> 2
```

Every capture crossing a task boundary must be a `Copy` value, a shared `Ref`, or a `%1` value moved into one task. Capturing a linear value in two tasks, sending an exclusive `Mut` borrow across tasks, or sharing a mutable buffer without shareable evidence fails checking:

<!-- cinch:reject contains="used 2 time(s)" -->
```cinch
import data/bytes as bytes

consume: Bytes %1 -> [IO r] Nat
consume b = bytes/len b

work: Bytes %1 -> [Async r, IO r, Cancel r] Result LoadError (Nat, Nat)
work x = withScope (\s -> do
  h <- spawn s (Ok (consume x))
  h2 <- spawn s (Ok (consume x))
  joinAllOrCancel s h h2)
```

<!-- cinch:reject contains="exclusive `Mut` borrow cannot cross a task boundary" -->
```cinch
read-mut: Mut g Nat -> Nat
read-mut m = copyOut m

bad: Mut g Nat -> [Async r, Cancel r] Result LoadError Nat
bad m = withScope (\s -> do
  h <- spawn s (Ok (read-mut m))
  joinAllOrCancel s h)
```

<!-- cinch:reject contains="without shareable evidence" -->
```cinch
import data/bytes as bytes

bad: Bytes -> [Async r, Cancel r] Result LoadError Nat
bad b = withScope (\s -> do
  h <- spawn s (Ok (bytes/len b))
  joinAllOrCancel s h)
```

## Effect resumptions

A handler continuation `k` is one-shot by construction: `%aff` by default, and promoted to `%1` whenever the handled computation captures a `%1` value. Resuming once consumes a linear capture cleanly; resuming twice fails checking in both cases:

<!-- cinch:run exit=0 -->
```cinch
effect Poke
  poke: [Poke] Int

consume: Int %1 -> Int
consume x = x

run: Int %1 -> Int
run lin = handle poke + consume lin with Poke
  poke resume k -> k 1

main: Int
main = if run 5 == 6 then 0 else 1
```

<!-- cinch:reject contains="must be used exactly once" -->
```cinch
effect Poke
  poke: [Poke] Int

consume: Int %1 -> Int
consume x = x

run: Int %1 -> Int
run lin = handle poke + consume lin with Poke
  poke resume k -> k 1 + k 2

main: Int
main = 0
```

<!-- cinch:reject contains="must be used at most once" -->
```cinch
effect Poke
  poke: [Poke] Int

main: Int
main = handle poke with Poke
  poke resume k -> k 1 + k 2
```

Similarly, a `%1` binding cannot stay live across an aborting effect (such as `effect/throw/throw`) or enter an O(1)-escaping `mem/heap` `try-with-heap` callback (which requires an unrestricted pure `[] a` thunk), because unwinding or an out-of-memory escape jump skips consuming the linear value.

In contrast, `Observe` wrappers in compile-time aspect instrumentation ([Chapter 14](14-staging-and-macros.md)) receive a read-only `BorrowedArgs` view of `%1` arguments, inspecting them without consuming ownership.

# `Copy` and `copyOut`

`Copy` is a compiler-known structural property satisfied by machine scalars and immutable aggregates whose fields are all `Copy`. User code cannot declare or override `Copy`:

<!-- cinch:reject contains="compiler-known class" -->
```cinch
signature Copy a
  copy: a -> a

main: Int
main = 0
```

`copyOut` produces an owned copy from a borrow or copyable place. In generic code, copying a type parameter `a` requires a `Copy a =>` constraint:

<!-- cinch:reject contains="no Copy evidence" -->
```cinch
cache-id: a -> a
cache-id x = let ~y = x in y

main: Int
main = 0
```

With `Copy a` in scope, a function can walk a borrowed structure and copy out matching elements:

<!-- cinch:run exit=0 -->
```cinch
data Chain a | Empty | Item a (Chain a)

filter-chain: Copy a => (a -> Bool) -> Ref region (Chain a) -> Chain a
filter-chain pred xs = case xs of
  Empty -> Empty
  Item x rest ->
    let keep = pred (copyOut x)
    in if keep then Item (copyOut x) (filter-chain pred rest)
       else filter-chain pred rest

main: Int
main = case filter-chain (\x -> x == 2) (borrow (Item 1 (Item 2 (Item 2 Empty)))) of
  Item a (Item b Empty) -> if a == 2 && b == 2 then 0 else 1
  Empty -> 2
  Item _ Empty -> 3
  Item _ (Item _ (Item _ _)) -> 4
```

`copyOut` never bypasses linearity: applying `copyOut` to a `%1` binder fails checking because duplicating a linear value violates `%1`:

<!-- cinch:reject contains="cannot be duplicated" -->
```cinch
steal: Nat %1 -> Nat
steal x = copyOut x

main: Int
main = 0
```

# Shared and exclusive borrows

Borrows carry a static region parameter `r`, with a region-elided spelling for the common input-parameter case:

- **`Ref T` / `Mut T`**: input-position shorthand elaborated to `forall (s: Region). Ref s T` / `Mut s T`. Use the explicit region form (`Ref s T`, `Mut s T`, `Rows s`) whenever the region appears in a return type, data field, or type alias.
- **`Ref r a`**: shared, read-only borrow of `a` in region `r`.
- **`Mut r a`**: exclusive, mutable borrow of `a` in region `r`.
- **`borrow` / `mutBorrow`**: explicit constructors for introducing a region-scoped borrow directly (for example `borrow 41` or `mutBorrow cell`); ordinary function calls auto-borrow their arguments without them.

`copyOut` reads a `Copy` value out of either borrow form, and matching a borrowed aggregate binds borrows of its fields in the same region:

## Region-elided signatures and call-site auto-borrowing

Region elision is valid only in input parameter positions: ordinary functions, effect operations, callback parameters, and method signatures. Omitting the region from `Ref` or `Mut` in a return type (`bad: Int -> Ref Int`), a constructor field (`MkBox: Ref Int -> Box`), or a type alias (`type Bad = Mut Int`) is rejected with a `region-elided` diagnostic.

When an argument expression `e` checks against an expected `Ref s T` or `Mut s T` and `e` has type `T` (not already a borrow), the compiler auto-borrows a local place `x` (or projection chain `x.f.g`) in place:

- Borrowing a local does not consume a `%1`/`%aff` owner: after `tx-tag tx` or `touch-tx tx`, `tx` remains owned and can be consumed later.
- Multiple shared `Ref` borrows of the same resource may alias; an exclusive `Mut` borrow conflicts with another `Mut` or a `Ref` in the same call.
- A `Mut` borrow can be reborrowed as a shared `Ref` when passed to a helper that only reads, without a `Copy` dictionary.
- Non-reassigned local borrows pass the resource's word directly (`Class::Raw`) without a mutable cell allocation; `mutBorrow` cell boxing is reserved for mutations through `refSet`.

<!-- cinch:run exit=0 -->
```cinch
data %1 Tx
  | MkTx: Int -> Tx

tx-tag: Ref Tx -> Int
tx-tag r = case r of
  MkTx n -> copyOut n

commit: Tx %1 -> Int
commit (MkTx n) = n

main: Int
main =
  let tx = MkTx 20
  in if tx-tag tx + commit tx == 40 then 0 else 1
```

The call `tx-tag tx` auto-borrows `tx` as `Ref Tx` and does not consume it; `commit tx` then consumes it once. `tx` cannot be used after `commit`.

## Loan liveness and path-sensitive state

Every `%1` and `%aff` local tracks `Live`, `BorrowedShared`, `BorrowedMut`, and `Consumed` along each control-flow path:

- **No use after consume:** borrowing or moving a `Consumed` local fails naming the earlier consuming call.
- **No consume while borrowed:** consuming a local while a live view (such as `Rows s`) or a partially applied function still retains a borrow fails naming the active loan.
- **Non-lexical expiry:** a loan lasts to its last use, not to the end of the bind block. After a cursor view's last use, the borrow expires and the owner can be mutated or consumed.
- **Branch joins:** on a path that continues, all arms must agree on the state. A `%aff` value consumed in one branch and then borrowed after the join fails as potentially consumed; arms that `throw` or diverge do not participate in the normal join.
- **Exclusive aliasing:** a `Ref` and `Mut` of the same place (or two `Mut` borrows) in one call fail as conflicting arguments. `#[repr(value)]` aggregate fields are disjoint places (`swap-cells! p.a p.b` is allowed), while `p` and `p.a` conflict.
- **Borrowing rules:** a shared `%many` local cannot be auto-borrowed as `Mut`; `refSet` cannot overwrite a `%1` or `%aff` resource; an escaping or multi-shot closure cannot capture a live linear borrow; auto-borrowing into a caller-quantified signature region that outlives the local fails with `region escape`.
- **Abort safety:** effect operations on `#[direct]` effects can keep a linear handle live because they cannot abort. An unguarded `%1` handle cannot remain live across an aborting effect such as `Throw`; scoped cleanup through `using`/`bracket` (coming soon, below) will discharge this obligation.

```cinch
data %1 Tx
  | MkTx: Int -> Tx

data Rows (s: Region)
  | MkRows: Int -> Rows s

query-cursor: forall {s: Region}. Mut s Tx -> Int -> Rows s
query-cursor _ count = MkRows count

count-rows: forall {s: Region}. Rows s -> Int
count-rows (MkRows n) = n
```

Here `query-cursor` returns a region-indexed view, so its signature keeps the explicit `s`; the returned `Rows s` keeps the `Mut s Tx` loan live until its last use.

<!-- cinch:run exit=0 -->
```cinch
peek: Ref region Nat -> Nat
peek b = copyOut b + 1

main: Int
main = if peek (borrow 41) == 42 then 0 else 1
```

<!-- cinch:run exit=0 -->
```cinch
data Chain a | Empty | Item a (Chain a)

first-or: Ref region a -> Ref region (Chain a) -> Ref region a
first-or d xs = case xs of
  Empty -> d
  Item x _ -> x

main: Int
main = if copyOut (first-or (borrow 0) (borrow (Item 5 Empty))) == 5 then 0 else 1
```

## Region confinement, uniqueness, and evidence invalidation

Three static rules protect every borrow:

1. **No region escape.** A borrow cannot return from the scope that owns its region or escape inside a closure or thunk that outlives it:

<!-- cinch:reject contains="region escape" -->
```cinch
ignore-val: a -> Int
ignore-val _ = 1

main: Int
main = ignore-val (let ~y = 2 in demand y)
```

<!-- cinch:reject contains="may outlive region" -->
```cinch
ignore-val: a -> Int
ignore-val _ = 1

main: Int
main = ignore-val (let ~y = 2 in delay (\_ -> copyOut (demand y)))
```

2. **Exclusive uniqueness.** At most one `Mut` borrow may be live for a given region at once, and no `Ref` in the same region may coexist with it (`Mut region Nat -> Ref region Nat -> Nat` fails with the same aliasing error):

<!-- cinch:reject contains="exclusive borrows are unique" -->
```cinch
use-two: Mut region Nat -> Mut region Nat -> Nat
use-two a _ = copyOut a

main: Int
main = 0
```

3. **Write-driven evidence invalidation.** Writing through a `Mut` borrow with `refSet` invalidates any proof or refinement facts derived about that cell before the write. Reusing pre-write evidence is rejected as stale:

<!-- cinch:reject contains="stale evidence" -->
```cinch
update-cell: Mut region Nat -> Option (Fin 5)
update-cell m =
  case decide (copyOut m < 5) of
    Yes bound -> do
      refSet m 9
      Some (Fin (copyOut m) bound)
    No _ -> None

main: Int
main = 0
```

Re-checking the predicate after the write establishes fresh evidence over the updated value:

<!-- cinch:run exit=0 -->
```cinch
update-cell: Mut region Nat -> Int
update-cell m =
  case decide (copyOut m < 5) of
    Yes _ -> do
      refSet m 9
      case decide (copyOut m < 5) of
        Yes _ -> 1
        No _ -> 0
    No _ -> 0

main: Int
main = update-cell (mutBorrow 3)
```

# Managed and owned resources

<span class="support-tag support-tag--planned">Coming soon</span> **Generalized external reclamation.** The planned `foreign/managed` and `foreign/ptr` library adds payload-polymorphic reclamation wrappers:

| Type | Multiplicity | `Share` across tasks | Reclaimer runs |
| --- | --- | --- | --- |
| `Managed a` | `%many` | Yes, when the reclaimer is thread-safe | When the last Perceus reference drops |
| `LocalManaged a` | `%many` | No | When the last reference drops on the originating thread |
| `Owned a` | `%aff` | Move-only | At the static Perceus drop site, including unwind |

`type ForeignPtr t = Managed (Ptr t)` is a zero-cost alias in `foreign/ptr`. The checked API is:

```cinch
type ReclaimFn a = a -> Unit

managed/new:       Share a => a -> ReclaimFn a -> Managed a
managed/local-new: a -> ReclaimFn a -> LocalManaged a
owned-new:         a %1 -> ReclaimFn a -> Owned a

with-managed:       Ref (Managed a)      -> (forall s. Ref s a -> [..e] b) -> [..e] b
with-local-managed: Ref (LocalManaged a) -> (forall s. Ref s a -> [..e] b) -> [..e] b
with-owned:         Ref (Owned a)        -> (forall s. Ref s a -> [..e] b) -> [..e] b
with-owned-mut:     Mut (Owned a)        -> (forall s. Mut s a -> [..e] b) -> [..e] b
owned-into-raw:     Owned a %1 -> a
```

`Managed a` and `LocalManaged a` are runtime `KIND_FINALIZED` Perceus blocks whose header carries the reclaimer and payload; the last drop invokes `ReclaimFn a` without passing the dying wrapper back, so a finalizer cannot resurrect the resource. `ReclaimFn a` has the empty effect row `[]` so ordinary data drops remain `nounwind`; `LocalManaged` cannot cross a task capture boundary, while `Managed` requires `Share a` and a shareable payload. `with-managed`/`with-owned*` hold the wrapper live across the callback region, and `owned-into-raw` disarms the finalizer before returning the raw payload.

# Cleanup on exit: `using`, `Dispose`, and `bracket`

<span class="support-tag support-tag--planned">Coming soon</span> **Scoped disposal.** The planned `using` statement binds a resource for the rest of the enclosing `do` or `try` block and disposes it in LIFO order on every exit, whether normal completion or unwinding through `Throw`/`Cancel`/an abortive handler:

```cinch
signature Dispose a (e: Row)
  dispose: Direct e => a %1 -> [..e] Unit
```

```cinch
using x <- acquire
using x <- acquire with close_fn
```

If `x` is still `Live` at block exit, Cinch invokes `Dispose.dispose x` or `close_fn x`. Explicitly consuming a `%1` resource earlier transitions it to `Consumed` and statically omits the normal-exit disposal without a runtime drop flag. Symmetric handles (`File`, `sql/Stmt`, `sql/Rows`, `Socket`, `Pty`) implement `Dispose`; asymmetric commit/rollback handles (`Tx`) omit it and use `with-tx!` over `bracket`:

```cinch
bracket: Direct clean =>
  [..e] a ->
  (a %1 -> [..clean] Unit) ->
  (a %1 -> [..e] Unit) ->
  (forall s. Mut s a -> [..e, ..clean] b) ->
  [..e, ..clean] b
```

The full cleanup, unwind, and row-discharge rules live in [effects and capabilities](09-effects-and-capabilities.md#cleanup-on-exit-using-dispose-and-bracket).

# Automatic reference-counted reclamation

After type checking and optimization, code generation inserts Perceus-style reference-counting operations automatically:

- **Minimal retains and in-place reuse.** An owned binding with `n` owned uses along a path gets `n - 1` retains; a dead binding releases at the start of its path. Pattern matching borrows fields without retaining them unless a field leaves as owned. Native optic updates (`over .field` with `s %1 -> ... -> t`) reuse unique record allocations in place.
- **Fast local paths and safe cross-task sharing.** Thread-local heap blocks use non-atomic count updates; blocks published across tasks switch to atomic counting so the last task drops them safely; static immortal blocks skip counting entirely.
- **Immediate unboxed integers.** Small `Nat` (`0 ..= 2^63 - 1`) and `Int` (`-2^62 ..= 2^62 - 1`) values fit in tagged machine words with zero heap allocation.
- **Constant-stack teardown.** Heap blocks carry pointer maps so cascading releases run iteratively in `O(1)` stack space even on million-element lists.

## Multiplicity-driven Perceus bypass

Representation specialization classifies every concrete type before code generation:

- **`Shared` (`%many`):** ordinary reference-counted values.
- **`ShellUnique` (`%1`/`%aff` outer block with `%many` `Obj`/`TObj` fields):** the outer block is uniquely owned, so outer `cinch_dup` and `rc == 1` checks are elided while shared fields still follow reference counting.
- **`DeepUnique` (`%1`/`%aff` transitively free of `%many` `Obj`/`TObj` leaves):** the entire subgraph is unique. The compiler emits zero `cinch_dup`, zero `rc.unique` branches, and can use unique transfers for `spawn` and `Channel`; `cinch_mark_mt` atomic marking is skipped because no shared leaf can escape.

The uniqueness classifier also drives branchless `Reuse`/`cinch_free_unique` updates, auto-unboxes single-word `%1`/`%aff` handles (reported as `#[repr(unboxed)]` in checked interfaces), and lets cross-module `Ref`/`Mut` calls pass borrowed words directly with zero caller `Dup`/callee `Drop` traffic. Verify the emitted shape with `cinch emit ir` or `CINCH_RC_DEBUG=1 CINCH_LEAK_CHECK=1`.

## Comparing against un-reclaimed builds

Passing `--no-reclaim` (or `CINCH_RECLAIM=0`) skips retain/release insertion during code generation without changing static ownership checks:

```text
$ cinch build main.cinch -o example
$ CINCH_LEAK_CHECK=1 ./example
cinch-leak: live=0 immortal=0 leaked=0
$ CINCH_RECLAIM=0 cinch build main.cinch -o example-no-reclaim
$ CINCH_LEAK_CHECK=1 ./example-no-reclaim
cinch-leak: live=1916 immortal=0 leaked=1916
$ echo $?
74
```

## Runtime diagnostics and limits

Compiled binaries honor environment variables for allocation accounting (`CINCH_ALLOC_STATS`), leak detection (`CINCH_LEAK_CHECK`, exiting 74 if mortal blocks remain), and heap or stack caps (`CINCH_HEAP_LIMIT` and `CINCH_STACK_SIZE`). Exhausting heap or stack exits with status 73.

See [allocators and heap customization](25-allocators.md#environment-variables) for exact variable formats and caveats.

# Copy-on-write sequences and scoped mutation

Perceus reference counting lets pure value-semantic sequences mutate backing storage in place when uniquely owned (`rc == 1`) and copy safely when shared (`rc > 1`):

- **`data/array-list`** is a contiguous copy-on-write dynamic array offering `O(1)` slicing, move-growth when unique, counted-hole nested updates (`arraylist-update-at`), and zero-copy Rank-2 mutation (`arraylist-with-mut`).
- **`data/vector`** is a reference-counted 32-way persistent RRB-Vector with `#[repr(niche)]` nullable front/back buffers: empty vectors allocate 0 bytes, small leaves (1 to 32 elements) fit in one flat slab, and larger trees keep unused buffers null while allocating 280-byte branch nodes from small slabs.
- **`data/mutable/run-mut`** (`forall a. (forall (r: Region). [Mut r] a) -> a`) confines local `Mut r` updates inside a pure value in O(1), preventing region escape and powering zero-copy thaw/freeze helpers (such as `arraylist-with-mut`).

| Operation | `data/list` | `data/array` | `data/array-list` (Unique / Shared) | `data/vector` (Unique / Shared) |
| --- | --- | --- | --- | --- |
| `length` | `O(n)` | `O(1)` | `O(1)` / `O(1)` | `O(1)` / `O(1)` |
| `get` | `O(i)` | `O(1)` | `O(1)` / `O(1)` | `O(1)` ends & `<= 32`; `O(log_32 n)` |
| `set` / `update-at` | `O(i)` | `O(1)` / `O(n)` | `O(1)` / `O(n)` | `O(1)` ends; `O(log_32 n)` in-place / path-copy |
| Back `push` / `pop` | `O(n)` | `O(n)` | Amort. `O(1)` / `O(n)` | Amort. `O(1)` / Amort. `O(1)` + `O(log_32 n)` flush |
| Front `prepend` / `pop-front` | `O(1)` | `O(n)` | `O(n)` | Amort. `O(1)` / Amort. `O(1)` + `O(log_32 n)` flush |
| `slice` / `take` / `drop` | `O(k)` | `O(k)` | `O(1)` zero-copy | `O(log_32 n)` |
| `append` (`<>`) | `O(n)` | `O(n + m)` | `O(m)` amort. / `O(n + m)` | `O(log_32 min(n, m))` |
| `foldl` / `foldr` | `O(n)` | `O(n)` | `O(n)` contiguous | `O(n)` 32-elem chunks |
| `map-in-place` / `reverse` | `O(n)` | `O(n)` | `O(n)`, `O(1)` extra / `O(n)` | `O(n)`, `O(1)` extra / `O(n)` |
| `sort` | `O(n log n)` | not applicable | `O(n log n)` in-place / `O(n)` copy | not applicable |
| `with-mut` | not applicable | not applicable | `O(1)` thaw+freeze / `O(n)` entry | not applicable |

Inside `#[in-place]` functions, consuming container updates (`array/set`, `arraylist-set`, `vector/set`) verify statically that their container argument is unaliased so updates cannot fall back to copying.

# Allocators and allocation contracts

Composable heaps (`mem/heap`, `mem/slab`), destination-typed `In (r: Region) a` + `place` allocation, rank-2 `Handle r`, struct-storable `Instance`, bare `#[global-heap]` startup replacement, in-place reuse (`#[in-place]`), `#[no-alloc]` / `#![no-alloc]` with scoped `#[allow(alloc)]`, and `meta/alloc-sites` live in [allocators](25-allocators.md). For representation attributes and safety assertions, see [type layout](24-type-layout.md) and [safety assertions](22-safety-assertions-and-llvm.md).
