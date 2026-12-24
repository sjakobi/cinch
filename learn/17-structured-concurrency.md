# 17. Structured tasks and cancellation

Concurrent code often fails when background tasks outlive their callers, leak handles, or share mutable state across threads without synchronization. In Cinch, every task belongs to a lexical **scope**: the scope owns its children, exiting the scope waits for every child to finish, and every task handle is linear (`%1`) so you cannot drop or join a task twice.

Let us start with a complete program that runs two tasks concurrently inside a scope and combines their results:

<!-- cinch:run exit=0 -->
```cinch
import effect/concurrent

work: [Async r, IO, Cancel r] Result LoadError (Nat, Nat)
work = withScope (\s -> do
  h <- spawn s (\() -> Ok 20)
  h2 <- spawn s (\() -> Ok 2)
  joinAllOrCancel s h h2)

main: [Async r, IO, Cancel r] Int
main = case work of
  Ok (a, b) -> if a * 10 + b == 202 then 0 else 1
  Err _ -> 2
```

Prerequisites: [handlers and sequencing](11-handlers-and-sequencing.md) for `do` and effect rows, and [ownership and regions](12-ownership-and-regions.md) for `%1`, `Ref`, and `Mut`. The full runtime guarantees are in [concurrency and runtime](../reference/13-concurrency-and-runtime.md).

# A scope owns its children

Three compiler-installed operations form the core concurrency surface, and `effect/concurrent` supplies `Request` and `LoadError`:

| Operation | Type | What it does |
| --- | --- | --- |
| `withScope` | `(Scope r s -> [..e] a) -> [..e] a` | Opens a task scope for region `s` under runtime `r` |
| `spawn` | `Concurrent eb => Scope r s -> [eb] Result x a -> [Async r, ..eb] Task s x a` | Starts a child task and returns its linear handle |
| `joinAllOrCancel` | `Scope r s -> Task s x v %1 -> Task s x w %1 -> [Async r, Cancel r] Result x (v, w)` | Joins one or more handles, cancelling siblings on `Err` |

Notice two details in `work` above:

- `spawn` expects a `[eb] Result x a` computation type, so Cinch auto-thunks `Ok 20` and `Ok 2` without needing `(\() -> ...)` lambdas.
- `withScope (\s -> ...)` gives the body a scope `Scope r s` whose region `s` is unique to that call, preventing task handles from escaping.
- `joinAllOrCancel s h h2` consumes both handles and returns `Result LoadError (Nat, Nat)` in handle order, regardless of which child finished first.
- `main: [Async r, Cancel r] Int` serves as the host boundary introducing root `IO`, `Async`, and `Cancel` authority automatically.

# The handle is consumed by the join

Any binding whose type mentions `Task` defaults to linear (`%1`). `joinAllOrCancel` consumes each handle exactly once, so joining the same handle twice or ignoring a bound handle fails typechecking:

<!-- cinch:reject contains="task handle h must be joined exactly once" -->
```cinch
import effect/concurrent

work: [Async r, IO, Cancel r] Result LoadError (Nat, Nat)
work = withScope (\s -> do
  h <- spawn s (\() -> Ok 1)
  joinAllOrCancel s h h)

main: Int
main = 0
```

Returning a handle or scope from `withScope` also fails checking, because the child task would outlive the scope that owns its captures:

<!-- cinch:reject contains="leaves its `withScope`" -->
```cinch
bad: [Async r] Task s x Nat
bad = withScope (\s -> spawn s (Ok 1))

main: Int
main = 0
```

In addition, `spawn` must be applied directly to a scope and task body rather than aliased as a value, so the compiler can verify every captured variable at the call site.

# Cancellation is a protocol, not an exception

When one child in `joinAllOrCancel` returns `Err`, the join requests cancellation of its siblings and waits for each sibling to acknowledge and clean up before returning. Cancellation is cooperative: Cinch never injects asynchronous exceptions into running code. Instead, potentially non-terminating (`#[diverges]`) tasks inside a scope must pass through an explicit `Cancel r` checkpoint:

- `poll-cancel: [Cancel r] Bool` checks whether cancellation was requested.
- `sleep-or-cancel: Nat -> [IO r, Cancel r] Unit` sleeps for `n` milliseconds or wakes early on cancel.
- `recv-or-cancel: Channel a -> [Channel, Cancel r] Result RecvError a` waits on a channel or aborts cleanly on cancel.

Functions in Cinch are total by default, so finite tasks need no cancellation boilerplate. When a worker loops indefinitely, you annotate it with `#[diverges]`; unlike old effect labels, `#[diverges]` does not pollute caller signatures (`work` and `main` remain clean), and `spawn` admits the worker only because every loop cycle checks `poll-cancel` or `sleep-or-cancel`:

<!-- cinch:run exit=0 stdout="C" -->
```cinch
import data/bytes as bytes
import effect/concurrent

one-byte: InRange 0 255 Nat -> Bytes
one-byte v =
  let b = bytes/new 1
      _ = bytes/set b 0 v
  in b

put-byte: InRange 0 255 Nat -> [IO r] Unit
put-byte v = ioWrite (one-byte v)

#[decreases(fuel)]
worker: (fuel: Nat) -> [IO r, Cancel r] Result LoadError Nat
worker fuel = if fuel == 0 then Ok 0 else case pollCancel () of
  True -> do
    put-byte 67
    Ok 0
  False -> do
    _ <- ioSleep 1
    worker (fuel - 1)

work: [Async r, IO r, Cancel r] Result LoadError (Nat, Nat)
work = withScope (\s -> do
  h <- spawn s (\() -> do { _ <- ioSleep 5; Err (LoadError 2) })
  h2 <- spawn s (\() -> worker 500)
  joinAllOrCancel s h h2)

main: [Async r, IO r, Cancel r] Int
main = case work of
  Ok _ -> 1
  Err (LoadError c) -> if c == 2 then 0 else 3
```

Because `joinAllOrCancel` waits for `worker` to observe `poll-cancel == True`, write `C`, and return `Ok 0`, `C` is guaranteed to appear on stdout before `main` inspects `Err (LoadError 2)`. Outside a cancelled scope, `poll-cancel` always returns `False`.

# What cannot cross a task boundary

A spawned task can run on another OS worker thread, so the compiler restricts what a task body may capture:

- `Copy` values duplicate safely per task.
- Shared `Ref` borrows and `%1`/`%aff` ownership transfers cross cleanly (once per transfer).
- Exclusive `Mut` borrows, unshared `Bytes` buffers, and single-threaded `~` memo cells (`Lazy`) are rejected at compile time.

An exclusive `Mut` borrow fails immediately:

<!-- cinch:reject contains="exclusive `Mut` borrow cannot cross a task boundary" -->
```cinch
import effect/concurrent

read-mut: Mut g Nat -> Nat
read-mut m = copyOut m

bad: Mut g Nat -> [Async r, IO, Cancel r] Result LoadError Nat
bad m = withScope (\s -> do
  h <- spawn s (\() -> Ok (read-mut m))
  joinAllOrCancel s h)

main: Int
main = 0
```

Capturing an unshared mutable `Bytes` buffer or a local `~` memo cell is rejected for the same reason:

<!-- cinch:reject contains="shared across tasks without shareable evidence" -->
```cinch
import data/bytes as bytes
import effect/concurrent

bad: Bytes -> [Async r, IO, Cancel r] Result LoadError Nat
bad b = withScope (\s -> do
  h <- spawn s (\() -> Ok (bytes/len b))
  joinAllOrCancel s h)

main: Int
main = 0
```

<!-- cinch:reject contains="thread-shared memo cell cannot cross a task boundary" -->
```cinch
import data/bytes as bytes
import effect/concurrent

bad: [Async r, IO, Cancel r] Result LoadError Nat
bad = let ~y = bytes/len (bytes/new 2) in withScope (\s -> do
  h <- spawn s (\() -> Ok (copyOut (demand y)))
  joinAllOrCancel s h)

main: Int
main = 0
```

## Choosing the right row property (`Direct`, `Concurrent`, `ParSafe`)

Not every effect can safely cross a task boundary or run out of order. Cinch checks three effect-row properties automatically based on which combinator you call:

| Property | Guarantees | Required by |
| --- | --- | --- |
| `Direct e` | Handlers resume at most once without unwinding | `foreign export` callbacks and cleanup brackets |
| `Concurrent e` | `Direct e`, plus captured handler state is `Share` | `spawn` and `concurrent-map` |
| `ParSafe e` | `Concurrent e`, plus order-independent execution | `par-map` and `par-both` |

## Discharging blocking foreign calls (`[Blocking]`)

Foreign C calls that block an OS thread without checking cancellation carry `[Blocking]`. Calling raw `[Blocking]` inside a cancellable scope (or under `#![profile("jpl")]`) is rejected, because a blocked C call cannot respond to cancellation. To run a blocking FFI call inside a task scope, discharge `[Blocking]` explicitly at the call site:

- `run-blocking action` runs `action` on a dedicated blocking thread pool (`[Blocking, ..e] a -> [Async r, ..e] a`).
- `run-blocking-with-cancel wake action` runs a wake-up hook on cancellation (`[IO r] Unit -> [Blocking, ..e] a -> [Async r, Cancel r, ..e] a`).
- `run-blocking-or-abandon action` returns `None` immediately when cancelled without waiting for the blocking thread (`Share a => [Blocking] a -> [Async r, Cancel r] Option a`).

# Bounded channels, `select`, and `race`

Tasks communicate through `effect/channel`. `channel/new n` creates a bounded FIFO buffer of `n` slots (`0` for synchronous rendezvous), and `channel/pair n` splits it into `(Sender a, Receiver a)`.

| Operation | Type | Effect row |
| --- | --- | --- |
| `channel/pair` | `Nat -> [Channel] (Sender a, Receiver a)` | `Channel` |
| `channel/send` | `Channel a -> a %1 -> [Channel] Result (SendError a) Unit` | `Channel` |
| `channel/recv` | `Channel a -> [Channel] Result RecvError a` | `Channel` |
| `channel/close` | `Channel a -> [Channel] Unit` | `Channel` |
| `select-recv2` | `Channel a -> Channel b -> [Channel] Select2 (Result RecvError a) (Result RecvError b)` | `Channel` |
| `race` | `([..e] a) %1 -> ([..e] b) %1 -> [Async r, Cancel r, ..e] Select2 a b` | `Async r`, `Cancel r`, `e` |
| `race-timeout` | `Nat -> ([..e] a) %1 -> [Async r, IO r, Cancel r, ..e] Option a` | `Async r`, `IO r`, `Cancel r`, `e` |

Closing a channel lets receivers drain buffered items before receiving `Err RecvClosed`. Below, a producer sends five numbers and closes its sender while a consumer sums them:

<!-- cinch:run exit=0 -->
```cinch
import effect/concurrent
import effect/channel

produce: Sender Nat -> Nat -> [Channel] Nat
produce tx n = if n == 0
  then do
    _ <- sender-close tx
    0
  else case sender-send tx n of
    Ok () -> produce tx (n - 1)
    Err _ -> 1

#[diverges]
consume: Receiver Nat -> Nat -> [Channel, Cancel r] Nat
consume rx acc = case pollCancel () of
  True -> acc
  False -> case receiver-recv rx of
    Ok v -> consume rx (acc + v)
    Err _ -> acc

work: Sender Nat -> Receiver Nat -> [Async r, IO, Cancel r, Channel] Result LoadError (Nat, Nat)
work tx rx = withScope (\s -> do
  p <- spawn s (\() -> Ok (produce tx 5))
  c <- spawn s (\() -> Ok (consume rx 0))
  joinAllOrCancel s p c)

main: [Async r, IO, Cancel r, Channel] Int
main = do
  (tx, rx) <- channel/pair 2
  res <- work tx rx
  case res of
    Ok (0, 15) -> 0
    _ -> 1
```

Every send operation takes its payload at `%1`: if the send fails or cancels before committing, the error variant (`SendFull msg`, `SendClosed msg`, `SendCancelled msg`) returns the unsent message so linear ownership is preserved. Dropping a linear payload on a cancelled or failed branch fails checking:

<!-- cinch:reject contains="multiplicity %1" -->
```cinch
import effect/channel

bad-send: Channel Nat -> Nat %1 -> [Channel, Cancel r] Bool
bad-send ch msg = case poll-cancel () of
  True -> False
  False -> case channel/send-or-cancel ch msg of
    Ok () -> True
    Err _ -> False

main: Int
main = 0
```

When waiting on multiple channels at once, `select-recv2`, `select-send-recv`, and `select-recv-any` lock channels in canonical address order (preventing AB-BA deadlocks), commit at most one arm, and return any uncommitted linear payloads intact.

When racing tasks with `race`, `race-ok`, or `race-timeout`, the loser is cooperatively cancelled and awaited for cleanup before `race` returns:

<!-- cinch:run exit=0 -->
```cinch
import effect/channel

#[diverges]
slow-with-cleanup: Channel Nat -> [IO r, Cancel r, Channel] Nat
slow-with-cleanup done = case poll-cancel () of
  True -> do
    ignore (channel/send done 99)
    0
  False -> do
    sleep-or-cancel 5
    slow-with-cleanup done

main: [Async r, IO r, Cancel r, Channel] Int
main = do
  done <- channel/new 1
  winner <- race (42: Nat) (slow-with-cleanup done)
  acked <- channel/try-recv done
  case (winner, acked) of
    (SelectFirst 42, Ok 99) -> 0
    _ -> 1
```

# The capability identities and exit statuses

`Async r` and `Cancel r` share the runtime region `r` of their enclosing host boundary (`main: [Async r, IO r, Cancel r] Int`, `#[test]`, or `foreign export`). Only host boundaries introduce root `IO`, `Async`, or `Cancel` authority, so omitting `Async r` or `Cancel r` from a helper signature that spawns or cancels fails with an effect-row mismatch.

Runtime faults that terminate the process immediately use dedicated exit statuses:

| Status | Fault |
| --- | --- |
| 70 | `BlackHole`: a memo cell demanded recursively or an unevaluated `letrec` knot |
| 71 | Generic runtime trap |
| 73 | `Exhausted`: heap, stack, or thread limit exceeded |
| 74 | `LEAK`: unbalanced reference count in a leak-check debug build |

# What the compiler enforces

- `spawn` and `joinAllOrCancel` tie `Task s x a` to the rigid scope region `s`, preventing handles from crossing scopes or escaping `withScope`.
- Any binding mentioning `Task` is linear (`%1`), so every spawned handle is joined once and only once.
- Task bodies require `Concurrent eb`, share `Ref` and `Copy`, transfer `%1`/`%aff` once, and reject `Mut`, unshared `Bytes`, and `Lazy` cells.
- `#[diverges]` is non-viral on callers, and `spawn` / `with-background` / `timeout` / `race` admit `#[diverges]` tasks only when every unbounded loop passes through `poll-cancel`, `sleep-or-cancel`, or `recv-or-cancel`.
- Raw `[Blocking]` FFI calls are rejected inside cancellable scopes and `#![profile("jpl")]`; discharge them via `run-blocking`, `run-blocking-with-cancel`, or `run-blocking-or-abandon`.
- `spawn` must be applied directly at the call site so the capture checker can inspect its body.

# Diagnostics you will meet

| You wrote | The compiler says |
| --- | --- |
| `joinAllOrCancel s h h` | `task handle h must be joined exactly once; dropping it would silently detach execution (concurrency specification, section 2), but it is used 2 time(s)` |
| A bound handle never joined | `task handle h must be joined exactly once; ... but it is never used` |
| `withScope (\s -> spawn s (Ok 1))` | ``region escape: a task handle or scope of region r#14 leaves its `withScope` in Task r#14 ...`` |
| `Mut` captured by a task | ``an exclusive `Mut` borrow cannot cross a task boundary`` |
| Unshared `Bytes` captured by a task | `shared across tasks without shareable evidence` |
| `Lazy` cell captured by a task | `thread-shared memo cell cannot cross a task boundary` |
| `alias = spawn` | `spawn must be applied directly to check the task callback` |
| Missing `Async r` on a spawning signature | `effect rows do not match` |

# Exercises

**Exercise 1.** In the cancellation example above, `worker` returns `Ok 0` after writing `C`. Why does `main` receive `Err (LoadError 2)` instead, and what changes if `worker` returns `Err (LoadError 3)`?

<details><summary>Answer</summary>

`joinAllOrCancel` returns `Err` as soon as any child fails, after signalling cancellation and waiting for every sibling to clean up. Because `h` fails with `LoadError 2`, the join returns `Err (LoadError 2)` even though `worker` finished its cleanup with `Ok 0`. If `worker` also returned `Err (LoadError 3)`, the join still returns `Err`, carrying whichever error it observed first.

</details>

**Exercise 2.** `bad b = withScope (\s -> do { h <- spawn s (Ok (bytes/len b)); joinAllOrCancel s h })` is rejected for sharing `Bytes`. Give two accepted rewrites and explain what each trades off.

<details><summary>Answer</summary>

1. Pass `bytes/len b` as a `Nat` (`Copy`), giving each task its own copy while giving up buffer access inside the task.
2. Annotate the parameter as `Bytes %1`, transferring ownership into the task once while giving up parent access to the buffer after `spawn`.

To share mutable state safely across tasks, use synchronized primitives from `effect/channel`, `effect/concurrent/mvar`, or `effect/stm`.

</details>

Next: [compile-time rules, queries, and macros](18-staging-and-macros.md).
