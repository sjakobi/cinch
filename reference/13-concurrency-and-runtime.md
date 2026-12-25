# Structured concurrency and runtime operation

Concurrent programs often fail through detached background tasks, dangling references, or unsynchronized shared state. Cinch prevents those bugs at compile time with lexically scoped task lifetimes, linear task handles, cooperative cancellation, and software transactional memory. Every task runs on an M:N green-thread scheduler with explicit memory bounds and deterministic reclamation.

# Scopes, tasks, and joins

Three compiler-installed operations form the structured concurrency surface:

```text
withScope:       (Scope r s -> [..e] a) -> [..e] a
spawn:           Concurrent eb => Scope r s -> ([eb] Result x a) -> [Async r, ..eb] Task s x a
joinAllOrCancel: Scope r s -> Task s x v %1 -> Task s x w %1 -> [Async r, Cancel r] Result x (v, w)
```

`Scope r s` binds the runtime identity and a fresh scope region, while `Task s x a` tracks the owning scope, failure type, and result type.

Every task body uses a `[eb] Result x a` computation type, so `spawn` auto-thunks the body without `(\() -> ...)` boilerplate, and requires `Concurrent eb` so captured handler evidence is safe to share across threads.

`withScope` supplies a scope token, `spawn` launches a child task and returns its linear handle, and `joinAllOrCancel` consumes one or more handles in order:

<!-- cinch:run exit=0 -->
```cinch
work: [Async r, Cancel r] Result LoadError (Nat, Nat)
work = withScope (\s -> do
  a <- spawn s (Ok 20)
  b <- spawn s (Ok 2)
  joinAllOrCancel s a b)

main: [Async r, Cancel r] Int
main = case work of
  Ok (a, b) -> if a * 10 + b == 202 then 0 else 1
  Err _ -> 2
```

`joinAllOrCancel` accepts one or more handles: joining one handle returns `Result x a`, and joining `n` handles returns a tuple result `Result x (a_1, ..., a_n)`. There is no detached wait primitive because a join group is fixed by the handles passed to the join.

Effect rows track concurrency obligations explicitly:

- `Async r`: introduced by `spawn` and `joinAllOrCancel`; permits concurrent interleaving without assuming multi-core fairness or latency bounds.
- `Cancel r`: introduced by `joinAllOrCancel` and cancellation checkpoints (`poll-cancel`, `sleep-or-cancel`, `recv-or-cancel`).

## Scope and linearity rules

| Invariant | Meaning | Check-time refusal |
| --- | --- | --- |
| Task handles are `%1` | Any binder whose type mentions `Task` is linear; forwarding helpers must mark it `%1`. | `a task handle must be consumed exactly once by its function: this argument position is %many` |
| Every handle is joined | Ignoring a bound handle fails checking rather than detaching silently. | `task handle h must be joined exactly once ... but it is never used` |
| Joined at most once | Passing a handle to a join twice duplicates a linear value. | `task handle h must be joined exactly once ... but it is used 2 time(s)` |
| No scope escape | The return type of `withScope` cannot mention scope region `s`. | ``region escape: a task handle or scope of region ... leaves its `withScope` `` |
| Rigid scope regions | Distinct `withScope` calls create distinct regions; outer handles cannot join inside an inner scope. | `regions do not match` |
| One-shot task frames | `%1` and `%aff` captures transfer into a task once, even under early cancellation. | `used 2 time(s)` / `must be used exactly once` |
| Scope-exit cleanup | As runtime defense in depth, any unjoined children are cancelled and awaited before scope exit. | not applicable |

# Cancellation and non-terminating tasks

Because functions in Cinch are **total by default**, total tasks spawned inside `withScope` or combinators such as `race` and `timeout` terminate cleanly with zero cancellation checks.

When a spawned task is marked `#[diverges]`, the checker admits it **only if** every reachable unbounded recursive cycle carries `Cancel r` and passes through an explicit cancellation checkpoint:

```text
poll-cancel:     [Cancel r] Bool
sleep-or-cancel: Nat -> [IO r, Cancel r] Unit
recv-or-cancel:  Channel a -> [Channel, Cancel r] Result RecvError a
```

An uncancellable `#[diverges]` loop inside `spawn` or a structured combinator is rejected at check time, and `%1` linear values cannot remain live across a cancellation checkpoint. Outside a cancelled join group, `poll-cancel` returns false.

Requesting cancellation and acknowledging it are distinct steps. When any sibling in `joinAllOrCancel` returns `Err`, the join signals cancellation to every remaining sibling and **waits for every sibling to clean up and return** before returning the first error.

Below, `spin` notices cancellation at `poll-cancel`, writes 'C' (byte 67), and returns `Ok 0`; only then does the join return `Err (LoadError 2)`:

<!-- cinch:run stdout="C" exit=0 -->
```cinch
import data/bytes as bytes

fill: InRange 0 255 Nat -> Bytes
fill v =
  let b = bytes/new 1
      _ = bytes/set b 0 v
  in b

put-byte: InRange 0 255 Nat -> [IO r] Unit
put-byte v = ioWrite (fill v)

#[diverges]
spin: [IO r, Cancel r] Result LoadError Nat
spin = case poll-cancel of
  True -> do
    put-byte 67
    Ok 0
  False -> do
    sleep-or-cancel 5
    spin

work: [Async r, IO r, Cancel r] Result LoadError (Nat, Nat)
work = withScope (\s -> do
  h <- spawn s (Err (LoadError 2))
  h2 <- spawn s spin
  joinAllOrCancel s h h2)

main: [Async r, IO r, Cancel r] Int
main = case work of
  Ok _ -> 1
  Err (LoadError c) -> if c == 2 then 0 else 3
```

## Scheduler, memory model, and blocking FFI

Tasks run as green fibers with dedicated stacks multiplexed across an OS worker pool sized by `CINCH_THREADS` (positive integer up to `256`, defaulting to available hardware parallelism). With `CINCH_THREADS=1`, tasks interleave cooperatively on the main thread at joins, cancellation checkpoints, and STM waits.

- **Cooperative suspension and migration.** Fibers yield only at joins, cancellation checkpoints, and STM `retry`, and may resume on a different OS thread after any suspension point.
- **Happens-before edges.** `spawn` establishes a happens-before edge into the child body, and joining establishes one back to the caller. Cancellation flags use sequential consistency.
- **Dischargeable `[Blocking]` FFI.** Standard library OS I/O uses non-blocking waits (`[IO r, Cancel r]`). Foreign calls that block an OS thread carry this label. Host entry points (such as `main` and foreign exports) admit it directly, whereas concurrent scopes require discharging it explicitly, and `#![profile("jpl")]` rejects raw blocking effects altogether:

| Helper | Type | Behavior |
| --- | --- | --- |
| `run-blocking` | `Concurrent e => [Blocking, ..e] a -> [Async r, ..e] a` | Runs the blocking call on an admitted blocking worker thread. |
| `run-blocking-with-cancel` | `Concurrent e => [IO r] Unit -> [Blocking, ..e] a -> [Async r, Cancel r, ..e] a` | Invokes the wake-up hook on cancellation while waiting on the blocking call. |
| `run-blocking-or-abandon` | `Share a => [Blocking] a -> [Async r, Cancel r] Option a` | Returns `None` on cancel without waiting (`Ref r` borrows forbidden; rejected under `#![profile("jpl")]`). |

- **Data parallelism (`ParSafe e`).** Parallel combinators such as `par-map` and `par-both` require `ParSafe e` so concurrent execution remains observationally deterministic.
- **WebAssembly.** On `wasm32`, the cooperative single-thread scheduler preserves the exact same suspension points, join protocol, and ownership checks.

# Capabilities and runtime identity

`Async r` and `Cancel r` share the runtime identity `r` of their enclosing `[IO r]` scope:

```cinch
work: [Async r, IO r, Cancel r] Result LoadError Nat
```

At an executable entry point (`main: [Async r, IO r, Cancel r] Int`), `r` is bound automatically as the program's root runtime identity. Distinct region identities never unify across task or module boundaries.

# Ownership across a task boundary

Because a spawned task executes concurrently with its parent and siblings, every captured value must be safe to share or uniquely transferred:

| Captured value | Allowed? | Rule / diagnostic |
| --- | --- | --- |
| `Copy` value | Yes | Duplicated freely into the task. |
| Shared `Ref` borrow | Yes | Readable for the duration of the enclosing scope. |
| `%1` value | Once | Transferred into one task; capturing in two tasks fails with `used 2 time(s)`. |
| Affine (`%aff`) thunk | Once | Moved into the task by ownership transfer. |
| `Bytes` buffer | Only with shareable evidence | Mutable by default; rejected with `is shared across tasks without shareable evidence`. |
| Exclusive `Mut` borrow | Never | `an exclusive Mut borrow cannot cross a task boundary`. |
| `Lazy` memo cell | Never | Single-threaded by construction; `a thread-shared memo cell cannot cross a task boundary`. |

Capture analysis sees through aliasing and wrapper closures so storing a closure or mutable buffer inside a structure never bypasses the check.

## Common check-time refusals

Passing a task handle to a non-linear (`%many`) sink fails checking:

<!-- cinch:reject contains="consumed exactly once" -->
```cinch
ignore-val: a -> Unit
ignore-val _ = ()

bad: [Async r, Cancel r] Unit
bad = withScope (\s -> ignore-val (spawn s (Ok 1)))

main: Int
main = 0
```

Returning a handle out of its `withScope` fails as a region escape:

<!-- cinch:reject contains="leaves its" -->
```cinch
bad: [Async r, Cancel r] Result LoadError Nat
bad = withScope (\s -> spawn s (Ok 1))

main: Int
main = 0
```

# Entry points, exit statuses, and runtime diagnostics

An executable entry module defines `main` with either a pure or effectful signature:

- `main: Int` for a pure program.
- `main: [..e] Int` for an effectful program.

The process exit code is the low 8 bits of the returned `Int` (so 300 becomes 44, and -1 becomes 255).

Command-line arguments after the entry file under `cinch run` reach `process/args` in `effect/process` (pass `--` before arguments starting with a dash; see [Chapter 01](01-using-the-compiler.md#entry-points-and-exit-statuses)).

Four exit statuses are reserved for runtime faults rather than application return values:

| Status | Meaning | stderr diagnostic |
| --- | --- | --- |
| `70` | `BlackHole` fault (re-entrant memo cell demand across a trust boundary) or failed pattern guard | None for `__cinch_blackhole` (calls `exit(70)` directly). |
| `71` | Generic runtime fault (`cinch_panic`) or internal compiler-bug trap | Fault message (internal traps start with `compiler bug:`). |
| `73` | Resource exhaustion (`Exhausted`: heap, stack, or threads) | `cinch: exhausted: heap (<n> bytes)`, `cinch: exhausted: stack`, or `cinch: exhausted: threads`. |
| `74` | Failed leak check under `CINCH_LEAK_CHECK=1` | `cinch-leak: live=<n> immortal=<n> leaked=<n>` with `leaked > 0`. |

Because an application can return any 8-bit integer, check stderr alongside the exit code and run `cinch check` separately to separate compile failures (exit `1`) from program exit codes.

## Runtime tuning and allocation tracing

Memory caps and reclamation diagnostics (such as `CINCH_HEAP_LIMIT` and `CINCH_LEAK_CHECK`) live in [Chapter 25](25-allocators.md#environment-variables), and build-time variables (such as `CINCH_CLANG` and `CINCH_STAGE_MODE`) live in [Chapter 01](01-using-the-compiler.md#environment-variables).

For example, this program allocates a three-element list and drops it before returning:

<!-- cinch:run exit=0 -->
```cinch
main: Int
main =
  let xs = [1, 2, 3]
  in case xs of
    _ -> 0
```

Running the compiled binary with leak and allocation reporting confirms all three list cells reclaim (`header-blocks=3`, `freed=3`, `live=0`):

```text
$ CINCH_LEAK_CHECK=1 CINCH_ALLOC_STATS=1 ./example
cinch-leak: live=0 immortal=0 leaked=0
cinch-alloc: blocks=9 bytes=284 peak=196 header-blocks=3 header-bytes=72 immortal=0 freed=3 live=0
```

Heap, stack, and thread exhaustion all exit `73` with one stderr line naming the exhausted resource.

# Runtime I/O

Four compiler-installed builtins provide minimal runtime I/O:

| Builtin | Type | Behavior |
| --- | --- | --- |
| `ioWrite` | `Bytes -> [IO r] Unit` | Writes bytes to stdout and flushes (convert strings via `string/to-bytes`). |
| `ioRead` | `Nat -> [IO r] Option Bytes` | Reads up to `n` bytes from stdin; returns `None` at EOF. |
| `ioSleep` / `sleep-or-cancel` | `Nat -> [IO r, Cancel r] Unit` | Sleeps for `n` milliseconds; wakes early on cancellation. |
| `poll-cancel` | `[Cancel r] Bool` | Returns `True` if cancellation has been requested for the current task. |

Higher-level OS interfaces ship in standard library modules (such as `effect/fs`, `effect/clock`, `effect/process`, and networking modules); see the [library reference](../library/00-index.md).

# Software transactional memory

`effect/stm` provides composable shared mutable state through transactional variables (`TVar a`). A transaction value executes via `atomically` so either every update commits together or none do. Inside a transaction block, use `do (Stm)` to sequence steps without adding a constraint to the function signature:

<!-- cinch:run exit=0 -->
```cinch
import effect/stm

move: TVar Nat -> TVar Nat -> Nat -> STM Unit
move src dst n = do (Stm)
  a <- tvar-read src
  if n <= a then do (Stm)
    _ <- tvar-write src (a - n)
    tvar-modify dst (\b -> b + n)
  else retry

main: [STM] Int
main = do
  a <- tvar-new-io (100: Nat)
  b <- tvar-new-io (0: Nat)
  atomically (move a b 30)
  if tvar-read-io a == 70 then (if tvar-read-io b == 30 then 0 else 2) else 1
```

| Operation | Type | Behavior |
| --- | --- | --- |
| `atomically` | `STM a -> [STM] a` | Runs a transaction, retrying automatically on conflict (`#[diverges]` if `retry` waits forever). |
| `atomically-or-cancel` | `STM a -> [STM, Cancel r] Option a` | Like `atomically`, returning `None` if cancelled while blocked on `retry`. |
| `retry` | `STM a` | Aborts the current attempt and parks until a read `TVar` changes. |
| `or-else` | `STM a -> STM a -> STM a` | Runs the first transaction; if it calls `retry`, discards its writes and runs the second. |
| `check` | `Bool -> STM Unit` | Calls `retry` when `False`. |
| `tvar-new`, `tvar-read`, `tvar-write` | `a -> STM (TVar a)`, `TVar a -> STM a`, `TVar a -> a -> STM Unit` | Create, read, and write a `TVar` inside a transaction. |
| `tvar-modify`, `tvar-swap`, `tvar-state` | `TVar a -> (a -> a) -> STM Unit`, `TVar a -> a -> STM a`, `TVar a -> (a -> (b, a)) -> STM b` | Atomic read-modify-write helpers. |
| `tvar-new-io`, `tvar-read-io` | `a -> [STM] TVar a`, `TVar a -> [STM] a` | Single-operation creation and read outside `atomically`. |
| `stm-pure`, `stm-bind`, `stm/map`, `stm-then` | `a -> STM a`, `STM a -> (a -> STM b) -> STM b`, ... | Explicit monadic combinators (also available via `Functor`, `Applicative`, `Monad`, and `Alternative`). |

In the `Alternative` instance, `retry` acts as empty and `or-else` as choice; when importing both option and STM modules, write `import data/option hiding (or-else)`.

Blocking coordination builds naturally on `retry`. Below, a producer and consumer exchange values through a `TMVar` (`effect/stm/tmvar`):

<!-- cinch:run exit=0 -->
```cinch
import effect/stm
import effect/stm/tmvar
import data/machine

produce: TMVar Nat -> I64 -> Nat -> [STM] Nat
produce slot n x = if n == 0 then 0 else do
  atomically (tmvar/put slot x)
  produce slot (wrapping-sub-i64 n 1) (x + 1)

consume: TMVar Nat -> I64 -> Nat -> [STM] Nat
consume slot n acc = if n == 0 then acc else
  let x = atomically (tmvar/take slot)
  in consume slot (wrapping-sub-i64 n 1) (acc + x)

work: TMVar Nat -> [Async r, Cancel r, STM] Result LoadError (Nat, Nat)
work slot = withScope (\s -> do
  a <- spawn s (Ok (consume slot 1000 0))
  b <- spawn s (Ok (produce slot 1000 1))
  joinAllOrCancel s a b)

main: [Async r, Cancel r, STM] Int
main = do
  slot <- tmvar/new-empty-io ()
  case work slot of
    Ok (total, _) -> if total == 500500 then 0 else 1
    Err _ -> 2
```

Standard transactional data structures ship as library modules over `TVar`:

| Module | Data structure |
| --- | --- |
| `effect/stm/tmvar` | Empty-or-full synchronized cell (`tmvar/take` blocks when empty, `tmvar/put` when full). |
| `effect/stm/tqueue` | Unbounded transactional FIFO queue. |
| `effect/stm/tbqueue` | Bounded transactional FIFO queue (writes block at capacity). |
| `effect/stm/tsem` | Counting transactional semaphore. |

## Transaction guarantees

| Property | Guarantee |
| --- | --- |
| **Serializability** | Committed transactions behave as if executed in one global commit order. |
| **Opacity** | Even an attempt that aborts sees a mutually consistent snapshot, preventing inconsistent-state faults. |
| **No lost wakeups** | A transaction parked in `retry` wakes after any commit modifying a `TVar` in its read set. |

STM uses versioned write locks with a global version clock (TL2) integrated with reference counting. Aborted attempts reclaim all temporary allocations cleanly, and external I/O must happen after `atomically` commits.

## What a transaction may not do

**No arbitrary effects.** Transaction steps are pure, so performing `IO` inside `STM` fails checking:

<!-- cinch:reject contains="effect rows do not match" -->
```cinch
import data/bytes as bytes
import effect/stm

loud: TVar Nat -> [IO r] STM Nat
loud t = stm-bind (tvar-read t) (\n -> do
  ioWrite (bytes/new 1)
  stm-pure n)

main: Int
main = 0
```

**No linear captures across retries.** Because a step may re-run across retries, a `%1` binding cannot be captured inside a `do (Stm)` step:

<!-- cinch:reject contains="multiplicity %1" -->
```cinch
import data/bytes as bytes
import effect/stm

bad: TVar Nat -> Bytes %1 -> STM Nat
bad t b = do (Stm)
  a <- tvar-read t
  pure (a + bytes/len b)

main: Int
main = 0
```

**Only shareable payloads across tasks.** Capturing a `TVar` across spawned tasks shares its element type, requiring shareable evidence (rejecting unsynchronized `Bytes`):

<!-- cinch:reject contains="shareable evidence" -->
```cinch
import data/bytes as bytes
import effect/stm

size: TVar Bytes -> [STM] Nat
size t = bytes/len (atomically (tvar-read t))

work: TVar Bytes -> [Async r, Cancel r, STM] Result LoadError (Nat, Nat)
work t = withScope (\s -> do
  a <- spawn s (Ok (size t))
  b <- spawn s (Ok (size t))
  joinAllOrCancel s a b)

main: Int
main = 0
```

# Fair `MVar`

When concurrent tasks need starvation-free synchronization, use `effect/concurrent/mvar` rather than optimistic `effect/stm`. An `MVar a` is a single-slot cell backed by a strict-FIFO ticketed mutex and FIFO waiter queues. Nonblocking calls (such as `mvar/try-take`) never steal a slot reserved for a queued waiter, and cancellable variants preserve committed handoffs.

| Operation | Effect row | Behavior |
| --- | --- | --- |
| `mvar/new`, `mvar/new-empty` | `[MVar]` | Allocate a full or empty `MVar a`. |
| `mvar/take`, `mvar/put`, `mvar/read`, `mvar/swap` | `[MVar]` | Blocking FIFO-served take, put, non-destructive read, and atomic swap. |
| `mvar/try-take`, `mvar/try-put`, `mvar/try-read`, `mvar/is-empty` | `[MVar]` | Nonblocking immediate operations; never jump ahead of queued waiters. |
| `mvar/take-or-cancel`, `mvar/put-or-cancel`, `mvar/read-or-cancel`, `mvar/swap-or-cancel` | `[MVar, Cancel r]` | Cancellable blocking operations; unregister cleanly if cancelled before commit. |

This puts a value into an empty slot and takes it back:

<!-- cinch:run exit=0 -->
```cinch
import effect/concurrent/mvar

exchange: MVar Nat -> Nat -> [MVar] Nat
exchange slot x = do
  _ <- mvar/put slot x
  mvar/take slot

main: [MVar] Int
main = do
  slot <- mvar/new-empty
  got <- exchange slot 7
  if got == 7 then 0 else 1
```

`effect/stm` doesn't serve tasks in order. A transaction starts over when another one commits first, so under contention it can retry any number of times.

# Bounded channels, `select`, and `race`

`effect/channel` provides typed bounded MPMC channels (`Channel a`) with split sender and receiver endpoints, atomic multi-channel `select`, and structured `race` combinators:

- **Explicit capacity and FIFO fairness.** `channel/new n` allocates a bounded FIFO buffer (`0` creates a synchronous rendezvous channel). Waiting senders and receivers are served in the order they arrived.
- **Ownership transfer at commit.** `channel/send` and its variants take `a %1` and return `Result (SendError a) Unit`, returning unsent payloads intact on failure (`SendClosed`, full, or cancelled) while committed sends win cancellation races.
- **Closure draining.** `channel/close` is idempotent: buffered items drain in FIFO order while blocked senders wake with `SendClosed` and blocked receivers wake with `RecvClosed`.
- **Deadlock-free multi-channel selection.** `select-recv2`, `select-send-recv`, and `select-recv-any` lock channels in canonical address order, poll in rotating fairness order, and return uncommitted send payloads intact.
- **Structured racing.** `race`, `race-timeout`, and `concurrently-or-cancel` run `%1` computations inside a fresh scope, cancel losing siblings on the first win, and await every sibling's cleanup before returning.

| Operation | Effect row | Behavior |
| --- | --- | --- |
| `channel/new`, `channel/pair`, `channel/close`, `channel/len`, `channel/is-closed` | `[Channel]` | Create, split, close, and inspect bounded channels (`channel/capacity` is pure). |
| `channel/send`, `channel/recv`, `channel/recv-all` | `[Channel]` | Blocking FIFO send and receive. |
| `channel/try-send`, `channel/try-recv` | `[Channel]` | Nonblocking immediate operations; preserve unsent messages. |
| `channel/send-or-cancel`, `channel/send-timeout`, `channel/recv-or-cancel`, `channel/recv-timeout` | `[Channel, Cancel r]` | Cancellable / timed channel operations; committed handoffs win races. |
| `select-recv2`, `select-recv3`, `select-send-recv`, `select-send2`, `select-recv-any` | `[Channel]` | Atomic multi-channel select (plus `try-`, `-or-cancel`, and `-timeout` forms). |
| `race`, `race3`, `race-ok`, `race-ok3`, `race-first`, `race-timeout`, `concurrently-or-cancel` | `[Async r, Cancel r, ..e]` | Structured task racing with cooperative cancellation and cleanup acknowledgment. |

`select-send-recv` demonstrates atomic branch selection and linear ownership preservation when the receive branch wins and returns `[9, 10]` intact in `Received returned (Ok v)`:

<!-- cinch:run exit=0 -->
```cinch
import effect/channel
import data/list

main: [Channel] Int
main = do
  tx <- channel/new (1: Nat)
  rx <- channel/new (1: Nat)
  s1 <- channel/send tx [1, 2]
  s2 <- channel/send rx (55: Nat)
  o1 <- select-send-recv tx [9, 10] rx
  d1 <- channel/recv tx
  o2 <- select-send-recv tx [3, 4] rx
  got <- channel/recv tx
  case (s1, s2, d1, o1, o2, got) of
    (Ok (), Ok (), Ok _, Received returned (Ok 55), SentOk, Ok sent) ->
      if list/sum 0 returned == 19 && list/sum 0 sent == 7 then 0 else 2
    _ -> 1
```

# Planned extensions

- <span class="support-tag support-tag--planned">Coming soon</span> **Supervision and deterministic scheduling.** Long-lived supervision trees, restart policies, and deterministic schedule injection are planned beyond the current structured-task API.
- <span class="support-tag support-tag--planned">Coming soon</span> **Service launcher and runtime supervision CLI.** The CLI ([Chapter 01](01-using-the-compiler.md#commands)) covers building, running, and inspecting artifacts, without a service supervisor or rolling-update launcher yet.

For a guided walkthrough, see the [structured concurrency tutorial](../learn/17-structured-concurrency.md).
