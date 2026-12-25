# Surface syntax v2 proposal (Draft 0.3)

**Status:** Proposal (not yet implemented; Draft 0.2 in [`specifications/surface-syntax-and-grammar.md`](../specifications/surface-syntax-and-grammar.md) remains normative until this rework lands; companion metaprogramming spec in [`relational-metaprogramming-proposal.md`](relational-metaprogramming-proposal.md)).

This document specifies a cohesive redesign of Cinch's surface syntax aimed at removing top-level boilerplate, separating module qualification from field projection, unifying inductive data and record declarations, eliminating redundant `where`, `forall`, `using`, and `Unit ->` ceremony, unifying effectful authority/evidence with `[...]` effect rows, and locking down deterministic visible type application (`@T`) ordering.

---

## 1. Summary of changes

| Area | Draft 0.2 (current) | Proposal (Draft 0.3) |
| --- | --- | --- |
| Module naming | Capitalized dotted (`Data.List`, `Cinch.Driver`) | Lowercase slash-separated (`data/list`, `cinch/driver`) |
| Qualification | `List.map` (overloads `.` with projection via case) | `list/map` (`/` qualifies; `.` is exclusively projection & field optics) |
| Root module header | Mandatory `module Foo where` + whole-file indent | Implicit from file path; column-1 decls; `module (params)` only if parameterized |
| Nested modules | Unsupported | `module name [(params)]` (indented or SPJ `{ ; }`), Agda/Lean parent scope |
| Module attributes | `#[...]` above `module` | Rust-style inner attributes `#![...]` at top of file or nested module |
| `where` keyword | Required on 10+ block constructs | Kept **only** for function-local `where`; all block headers open layout or `{ ; }` |
| `data`, `record`, `type` | Separate `record`; GADT-only `data`; `type` rejects aliases; `refine` vs `refined` | Unified `data` (`= { ... }` records, `\|` ADT shorthand + GADT `:`); real `type` aliases; unified `{ x: T \| P }` refinements |
| Records & native optics | No record update/punning; no native lenses | `R { ..r, a.b = v }` deep update, field punning/`..` patterns, and first-class `.a.b.c` lenses |
| Instances | `implicit instance Compare_I8 :: Compare I8 where` | Implicit & unnamed by default (`instance Compare I8`); `named instance name: ...` opt-in |
| Typing vs cons | `::` for typing, `:` for cons | Tight `x: T` for typing, spaced `x : xs` for cons (unifying `-`, `/`, `:`, `.`) |
| Constraints | `using (h :: Hash k, eq :: Eq k) =>` | Haskell-style `(Hash k, Eq k) =>` (optional names like `(r: Read a) =>`; drops `using`) |
| `do` & handlers | `ResultSequencing E =>` leaks into signatures; `handle ... with (handler ... where)` | Direct zero-closure `<-?` & local `do (Result)` / `do (Stm)`; inline `handle ... with Eff` |
| Effect syntax | `Unit ->{IO r, Diverge} Int` | Square-bracket prefix `[IO r, Cancel r] Int` (`[IO r, ..e]` open rows) |
| Deferred / nullary effects | `Unit ->{E} a`, `now ()`, `\() -> fetch req` | First-class `[E] a` computation types + bidirectional auto-thunking/forcing |
| Capabilities vs effects | Duplicated `Io r => ... ->{IO r}` + user-callable `newIO ()` | Evidence-carrying effects (`[IO r]`); pure capabilities in `=>`; host boundaries (`main`, `foreign export`, `#[test]`) implicitly introduce root `IO` |
| Totality & divergence | Viral `Diverge` effect label (undischargeable even by `timeout`/`cancel`) | Default-total + non-viral `#[diverges]` attribute + `#[decreases(...)]`; cancellation-guarded cycles & dischargeable `[Blocking]` |
| Parallel / thread-safe effects | Hardcoded `{}` / `{Diverge}` allowlist on `parMap` | Compiler-checked row properties (`Direct`, `Concurrent`, `ParSafe`) |
| `forall` & `@` ordering | Mandatory `forall`; `@T` unimplemented | Optional `forall` (left-to-right auto-generalization) + canonical `Scheme` order for `@T` / `@_` / `@{ ... }` |
| Metaprogramming & retired keywords | `stage`, `macro`, `generate`, `rewrite`, `when`, `upgrade`, `contract`, `refines`, `import data`, `data family` | Convergent `meta` tables/rules + writable `compiler/*` tables + `open data`/`extend` ([`relational-metaprogramming-proposal.md`](relational-metaprogramming-proposal.md) §14) |

### Before and after

```cinch
-- Before (Draft 0.2): compiler/Cinch.Driver.cinch
module Cinch.Driver where

  import Data.List as List
  import Data.Path (Path)

  record DriverArgs where
    input :: Path
    output :: Path
    report :: Path

  data Shape where
    Circle :: Nat -> Shape
    Rect :: Nat -> Nat -> Shape

  drain :: forall r. using (io :: Io r, seq :: ResultSequencing process/Error) => Child -> Stream -> Nat ->{IO r} Result process/Error Nat
  drain c s acc = do
    b <- child-read c s 4096
    if bytes/len b == 0 then Ok acc else drain c s (acc + bytes/len b)

  timeout :: forall r a. using (io :: Io r) => Duration -> (Unit ->{IO r, Cancel r} a) %1 ->{Async r, IO r, Cancel r, Diverge} Timeout a

  main :: Int
  main = with (io = newIO ()) in ...
```

```cinch
-- After (Draft 0.3): cinch/driver.cinch (implicitly module `cinch/driver`)
#![deny-warnings]

import data/list as list
import data/path (Path)

data DriverArgs = {
  input: Path,
  output: Path,
  report: Path,
}

data Shape
  | Circle Nat
  | Rect Nat Nat

module defaults
  exit-ok: Int
  exit-ok = 0

drain: Child -> Stream -> Nat -> [IO r] Result process/Error Nat
drain c s acc = do
  b <-? child-read c s 4096
  if bytes/len b == 0 then Ok acc else drain c s (acc + bytes/len b)

timeout: Duration -> [IO r, Cancel r] a %1 -> [Async r, IO r, Cancel r] Timeout a

main: [IO r] Int
main = ...   -- host entrypoint implicitly supplies root `IO r`
```

---

## 2. Unified lexical tightness discipline (`-`, `/`, `:`, `.`)

Draft 0.2 already distinguishes kebab-case identifiers from binary subtraction via whitespace (`foo-bar` vs `a - b`). Draft 0.3 generalizes this into a single lexical rule across `-`, `/`, `:`, and `.`:

| Character | Tight (attached on left) | Spaced / leading |
| --- | --- | --- |
| `-` | `foo-bar` (kebab identifier), `-42` (negative literal) | `a - b`, `x-1` (subtraction) |
| `/` | `list/words`, `data/list/List`, `semigroup/(<>)` (qualification) | `a / b`, `n/2`, `/=`, `</>` (division & operators) |
| `:` | `x: T`, `Circle: Nat -> Shape`, `(0: U128)` (typing) | `x : xs`, `1 : Nil`, `(:)`, `:=`, `@:` (cons & operators) |
| `.` | `p.x`, `user.address.city`, `(f y).x` (field projection) | `.name`, `.user.address.city`, `[.x, .y]` (first-class field lens) |

### 2.1 Exact rule for `:`

When scanning a symbol run starting with `:` (matching longest-first as in `lex_symbol`):

1. **Multi-character runs** (`::`, `:=`, `@:`, `@:?`, `@:!`, etc.) always lex as `Tok::Op(s)`.
2. **Single `:` immediately preceded by an identifier or expression-ending character** (`is_ident_char(prev)` or `is_expr_end_char(prev)` — ASCII alphanumeric, `_`, `'`, `!`, `?`, `)`, `]`, `}`, `"`) lexes as **`Tok::Colon`** (typing).
3. **Single `:` preceded by whitespace, line start, or an opening/separating delimiter** (`(`, `[`, `{`, `,`, `;`, etc.) lexes as **`Tok::Op(":")`** (list cons).

Consequences of checking "preceded by expr-end" rather than merely "no leading whitespace":

- `(:)` in `foldr (:) [] xs`, `export (:)`, and `infixr 5 :` follows `(` or whitespace → `Tok::Op(":")`.
- `(:)`'s own signature lexes unambiguously:
  ```cinch
  (:): (a -> List a -> List a)
  ```
  The first `:` follows `(` (`Tok::Op(":")`); the second follows `)` (`Tok::Colon`).
- `empty?: List a -> Bool` and `print!: String -> Unit` lex cleanly because `?` and `!` end identifiers while `:` does not belong to `is_ident_char`.
- `Tok::Colon` and `Tok::Op(":")` are distinct tokens, so they carry independent precedences:
  - `Tok::Colon` keeps low annotation precedence (below `$` and infix operators, so `(byte + 32: Nat)` parses as `(byte + 32) : Nat`, and the RHS parses a full `Type` including `->`, `forall`, `(...) =>`, and `[...]`).
  - `Tok::Op(":")` keeps `infixr 5` via the fixity table (`a + b : c : ds` parses as `(a + b) : (c : ds)`).
- Wrapping a declaration header before `:` should keep `:` attached to the end of the header line (e.g. `implicit instance Foo a:\n  Bar a`). If a bare leading `:` appears where only a header colon is valid, the parser should emit a targeted diagnostic pointing at the tight-colon rule.

### 2.2 Exact rule for `/`

1. **Multi-character symbol runs** containing `/` (`/=`, `//`, `</>`, etc.) lex as `Tok::Op(s)`.
2. **Single `/` tight on both sides** — immediately preceded by an identifier character and immediately followed by an identifier start (`a-z`, `A-Z`, `_`) or `(` (for qualified operators like `semigroup/(<>)`) — acts as the qualification separator (`Tok::QualSlash`, or absorbed into a qualified path token).
3. **Single `/` preceded by whitespace, followed by whitespace, or followed by a digit** (`a / b`, `n/2`, `(/)`) lexes as `Tok::Op("/")` (division).
4. **Keyword path segments:** Existing top-level namespaces include words that are reserved keywords (`data`, `effect`, `type`, `stage`, `proof`, `export`, `instance`, `target`). Any keyword immediately followed by a tight `/` lexes as a module-path segment rather than a keyword (so `data/list/map` never collides with `Tok::Data`), and module-header / `import` / `export module` positions accept keyword spellings as path segments.
   - Note: an expression like `bytes/stride` where `bytes` is a local variable rather than an imported module should produce a diagnostic suggesting `bytes / stride`.

### 2.3 Exact rule for `.`

Because `/` now handles module qualification, `.` has zero namespace ambiguity:

1. `..` always lexes as `Tok::DotDot` (range literals, open effect rows `[IO r, ..e]`, record spread/wildcard `Point { ..p, x = 1 }` / `Point { x, .. }`).
2. Digits-`.`-digits (`1.5`) lexes as `Tok::FloatLit`.
3. **Single `.` immediately preceded by an identifier or expression-ending char** (`p.x`, `user.address.city`, `(f y).x`) and followed by `var_id` lexes as **`Tok::ProjDot`** (field projection).
4. **Single `.` preceded by whitespace or an opening/separating delimiter** (`(`, `[`, `{`, `,`, `;`, `=`, `->`) and followed immediately by `var_id`, `con_id`, or `[` (`.name`, `.Some`, `.user.contact.Some.email`, `.users.[].name`, `.headers.["host"]`) lexes as **`Tok::OpticDot`** (first-class optic path, §5.3).
   *(Inside an optic path, a trailing `.` followed by whitespace/EOF recovers as an incomplete optic segment so LSP autocomplete stays active while typing `.user.`.)*
5. **Single `.` followed by whitespace** (`forall a. ...`, `Sigma (n: Nat). ...`) lexes as plain `Tok::Dot`.

---

## 3. Modules: implicit roots, nested modules, and `#![...]`

### 3.1 Implicit root module from file path

- A source file's default root module name is derived from its path relative to the package source root with `.cinch` stripped (e.g. `data/list.cinch` → `data/list`, `cinch/driver.cinch` → `cinch/driver`).
- Single-file invocations (`cinch run foo.cinch`) derive module name `foo` (or `main` as entrypoint).
- **No `module` header is written for non-parameterized files.** Top-level declarations begin at column 1.
- **Parameterized root modules** write an unnamed parameter header at top level, keeping the file path as the module name and keeping top-level declarations at column 1:
  ```cinch
  #![deny-warnings]
  module (ord: Ord a, limit: Nat)

  import data/list as list

  bounded-sort: List a -> List a
  ...
  ```
  Because a parameterized root header has `(` immediately after `module` (`module (...)`) while a nested module has a name (`module name ...`), the two forms are syntactically disjoint.
- **Package manifests:** `.cinchpkg` module entries may omit redundant `name` fields when they match the derived path, while retaining explicit overrides where needed (e.g. facades or generated modules).

### 3.2 Inner attributes (`#![...]`)

Without a mandatory `module` keyword at line 1, `#[attr]` before the first declaration attaches to that declaration, not the module. Module-scoped attributes use Rust-style inner attribute syntax:

- Lexical form: `#![name]`, `#![name(args)]`, `#![name = literal]`, `#![name "arg"]` → `Tok::InnerAttr { name, args }` (same argument grammar as `#[...]`).
- Valid at the top of a file (annotating the implicit root module) and at the start of any nested `module` block (annotating that nested module).
- Outer `#[...]` continues to annotate the immediately following declaration, constructor, or field (including a nested `module` declaration itself, e.g. `#[cfg(...)]` or `when ...` on a nested module).

### 3.3 Nested modules

Nested modules are ordinary declarations (`Decl::Module(Module)`) that can nest to arbitrary depth:

```cinch
-- data/bytes.cinch (module `data/bytes`)
import data/list as list

module word
  #![inline]

  read-u32: Bytes -> Nat -> U32
  read-u32 b i = ...

  module le
    read-u16: Bytes -> Nat -> U16
    read-u16 b i = ...

-- SPJ / GHC explicit brace-and-semicolon form is equally valid:
module ascii
  { is-digit: U8 -> Bool
  ; is-digit b = b >= 48 && b <= 57
  }

empty: Bytes
empty = ...
```

#### Naming and collision rules
- `module word` inside `data/bytes` has canonical name `data/bytes/word`; `module le` inside `word` has canonical name `data/bytes/word/le`.
- Defining both a nested `module word` inside `data/bytes.cinch` and a sibling file `data/bytes/word.cinch` is a compile error (duplicate module path).
- Nested modules may also be parameterized: `module ordered (ord: Ord a)`.

#### Scoping (Agda / Lean model)
- **Downward inheritance:** A nested module automatically inherits the enclosing module's entire scope (imports, types, constructors, values, instances, fixities, and any enclosing module parameters). Local declarations inside the nested module may shadow inherited names without mutating the parent scope.
- **Upward encapsulation:** Declarations inside `module word` are **not** injected unqualified into the parent module. The parent references them qualified (`word/read-u32`, `word/le/read-u16`) or explicitly brings members into scope with `import word (read-u32)` / `import word`.
- **Re-exporting:** When a parent module has no `export` list, its nested modules are exported under `parent/child`. When a parent has an explicit `export` list, `export module word` exports the nested module (and `export word/read-u32` re-exports individual items).
- **Local functor instantiation:** A parameterized nested module `module ordered (ord: Ord a)` can be instantiated within the parent or sibling modules via `import ordered (int-ord) as int-ordered`.
- **Single-file multi-module tests:** Multi-module test/repro sources can either nest modules inside a root file or place sibling `module name` blocks at top level.

#### Layout and SPJ `{ ... ; ... }` support
- **Root level:** If the first non-inner-attribute token of a file is `{`, the file uses an explicit SPJ `{ decl ; decl }` block; otherwise the layout pass opens an implicit top-level block at column 1.
- **Nested modules:** `module name [(params)]` opens a block:
  - If followed by explicit `{` (on the same line or next line), `layout.rs` passes `{` verbatim and consumes explicit `;`-separated items until `}` (ignoring indentation inside `{ ... }`). Because module parameters only use `(...)`, `{` after `module name [(params)]` is never ambiguous.
  - Otherwise, the next token (which must be indented farther than `module`) opens an implicit layout block that closes upon outdenting to or past `module`'s column.

---

## 4. Eliding `where` everywhere except function-local clauses

`where` is retained **exclusively** for function-local definition blocks (`f x = g x where ...` and `f x = g x where { ... }`), where it attaches to the end of an arbitrary expression.

All other block-bearing constructs drop `where` and share one uniform **indented block OR SPJ `{ ... ; ... }`** layout rule:

| Construct | Draft 0.3 syntax (indented) | SPJ `{ ... ; ... }` form |
| --- | --- | --- |
| Nested module | `module word\n  x: Int\n  x = 0` | `module word { x: Int ; x = 0 }` |
| Signature | `signature Functor f\n  map: ...` | `signature Functor f { map: ... }` |
| Instance | `instance Eq Nat\n  (==) a b = ...` | `instance Eq Nat { (==) a b = ... }` |
| Effect | `effect State s\n  get: [State s] s` | `effect State s { get: [State s] s ; put: s -> [State s] Unit }` |
| Rewrite / Upgrade | `rewrite r ...\n  match ...\n  replace ...` | `rewrite r ... { match ... ; replace ... }` |
| Prim | `prim add: I64 -> I64 -> I64\n  llvm { ... }` | `prim add: I64 -> I64 -> I64 { llvm { ... } }` |
| Handler expression | `handle e with State s\n  return x -> ...` | `handle e with State s { return x -> ... ; ... }` |
| QuoteDecls expression | `quoteDecls\n  x: Int\n  x = 1` | `quoteDecls { x: Int ; x = 1 }` |
| Data / Data instance | `data Shape\n  \| Circle Nat` / `data P = { ... }` | `data Shape \| Circle Nat \| Rect Nat Nat` |
| Codata | `codata Stream a = { head: a, tail: Stream a }` | *(uses `{ ... }` directly)* |

### Implicit-by-default, unnamed `instance` declarations

In Draft 0.2, nearly every instance repeated `implicit instance Class_Type :: Class Type where` with a throwaway generated name (`Compare_I8`, `FromMap_HashMap`). In Draft 0.3:
- **`instance Target` is implicit and unnamed by default:**
  ```cinch
  instance Compare I8
    compare a b = ...

  instance (Hash k, Eq k) => FromMap (HashMap k v) k v
    ...
  ```
- **Explicit named (non-implicit) dictionaries** opt in with `named instance`:
  ```cinch
  named instance rev-int: Compare Int
    compare a b = compare b a
  ```

### Layout-pass details for `where`-less headers

In `layout.rs` (and `compiler/Cinch.Layout.cinch`):

1. **Header-pending state:** Keywords that open a `where`-less block (`module <name>`, `signature`, `instance`, `effect`, `prim`, `handler`, `quote-decls`/`quote-type`/`quote-instance`/`quote-value`) enter a `HeaderPending { col }` state while scanning their header on the header line (with `(...)` and `[...]` shielded as usual). *(Legacy Draft 0.2 block forms `refines`, `contract`, `rewrite`, `upgrade`, and `quoteDecls` are retired in favor of relational `meta` attributes/tables; see [`relational-metaprogramming-proposal.md`](relational-metaprogramming-proposal.md) §14.)*
2. **Triggering the block:**
   - Because effect rows now use `[...]` rather than `{...}`, an explicit `{` outside `(...)`/`[...]` that is not an implicit type binder (`{ [erased] var: ... }` inside a signature/type header) unambiguously opens an explicit SPJ brace block directly.
   - Otherwise, at the first logical line start outside delimiters after the header: if `col > header_col`, push `Frame::Implicit { col }` and emit virtual `{`; if `col <= header_col`, emit an empty virtual `{ }` block (or let the parser report missing body where required).
3. **`prim` raw fragment capture:** [`lexer.rs`](file:///home/antigravity/iand675/cinch/seed/src/lexer.rs#L730-L755) currently waits for `Tok::Where` inside `prim` before treating `llvm { ... }` / `wasm { ... }` / etc. as raw target-IR fragments. Without `where`, `prim` activates fragment capture once it enters the indented or braced body following the `prim` signature (i.e. after seeing `Tok::Colon` and moving onto an indented body line or into the explicit `{` body block).

---

## 5. Unified `data`, record ergonomics, native lenses, and refinements

Semantically, Cinch already compiles `record` as a single-constructor `data` type with named fields (`info.fields = Some(...)`, no separate definitional eta-equality). Draft 0.3 merges `record` into `data`, keeping `codata` separate for coinductive observations.

### 5.1 Record form (`= { ... }` and `= Ctor { ... }`), updates, and punning

```cinch
-- Implicit constructor name (= type name)
data Point = {
  x: Int,
  y: Int,
}

-- Explicit constructor name (Haskell style)
data Span = MkSpan {
  line: Nat,
  col: Nat,
}

-- Dependent fields, erased evidence, and field layout attributes
#[repr(C)]
data BoundedBytes (limit: Nat) = {
  #[repr(align(8))] bytes: Bytes,
  erased bound: length bytes <= limit,
}

-- Implicit braced type parameter + 1-field record: unambiguous because of `=`
data Box { r: Region } = { value: Int }
```

- **Why `=` is required before `{ ... }`:** `data` headers accept implicit braced parameters (`data Phantom { r: Region }`). Putting `=` before the record body eliminates any ambiguity between `{ r: Region }` (implicit type parameter) and `{ value: Int }` (single-field record).
- **Field separators:** Inside `{ ... }`, fields are separated by `,` with an optional trailing `,` (matching `Point { x = 0, y = 3 }` construction and pattern syntax).
- **Functional record update, punning, and partial patterns:**
  ```cinch
  -- Shallow and deep functional record update (reusing `..`):
  p2 = Point { ..p, x = 10 }
  order2 = Order { ..order, user.address.city = "Portland", user.score = order.user.score + 1 }

  -- Field punning in construction and patterns, plus `..` wildcard:
  p = Point { x, y }
  case p of
    Point { x, .. } -> x
  ```
- **Capabilities preserved:** Any single-constructor `data` with named fields retains full record behavior: `.field` projection (term and index level), `Ctor { f = v }` construction and patterns, dependent field telescopes, `erased` fields, `#[unpack]`/`#[nounpack]`/`#[repr(C)]`/`#[repr(value)]`, and `upgrade A to B`.

### 5.2 ADT shorthand & GADT form (`|` prefix)

Because tight `:` immediately after a constructor name is LL(1)-distinct, `|` branches support **both** concise ADT shorthand (for non-indexed sums) and full GADT signatures:

```cinch
-- Simple ADT shorthand (no tight `:` -> positional arg types returning `D params`):
data Ordering | LT | EQ | GT

data Option a
  | None
  | Some a

data Shape
  | Circle Nat
  | Rect Nat Nat

-- GADT form (tight `:` -> full constructor signature):
data Vec (n: Nat) (a: Type)
  | Nil: Vec 0 a
  | Cons: a -> Vec k a -> Vec (k + 1) a

data Even (n: Nat): Prop
  | EvenZero: Even 0
  | EvenStep: Even k -> Even (k + 2)
```

- `|` terminates header parameters cleanly without needing `where` or `=` (multi-line headers also work with zero layout fragility).
- `|` never appears in a `Type` outside explicit `{ ... }` refinements or `(...)` index expressions, which delimiters already shield.
- **Empty vs unit-like types:**
  - `data Empty` / `data Phantom { r: Region }` (no `=` and no `|`) → **0 constructors** (uninhabited).
  - `data Marker = {}` (or `data Marker | Marker`) → **1 nullary constructor** (inhabited).
- **Future extension (record variants in sum types):** The grammar naturally leaves room for named-field variants in multi-constructor ADTs:
  ```cinch
  data Shape
    | Circle { radius: Nat }
    | Rect { width: Nat, height: Nat }
  ```
- **`deriving` clauses:** Allowed on the header (`data Point deriving (Eq, Show) = { x: Int, y: Int }`) or trailing after the body (`data Point = { x: Int, y: Int } deriving (Eq, Show)` and trailing at constructor indent or after the last `|` branch).
- **`codata`:** Mirrors record syntax for coinductive observations:
  ```cinch
  codata Stream a = {
    head: a,
    tail: Stream a,
  }
  ```

### 5.3 Native optics lattice (Lenses, Prisms, Traversals, Setters, Folds)

With `.` freed from module qualification (§2.3), leading optic paths support the **full optic lattice** natively—with concrete Perceus-friendly representations (no Van Laarhoven overhead), domain-specific type diagnostics, and IDE-grade autocomplete.

#### Optic path syntax

| Segment | Kind | Meaning |
| --- | --- | --- |
| `.field` (lowercase) | **`Lens`** | Record field (exactly 1 focus) |
| `.Ctor` (uppercase) | **`Prism`** | ADT constructor (0 or 1 focus, constructible; multi-arg `\| Rect Nat Nat` focuses `(Nat, Nat)`) |
| `.[]` | **`Traversal`** | Every element of a container (`Each`: `List`, `Array`, `HashMap`, `Option`, …) |
| `.[k]` | **`Affine`** (Optional) | Element at index/key `k` (`Ix`: `List`, `Array`, `HashMap`, …) |

```cinch
-- 1. Plain getter interop (any `Is k K_Getter` optic elaborates directly to `s -> a` with zero wrapper overhead):
names  = map .name users
cities = map .user.address.city orders

-- 2. Lenses (1 focus), Prisms (0..1 + review), Affines (0..1), Traversals (0..N), Setters (write-only):
city-lens: Lens Order String
city-lens = .user.address.city

get .user.address.city order                            -- String
set .user.address.city "Portland" order                 -- Order
over .user.address.city string/to-upper order           -- Order (in-place via Perceus %1!)

preview .user.contact.Some.email order                  -- Option String
set .user.contact.Some.email "a@b.com" order            -- Order (no-op if None)
review .Some 42                                         -- Option Int

to-list .users.[].name team                             -- List String
over .users.[].score (\n -> n + 1) team                 -- Team
preview .users.[0].contact.Some.email team              -- Option String
set .headers.["content-type"] "application/json" req

-- 3. Left-to-right composition (`>>>`, matching `.a.b.c` order) with filters, setters, and plain functions:
active-scores = .users.[] >>> filtered .active >>> .score     -- Traversal Team Nat
loud-names    = .users.[].name >>> string/to-upper            -- Fold Team String (read-only)
mapped-score  = optic/mapped >>> .score                       -- Setter (f User) Nat (any Functor f)

-- 4. Inline deep record updates support the same optic paths:
Order { ..order, user.contact.Some.email = "a@b.com" }
Team  { ..team,  users.[].score = 0 }
```

#### Unified concrete `Optic k s t a b` lattice

Instead of Van Laarhoven's `forall f. Applicative f => (a -> f b) -> s -> f t`, optics are unified under a **kind-indexed concrete `Optic k s t a b`** (with `type Optic' k s a = Optic k s s a a` and aliases `Iso`, `Lens`, `Prism`, `Affine`, `Traversal`, `Getter`, `Fold`, `Setter`):

```text
          Iso
        /     \
     Lens     Prism
      |  \   /  |
      |  Affine |
      |    |    |
    Getter |  Review
      |  Traversal
      |  /    \
     Fold    Setter
```

- **One composition operator `>>>` via a `Compose` signature (generalized / graded category composition):** standard 2-parameter `Category` (`cat a b -> cat b c -> cat a c`) cannot represent heterogeneous optic kinds (`Join k1 k2`), accumulating index lists (`Append is1 is2`), or 4-parameter type-changing optics. Using an associated type `Out f g` keeps chained `a >>> b >>> c` uniquely typed while unifying functions, `Category` instances, optics, and mixed optic-function chains under a single `>>>`:
  ```cinch
  signature Compose f g
    type Out f g
    (>>>): f -> g -> Out f g

  -- Functions (`a -> [e] b` >>> `b -> [e] c` = `a -> [e] c`) and any `Category`:
  instance Compose (a -> [e] b) (b -> [e] c)
  instance Category cat => Compose (cat a b) (cat b c)

  -- Heterogeneous, indexed, type-changing optics (`Join k1 k2`, `Append is1 is2`):
  instance Compose (IxOptic k1 is1 s t a b) (IxOptic k2 is2 a b c d)
    type Out ... = IxOptic (Join k1 k2) (Append is1 is2) s t c d

  -- Optic >>> plain function (promotes to Getter / Fold):
  instance Compose (IxOptic k is s s a a) (a -> b)
    type Out ... = IxOptic (Join k K_Getter) is s s b b
  ```
  where `type family Join k1 k2` computes the exact lattice join at compile time (`Join K_Lens K_Prism = K_Affine`, `Join K_Affine K_Traversal = K_Traversal`, `Join K_Lens K_Getter = K_Getter`, `Join K_Getter K_Traversal = K_Fold`, `Join K_Traversal K_Setter = K_Setter`).
- **Polymorphic operations via zero-cost sub-kind witnesses `Is k target`:**
  ```cinch
  get:     Is k K_Getter => Optic' k s a -> s -> a                       -- Iso, Lens, Getter
  preview: Is k K_Affine => Optic' k s a -> s -> Option a                -- Iso, Lens, Prism, Affine
  review:  Is k K_Review => Optic' k s a -> a -> s                       -- Iso, Prism
  to-list: Is k K_Fold   => Optic' k s a -> s -> List a                  -- Iso, Lens, Prism, Affine, Traversal, Getter, Fold
  set:     Is k K_Setter => Optic k s t a b -> b -> s %1 -> t            -- Iso, Lens, Prism, Affine, Traversal, Setter
  over:    Is k K_Setter => Optic k s t a b -> (a -> [e] b) -> s %1 -> [e] t
  ```
- **Perceus-exact concrete representations** (no `Applicative`/`Const`/`Identity` boxing; all inline away under specialization):
  - `Lens`: `{ get: s -> a, modify: (a -> [e] b) -> s %1 -> [e] t }` — `%1` lets Perceus mutate uniquely-owned nested records **in place with zero allocations**, falling back to copy-on-write when shared.
  - `Prism`: `{ match: s %1 -> Result t a, build: b -> t }` — returns unmatched `s` linearly as `Err t` without cloning.
  - `Affine`: `{ preview: s -> Option a, modify: (a -> [e] b) -> s %1 -> [e] t }`
  - `Traversal`: `{ fold: (acc -> a -> [e] acc) -> acc -> s -> [e] acc, modify: (a -> [e] b) -> s %1 -> [e] t }`
  - `Setter`: `{ modify: (a -> [e] b) -> s %1 -> [e] t }` | `Getter`: `{ get: s -> a }` | `Fold`: `{ fold: ... }` | `Iso`: `{ to: s -> a, from: b -> t }`
- **Region borrows & dependent-record soundness:**
  - `Lens` / `Affine` lift directly to zero-copy borrows (`borrow-at: Lens s a -> Ref r s -> Ref r a`, `mut-at: Lens s a -> Mut r s -> Mut r a`).
  - Plain functions `f: a -> b` promote to `Getter` on the RHS of `>>>`.
  - Fields referenced by later dependent/proof fields (e.g. `bytes` in `BoundedBytes`) synthesize a **read-only `Getter`**, never a writable `Lens`.
  - Bidirectional resolution resolves concrete record/ADT types with zero dictionary dispatch; optional polymorphic helpers can constrain via compiler-solved `HasField "name" r a` / `HasLens "name" r a`. Precisely:
    - **Field names are overloaded.** Any number of records, in any modules (the prelude's included), may declare the same field name. `e.f` and the `.f` optic segment read the field of the record `e`'s (the source's) type names; a record is never chosen by its field name.
    - **Deferred obligations.** When the operand's type is not known where `e.f` is checked (an unannotated lambda parameter, say), the access is the obligation `HasField "f" r a` with `r` the operand's type and `a` the access's type. It joins the definition's other obligations, and the obligation fixpoint that solves class constraints at the end of the definition solves it as soon as `r` is a record type: `a` takes the field's type and the access is the same direct projection a known type gets. An instance whose context waits on such a type (`Eq (List a)` while `a` comes from a pending access) waits with it rather than failing.
    - **Unresolved at the end of the definition.** If `r` is a type parameter, the definition's signature must state `HasField "f" r a`; that constraint is evidence like any class constraint, the field's getter, and each call with a concrete record supplies the field itself, so after specialisation the call projects directly. If `r` is still undetermined, it is an error naming the field and suggesting an annotation or a `HasField` signature. Top-level definitions are not generalised over inferred `HasField` constraints (they carry signatures); a let-bound local is generalised as any local is, each use checking its own copy with its own obligation.
    - **`HasLens`.** The `.f` optic segment resolves by the source type as `e.f` does (deferred until the source type is known); a `HasLens "f" s a` constraint for optics over a type parameter follows the `HasField` rule, its evidence the field's lens.

#### Parameterized (type-changing) setters and optics (`Optic k s t a b`)

Every writable optic (`Iso`, `Lens`, `Prism`, `Affine`, `Traversal`, `Setter`) natively carries the 4-parameter form `Optic k s t a b` (with 2-parameter aliases `Lens s a = Optic' K_Lens s a` for the monomorphic case and `PLens s t a b`, `PPrism s t a b`, `PTraversal s t a b`, `PSetter s t a b` when writing explicit type-changing signatures):

```cinch
data Box a = { value: a }
data Envelope h b = { header: h, body: b }

-- Type-changing field lenses & record updates:
set .value "hi" (Box { value = 42 })                    -- Box String
Box { ..box, value = "hi" }                             -- Box String
over .body parse-json env                               -- Envelope Header Json
over .inner.body nat-to-string wrapped                  -- Wrapper String (nested!)

-- Type-changing prisms, traversals, and functor setters:
over .Some nat-to-string (Some 42)                      -- Option String
over .Ok nat-to-string res                              -- Result Error String
over .Err wrap-err res                                  -- Result AppError a
over .[] nat-to-string [1, 2, 3]                        -- List String
set (optic/mapped >>> .value) "hi" [Box { value = 1 }]  -- List (Box String)
```

Soundness rules for synthesized type-changing optics:
1. **Record fields (`.field`):** A type parameter `p` of `data R p1 ... pn` may change (`p` → `q`) when setting `.field` **if and only if `p` does not occur in any other field of `R`** (nor in a dependent/refinement constraint). Parameters shared across multiple fields stay fixed:
   - `Envelope h b`: `.body` has type `PLens (Envelope h b) (Envelope h c) b c` (`h` fixed, `b` varies).
   - `data SamePair a = { first: a, second: a }`: `.first` is automatically type-preserving (`Lens (SamePair a) a`), because `second` still holds `a`.
2. **ADT constructors (`.Ctor`):** A type parameter `p` may change through `.Ctor` **if and only if `p` does not occur in any other constructor** of the type (`Option`'s `.Some`, `Result`'s `.Ok` and `.Err` are all type-changing; `EitherSame`'s `.Left` stays type-preserving because `Right` also carries `a`).
3. **Container optics (`.[]` vs `.[k]`):** `.[]` (`Each s t a b`) and `optic/mapped` (`Functor f`) are type-changing because they transform *every* element; single-element indexing `.[k]` (`Ix`) is strictly type-preserving because unvisited elements remain type `a`.
4. **Perceus reuse across type changes:** When `s` and `t` share the same runtime block layout width (e.g. uniform boxed/word representations), Perceus still reuses uniquely-owned `s` in place; when representation width changes (e.g. `Box U8` → `Box U128`), representation specialization allocates `t` cleanly and drops `s`.

#### Indexed optics (`IxOptic k is s t a b`)

Optics carry an optional compile-time index list `is` (`type Optic k s t a b = IxOptic k [] s t a b`), so indexed traversals, folds, setters, affines, and getters (`IxTraversal`, `IxFold`, `IxSetter`, `IxAffine`, `IxGetter`) unify seamlessly with unindexed optics:

- **Container `.[]` carries its natural index:**
  - `List a` / `Array a`: `.[]` is `IxTraversal [Nat] (List a) (List b) a b` (index `Nat`).
  - `HashMap k v`: `.[]` is `IxTraversal [k] (HashMap k v) (HashMap k w) v w` (index `k`).
- **Automatic index preservation and accumulation under `>>>`:**
  - `(>>>): IxOptic k1 is1 s t a b -> IxOptic k2 is2 a b c d -> IxOptic (Join k1 k2) (Append is1 is2) s t c d`.
  - Composing with unindexed optics (`.field`, `.Ctor`) preserves the index unchanged (`[k] ++ [] = [k]`).
  - Composing nested indexed optics accumulates indices cleanly (`[GroupId] ++ [Nat] = [GroupId, Nat]`), and `no-ix` / `reindexed` drop or transform indices explicitly.
- **Indexed operations (`iover`, `ito-list`, `ifold`, `iset`, `ipreview`, `iget`) + zero-cost unindexed fallback:**
  ```cinch
  -- Map traversal with key (also type-changing: HashMap String String -> HashMap String HeaderVal):
  iover .headers.[] (\k v -> parse-header k v) req

  -- List/Array traversal with Nat index:
  iover .items.[].label (\i lbl -> nat-to-string i <> ". " <> lbl) menu

  -- Nested indexed traversal (receives both outer map key and inner list index):
  ito-list .groups.[].members.[].name org              -- List ((GroupId, Nat), String)
  iover .groups.[].members.[].score (\g i s -> ...) org

  -- Unindexed operations accept any indexed optic automatically (dropping `is` at zero cost):
  over .headers.[] string/trim req                     -- ignores key
  to-list .headers.[] req                              -- List String
  ```
- **Concrete Perceus-friendly representations** (same zero-boxing approach):
  - `IxTraversal`: `{ ifold: (acc -> IxTuple is -> a -> [e] acc) -> acc -> s -> [e] acc, imodify: (IxTuple is -> a -> [e] b) -> s %1 -> [e] t }`
  - `IxSetter`: `{ imodify: ... }` | `IxAffine`: `{ ipreview: s -> Option (IxTuple is, a), imodify: ... }` | `IxFold`: `{ ifold: ... }` | `IxGetter`: `{ iget: s -> (IxTuple is, a) }`

#### Diagnostics and LSP autocomplete (first-class requirements)

Optic type errors and IDE tooling are treated as core design constraints, never afterthoughts:

1. **Domain-specific kind and type-change diagnostics (never leak `Is`/`Join` internals):** The checker records the exact segment that weakened an optic's kind or fixed a type parameter and renders targeted, actionable errors:
   - `get .user.contact.Some.email order` → *"cannot `get` through `.user.contact.Some.email`: `.Some` weakens this optic to `Affine` (0 or 1 focus). Use `preview` instead."*
   - `get .users.[].name team` → *"cannot `get` through `.users.[].name`: `.[]` weakens this optic to `Traversal` (0 or more focuses). Use `to-list` instead."*
   - `set (.users.[].name >>> string/to-upper) "X" team` → *"cannot `set` through read-only `Fold`: `string/to-upper` is a `Getter`, not a `Setter`."*
   - `set .bytes b2 bounded` → *"cannot `set` through `.bytes`: field `bytes` is referenced by dependent field `bound`, so `.bytes` is a read-only `Getter`."*
   - `set .first "hi" (SamePair { first = 1, second = 2 })` → *"cannot change field `first` from `Int` to `String`: type parameter `a` of `SamePair a` is also used by field `second`."*
   - `set .[0] "hi" [1, 2, 3]` → *"cannot change element type from `Int` to `String` through single-element index `.[0]`; use `.[]` to transform all elements."*
   - `iover .user.name (\i n -> ...)` → *"optic `.user.name` has no index; use `over` (or compose an indexed optic like `.[]`)."*
2. **Segment-by-segment checking and hover:** `.user.contact.Some.email` is checked step-by-step left-to-right so errors highlight **only** the offending segment (e.g. `.addrss` → *"record `User` has no field `addrss` (did you mean `address`?)"*, or `.Sme` → *"type `Option Contact` has no constructor `Sme` (available: `None`, `Some`)"*). LSP hover on any segment displays that segment's step type and the cumulative optic kind, accumulated index types (e.g. `IxTraversal [GroupId, Nat] Org Member`), and focus type up to that segment.
3. **Full LSP autocomplete (including target-on-the-right calls):**
   - **Parser recovery:** a trailing dot inside an optic path (`.user.` followed by whitespace, `,`, `)`, or EOF) parses as `OpticSeg::Incomplete(span)` so the enclosing call stays structurally intact.
   - **Bidirectional source inference:** the LSP resolves the optic's source type `s` from left context (`order |> set .user.|`, `Order { ..order, user.| }`, `l: Lens Order String = .user.|`) **and** from sibling arguments to the right (`set .user.| "Portland" order`, `map .user.| orders`).
   - **Context-sensitive completions after `.` at intermediate type `T`:**
     - Record `T` → fields (`.address: Address`, `.score: Nat`, flagging dependent-referenced fields as read-only `Getter`).
     - Sum/ADT `T` → constructors (`.Some: Prism`, `.None: Prism`).
     - `Each` / `Ix` containers → `.[]` (`IxTraversal` showing its index type, e.g. `index: String` for `HashMap String v` or `index: Nat` for `List a`) and `.[key]` (`Affine`).

### 5.4 Real `type` aliases and unified `{ x: T | P }` refinements

Draft 0.2 rejected bare type aliases (`type Pairs a = List (a, a)`) and split refinements across two syntaxes (`type Positive = refine (n :: Nat) with 0 < n` vs inline `refined (r /= 0) U128` with magic implicit binder names `r`/`out`).

Draft 0.3 makes `type Name params = Type` a general type alias and unifies refinements into a single expression form `{ x: T | P }` (unambiguous with implicit `{ r: Region }` binders because of `|`):

```cinch
type Pairs a = List (a, a)
type Positive = { n: Nat | 0 < n }

raw-div-u128: U128 -> { d: U128 | d /= 0 } -> U128
count-ones: I128 -> { n: U32 | 0 <= n && n <= 128 }
```

---

## 6. Optional `forall` and visible type application ordering

### 6.1 Optional `forall` and auto-generalization

A leading `forall` is optional on top-level value signatures, constructor signatures, signature/class methods, `foreign` / `prim` / `axiom` declarations, and `effect` operations.

**When `forall` is omitted:**
- Every free lowercase identifier in the signature that does **not** resolve to an in-scope value/function (and is not a module qualifier in `mod/item`) is automatically quantified.
- Kinds (`Type`, `Type -> ... -> Type`, `Row`, `Region`, `Nat` / value index, `Prop`) are inferred from usage, reusing the existing kind-constraint classifier in [`conv_nested_forall_scoped`](file:///home/antigravity/iand675/cinch/seed/src/check.rs#L15805-L15895).
- Because concrete types in Cinch are capitalized (`Int`, `List`, `Bytes`), misspelled concrete type names remain immediate `"unknown type"` errors rather than silently generalizing.
- **In-scope value check:** In dependent signatures such as `Eq (length xs) n`, `length` resolves to an in-scope function and is **not** generalized, while `xs` (if bound) is bound and `n` (unbound) is generalized as an index variable.

**When `forall` is written explicitly:**
`forall` remains supported—and sometimes required—for four purposes:
1. **Higher-rank polymorphism (required):** `(forall a. a -> a) -> (I64, String) -> (I64, String)` cannot be expressed without `forall`, because omitting it generalizes `a` at the top level (rank-1).
2. **Logical quantifiers in `Prop` (required):** `forall (x: Nat). P x` inside propositions (e.g. `(forall x. P x) -> Q`).
3. **Explicit kind/index annotations when usage does not pin a kind (optional):** e.g. `forall (p: Prop). Dec p -> Bool` or body-only index `forall (n: Nat). Unit -> Nat`.
4. **Explicit visible type application (`@`) ordering and specificity (optional):** controlling the exact order of `@T` arguments and marking inferred parameters `{x}` to be skipped by positional `@`.

**Completeness rule when an explicit leading `forall` is present:**
If a signature opens with an explicit top-level `forall`, auto-generalization is **disabled** for that signature—every quantified variable must be listed in the `forall` (either positional or `{inferred}`). This makes an explicit `forall` a complete, compiler-checked contract for the declaration's `@` API and catches variable typos whenever the author opts in to `forall`.

### 6.2 Binder specificity: `Specified` vs `Inferred`

Inside `forall` (and `data` / `signature` headers), each quantified binder has a **specificity** determining whether positional `@T` binds it:

| Binder form | Specificity | Positional `@T`? | Named `@{ x = T }`? |
| --- | --- | --- | --- |
| `a`, `(a: Type)`, `(n: Nat)` in `forall` | **Specified** | Yes | Yes |
| `{a}`, `{r: Region}`, `{e: Row}` in `forall` | **Inferred** | Skipped automatically | Yes |
| Auto-generalized variable (when `forall` omitted) | **Specified** | Yes | Yes |
| `data` / `signature` plain or `(x: K)` param | **Specified** | Yes | Yes |
| `data` / `signature` braced `{x: K}` param | **Inferred** | Skipped automatically | Yes |

This gives library authors ergonomic `@` APIs without forcing callers to write `@_` for ambient regions or effect rows:

```cinch
-- Without explicit forall: positional order is left-to-right first occurrence: `a`, `r`, `e`, `b`
run-with: a -> [IO r, ..e] b

-- With explicit forall: `a` and `b` are positional (`run-with @Int @String`); `r` and `e` are skipped
run-with: forall {r: Region} {e: Row} a b. a -> [IO r, ..e] b
```

### 6.3 Canonical quantifier ordering rules

Every polymorphic declaration has a single deterministic **quantifier order** (independent of kind bucket):

1. **Top-level value / method / `foreign` / `prim` / `effect` op with explicit `forall`:**
   Exact left-to-right order written in the `forall` binder list (including chained `forall a. forall b.` flattened in order).
2. **Top-level value / `foreign` / `prim` / `effect` op with omitted `forall`:**
   Deterministic **left-to-right order of first syntactic occurrence** across the signature:
   - `... =>` constraints (left to right),
   - then arrow domain, effect row `[...]` (labels left to right, then `..e` row tail), and codomain,
   - descending left-to-right into type applications, tuples, and dependent binders.
   *(Variables bound by an inner `forall`, `Sigma`, `exists`, or dependent binder `(x: T) -> ...` are scoped locally and excluded from outer generalization.)*
3. **Data constructors (`data D params ...`):**
   - **Default (constructor omits `forall`):** Type parameters from the `data` header that remain uninstantiated in the constructor's result type come first (in header order, preserving `{...}` `Inferred` specificity), followed by constructor-local unbound variables (existentials and local indices) in left-to-right order of first occurrence.
     - Example: in `data Vec (n: Nat) (a: Type)` with `| Nil: Vec 0 a` and `| Cons: a -> Vec k a -> Vec (k + 1) a`:
       - `Nil`'s header param `n` is instantiated to `0`, so its quantifier list is `[a]` → `Nil @Int : Vec 0 Int`.
       - `Cons` instantiates `n` to `k + 1`, so its quantifier list is `[a, k]` → `Cons @Int @2`.
   - **Explicit constructor `forall`:** When a constructor writes an explicit `forall`, its written binder order governs all constructor-local binders (and if it re-lists header params, overrides their order cleanly, or—simpler—header params always precede constructor-local `forall` binders unless the constructor uses a standalone GADT `forall` listing all free vars).
     - **Recommended rule:** A constructor's explicit `forall` lists **all** quantified variables of that constructor (header params included if referenced) when the author wants custom order; otherwise, if the `forall` only binds fresh existential/index names (the common GADT case `| VCons: forall (k: Nat). a -> Vec k a -> Vec (k + 1) a`), remaining header params precede the constructor's `forall` binders in header order.
4. **Signature / class methods:**
   Signature header parameters come first (in header order, preserving `{...}` specificity), followed by the method's own quantifier order:
   ```cinch
   signature Read a
     parse: String -> Option a
   -- `parse` has quantifier order `[a]` -> `parse @Int "42"`

   signature Functor f
     map: (a -> b) -> f a -> f b
   -- `map` has quantifier order `[f, a, b]` -> `map @List @Int @String`
   ```
5. **Higher-rank / nested `forall`:**
   A nested quantifier (`Bool -> (forall a. a -> a)` or `(forall {r} a. ...)`) carries its own ordered quantifier list; positional `@T` applied after the preceding value arguments instantiates that nested quantifier in order (`pick True @Int 42`).

### 6.4 Call-site `@` syntax and parsing

Type application moves from `parse_postfix` into **`parse_application`** (left-associative alongside value arguments), so both pre-argument and post-argument (higher-rank) type applications parse naturally:

```ebnf
application = prefix, { app_arg } ;
app_arg     = type_arg | named_supply | postfix ;
type_arg    = "@", atomic_type_arg ;   (* ConId, VarId, "_", Int, "(...)", "[...]" *)
named_supply = "@", "{", assignment, { ",", assignment }, "}" ;
```

Examples:
- **Positional type / index application:** `parse @Int "42"`, `id @(List Int) xs`, `replicate @4 0`
- **Wildcard skip:** `map @_ @Int @String f xs` (`@_`) skips one `Specified` parameter and leaves it to unification.
- **Effect row positional argument:** `@[IO r]` or `@[IO r, Cancel r]` works directly because effect rows use `[...]` rather than `{...}` (no collision with `@{ ... }` named supplies!).
- **Higher-rank post-argument application:** `choose True @Int 42` parses as `(choose True) @Int 42` (whereas `f (g @Int)` uses parens to attach `@Int` to an argument).
- **Combined named supply (`@{ ... }`):** Extends existing named capability supply `f @{ r = Read cfg }` to also accept named type, index, row, and region arguments (both `Specified` and `Inferred` binders):
  ```cinch
  run-with @{ r = my-reg, a = Int, cfg = Read my-cfg } x
  ```
  Named arguments in `@{ ... }` may appear in any order and are resolved by binder name against the scheme's named `=>` constraints and quantifiers (`Specified` + `Inferred`); supplying an unknown name or duplicating a binder is a compile error.
- **No collision with as-patterns (`x@pat`):** As-patterns only occur in pattern syntax; `@` type application only occurs in term syntax.

### 6.5 `Scheme` representation and `.cinchif` interface contract

Currently [`Scheme`](file:///home/antigravity/iand675/cinch/seed/src/types.rs#L5129-L5144) stores quantified parameters in separate per-kind vectors (`params`, `con_params`, `idx_params`, `val_params`, `prop_params`, `row_params`, `region_params`), which erases interleaved declaration order.

To support `@` ordering cleanly:
- Add a canonical ordered table to `Scheme`:
  ```rust
  pub enum Specificity { Specified, Inferred }

  pub enum QuantSlot {
      Type(usize),       // index into params
      Con(usize),        // index into con_params
      Idx(usize),        // index into idx_params
      Val(usize),        // index into val_params
      Prop(usize),       // index into prop_params
      Row(usize),        // index into row_params
      Region(usize),     // index into region_params
  }

  pub struct QuantParam {
      pub name: String,
      pub slot: QuantSlot,
      pub specificity: Specificity,
  }
  ```
- `Scheme::quantifiers: Vec<QuantParam>` preserves exact interleaved order and specificity across all kinds without disturbing existing per-kind checking and codegen passes.
- **Interface & ABI contract:** `quantifiers` (names, slots, and specificities) is serialized into `.cinchif` / `.cpk` and hashed into `iface_hash`. Reordering `Specified` binders or renaming binders is a tracked interface change (just like changing parameter order); reordering `Inferred`-only binders does not break positional `@` callers.
- **Diagnostics & docs:** `cinchdoc`, REPL `:type`, and LSP hover display the canonical quantifier order (omitting `forall` when order matches left-to-right first occurrence, and rendering explicit `forall` whenever order differs or `{inferred}` binders are present).

---

## 7. Effects, constraints, auto-thunking, `#[diverges]`, and `main` authority

### 7.1 Square-bracket effect rows (`[...]`)

Effect rows move from arrow-glued braces `->{IO r, Diverge}` to a **prefix square-bracket row** `[...]` directly before the result type. Because Cinch spells list types as `List a` (never `[a]`), `[...]` is completely unambiguous in type position, gives crisp visual grouping, supports commas naturally, and avoids needing extra parentheses around multi-word return types:

```cinch
-- Pure (empty row omitted; explicit `[] T` is equivalent):
map: (a -> b) -> List a -> List b

-- Single and multiple effects:
atomic-load: AtomicI64 -> MemoryOrder -> [MVar] I64
drain: ResultSequencing process/Error => Child -> Stream -> Nat -> [IO r] Result process/Error Nat
fetch-cancellable: Request -> [IO r, Cancel r] Response

-- Polymorphic and open effect rows (`..e` uses existing `Tok::DotDot`):
map-eff: (a -> [e] b) -> List a -> [e] List b
with-io: (a -> [IO r, ..e] b) -> a -> [IO r, ..e] b
```

Curried functions with intermediate effects compose naturally because `A -> [E] B` is simply `A -> ([E] B)`:
- `A -> B -> [E] C` = pure on `A`, performs `E` on `B` (the 99% case).
- `A -> [E1] (B -> [E2] C)` = performs `E1` on `A`, returns a function performing `E2` on `B`.

### 7.2 First-class computation types (`[E] T`) and bidirectional auto-thunking

To eliminate `Unit ->{E} T`, `now ()`, and `\() -> fetch req`, **`[E] T` is itself a first-class computation type** (compiled as `Unit ->{E} T` at the Core/ABI level, zero-cost):

```cinch
-- Effect declarations: no `Unit ->`
effect Counter
  inc: [Counter] Nat
  get: [Counter] Nat

-- Nullary effectful definitions: no `Unit ->`, no dummy `_` parameter
now: [IO r] Timestamp
now = ...

fs-getwd: [IO r] Result fs/Error Path
fs-getwd = ...

-- Higher-order combinators taking deferred computations:
timeout: Duration -> [IO r, Cancel r] a %1 -> [Async r, IO r, Cancel r] Timeout a
```

Cinch's bidirectional type checker handles forcing and suspending automatically while preserving strict direct-style evaluation and zero thunk overhead on direct calls:

1. **Value-expecting position (direct style, default):** a `[E] T` computation **forces immediately**:
   - `let t = now` runs `now` and binds `t: Timestamp`.
   - `case fs/read input of ...` compiles to a direct call (zero closure allocated).
   - Inside `do`, `_ <- inc` and `let n = get` require no `()`.
   - Partial applications (`drain c s : Nat -> [IO r] Result process/Error Nat`) have function type, not `[E] T`, so they never force prematurely.
2. **Computation-expecting position (`[E] T`):** an argument expression is **automatically thunked**:
   - `timeout (seconds 5) (fetch req)` suspends `fetch req` into `\() -> fetch req` without `\() ->` noise.
   - Multi-line `do` blocks work directly:
     ```cinch
     timeout (seconds 5) do
       resp <- fetch req
       decode resp
     ```
   - Passing an already-suspended computation variable (`act: [IO r, Cancel r] a`) passes through with no double-thunking.
   - Linearity (`%1`) and region borrows (`Ref r`) inside auto-thunked arguments are checked identically to explicit closures.
3. **Pure deferred thunks:** `[] T` (explicit empty effect row) denotes a pure 0-argument delayed computation (`Unit ->{} T`) with the same call-site ergonomics:
   ```cinch
   or-else: Option a -> [] a -> a
   x = or-else cached (compute-default input)
   ```

### 7.3 Dropping `using`: Haskell-style `=>` constraints with optional names

`using` is retired as a keyword. Constraints use Haskell-style `C => T` (single constraint) or `(C1, C2, ...) => T` (multiple constraints), with binder names **optional**—written only when the body inspects the capability value directly or wants a named `@{ name = ... }` override:

```cinch
-- Unnamed constraints (the 99% case: classes, proof obligations, capability forwarding):
less: Compare a => a -> a -> Bool
hash-map-lookup: (Hash k, Eq k) => k -> HashMap k v -> Option v
skip-bal: (1 <= depth) => List LToken -> (depth: Nat) -> List LToken

-- Named ONLY when the body actually uses the value (or wants `@{ r = ... }`):
ask: (r: Read a) => a
ask = case r of
  Read x -> x

-- Higher-rank capability callbacks:
run-reader: a -> (Read a => [e] b) -> [e] b
run-reader val action = with (Read val) in action
```

Because `=>` appears only in constraints within types (never in arrows or tuples), `(...) =>` is unambiguously distinguished from tuples/dependent binders `(...) ->` on the token after `)`. Likewise, `with (Read val) in ...` accepts unnamed capability values when no local variable binding is needed.

### 7.4 Evidence-carrying effects (retiring `Io r` vs `IO r`)

Draft 0.2 duplicated every I/O authority across two spellings (`using (io :: Io r) => ... ->{IO r}`), which gets worse when splitting into fine-grained authorities (`Fs r`/`FS r`, `Net r`/`NET r`, `Clock r`/`CLOCK r`).

Because Cinch compiles algebraic effects via Koka-style evidence passing, **an effect label in `[...]` carries its own lexical runtime/handler evidence directly**:

| Position | What lives here | Purity | Examples |
| --- | --- | --- | --- |
| `... =>` | Typeclasses, proof obligations, and **pure** lexical capabilities | Pure (allowed in `par-map`, `STM`, `Prop`) | `Eq k =>`, `(1 <= n) =>`, `(r: Read Config) =>` |
| `[...]` | **Effectful** authorities & algebraic effects (carry lexical evidence/handlers) | Effectful | `[IO r]`, `[Fs r, Net r]`, `[Counter]`, `[Async r, Cancel r]` |

- `Io r` is retired; functions simply declare `[IO r]` (or finer-grained `[Fs r]`, `[Net r]`, `[Clock r]`).
- **Pure capability-capturing factories** (the rare case of a pure function storing a runtime handle in a closure or struct without performing I/O yet) take an explicit `Runtime r` (or `Cap (IO r)`) value or pure `Runtime r =>` constraint:
  ```cinch
  make-client: Runtime r => Config -> Client r
  ```

### 7.5 Compiler-checked row properties (`Direct`, `Concurrent`, `ParSafe`)

Rather than hardcoding *"only `{}` or `{Diverge}`; rigid row variables rejected"* inside `parMap`, Cinch provides a three-level hierarchy of **compiler-checked row properties** (usable as ordinary `=>` constraints over effect rows `e`):

1. **`Direct e`** — every effect in `e` is **tail-resumptive** (every handler clause resumes directly; no `abort`, no continuation capture, no multishot). Safe to cross **FFI callbacks** and cleanup brackets without unwinding foreign frames.
2. **`Concurrent e`** — implies `Direct e`, **plus** every effect's handler evidence/captures satisfy `Share` (thread-safe across OS threads—no thread-affine `Mut` or unsynchronized state). Safe to cross **spawned fibers and concurrent worker pools**:
   ```cinch
   spawn: Concurrent e => Scope r s -> [e] a %1 -> [Async r] Task s e a
   concurrent-map: Concurrent e => (a -> [e] b) -> Array a -> [Async r, ..e] Array b
   ```
   *(Satisfied by `[]`, read-only `Share` effects, `IO r`, `Log`, `MVar`, `Atomic`; statically rejects unhandled `Throw err`, `State s`, or multishot effects unless handled inside the spawned task.)*
3. **`ParSafe e`** — implies `Concurrent e`, **plus** operations are **order-independent / observationally deterministic** (`[]`, read-only `Share` environments such as `Ask Config`, or proven-commutative reductions—never observable `IO` or non-deterministic races). Safe inside **pure deterministic parallelism**:
   ```cinch
   par-map: ParSafe e => (a -> [e] b) -> Array a -> [e] Array b
   par-both: ParSafe e => [e] a -> [e] b -> [e] (a, b)
   ```

**Structural lifting over rows:** Each predicate lifts structurally: `P []` holds, and `P [E, ..e]` holds iff `P E` and `P e`. This removes the rigid-row-variable restriction on generic parallel helpers and lets callbacks freely use local `State`/`Throw` internally as long as they handle them before returning.

### 7.6 Host boundaries (`main`, `foreign export`, `#[test]`) introduce root `IO` (retiring `newIO`)

In Draft 0.2, `newIO ()` is registered as a globally-callable builtin ([`check_decls.rs:979`](file:///home/antigravity/iand675/cinch/seed/src/check_decls.rs#L979-L1005)), which undermines object-capability discipline by letting arbitrary code conjure runtime authority (a potential `unsafePerformIO` backdoor).

In Draft 0.3:
- **User-callable `newIO` is removed.** Pure Cinch code cannot fabricate a root host `IO` runtime.
- **Only host-to-Cinch entrypoint boundaries implicitly introduce root host authority**, instantiating a fresh rigid root region `r`:
  1. **`main`:** Executable entrypoints implicitly receive root host authority (`IO r`, `Async r`, `Cancel r`) from the runtime runner:
     ```cinch
     -- Pure entrypoint:
     main: Int
     main = 0

     -- Effectful entrypoint (host supplies root `IO r`):
     main: [IO r] Int
     main = do
       args <- process/args
       driver-run args
     ```
  2. **`foreign export` (`ccall` / `component`):** When building Cinch libraries for C or Wasm hosts (where there is no `main`), the generated foreign export wrapper acts as a host entrypoint boundary and supplies root host `IO r` evidence on entry from foreign code—while keeping the underlying Cinch function effect-typed (`[IO r]`) for any internal Cinch callers so it cannot be abused as `unsafePerformIO` inside pure Cinch code:
     ```cinch
     foreign export ccall "cinch_process" process-req: Request -> [IO r] I32
     ```
     *(Consistent with §7.5, foreign `ccall` exports require the exported effect row to be `Direct`—unhandled aborting/suspending algebraic effects cannot unwind across a C ABI frame.)*
  3. **`#[test]` entrypoints:** The test harness supplies a scoped test runtime for effectful `#[test]` functions, while pure `#[test]` functions receive none.
- Authority flows strictly top-down from these boundaries (and can be narrowed to sub-authorities like `[Fs r]`, `[Net r]`, `[Clock r]` or mocked via `handle ... with fake-handler` in tests).
- Any low-level escape hatch (e.g. for FFI debugging) must live behind an explicit `unsafe` boundary, never a safe builtin.

### 7.7 Totality, `#[diverges]`, cancellation-guarded concurrency, and `Blocking` FFI

`Diverge` is retired from effect rows: it is a totality/termination property rather than a handleable algebraic effect, and keeping it in `[...]` caused viral `[IO r, Diverge]` noise that not even `timeout` or `cancel` could discharge.

#### Default-total + non-viral `#[diverges]`
- **Total by default:** Every function is termination/productivity-checked unless marked `#[diverges]`. Non-structural terminating functions can attach an explicit measure `#[decreases(expr)]` to stay total.
- **`#[diverges]` (not `partial`):** Named specifically to avoid confusion with Haskell's `partial` (missing pattern matches)—pattern coverage remains 100% enforced everywhere.
  - A `#[diverges]` function is **opaque to the type/proof kernel** (cannot reduce in type indices, cannot be unfolded in `proof`/`Prop`/`justify`), requires a provably inhabited (`Nonempty`) return type so `#[diverges] loop: False` is rejected, and is **non-viral** on ordinary runtime callers.
  - **Viral on request:** `deny(undeclared-diverges)`, on a module or a definition, asks for the viral reading there: a definition that reaches a `#[diverges]` one must carry the marker itself. It is the staged route to a viral marker; the default stays non-viral until the base library's unmarked callers are annotated or proved terminating.
  - Totality is recorded transitively in `.cinchif` so `proof`, `spec`, `#[total]`, `par-map`, and `#[profile "jpl"]` enforce it across module boundaries.

#### JPL Power of 10 run loops
Under `#[profile "jpl"]`, arbitrary `#[diverges]` is rejected, with two explicit, compiler-checked exemptions matching NASA/JPL Rule 2:
1. **Top-level constant-stack run loop:** `#[diverges]` combined with `#[recursion "tail"]` and `#[stack "constant"]` (or guarded `corec`), where every callee invoked within each tick is proved total and bounded:
   ```cinch
   #![profile "jpl"]

   step-tick: State -> [IO r] State   -- total, bounded, #[no-alloc]

   #[diverges]
   #[recursion "tail"]
   #[stack "constant"]
   flight-loop: State -> [IO r] Never
   flight-loop s = flight-loop (step-tick s)
   ```
2. **Scoped cancellable background loop:** A `with-background` / `timeout` / `race` child task that is a constant-stack, bounded-tick, cancellation-guarded loop (below)—shutting down within at most one bounded tick when cancelled, leaving the parent/main thread provably terminating.

#### Cancellation-guarded structured concurrency (no runaway tasks)
Any task passed to a structured-concurrency combinator (`spawn`, `with-background`, `timeout`, `race`) must be guaranteed to stop when its scope cancels:
- **Total tasks (no `#[diverges]` reachable):** always admitted with zero cancellation overhead.
- **`#[diverges]` tasks:** admitted **only** if every reachable unbounded recursive cycle carries the scope's `Cancel r` and **explicitly passes through a `Cancel r` checkpoint** (`poll-cancel`, `sleep-or-cancel`, `recv-or-cancel`, etc.)—a static cycle-guardedness check analogous to `codata` productivity:
  ```cinch
  #[diverges]
  #[recursion "tail"]
  #[stack "constant"]
  background-poller: Config -> [IO r, Cancel r] Unit
  background-poller cfg = do
    poll-cancel
    poll-once cfg
    background-poller cfg

  -- Parent/main thread runs finite work and cancels the background loop; not divergent:
  run-once: Config -> [Async r, IO r, Cancel r] Report
  run-once cfg = with-background (background-poller cfg) do
    handle-request cfg
  ```
  - An uncancellable `#[diverges]` loop (no `Cancel r`, or an unbounded cycle that skips a `Cancel r` checkpoint) is **statically rejected** inside `spawn` / `with-background` / `timeout` / `race`.
  - Because `Cancel r` checkpoints are explicit and in the effect row, Cinch's linear-across-abort check guarantees no `%1` linear handle is leaked at any cancellation point, with zero hidden unwind points.

#### Honest, dischargeable `Blocking` FFI (no GHC `interruptible` / `SIGPIPE` hacks)
GHC's `interruptible` FFI sends `SIGPIPE` (`EINTR`) / `CancelSynchronousIo`, which silently fails on C libraries with `EINTR`-retry loops or mutex waits and risks partial-state corruption. Cinch keeps FFI blocking honest—while ensuring `[Blocking]` is **dischargeable**, not a poison effect:
1. **Stdlib OS I/O** uses non-blocking reactor waits woken by a cancellation fd (`poll`/`kqueue`/`epoll`/`io_uring`), natively providing `[IO r, Cancel r]` without `[Blocking]`.
2. **Host boundaries (`main`, `foreign export`):** Simple synchronous programs or C-ABI exports can accept `[Blocking]` directly (`main: [IO r, Blocking] Int`) when async scheduling/cancellation is not needed.
3. **Discharging `[Blocking]` in async/cancellable code:** Opaque blocking C imports carry `[Blocking]`, which is discharged at the wrapper call site by explicitly choosing an offload strategy:
   - **Blocking-pool offload** (does not stall other fibers; cancellation waits for the C call to return):
     ```cinch
     run-blocking: Concurrent e => [Blocking, ..e] a -> [Async r, ..e] a
     ```
   - **Cancellable offload** (for C libraries with a real interrupt API such as `sqlite3_interrupt` or `PQcancel`; invokes the cancel hook on another thread and joins cleanly before leaving the scope):
     ```cinch
     run-blocking-with-cancel: Concurrent e => [IO r] Unit -> [Blocking, ..e] a -> [Async r, Cancel r, ..e] a
     ```
   - **Abandon-on-cancel offload** (escape hatch for truly uninterruptible C calls inside `timeout`/`race`; returns `None` immediately on cancel while the OS worker finishes in the background—requires owned `Share` captures and return value, statically forbidding `Ref r` borrows to prevent use-after-free; rejected under `#[profile "jpl"]`):
     ```cinch
     run-blocking-or-abandon: Share a => [Blocking] a -> [Async r, Cancel r] Option a
     ```
   *(Raw undischargeable `[Blocking]` is rejected inside cancellable scopes and under `#[profile "jpl"]`, while `run-blocking-with-cancel` with a bounded-latency cancel hook or bounded-timeout polling remains JPL-compatible.)*

### 7.8 Zero-closure `<-?`, local `do` providers, and inline `handle`

#### Direct short-circuiting bind (`<-?`) and local `do` providers
In Draft 0.2, using `do` with `Result` required leaking `using (seq :: ResultSequencing E) =>` into the function's public signature and lowered each `<-` to a dictionary `bind stmt (\x -> rest)` closure chain ([`elab_do`](file:///home/antigravity/iand675/cinch/seed/src/check_terms.rs#L19511-L19570)).

In Draft 0.3:
- **Plain `do` is always direct sequencing** (`ECore::Let`), so inspecting a `Result` or `Option` as data inside `do` is never ambushed by an ambient instance.
- **Short-circuiting bind `<-?`** works inside any `do` block on `Result` or `Option`, leaking nothing into the function signature and lowering **directly to a flat `case`** (zero closures, zero dictionary dispatch, immediate early return with Perceus RC cleanup—matching Rust's `?` without clashing with Cinch's `empty?` identifier suffix):
  ```cinch
  drain: Child -> Stream -> Nat -> [IO r] Result process/Error Nat
  drain c s acc = do
    b <-? child-read c s 4096   -- lowers directly to: case child-read c s 4096 of Err e -> Err e | Ok b -> ...
    if bytes/len b == 0 then Ok acc else drain c s (acc + bytes/len b)
  ```
- **Local provider selection** (`do (Result)`, `do (Option)`, `do (Stm)`) resolves the concrete `Sequencing` instance locally in the body without leaking it into the signature (`do (Result)` and `do (Option)` likewise lower directly to flat `case` chains; generic `Sequencing m =>` stays reserved for functions truly polymorphic over `m`).
- **Effects vs `Result`:** Use `[Throw E]` for cross-call error propagation (composing multiple error types cleanly, converting via `catch` at boundaries) and `Result` + `<-?` / `do (Result)` for data-level error values.

#### Inline `handle ... with Eff`
Inline effect handlers drop the redundant `(handler ... where ...)` wrapper, and omit `return x -> x` when it is the identity:
```cinch
handle body with Throw e
  return x -> Ok x
  throw err resume _ -> Err err

-- First-class handler values still work identically:
handle body with my-handler
```

---

## 8. Surface grammar delta (EBNF excerpt)

```ebnf
file = { inner_attr },
       ( "{", [ top_item, { ";", top_item }, [ ";" ] ], "}"
       | top_item_layout_block ) ;

top_item = root_param_header | declaration ;
root_param_header = "module", "(", mod_param, { ",", mod_param }, ")" ;
mod_param = ( var_id | con_id ), ":", term ;

nested_module_decl = "module", mod_seg, [ "(", mod_param, { ",", mod_param }, ")" ],
                     decl_block ;
decl_block = "{", [ inner_attr_or_decl, { ";", inner_attr_or_decl }, [ ";" ] ], "}" ;

mod_path = mod_seg, { "/", mod_seg } ;
var_path = { mod_seg, "/" }, var_id ;
con_path = { mod_seg, "/" }, con_id ;
op_path  = { mod_seg, "/" }, "(", operator, ")" ;

data_decl = "data", con_id, { binder }, [ ":", term ], { deriving_clause },
            ( "=", [ con_id ], record_fields
            | { "|", ctor_decl } ),
            { deriving_clause } ;
record_fields = "{", [ field_decl, { ",", field_decl }, [ "," ] ], "}" ;
field_decl = { attr }, [ "erased" ], var_id, ":", { attr }, term ;
ctor_decl = { attr }, con_id, ( ":", term | { atomic_type } ) ;

type_alias_decl = "type", con_id, { binder }, "=", term ;
refinement_type = "{", var_id, ":", term, "|", term, "}" ;

codata_decl = "codata", con_id, { binder }, "=", record_fields ;

signature_decl = "signature", con_id, { binder }, decl_block ;
instance_decl  = [ "named" ], "instance", [ var_id, ":" ], term, decl_block ;
effect_decl    = "effect", con_id, [ effect_param ], op_block ;

value_signature = [ modifier ], value_name, ":", term ;
equation = [ modifier ], value_name, { atomic_pattern }, [ "|", term ], "=", term,
           [ "where", local_block ] ;

(* Record construction/update, patterns, and native optics *)
record_expr  = con_path, "{", [ "..", term, "," ], [ rec_entry, { ",", rec_entry }, [ "," ] ], "}" ;
rec_entry    = update_path, "=", term | var_id ;
update_path  = var_id, { ".", optic_seg } ;
optic_expr   = ".", optic_seg, { ".", optic_seg } ;    (* leading OpticDot *)
optic_seg    = var_id | con_id | "[", [ term ], "]" ;
record_pat   = con_path, "{", [ pat_entry, { ",", pat_entry }, [ "," ] ], [ ".." ], "}" ;
pat_entry    = var_id, [ "=", pattern ] ;

(* Constraints, computation types, and effect rows *)
contextual_term = constraint_ctx, "=>", term ;
constraint_ctx  = constraint_item
                | "(", constraint_item, { ",", constraint_item }, ")" ;
constraint_item = [ var_id, ":" ], term ;

comp_type  = effect_row, type_app ;
effect_row = "[", [ effect_label, { ",", effect_label }, [ ",", "..", var_id ]
                  | "..", var_id
                  | var_id ], "]" ;

do_expr      = "do", [ "(", con_path, ")" ], do_block ;
do_statement = "let", local_block
             | pattern, ( "<-" | "<-?" ), term
             | term ;
handle_expr  = "handle", term, "with", ( effect_label, handler_block | term ) ;

application = prefix, { type_arg | named_supply | postfix } ;
type_arg = "@", atomic_type_arg ;
named_supply = "@", "{", assignment, { ",", assignment }, "}" ;

inner_attr = "#![", attr_body, "]" ;
attr       = "#[",  attr_body, "]" ;
```

*(Note: `":"` in the EBNF above denotes tight `Tok::Colon`; spaced `:` in expressions and patterns is `Tok::Op(":")`.)*

---

## 9. Migration & bootstrap strategy (when ready to implement)

Because Cinch is self-hosted (`seed/` in Rust, `compiler/` in Cinch, pinned via `compiler/pins/stage0.lock.json`):

1. **Normative spec update:** Promote this proposal into `specifications/surface-syntax-and-grammar.md`, `specifications/modules-and-compilation-specification.md`, and `specifications/runtime-capabilities-effects-and-sequencing.md`.
2. **Seed frontend & checker:** Implement the v2 lexer (tight `-`/`/`/`:`/`.`), header-triggered layout (with SPJ `{ ; }`), nested modules, unified `data` (ADT shorthand + records/updates/punning), native `.a.b.c` lenses, real `type` aliases & `{ x: T | P }` refinements, default-implicit unnamed `instance`, Haskell-style `=>` constraints, zero-closure `<-?` / local `do` providers / inline `handle`, `[...]` computation types + bidirectional auto-thunking, evidence-carrying effects + host-boundary `IO` (retiring `newIO`), `#[diverges]` / `#[decreases]` + cancellation-guarded structured concurrency + dischargeable `[Blocking]`, `Direct`/`Concurrent`/`ParSafe` row properties, optional `forall`, and `Scheme::quantifiers` + `@` type application in `seed/` first.
3. **Mechanical source migrator:** Write a one-shot AST-driven rewriter in `seed` to mechanically convert `packages/stdlib/`, `compiler/`, `packages/`, `examples/`, and `reference/` snippets (stripping root `module ... where` + 2-space indent, rewriting `::` → `:`, `record` → `data ... = { ... }`, `data ... where` → `|`, `refine`/`refined` → `{ x: T | P }`, `implicit instance Name ::` → `instance`, `using (...) =>` → `(...) =>`, `ResultSequencing` → `<-?`, `Unit ->{E} T` → `[E] T`, dropping redundant `Io r` / `Diverge` / `forall` / `newIO`, adding `#[diverges]` where needed, and lowercasing module paths with `/` qualification).
4. **Self-hosted parity (`compiler/`):** Port `Cinch.Lex.cinch`, `Cinch.Layout.cinch`, `Cinch.Parse.cinch`, `Cinch.Resolve.cinch`, `Cinch.Type.cinch`, `Cinch.Infer.cinch`, and `Cinch.Interface.cinch` to Draft 0.3 with full Stage 3 fixed-point parity.
5. **Single bootstrap epoch:** Cut over `stage0.lock.json` and `library-provider.lock.json` on `main` in one cold 4-stage wave (`tooling/bootstrap.sh check`).
