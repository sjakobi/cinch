# Refinements, narrowing, and proof obligations

Unchecked inputs and array indices usually force runtime assertions or extra wrapper types. Cinch avoids both with refinement types (`{ x: T | P }`), which pair a value type with a decidable compile-time predicate. Because the proof witness lives in `Prop` and is erased before code generation, a refined value keeps the carrier's exact runtime representation (`NonZero Nat` is a `Nat` at runtime). Any function with a precondition before `=>` demands that fact at each call site, and the checker discharges it automatically from constants, control flow, or `decide`, or reports the missing fact.

For general `Prop` proofs, `refl`, and indexed families, see [dependent types and proofs](08-dependent-types-and-proofs.md). For turning boundary checks into asserted LLVM contracts with `#[checked-params]`, see [safety assertions and LLVM contracts](22-safety-assertions-and-llvm.md).

# Declaring a refinement

Refinements are written as `{ x: T | P }` and often named with `type`:

```cinch
type Small = { n: Nat | n < 5 }
type NonEmpty a = { xs: List a | NotNull xs }
type Ascii = { s: String | Ascii s }
type Sorted = { xs: List Nat | Ordered xs }
```

A refinement alias may also take index parameters before its body, letting the same name act as both a refined type constructor and a predicate:

```cinch
type InRange (lo: Int) (hi: Int) a = { x: a | lo <= x && x <= hi }
```

`InRange` and `NonZero` are defined in [algebra/arithmetic](../library/algebra/arithmetic.md) and re-exported by the prelude. Bounds are inclusive, so `InRange 0 255 Nat` supplies `0 <= x && x <= 255` as a fact, and `InRange 0 255 r` is valid in predicate position. Standard library functions return refined types directly: `bytes/len: Bytes -> InRange 0 9223372036854775807 Nat`, `char/code: Char -> InRange 0 1114111 Nat`, and `u32-to-i64: U32 -> InRange 0 4294967295 I64`.

A refinement predicate must reference the refined binder and belong to the decidable fragment: the builtin structural and floating-point predicates, numeric comparisons (`< <= > >= == /=`), index equality, and conjunctions (`&&`) or disjunctions (`||`) of those.

| Structural predicate | Applicable carriers | Meaning |
| --- | --- | --- |
| `NotNull x` | `List a` | `x` is a `Cons` cell (non-empty). |
| `NonZero x` | `Nat`, `Int`, machine integers, `F32`, `F64` | `x /= 0` (for floats: neither `NaN` nor `±0.0`). |
| `Ascii x` | `String`, `List Char` | Every byte is strictly below `128`. |
| `Ordered x` | `List Nat` | Elements are non-decreasing. |
| `NotNaN x` | `F32`, `F64` | `x` is not an IEEE-754 `NaN` (`x == x`). |
| `Finite x` | `F32`, `F64` | `x` is neither `NaN` nor `±Infinity`. |
| `Positive x` | `F32`, `F64` | `x > 0.0` (excludes `NaN` and `±0.0`; includes `+Infinity`). |
| `NonNegative x` | `F32`, `F64` | `x >= 0.0` (excludes `NaN`; includes `±0.0` and `+Infinity`). |

Invalid refinement predicates fail immediately at declaration time:

<!-- cinch:reject contains="`NonZero` decides numeric values" -->
```cinch
type Bad = { xs: List Nat | NonZero xs }

main: Int
main = 0
```

<!-- cinch:reject contains="comparison or index equality" -->
```cinch
type Bad = { xs: List Nat | xs < 5 }

main: Int
main = 0
```

<!-- cinch:reject contains="must mention the refined binder" -->
```cinch
type Bad = { xs: List Nat | NotNull (Cons 1 Nil) }

main: Int
main = 0
```

A non-boolean predicate expression is also rejected:

<!-- cinch:reject contains="integer literal cannot have type Bool" -->
```cinch
type Bad = { n: Nat | 1 }

main: Int
main = 0
```

# Constructing and unrefining values

Every named refinement type defines a transparent constructor sharing the type's name, taking the carrier value and a witness of its predicate:

```cinch
Small 3 (decide (3 < 5))
NonEmpty xs w
```

On compile-time constants such as `3 < 5`, the checker discharges the predicate statically with zero runtime code. On runtime values, branch on `decide` so the witness exists inside the `Yes` branch:

<!-- cinch:run exit=0 -->
```cinch
type Small = { n: Nat | n < 5 }

checked-small: Nat -> Option Small
checked-small n = case decide (n < 5) of
  Yes w -> Some (Small n w)
  No _ -> None

main: Int
main = case checked-small 3 of
  Some s -> if unrefine s == 3 then 0 else 1
  None -> 2
```

`unrefine value` extracts the underlying carrier and compiles to the identity. Comparison-only refinements (such as `InRange 0 255 Nat`) weaken implicitly to their carrier type without `unrefine`; structural refinements (`NonEmpty`, `Sorted`, `Ascii`) require an explicit `unrefine`.

Library modules typically wrap transparent construction in smart constructors returning `Option`: [data/non-empty](../library/data/non-empty.md) exports `non-empty: List a -> Option (NonEmpty a)`, and [data/non-zero](../library/data/non-zero.md) exports `non-zero: Int -> Option (NonZero Int)` and `non-zero/nat: Nat -> Option (NonZero Nat)`.

<!-- cinch:run exit=0 -->
```cinch
import data/non-empty

head-of: List Nat -> Option Nat
head-of xs = case non-empty xs of
  Some ne -> case unrefine ne of
    Cons x rest -> Some x
    Nil -> None
  None -> None

main: Int
main = case head-of (Cons 7 Nil) of
  Some h -> if h == 7 then 0 else 1
  None -> 2
```

Invalid construction fails in one of three ways: the predicate is statically disproved, the predicate depends on an unbranched runtime value, or the supplied witness proves a different proposition:

<!-- cinch:reject contains="the discharge `9 < 5` is disproved" -->
```cinch
type Small = { n: Nat | n < 5 }

bad: Small
bad = Small 9 (decide (9 < 5))

main: Int
main = 0
```

<!-- cinch:reject contains="the discharge `k < 5` is not decided at this construction" -->
```cinch
type Small = { n: Nat | n < 5 }

bad: Nat -> Small
bad k = Small k (decide (k < 5))

main: Int
main = 0
```

<!-- cinch:reject contains="is evidence of `3 < 9`, not of `k < 5`" -->
```cinch
type Small = { n: Nat | n < 5 }

bad: Nat -> Small
bad k = case decide (3 < 9) of
  Yes w -> Small k w
  No _ -> Small 0 (decide (0 < 5))

main: Int
main = 0
```

# Deciding propositions with `decide`

`decide` evaluates a proposition in the decidable fragment and yields `Dec p` (`Yes` carrying an erased proof of `p`, or `No` carrying an erased refutation). During checking, the decision procedure assigns each proposition one of five statuses:

| Status | Behavior | Evidence availability |
| --- | --- | --- |
| `Checked` | Statically folded to `Yes` with no runtime check. | Always available in the `Yes` branch. |
| `Disproved` | Statically folded to `No`. | Never (`Yes` is unreachable). |
| `Unresolved` | Compiled to a runtime test and branch. | Available inside the `Yes` branch. |
| `Unsupported` | Outside the decidable fragment (for example, an abstract `Prop` variable; boolean combinations over decidable propositions work). | Compile error. |
| `Timeout` | Static reduction exceeded its step budget. | Compile error. |

In the module below, `runtime` compiles to a runtime comparison, while `static-yes` and `static-no` fold away at compile time:

<!-- cinch:run exit=0 -->
```cinch
runtime: Nat -> Nat
runtime x = case decide (x < 5) of
  Yes _ -> 1
  No _ -> 0

static-yes: Nat
static-yes = case decide (2 < 3) of
  Yes _ -> 1
  No _ -> 0

static-no: Nat
static-no = case decide (3 < 2) of
  Yes _ -> 1
  No _ -> 0

main: Int
main = if runtime 3 == 1 && runtime 9 == 0 && static-yes == 1 && static-no == 0
       then 0 else 1
```

Unsupported propositions (such as an abstract `Prop` variable) and expressions exceeding the static reduction step budget are rejected rather than guessed:

<!-- cinch:reject contains="obligation status: unsupported: there is no decision procedure for the proposition variable `p`" -->
```cinch
f: forall (p: Prop). Nat -> Nat
f x = case decide p of
  Yes _ -> 1
  No _ -> 0

main: Int
main = 0
```

<!-- cinch:reject contains="obligation status: timeout: deciding" -->
```cinch
f: Nat -> Nat
f x = case decide (x + (1 + (x + (1 + (x + (1 + (x + (1 + (x + (1 + (x + (1 + (x + (1 + (x + (1 + (x + (1 + (x + (1 + (x + (1 + (x + (1 + (x + (1 + (x + (1 + (x + (1 + (x + (1 + (x)))))))))))))))))))))))))))))))) < 5) of
  Yes _ -> 1
  No _ -> 0

main: Int
main = 0
```

Even when a `Yes` witness is bound to `_`, the decided proposition stays in scope as a branch fact to discharge obligations inside that branch:

<!-- cinch:run exit=0 -->
```cinch
safe-div: Nat -> (d: Nat) -> Option Nat
safe-div n d = case decide (NonZero d) of
  Yes _ -> Some (n / d)
  No _ -> None

main: Int
main = case safe-div 8 2 of
  Some q -> if q == 4 then 0 else 1
  None -> 2
```

# Control-flow facts

Ordinary branching expressions automatically introduce facts into their branches without allocating `Dec` or naming witnesses. Because `if c then a else b` elaborates to `case c of True -> a; False -> b`, the `True` branch gains `c` and the `False` branch gains its negation. All four patterns below discharge the `NonZero` requirement of `/`:

<!-- cinch:run exit=0 -->
```cinch
by-if: Nat -> (d: Nat) -> Nat
by-if n d = if d /= 0 then n / d else 0

by-literal: Nat -> (d: Nat) -> Nat
by-literal n d = case d of
  0 -> 0
  _ -> n / d

by-guard: Nat -> (d: Nat) -> Nat
by-guard n d = case n of
  0 -> 0
  _ | d > 0 -> n / d
  _ -> 0

by-both: Nat -> (d: Nat) -> Nat
by-both n d = if d /= 0 && n > 3 then n / d else 0

main: Int
main = if by-if 9 3 == 3 && by-if 9 0 == 0
       && by-literal 9 3 == 3 && by-guard 9 3 == 3 && by-guard 9 0 == 0
       && by-both 9 3 == 3 && by-both 2 3 == 0
       then 0 else 1
```

Specifically, the checker extracts facts from:

- **Boolean conditions:** ordering and equality comparisons on exact integers, machine integers, or `Char`; structural predicates (`if NonZero d then ...`); and boolean combinations using `&&`, `||`, or `not`. IEEE float comparison primitives contribute ordered facts without assuming a failed comparison implies its converse; see [floating-point refinements](#floating-point-refinements).
- **Numeric `case` literals:** a literal branch `k -> ...` adds `x == k`, and fallback branches add `x /= k` for every preceding literal.
- **`comparing k x y`:** `LT`, `EQ`, and `GT` branches receive the corresponding numeric comparison.
- **List patterns:** `Cons` branches add `NotNull x`; `Nil` branches add `not (NotNull x)`.
- **Guards:** the guarded body assumes the guard holds; subsequent rows with matching bindings assume the guard failed.
- **Short-circuit connectives:** `p && q` checks `q` assuming `p` and asserts both when true; `p || q` checks `q` assuming `not p` and refutes both when false. Opaque `Bool` expressions contribute no facts.
- **Aborting guards:** in `let _ = if cond then abort else () in rest`, when one branch cannot return (for example, calling `effect/throw/throw`), the surviving branch's condition fact (`not cond` or `cond`) flows into `rest` and is verified identically in the independent proof kernel.

In-scope facts combine via difference logic, so `i < n` automatically entails `i + 1 <= n`:

<!-- cinch:run exit=0 -->
```cinch
at-most: (k <= n) => (n: Nat) -> (k: Nat) -> Nat
at-most n k = n - k

advance: (n: Nat) -> (i: Nat) -> Nat
advance n i = if i < n then at-most n (i + 1) else 0

main: Int
main = if advance 5 3 == 1 && advance 5 5 == 0 then 0 else 1
```

An aborting guard discharges the same obligation for everything that follows it without nesting:

<!-- cinch:run exit=42 -->
```cinch
import data/result
import effect/throw

only-pos: (0 < x) => (x: Int) -> Int
only-pos x = x + 1

checked-pos: Int -> [Throw Int] Int
checked-pos n =
  let _ = if n <= 0 then throw 99 else () in
  only-pos n

main: Int
main = case catch (checked-pos 41) of
  Ok v -> v
  Err e -> e
```

# Proof obligations at call sites

Functions state preconditions before `=>` referencing their named parameters (diagnostics display positional names `arg0`, `arg1`, ... when a signature omits parameter names). For example, [data/bytes](../library/data/bytes.md) declares:

```cinch
bytes-get: (i < bytes-len b) => (b: Bytes) -> (i: Nat) -> InRange 0 255 Nat
```

A `decide` branch (or `if i < bytes-len b`) discharges the obligation, and the refined `InRange 0 255 Nat` result flows directly into a `Nat` return type:

<!-- cinch:run exit=0 -->
```cinch
import data/bytes as bytes
import data/bytes

byte-at-or-zero: (b: Bytes) -> (i: Nat) -> Nat
byte-at-or-zero b i = case decide (i < bytes/len b) of
  Yes w -> bytes/get b i
  No _ -> 0

main: Int
main = if byte-at-or-zero (bytes/from-list (Cons 65 Nil)) 0 == 65 then 0 else 1
```

Calling `bytes-get` without bounds evidence fails with a diagnostic naming the unsatisfied obligation and how to discharge it:

<!-- cinch:reject contains="the obligation `0 < (data/bytes.len b)` needs `Dec` evidence or a branch fact at this use" -->
```cinch
import data/bytes as bytes
import data/bytes

first: (b: Bytes) -> Nat
first b = bytes/get b 0

main: Int
main = 0
```

Related patterns across the standard library:

- **Type-indexed bounds:** `vec/get-copy` takes a `Fin n` index, embedding the bound in the index type rather than a `=>` precondition (see [dependent types and proofs](08-dependent-types-and-proofs.md)).
- **Total division:** `(/)` and `(%)` require `NonZero a`, satisfied automatically for non-zero literals or via branch/witness facts for variables.
- **Refined postconditions:** `nat-from-i64: (0 <= x) => (x: I64) -> { r: Nat | r == x }` both demands a precondition and propagates an equality fact on its result:

<!-- cinch:run exit=0 -->
```cinch
import data/nat as nat
import data/nat

magnitude: (x: I64) -> Option Nat
magnitude x = case decide (0 <= x) of
  Yes w -> Some (nat/from-i64 x)
  No _ -> None

exact: (x: I64) -> Option { r: Nat | r == x }
exact x = case decide (0 <= x) of
  Yes w -> Some (nat/from-i64 x)
  No _ -> None

main: Int
main = case magnitude 42 of
  Some n -> if n == 42 then 0 else 1
  None -> 2
```

Multiple obligations on one function are checked independently: `bytes/set` requires both `i < bytes-len b` and `InRange 0 255 Nat` for the byte value, reporting each missing fact separately.

# Narrowing and forgetting

Weakening a refinement (moving to a looser predicate) happens automatically wherever implication rules derive the target predicate, while strengthening requires explicit proof evidence:

- **Weakening** handles interval containment (`n > 100 && n < 200` implies `n > 0`), conjunct projection, `length xs > 0` implying `NotNull xs`, and zero-excluding intervals implying `NonZero x`.
- **Strengthening** uses `narrow value to Target with witness`:

<!-- cinch:run exit=0 -->
```cinch
type Window = { n: Nat | n > 100 && n < 200 }
type Positive = { n: Nat | n > 0 }

up: Positive -> Option Window
up p = case decide (unrefine p > 100 && unrefine p < 200) of
  Yes w -> Some (narrow p to Window with w)
  No _ -> None

main: Int
main = case up (Positive 150 (decide (150 > 0))) of
  Some w -> if unrefine w == 150 then 0 else 1
  None -> 2
```

Omitting `with witness` on `narrow` is rejected:

<!-- cinch:reject contains="`narrow` carries a `Dec` of the stronger predicate" -->
```cinch
type Window = { n: Nat | n > 100 && n < 200 }
type Positive = { n: Nat | n > 0 }

up: Positive -> Window
up p = narrow p to Window

main: Int
main = 0
```

Type ascription (`let small = (value: { n: Nat | n > 0 })`) weakens along derivable implications and rejects strengthening without evidence:

<!-- cinch:reject contains="the obligation `(p > 100 && p < 200)` needs `Dec` evidence" -->
```cinch
type Window = { n: Nat | n > 100 && n < 200 }
type Positive = { n: Nat | n > 0 }

up: Positive -> Int
up p =
  let w = p: Window in
  0

main: Int
main = 0
```

To make weakening explicit in source code, `forget (pred) from value` drops a named top-level conjunct (spelled with the refinement declaration's binder) at zero runtime cost. Multiple conjuncts may be dropped at once with `forget [p1, p2] from value`:

<!-- cinch:run exit=0 -->
```cinch
type Window = { n: Nat | n > 100 && n < 200 }
type Positive = { n: Nat | n > 0 }

down: Window -> Positive
down w = forget (n < 200) from w

widen: Window -> Nat
widen w = unrefine (down w)

main: Int
main = if widen (Window 150 (decide (150 > 100 && 150 < 200))) == 150 then 0 else 1
```

Attempting to `forget` a predicate that is not a top-level conjunct of the source refinement is a compile error:

<!-- cinch:reject contains="which is not a top-level conjunct of" -->
```cinch
type Window = { n: Nat | n > 100 && n < 200 }

down: Window -> Nat
down w =
  let b = forget (n > 200) from w in
  0

main: Int
main = 0
```

# Mutation invalidates evidence

A `Mut region a` cell holds mutable state read with `copyOut` and updated with `refSet`. Evidence tracks mutable places, not variable spellings: any fact derived from reading a `Mut` reference becomes invalid as soon as that place may have been written. Re-decide after the mutation to obtain fresh evidence:

<!-- cinch:reject contains="stale evidence" -->
```cinch
prog: Mut region Nat -> Option (Fin 5)
prog m =
  case decide (copyOut m < 5) of
    Yes bound -> do
      refSet m 9
      Some (Fin (copyOut m) bound)
    No _ -> None

main: Int
main = 0
```

Facts derived from mutable places are invalidated by:

- Direct mutation (`refSet m v`).
- Passing a `Mut` reference to a function call.
- Calling a function whose effect row names the reference's region with a write-capable effect.
- Opaque writes (foreign calls, `eval`, or mutating `Bytes` primitives), which conservatively invalidate all `Mut`-derived facts.
- Shadowing or rebinding a variable name (facts over the old binding go out of scope).

Region escape and capability rules apply unchanged to a refined value's carrier.

# Type class instances and predicate preservation

A type class instance transfers to a refinement only when every method preserves the refinement predicate. For example, [data/non-empty](../library/data/non-empty.md) provides `Semigroup` (appending two non-empty lists is non-empty), whereas `Monoid` fails because `mempty = Nil` violates `NotNull`:

<!-- cinch:reject contains="breaks preservation law" -->
```cinch
import data/non-empty
import algebra/monoid

instance Monoid (NonEmpty x)
  mempty = Nil

main: Int
main = 0
```

By contrast, [data/non-zero](../library/data/non-zero.md) defines `Monoid (NonZero Int)` under multiplication (`1` is non-zero, and the product of non-zero integers is non-zero), and [data/sorted](../library/data/sorted.md) defines `Semigroup` via ordered merge. Laws that cannot be settled by sample checking are marked `not checked` in the module manifest rather than claimed as proved.

# Floating-point refinements

Refinements over `F32` and `F64` preserve the exact unboxed IEEE-754 representation with zero runtime overhead:

| Module | Float refinements and constructors |
| --- | --- |
| `data/machine` | `NotNaN`, `Finite` |
| `algebra/arithmetic` | `NonZero`, `InRange` |
| [data/float](../library/data/float.md) | `Positive`, `NonNegative`, and checked constructors (`not-nan-f64`, `finite-f64`, `f32` counterparts) |

The checker weakens float predicates along these implications (interval containment works on the real line and never tightens `x > 0` to `x >= 1`):

| Predicate | Automatically implies | Notes |
| --- | --- | --- |
| `InRange lo hi x` (finite `lo <= hi`) | `Finite x`, `NotNaN x` | Also implies `NonNegative x` (`lo >= 0`), `Positive x` (`lo > 0`), and `NonZero x` (`lo > 0` or `hi < 0`). |
| `InRange lo1 hi1 x` | `InRange lo2 hi2 x` | Holds when `lo2 <= lo1` and `hi1 <= hi2`. |
| `Finite x` | `NotNaN x` | Excludes `NaN` and `±Infinity`. |
| `Positive x` | `NonNegative x`, `NonZero x`, `NotNaN x` | Holds for `x > 0.0` (including `+Infinity`). |
| `NonNegative x`, `NonZero x` | `NotNaN x` | Holds for `x >= 0.0` or `x /= 0.0`, respectively. |

- **IEEE-754 branch facts and negation.** Branching on float checks (such as `is-finite-f64 x` or `flt-f64 x y`, or negated `NaN` checks) establishes the matching predicate or ordering fact in the true branch. Because `NaN` makes ordered comparisons false, `not (x < y)` entails `x >= y` only when `NotNaN` is already established for both operands.
- **Arithmetic closure and LLVM flags.** Because finite operations can overflow to ±Infinity, `Finite` is not closed under arithmetic. Instead, operations such as `add-f64` on finite operands (and `div-f64` with a non-zero finite divisor) establish `NotNaN` on the result and lower with sound LLVM `nnan` flags (also exposed via `add-finite-f64` and siblings), without emitting unsound fast-math flags such as `reassoc` or `ninf`.
- **Total float-to-integer conversions.** `f64-to-i32`, `f64-to-i64`, and sibling typed conversions in `data/machine` require an `InRange` bound that rules out `NaN`, `±Infinity`, and out-of-range truncation (alongside `checked-*` and `saturating-*` conversions for unrefined inputs). The signed lower endpoint is allowed; an upper endpoint that rounds beyond the target integer range is rejected.
- **Carrier rounding matters.** Literal predicates are checked after rounding to `F32` or `F64`: a tiny positive decimal that becomes `+0.0` is neither `Positive` nor `NonZero`, and both signed zeros are finite, non-NaN, and non-negative without being positive or non-zero.
- **Names keep their defining identity.** The enumeration signature `data/finite/Finite` is distinct from the float refinement `data/machine/Finite`. Qualified imports and import aliases preserve that distinction; importing `data/machine (Finite as FiniteFloat)` lets a module use both enumeration dictionaries and `FiniteFloat F64`.
- **Facts retain value identity.** Weakening renames the refinement's bound variable, not the caller's free values. A fact about one float does not become evidence for another merely because the two predicates have the same shape.

# Scope and limitations

- **No general SMT solver or refinement inference.** Automated discharge covers implication rules, difference logic, and bounded linear arithmetic over exact `Nat` and `Int` (each emitting a certificate re-checked by an independent kernel checker). Nonlinear arithmetic and propositions outside this fragment require explicit proof terms or restructuring.
- **Wrapping machine integers do not linearize.** Because fixed-width arithmetic can wrap, `i < n` does not entail `i + 1 <= n` over machine integers; exact `Nat` and `Int` arithmetic does linearize.
- **Floating-point rounding and error bounds.** Tier 1 and 2 IEEE-754 refinements (such as `NotNaN`, `Finite`, and `InRange`, along with IEEE branch facts and total `InRange` conversions) are discharged automatically; general floating-point rounding and error-bound proofs remain outside automated discharge.
- <span class="support-tag support-tag--planned">Coming soon</span> **Broader proof automation.** Expanded solver coverage, a tactic surface, and richer certificate formats are planned.
