# Allocators and heap customization

Every compiled Cinch executable allocates memory through a single accounting wrapper (`Counting`) around the active global allocator. This layer tracks cumulative and live bytes, enforces a hard live-heap cap, reports leaks on exit, and supports reference-count debugging.

[Ownership and reclamation](10-ownership-and-memory.md) explains how values are moved, borrowed, and freed; this chapter explains where heap storage comes from, how to replace global or scoped allocators, and how to observe and bound memory use at runtime.

# Current runtime architecture

By default, Cinch pairs a per-thread slab allocator for small blocks with the operating system's allocator, and wraps both in lightweight runtime accounting.

| Aspect | Behaviour |
| --- | --- |
| Backing allocator | The `Counting` wrapper delegates to the active global heap: by default, a per-thread small-object slab allocator (`<= 256` bytes) backed by the OS allocator, or a program-selected `#[global-heap]` `Heap` binding. |
| Accounting | Always active with minimal overhead: tracks cumulative blocks and bytes, live bytes, peak live bytes, and Cinch value blocks separately from runtime-internal allocations (single-layer accounting on backing chunks/slabs with `AtomicUsize` counters for 32-bit hardware portability). |
| Reclamation | Automatic Perceus reference counting with in-place reuse (`#[in-place]`), inserted by the compiler during code generation and guarded against cross-depth reuse when scoped heaps are active. |
| Default limits | **8 GiB** live heap cap (`CINCH_HEAP_LIMIT`) and **1 GiB** program thread stack reservation (`CINCH_STACK_SIZE`). |
| Custom and scoped allocators | Composable `Heap` values in `mem/heap` (and `mem/slab`), destination-typed `In (r: Region) a` + `place`, rank-2 `Handle r` and struct-storable `Instance`, and sealed `meta/attr` Datalog tables (`#[global-heap]`, `#[no-alloc]`, `#[allow-alloc]`, `#[in-place]`, `#[heap-promote Allow\|Warn\|Deny]`). |

# Environment variables

Any **compiled Cinch executable** reads the five runtime variables below at startup (the `cinch` compiler CLI itself ignores them):

| Variable | Accepted format | Default | Effect |
| --- | --- | --- | --- |
| `CINCH_HEAP_LIMIT` | `<digits>[K\|M\|G]` (binary multiples) or `0` | `8G` (8 GiB) | Caps live bytes. `0` disables the cap; unparsable values fall back to `8G`. Exceeding the cap prints `cinch: exhausted: heap (...)` and exits **73**. |
| `CINCH_STACK_SIZE` | `<digits>[K\|M\|G]` (binary multiples) | `1G` (1 GiB) | Reserves stack for the program thread. Values below `256K` clamp up to `256K`; `0` or unparsable values keep `1G`. Overflowing into the guard band exits **73**. |
| `CINCH_ALLOC_STATS` | Exact byte `1` | off | Registers an `atexit` handler that writes one `cinch-alloc: ...` summary line to stderr. |
| `CINCH_LEAK_CHECK` | Exact byte `1` | off | After `main` returns, writes `cinch-leak: ...` to stderr and exits **74** if any mortal value blocks remain live. |
| `CINCH_RC_DEBUG` | Exact byte `1` | off | Poisons (`0xDD`) and quarantines freed blocks instead of returning them to the allocator, and checks block headers on every retain and release. |

Boolean switches require the exact value `1`; strings such as `true` or `on` have no effect.

The **compiler** reads two additional variables when building an executable:

- `CINCH_RECLAIM=0` (or the CLI flag `--no-reclaim`) skips emitting `cinch_dup` and `cinch_drop` calls during code generation so every allocation stays live until exit. Use it to measure reclamation savings; compile-time ownership checks still run.
- `CINCH_RC_TRACE` (any value, debug compiler builds only) dumps the ownership verifier's input and output to stderr before aborting on an internal verifier bug.

For compile-time allocation contracts (`#[no-alloc]`, `#![no-alloc]`, `#[allow-alloc]`, `#[in-place]`, `#[heap-promote Warn|Deny]`), see [safety assertions](22-safety-assertions-and-llvm.md).

# Allocation statistics (`CINCH_ALLOC_STATS`)

To measure how much memory a program allocates and frees, run the compiled binary with `CINCH_ALLOC_STATS=1`. Consider a program that builds a 1,000-element list and checks its length:

<!-- cinch:run exit=0 -->
```cinch
import data/list

build: Int -> List Int -> List Int
build n acc = case n == 0 of
  True -> acc
  False -> build (n - 1) (Cons n acc)

main: Int
main = case length (build 1000 Nil) == 1000 of
  True -> 0
  False -> 1
```

Running the compiled binary with `CINCH_ALLOC_STATS=1` prints one summary line to stderr at exit:

```text
$ CINCH_ALLOC_STATS=1 ./example
cinch-alloc: blocks=1922 bytes=48862 peak=24126 header-blocks=1916 header-bytes=48648 immortal=0 freed=1916 live=0
```

| Field | Meaning |
| --- | --- |
| `blocks`, `bytes` | Cumulative allocations and bytes across the run, including runtime internals. |
| `peak` | High-water mark of live bytes. |
| `header-blocks`, `header-bytes` | Cinch value blocks and their byte size including the 8-byte header (a subset of `blocks`). |
| `immortal` | Dynamically allocated uncounted blocks (such as interned `Symbol` cells). Static data-section blocks are never allocated and do not appear here. |
| `freed` | Header blocks released by reclamation. |
| `live` | `header-blocks - freed`. |

The difference `blocks - header-blocks` counts internal runtime allocations such as bignum limbs, backing byte buffers, and handle tables. Because the runtime installs this handler via `atexit` on the first allocation, it runs on normal exit, heap exhaustion, and panic faults, though not on stack exhaustion (which exits directly via `_exit`).

# Leak checking (`CINCH_LEAK_CHECK`)

Setting `CINCH_LEAK_CHECK=1` verifies after `main` returns that every mortal value block was reclaimed:

```text
$ CINCH_LEAK_CHECK=1 ./example
cinch-leak: live=0 immortal=0 leaked=0
```

`leaked` equals `live - immortal`. When `leaked > 0`, the runtime overrides the exit code to **74**:

```text
$ CINCH_RECLAIM=0 cinch build main.cinch -o example-no-reclaim
$ CINCH_LEAK_CHECK=1 ./example-no-reclaim
cinch-leak: live=1916 immortal=0 leaked=1916
$ echo $?
74
```

Comparing `CINCH_ALLOC_STATS=1` with and without reclamation shows the drop in peak live memory:

| Build | `peak` | `freed` | `live` |
| --- | --- | --- | --- |
| Default | 24126 | 1916 | 0 |
| `CINCH_RECLAIM=0` | 48795 | 0 | 1916 |

Exit code **74** is strictly a leak-check status, distinct from runtime faults: **70** (`BlackHole`), **71** (generic runtime fault), and **73** (`Exhausted`).

# Reference-count debugging (`CINCH_RC_DEBUG`)

When diagnosing a suspected runtime or codegen corruption bug, `CINCH_RC_DEBUG=1` turns every `cinch_free` into a `0xDD` poison-and-quarantine step and validates block headers on every retain and release. A valid program produces the same output and exit code, while `peak` grows because quarantined blocks are never reused:

```text
$ CINCH_RC_DEBUG=1 CINCH_ALLOC_STATS=1 ./example
cinch-alloc: blocks=1922 bytes=48862 peak=48790 header-blocks=1916 header-bytes=48648 immortal=0 freed=1916 live=0
```

A trap in this mode indicates a compiler or runtime bug (such as a use-after-free or corrupt header) and exits via the fault path. Always unset `CINCH_RC_DEBUG` and `CINCH_LEAK_CHECK` before benchmarking.

# Live heap cap (`CINCH_HEAP_LIMIT`)

`CINCH_HEAP_LIMIT` caps **live** bytes, the memory currently allocated and not yet freed. A long-running program that reclaims temporary values can allocate far more than the cap over its lifetime, whereas a program that retains every allocation stops deterministically at the limit.

The program below allocates a 1 MiB buffer per step and keeps every buffer in a list, exhausting any finite heap cap and exiting **73**:

<!-- cinch:run exit=73 -->
```cinch
import data/bytes as bytes
import data/list

grow: Int -> List Bytes -> Int
grow n acc = grow (n + 1) (Cons (bytes/new 1048576) acc)

main: Int
main = grow 0 Nil
```

Running the compiled binary under an 8 MiB cap reports the refused allocation and optional statistics:

```text
$ CINCH_HEAP_LIMIT=8M CINCH_ALLOC_STATS=1 ./example
cinch: exhausted: heap (8389071 bytes)
cinch-alloc: blocks=30 bytes=8389207 peak=8389135 header-blocks=16 header-bytes=384 immortal=0 freed=2 live=14
$ echo $?
73
```

`8389071` is the live byte total the refused allocation would have reached. System allocation failures and size-overflowing requests take the same `Exhausted` exit path (code **73**) instead of aborting inside the OS allocator.

Setting `CINCH_HEAP_LIMIT=0` removes the cap. Unparsable values fall back to the 8 GiB default.

# Stack reservation (`CINCH_STACK_SIZE`)

Compiled executables run user code on a dedicated program thread with a **1 GiB** reserved stack by default so deep non-tail recursion has headroom. A 64 KiB inaccessible guard band protects the low end of the stack; touching it reports `Exhausted` cleanly instead of crashing:

```text
$ CINCH_STACK_SIZE=256K ./deep
cinch: exhausted: stack
$ echo $?
73
```

Values below `256K` clamp up to `256K` to preserve room for the guard band and runtime frames. Unparsable values or `0` keep the 1 GiB default. Because stack exhaustion exits directly via `_exit`, `CINCH_ALLOC_STATS` produces no output when it triggers. Memory faults outside the guard band restore default signal handling rather than reporting stack exhaustion.

# Header reference-count width and the heap cap

Every allocated value block carries an 8-byte runtime header at offset `-8` containing a 35-bit signed reference count, a 5-bit block kind, and a 24-bit self-describing layout, with no global layout table and no layout ID (see [runtime headers, constructor tags, and pointer maps](24-type-layout.md#runtime-headers-constructor-tags-and-pointer-maps) for the bit layout and negative-count atomic sharing rules).

Because the 35-bit count can represent more references than the heap cap can hold live pointer words, reference counts cannot overflow in valid programs and require no overflow branch on retain. Changing the count width alters the runtime ABI and heap-cap invariant together; changing the backing allocator does not.

# Composable heaps and slabs (`mem/heap` & `mem/slab`)

Memory allocation strategies in Cinch live in [`mem/heap`](../packages/stdlib/mem/heap.cinch) (with the companion [`mem/slab`](../packages/stdlib/mem/slab.cinch) facade), **outside the effect system**. Switching how a computation allocates does not pollute function effect rows, and every capacity, offset, alignment, and counter uses target-word **`Usize`** (64-bit on 64-bit targets, 32-bit on 32-bit targets, with zero bignum `Nat` conversions).

## Built-in and composable `Heap` strategies

A `Heap` is an ordinary value with zero type parameters that composes freely:

| Strategy | Type | Behaviour |
| --- | --- | --- |
| `heap/default` | `Heap` | Default per-thread small-object slab allocator backed by the OS allocator. |
| `heap/system` | `Heap` | Direct OS / libc allocator (`malloc`/`free`). |
| `heap/bump` | `Heap` | Shorthand for `heap/bump-over heap/default` (zero-RC bump arena reusing a warm 64 KiB thread-local chunk). |
| `heap/bump-over` | `Heap -> Heap` | Layers a zero-RC bump arena over any backing `Heap`. |
| `heap/fixed` | `Usize -> Heap` | Non-growing fixed-capacity bump buffer (lowered to stack `alloca` when small and stack-bounded). |
| `heap/fixed-on` | `Slab -> Heap` | Non-growing fixed bump buffer over a static `.bss` or physical SRAM `Slab`. |
| `heap/pool` | `Usize -> Heap` | $O(1)$ coalescing TLSF Perceus-recycling pool of `cap` bytes. |
| `heap/pool-on` | `Slab -> Heap` | $O(1)$ coalescing TLSF pool over a static `.bss` or physical SRAM `Slab`. |
| `heap/limit` | `Usize -> Heap -> Heap` | Hard live-byte ceiling over any backing `Heap`. |
| `heap/synchronized` | `Heap -> Heap` | Lock wrapper with lock-free `remote_free` (applied automatically on `#[global-heap]`). |
| `heap/zero-on-free` | `Heap -> Heap` | Volatile-scrubs freed blocks and reset arenas on teardown (cryptography / bare-metal SRAM). |

## Custom allocators and bare-metal `Slab` sources

You can build custom heaps over either a safe relative-offset `Slab` (`SlabOps s`, zero raw pointers) or provenance-preserving `RawPtr U8` callbacks (`RawOps`, automatically rejected under `#[no-raw-ptr]`):

```cinch
import mem/heap (Heap, Slab, StaticRegion, SlabOps (..), RawOps (..))
import mem/heap as heap
import mem/slab as slab

heap/from-slab    : forall s. Usize -> s -> SlabOps s -> Heap
heap/from-slab-on : forall s. Slab -> s -> SlabOps s -> Heap
heap/from-raw     : RawOps -> Heap

slab/from-static         : StaticRegion -> Slab          -- 8-aligned `.bss` static bytes (passes #[no-raw-ptr])
slab/from-range          : RawPtr U8 -> Usize -> Slab    -- FFI / linker SRAM (rejected under #[no-raw-ptr])
slab/from-range-uncached : RawPtr U8 -> Usize -> Slab    -- non-cacheable DMA / Device SRAM (word-aligned, no DC ZVA)
slab/capacity            : Slab -> Usize
slab/load-usize          : Slab -> Usize -> Usize
slab/store-usize         : Slab -> Usize -> Usize -> Unit
heap/cache-line-bytes    : Usize                         -- 128 Apple/POWER, 64 x86/ARM/RV, 32 Cortex-M7
```

`SlabOps` operates on `Usize` byte offsets (`alloc`, `free`, and optional `resize`), preserving LLVM strict provenance and CHERI 128-bit capabilities while storing metadata inline in the slab (zero OS syscalls or `getrandom`). `RawOps` passes `RawPtr U8` / `MaybeNull (RawPtr U8)` directly and verifies its callbacks are `#[no-alloc]`.

## Single-heap scopes, budgets, telemetry, and loops

```cinch
with-heap     : forall a (e: Row). Heap -> ([..e] a) %1 -> [..e] a
try-with-heap : forall a. Heap -> ([] a) -> Result Exhausted a
heap/measure  : forall a (e: Row). Heap -> ([..e] a) %1 -> [..e] (a, HeapStats)
heap/loop     : forall s a (e: Row). Heap -> s -> (s -> [..e] Step s a) -> [..e] a
```

- **`with-heap`:** Executes the thunk with `Heap` as the ambient allocator and automatically promotes surviving returned values into the enclosing heap before teardown.
- **`try-with-heap`:** Runs a pure `([] a)` computation inside a bounded or fixed heap (such as `heap/fixed 4096`, `heap/pool 8192`, or `heap/limit 65536 heap/bump`) and catches out-of-memory in $O(1)$, reclaiming the entire scope and returning `Err Exhausted` instead of exiting with code **73**. Because the callback is unrestricted pure `([] a)`, an $O(1)$ OOM jump can never skip consuming a `%1` resource or orphan `[Async]` fibers.
- **`heap/measure`:** Referentially transparent telemetry returning `(result, HeapStats { used, peak, blocks, promoted })` (a `#[repr(value)]` struct).
- **`heap/loop`:** Runs a scratch-per-iteration loop (`Continue s` resets the scratch heap and evacuates `s` into the next iteration; `Done a` evacuates `a` out), keeping memory flat across long-running loops without monotonic bump leaks.

<!-- cinch:run exit=0 -->
```cinch
import data/result (Err, Ok)
import mem/heap (Exhausted (..), with-heap, try-with-heap)
import mem/heap as heap

data Chain
  | End
  | Link Int Chain

alloc-many: Int -> Chain -> Int
alloc-many n acc =
  if n <= 0 then
    case acc of
      End -> 0
      Link h _ -> h
  else alloc-many (n - 1) (Link n acc)

main: Int
main =
  let
    a = with-heap heap/bump (alloc-many 20 End)
    b = case try-with-heap (heap/fixed 65536) (alloc-many 20 End) of
      Ok v -> v
      Err Exhausted -> 0
    c = case try-with-heap (heap/fixed 256) (alloc-many 5000 End) of
      Ok _ -> 0
      Err Exhausted -> 1
  in if a == 20 && b == 20 && c == 1 then 0 else 1
```

## Aligned and fallible containers

For `[IO]` code that wants explicit OOM recovery without `try-with-heap` escape jumps, or DMA/SIMD cache-line alignment:

- `bytes/new-aligned : Usize -> Usize -> Bytes` aligns payload `data` to `align.max(8)` and pads the physical grant tail to `align` for DMA cache-line isolation.
- `bytes/try-new : Usize -> Result Exhausted Bytes` and `bytes/try-new-aligned : Usize -> Usize -> Result Exhausted Bytes` return `Err Exhausted` without jumping.
- `vec/try-reserve : Vec r a -> Usize -> [Mut r] Result Exhausted Unit` and `vec/try-push : Vec r a -> a -> [Mut r] Result Exhausted Unit` grow a `Vec` fallibly.
- All mutable containers (`Vec`, `Deque`, `HashTable`, `BTree`, `Ring`, `IndexMap`) and `%1`-linear `BytesBuilder` / `String.Builder` route growth through runtime `slotsGrow`/`slotsNewLike`/`bytesGrow` intrinsics, preserving the container's birth `owner` + `horizon` and extending in place at the tip of `Bump`, `Fixed`, and `TLSF` pools when unique.

# Destination-typed allocation (`In r a`, `Handle r`, `place`, & `Instance`)

When code works with more than one heap at once — such as parsing scratch in a bump arena while emitting AST nodes directly into an outer pool or the root process heap — `mem/heap` combines **rank-2 region handles** with **destination-typed allocation (`In r a`)**:

```cinch
-- Ambient compiler-known builtins (like Ref and Mut):
--   Global : Region
--   In     : Region -> Type -> Type

heap/global : heap/Handle Global
heap/open   : forall a (e: Row). Heap -> (forall (r: Region). heap/Handle r -> [..e] a) %1 -> [..e] a
heap/create : Heap -> [IO] heap/Instance
heap/use    : forall a (e: Row). heap/Instance -> (forall (r: Region). heap/Handle r -> [..e] a) %1 -> [..e] a
place       : forall (r: Region) a. heap/Handle r -> In r a -> In r a
heap/in-heap: forall (r: Region) a (e: Row). heap/Handle r -> ([..e] a) %1 -> [..e] (In r a)
```

- **1-to-1 region-to-heap identity:** `Global : Region` names the unique root heap (`heap/global : Handle Global`, depth 0). Every `heap/open` and `heap/use` binds a fresh rigid `r : Region` for one physical heap activation, so `r1 == r2` statically guarantees the exact same runtime heap.
- **Downward bidirectional constructor steering (`place`):** `place h expr` steers `In r T` downward through constructors (`[...]`, `:`, `Ctor`, records, tuples, and tail positions of `let`/`if`/`case`). Those constructors emit directly into `h` via `@cinch_alloc_ctor_in(h, ...)` (keeping `h` explicit in Core/ANF so CSE and LICM never hoist or merge constructors across distinct heaps), while non-tail scratch stays in the ambient heap.
- **Boundary `CForget` erasure (`In r a ~> a`):** At top-level values, tuple elements, and function return positions, `In r a` forgets to `a` automatically (just like comparison refinements). Because unification stays equality-based under type constructors and function domains, mutable cells (`Var s (In r a)`, `Vec s (In r a)`, `MVar (In r a)`) are automatically invariant and callbacks `(In r a -> b)` never coerce to `(a -> b)`.
- **Rank-2 skolem escape safety:** At `heap/open` / `heap/use` exit, plain returned values decay `In r a ~> a` (promoting if `r` is tearing down), while any escaping `Handle r`, `(In r a -> b)`, or `Var s (In r a)` is rejected statically by the region-escape check.
- **In-place pattern matching:** Matching on `xs : In r (List a)` binds `x : In r a` and `rest : In r (List a)`, allowing Perceus reuse directly inside `r` with zero promotion checks.
- **Struct-storable `Instance`:** `heap/create` allocates a region-free refcounted `Instance` (depth 0) that can live in `Shard`, `Table`, or `Bank` fields and be borrowed via `heap/use`. Its backing slab stays mapped until **`handle_rc == 0 && live_blocks == 0`**, so values allocated inside an `Instance` can safely outlive the struct that created them.

# Replaceable program heap (`#[global-heap]`)

To swap the binary's startup heap without changing application code, import `global-heap` from `mem/heap` (or write `#[heap/global-heap]`) on one top-level `Heap` binding:

```cinch
import mem/heap (Heap, global-heap)
import mem/heap as heap

#[global-heap]
app-heap: Heap
app-heap = heap/pool 1048576
```

The compiler verifies that the `#[global-heap]` binding has type `Heap`, is statically initializable with zero heap allocations (so startup installs it before `main` runs), and automatically wraps it in `heap/synchronized` while disabling the default small-slab fast path (`@CINCH_FAST_SOLE_HEAP_V2`). Runtime accounting and `CINCH_HEAP_LIMIT` wrap whichever `Heap` you install.

# Memory safety invariants across scoped heaps

Cinch guarantees **zero use-after-free** across all 25 runtime block kinds, concurrency primitives, algebraic effects, and inline LLVM codegen via one master invariant:

> Every live scoped heap activation on a fiber carries a lexical stack depth $d \in \{1, \dots, D\}$, while root `heap/global`, `.rodata` constants, and refcounted `heap/Instance` heaps have depth $d = 0$.
>
> 1. **Immutable blocks:** No immutable block at depth $d_p$ ever holds a pointer to a block at depth $d_c > d_p$.
> 2. **Mutable cells (`Slots` / `Var`):** Each mutable cell carries `horizon(c)` (initialized to the active scope depth). Counted inline `slotsWrite` gates `@cinch_slots_write_barrier` behind one predicted-zero `@CINCH_SCOPED_HEAPS_ACTIVE` load (0 instructions for scalar slots), promoting any written child with $d_c > \text{horizon}(c)$; if the cell itself escapes to depth $h < \text{horizon}(c)$, its horizon lowers and its elements promote in place.
> 3. **Inline Perceus reuse & thunks:** Inline `reset-reuse` checks `@CINCH_SCOPED_HEAPS_ACTIVE == 0` (or static `In r` equality / `@cinch_rc_unique_in_heap`) so a depth-0 cell is never overwritten with depth-1 children. `KIND_MEMO` (`delay`) thunks force inside their birth heap (`cinch_memo_force`), `KIND_SYM` interns at depth 0, synchronization cells (`TVar`, `MVar`, `Atomic`, `RwLock`, `Channel`, `Select`) and `KIND_FINALIZED` carriers stay at counted depth 0, and `KIND_BYTES_VIEW` either dups its owner or compacts `len` bytes into a fresh `KIND_BYTES`.
> 4. **Effects, fibers, and parallelism:** Algebraic effect handlers save/restore `handler_alloc` and promote `YIELD_ABORT` / `YIELD_CAPTURE` payloads (re-entering a fresh `Heap` activation per continuation resumption); fiber switches swap `CURRENT_ALLOC` + `chain_id`; `parMap`/`parBoth` call `mark_mt_all_active()` before work-stealing publication and fall back to sequential execution inside `try-with-heap` escape prompts.

# Allocation contracts, typed `meta/attr` tables, and `meta/alloc-sites`

All five allocator attributes in `mem/heap` are **normal sealed `meta/attr` Datalog tables** (`Table Closed (Attached a)`) taking standard Cinch data types—never magic global names. Import them directly (`import mem/heap (no-alloc, in-place, allow-alloc, global-heap, heap-promote, Allow, Warn, Deny)`) or qualify them (`import mem/heap as heap`, `#[heap/no-alloc]`, `#[heap/heap-promote heap/Deny]`); every attachment is typechecked, populated into its sealed table for `data/query` comprehensions and `meta insert` rules, and verified by the compiler:

```cinch
data LintLevel
  | Allow: LintLevel
  | Warn: LintLevel
  | Deny: LintLevel

no-alloc     : Table Closed (Attached Unit)       -- attr [OnFunction, OnModule]
in-place     : Table Closed (Attached Unit)       -- attr [OnFunction]
allow-alloc  : Table Closed (Attached Unit)       -- attr [OnFunction, OnBranch]
global-heap  : Table Closed (Attached Unit)       -- attr [OnFunction]
heap-promote : Table Closed (Attached LintLevel)  -- attr [OnFunction, OnModule]
```

See [safety assertions](22-safety-assertions-and-llvm.md) and [attributes](23-attributes-and-pragmas.md) for complete syntax, including space-applied `#[name Expr]` / `#![name Expr]` and `OnBranch` attachment:

| Construct | Target (`AttrTarget`) | Meaning |
| --- | --- | --- |
| `#[no-alloc]` / `#![no-alloc]` | `OnFunction`, `OnModule` | **0 bytes** on the caller's heap across all unexempted paths (unannotated zero-alloc helpers and non-escaping `heap/fixed` stack scratch pass automatically). |
| `#[allow-alloc]` | `OnFunction`, `OnBranch` | Exempts a setup function inside `#![no-alloc]` or a cold fallback/error branch (`if` branch, `case` arm, guard, or clause) inside `#[no-alloc]` on any ADT or effect. |
| `#[in-place]` | `OnFunction` | Perceus functional-in-place reuse: every constructor matches a uniquely destructured input cell and every consuming container update (`array/set`, `vector/set`) receives an unaliased container. |
| `#[global-heap]` | `OnFunction` (top-level `Heap` binding) | Installs an ordinary typechecked `Heap` value as the binary's startup heap. |
| `#[heap-promote Allow\|Warn\|Deny]` / `#![heap-promote ...]` | `OnFunction`, `OnModule` | Typed `LintLevel` attribute controlling diagnostics when a value or closure return/mutable store triggers a runtime promotion copy. |
| `W-BUMP-DIVERGES` | Automatic warning | Warns when monotonic `with-heap heap/bump` directly wraps a `#[diverges]` loop (use `heap/loop` instead). |
| `meta/alloc-sites` | Built-in `meta` table & LSP | Post-Perceus / post-`RC_FRAME` backend placement per constructor (`Static`, `Unboxed`, `Stack`, `Reused sym`, `Direct h`, `Ambient`), surfaced in LSP hovers and inlay hints alongside `meta/fn-allocs`. |

# Retired modules and attributes

The previous experimental allocator surface has been retired in favour of `mem/heap` and its typed `meta/attr` tables:

- `effect/arena` (`with-arena`, `with-arena-budget`, `arena/abort`) -> use `mem/heap` (`with-heap`, `try-with-heap`, `heap/fixed`, `heap/limit`, and `effect/throw` for typed aborts).
- `effect/allocator` (`Allocator r`, `with-bump-allocator`, `evacuate`, `in-allocator`) -> use `mem/heap` (`Heap`, `Handle r`, `In r a`, `place`, `heap/in-heap`, `heap/open`, `heap/create`, `heap/use`).
- `#[alloc("once"|"in-place"|"bounded(n)"|"potential(rate,base)"|"no-alloc-on-ok"|"bounded-on-ok(n)")]` -> use `mem/heap`'s `#[no-alloc]`, `#![no-alloc]`, `#[allow-alloc]`, and `#[in-place]`.
- `#[allow(alloc)]`, `#[warn(heap-promote)]`, and `#[deny(heap-promote)]` -> use `mem/heap`'s typed `meta/attr` tables `#[allow-alloc]`, `#[heap-promote Warn]`, `#[heap-promote Deny]`, and `#![heap-promote Deny]`.
- `#[global-allocator("default"|"system"|"pool"|"pool(N)"|"alloc"|"free"|"realloc")]` -> use `mem/heap`'s `#[global-heap]` on a top-level `Heap` binding (with `heap/default`, `heap/system`, `heap/pool`, `heap/from-slab`, or `heap/from-raw`).
