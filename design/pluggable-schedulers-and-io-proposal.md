# Pluggable Schedulers, Linear Fibers, and Zero-Overhead I/O Drivers

**Status:** Draft 0.3 Design & Implementation Specification (spans `seed/`, `seed/runtime/`, `packages/stdlib/`, and self-hosted `compiler/`).

**Related documents:**
- [`effects-and-concurrency.md`](effects-and-concurrency.md) — Row-typed effects, structured concurrency (`withScope`), `MVar`, TL2 `STM`, channels
- [`ownership-and-reclamation.md`](ownership-and-reclamation.md) — Multiplicities (`%0`/`%1`/`%aff`/`%many`), regions, Perceus single-threaded vs. atomic RC (`cinch_mark_mt`)
- [`linear-resources-and-exceptions-proposal.md`](linear-resources-and-exceptions-proposal.md) — `data %1` / `data %aff`, region-elided `Ref` / `Mut` borrows, `using` / `Dispose`, `#[direct]` effects
- [`surface-syntax-v2-proposal.md`](surface-syntax-v2-proposal.md) — Draft 0.3 module paths, `[E] a` computations, lexical tightness
- [`../specifications/concurrency-specification.md`](../specifications/concurrency-specification.md) — Normative structured-task, memory-model, and cancellation rules (D74–D81, D428)

---

## 1. Executive Summary & Guiding Principles

Today Cinch contains two high-quality but completely disconnected concurrency and I/O stacks:

1. **The share-nothing `engine/*` reactor stack** (`packages/stdlib/engine/reactor/{linux,darwin}.cinch`, `engine/runtime.cinch`, `net/http/uring.cinch`, `seed/runtime/src/engine_thread.rs`): pure-Cinch `#[no-alloc]` event loops driving `io_uring` (`SINGLE_ISSUER | DEFER_TASKRUN`) and `kqueue` over DMA slabs on 1:1 pinned OS threads, with zero integration into structured tasks or green threads.
2. **The general-purpose `effect/*` + `sched.rs` green-thread stack** (`seed/runtime/src/sched/fiber.rs`, `park.rs`, `net.rs`, `platform.rs`, `packages/stdlib/effect/{fs,file,net,process}.cinch`):
   - `park.rs` provides a universal suspension token (`Parker`) for `MVar`, `STM`, `Channel`, and `ioSleep`, **but has no I/O reactor**:
   - `seed/runtime/src/net.rs` sets TCP sockets `O_NONBLOCK`, yet on `EWOULDBLOCK` wraps per-socket `ppoll`/`poll` inside `sched::blocking`—acquiring `SHARED` twice, spawning **one replacement OS worker thread per waiting socket**, and polling task cancellation on a 20 ms quantum (`CANCEL_QUANTUM_NS`).
   - `effect/fs` (`prim/sys` inline syscalls) and `effect/file` (`platform.rs`) issue raw blocking syscalls directly on the fiber's worker thread without `blocking_enter`, stalling sibling fibers in the worker's local queue (and stalling the entire process when `CINCH_THREADS=1`).

At the same time, **hardwiring stdlib I/O to M:N green threads** (as Go's `netpoll` and GHC's `GHC.Event` MIO manager do) violates two core Cinch goals:
- **Zero overhead when green threads are irrelevant:** Sequential CLI tools (such as `cinch` itself), FFI libraries, pure `parMap` / GPU compute workloads, and 1:1 OS-thread or pinned `engine/runtime` state machines must pay **zero** reactor initialization, **zero** background threads, **zero** unnecessary `O_NONBLOCK` / `epoll_ctl` syscalls, and **zero** atomic reference counting (`cinch_mark_mt`).
- **Open, user-defined schedulers and I/O drivers in pure Cinch:** Application and engine authors must be able to implement custom schedulers (share-nothing single-core `io_uring` fiber executors, priority/QoS database schedulers, bounded 1:1 OS-thread pools, deterministic fault-injecting `engine/sim` schedulers) in safe Cinch without fracturing the ecosystem (`effect/fs`, `effect/file`, `effect/net`, `effect/stm`, `effect/channel`, `packages/postgres`, `packages/kafka-client`).

### Five Core Design Commitments

1. **Separate mechanism (`prim/fiber`) from policy (`effect/scheduler`):**
   Shrink `seed/runtime` from a monolithic hardcoded scheduler to ~200 lines of stack, guard-page, and fiber-local state switching (`switch.rs` + `Locals`), exposed to Cinch as linear one-shot stackful handles (`data %1 Fiber a` for single-thread non-atomic RC and `data %1 SharedFiber a` for cross-thread `Share` migration).
2. **One universal cross-scheduler wakeup contract (`scheduler/Waker`):**
   Generalize `park.rs` into an affine/shareable one-shot `Waker` so `MVar`, `STM`, `Channel`, `TaskState` cancellation, and kernel CQE/readiness reapers interoperate across *any* built-in or user-defined scheduler (avoiding OCaml 5's pre-Picos scheduler fragmentation), while keeping `withScope` / `joinAllOrCancel` structured-lifetime enforcement inside shared runtime/stdlib code.
3. **Operation-level `effect/io/driver` rather than `threadWaitRead(fd)`:**
   Abstract FS and network operations at the transfer boundary (`read-at`, `write-at`, `sync`, `receive`, `send`, `accept`, `connect`, plus `wait-ready` as an escape hatch for custom FDs). This allows completion backends (`io_uring`, `engine/sim`) and kernel-blocking backends (`Direct`, `OsThreads`) to execute in 1 native step instead of forcing fake readiness polling.
4. **Hybrid Readiness + Completion for M:N and Pinned-Core Fibers:**
   - *Sockets, pipes, FIFOs, TTYs/PTYs:* Optimistic direct `read`/`send` fast path; on `EAGAIN`, edge-triggered readiness (`EPOLLET` / `EV_CLEAR` or multishot `IORING_OP_POLL_ADD`) over a lock-free generational per-FD `PollDesc` (0 bytes of idle buffer RAM pinned; `< 1 µs` memory-safe cancellation).
   - *Regular filesystem & `fsync`:* Optimistic `preadv2(..., RWF_NOWAIT)` fast path on Linux (1 syscall, 0 ring traffic on page-cache hits); on `-EAGAIN` (true page-cache miss) or `fsync`/`openat`, completion via `io_uring` with RC-retained completion-slot buffer safety on early cancel (falling back cleanly to a lazy, bounded offloader pool on Darwin or container `seccomp` where `io_uring_setup` returns `-ENOSYS`/`-EPERM`).
5. **Two-speed zero-overhead dispatch:**
   - *Ambient `[IO]` fast path:* A cache-line-isolated read-mostly latch (`CINCH_RUNTIME_ACTIVE == 0`) keeps non-concurrent programs on direct inline `prim/sys` `syscall` instructions with zero TLS loads, zero indirect calls, `fast_sole` slab allocation, and non-atomic Perceus RC (`rc > 0`). In `LoweringWhole`, when no scheduler installation is reachable, `CINCH_RUNTIME_ACTIVE` folds to `0` and dead-code-eliminates all scheduler/reactor code.
   - *Lexical `#[capability]` specialization path:* Hot loops accepting `(io: driver/Driver) =>` monomorphize/devirtualize custom `io_uring` or `engine/sim` drivers directly into the caller.

---

## 2. Architecture Overview

```mermaid
flowchart TD
    subgraph App["Application & Ecosystem Libraries (Written Once)"]
        Libs["effect/fs, effect/file, effect/net, effect/process\neffect/stm, effect/channel, postgres, kafka-client"]
    end

    subgraph FastBypass["Two-Speed Dispatch Seam"]
        Latch{"CINCH_RUNTIME_ACTIVE == 0?\n(or static Direct capability)"}
    end

    subgraph DirectPath["Zero-Overhead Direct Path (Default)"]
        RawSys["Inline prim/sys syscalls & blocking sockets\n0 rings, 0 threads, non-atomic RC (rc > 0)"]
    end

    subgraph Pluggable["Active Runtime Pair (effect/scheduler + effect/io/driver)"]
        SchedCap["scheduler/Scheduler & LocalScheduler\n(Waker, park, spawn, sleep, yield, blocking)"]
        IoCap["driver/Driver\n(read-at, write-at, sync, receive, send, accept, connect, wait-ready)"]
    end

    subgraph Substrates["Built-In & User-Defined Implementations (Pure Cinch + Primitives)"]
        OS["1:1 OS Threads\n(kernel blocking + cancel eventfd/pipe)"]
        MN["M:N Work-Stealing Fibers\n(prim/fiber SharedFiber + designated-worker epoll/kqueue/io_uring)"]
        Pinned["Pinned Share-Nothing Single-Core\n(prim/fiber Fiber [!Share, non-atomic RC] + SINGLE_ISSUER io_uring/kqueue)"]
        Custom["Custom User Schedulers & Engine.Sim\n(QoS disk rings, priority fibers, deterministic fault-injection DST)"]
    end

    App --> Latch
    Latch -- "Yes (CLI / compiler / batch / FFI)" --> DirectPath
    Latch -- "No (inside scheduler/with or withScope)" --> Pluggable
    SchedCap --> OS
    SchedCap --> MN
    SchedCap --> Pinned
    SchedCap --> Custom
    IoCap --> OS
    IoCap --> MN
    IoCap --> Pinned
    IoCap --> Custom
```

---

## 3. `prim/fiber`: Linear Unscheduled Stackful Fibers

### 3.1 Motivation & Separation of Concerns

`seed/runtime/src/sched/fiber.rs` currently couples stack switching (`sched/switch.rs`) to one global work-stealing scheduler. Extracting the raw stackful context into `packages/stdlib/prim/fiber.cinch` (`import prim/fiber as fiber`) turns a paused call stack into an ordinary `%1` linear value with **no queues, threads, timers, or I/O policy** attached.

Two distinct linear types capture thread-migration legality at compile time:

| Type | `Share` Instance | Creation RC Action | Target Use Case |
| --- | --- | --- | --- |
| `opaque data %1 Fiber a` | **No (`!Share`)** | **None** — all captured heap blocks keep positive single-threaded Perceus counts (`rc > 0`) | Pinned single-core share-nothing schedulers (`engine/runtime`), cooperative single-thread loops, generators |
| `opaque data %1 SharedFiber a` | **Yes (`Share`)** | Runs `cinch_mark_mt` once over the entry closure's reachable `%many` subgraph (respecting `DeepUnique` bypasses) | Multi-threaded M:N work-stealing, priority, or actor schedulers |

### 3.2 Module Interface (`packages/stdlib/prim/fiber.cinch`)

```cinch
-- Implicitly module `prim/fiber`

import effect/dispose (Dispose)

export Yielder, Step (..), Fiber, SharedFiber
export make, make-shared, yield, step, step-shared, cancel-unwind

-- | Scoped capability handed to a fiber body allowing it to suspend back to
-- whoever invoked `step` / `step-shared`. Cannot escape its fiber stack.
opaque data Yielder (s: Region)

-- | Outcome of one deterministic execution slice on a fiber stack.
data %1 Step h a
  | Done: a -> Step h a
  | Yielded: h -> Step h a

-- | Thread-affine (`!Share`) linear stackful fiber.
opaque data %1 Fiber a

-- | Cross-thread migratable (`Share`) linear stackful fiber.
opaque data %1 SharedFiber a

instance Share a => Share (SharedFiber a)

-- | Construct an unstarted local fiber. No stack memory is mapped until the
-- first `step` call (lazy stack acquisition from the per-thread/global cache).
make: (forall (s: Region). Ref s (Yielder s) -> [IO] a) %1 -> [IO] Fiber a

-- | Construct an unstarted migratable fiber, marking shared captures atomic.
make-shared: (Share a) => (forall (s: Region). Ref s (Yielder s) -> [IO] a) %1 -> [IO] SharedFiber a

-- | Suspend the running fiber and return `Yielded` to its current `step` caller.
yield: Ref s (Yielder s) -> [IO] Unit

-- | Switch onto `f`'s stack and run until `f` either returns `Done x` (recycling
-- its stack immediately) or calls `yield` (returning `Yielded f'`).
step: Fiber a %1 -> [IO] Step Fiber a

-- | Switch onto a migratable fiber's stack on the current OS thread.
step-shared: SharedFiber a %1 -> [IO] Step SharedFiber a

-- | Force a suspended fiber to unwind its live frames (`using` / `Dispose`
-- cleanups and Perceus local drops) via cooperative `YIELD_ABORT` and recycle
-- its stack without running further user statements.
cancel-unwind: Fiber a %1 -> [IO] Unit
cancel-unwind-shared: SharedFiber a %1 -> [IO] Unit

instance Dispose (Fiber a) [IO]
  dispose f = cancel-unwind f

instance Dispose (SharedFiber a) [IO]
  dispose f = cancel-unwind-shared f
```

### 3.3 Runtime Invariants (`seed/runtime/src/fiber_prim.rs`)

1. **Zero-race stack exclusivity via `%1` linearity & post-switch handoff:**
   - For `Fiber a` (`!Share`), `%1` linearity guarantees a single unique owner on the creating OS thread; `step` consumes the handle before entering `switch::switch` and constructs `Yielded` *after* `switch::switch` returns to the resumer's stack frame.
   - For `SharedFiber a`, if a custom M:N scheduler parks a fiber and publishes a `Waker` *before* calling `yield`, another worker thread might signal that `Waker` while the fiber is still saving callee-saved registers in `switch::switch`. `step-shared` upholds `sched.rs`'s post-switch invariant by keeping the `SharedFiber` handle in the resuming worker's stack frame until `switch::switch` returns; the scheduler's `park` callback receives the linear `SharedFiber a %1` *after* the switch completes (or flips an atomic `IN_SWITCH -> PARKED` gate after `switch::switch` returns), making premature concurrent resumption on an active stack unrepresentable in safe Cinch.
2. **Fiber-local state exchange (`#[inline(never)]` migration law):**
   Every `step` / `yield` exchanges `Locals` (`CURRENT_TASK`, `arena::CURRENT`, `allocator::CURRENT`, `eval::TLS`, `effects::EFFECTS`, `effects::TRACE`, the active runtime `(Scheduler, Driver)` slot, and `stack::Zone` guard band) across an `#[inline(never)]` C-ABI boundary so LLVM never caches thread-local addresses across a migration.
3. **Compatibility with `#[direct]` effects:**
   Because `prim/fiber` preserves native C and Cinch stack frames in place across `yield`/`step`, suspending inside a `#[direct]` effect (`FsEffect`, `FileEffect`, `NetEffect`) is tail-resumptive from the Cinch evidence stack's perspective (`YIELD_NONE`), keeping live `%1` handles across I/O waits completely sound.
4. **Clean unwind on `Dispose` (`cancel-unwind`):**
   Dropping a suspended `%1` fiber sets an internal terminal-unwind flag on its `EffectState` (`YIELD_ABORT` targeting the fiber's root prompt) and resumes it one final time so every frame's `using` / `Dispose` handlers and Perceus local drops execute deterministically before the 8 MiB virtual stack returns to the stack pool.

---

## 4. `effect/scheduler`: Universal Wakeup & Structured Concurrency Seam

### 4.1 `Waker`: One-Shot Cross-Scheduler Token

To prevent library fragmentation across custom schedulers, `MVar`, `STM`, `Channel`, `TaskState`, and `Engine.Reactor` never reference `Fiber`, `SharedFiber`, or `std::thread::Thread`. They depend exclusively on `scheduler/Waker`:

```cinch
-- Implicitly module `effect/scheduler`

export Waker, ParkDecision (..), CancelMode (..), SleepOutcome (..)
export Scheduler (..), LocalScheduler (..)
export wake, park, yield, sleep, blocking
export with-scheduler, with-local-scheduler

-- | Thread-safe (`Share`), affine-friendly one-shot wakeup token.
-- Calling `wake` transitions the token `ARMED -> WOKEN` (or deposits a pre-wake
-- token `EMPTY -> WOKEN`) with `SeqCst` Dekker ordering; duplicate `wake` calls
-- are idempotent no-ops.
opaque data Waker
instance Share Waker

data ParkDecision
  | CommitPark
  | AbortPark

data CancelMode
  | Cancellable
  | Uninterruptible

data SleepOutcome
  | Completed
  | Cancelled

#[capability]
data Scheduler = {
  -- | Create a `Waker` for the calling context and invoke `register`.
  -- If `register` returns `CommitPark`, suspend until `wake` is called on that
  -- `Waker` (or immediately return if `wake` already fired during `register`).
  park-if:  (Waker -> [IO] ParkDecision) -> [IO] Unit,

  -- | Spawn a cross-thread migratable task into the current structured scope.
  spawn-raw: (Unit -> [IO] I64) %1 -> TaskControl -> [IO] Unit,

  -- | Suspend for `ns` monotonic nanoseconds, waking early if `mode == Cancellable`
  -- and the current task's cancellation flag is requested.
  sleep-ns: U64 -> CancelMode -> [IO] SleepOutcome,

  -- | Cooperatively yield execution to ready peers on this scheduler.
  yield-now: [IO] Unit,

  -- | Bracket an opaque OS-blocking foreign call (e.g., `getaddrinfo`, C FFI).
  -- M:N schedulers expand worker allowance or offload; 1:1 and Direct call `body`.
  run-blocking: forall a. (Unit -> [IO] a) -> [IO] a,
}

-- | Optional extension capability exposed only by single-thread / pinned-core
-- schedulers where tasks never migrate across OS threads.
#[capability]
data LocalScheduler (r: Region) = {
  base: Scheduler,
  -- | Spawn a non-migrating local task WITHOUT requiring `Share` or `cinch_mark_mt`!
  spawn-local-raw: (Unit -> [IO] I64) %1 -> TaskControl -> [IO] Unit,
}
```

#### Low-Level `Waker` Layout (`#[repr(C)]`, Zero Heap Allocation on Uncontended Paths)

A `Waker` is a counted `Share` block (or immortal stack-pinned frame record during synchronous `park-if` when unescaped) with three words:

| Offset | Field | Type | Role |
| --- | --- | --- | --- |
| `+0` | `state` | `AtomicU64` | `0 = EMPTY`, `1 = ARMED`, `2 = WOKEN` (+ reference/epoch bits) |
| `+8` | `wake_fn` | `extern "C" fn(u64)` | Scheduler-supplied wake callback (e.g., enqueue `SharedFiber`, `futex_wake`, `CoreMesh` SPSC push + `eventfd` ring) |
| `+16` | `wake_ctx` | `u64` | Opaque scheduler context word (e.g., fiber slot pointer or `(core_id, slab_idx)`) |

```mermaid
stateDiagram-v2
    [*] --> EMPTY: park-if creates Waker
    EMPTY --> WOKEN: wake() fires during register() (pre-wake token saved)
    EMPTY --> ARMED: register() returns CommitPark & context switches out
    WOKEN --> [*]: park-if sees WOKEN, consumes token without suspending
    ARMED --> WOKEN: wake() wins CAS(ARMED -> WOKEN) & invokes wake_fn(wake_ctx)
```

### 4.2 Keeping `withScope` & Cancellation Sound Across Arbitrary Custom Schedulers

Compiler-checked structured concurrency (`withScope`, `spawn`, `joinAllOrCancel`, `pollCancel` — amendments D74–D81) **must never depend on trusting a user scheduler for memory or lifetime safety**:

1. **`Scope` state machine stays runtime/stdlib-owned:**
   `withScope` allocates the structured `Scope` record, tracks child `TaskControl` nodes, enforces the first-`Err`-cancels-siblings rule, and awaits every child's completion barrier via `scheduler.park-if` before `withScope` can return—preventing `r: Region` borrow escape even if a custom scheduler drops or reorders tasks (`Dispose` on a dropped `SharedFiber` runs `cancel-unwind` and signals the child's completion barrier).
2. **Instant `< 1 µs` cancellation wakeup:**
   `TaskControl` stores the task's active `Waker` (plus `CancelHooks` in `seed/runtime/src/task.rs`). When a sibling fails or a scope closes, `request_cancel` sets `cancel = true` (`SeqCst`) and immediately fires `wake` on the task's active `Waker` + registered `CancelHook`s. Every cancellable I/O wait wakes in `< 1 µs` without `net.rs`'s legacy 20 ms `CANCEL_QUANTUM_NS` polling timer.

---

## 5. `effect/io/driver`: Operation-Level FS & Network Contract

### 5.1 Why Operation-Level Verbs Beat Readiness-Only `waitReadable(fd)`

A GHC-style readiness-only interface (`waitReadable: Fd -> [IO] Unit`) forces **every** backend into `O_NONBLOCK` + multiple syscalls, cannot express `io_uring` completion (`IORING_OP_READ`, `IORING_OP_RECV` with provided buffer rings, `IORING_OP_SEND_ZC`, `IORING_OP_FSYNC`), and fails outright on regular disk files (where `epoll_ctl` returns `EPERM` and `poll` unconditionally reports ready even on cold NVMe/NFS misses).

Instead, `packages/stdlib/effect/io/driver.cinch` (`import effect/io/driver as driver`) defines **slice-oriented transfer operations** over caller-supplied buffers (`Mut Bytes` / raw DMA `ByteSpan`) plus a `wait-ready` escape hatch for custom FDs:

```cinch
-- Implicitly module `effect/io/driver`

import data/path (Path)
import engine/types (ByteSpan, Fd, TimeNs)
import effect/fs as fs
import effect/net as net
import effect/scheduler (CancelMode)

export Direction (..), Deadline (..), OpenFlags (..), Driver (..)
export direct, kernel-blocking, from-reactor, with-driver

data Direction
  | Readable
  | Writable

data Deadline
  | Unbounded
  | At TimeNs

#[repr(value)]
data OpenFlags = { bits: U32 }

#[capability]
data Driver = {
  -- 1. Filesystem & block operations (caller-supplied buffer slices: zero forced heap copy)
  open:         Path -> OpenFlags -> U32 -> [IO] Result fs/Error Fd,
  read-at:      Fd -> ByteSpan -> U64 -> Deadline -> CancelMode -> [IO] Result fs/Error U64,
  read-stream:  Fd -> ByteSpan -> Deadline -> CancelMode -> [IO] Result fs/Error U64,
  write-at:     Fd -> ByteSpan -> U64 -> Deadline -> CancelMode -> [IO] Result fs/Error U64,
  write-stream: Fd -> ByteSpan -> Deadline -> CancelMode -> [IO] Result fs/Error U64,
  sync:         Fd -> Bool -> [IO] Result fs/Error Unit,       -- True = datasync, False = full fsync
  truncate:     Fd -> U64 -> [IO] Result fs/Error Unit,
  close-fs:     Fd -> [IO] Result fs/Error Unit,

  -- 2. Network stream & datagram operations
  connect:      Bytes -> U16 -> Deadline -> CancelMode -> [IO] Result net/Error Fd,
  listen:       Bytes -> U16 -> U32 -> [IO] Result net/Error Fd,
  accept:       Fd -> Deadline -> CancelMode -> [IO] Result net/Error Fd,
  receive:      Fd -> ByteSpan -> Deadline -> CancelMode -> [IO] Result net/Error U64,
  send:         Fd -> ByteSpan -> Deadline -> CancelMode -> [IO] Result net/Error U64,
  close-net:    Fd -> [IO] Result net/Error Unit,

  -- 3. Escape hatch for custom pollable descriptors (pipes, FIFOs, PTYs, inotify, C FFI sockets)
  wait-ready:   Fd -> Direction -> Deadline -> CancelMode -> [IO] Result net/Error Unit,
}
```

Higher-level allocating convenience APIs (`effect/fs/read`, `effect/file/read`, `effect/net/read`) simply allocate or slice a `Bytes` buffer and delegate to `driver/Driver`. Zero-allocation callers (`store/wal/engine`, `net/http`, `packages/postgres` wire framing) pass reusable `Mut Bytes` / `DmaPool` `ByteSpan`s directly with **zero per-call buffer allocations**.

---

## 6. Two-Speed Dispatch: Strictly Zero Overhead When Concurrency Is Unused

### 6.1 The `CINCH_RUNTIME_ACTIVE` Fast-Path Bypass

To ensure sequential binaries (e.g., `cinch` compiling 300 modules, CLI utilities, pure data-parallel `parMap` jobs, and standalone FFI libraries) pay **zero** overhead:

1. **Startup state (`Direct` mode):**
   `seed/runtime` exports a 128-byte cache-line-aligned global byte:
   ```rust
   #[repr(align(128))]
   pub struct RuntimeLatch(pub AtomicU8);
   #[unsafe(no_mangle)]
   pub static CINCH_RUNTIME_ACTIVE: RuntimeLatch = RuntimeLatch(AtomicU8::new(0));
   ```
   While `CINCH_RUNTIME_ACTIVE == 0`:
   - No `io_uring`, `epoll`, `kqueue`, `eventfd`, or background thread exists.
   - `small::fast_sole` single-threaded slab allocation remains active and all Perceus reference counts remain non-atomic (`rc > 0`).
   - In `packages/stdlib/effect/fs.cinch`, `fs/read` loads `CINCH_RUNTIME_ACTIVE` (`Relaxed` 1-byte load permanently hot in L1D Shared state, ~1 cycle, 100% predicted not-taken) and executes the existing inline `prim/sys` `syscall` instruction directly—no TLS lookup, no closure call, no `Driver` vtable indirection.
   - In `seed/runtime/src/net.rs`, socket waits execute `sys::tcp_wait` (`ppoll`) directly **without** `sched::blocking` (eliminating two `SHARED` mutex acquisitions per `EWOULDBLOCK` compared to today).
2. **Whole-program compile-time elimination (`LoweringWhole`):**
   During `LoweringWhole` (release builds and `--scheduler=direct`), if neither `scheduler/with-runtime` nor `b.withScope` appears in the reachable call graph, the compiler rewrites reads of `CINCH_RUNTIME_ACTIVE` to constant `0`, allowing dead-branch elimination and LTO to strip the entire fiber scheduler and I/O reactor from the binary.
3. **Scoped activation (`scheduler/with-runtime` & default `withScope`):**
   - Calling `scheduler/with-runtime sched drv body` sets `CINCH_RUNTIME_ACTIVE = 1` and installs `(sched, drv)` into the current fiber/thread's `Locals` for the dynamic extent of `body` (restoring the previous pair on exit).
   - If a program calls `withScope` while no custom runtime is installed in `Locals`, `withScope` lazily initializes and installs the stdlib default M:N work-stealing runtime (`scheduler/work-stealing` + `driver/reactor`).
   - Different OS threads or subtrees in the **same binary** can install distinct `(Scheduler, Driver)` pairs (for example, cores `0..3` running pinned single-core `io_uring` local fibers while an admin HTTP port or background plugin runs on 1:1 OS threads).

### 6.2 Explicit `#[capability]` Specialization for Hot Loops

Every ambient `[IO]` operation in `effect/fs`, `effect/file`, and `effect/net` is factored over an explicit capability entry point (`fs/read-with`, `file/read-into-with`, `net/receive-with : (drv: driver/Driver) => ...`). Callers that bind `with (drv = my-custom-uring-driver)` lexically allow Cinch's polyvariant specializer (within `LoweringScope` rules) to inline `my-custom-uring-driver`'s fields directly into the loop with **zero indirect vtable calls**.

---

## 7. Built-In Backends & Readiness vs. Completion Mechanics

All four built-in backends implement `(scheduler/Scheduler, driver/Driver)` and are exposed as composable building blocks for user-defined schedulers.

### 7.1 Backend Matrix

| Backend Pair | Tasks & Perceus RC | Socket / Pipe / PTY Strategy | Regular Disk / `fsync` Strategy | Extra Threads Spawned |
| --- | --- | --- | --- | --- |
| **`Direct`** *(default before `withScope`)* | Single thread, non-atomic RC (`rc > 0`), `fast_sole` heap | Direct `read`/`send` + `ppoll` on `EAGAIN` (0 `SHARED` locks) | Inline `prim/sys` `openat`/`read`/`write`/`fsync` | **0** |
| **`OsThreads`** *(`scheduler/os-threads` + `driver/kernel-blocking`)* | 1:1 OS threads (`Share`, atomic RC on crossed closures) | Kernel blocking (or `ppoll([fd, cancel_efd], timeout)` when `Cancellable`) | Direct kernel-scheduled `pread`/`pwrite`/`fsync` (0 userspace reactor) | 1 per active task (or bounded pool) |
| **`WorkStealingFibers`** *(`scheduler/work-stealing` + `driver/reactor`)* | M:N `SharedFiber` over `CINCH_THREADS` workers (`Share`, atomic RC on crossed closures) | Optimistic `read`/`send` -> on `EAGAIN`, lock-free per-FD `PollDesc` (`EPOLLET` / `EV_CLEAR`) | Linux: `preadv2(RWF_NOWAIT)` -> on `-EAGAIN` / `fsync`, `io_uring` completion.<br>Darwin / seccomp: lazy bounded FS pool (`4..16` threads) | **0** on Linux `io_uring`; lazy `<= 16` pool on Darwin/seccomp |
| **`PinnedLocal`** *(`scheduler/pinned-local` + `driver/local-reactor`)* | 1 pinned core (`engine_thread.rs`) running `fiber/Fiber` (**`!Share`, non-atomic RC!**) | Core-local `Engine.Reactor` (`SINGLE_ISSUER` `io_uring` multishot / `POLL_ADD`, or `kqueue` `EV_CLEAR`) | Core-local `SINGLE_ISSUER` `io_uring` (`READ`/`WRITE`/`FSYNC`) or `F_NOCACHE` + offloader | **0** beyond pinned shard cores |

### 7.2 Lock-Free Generational `PollDesc` for Readiness (`EPOLLET` / `EV_CLEAR`)

For stream/datagram sockets, pipes, FIFOs, and PTYs under `driver/reactor`, **edge-triggered readiness** beats both GHC's `EPOLLONESHOT` and naive per-fiber `IORING_OP_RECV`:
- **Zero steady-state `epoll_ctl` / `kevent` syscalls:** Each pollable `Fd` is registered with `epoll_ctl(EPOLL_CTL_ADD, EPOLLET | EPOLLIN | EPOLLOUT | EPOLLRDHUP)` (Linux) or `kevent(EV_ADD | EV_CLEAR)` (Darwin) **at most once** (lazily on its first `EAGAIN`).
- **Zero idle buffer memory:** 100,000 parked `net/read` fibers pin **0 bytes** of kernel receive buffers (whereas pre-posting 16 KiB buffers per fiber to `IORING_OP_RECV` pins 1.6 GiB of RAM while idle).
- **Generational ABA protection on `close`:** A segmented FD table (`PagedFdTable`, 1024 descriptors per lazily allocated page) stores one cache-friendly 32-byte `PollDesc` per `fd`:
  - `gen: AtomicU32` — bumped whenever `close-net` / `close-fs` closes `fd`, invalidating stale events for recycled descriptor numbers.
  - `read_slot: AtomicU64` and `write_slot: AtomicU64` — encoding `EMPTY (0)`, `READY (1)`, or a tagged pointer to the parked `Waker`.
- **Wait protocol (no lost edges):**
  1. Attempt `sys::read(fd, span)` directly. If `n >= 0`, return `Ok n` (1 syscall).
  2. On `EAGAIN`: ensure `fd` is registered once, clear `READY -> EMPTY` before/across retry, and `CAS(EMPTY -> WAKER_PTR)` inside `scheduler.park-if`:
     - If `read_slot` is already `READY` (an `EPOLLIN` edge arrived between `sys::read` and `CAS`), `park-if` returns `AbortPark` and retries `sys::read` immediately without context-switching.
     - Otherwise `park-if` returns `CommitPark` and switches the fiber out.
  3. When the poller reaps `EPOLLIN` / `EVFILT_READ`, it atomically swaps `read_slot` to `READY`; if the previous value was `WAKER_PTR`, it calls `wake`.
  4. On timeout or `TaskState` cancellation, the woken fiber `CAS`es its `WAKER_PTR` back to `EMPTY` (leaving `READY` intact if an edge raced) and returns `Err TimedOut` / `Err Cancelled` immediately.

### 7.3 Filesystem `RWF_NOWAIT` + `io_uring` Completion & Cancel-Safe Buffer Ownership

Regular disk files cannot use `epoll`/`kqueue`. `driver/reactor` executes regular file reads/writes/syncs through a three-tier pipeline:

1. **Tier 1 — Inline non-blocking page-cache probe (Linux 4.14+):**
   For `read-at` / `read-stream`, issue `preadv2(fd, &iov, 1, offset, RWF_NOWAIT)`.
   - **Page-cache hit (common case):** Kernel copies directly into `span` and returns `n >= 0` in **1 syscall** with zero `io_uring` ring touch and zero fiber switch.
   - **Page-cache miss (`-EAGAIN`):** Proceed to Tier 2. (If the filesystem returns `-EOPNOTSUPP` or `-EINVAL`, fall through directly to Tier 2/3.)
2. **Tier 2 — Scheduler `io_uring` completion (Linux 5.6+):**
   Submit `IORING_OP_READ` / `IORING_OP_WRITE` / `IORING_OP_FSYNC` / `IORING_OP_OPENAT` via the scheduler's lock-free MPSC submission ring into a scheduler-owned `io_uring` whose `ring_fd` is registered in `epoll`.
3. **Tier 3 — Bounded Async-FS Offloader Pool (Darwin & container `seccomp` fallback):**
   On macOS or locked-down Linux containers where `io_uring_setup` returns `-ENOSYS` or `-EPERM`, enqueue the blocking syscall onto a lazy, bounded pool (`min(16, max(4, cpus))` daemon threads that exit after 10 s idle) which executes the call and signals `Waker`. Unlike `sched::blocking`, a burst of 5,000 cold file reads never spawns 5,000 OS threads.

> [!CAUTION]
> **DMA / Kernel Buffer Lifetime Invariant Under Early Cancellation (`io_uring` & Offloader Pool)**
> Once an `io_uring` SQE (`IORING_OP_READ` / `IORING_OP_WRITE`) or offloader job holds a raw memory address `buf_addr`, **the kernel may write to or read from `buf_addr` until the CQE actually retires**, even after `IORING_OP_ASYNC_CANCEL` is submitted! If a cancelled fiber unwinds its stack or Perceus-frees a `Bytes` block into `small.rs` while the SQE is still in flight, kernel DMA corrupts live Cinch heap slabs.

**Mandatory Completion-Slot Buffer Protocol:**
- Stack-allocated buffers and unretained borrowed `ByteSpan`s **must never** be passed directly to an asynchronous completion SQE if the wait can return before CQE retirement (`CancelMode == Cancellable` or `Deadline == At _`).
- Instead, every in-flight completion slot (`UringSlot`, indexed by `cqe.user_data` with 24-bit generation tag) **takes ownership of a backing buffer reference** before SQE submission:
  - Either a dedicated refcounted `Bytes` block marked atomic (`cinch_mark_mt` + `cinch_dup` held by `UringSlot`), or a leased `Engine.Mem.DmaPool` `BufId`.

```mermaid
stateDiagram-v2
    [*] --> IN_FLIGHT: Retain buffer (+1 atomic RC / BufId lease) & submit SQE
    IN_FLIGHT --> COMPLETED: CQE arrives while fiber waiting -> copy/hand Bytes to fiber & wake()
    IN_FLIGHT --> DETACHED: Fiber cancelled or timed out -> clear Waker, queue ASYNC_CANCEL, fiber returns Err immediately
    DETACHED --> RETIRED: Late CQE arrives (ok, -ECANCELED, or partial) -> UringSlot drops +1 RC / recycles BufId
    COMPLETED --> [*]
    RETIRED --> [*]
```

### 7.4 Designated Idle-Worker Poller in `sched/fiber.rs` (Zero Dedicated Poller Thread)

Instead of GHC MIO's dedicated I/O manager OS thread (which incurs an extra OS thread switch on every I/O wakeup and violates `CINCH_THREADS=1`):

1. **Zero-cost gate when no I/O is pending:** `IO_WAITERS: AtomicUsize` tracks parked readiness + `io_uring` waiters. When `IO_WAITERS == 0`, `worker()` and `help()` execute identically to today (`IDLE` `Condvar`).
2. **Zero-syscall opportunistic reap every 61 ticks:** In `next_lockfree` (`GLOBAL_CHECK_INTERVAL = 61`), if `IO_WAITERS > 0`:
   - On Linux `io_uring`, checking for completed disk ops is a **single userspace `Acquire` load (`*cq_head != *cq_tail`)** on the `mmap`ped CQ ring—zero syscalls when empty!
   - Non-blocking `try_poll(0)` reaps ready events if no designated poller is currently active.
3. **Designated idle poller & `runnext` L1 handoff:**
   When a `worker()` or `help()` thread finds all run queues empty and `IO_WAITERS > 0`, it attempts `POLLER_CLAIMED.compare_exchange(false, true, AcqRel, Acquire)`:
   - **Winner (at most 1 thread):** Sleeps directly in `epoll_pwait` / `kevent` (clamped to the earliest `shared.timers` deadline, monitoring an `eventfd` / `EVFILT_USER` bell tripped by `Shared::rouse` whenever external CPU work or an earlier timer arrives). Upon waking with $N \ge 1$ ready `Waker`s, it releases `POLLER_CLAIMED`, places the **first** woken fiber straight into its own `WorkerSlot::runnext` (hot L1 cache, zero `futex_wake`), batch-pushes the remaining $N - 1$ fibers, and calls `rouse()`.
   - **Losers:** Sleep on `IDLE` `Condvar` as today.

---

## 8. Worked Examples in Draft 0.3 Cinch

### 8.1 Custom Single-Core Share-Nothing `io_uring` Fiber Scheduler (`!Share`, Non-Atomic RC)

Because `prim/fiber/Fiber` does not require `Share`, a user or library can write a Glommio/Seastar-style single-core scheduler in pure Cinch over `engine/reactor/linux` where **concurrent tasks share single-threaded Perceus reference counts (`rc > 0`) and local mutable arenas with zero locks**:

```cinch
import data/mutable/deque as deque
import data/mutable/slab as slab
import effect/io/driver as driver
import effect/scheduler as scheduler
import engine/reactor/linux as uring
import engine/types (Completion, Fd, IoToken)
import prim/fiber as fiber

data LocalLoop = {
  reactor: uring/Reactor,
  ready:   deque/Deque (fiber/Fiber Unit),
  parked:  slab/Slab (fiber/Fiber Unit),
}

run-pinned-core: [IO] Unit -> [IO] Unit
run-pinned-core entry = do
  using rx <- uring/new 1024
  loop-state <- make-loop-state rx
  let
    sched = build-local-scheduler loop-state
    drv   = build-uring-driver loop-state
  scheduler/with-local-scheduler sched drv $ do
    spawn-local entry
    drive-until-idle loop-state

drive-until-idle: LocalLoop -> [IO] Unit
drive-until-idle st = do
  case deque/pop-front st.ready of
    Some f -> do
      outcome <- fiber/step f
      case step of
        fiber/Done ()    -> drive-until-idle st
        fiber/Yielded f' -> do
          park-current-slot st f'
          drive-until-idle st
    None ->
      if slab/is-empty st.parked then pure ()
      else do
        -- Submit queued SQEs and reap CQEs in 1 `io_uring_enter` syscall
        count <- uring/tick st.reactor cqe-scratch 256 wait-ns
        wake-completed-fibers st cqe-scratch count
        drive-until-idle st
```

### 8.2 Deterministic Fault-Injecting Simulation (`engine/sim`) of Unmodified Application Code

Because `effect/fs`, `effect/file`, `effect/net`, and `effect/stm` talk solely to `(scheduler/Scheduler, driver/Driver)`, an application handler using HTTP, Postgres, or WAL group-commit runs **unmodified** inside `engine/sim` with deterministic seed-controlled task interleaving, packet drops, and torn disk sectors:

```cinch
#[test]
replicates-under-packet-loss-and-torn-wal-write: [IO] Unit
replicates-under-packet-loss-and-torn-wal-write = do
  world <- sim/new-world { seed = 0xC14C_2026, packet-drop-ppm = 5000, torn-sector = True }
  let (sim-sched, sim-drv) = sim/runtime-of world
  scheduler/with-runtime sim-sched sim-drv $ do
    -- Runs identical `effect/net`, `effect/file`, `withScope`, and `effect/stm` code!
    result <- run-consensus-cluster 3
    assert-eq result (Ok Committed)
```

---

## 9. Formal Verification (`machine` Kernels & Mutation Proofs)

Per Cinch's formal-verification invariant (**single source of truth**: sans-I/O protocol logic lives in executable kernel modules wired into both the shipped runtime/stdlib and `machine` / `by bv_decide` proofs, verified uncapped under `CINCH_MODEL_FAIL_ON_CAPPED=1` on both Seed and Stage 3):

1. **`effect/scheduler/kernel.cinch` (`Waker` & `PollDesc` Dekker Kernel):**
   - Bit-packed 64-bit `PollSlot` (`[24-bit fd_gen | 2-bit tag (EMPTY/READY/WAITING) | 38-bit waker_idx]`) with `Represent` round-trip laws discharged `by bv_decide`.
   - `machine PollDescSpec` proving:
     - **No lost wakeups:** If a kernel edge (`on-kernel-ready`) races with `try-park` in any interleaving, either `try-park` returns `AbortPark` (caller retries `read` immediately) or `wake` is dispatched exactly once.
     - **Generation safety on FD reuse:** An event carrying `gen < current_gen` never wakes a fiber parked on a newly opened descriptor sharing the same integer `fd`.
     - **Negative mutation test:** Dropping the clear-before-retry or stale-generation guard fails `cinch check` under `CINCH_MODEL_FAIL_ON_CAPPED=1`.
2. **`effect/io/uring-slot/kernel.cinch` (`UringSlot` Buffer-Lifetime Kernel):**
   - Executable state machine governing `(slot_state, has_waker, rc_retained, cqe_retired)`.
   - Safety invariant proved exhaustively across normal completion, timeout, early task cancellation, and late `-ECANCELED` / partial-transfer CQEs: **`rc_retained` never transitions to `False` while `cqe_retired == False`** (ruling out DMA use-after-free by construction).
3. **`sched/poller` Liveness Invariant:**
   - Proves that whenever `io_waiters > 0` and all workers go idle, `poller_claimed` is held by at least one sleeping poller or a runnable fiber is already queued (no "all workers asleep on `IDLE` Condvar while FDs wait in `epoll`/`kqueue`").

---

## 10. Compiler Architecture, Layout Hygiene, and Implementation Slices

All compiler and stdlib changes uphold `tooling/check-compiler-layout.sh` and `design/compiler-soa-architecture.md`:
- **L2 contract purity:** Any new builtin/IR tags (`CINCH_RUNTIME_ACTIVE` constant-folding metadata in `LoweringWhole`) live strictly in `*.Syntax` / `*.Types` modules without pulling solver or codegen dependencies into L2 contracts.
- **Respect `LoweringScope`:** Constant-folding `CINCH_RUNTIME_ACTIVE == 0` when no runtime/scope entry point is reachable runs **only** in `LoweringWhole`; `LoweringLocal` and `LoweringModule` preserve the 1-byte load so incremental per-module `.o` caches remain valid when downstream modules install a custom scheduler.
- **Zero-`Nat` hot paths:** Every index, byte count, offset, deadline, and generation counter in `prim/fiber`, `effect/scheduler`, `effect/io/driver`, `PollDesc`, and `UringSlot` uses fixed-width `U8`/`U16`/`U32`/`U64`/`I32`/`I64`.

### Ordered Implementation Slices

Every slice must land with full self-hosted parity (`compiler/` + minimal `seed/` bootstrap and runtime support), corpus tests under `seed/tests/cinch/<suite>/<case>.cinch` routed through `common::source_frontend`, and a verified Stage 3 fixed point (`tooling/module-build.sh --fixpoint` / `tooling/bootstrap.sh check`).

| Slice | Scope (`compiler/` + `packages/stdlib/` + `seed/runtime/`) | Verification Gates |
| --- | --- | --- |
| **Slice 1: `scheduler/Waker` & Two-Speed Runtime Latch** | Extract `Waker` (`EMPTY/ARMED/WOKEN` Dekker kernel in `effect/scheduler/kernel.cinch` + `park.rs` generalization), `CINCH_RUNTIME_ACTIVE` cache-line latch, fiber-local `(Scheduler, Driver)` slot in `Locals`, and `withScope` delegation to active `Scheduler`; port `MVar`, `STM`, `Channel`, and `TaskState` cancel wakeup onto `Waker` | `CINCH_MODEL_FAIL_ON_CAPPED=1` uncapped `Waker` `machine` proof + negative mutation test; 0-instruction regression check on `effect/fs` when `CINCH_RUNTIME_ACTIVE == 0`; existing `coopsched` / `sched` / `stm` / `channel` suites on Seed & Stage 3 |
| **Slice 2: `prim/fiber` (`%1 Fiber` & `%1 SharedFiber`)** | Expose `prim/fiber` (`make`, `make-shared`, `yield`, `step`, `step-shared`, `cancel-unwind`, `Dispose`) over `switch.rs` + `Locals`; verify `!Share` `Fiber` skips `cinch_mark_mt` (`rc > 0` preserved) and `Dispose` unwinds `using` + Perceus locals cleanly | `CINCH_RC_DEBUG=1 CINCH_LEAK_CHECK=1` tests for completed, yielded, and abandoned (`Dispose`) fibers; `cinch_engine_thread_atomic_rc_count == 0` assertion on `Fiber`; compile-fail test rejecting `Fiber` capture across `spawn` |
| **Slice 3: `effect/io/driver` + `Direct` & `OsThreads` Backends** | Define `effect/io/driver/Driver`; wire `driver/direct` (eliminating `SHARED` locks on single-threaded `net.rs` waits) and `scheduler/os-threads` + `driver/kernel-blocking` (per-thread lazy `eventfd` / self-pipe cancel interrupt in `ppoll`, retiring `CANCEL_QUANTUM_NS` for 1:1 threads); re-layer `effect/fs`, `effect/file`, `effect/net`, and `effect/process` pipes | `< 1 ms` cancellation latency test on blocked TCP & pipe reads under `OsThreads`; single-thread FS/Net microbenchmark verifying `0` reactor FDs opened (`/proc/self/fd` / `lsof` count unchanged) and `0` atomic RC ops |
| **Slice 4: `driver/reactor` Readiness (`PollDesc`) & Designated Worker Poller** | Implement `PollDesc` (`effect/scheduler/kernel.cinch` `machine` proof + `EPOLLET` on Linux / `EV_CLEAR` on Darwin), integrate designated idle-worker poller + `WorkerSlot::runnext` handoff into `sched/fiber.rs` (including `CINCH_THREADS=1`), and retire `sched::blocking` thread-per-socket spawning in `net.rs` | Uncapped `PollDesc` `machine` proof; 10,000 concurrent parked TCP sockets test asserting `threads_started <= CINCH_THREADS` (vs. 10,000 threads previously), `0` idle recv-buffer allocations, and `< 1 ms` sibling-failure cancellation |
| **Slice 5: Async Filesystem (`RWF_NOWAIT` + `io_uring` + Bounded Fallback Pool)** | Add `preadv2(..., RWF_NOWAIT)` fast path on Linux, `UringSlot` cancel-safe buffer-ownership kernel (`machine` proof) + scheduler `io_uring` ring (`ring_fd` registered in `epoll`, userspace `*cq_head != *cq_tail` 61-tick check), and lazy bounded FS offloader pool (`4..16` threads) for Darwin & Linux `seccomp` fallback | Uncapped `UringSlot` `machine` proof; `CINCH_RC_DEBUG=1 CINCH_LEAK_CHECK=1` fuzz test cancelling fibers mid-`io_uring` read/write/fsync; container `seccomp` (`ENOSYS`/`EPERM`) fallback test; `CINCH_THREADS=1` non-stalling concurrent disk + timer test |
| **Slice 6: Pure-Cinch Custom Schedulers (`PinnedLocal` & `engine/sim` Adapter) + `LoweringWhole` DCE** | Ship `engine/scheduler/local` (`!Share` `Fiber` over `Engine.Reactor` `SINGLE_ISSUER` `io_uring`/`kqueue` + `CoreMesh` cross-core `Waker`), `engine/sim` `(Scheduler, Driver)` adapter running real `effect/{fs,file,net,stm}` code deterministically, and `LoweringWhole` constant-folding of `CINCH_RUNTIME_ACTIVE == 0` when no runtime/scope is reachable | End-to-end DST fault-injection test over unmodified `effect/net` + `effect/file` code; `PinnedLocal` HTTP + disk test asserting `0` atomic RC ops; `cinch emit-ir` in `LoweringWhole` confirming complete DCE of scheduler/reactor symbols on sequential CLI binaries; full Stage 3 fixed point |
