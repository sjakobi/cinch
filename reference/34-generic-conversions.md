# Generic conversions and zero-cost coercions

Cinch provides a standard conversion layer in [`data/convert`](../library/data/convert.md) and a visibility- and refinement-aware deriver in [`meta/derive/convert`](../library/meta/derive/convert.md). Conversions are always explicit at call sites (`into`, `(as)`, `via`, `try-into`, `try-into-err`, `into-k`, `retype`), while verified laws, refinement guards, and representation coercions eliminate redundant checks and allocations at compile time.

## Stratified total and fallible conversions

Domain conversion edges are separated from their reflexive closure so instance resolution stays coherent and substitution-invariant:

| Signature | Meaning | Reflexive? |
| --- | --- | --- |
| `From s t` | Lossless, total conversion edge (`from: s -> t`) between distinct types. | No (`E-CONVERT-REFL`) |
| `TryFrom s t` | Fallible narrowing, parsing, or validation edge (`try-from: s -> Result (TryError s t) t`). | No |
| `As s t` | Sealed reflexive closure of `From`: `As_Refl` handles `a -> a` and `As_From` delegates `(s # t, From s t)` to `from`. | Yes |
| `FromK f g` | Non-reflexive natural transformation between `Type -> Type` constructors (`from-k: forall a. f a -> g a`). | No |
| `AsK f g` | Reflexive closure of `FromK`: `AsK_Refl` handles `f -> f` and `AsK_FromK` delegates `(f # g, FromK f g)` to `from-k`. | Yes |

Polymorphic functions should constrain `(c: As s t)` (or `(c: AsK f g)`) rather than `From s t` so callers can pass either a distinct source type or the target type itself without overlapping instances.

- `into` (`forall t s. (c: As s t) => s -> t`) supports explicit target type applications (`into @U64 x`).
- `via` (`forall mid t s. (c1: As s mid, c2: As mid t) => s -> t`) performs an explicit two-hop conversion through a named intermediate type (`via @U32 x`), keeping instance search bounded.
- `TryError s t` is an open type family determining the failure type uniquely from `(s, t)` (`OutOfRange`, `RefineError`, `InvalidChar`, `Utf8Error`, or a user error type).
- `try-into` returns `Result (TryError s t) t`; `try-into-err` maps the failure into a caller's error type via `As (TryError s t) e`; `try-preview` discards the error as `Option t`.

<!-- cinch:run exit=0 -->
```cinch
import data/convert

widen-or-keep: forall t s. (c: As s t) => s -> t
widen-or-keep x = into x

main: Int
main =
  let a = ((widen-or-keep (7: U8)): U64) in
  let b = ((widen-or-keep a): U64) in
  let c = ((via @U32 (7: U8)): U64) in
  let d = ((try-into (200: U64)): Result OutOfRange U8) in
  let e = ((try-into (300: U64)): Result OutOfRange U8) in
  if a == 7 && b == 7 && c == 7 && d == Ok 200 && e == Err OutOfRange then 0 else 1
```

### Higher-kinded conversions and `IntoQuery`

Container conversions that preserve the element type live at kind `Type -> Type` via `FromK` and `AsK`:

- `data/convert` exports `FromK Option List`, `FromK List Array`, and `FromK Array List`.
- `data/query` defines `FromK` into `Query` for `List`, `Array`, `Option`, `Set`, `Table mode`, and `TotalTable k`. Its `IntoQuery` instances delegate directly to `from-k`, so `into-k @Query` and `query/*` combinators share one conversion path.

## Type-level apartness (`s # t`) and anti-reflexivity

The built-in proposition `s # t` (spelled `Apart s t` in prefix form) holds when no substitution of rigid or unification variables can unify `s` and `t` after reducing closed type families:

- `I32 # I64` and `List a # Array b` hold because outer rigid constructors differ.
- `(a, a) # (Int, Bool)` holds via non-linear Robinson unification (`a` cannot be both `Int` and `Bool`).
- `List a # a` holds via the finite-type occurs check.
- `a # Int` stays residual because `a := Int` unifies both sides.

`As_From` requires `s # t`, and `E-CONVERT-REFL` statically rejects any `From` instance whose head unifies `s` with `t` (whether concrete like `From Int Int` or polymorphic like `From a a`). Together, `As_Refl` and `As_From` partition ground pairs disjointly without overlapping-instance heuristics.

<!-- cinch:reject contains="E-CONVERT-REFL" -->
```cinch
import data/convert

instance Bad_Refl: From Int Int
  from x = x

main: Int
main = 0
```

## Verified `Iso`, `Prism`, and `FromCommutes` laws

`data/convert` pairs total widenings and fallible narrowings with algebraic signatures whose laws are checked by the compiler:

- `Iso s t`: lossless bijection (`s <-> t`), proving both round-trips (`from (from x) == x`).
- `Prism sub sup`: embedding-projection pair (`sub -> sup` via `From`, `sup -> Result _ sub` via `TryFrom`), proving that widening then narrowing always succeeds with `Ok x` (`prism-review-preview`) and that any successful narrowing re-embeds to the exact original value (`prism-preview-review`), ruling out silent truncation.
- `FromCommutes a b c`: path-independence witness proving `from @c x == from @c (from @b x)`.

For all fixed-width machine-integer edges (`U8`/`U16`/`U32`/`U64` and `I8`/`I16`/`I32`/`I64`), `data/convert` discharges the `Prism` and `FromCommutes` laws with `by bv_decide` and registers `#[rewrite] proof` rules that fuse round-trips such as `try-into (into (x : U8) : U64)` directly to `Ok x`.

Standard domain conversions in `data/convert` also cover:

- `Nat` ↔ `Int` (`From Nat Int`, `TryFrom Int Nat` with `OutOfRange`, and refined `From { n: Int | n >= 0 } Nat`)
- `U64` ↔ `U128`, `I64` ↔ `I128`, and `U128` ↔ `I128` (`OutOfRange`)
- `Char` ↔ `U32` (`InvalidChar`)
- UTF-8 `String` ↔ `Bytes` (`Utf8Error`)
- Structural liftings for `Option`, `List`, `Array`, and `Result`

## Refinement-upgraded total narrowing

When control flow or a signature already proves a value is in range, narrowing resolves to a total `From` instance instead of requiring `TryFrom`:

- `From { n: U64 | n <= 255 } U8`, `From { n: U64 | n <= 65535 } U16`, `From { n: U64 | n <= 4294967295 } U32`
- `From { n: U32 | n <= 255 } U8`, `From { n: U32 | n <= 65535 } U16`, `From { n: U16 | n <= 255 } U8`
- `From { n: I64 | n >= 0 } U64`, `From { n: I64 | n >= 0 && n <= 255 } U8`, `From { n: I64 | n >= -2147483648 && n <= 2147483647 } I32`, `From { n: I32 | n >= 0 && n <= 255 } U8`, `From { n: U64 | n <= 9223372036854775807 } I64`
- `From { n: Int | n >= 0 } Nat`

<!-- cinch:run exit=0 -->
```cinch
import data/convert

clamp-byte: U64 -> U8
clamp-byte n = if n <= 255 then into n else 255

nonneg-to-nat: Int -> Nat
nonneg-to-nat n = if n >= 0 then into n else 0

main: Int
main =
  if clamp-byte 42 == 42 && clamp-byte 999 == 255 && nonneg-to-nat 12 == 12 then 0 else 1
```

## Compile-time thin-category coherence audits

The compiler audits the graph of `From` instances at compile time to keep lossless conversions path-independent:

- **`W-CONVERT-CYCLE` (`convert-cycle`):** Warns when two types have mutual `From` edges (`A -> B` and `B -> A`) without an `Iso A B` (or `Iso B A`) witness.
- **`W-CONVERT-DIAMOND` (`convert-diamond`):** Warns when a direct edge `A -> C` coexists with a two-hop path `A -> B -> C` without a `FromCommutes A B C` witness.

Both lints can be controlled per module with `#![deny(convert-cycle)]`, `#![deny(convert-diamond)]`, `#![allow(convert-cycle)]`, or `#![allow(convert-diamond)]`.

<!-- cinch:reject contains="W-CONVERT-CYCLE" -->
```cinch
#![deny(convert-cycle)]
import data/convert

data Meters = { m: Int }
data Yards = { y: Int }

instance From_M_Y: From Meters Yards
  from x = Yards { y = x.m }

instance From_Y_M: From Yards Meters
  from x = Meters { m = x.y }

main: Int
main = 0
```

## Zero-cost representation coercions (`ReprInto`, `retype`, and `#[role(...)]`)

`retype: forall b a. (r: ReprInto a b) => a -> b` performs a directional, zero-instruction coercion whenever `a` and `b` are guaranteed to share the same physical representation and the conversion does not violate encapsulation or refinement invariants.

### Directional rules and encapsulation

For a single-constructor, single-field `#[repr(unboxed)]` wrapper `W` around `Inner`:

1. **Unwrapping (`W -> Inner`)** is admitted everywhere if the constructor or field projection is publicly exported (and always inside `W`'s defining module). Dropping a field refinement (`{ x: Inner | P x } -> Inner`) is always allowed.
2. **Wrapping (`Inner -> W`)** is admitted outside `W`'s defining module **only** when `W`'s constructor is publicly exported (`export W (..)`) and any field refinement on `W` is implied by the source type. Exporting `W` abstractly (`export W, raw`) permits `W -> Inner` (and `Array W -> Array Inner`) while blocking `Inner -> W` and `Array Inner -> Array W`.
3. **Opaque types** (`export Secret` with neither constructor nor field exported) admit no `ReprInto` edges outside their defining module.

### Type parameter roles (`#[role(...)]`)

To lift `ReprInto a b` through parameterized containers (`F a -> F b`), every type parameter defaults to **`nominal`** unless explicitly annotated with `#[role(...)]`. The compiler checks that every declared role is sound against the type's constructor fields:

| Role spelling | Meaning |
| --- | --- |
| `nominal` or `_` | Default. Parameter must match identically (`ReprInto (Map k1 v) (Map k2 v)` requires `k1 ~ k2`). |
| `representational` | Covariant lifting (`ReprInto a b` lifts to `ReprInto (F a) (F b)`). Verified sound only when `a` appears solely in covariant, representational, unrefined positions. |
| `phantom` | Parameter does not appear in any runtime representation (`ReprInto (Const a b) (Const a c)` holds for any `b`, `c`). Verified sound only when the parameter is unused in constructor fields. |

Built-in primitives (`Array`, `Ref`, tuples, and function arrows `->` contravariantly in the domain and covariantly in the codomain) have built-in variance rules. Standard library containers declare `#[role(...)]` explicitly:

- `representational`: `List`, `Option`, `Result` (both parameters), `Vector`, `ArrayList`, `Identity`, `ProofStep`, `ProofTrace`
- `(_, representational)`: `Map`, `HashMap`, `Table`, `TotalTable` (keys and phantom table modes stay `nominal`)
- `(representational, phantom)`: `Const`
- `nominal` (default, private constructors): `Set` (because its BST layout depends on `Ord a`)

### Container `map` fusion and `deriving (Convert)`

When Stage 3 lowers `array/map` or `list/map` whose element mapper reduces to a `ReprInto`-backed `into` / `from` / `retype` on an unboxed wrapper, the compiler fuses the `O(n)` traversal into an `O(1)` zero-allocation identity.

Attaching `deriving (Convert)` or `#[derive(Convert)]` to a single-constructor, single-field wrapper inspects its module export list and field refinement to generate the exact coherent subset of instances:

- **Public constructor, unrefined (`export UserId (..)`):** `Convert`, bidirectional `From`, and `Iso`.
- **Public constructor, refined (`export Port (..)` over `{ p: U16 | p >= 1 }`):** `Convert`, `From Port U16`, `From { p: U16 | p >= 1 } Port`, `type instance TryError U16 Port = RefineError`, `TryFrom U16 Port`, and `Prism Port U16`.
- **Private constructor, public field (`export Email, raw`):** `Convert` and one-way `From Email String`.
- **Opaque (`export Secret`):** `Convert` marker only.

<!-- cinch:run exit=0 -->
```cinch
module m/email
  import data/convert

  export Email, mk-email, raw

  #[repr(unboxed)]
  data Email = { raw: String }
    deriving (Convert)

  mk-email: String -> Email
  mk-email s = Email { raw = s }

  raw: Email -> String
  raw e = e.raw

import data/convert
import data/hash-map as hash-map
import m/email (Email, mk-email)

main: Int
main =
  let em = mk-email "ada@cinch.systems" in
  let plain = ((into em): String) in
  let xs = ((retype (([em]): List Email)): List String) in
  let hm = ((retype (hash-map/insert-str "primary" em hash-map/empty)): hash-map/HashMap String String) in
  if plain == "ada@cinch.systems"
     && xs == ["ada@cinch.systems"]
     && hash-map/lookup-str "primary" hm == Some "ada@cinch.systems"
  then 0 else 1
```
