# 20. Foreign code, layouts, and target profiles

Calling C code from Cinch requires agreeing on more than a symbol name. Both sides must match on calling convention, integer width and signedness, struct byte layout, pointer ownership, and whether the call can block or fail. The compiler checks effect honesty, representation attributes, and memory ownership on the Cinch side, while leaving the C implementation's internal behavior to your audit.

Prerequisites: [effects and IO](10-effects-and-io.md), [values and layout](02-values-and-layout.md), and [numbers, text, and bytes](07-numbers-text-and-bytes.md).

# Declare a boundary

`foreign import ccall "symbol"` binds an external C function to a Cinch signature:

```text
foreign import ccall "cinch_clock_monotonic_ns" monotonic: [Foreign Clock, IO] I64
```

Every foreign import must declare at least one boundary effect (`IO`, `Global`, `Blocking`, `Fail`, `Reentrant`, or `ThreadAffine`) because C functions are never pure just by lacking extra arguments. `Foreign Clock` names the external domain, and `IO` records that the call observes the outside world.

In the standard library, `effect/clock.cinch` wraps the raw `I64` reading in a refinement so callers get a verified `Nat`:

```text
foreign import ccall "cinch_clock_monotonic_ns" raw-monotonic-ns: [IO r] InRange 0 9223372036854775807 I64

clock-monotonic-ns: [IO r] Nat
clock-monotonic-ns = nat/from-i64 raw-monotonic-ns
```

# A foreign declaration you link and run

This complete program reads the monotonic clock twice and checks that time does not move backward:

<!-- cinch:run exit=0 -->
```cinch
foreign import ccall "cinch_clock_monotonic_ns" monotonic: [Foreign Clock, IO] I64

main: [Foreign Clock, IO] Int
main = do
  before <- monotonic
  after <- monotonic
  if before <= after then 0 else 1
```

Running `cinch_run main.cinch` with [chapter 1’s shell functions](01-first-program.md#short-commands-for-the-rest-of-the-tutorial) typechecks the module, emits LLVM IR, links against the Cinch runtime archive (which provides `cinch_clock_monotonic_ns`), and exits `0`. (`cinch check` verifies types without invoking the linker.) If a C symbol is missing, the system linker fails and names it:

```text
$ cinch_run missing.cinch
Undefined symbols for architecture arm64:
  "_no_such_c_symbol", referenced from:
      _main/missing in program-b432c4.o
clang: error: linker command failed with exit code 1
```

To link external Cinch package objects via the CLI, pass `--package-object <path>`.

# Machine types, not mathematical ones

`Int` and `Nat` are arbitrary-precision mathematical integers whose runtime representation is managed by Cinch. Foreign boundaries require fixed-width machine types (`I64`, `U32`, `CInt`), checked `RawPtr`, or `Out` cells so the C ABI is fixed. Plain aggregate results are rejected unless you specify an explicit ABI attribute (`#[byval]` or `#[sret]`) or pass an `Out` pointer:

<!-- cinch:reject contains="a foreign result cannot be an aggregate" -->
```cinch
#[repr(C)]
data Header = { tag: I32 }

foreign import ccall "c_fix_make" make: Unit -> [Foreign Fix] Header

main: Int
main = 0
```

Opaque foreign handles use ownership roles (`Owned` for single-owner transfer with a paired deallocator, or `Borrowed` scoped to the call), and arbitrary integer-to-pointer casts are refused.

# Representation choices that change bytes

Plain Cinch `data` types use a boxed `uniform-word` layout with no C ABI representation. Attach `#[repr(...)]` when a record crosses a C boundary:

| Declaration | Recorded layout | At the boundary |
| --- | --- | --- |
| `data Packet = { x: I32 }` | `uniform-word` | Refused: no C representation |
| `#[repr(C)] data Packet = { a: U8, b: U32 }` | C layout with padding | Fields cross at standard C offsets |
| `#[repr(C, packed(2))]` | C layout, alignment capped at 2 | Fields cross at packed offsets |
| `#[repr(transparent)]` | Single field layout | Crosses as that inner field |
| `#[repr(u8)] data Color \| Red \| Green \| Blue` | Fixed discriminant tag | Refused without a marshalling shim |

Packed layouts save bytes at the boundary (`alloca [8 x i8], align 2` with unaligned loads at offset 2), but carry an internal rule: you cannot take a `Ref` borrow of a field whose packed offset breaks its natural alignment, because `borrow` asserts alignment. Copying the field by value works cleanly:

<!-- cinch:run exit=0 -->
```cinch
#[repr(packed)]
data Packet = { a: U8, b: U32 }

copy-b: Packet -> U32
copy-b r = r.b

main: Int
main = if copy-b (Packet { a = 1, b = 7 }) == 7 then 0 else 1
```

Borrowing that misaligned field fails immediately with the exact offset and alignment mismatch:

<!-- cinch:reject contains="cannot be borrowed" -->
```cinch
#[repr(packed)]
data Packet = { a: U8, b: U32 }

take-ref: Ref g U32 -> U32
take-ref x = copyOut x

borrow-b: Packet -> U32
borrow-b r = take-ref (borrow r.b)

main: Int
main = 0
```

# Effect honesty at the boundary

Declaring a foreign import without any boundary effect fails checking:

<!-- cinch:reject contains="a foreign import must declare its effects" -->
```cinch
foreign import ccall "cinch_clock_wall_ns" wall: Unit -> I64

main: Int
main = 0
```

You can also expose Cinch functions back to C using `foreign export ccall "symbol" name: Type`. Because C callers cannot resume multi-shot algebraic effect frames, exported functions require a `Direct` (tail-resumptive) effect row. When a foreign import can block an OS thread, mark it `[Blocking]`; host entry points (`main` and `foreign export`) accept `[Blocking]` directly, whereas concurrent task scopes require discharging it with `run-blocking`, `run-blocking-with-cancel`, or `run-blocking-or-abandon` from [chapter 17](17-structured-concurrency.md).

# Target profiles

A target profile locks pointer width (`Usize`/`Isize`), endianness, CPU features, and optimizer bounds, recording them in `build/main.manifest.json`. You can select any supported target triple directly on the CLI (`check`, `emit-ir`, `emit-object`, `build`, `run`) with `--target <triple>`, and gate platform-specific code cleanly with `#[when(...)]`:

```cinch
#[when(target/os == Linux)]
platform-tag: String
platform-tag = "linux"
```

<span class="support-tag support-tag--planned">Coming soon</span> **Wasm component packaging CLI.** Cross-compilation with `--target <triple>` works today across all 38 supported triples; a `--component` flag for standalone WIT component packaging remains planned.

# The component path today

Place a `.wit` file beside your source file and pass a path with a directory component (`./main.cinch`) so the compiler loads the adjacent adapter definitions:

```sh
cinch check ./main.cinch
```

Building a WIT component world targets `wasm32` (so native `cinch build` rejects a `wasm32`-only canonical ABI adapter and explains why). Handles like `WasiStream` and `WasiFuture` carry external failure contracts rather than the productive `Stream` guarantees of [chapter 15](15-streams-and-producers.md).

# What the compiler enforces

- Every `foreign import` must declare at least one boundary effect; pure foreign imports are rejected.
- Boundary arguments and results must be machine scalars, `Out` cells, ownership-annotated handles, or `#[repr(C)]`/`#[repr(transparent)]`/`#[repr(packed)]` structs.
- Misaligned packed fields can be copied by value, never borrowed via `borrow`.
- No unwinding may cross C ABI boundaries (`foreign export` enforces `Direct` effect rows), and `[Blocking]` calls must be declared and discharged inside concurrent scopes.
- Target profile feature assumptions are checked at admission and recorded in `build/<entry>.manifest.json`.

# Diagnostics you will meet

| You wrote | The compiler says |
| --- | --- |
| `foreign import ccall "f" g: I64 -> I64` | `a foreign import must declare its effects` |
| A plain `data` record in a foreign signature | ``the recorded layout of ... is `uniform-word` (no representation attribute), which has no C representation at the boundary`` |
| `#[repr(u8)] data Color` at the boundary | `which has no C representation at the boundary` |
| An unannotated aggregate foreign result | `a foreign result cannot be an aggregate` |
| `borrow r.b` on a misaligned packed field | ``cannot be borrowed, since `borrow` asserts alignment; copy the field instead`` |
| A missing C symbol at link time | `Undefined symbols for architecture ...` naming the symbol |

# Exercises

**Exercise 1.** Why is replacing an `I64` foreign parameter with `Int` wrong even when all test values fit in 64 bits?

<details><summary>Answer</summary>

Calling conventions depend on memory representation, not mathematical range. `Int` is an arbitrary-precision managed value, whereas C expects a raw 64-bit register word (`I64`). Keep `I64` in the `foreign import` signature and convert safely into `Int` or `Nat` inside Cinch with `int/from-i64` or `nat/from-i64`.

</details>

**Exercise 2.** A packed record `{ a: U8, b: U32 }` computes cleanly, but `borrow r.b` is rejected. How should a colleague fix it?

<details><summary>Answer</summary>

In a packed layout, `b` sits at offset 1, which is not 4-byte aligned, so `borrow` rejects creating an aligned reference to it. Either copy the field by value (`r.b`) or switch to `#[repr(C)]` (placing `b` at offset 4) if the C ABI allows standard padding and callers need borrows.

</details>

Next: [upgrade a running program](21-upgrading-running-programs.md).
