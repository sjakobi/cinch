# Safety assertions, must-use results, and LLVM contracts

Performance and safety constraints (such as avoiding heap allocations, or bounding recursion depth) rot quickly when left in comments. A **safety assertion** turns those rules into machine-checked contracts attached directly to a definition or module:

- If the check succeeds, the compiler records the verified claim as a **contract fact** in the module's `.cpk` v1 (`CINCHPK1`) binary interface (hashed into `iface_hash`), reports it in `build/<entry>.manifest.json`, and lowers it into LLVM IR attributes wherever LLVM can express it.
- If the check fails, compilation stops with a diagnostic naming the attribute, the rule violated, and the offending site.

For complete attribute grammar, attachment positions, argument validation, and conflict rules, see [Chapter 23](23-attributes-and-pragmas.md). For memory representation attributes (`#[repr]`, `#[unpack]`), see [Chapter 24](24-type-layout.md). For `decide` and refinement evidence, see [Chapter 06](06-refinements.md).

# Writing safety assertions

Per-definition assertions sit immediately before a function signature or top-level equation. Module-wide inner attributes (`#![profile("jpl")]` and `#![deny-warnings]`) sit at the top of a file (for the implicit root module) or at the start of a nested `module` block:

```cinch
import mem/heap (no-alloc)

#[recursion("none")]
#[no-alloc]
identity-word: U32 -> U32
```

In source code, write arguments in parentheses (`#[recursion("none")]`), with a compact `=` (`#[recursion="none"]`), or as a space-applied Cinch expression (`#[recursion "none"]`, `#[heap-promote Deny]`, `#[heap/heap-promote heap/Warn]`). All forms reach the same checker rules.

# Verification semantics

Each safety assertion runs a dedicated static analysis over the definition (see [Chapter 23](23-attributes-and-pragmas.md#safety-assertions) for the complete table of spellings and argument forms):

- **Recursion and stack bounds (`#[recursion("none"|"tail"|"bounded(b)")]`, `#[stack("constant"|"bounded(b)")]`):**
  - `"none"` verifies that the definition participates in no self- or mutual-recursion cycle.
  - `"tail"` (and `#[stack("constant")]`) verifies that every self or mutual recursive call sits in tail position.
  - `"bounded(b)"` requires a verified bound: either a structural descent on a named argument or size index, or a numeric depth bound proved by a literal counter ladder or call-graph analysis. The checker refuses bounds it cannot establish; for example, `#[recursion("bounded(3)")]` fails on a function whose only established bound is structural in an argument of unknown size, or on a mutual-recursion cycle with no proved depth bound.
- **Allocation contracts (`mem/heap`: `no-alloc`, `in-place`, `allow-alloc`, `global-heap`, `heap-promote`):**
  Allocator attributes are normal sealed `meta/attr` Datalog tables (`Table Closed (Attached a)`) exported by `mem/heap`—resolved strictly through ordinary module imports (`import mem/heap (no-alloc, in-place, allow-alloc, heap-promote, Warn, Deny)` or qualified `#[heap/no-alloc]`, `#[heap/heap-promote heap/Deny]`) and queryable from `data/query` and `meta insert`. The checker tracks every allocation site by kind: data-constructor allocation, local closure, memo thunk, `Mut` cell, string literal, `Bytes` buffer, and foreign aggregate. `#[no-alloc]` (and module-wide `#![no-alloc]`) verifies **0 bytes** allocated on the caller's heap across all unexempted paths (unannotated zero-alloc helpers and non-escaping `heap/fixed` stack scratch pass automatically). `#[allow-alloc]` (`[OnFunction, OnBranch]`) exempts a setup function inside `#![no-alloc]` or a cold fallback/error branch (`if` branch, `case` arm, guard, or clause) inside `#[no-alloc]` on any ADT or effect. `#[in-place]` verifies Perceus functional-in-place reuse: every constructor matches a uniquely destructured input cell and every consuming container update receives an unaliased container. For typed promotion lints (`heap-promote : Table Closed (Attached LintLevel)` with `#[heap-promote Allow|Warn|Deny]`), `W-BUMP-DIVERGES`, and `meta/alloc-sites`, see [Chapter 25](25-allocators.md). Legacy `#[allow(alloc)]`, `#[warn(heap-promote)]`, and `#[deny(heap-promote)]` are retired.
- **Structural metrics (`#[max-complexity(n)]`, `#[max-lines(n)]`):**
  Cyclomatic complexity counts decision branches plus one; line count measures the checked body's source line span.
- **Defensive runtime checks (`#[assert-min(n)]`, `#[checked-params]`):**
  `#[assert-min(n)]` counts runtime `decide` checks in the body (compile-time-folded proof obligations such as `decide (2 < 5)` do not count). `#[checked-params]` requires every parameter to pass through a refutable `case` match or runtime `decide` before its first use.
- **Hygiene, pointers, and warnings (`#[no-macros]`, `#[no-raw-ptr]`, `#[deny-warnings]`):**
  `#[no-macros]` rejects any AST node carrying generated-AST provenance (`ExpSite`) from a `meta rule` or quotation. `#[no-raw-ptr]` forbids raw pointers (`RawPtr`, `RawOps`, `slab/from-range`) and opaque types in the signature and foreign pointer operations in the body (while permitting `slab/from-static` over opaque `StaticRegion`). `#[deny-warnings]` promotes in-scope warnings to errors.
- **Instrumentation and constant-time guards (`#[no-instrument]`, `#[constant-time]`):**
  Automatic tracing or middleware wrappers (`compiler/WrapFn`) can violate tight allocation limits, recurse inside hooks, or leak timing on cryptographic secrets. `#[no-instrument]` prevents any wrapper from attaching to that function, and `#[constant-time]` also rejects `[Telemetry]` sinks so secret data cannot leak through instrumentation. Wrappers attached to normal functions must still preserve the target function's allocation, linearity, and totality contracts.

## Manifest safety report

`cinch check` writes every verified assertion and the proof method that established it under the `safety` key of `build/<entry>.manifest.json`:

```json
{
  "assertions": [
    {
      "attribute": "recursion=none",
      "definition": "main/identity-word",
      "result": "verified (no recursive calls)"
    },
    {
      "attribute": "no-alloc",
      "definition": "main/identity-word",
      "result": "verified (0 allocation site(s) in the body)"
    }
  ],
  "jpl": null
}
```

Advisory hints such as `#[inline(always)]` or `#[unroll(4)]` never appear in `safety.assertions`, keeping verified contract facts separate from optimizer hints.

## Example: verified assertions and emitted LLVM attributes

<!-- cinch:run exit=0 -->
```cinch
import mem/heap (no-alloc)

#[recursion("none")]
#[no-alloc]
identity-word: U32 -> U32
identity-word x = x

main: Int
main = if identity-word 42 == 42 then 0 else 1
```

Running `cinch emit-ir main.cinch -o main.ll` emits:

```llvm
define range(i64 0, 4294967296) i64 @"main/identity-word"(i64 noundef %p0) #1 {
...
attributes #1 = { "probe-stack"="inline-asm" memory(none) nofree speculatable willreturn }
```

Each LLVM attribute corresponds strictly to an established analysis fact:

| Source annotations on `identity-word` | Emitted LLVM attribute group |
| --- | --- |
| None | `{ "probe-stack"="inline-asm" memory(none) speculatable }` |
| `#[no-alloc]` | `{ "probe-stack"="inline-asm" memory(none) nofree speculatable }` |
| `#[recursion("none")]` | `{ "probe-stack"="inline-asm" memory(none) speculatable willreturn }` |
| `#[recursion("none")]` + `#[no-alloc]` | `{ "probe-stack"="inline-asm" memory(none) nofree speculatable willreturn }` |

- `memory(none)` and `speculatable` come from the empty effect row.
- `nofree` restates `#[no-alloc]`.
- `willreturn` restates the totality/termination proof.
- `range(i64 0, 4294967296)` and `noundef` come from the `U32` scalar type (`U8` emits `range(i64 0, 256)`; a boxed `Int` spans all `i64` bit patterns and emits neither).

## Violation diagnostics

A violated assertion names the attribute, the rule, and the offending construct:

<!-- cinch:reject contains="asserts the no-allocation rule (JPL rule 3): the constructor" -->
```cinch
import mem/heap (no-alloc)

#[no-alloc]
cons1: List Nat -> List Nat
cons1 xs = Cons 1 xs

main: Int
main = 0
```

<!-- cinch:reject contains="asserts the no-recursion rule (JPL rule 1): the recursive call at this site" -->
```cinch
#[recursion("none")]
loopy: Int -> Int
loopy n = if n == 0 then 0 else loopy (n - 1)

main: Int
main = loopy 2
```

Similarly, `#[in-place]` identifies any fresh constructor allocation without a matching unique input cell (`requires a 1:1 in-place reuse credit`) or aliased consuming update, and `#[max-complexity]` / `#[max-lines]` report the measured figure against the declared cap.

# Must-use `Result` values

`Result` values are must-use: binding one to `_` without handling or explicitly discarding it is a compile error:

<!-- cinch:reject contains="discarding a `Result`-typed expression without `ignore`" -->
```cinch
attempt: Int -> Result Int Int
attempt n = Ok n

main: Int
main = let _ = attempt 1 in 0
```

Either match both outcomes with `case`, or acknowledge the discard explicitly with `ignore` (which returns `Unit` without pretending the operation succeeded):

<!-- cinch:run exit=0 -->
```cinch
attempt: Int -> Result Int Int
attempt n = Ok n

settled: Int -> Int
settled n = case attempt n of
  Ok v -> v
  Err _ -> 0

discarded: Int
discarded = let _ = ignore (attempt 1) in 7

main: Int
main = if settled 5 == 5 && discarded == 7 then 0 else 1
```

Must-use checking operates independently of linear ownership (such as `Task` handles, which must be consumed exactly once regardless of `ignore`).

# The JPL profile

Placing `#![profile("jpl")]` at the top of a module (or start of a nested `module` block) enforces a strict baseline across every definition in that module:

| Rule | Module-wide requirement |
| --- | --- |
| Recursion | Non-recursive, tail-recursive, or statically bounded (`recursion`/`stack` proof required for recursive definitions). |
| Totality & cancellation | Rejects `#[diverges]` except a top-level `#[diverges] #[recursion("tail")] #[stack("constant")]` run loop calling only total bounded callees, or a scoped cancellable bounded-tick background loop. |
| Blocking FFI | Rejects raw `[Blocking]` foreign calls directly. |
| Allocation | Zero heap allocation (`#[no-alloc]`) unless the definition explicitly marks `#[in-place]` or opts a startup/error path out with `#[allow-alloc]` (`mem/heap`). |
| Complexity & size | Cyclomatic complexity at most `10`; body at most `60` source lines. |
| Runtime checks | At least `2` runtime `decide` checks in each exported definition (compile-time folded checks do not count). |
| Macros & pointers | No generated-AST (`ExpSite`) provenance, no raw pointers or opaque types in signatures, and no foreign pointer operations. |
| Warnings | All in-scope warnings are errors. |

Control loops in flight or embedded software often need one outer loop that runs indefinitely while keeping every helper strictly bounded. The JPL profile handles this by allowing `#[diverges]` only on an explicit tail-recursive, constant-stack run loop (over total bounded callees) or a scoped cancellable background loop, while forbidding raw `[Blocking]` FFI calls that could stall the executor.

Individual definitions may add **stricter** assertions (such as `#[max-complexity(4)]`), but never looser ones (`#[max-complexity(12)]` is rejected). `#[checked-params]` remains opt-in per definition. There is no CLI flag for profiles; `#![profile("jpl")]` on the module is the sole activation mechanism.

<!-- cinch:run exit=0 -->
```cinch
#![profile("jpl")]

classify: Nat -> Nat
classify x = case decide (x < 5) of
  Yes _ -> case decide (x < 3) of
    Yes _ -> 1
    No _ -> 2
  No _ -> 3

main: Int
main = case 2 + 2 of
  n -> case decide (n < 5) of
    Yes _ -> case decide (n < 3) of
      Yes _ -> 1
      No _ -> 0
    No _ -> 3
```

In `build/main.manifest.json`, the profile reports one row per rule for every definition (for `classify`: `jpl recursion`, `jpl complexity<=10`, `jpl lines<=60`, `jpl assert-min=2`, `jpl alloc=none`, `jpl no-macros`, `jpl no-raw-ptr`, and `jpl deny-warnings`, each with its measured value).

A definition that falls short of any rule fails compilation. For example, omitting runtime `decide` checks:

<!-- cinch:reject contains="the `jpl` profile mandates 2 runtime checks on exported functions" -->
```cinch
#![profile("jpl")]

double: Int -> Int
double x = x + x

main: Int
main = 0
```

`#![profile("jpl")]` is a compiler-enforced discipline inspired by NASA/JPL's Power of 10 rules; it does not certify compliance with external safety standards and does not verify foreign C code.

# LLVM IR contract lowering

Beyond explicit safety assertions, the backend lowers verified compiler analyses into LLVM attributes and metadata whenever the analysis proves the underlying property (and omits them whenever it does not):

| Verified compiler fact | Emitted LLVM IR form |
| --- | --- |
| Empty effect row, no foreign calls | `memory(none)`, `speculatable` |
| `[IO r]`-bearing or mutating definition | `memory(read)` or `memory(readwrite)` |
| `#[no-alloc]` | `nofree` |
| Totality / termination proof | `willreturn` |
| Non-escaping borrow parameter | `nocapture` (upgraded to `captures(none)` by LLVM 21+) |
| Scalar-only parameter | `noundef` |
| Bounded return type (`U8`, `U32`, `Fin`) | `range(...)` on `define` and `!range` metadata on calls where statable |
| `#[checked-params]` and boundary facts | `llvm.assume` with `align`, `nonnull`, `dereferenceable`, or `range` operand bundles |
| Read from untrusted buffer, pointer, or foreign input | `freeze` prior to branching or comparison |
| Fault exit | `noreturn` with unreachable/dead successor |
| Foreign aggregate crossing (`#[byval]`, `#[sret]`) | Target C ABI lowering: register pieces, `byval(<layout>)`, caller-copy pointer, or `sret(<layout>)` |
| `prim` `immarg` parameter / inline `asm` | `immarg` parameter attribute; `llvm.sideeffect` for inline assembly |

These LLVM names are backend outputs derived from checked invariants; they are never accepted as source attributes (writing `#[nonnull]` or `#[willreturn]` in Cinch source produces an unknown-attribute error). Fast-math reassociation is never enabled by default, and `unsafe prim` bodies retain their explicit trust boundary rather than inheriting unproved guarantees.

<span class="support-tag support-tag--planned">Coming soon</span> **Broader primitive semantic proofs and solver coverage.** Planned verification of primitive bodies and expanded automated proof discharge will continue to require independently checkable evidence.
