# Relational metaprogramming, macros, and wrapping

Most languages scatter compile-time extensions across separate tools: macro expanders for code generation, external linters for architectural rules, deriving passes in the compiler, and runtime proxies for logging or test mocks. Cinch unifies all four behind **relational metaprogramming**: the compiler stores your program's declarations, types, call graph, and effects in typed tables, and your `meta rule` definitions query those tables to emit diagnostics, generated code, optimization hints, or safe function wrappers.

Think of the system as a **typed spreadsheet** over your build:

1. **Tables only grow.** Every `meta rule` adds rows or joins values into lattice cells until nothing changes; rules never delete rows.
2. **Wait for a table to settle before summarizing it.** Counting, sorting, or negating (`none?`) runs only after every rule feeding that table has finished.
3. **Compiler outputs are tables too.** Inserting a row into `compiler/Diagnostic` reports a lint, inserting into `compiler/ValueDecl` generates a function, and inserting into `compiler/WrapFn` instruments a call site.

Here is a complete custom lint that catches any call to a function tagged `#[legacy]`:

<!-- cinch:run exit=0 -->
```cinch
import meta/compiler (diag)

meta attr legacy () on Function

#[legacy]
old-hash: Int -> Int
old-hash x = x + 1

meta lint no-legacy-calls = do
  site <- meta/calls
  a <- meta/attrs { target = site.callee, name = "legacy" }
  insert compiler/Diagnostic (diag/warning "no-legacy-calls" site.span "avoid #[legacy] helpers")

main: Int
main = old-hash 0 - 1
```

# Core declarations and table constraints

| Form | Role |
| --- | --- |
| `meta table Name = { ... }` | Defines a set of typed rows populated by `fact` or `meta rule`. |
| `meta lattice Name (k: K): L` | Defines a key-indexed map whose values combine monotonically using a `Lattice`. |
| `meta attr name (params) on Target` | Registers a typed `#[name(...)]` attribute validated by the compiler and editor autocomplete, and its table `attr/name`: one row per use, with `target`, `module`, `span`, `field` (the record field it sits on, `None` on a declaration, whose owning type is then the `target`) and one column per parameter. |
| `fact Table { ... }` / `fact Lattice[k] = v` | Inserts a fixed row or lattice cell directly from source code. |
| `meta rule name = do ...` | Fixed-point derivation rule reading tables and inserting rows or compiler outputs. |
| `meta lint name = do ...` | Convenience rule checked across every module in scope (suppressible via `#[allow(...)]`). |
| `meta test "name" = ...` | Inline compile-time test executed by `cinch test`. |
| `meta name: ...` | Pure compile-time helper callable only inside `meta` rules, tests, and splices. |
| `use meta mod [(args)] [as alias]` | Imports (and optionally instantiates) a reusable `meta` rule module. |
| `snapshot` | Captures external files or command output reproducibly into a `meta table`. |

`meta` and `fact` are reserved keywords. Structural names (such as `table` and `rule`) act as keywords only in declaration headers or qualified table references, so ordinary runtime variables with those names remain valid.

Attach constraints to `meta table` and `meta lattice` declarations to catch modeling bugs early:

| Attribute | Meaning |
| --- | --- |
| `#[key(col1, col2)]` | Declares a unique key (`#[check-conflicts]` turns conflicting values for the same key into an error). |
| `#[check(pred, "msg")]` | Rejects any inserted row that fails `pred`. |
| `#[foreign-key(col -> table.col)]` | Checks referential integrity against another settled table. |
| `#[private]` | Restricts writes to the declaring module. |
| `#[widen-after(n)]` | Calls `widen` after `n` lattice updates on one key (default `8`) to bound convergence. |
| `#[meta-limit(max_iterations = 256, max_rows_per_table = 1_000_000)]` | Bounds fixed-point steps and table size against non-terminating rules. |
| `#[materialize]` / `#[allow(meta-cartesian)]` | Forces materializing a view or silences Cartesian-product join warnings (`W-META-CARTESIAN`). |

# Compile-time data (`MetaData`) and lattices (`Lattice`)

## The `MetaData` universe

To serialize cleanly into compiled `.cpk` interfaces and converge without side effects, table columns and lattice keys must belong to the `MetaData` universe:

| Category | Admitted types |
| --- | --- |
| **Primitives** | `Bool`, `Int`, `Nat`, `String`, `Bytes` |
| **Reflection handles** | `Symbol`, `ModulePath`, `TypeId`, `Span`, `ExprAst`, `DeclAst`, and related AST/Core handles |
| **Containers & pure `data`** | `Option`, `List`, `Set`, `Map`, and non-existential `data` records/sums of `MetaData` fields |

Closures, computation types (`[E] T`), mutable borrows, `ForeignPtr`, and `codata` are excluded.

Every `MetaData` type gets structural equality and ordering, a canonical 128-bit `meta-hash`, and binary `.cpk` serialization automatically.

## Converging summaries with `Lattice`

Suppose you want to track whether a function transitively performs sensitive I/O across mutually recursive callers. Whenever two call paths meet at the same caller, their results must merge cleanly (combining false with true yields true without shrinking back) so repeating the check always converges to one answer regardless of evaluation order. That monotone merge algebra is a **`Lattice`** (`meta/lattice`):

- Operations: `bottom`, `join`, and optional `widen` (defaults to `widen _ next = next`).
- Laws: `join` must be associative, commutative, and idempotent, with `bottom` as identity.

Eight built-in combinators cover almost every static analysis without manual proofs:

| Combinator | Lattice value | Common use |
| --- | --- | --- |
| `BoolOr` / `BoolAnd` | `Bool` under `\|\|` / `&&` | Reachability flags (`ParamNeeds`, taint flags) |
| `Max Nat` / `Min Nat` | Bounded integers | Maximum stack depth or minimum required level |
| `Set a` | Finite sets under union | Collected capabilities, tags, or callers |
| `Map k v` | Pointwise map of lattices | Per-field or per-parameter taint states |
| `Const a` | `Bottom \| Value a \| Conflict a a` | Coherence and conflict detection |
| `Priority p a` | Priority-ordered value | Precedence selection and wrapper ordering |

Product records whose fields are lattices also form a `Lattice` automatically. Custom `Lattice` instances verify their four laws in three tiers: certified-by-construction combinators, automated `by bv_decide` / SMT proofs for finite carriers, or `#[unchecked-lattice]` for recursive domains.

# Queries, combinators, and visibility scopes

Rules combine `do`-style bindings inside `meta rule` and `meta lint` blocks. Positive operations only read settled data or insert monotonically, while negative and aggregate operations force a clean stratum boundary so they never run before their input table settles:

| Kind | Combinators | Rule |
| --- | --- | --- |
| Positive (`+`) | `x <- Table { k = v }`, `v <- Lattice[k]`, `guard cond`, `insert Table row`, `join-cell Lattice[k] val`, `reach+`, `reach*`, `any?` | May participate in recursive cycles within a stratum. |
| Negative / Aggregate (`-`) | `none?`, `group-by`, `sort-by`, `count`, `to-list`, `shortest-witness` | Forces all dependencies into an earlier stratum; fails `E-META-STRATIFY` if cyclic. |

Prefix table names with `local/`, `package/`, or `world/` when disambiguating visibility across boundaries:

- **`local/`**: visible only within the current module and its nested submodules.
- **`package/`**: unions rows across all modules in the current package (available after Step 2 resolution).
- **`world/`**: unions exported facts across the entire dependency graph at final link (Step 4).

Unqualified user tables default to `package/`. A `scoped` rule or fact stays inactive until a module opts in with `use meta`.

# Compilation pipeline and built-in tables

In real packages, two modules such as `users` and `orders` often reference each other. Rather than requiring manual header-stub files, Cinch separates header discovery from body checking across four deterministic steps, grouping intra-package import cycles into **strongly connected components (SCCs)** and hashing each cycle canonically (`scc_hash`):

| Step | Scope | What runs | Key tables populated / frozen |
| --- | --- | --- | --- |
| **1. Parse** | Parallel per module | Lex/parse syntax, desugar `deriving`/`extend`/lint attributes, run Step-1 rules (`#[when(...)]`). | `meta/modules`, `meta/attrs`, `meta/target` |
| **2a. Resolve** | Package-wide | Group import cycles into module SCCs and freeze source declarations so `none?` checks are safe. | Frozen `meta/source-types`, `meta/source-instances`, `meta/source-functions`; seeds `meta/types` and `meta/functions` |
| **2b. Derive** | Package-wide | Run stratified fixed-point rules for generated declarations, check unhandled derives, and seal `package`-scoped `open data`. | `compiler/TypeDecl`, `compiler/InstanceDecl`, `compiler/ValueDecl`, `compiler/OpenVariant` |
| **3. Check & Core** | Parallel per module/SCC | Check source and generated bodies, lower to Core, apply package wrappers, and emit `.cpk` v1 (`CINCHPK1`) interfaces plus `.o` objects. | `meta/calls`, `meta/fn-effects`, `meta/lemmas`, plus demand-driven `meta/core-*` (CFG/SSA/dominance) and `meta/elab-info` (editor goals) |
| **4. `world` Link** | Whole program | Union exported facts/variants across dependencies, check instance coherence, seal `world` `open data`, apply `world` wrappers, and link. | Reads `world/*`; writes `compiler/Artifact`, `compiler/OptHint`, `compiler/WrapFn` |

Surface metadata tables such as `meta/modules` and `meta/calls` follow semantic versioning stability, while low-level Core IR and editor tables (`meta/core-*`, `meta/elab-info`) follow the compiler's internal core schema version.

## Writable `compiler/*` sinks

Build compiler extensions by inserting rows into these built-in sinks, or use helpers from `meta/compiler` (such as `diag/warning` and `decl/in`) so you rarely construct full records by hand:

| Sink | Row payload | Step consumed |
| --- | --- | --- |
| `compiler/TypeDecl` | `{ module, decl: TypeDeclAst, origin: Span }` | Step 2b (acyclic) |
| `compiler/InstanceDecl` | `{ module, decl: InstanceDeclAst, origin: Span }` | Step 2b |
| `compiler/ValueDecl` | `{ module, decl: ValueDeclAst, origin: Span }` | Step 2b |
| `compiler/HideSymbol` | `{ in_module, symbol, reason, span }`; `symbol` is qualified (`'Helper/secret-api`) and hides exactly that declaration | Step 2b / LSP completion |
| `compiler/DeriveRequest` | `{ target, signature, options, target_module, span }` | Step 1 -> 2b |
| `compiler/Diagnostic` | `{ severity, code, span, message, notes, code_flow, suggest_edit, target }` | Step 1 to 4 / SARIF / `cinch fix` |
| `compiler/AllowLint` | `{ target: LintTarget, code, reason, span }` | Step 1 to 4 |
| `compiler/DenyLint` | `{ target: LintTarget, code, span }` | Step 1 to 4 |
| `compiler/OpenVariant` | `{ open_type, ctor_name, arg_types, owner_module, span }` | Step 2b / Step 4 |
| `compiler/Test` | `{ name, fn_symbol, kind, tags, timeout_ms, span }` | `cinch test` |
| `compiler/Artifact` | `{ rel_path, content: Bytes, format, span }` | Step 4 (`build/artifacts/...`) |
| `compiler/OptHint` | `{ target, hint: OptHintKind, span }` | Step 3 / Step 4 |
| `compiler/RewriteRule` | `{ name, lemma, lhs, rhs, side_conditions, direction, cost_delta, target, consumers, span }` | Step 3 / `by simp` |
| `compiler/WrapFn` | `{ target, wrapper, mode, outer_of, inner_of, exclusive, scope, static_meta, span }` | Step 3 / Step 4 |
| `compiler/WrapOrder` | `{ outer, inner, target: Option Symbol, span }` | Step 3 / Step 4 |
| `compiler/ProofObligation` | `{ target, name, prop, tactic, span }` | Step 3 |
| `compiler/InstanceIndex` | *(Internal)* `Const` coherence lattice for global instance uniqueness | Step 2b / Step 4 |

# Quotations, AST builders, and hygiene

Code-generating rules construct typed AST fragments using quotation blocks or `meta/ast` constructors (such as `ast/alt` and `type-ref`). Five quotation forms and structural splice slots handle every AST context without string concatenation:

| Form / splice | Role |
| --- | --- |
| `quote-type { T }` | A type as a `TypeExpr`, the value reflection tables hold and sink columns take. Its type names resolve where the quotation is written. |
| `quote-type`, `quote-instance`, `quote-value` | Typed declaration templates (`TypeDeclAst`, `InstanceDeclAst`, `ValueDeclAst`) for `compiler/*Decl` sinks. |
| `quote-decls`, `[| ... |]` | Multi-declaration block (`List DeclAst`) and typed expression quotation (`ExprAst` / `Code a`). |
| `$(expr)` | Splices a single expression, type, or identifier. |
| `quoteRef sym` | Code referring to the declaration the qualified symbol `sym` names (`quoteRef 'app/commands/greet`), bound by its identity rather than by the imports where the code lands. The declaration must be visible there as an import would make it (exported from its module, or in that module), and `compiler/HideSymbol` still applies. A spliced `Symbol` itself (`$(sym)`) is a symbol constant. |
| `$(#constraints cs)`, `$(#alts as)`, `$(#fields fs)`, `$(#stmts ss)` | Splices lists of constraints, `case` arms, record fields, or `do` statements. |

**Lexical hygiene and provenance.** Free names inside a quotation always resolve in the macro's defining module (`GlobalScope`), and local bindings rename apart from caller identifiers automatically so generated code never captures user variables. Every generated AST node also carries a `DerivationTrace` (`ExpSite`) linking the rule back to the target declaration. When generated code fails typechecking, the compiler reports both the template location and the generating site:

<!-- cinch:run exit=42 -->
```cinch
import meta/compiler (decl)

meta identity-code: ExprAst -> ExprAst
meta identity-code x = [| let v = $(x) in v |]

meta rule emit-answer = do
  m <- package/meta/modules { path = module-path "Main" }
  insert compiler/ValueDecl (
    decl/in m.path m.span (quote-value
      answer: Int
      answer = if $(identity-code [| True |]) then $(identity-code [| 42 |]) else 0)
  )

main: Int
main = answer
```

When generated code fails typechecking, the compiler reports both the template location and the generating site:

<!-- cinch:project group=14-staging-and-macros-provenance file=macros.cinch -->
```cinch
import meta/compiler (decl)

wrong: Bool
wrong = True

meta rule emit-bad = do
  m <- package/meta/modules { path = module-path "Main" }
  insert compiler/ValueDecl (
    decl/in m.path m.span (quote-value
      broken: Int
      broken = wrong)
  )
```

<!-- cinch:project group=14-staging-and-macros-provenance file=main.cinch mode=reject contains="type mismatch" -->
```cinch
import macros

main: Int
main = 0
```

# Relational deriving and extensible data (`open data`)

## Relational deriving (`meta/derive`)

Hand-written deriving logic in compilers often guesses overly strict type constraints on recursive or mutually recursive types. In Cinch a `deriving (Sig)` clause adds a `compiler/DeriveRequest` row, and a deriver is an ordinary rule over those rows. The base module `meta/derive` provides the queries a deriver asks: `fields-of` and `ctors-of` read a type's fields and constructors, `source-instance` finds a hand-written instance (so the deriver can skip the type), `has-instance` asks whether any instance exists, and `derived-constraints` gives the instance context.

1. When mutually recursive types reference each other (such as a tree and forest pair), deciding whether `Eq (Tree a)` needs `Eq a` requires iterating across both definitions together. The compiler models that reachability question as a boolean lattice (`meta/ParamNeeds`), propagating reachability until both types settle; `derived-constraints` reads the settled lattice, so `Box a` with a field of type `a` gets `Size a =>` and a phantom parameter gets nothing.
2. Strategy arguments (`deriving (ToJson (json/snake-case))`) and newtype delegation (`deriving newtype` or `#[delegate(Sig)]`) pass straight into `compiler/DeriveRequest`.
3. Every generated instance enforces the strict orphan rule (either the target type or the signature belongs to the current package, or the declaration is a `named instance`) and registers into `compiler/InstanceIndex` so overlapping instances fail coherence (`E-META-CONFLICT`).

This deriver for a `Size` signature counts each type's fields and constructors, and splices the context `derived-constraints` computes into the instance with `$(#constraints ...)`, so the instance is constrained only where the type needs it:

<!-- cinch:project group=14-staging-and-macros-derive file=size.cinch -->
```cinch
import meta/compiler (decl, package)
import meta/derive (DerivedConstraint, source-instance, fields-of, ctors-of, derived-constraints)
export Size, size

signature Size a
  size: a -> Int

instance Size Int
  size n = n

-- The head is the type applied to its own parameters (`ty.applied_type`:
-- `Point`, `Box a`); the context is the list `derived-constraints` gives
-- (`Size a` for `Box a`, nothing for a phantom parameter).
meta size-inst: TypeExpr -> List DerivedConstraint -> Int -> InstanceDeclAst
meta size-inst head ctx n = quote-instance
  instance $(#constraints ctx) => Size $(head)
    size _ = $(quoteInt n)

-- `size` of a derived type counts its fields and constructors.
scoped meta rule derive-size = do
  req <- compiler/DeriveRequest
  guard (req.signature == 'size/Size)
  guard (none? (source-instance req.signature req.target))
  ty <- meta/types { symbol = req.target }
  fields <- sort-by (.index) (fields-of package req.target)
  ctors <- sort-by (.index) (ctors-of package req.target)
  ctx <- derived-constraints req.signature req.target
  let n = length fields + length ctors
  insert compiler/InstanceDecl (decl/in req.target_module req.span (size-inst ty.applied_type ctx n))
```

<!-- cinch:project group=14-staging-and-macros-derive file=main.cinch exit=4 -->
```cinch
import size
use meta size

data Point deriving (Size) = { x: Int, y: Int }

data Box a deriving (Size)
  | Box a

main: Int
main = size (Point 1 2) + size (Box 7)
```

## Extensible sums (`open data` and `extend`)

Closed `data` sums require every constructor to live in one file. When plugins, AST nodes, or domain events need new variants added downstream without breaking pattern-match exhaustiveness, declare an `open data` type and add variants with `extend`:

<!-- cinch:run exit=42 -->
```cinch
open data Event (scope = package)
  | Started

extend Event
  | Stopped Int

code: Event -> Int
code e = case e of
  Started -> 0
  Stopped n -> n

main: Int
main = code (Stopped 42)
```

A `scope = package` sum seals at the end of Step 2b after all modules in the package contribute their `extend` rows; a `scope = world` sum seals at Step 4 link time using linker-assigned tag symbols (`__cinch_open_tag_*`), keeping downstream pattern matches exhaustive without recompiling upstream packages.

# Interprocedural analysis and taint tracking

Consider an endpoint that checks permissions in only one branch, or passes `req.headers` into a helper while `req.method` stays clean. Syntactic checks miss cross-function flows and falsely flag unrelated fields. Cinch ships reusable interprocedural dataflow and taint engines in `meta/dataflow` and `meta/taint` so rules can trace paths accurately across functions and modules:

- **Parameterized `meta` modules:** Instantiate a generic taint analyzer over your own sources, sinks, and sanitizers (`use meta meta/taint (cfg) as sqli`).
- **Summaries and field sensitivity:** `meta/dataflow` propagates source, sink, sanitizer, and call-summary relations using bounded field projections (`AccessPath`), keeping `req.headers` distinct from `req.method`.
- **Dominator-checked guards (`BarrierGuard`):** A sanitizer clears taint only when `meta/core-dominates` verifies **dominance**, meaning the guard executes on *every* control-flow path before the sink is reached.
- **Witness paths:** `shortest-witness` reconstructs the exact call chain into `compiler/Diagnostic.code_flow`, rendering clickable step-by-step traces in your editor and SARIF 2.1.0 `codeFlows` in CI (`cinch check --format sarif`).

For common architectural rules, `meta/std` provides ready-made predicates:

| Helper | Question answered |
| --- | --- |
| `calls/reaches-attr` | Can `caller` reach any function bearing attribute `attr`? |
| `calls/reaches-effect` | Can `caller` transitively perform effect `eff`? |
| `calls/repeated` | Does `caller` invoke `callee` inside a loop or multiple branches? |
| `scope/forbid-attr-in`, `scope/forbid-module-in` | Does a restricted module reach a forbidden attribute or import? |
| `taint/check` | Does an unsanitized path connect a `Source` to a `Sink`? |

# Safe instrumentation and aspect wrapping (`compiler/WrapFn`)

Logging, metrics, retry middleware, and test mocking normally clutter application functions or rely on unsafe dynamic proxies. Cinch models aspect instrumentation as `compiler/WrapFn` rows built with helpers from `meta/compiler` (such as `wrap/observe` and `wrap/around`).

Wrappers target ordinary functions, type-class method implementations, or effect handler implementations (targeting compiler intrinsics or `#[no-instrument]` functions fails with `E-META-WRAP-FORBIDDEN`).

For example, these two rules attach OpenTelemetry spans to every `#[db-query]` function and retry middleware to every `#[idempotent-rpc]` without modifying the wrapped functions:

<!-- cinch:run exit=42 -->
```cinch
import meta/compiler (wrap)

meta attr db-query () on Function
meta attr idempotent-rpc () on Function

-- An `Observe` wrapper receives the row's static metadata, by default
-- the wrapped function's symbol.
observe-span: Symbol -> Unit
observe-span _ = ()

-- An `Around` wrapper receives the static metadata, the
-- wrapped call, and its argument, and decides how the call runs: here it
-- retries a zero result once.
with-retry: Symbol -> (Int -> Int) -> Int -> Int
with-retry _ proceed x = case proceed x of
  0 -> proceed (x + 1)
  r -> r

#[db-query]
load-order: Int -> Int
load-order id = id + 1

#[idempotent-rpc]
charge: Int -> Int
charge amount = if amount == 0 then 0 else amount

meta rule trace-db-queries = do
  a <- package/meta/attrs { name = "db-query" }
  insert compiler/WrapFn (
    wrap/observe a.target 'Main/observe-span
      |> wrap/outer-of 'Main/with-retry
  )

meta rule retry-rpcs = do
  a <- package/meta/attrs { name = "idempotent-rpc" }
  insert compiler/WrapFn (
    wrap/around a.target 'Main/with-retry
  )

main: Int
main = load-order 20 + charge 0 + 20
```

A wrapper's first parameter receives the row's `static_meta`, a `MetaDyn` that `wrap/meta` sets (it defaults to `reflect/Symbol` of the target). Declare it `MetaDyn` to receive any value (`wrap/meta (DynString "GET /users/:id")` reaches the wrapper as that `DynString`), or `Symbol` to receive the symbol a `reflect/Symbol` holds; a `Symbol` parameter given any other value fails `E-META-WRAP-TYPE`. The value is a compile-time constant in the generated wrapper body.

Each mode enforces a strict soundness tier:

| Mode | Capabilities & limits | Preservation & safety |
| --- | --- | --- |
| `Observe` | Read-only borrowed views of arguments and results; must be total and non-blocking; typed effects or write-only `[Telemetry]`. | Borrows `%1` arguments without consuming them; `[Telemetry]` is rejected inside `#[constant-time]` functions. |
| `Around` | Behavioral middleware delegating to the wrapped function. | Must preserve exact signature, `[E]` row, `%1` linearity, totality, and refinements (`E-META-WRAP-VERIFIED` on targets named by a `proof` or `#[rewrite]`, without `#[allow-wrap]`). |
| `MockReplace` | Test-only replacement (`exclusive = True` automatically). | Rejected in production builds (`E-META-MOCK-IN-PROD`); two mocks on one target fail `E-META-CONFLICT`. |

Wrapper composition preserves four runtime guarantees:

| Guarantee | Behavior |
| --- | --- |
| **Deterministic order** | Wrappers for a target form a directed outer-to-inner graph from `outer_of`/`inner_of` edges and `compiler/WrapOrder` facts; `Observe` defaults outside `Around` unless an explicit path says otherwise. Cycles fail `E-META-WRAP-CYCLE`, two `Around` wrappers without a directed path fail `E-META-WRAP-UNORDERED`, and conflicting `exclusive` wrappers fail `E-META-CONFLICT`. |
| **Tail calls & constant metadata** | Recursive self-calls jump straight to the unwrapped body (`target$inner`) so tail calls stay constant-stack, and `static_meta` folds to compile-time constants. |
| **Anti-reentrancy** | Instrumentation suppresses recursive re-entry inside wrapper bodies; functions marked `#[no-instrument]` cannot be wrapped. |
| **Package vs. `world` linking** | Package wrappers rewrite Core IR directly in Step 3. `world` wrappers hook precompiled `.o` dependencies in Step 4 (emitting `W-META-WRAP-INLINED` if a dependency already inlined the target; pass `--preserve-wrap-hooks` or mark `#[wrappable]` to keep hooks open). |

# Permissions, `snapshot` replay, stratification, CLI, and diagnostics

## Package capabilities (`.cinchpkg`) and sandbox

Metaprogramming rules run inside a pure sandbox with no ambient filesystem, network, clock, or random I/O; emitted files from `compiler/Artifact` stay confined under `build/artifacts/`. Packages must grant write permissions explicitly per plugin module inside `.cinchpkg`:

```json
{
  "schema": 2,
  "name": "acme/rules",
  "meta_plugins": [
    {
      "module": "acme/audit-rules",
      "allow": ["diagnostics", "artifacts", "wrap-observe"]
    }
  ]
}
```

| Capability group | Tokens |
| --- | --- |
| Diagnostics & visibility | `diagnostics`, `scope`, `tests` |
| Declarations & deriving | `types`, `instances`, `values`, `decls`, `derive`, `open_variants` |
| Proofs & optimization | `proofs`, `opt_hints`, `rewrites` |
| Instrumentation | `wrap`, `wrap-observe`, `wrap-observe-pure`, `wrap-around`, `wrap-mock` |
| World & outputs | `artifacts`, `world` |

Attempting to write to an ungranted sink fails with `E-META-CAPABILITY`.

## External snapshots (`snapshot` and `CINCH_STAGE_MODE`)

When a compile-time rule needs external schemas or configuration data, `snapshot` invokes an external tool or source, populates a `meta table`, and pins its content digest in the build's lockfile snapshot receipt:

<!-- cinch:reject contains="SQL column is missing from snapshot" -->
```cinch
import meta/compiler (diag)

meta attr sql-column (table: String, col: String) on Function

meta table DbColumn = { table_name: String, col_name: String, sql_type: String, nullable: Bool }

snapshot "postgres-schema" (env = "CINCH_SCHEMA_TOOL") into DbColumn

meta lint check-sql-column-refs = do
  a <- package/attr/sql-column
  guard (none? (package/DbColumn { table_name = a.table, col_name = a.col }))
  insert compiler/Diagnostic (
    diag/error "sql-column" a.span "SQL column is missing from snapshot `postgres-schema`")

#[sql-column("orders", "total")]
order-total: Int -> Int
order-total id = id

main: Int
main = 0
```

With no schema tool configured the snapshot is empty, so checking this example reports the missing column.

Control replay via `CINCH_STAGE_MODE`: `refresh` (default) captures external sources and updates the lockfile snapshot receipt, `replay` reads strictly from recorded receipts without invoking external tools (for reproducible CI builds), and `live` reads external sources directly without recording.

## Stratification, limits, and determinism

A rule cannot check that a table is empty and insert into that same table in one cycle, because adding the row immediately invalidates the `none?` condition that triggered it. Before running Step 2b or Step 3 rules, the engine groups table dependencies into cycles (strongly connected components).

Positive edges may cycle inside one stratum, while any negative or aggregate edge (such as `count`) across a cycle fails with `E-META-STRATIFY`. Likewise, `compiler/TypeDecl` cannot cycle with type-introspection tables (`E-META-GEN-CYCLE`).

<!-- cinch:reject contains="E-META-STRATIFY" -->
```cinch
meta table Flag = { on: Bool }

meta rule paradox = do
  guard (none? (Flag {}))
  insert Flag { on = True }

main: Int
main = 0
```

The engine interns symbols deterministically and sorts emitted rows canonically, so identical inputs always yield bit-identical `.cpk` interfaces and `.o` objects.

## CLI tools and diagnostics

| Command | Purpose |
| --- | --- |
| `cinch meta schema [--json]` | Prints schemas, keys, and indices for all active `meta/*`, `compiler/*`, and user tables. |
| `cinch meta query '<do-expr>' [--format table\|json\|csv]` | Runs an ad-hoc read-only query against cached `.cpk` tables. |
| `cinch meta inspect <scope/Table> [--filter key=val]` | Prints converged table or lattice rows in canonical order. |
| `cinch meta explain <Table> <key-or-row>` | Prints the full `DerivationTrace` proof tree (including `compiler/WrapFn` stacks). |
| `cinch meta graph [--strata] [--dot]` | Prints the table-dependency graph and SCC strata. |
| `cinch meta stats [--explain-plan <rule>]` | Reports stratum iterations, row counts, join plans, and timing. |
| `cinch meta diff <git-ref>..<git-ref>` | Computes a semantic diff of converged tables, diagnostics, and wrappers across commits. |
| `cinch check --format sarif` | Emits SARIF 2.1.0 JSON with `codeFlows` paths from `compiler/Diagnostic`. |
| `cinch fix [--strict]` | Applies compiler-verified `suggest_edit` quick-fixes cleanly. |
| `cinch test` | Runs `#[test]`, `#[property]`, deriver-emitted tests, and inline `meta test` blocks with `MockReplace`. |
| `cinch build --preserve-wrap-hooks` | Keeps exported functions hookable across `.o` boundaries for `world` `WrapFn` wrappers. |

| Code | Condition |
| --- | --- |
| `E-META-STRATIFY` | Negative or aggregate edge inside a table-dependency cycle. |
| `E-META-CONFLICT` | Conflicting `#[check-conflicts]` key, coherent `Const` collision, or duplicate `exclusive` wrapper. |
| `E-META-ORPHAN` | `compiler/InstanceDecl` violates the orphan rule (neither type nor signature owned). |
| `E-META-UNHANDLED-DERIVE` | `compiler/DeriveRequest` left unhandled after Step 2b fixed point. |
| `E-META-HIDDEN-SYMBOL` | Reference to a symbol hidden via `compiler/HideSymbol`. |
| `E-META-HIDE-UNQUALIFIED` | A `compiler/HideSymbol` row names a bare `'name`; write the qualified symbol `'module/name`. |
| `E-META-CAPABILITY` | Rule writes to a `compiler/*` sink not listed in `.cinchpkg` `meta_plugins`. |
| `E-META-GEN-CYCLE` | `compiler/TypeDecl` depends cyclically on type introspection tables. |
| `E-META-NONCONVERGENT` | Fixed point exceeded `#[meta-limit]` iterations or row bounds without widening. |
| `W-META-CARTESIAN` | Query joins two tables with no shared variable (silence with `#[allow(meta-cartesian)]`). |
| `E-META-WRAP-FORBIDDEN` | Wrapper targets a forbidden compiler intrinsic or `#[no-instrument]` function. |
| `E-META-WRAP-VERIFIED` | `Around` wrapper targets a function named by a checked `proof` or `#[rewrite]` lemma, without `#[allow-wrap]`. |
| `E-META-WRAP-TYPE` | `Around` wrapper changes the target's type, `[E]` row, `%1` linearity, or totality, or a wrapper's first parameter cannot hold the row's `static_meta` (it must be `MetaDyn`, or `Symbol` for a `reflect/Symbol`). |
| `E-META-MOCK-IN-PROD` | `MockReplace` wrapper remains active during a non-test `cinch build`. |
| `W-META-WRAP-INLINED` | Cross-module inlining bypassed a `world` linker hook (rebuild dependency with `--preserve-wrap-hooks`). |

For a guided walkthrough, see the [relational metaprogramming tutorial](../learn/18-staging-and-macros.md).
