# Attributes and pragmas: the complete reference

Attributes attach compiler directives to declarations, modules, and decision branches without turning comments into magic syntax. Outer attributes (`#[...]`) annotate the immediately following declaration, constructor, field, or branch, while inner attributes (`#![...]`) sit at the top of a file or nested `module` block to configure policy for the whole module.

Every attribute name must be either compiler-owned (listed below) or a user-defined typed attribute in scope via `meta/attr` (`Table Closed (Attached a)`) or `meta attr`. Unknown attribute names always fail compilation rather than being ignored silently:

| Category | Examples | Enters `.cpk` `iface_hash`? | Checked by compiler? |
| --- | --- | --- | --- |
| **Optimization hints** | `#[inline]`, `#[unroll(4)]`, `#[weight(2000)]` | No | Syntax & placement only |
| **Opaque tooling metadata** | `#[meta(owner = "parser")]` | No | Balanced syntax only |
| **Semantic contracts** | `#[repr(C)]`, `#[no-alloc]`, `#[diverges]`, `#![profile("jpl")]` | Yes | Proven or enforced statically |
| **User-defined typed attributes** | `route: Table Closed (Attached (String, String)) = attr [OnFunction]`, `meta attr route (path: String) on Function` | Yes | Typed Cinch payload & `AttrTarget` position |

For detailed semantics beyond syntax and validation, see [Chapter 15](15-ffi-layout-and-attributes.md) (FFI and primitives), [Chapter 22](22-safety-assertions-and-llvm.md) (safety verification and LLVM lowering), and [Chapter 24](24-type-layout.md) (memory layout and field unpacking).

# Index of compiler-owned names

Every compiler-owned attribute accepted today is grouped below by role. Variant arguments (such as `inline(always)` or `unroll(disable)`) belong to a single attribute name. Unimplemented design spellings are listed separately under [planned and provisional attribute spellings](#planned-and-provisional-attribute-spellings).

## Hints, metadata, and branch weights

| Attribute | Admitted positions | Effect | Interface contract? |
| --- | --- | --- | --- |
| `#[meta(...)]`, `#![meta(...)]` | Module, declaration, constructor, field, clause, arm, guard, `if` | Opaque tooling metadata with no semantic or runtime effect | No |
| `#[weight(n)]` | Function clause, `case` alternative, guard, `if` condition/branch | Assigns decision branch weight `n` (`0..=4294967295`) | No |
| `#[likely]` | Same decision positions as `weight` | Shorthand for weight `2000` | No |
| `#[unlikely]` | Same decision positions as `weight` | Shorthand for weight `1` | No |
| `#[cold]` | Decision positions, or function declaration | Weight `0` on a branch; `cold` entry hint on a function | No |
| `#[inline]`, `#[inline(always\|never)]` | Function, instance or instance method | Discretionary, always, or never-inline hint | No |
| `#[noinline]` | Function, instance or instance method | Equivalent to `#[inline(never)]` | No |
| `#[unroll(N\|disable\|0)]` | Function declaration | Loop-unrolling hint (`N` in `1..=2147483647`, or `disable`/`0`) | No |

## Representation, fields, and foreign boundaries

| Attribute | Admitted positions | Effect | Interface contract? |
| --- | --- | --- | --- |
| `#[repr(...)]` | `data` declarations; fields of a `repr(C)` `data` record | Explicit layout contract | Yes |
| `#[unpack]` | Native `data` record field | Unpacks a monomorphic single-constructor product inline | Yes |
| `#[nounpack]` | Native `data` record field | Retains ordinary boxed/word field representation | Yes |
| `#[byval]` | `foreign import` or `foreign export` | Passes aggregate parameter by value per target C ABI | Yes |
| `#[sret]` | `foreign import` or `foreign export` | Returns aggregate result by value per target C ABI | Yes |
| `#[trust-contract]`, `#[trust-contract("...")]` | `foreign import` (with refined return type) | Trusts a foreign return refinement and records it in `assumptions.declared` (forbidden under `#![profile("jpl")]`) | Yes |

## Safety, totality, and module policy

| Attribute | Admitted positions | Effect | Interface contract? |
| --- | --- | --- | --- |
| `#[recursion("...")]` | Function declaration | Verifies `"none"`, `"tail"`, or `"bounded(b)"` recursion | Yes |
| `#[stack("...")]` | Function declaration | Verifies `"constant"` or `"bounded(b)"` stack growth | Yes |
| `#[no-alloc]`, `#![no-alloc]` (`mem/heap`) | Function declaration or inner module (`OnFunction`, `OnModule`) | Typed `Table Closed (Attached Unit)` attribute verifying 0 bytes allocated on the caller's heap across all unexempted paths (unannotated zero-alloc helpers and non-escaping `heap/fixed` stack scratch pass automatically) | Yes |
| `#[in-place]` (`mem/heap`) | Function declaration (`OnFunction`) | Typed `Table Closed (Attached Unit)` attribute verifying Perceus functional-in-place reuse (1:1 constructor reuse and unaliased consuming updates) | Yes |
| `#[allow-alloc]` (`mem/heap`) | Function declaration or cold branch (`OnFunction`, `OnBranch`) | Typed `Table Closed (Attached Unit)` attribute exempting a setup function inside `#![no-alloc]` or a cold fallback/error branch inside `#[no-alloc]` | Yes |
| `#[global-heap]` (`mem/heap`) | Top-level `Heap` binding (`OnFunction`) | Typed `Table Closed (Attached Unit)` attribute installing a statically initializable `Heap` value as the binary's startup heap (auto-synchronized) | Yes |
| `#[heap-promote Allow\|Warn\|Deny]`, `#![heap-promote ...]` (`mem/heap`) | Function declaration or inner module (`OnFunction`, `OnModule`) | Typed `Table Closed (Attached LintLevel)` attribute controlling heap-promotion diagnostics (`Allow`, `Warn`, `Deny`) | No |
| `#[max-complexity(n)]` | Function declaration | Verifies cyclomatic complexity (branches + 1) ≤ `n` | Yes |
| `#[max-lines(n)]` | Function declaration | Verifies body source-line span ≤ `n` | Yes |
| `#[assert-min(n)]` | Function declaration | Verifies at least `n` runtime `decide` checks | Yes |
| `#[checked-params]` | Function declaration | Verifies every parameter is validated before first use | Yes |
| `#[no-macros]` | Function declaration | Rejects generated-AST (`ExpSite`) provenance in body | Yes |
| `#[no-raw-ptr]` | Function declaration | Verifies no raw pointers/opaque types in signature or body | Yes |
| `#[diverges]` | Function or `foreign` declaration | Marks possible non-termination; non-viral unless `deny(undeclared-diverges)` is in force (requires `Nonempty` return type) | Yes |
| `#[decreases(expr)]` | Recursive function declaration | Specifies an explicit termination measure | Yes |
| `#![deny-warnings]`, `#[deny-warnings]` | Inner module, or function declaration | Promotes in-scope warnings to compile errors | Yes |
| `#![profile("jpl")]` | Inner module | Enforces the module-wide JPL safety profile | Yes |

## Conditional compilation, rewrites, and verification

| Attribute | Admitted positions | Effect | Interface contract? |
| --- | --- | --- | --- |
| `#[when(...)]` | Any top-level declaration | Includes the declaration conditionally against Step-1 `meta/target` | Yes |
| `#[rewrite]`, `#[rewrite(target = ...)]` | Law/equation declaration | Registers a Core rewrite rule in `compiler/RewriteRule` | Yes |
| `#[invariant]`, `#[invariant(target, ...)]` | `machine` property, or top-level function declaration | Registers a safety invariant across reachable `machine` or `Mut` states | Yes |
| `#[liveness]`, `#[liveness(target, ...)]` | `machine` property, or top-level function declaration | Registers a temporal liveness property checked under fairness | Yes |
| `#[recurrence]`, `#[recurrence(target, ...)]` | `machine` property, a top-level function declaration naming a machine, or a predicate naming a recursive definition | Registers a `[]<> P` recurrence property (`P` holds infinitely often on every fair run) | Yes |
| `#[refines]`, `#[refines(Concrete, Abstract, ...)]` | `machine` property, or top-level projection function | Asserts stuttering refinement against an abstract `machine` | Yes |

## Instrumentation, capabilities, deriving, and lints

| Attribute | Admitted positions | Effect | Interface contract? |
| --- | --- | --- | --- |
| `#[capability]` | `data` declarations | Marks the type as a lexical capability usable with `=>`, `with`, and `@{...}` | Yes |
| `#[wrappable]` | Exported function declaration | Preserves linker/thunk hookability across modules for `compiler/WrapFn` | Yes |
| `#[allow-wrap]` | Verified `machine` or `#[rewrite]` function | Permits `Around` AOP wrappers to target a verified function | Yes |
| `#[no-instrument]` | Function declaration | Forbids `compiler/WrapFn` wrappers on critical or re-entrant functions | Yes |
| `#[constant-time]` | Function declaration | Implies `#[no-instrument]` and rejects `[Telemetry]` sinks in the body | Yes |
| `#[lsp-badge("...")]` | `meta lattice` declaration | Renders converged non-bottom lattice values as inline editor badges | No |
| `#[delegate(Sig)]` | Single-field `data` / `newtype` declaration | Delegates `Sig` instance methods to the wrapped inner type | Yes |
| `#[role(r1, ...)]` | `data` / `record` / `opaque` declaration | Declares type-parameter coercion roles (`nominal` / `_`, `representational`, `phantom`) verified for `ReprInto` / `retype` (omitted defaults to `nominal`; see [Chapter 34](34-generic-conversions.md)) | Yes |
| `#[derive(C, ...)]` | `data` declaration | Same as a `deriving (C, ...)` clause: one `compiler/DeriveRequest` row per class | No (the derived instances are) |
| `#[json(option, ...)]` | `data` declaration | Options of the built-in `ToJSON`/`FromJSON` derivers (`field_label`, `sum`, `omit_nothing`, ...), also the request's `options`; an unknown option is an error | No (the derived instances are) |
| `#[json(flatten)]` | Record field | Marks the field flattened for a JSON deriver; it reads the attribute from `meta/fields.attrs` | No |
| `#[allow(...)]`, `#[warn(...)]`, `#[deny(...)]` | Module or declaration | Suppresses, warns on, or escalates non-allocator lints and diagnostics (such as `redundant-diverges`, `undeclared-diverges`, `redundant-pattern`, `meta-cartesian`; allocator contracts use `mem/heap`'s `#[allow-alloc]` and `#[heap-promote Allow\|Warn\|Deny]`) | No |
| `#[fmt-skip]` | Declaration | Leaves formatting untouched for the annotated declaration when running `cinch fmt` | No |
| `#![module-scc("...")]` | Module (inner) | Groups mutually dependent modules under one shared layer name when checking module-boundary lints | No |

## Relational `meta` tables and lattices

| Attribute | Admitted positions | Effect | Interface contract? |
| --- | --- | --- | --- |
| `#[key(col1, ...)]` | `meta table` declaration | Declares the table's primary key columns | Yes |
| `#[check(pred, msg)]` | `meta table` declaration | Enforces a row-level invariant on every inserted row | Yes |
| `#[foreign-key(col -> table.col)]` | `meta table` declaration | Enforces referential integrity against another table | Yes |
| `#[private]` | `meta table` / `meta lattice` | Restricts visibility of the table or lattice to its defining module | Yes |
| `#[check-conflicts]` | `meta lattice` declaration | Turns conflicting writes on the same key into `E-META-CONFLICT` errors | Yes |
| `#[widen-after(n)]` | `meta lattice` declaration | Applies the lattice `widen` operator after `n` iterations (default `8`) | Yes |
| `#[meta-limit(...)]` | `meta table` / `meta lattice` / `meta rule` | Overrides iteration or row-count bounds (`max_iterations`, `max_rows_per_table`) | No |
| `#[materialize]` | `meta rule` / query | Forces materialization of an intermediate relation | No |
| `#[unchecked-lattice]` | `meta lattice` declaration | Accepts a custom recursive lattice without automated law discharge | Yes |
| `#[allow(meta-cartesian)]` | `meta rule` declaration | Suppresses `W-META-CARTESIAN` on an intentional cross-join | No |

# Syntax and attachment

Outer attributes open with `#[` and inner module attributes open with `#![`. The attribute name must immediately follow the opening bracket (`#[ name]` is rejected). Arguments may follow the name immediately in parentheses (`#[name(...)]`), with a compact `=` (`#[name=literal]`), or separated by spaces as a standard Cinch expression (`#[name Expr]` / `#![name Expr]`):

```text
#[inline]
#[inline(always)]
#[unroll(4)]
#[weight(2000)]
#[weight=2000]
#[recursion("tail")]
#[repr(C, align(16))]
#[meta(owner = "parser", revision = 1)]
#[heap/no-alloc]
#[heap-promote Deny]
#[heap/heap-promote heap/Warn]
#[route Get "/users"]
#[foo Opts { x = 1 }]
#![profile("jpl")]
#![deny-warnings]
```

An attribute name consists of ASCII alphanumerics, `_`, `'`, `.`, `/`, and `-`, and may not begin or end with `.`, `/`, or `-`. Malformed syntax is rejected during lexing:

| Written | Lexer diagnostic |
| --- | --- |
| `#[ weight(2)]` | `an attribute needs a name` |
| `#[/foo]` or `#[foo/]` | `an attribute needs a name` |
| `#[weight = 2000]` | `unterminated attribute` |
| `#[!x]` | `an attribute needs a name` |
| `#[inline` | `unterminated attribute` |

Four argument forms are lexed:

1. **Bare:** `#[name]` or `#![name]`, with no arguments.
2. **Parenthesized:** `#[name(...)]`, balanced text inside parentheses; quoted strings are scanned opaquely so `)` inside a string does not close the attribute.
3. **Compact `=`:** `#[name=literal]`, an attached `=` tail up to `]` (no spaces around `=`). Reaches the same validators as parenthesized arguments, except where parentheses are explicitly required (such as `#[repr(...)]`).
4. **Space-applied expression:** `#[name Expr]` or `#![name Expr]`, capturing a balanced Cinch expression (tracking nested `()`, `[]`, `{}`, and `"..."` strings) up to the closing `]` (for example `#[heap-promote Deny]`, `#[route Get "/users"]`, `#[foo (Bar 1)]`, `#[foo Opts { x = 1 }]`, or `#![profile "jpl"]`). Writing `=` after whitespace (`#[weight = 2000]`) remains rejected as `unterminated attribute`.

## Attachment positions

Attributes may sit on the line immediately above their target; layout separators introduced by the newline are ignored. Placement rules are enforced by the checker:

| Position | Placement | Admitted compiler-owned names & `AttrTarget` |
| --- | --- | --- |
| Module (inner) | At top of file (implicit root module) or start of nested `module` block | `meta`, `profile`, `deny-warnings`, `allow`, `warn`, `deny`, `module-scc`, plus `OnModule` typed attributes (e.g. `mem/heap`'s `#![no-alloc]`, `#![heap-promote Deny]`) |
| Nested module (outer) | Before `module name` | `meta`, `when` |
| Declaration | Before signature or declaration | `meta` (any); `when` (top-level); `fmt-skip`, `allow`, `warn`, `deny` (any); `repr`, `capability`, `delegate` (`data`); `inline`, `noinline` (functions, instances and instance methods); `unroll`, `cold`, safety assertions, `diverges`, `decreases`, `wrappable`, `allow-wrap`, `no-instrument`, `constant-time` (functions); `invariant`, `liveness`, `recurrence`, `refines` (top-level contract or projection functions naming their target); `byval`, `sret`, `diverges` (`foreign`); `trust-contract` (`foreign import`); `rewrite` (rewrite rules); plus `OnFunction`/`OnType`/`OnInstance` typed attributes (e.g. `mem/heap`'s `no-alloc`, `in-place`, `allow-alloc`, `global-heap`, `heap-promote`) |
| Machine property | Inside `machine` block before property | `invariant`, `liveness`, `refines`, `meta` |
| Meta declaration | Before `meta table`, `meta lattice`, or `meta rule` | `key`, `check`, `foreign-key`, `private`, `check-conflicts`, `widen-after`, `meta-limit`, `materialize`, `unchecked-lattice`, `lsp-badge`, `allow(meta-cartesian)` |
| Constructor | Before a `data` constructor | `meta`, plus `OnConstructor` typed attributes |
| Record field | Before the field name or before its type | `meta`, `unpack`, `nounpack`; `repr(align(N))`, `repr(packed)`, `repr(packed(N))` (on `repr(C)` `data` records only); plus `OnField` typed attributes |
| Function clause | Between function name and patterns | `meta`, `weight`, `likely`, `unlikely`, `cold`, plus `OnBranch` typed attributes (e.g. `mem/heap`'s `#[allow-alloc]`) |
| `case` alternative | Before the pattern or arm expression | `meta`, `weight`, `likely`, `unlikely`, `cold`, plus `OnBranch` typed attributes (e.g. `#[allow-alloc]`) |
| Guard | Immediately after `\|` | `meta`, `weight`, `likely`, `unlikely`, `cold`, plus `OnBranch` typed attributes (e.g. `#[allow-alloc]`) |
| `if` condition | Immediately after `if` | `meta`, `weight`, `likely`, `unlikely`, `cold` |
| `if` branch | Before the `then` or `else` expression | `meta`, `weight`, `likely`, `unlikely`, `cold`, plus `OnBranch` typed attributes (e.g. `#[allow-alloc]`) |

<a id="metadata-and-macro-owned-attributes"></a>
# Metadata and user-defined attributes

## `#[meta(...)]`

`#[meta(...)]` accepts arbitrary balanced payload text at every attachment position (including `codata` observations), stores nothing in the interface contract, and emits nothing to code generation.

- Two `#[meta]` attributes on the **same construct** are rejected as a duplicate attribute name.
- Separate positions on one definition (for example, on the signature and on an equation, or repeated at the top of a module) are distinct attachment sites.
- Dotted names like `#[meta.reader(...)]` are **not** implicitly inside `meta`; they are rejected unless declared with `meta attr`.

<!-- cinch:run exit=0 -->
```cinch
#![meta(tool = "indexer")]

#[meta(kind = "sum")]
data T
  | #[meta(tag = "a")] A
  | B

#[meta(record = true)]
data P = {
  #[meta(unit = "bytes")] x: I64,
  y: I64,
}

#[meta(signature = "size")]
signature Size a
  size: a -> Int

codata Stream = {
  #[meta(observation = "head")] head: I64,
}

g: T -> Nat
g #[meta(clause = "a")] A = 0
g B = 1

f: T -> Nat -> Nat
f t n =
  case t of
    #[meta(note = "first")] A ->
      if #[meta(note = "cond")] n == 0 then #[meta(note = "then")] 1 else 2
    B -> case n of
      #[meta(guard = "pass")] k | #[meta(guardnote = "nz")] k > 0 -> k
      _ -> 0

main: Int
main = 0
```

<a id="macro-owned-attributes"></a>
<a id="user-defined-attributes-meta-attr"></a>
## User-defined typed attributes (`meta/attr` and `meta attr`)

Libraries and frameworks often need custom, compiler-checked annotations—such as HTTP route bindings, audit tags, or codec options—without adding bespoke compiler syntax. In Cinch, a typed attribute is an ordinary top-level `Table Closed (Attached a)` value constructed with `attr` or `attr-defaults` from [`meta/attr`](../library/meta/attr.md):

| Constructor / type | Signature | Role |
| --- | --- | --- |
| `attr` | `forall a. List AttrTarget -> Table Closed (Attached a)` | Declares an attribute carrying payload `a` on the listed `AttrTarget` positions (`#[flag]` supplies `()` when `a` is `Unit`; payloads use space-applied Cinch expressions such as `#[heap-promote Deny]` or `#[route Get "/users"]`, or parenthesized `#[route("GET", "/users")]`). |
| `attr-defaults` | `forall a. a -> List AttrTarget -> Table Closed (Attached a)` | Declares a record-valued attribute with `defaults`, so `#[cfg(flatten = True)]` desugars to `{ ..defaults, flatten = True }` and bare `#[cfg]` desugars to `defaults`. |
| `AttrTarget` | `OnFunction \| OnType \| OnField \| OnConstructor \| OnModule \| OnInstance \| OnBranch` | Admitted declaration, member, module, or branch (`if` branch, `case` arm, guard, clause) positions for the attribute. |
| `Attached a` | `{ target: Symbol, module: ModulePath, span: Span, member: Option String, value: a }` | One validated attachment row (`member` holds `Some "FieldOrCtor"` on `OnField` / `OnConstructor` sites and `None` on declarations, modules, or branches). |

<!-- cinch:run exit=0 -->
```cinch
import data/query as query
import data/table (Closed, Table)
import meta/attr (Attached, OnConstructor, OnFunction, OnType, attr, attr-defaults)

data CodecOpts = {
  rename: String,
  flatten: Bool,
} deriving (Eq)

default-codec: CodecOpts
default-codec = CodecOpts { rename = "camel", flatten = False }

audit: Table Closed (Attached Unit)
audit = attr [OnFunction]

route: Table Closed (Attached (String, String))
route = attr [OnFunction]

codec: Table Closed (Attached CodecOpts)
codec = attr-defaults default-codec [OnType]

wire-tag: Table Closed (Attached String)
wire-tag = attr [OnConstructor]

#[codec(flatten = True)]
data UserPayload = { uid: Int }

data Event
  | #[wire-tag("created")] Created Int
  | #[wire-tag("deleted")] Deleted Int

#[audit]
#[route("GET", "/users")]
list-users: Int -> Int
list-users n = n + 1

main: Int
main =
  let has-get = query/any? $ do
        r <- route
        query/guard (r.value == ("GET", "/users"))
        pure r.target
      has-flat = query/any? $ do
        c <- codec
        query/guard (c.value.flatten && c.value.rename == "camel")
        pure c.target
      has-ctor = query/any? $ do
        t <- wire-tag
        query/guard (t.member == Some "Created" && t.value == "created")
        pure t.value
  in if has-get && has-flat && has-ctor && list-users 41 == 42 then 0 else 1
```

Key guarantees of `meta/attr` bindings:

- **Ordinary module scoping:** Attributes resolve through normal Cinch `import` and `export` lists rather than a global namespace. If two modules export attributes with the same short name (`a/tag` and `b/tag`), qualify them at attachment sites (`#[a/tag 42]`, `#[b/tag "hello"]`, `#[heap/no-alloc]`, or `#[a.tag(42)]`). Standard library allocator attributes (`mem/heap`'s `no-alloc`, `in-place`, `allow-alloc`, `global-heap`, `heap-promote`) use this exact mechanism, so a user-defined `no-alloc` table in another module never collides with `mem/heap/no-alloc`.
- **Target and payload checking:** Attaching an attribute outside its `AttrTarget` list or passing a payload of the wrong type fails compilation immediately.
- **Sealed against forgery:** Because `attr` and `attr-defaults` return `Table Closed (Attached a)`, external modules cannot inject forged rows with `meta insert`. Both compile-time `meta insert` rules and runtime `Query` comprehensions can query the table directly without startup initialization.
- **No shadowing:** Compiler-owned validation always runs first, so a user-defined attribute never weakens or overrides built-in attribute rules.

<!-- cinch:reject contains="OnFunction" -->
```cinch
import data/table (Closed, Table)
import meta/attr (Attached, OnFunction, attr)

audit: Table Closed (Attached Unit)
audit = attr [OnFunction]

#[audit]
data NotAFunction = { x: Int }

main: Int
main = 0
```

<!-- cinch:reject contains="Int" -->
```cinch
import data/table (Closed, Table)
import meta/attr (Attached, OnFunction, attr)

port: Table Closed (Attached Int)
port = attr [OnFunction]

#[port("not-an-int")]
serve: Int -> Int
serve x = x

main: Int
main = serve 0
```

### Legacy `meta attr` declaration syntax

The declarative `meta attr` form remains supported for rules written against `meta/attrs` and `attr/<name>` tables:

```cinch
meta attr route (method: String, path: String) on Function
meta attr codec (style: String) on Type
```

Each `meta attr` registers `#[name(...)]` completions in `cinch lsp` and populates `attr/<name>` (with `target`, `module`, `span`, `field`, and one column per declared parameter) alongside `meta/attrs`. New packages should prefer `meta/attr` (`Table Closed (Attached a)`) so attribute schemas, imports, and default records use ordinary Cinch types and functions.

# Branch weights: `weight`, `likely`, `unlikely`, and `cold`

Branch weights express relative ratios within a single decision point (`0..=4294967295`). Weight `0` means negligible likelihood, never unreachability; the compiler never deletes a `0`-weighted branch.

| Spelling | Arguments | Assigned weight |
| --- | --- | --- |
| `#[weight(n)]`, `#[weight=n]` | Unsigned 32-bit integer literal | `n` |
| `#[likely]` | None | `2000` |
| `#[unlikely]` | None | `1` |
| `#[cold]` (decision position) | None | `0` |
| `#[cold]` (function declaration) | None | Marks function entry `cold` in LLVM |

Placement forms inside a function:

```cinch
choose #[weight(2000)] True = 1
choose #[weight(1)] False = 0

result = case flag of
  #[likely] True -> 1
  #[unlikely] False -> 0

result = if #[likely] flag then 1 else 0
result = if flag then #[weight(2000)] 1 else #[weight(1)] 0
```

Key rules:

- **`if` shorthand:** `if #[weight(w)] cond then a else b` assigns weight `w` to the true branch and defaults the false branch to `1` (unless `else` carries its own weight). Annotating both the condition and the `then` branch is rejected.
- **All-or-nothing per decision point:** Partially annotating a decision drops all weights at that decision and emits `incomplete-branch-weights` (promoted to an error under `#![deny-warnings]` or `#![profile("jpl")]`). A guard weight does not cover unannotated outer alternatives.
- **Overlapping clauses:** When a weighted clause reaches multiple decision paths (via wildcards, or-patterns, or guard fallthrough), the compiler reports an informational `incoherent-weights` notice and sums reachable clause weights per compiled column. See [Chapter 12](12-rewrites-and-optimization.md) for how optimizer passes preserve or rescale weights.

<!-- cinch:run exit=0 -->
```cinch
classify: Bool -> Int
classify flag = case flag of
  #[likely] True -> 42
  #[cold] False -> 7

choose: Bool -> Int
choose #[weight(2000)] True = 42
choose #[weight(1)] False = 7

guarded: Bool -> Nat -> Int
guarded flag n = case flag of
  #[weight(2000)] True | #[likely] n == 0 -> 42
  #[weight(2000)] True -> 7
  #[weight(1)] False -> 7

main: Int
main = if classify False == 7 && choose True == 42 && guarded True 0 == 42 then 0 else 1
```

Common rejections:

| Written | Diagnostic summary |
| --- | --- |
| `#[weight(2)]` on a function declaration | `#[weight]` annotates decision alternatives, not function declarations (write clause weights between name and patterns). |
| `#[weight(4294967296)]` or `#[weight(x)]` | Weight must be a non-negative 32-bit integer literal. |
| `#[likely(1)]`, `#[unlikely(1)]`, `#[cold(1)]` | Takes no arguments. |
| `#[likely] #[weight(2000)]` on one outcome | One alternative carries at most one weight. |

# Function optimization hints: `inline`, `noinline`, `unroll`, and `cold`

Function hints guide optimization without changing a function's type or `iface_hash`.
They are rejected on `foreign` declarations.

| Spelling | Meaning | LLVM IR lowering |
| --- | --- | --- |
| `#[inline]` | Discretionary inline hint | `inlinehint` |
| `#[inline(always)]` | Force/strong inline hint | `alwaysinline` |
| `#[inline(never)]`, `#[noinline]` | Prevent inlining | `noinline` |
| `#[unroll(N)]` (`1 <= N <= 2147483647`) | Unroll loop by factor `N` | `!{!"llvm.loop.unroll.count", i32 N}` on loop back-edges |
| `#[unroll(disable)]`, `#[unroll(0)]` | Disable loop unrolling | `!{!"llvm.loop.unroll.disable"}` on loop back-edges |
| `#[cold]` | Mark function entry unlikely | `cold` |

An instance hint sets the default for all of its methods. Override it on a
method signature or equation to change just that implementation. The
override covers every clause, even if the methods appear in a different
order from the class signature.

<!-- cinch:run exit=42 -->
```cinch
signature Score a
  points: a -> Int
  bonus: a -> Int

#[repr(transparent)]
data Count = { raw-count: Int }

#[inline(always)]
instance Score Count
  points count = count.raw-count
  #[noinline]
  bonus count = count.raw-count + 2

main: Int
main = points (Count { raw-count = 20 }) + bonus (Count { raw-count = 20 })
```

Inlining requires a known callee and an available body. Nested
instances can unfold repeatedly at different types. For a recursive
method the compiler can leave a call where unfolding would repeat the
same method at the same type.

Rules:

- **One hint per family per function** across its signature and equations combined: combining `#[noinline]` with `#[inline(never)]`, or `#[unroll(4)]` with `#[unroll(disable)]`, is an error.
- **`#[unroll]` details:** Accepts a non-negative integer literal up to `2147483647` (`i32::MAX`) or the keyword `disable`. `#[unroll(0)]` normalizes to `disable` (since `llvm.loop.unroll.count` of `0` is invalid). It never unrolls at the Core level and is accepted as a no-op on loop-free functions.

<!-- cinch:reject contains="one function carries one inline hint" -->
```cinch
#[noinline]
#[inline(never)]
keep: Int -> Int
keep x = x

main: Int
main = 0
```

<!-- cinch:run exit=0 -->
```cinch
#[inline]
a: Int -> Int
a x = x + 1

#[inline(always)]
b: Int -> Int
b x = x + 2

#[noinline]
c: Int -> Int
c x = x + 3

#[cold]
d: Int -> Int
d x = x + 4

#[unroll(4)]
sum-to: Nat -> Nat -> Nat
sum-to acc n = if n == 0 then acc else sum-to (acc + n) (n - 1)

#[unroll(disable)]
e: Int -> Int
e x = x + 5

main: Int
main = if a 0 == 1 && b 0 == 2 && c 0 == 3 && d 0 == 4 && sum-to 0 3 == 6 && e 0 == 5 then 0 else 1
```

Compact `=` syntax reaches the same validators for single-argument hints and assertions:

<!-- cinch:run exit=0 -->
```cinch
#![meta(owner = "examples")]

#[inline(always)]
#[meta(reason = "compact argument form")]
answer: Int
answer = 42

#[recursion="none"]
double: Int -> Int
double x = x + x

main: Int
main = if #[weight=2000] double answer == 84 then 0 else 1
```

Hint argument and placement rejections:

| Written | Diagnostic summary |
| --- | --- |
| `#[inline(sometimes)]` | `#[inline]` takes no argument, `(always)`, or `(never)`. |
| `#[noinline(always)]` | `#[noinline]` takes no arguments. |
| `#[unroll(2147483648)]` | Count exceeds `2147483647` (`i32::MAX`). |
| `#[unroll(always)]` | Takes a natural number or `disable`. |
| `#[unroll(4)]` and `#[unroll(disable)]` on one definition | One function carries at most one unroll hint. |
| `#[inline]` or `#[unroll(4)]` on a `case` alternative or `foreign` declaration | Function-declaration hint only. |

# Repr: every current variant

`#[repr(...)]` is a semantic layout contract recorded in the module interface. Combine compatible modifiers inside one attribute (`#[repr(C, packed(2))]`); writing two `#[repr]` attributes on one declaration is a duplicate-name error.

| Variant | Admitted target & constraints | Effect |
| --- | --- | --- |
| `unboxed` | Single-constructor `data` type with one supported runtime field | Construction and matching operate directly on the payload word |
| `niche` | Closed monomorphic `data` declaration whose constructors fit a single-word niche plan | Requires single-word niche fusion (also applied automatically when eligible); see [How memory layout works](31-memory-layout.md#automatic-niche-fusion-and-reprniche) |
| `value` | Single-constructor `data` record whose fields are all POD (scalars, pointers, `#[repr(value)]`, `FixedArray`) | Inline non-refcounted multi-word value layout (`i64`, `{ i64, i64 }`, or indirect/`sret`); combines with `C`, `align(N)`, and `packed(N)` |
| `C` | Single-constructor `data` record or product; no arguments | Source-order represented fields with C alignment and padding |
| `transparent` | Single-constructor `data` type with one represented non-erased field; combines with no other `repr` choice | Identical size, alignment, and ABI layout to that field |
| `align(N)` | Nonzero power-of-two `u64`; cannot lower natural alignment | Raises aggregate alignment or field alignment (on `repr(C)` `data` records) |
| `packed` | No arguments (alias for `packed(1)`) | Caps field placement alignment at `1` |
| `packed(N)` | Nonzero power-of-two `u64` | Caps effective field placement alignment at `N` |
| `u8`, `u16`, `u32`, `u64` | Multi-constructor closed `data` declarations only; combines with no other choice | Records a fixed discriminant width of 1, 2, 4, or 8 bytes in the interface (native payload stays `uniform-word`) |

Combination rules:

- `C` combines with `align(N)` or `packed`/`packed(N)`.
- `packed` and aggregate `align(N)` conflict.
- `transparent` and fixed discriminants (`u8`..`u64`) combine with nothing.
- Field-level `repr(align(N))`, `repr(packed)`, and `repr(packed(N))` are admitted only on non-erased fields of `#[repr(C)]` `data` records. Writing a field modifier before the field name and before its type merges into one attribute list, so repeating it in both positions is a duplicate error.
- `open data` declarations cannot use `#[repr(C)]`, `#[repr(niche)]`, or fixed `#[repr(u8..u64)]` because downstream modules may add constructors until the type is sealed.

On native `data` records, `#[unpack]` stores the fields of a monomorphic single-constructor product inline, while `#[nounpack]` keeps the ordinary field representation. See [Type layout](24-type-layout.md#unpacking-a-record-field) for eligibility rules, byte offsets, packed-borrow restrictions, and FFI admission.

<!-- cinch:run exit=0 -->
```cinch
#[repr(C)]
data Aligned = {
  #[repr(align(16))] a: I64,
  b: I64,
}

#[repr(C, packed(2))]
data Packed = {
  a: I64,
  b: I64,
}

#[repr(transparent)]
data Wrapper = {
  value: I64,
}

#[repr(u8)]
data Kind | First | Second

#[repr(C, packed)]
data Word | Word I64 I64

main: Int
main = 0
```

Common `#[repr]` rejections:

| Written | Diagnostic summary |
| --- | --- |
| `#[repr]` or `#[repr()]` | Requires at least one representation. |
| `#[repr=C]` | Must use parentheses: `#[repr(...)]`. |
| `#[repr(Rust)]` | Unknown representation name. |
| `#[repr(align(0))]`, `#[repr(align(3))]` | Alignment must be a nonzero power of two. |
| `#[repr(C, align(4))]` on `I64` fields | `align(N)` can only raise natural alignment (here `8`). |
| `#[repr(C, packed, align(8))]` | `packed` and `align(N)` conflict. |
| `#[repr(transparent)]` with 2 represented fields | Requires exactly one represented field. |
| `#[repr(u16)]` on a `data` record | Single-constructor records have no constructor discriminant. |
| `#[repr(C)]` on multi-constructor `data` | `C`/`align`/`packed` apply to single-constructor layouts; use `u8`/`u16`/`u32`/`u64` for fixed discriminants. |
| `#[repr(C)]` on `codata`, `open data`, constructor, or `case` arm | Only attaches to closed `data` declarations. |
| Field `repr(...)` on non-`repr(C)` record or erased field | Only non-erased fields of `repr(C)` `data` records admit field `repr` modifiers (`align`/`packed` only). |

# Safety assertions

Twelve assertion names attach to function declarations (or top-level `Heap` bindings for `#[global-heap]`, at most one of each per definition). The allocator contracts (`no-alloc`, `in-place`, `allow-alloc`, `global-heap`, and `heap-promote : Table Closed (Attached LintLevel)`) are normal sealed `meta/attr` Datalog tables exported by `mem/heap`—import them directly (`import mem/heap (no-alloc, in-place, allow-alloc, heap-promote, Allow, Warn, Deny)`) or qualify them (`import mem/heap as heap`, `#[heap/no-alloc]`, `#[heap/heap-promote heap/Deny]`). The checker records every verified assertion in the module's `.cpk` v1 interface and hashes it into `iface_hash`. See [Chapter 22](22-safety-assertions-and-llvm.md) and [Chapter 25](25-allocators.md) for the proof procedures, manifest format, and LLVM IR lowering.

| Spelling | Argument grammar | Recorded interface fact |
| --- | --- | --- |
| `#[recursion("none")]` | Exact string `"none"` | `recursion=none` |
| `#[recursion("tail")]` | Exact string `"tail"` | `recursion=tail` |
| `#[recursion("bounded(b)")]` | `"bounded(n)"` (`n` natural number or parameter/index name) | `recursion=bounded(b)` |
| `#[stack("constant")]` | Exact string `"constant"` | `stack=constant` |
| `#[stack("bounded(b)")]` | `"bounded(n)"` (same grammar) | `stack=bounded(b)` |
| `#[no-alloc]` / `#![no-alloc]` (`mem/heap`) | `Unit` (bare) | `no-alloc` |
| `#[in-place]` (`mem/heap`) | `Unit` (bare) | `in-place` |
| `#[allow-alloc]` (`mem/heap`) | `Unit` (bare; `OnFunction` or `OnBranch`) | `allow-alloc` |
| `#[global-heap]` (`mem/heap`) | `Unit` (bare; top-level `Heap` binding) | `global-heap` |
| `#[heap-promote Allow\|Warn\|Deny]` (`mem/heap`) | `LintLevel` (`Allow`, `Warn`, `Deny`; `OnFunction` or `OnModule`) | — (diagnostic policy) |
| `#[max-complexity(n)]` | Natural number fitting `u64` | `complexity<=n` |
| `#[max-lines(n)]` | Natural number fitting `u64` | `lines<=n` |
| `#[assert-min(n)]` | Natural number fitting `u64` | `assert-min=n` |
| `#[checked-params]` | None | `checked-params` |
| `#[no-macros]` | None | `no-macros` |
| `#[no-raw-ptr]` | None | `no-raw-ptr` |
| `#[deny-warnings]` | None | `deny-warnings` |

A `bounded(b)` argument must be a literal natural number or an identifier (never an arithmetic expression). A named bound matches only a structural descent under that name (`#[stack("bounded(xs)")]` on a non-recursive function fails because the established bound is numeric `0`).

Argument and placement rejections:

| Written | Diagnostic summary |
| --- | --- |
| `#[recursion("strict")]` or `#[recursion(tail)]` | Requires quoted `"none"`, `"tail"`, or `"bounded(n)"`. |
| `#[stack("linear")]` | Requires quoted `"constant"` or `"bounded(n)"`. |
| `#[in-place(1)]` or `#[global-heap(1)]` | Payload type mismatch (`Unit` expected). |
| `#[heap-promote "deny"]` or `#[heap-promote 42]` | Payload type mismatch (`LintLevel` expected). |
| `#[max-lines(walrus)]` | Requires a natural number literal. |
| `#[no-alloc(1)]` | Payload type mismatch (`Unit` expected). |
| Any safety assertion on `data` | Function declarations only (`#[global-heap]` attaches only to top-level `Heap` bindings). |
| Duplicate assertion across signature and equation | At most one per assertion name per definition. |

Representative verification failures:

| Assertion | Example violation diagnostic |
| --- | --- |
| `#[recursion("none")]` | `` `#[recursion "none"]` on loopy asserts the no-recursion rule (JPL rule 1): the recursive call at this site `` |
| `#[recursion("tail")]` | `` the call to `notail` at this site is not in tail position `` |
| `#[recursion("bounded(3)")]` | `` the established bound is call-graph (the literal counter ladder: depth <= 4), which does not bound the depth by 3 `` |
| `#[no-alloc]` | `` `#[no-alloc]` on cons1 asserts the no-allocation rule (JPL rule 3): the constructor `Cons` is constructed here `` |
| `#[in-place]` | `` `#[in-place]` on wrap asserts in-place execution: `Cons` (2 field(s)) requires a 1:1 in-place reuse credit `` |
| `#[max-complexity(1)]` | `` the body's cyclomatic complexity (branches + 1) is 3, above 1 `` |
| `#[max-lines(2)]` | `` the body spans 3 source lines, above 2 `` |
| `#[assert-min(2)]` | `` the body has 1 runtime `decide` check(s) (proof obligations do not count), below 2 `` |
| `#[checked-params]` | `` the parameter `x` is used here before any validating check (a refutable `case` match or a runtime `decide`) `` |
| `#[no-macros]` | `` a macro expansion occurred at this site `` |
| `#[no-raw-ptr]` | `` a raw pointer appears in the signature `` |

<!-- cinch:reject contains="boundary-validation rule (JPL rule 7)" -->
```cinch
#[checked-params]
raw-val: Int -> Int
raw-val x = x + 1

main: Int
main = 0
```

Safety assertions in one checked program:

<!-- cinch:run exit=0 -->
```cinch
import mem/heap (in-place, no-alloc)

#[recursion("none")]
#[no-alloc]
#[no-macros]
#[no-raw-ptr]
#[deny-warnings]
#[max-complexity(2)]
#[max-lines(2)]
double: Int -> Int
double x = x + x

#[recursion("tail")]
#[stack("constant")]
sum-to: Nat -> Nat -> Nat
sum-to acc n = if n == 0 then acc else sum-to (acc + n) (n - 1)

#[stack("bounded(xs)")]
length-of: List Int -> Int
length-of xs = case xs of
  Nil -> 0
  Cons _ rest -> 1 + length-of rest

#[in-place]
bump-list: List Int -> List Int
bump-list xs = case xs of
  Nil -> Nil
  Cons h rest -> Cons (h + 1) (bump-list rest)

#[assert-min(1)]
bounded: Nat -> Nat
bounded x = case decide (x < 5) of
  Yes _ -> x
  No _ -> 0

#[checked-params]
validated: Int -> Int
validated x = case x of
  0 -> 1
  _ -> x

main: Int
main = if double 2 == 4 && sum-to 0 3 == 6 && validated 0 == 1 then 0 else 1
```

## Totality, conditional compilation, rewrites, and verification

Several additional compiler-owned attributes govern termination, target selection, optimization rules, and state machines:

- **Totality and termination (`#[diverges]`, `#[decreases(expr)]`):** Functions are total by default. Attach `#[diverges]` when a function may loop forever (requiring a `Nonempty` return type; callers stay total unless checked under `#![profile("jpl")]`), or `#[decreases(expr)]` to supply an explicit termination measure when recursion is not structurally decreasing. Each parameter name in `#[decreases(...)]` resolves to a unique parameter position fixed by the signature (`(x: T) -> ...`) and/or the clauses; binding a measure variable at conflicting positions across clauses or against the signature is a compile error, while non-recursive base clauses may use `_` at that position.
- **Conditional compilation (`#[when(...)]`):** Gates any top-level declaration against Step-1 `meta/target` facts (`arch`, `os`, `triple`, `features`) without introducing a separate conditional syntax block.
- **Rewrite rules (`#[rewrite]`, `#[rewrite(target = ...)]`):** Marks an equation or lemma as a verified Core rewrite rule recorded in `compiler/RewriteRule` (optionally gated on a target or capability).
- **Temporal contracts and state machines (`#[invariant]`, `#[liveness]`, `#[recurrence]`, `#[refines]`):** Attach checked safety invariants, temporal liveness properties, and stuttering refinements either to property clauses inside a `machine` block or to top-level functions naming their target (such as `#[invariant(countdown, assume = ...)]` or `#[refines(ConcImpl, AbsSpec, measure = ...)]`; see [Chapter 17](17-upgrades-and-temporal-contracts.md#temporal-contract-declarations)).
- **Automatic deriving (`#[delegate(Sig)]`):** Delegates a signature's methods through a single-field `data` wrapper type cleanly via `meta/delegate`.

# Module policy: `profile`, `no-alloc`, and module `deny-warnings`

Module-wide policy attributes appear as inner attributes (`#![...]`) at the top of a file or at the start of a nested `module` block, most commonly `#![profile("jpl")]`, `#![no-alloc]`, `#![deny-warnings]`, `#![allow(...)]`, `#![warn(...)]`, and `#![deny(...)]` (see the module policy tables above). A module header also carries any typed attribute declared with `attr [OnModule]` / `attr-defaults defaults [OnModule]` (`meta/attr`) or `meta attr name on Module` (or with an empty target list), checked against that declaration; rules read it directly from that attribute's `Table Closed (Attached a)` binding (or from `meta/modules.attrs` and `attr/name` for `meta attr`). Any other inner module attribute fails checking.

- `#![profile("jpl")]` accepts only `"jpl"` and may appear at most once per module. See [Chapter 22](22-safety-assertions-and-llvm.md#the-jpl-profile) for the exact rule baseline and stricter-only override rules.
- `#![no-alloc]` (imported from `mem/heap`) enforces `#[no-alloc]` across every function in the module unless a specific setup function or cold branch opts out with `#[allow-alloc]`.
- `#![heap-promote Allow|Warn|Deny]` (imported from `mem/heap`) sets module-wide heap-promotion diagnostic severity using `LintLevel` (`Allow`, `Warn`, `Deny`).
- `#![deny-warnings]` takes no arguments, may appear at most once per module, and promotes all warnings in the module to errors.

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
    Yes _ -> case decide (3 < n) of
      Yes _ -> 0
      No _ -> 1
    No _ -> 2
```

Header rejections include `#![profile("nasa")]` (only `"jpl"` is accepted), duplicate `#![profile("jpl")]` or `#![deny-warnings]`, and `#[profile("jpl")]` placed on a function declaration.

# Foreign aggregate crossing: byval and sret

`#[byval]` and `#[sret]` select by-value C ABI aggregate crossing on real `foreign import` and `foreign export` declarations (never on functions or reserved intrinsics):

```cinch
#[diverges]
#[byval]
foreign import ccall "sum_big" sum-big: Big -> [Foreign Lib] I64

#[diverges]
#[sret]
foreign import ccall "make_big" make-big: I64 -> [Foreign Lib] Big
```

Here `Big` is a `#[repr(C)]` `data` record with an admitted explicit layout. Without these attributes, an aggregate parameter crosses as a pointer to a call-scoped copy and an aggregate result fails checking. With `#[byval]` or `#[sret]`, the backend emits the target C ABI's aggregate lowering (register pieces, `byval(<layout>)`, caller-copy pointer, or `sret(<layout>)`). See [Chapter 15](15-ffi-layout-and-attributes.md#aggregate-crossings-byval-and-sret) for per-target ABI rules and [Chapter 24](24-type-layout.md#foreign-calls-and-layout) for layout admission.

Neither attribute takes arguments, and each requires a matching aggregate in the foreign signature:

<!-- cinch:reject contains="this binding marshals no aggregate parameter" -->
```cinch
#[byval]
foreign import ccall "fix_neg" neg: CInt -> [Foreign Fix, Fail] CInt

main: Int
main = 0
```

| Written | Diagnostic summary |
| --- | --- |
| `#[byval]` without an aggregate parameter | `this binding marshals no aggregate parameter`. |
| `#[sret]` without an aggregate result | `this binding's result is not an aggregate`. |
| Aggregate foreign result without `#[sret]` | Return through an `Out` cell / `Owned` pointer, or annotate with `#[sret]`. |
| `#[byval(1)]` or `#[sret(1)]` | Takes no arguments. |
| `#[byval]` or `#[sret]` on a regular function | Attaches only to `foreign` import/export declarations. |

# Duplicates, contract identity, and non-attributes

## Duplicate and family conflict rules

Repeating an attribute name on one construct is an error (unless a `meta attr` explicitly permits repetition). For functions, attributes on the signature and on top-level equations merge into one set, so the following are all rejected:

- Repeating any safety assertion, `#[cold]`, `#[inline]`, `#[noinline]`, or `#[unroll]` across signature and equations.
- Mixing two hints from the same family: `#[inline(never)]` with `#[noinline]`, `#[unroll(4)]` with `#[unroll(disable)]`, or `#[likely]` with `#[weight(2000)]` on one decision arm.

## Lexical capabilities (`#[capability]`)

`#[capability]` marks a `data` declaration as a first-class lexical capability that can appear in `=>` constraints, introduce values lexically with `with ... in body`, and pass explicitly with `f @{name = value}` (see [user-defined lexical capabilities and `effect/reader`](09-effects-and-capabilities.md#user-defined-lexical-capabilities-and-effectreader)).

- Takes no arguments (`#[capability(1)]` is rejected).
- Attaches only to `data` declarations.
- Combines freely with `#[repr(transparent)]` (or other valid `#[repr(...)]` layouts) for zero-wrapper lexical capabilities.
- Recorded in `.cpk` v1 interfaces and hashed into `iface_hash`.

<!-- cinch:run exit=42 -->
```cinch
#[capability]
#[repr(transparent)]
data TokenCap | TokenCap Int

reveal: (s: TokenCap) => Int
reveal = case s of
  TokenCap n -> n

main: Int
main = with (s = TokenCap 42) in reveal
```

<a id="live-hotpatching-hotpatch"></a>
## Live upgrades and instrumentation (`#[wrappable]`, `#[allow-wrap]`, `#[no-instrument]`)

Live schema migrations and function instrumentation compose through typed `Upgrade` instances and `compiler/WrapFn` hooks rather than magic attribute payloads (see [Chapter 17](17-upgrades-and-temporal-contracts.md)):

- **`#[wrappable]`:** Placed on an exported function so precompiled libraries retain hookability (`--preserve-wrap-hooks`) instead of letting cross-module inlining bypass `world` `WrapFn` wrappers (`W-META-WRAP-INLINED`).
- **`#[allow-wrap]`:** Opts a verified `machine` or `#[rewrite]` function into `Around` instrumentation (which otherwise fails with `E-META-WRAP-VERIFIED`).
- **`#[no-instrument]`** and **`#[constant-time]`:** Block `compiler/WrapFn` wrappers on allocation-critical, anti-reentrant, or secret-handling functions.

## Contract identity

Semantic contract attributes (such as `#[repr(C)]` and `#[no-alloc]`) enter the module's `.cpk` interface and `iface_hash`, so changing them recompiles dependents; see the `Interface contract?` column in the index tables above for the full breakdown. Optimization hints (such as `#[inline]` and `#[weight(n)]`) and `#[meta(...)]` never alter `iface_hash`.

## Forms that are not attributes

These constructs resemble attributes in other languages or sit near declarations, and are rejected in `#[...]` position:

| Form | What it actually is in Cinch |
| --- | --- |
| `{-# ... #-}` | An ordinary nested block comment (`{- ... -}`); ignored by the compiler. |
| `immarg`, `uses`, `when`, `justify` | Clauses following a `prim` target-IR block (`{ ... }`); note `#[when(...)]` is the conditional-compilation attribute on declarations, distinct from `prim` `when Available <Cap>` clauses. |
| `unsafe` | Declaration modifier (`unsafe prim ...`). |
| `ignore e` | Special-form expression returning `Unit` (`#[ignore]` does not exist). |
| `meta`, `fact`, `scoped`, `open`, `extend`, `corec`, `proof`, `spec` | Declaration keywords before a declaration name. |
| `nonnull`, `noundef`, `willreturn`, `nofree`, `nocapture`, `!range` | LLVM IR attributes derived by the backend from verified analyses, never source attributes. |

# Retired and rejected attribute spellings

- `#[fip]` and `#[alloc("once"|"in-place"|"bounded(n)"|"potential(rate,base)"|"no-alloc-on-ok"|"bounded-on-ok(n)")]` have been retired; import and use `mem/heap`'s typed `meta/attr` tables `#[no-alloc]` / `#![no-alloc]`, `#[allow-alloc]`, and `#[in-place]` instead.
- `#[allow(alloc)]`, `#[warn(heap-promote)]`, and `#[deny(heap-promote)]` have been retired; import `mem/heap`'s typed `meta/attr` tables (`#[allow-alloc]`, `#[heap-promote Warn]`, `#[heap-promote Deny]`, `#![heap-promote Deny]`) instead.
- `#[global-allocator("default"|"system"|"pool"|"pool(N)"|"alloc"|"free"|"realloc")]` has been retired; attach `#[global-heap]` (from `mem/heap`) to a top-level `Heap` binding instead.
- `#[may-fault]` is not a supported attribute.
- `#[hotpatch]` was superseded by `instance Upgrade` and `compiler/WrapFn` (`#[wrappable]`, `#[allow-wrap]`).

# Planned and provisional attribute spellings

<span class="support-tag support-tag--planned">Coming soon</span> These attribute spellings appear in design discussions for future allocator and representation controls and are not yet accepted by the compiler:

| Provisional spelling | Intended purpose | Current status |
| --- | --- | --- |
| `#[stack-limit(bytes)]` | Per-entry-point stack byte ceiling beyond `#[stack("bounded(b)")]` | Not implemented; use `--stack-frame-limit` CLI flag |
| `#[region-budget(bytes)]` | Static arena byte ceiling on region-delimited scopes | Not implemented; use runtime `mem/heap` budgets (`heap/fixed`, `heap/limit`, `try-with-heap`) |
| `#[represent(carrier)]` | Attribute form for custom type-indexed container carriers | Not implemented |
