# Convergent Relational Metaprogramming Specification

**Status:** Draft 0.3 Design Specification (not yet implemented; builds on [`surface-syntax-v2-proposal.md`](surface-syntax-v2-proposal.md), Cinch's incremental query engine in [`seed/src/query.rs`](../seed/src/query.rs), and compiled interface metadata in [`seed/src/interface.rs`](../seed/src/interface.rs)).

---

## Table of Contents

1. [Executive Summary & Guiding Thesis](#1-executive-summary--guiding-thesis)
2. [Surface Syntax & Formal Grammar](#2-surface-syntax--formal-grammar)
3. [Data Model: Tables, Lattices, Scopes, and Visibility](#3-data-model-tables-lattices-scopes-and-visibility)
4. [Compilation Pipeline & Mutually Recursive Modules](#4-compilation-pipeline--mutually-recursive-modules)
5. [Built-in Compiler Tables (`meta/*` and `compiler/*`)](#5-built-in-compiler-tables-meta-and-compiler)
6. [Generics, Deriving, and Instance Generation](#6-generics-deriving-and-instance-generation)
7. [Security, Permissions, and Explicit Plugin Opt-In](#7-security-permissions-and-explicit-plugin-opt-in)
8. [Formal Semantics: Stratification, Termination, Determinism, and Hygiene](#8-formal-semantics-stratification-termination-determinism-and-hygiene)
9. [Query Planner & Semi-Naive Fixed-Point Engine](#9-query-planner--semi-naive-fixed-point-engine)
10. [Incremental Compilation, `.cinchif` Format, and Self-Hosted Parity](#10-incremental-compilation-cinchif-format-and-self-hosted-parity)
11. [Deep Language & Tooling Integrations (Phase 2)](#11-deep-language--tooling-integrations-phase-2)
12. [Complete End-to-End Walkthroughs](#12-complete-end-to-end-walkthroughs)
13. [CLI Tooling, Diagnostic Catalog, and Implementation Roadmap](#13-cli-tooling-diagnostic-catalog-and-implementation-roadmap)
14. [Grammar & Compiler Surface Retired by Relational Metaprogramming](#14-grammar--compiler-surface-retired-by-relational-metaprogramming)

---

## 1. Executive Summary & Guiding Thesis

### 1.1 The single unifying thesis

**Cinch's compile-time metaprogramming system is a convergent relational spreadsheet.**

Every compile-time fact—whether produced by the parser, name resolver, type/effect checker, call-graph extractor, external schema snapshot, or user-authored library—lives in a typed **`meta table`** (a set of records) or **`meta lattice`** (a map from keys to join-semilattice cells). Compile-time logic is written as ordinary Cinch list-monad `do` comprehensions (`<-`, `guard`, `group-by`, `sort-by`) inside **`meta rule`** declarations, which run to a unique, order-independent least fixed point.

Crucially, **compiler outputs are tables too.** Diagnostics (`compiler/Diagnostic`, including SARIF `code_flow` paths), generated declarations (typed by kind: `compiler/TypeDecl`, `compiler/InstanceDecl`, `compiler/ValueDecl`), scope restrictions (`compiler/HideSymbol`, giving "Safe Haskell" and domain-restricted subsets as a 10-line query!), derive requests (`compiler/DeriveRequest`), proof-guided rewrite rules (`compiler/RewriteRule`, unifying tactics and optimizer), extensible sum variants (`compiler/OpenVariant`), discovered tests (`compiler/Test`), build artifacts (`compiler/Artifact`), optimization hints (`compiler/OptHint`), and verification obligations (`compiler/ProofObligation`) are all writable built-in tables. A lint plugin, a `ToJson` deriver, an HTTP route generator, a Safe-Cinch dialect enforcer, a proof-guided optimizer, and a CodeQL-grade interprocedural taint analyzer are all the exact same construct: a `meta rule` reading converged tables and executing `insert` into `compiler/*`.

### 1.2 The 3-sentence mental model (all a developer needs day-to-day)

You do **not** need to think about Datalog theory or SCCs to write lints, derivers, or generators. Remember three rules:

1. **Tables only grow, never shrink.** A `meta table` collects unique rows; a `meta lattice` merges per-key cells monotonically with `join` (e.g., `Set` union, `BoolOr`, `Max`, or `Const` which flags conflicts). Even "deleting" a symbol from a module's scope is monotonic insertion into `compiler/HideSymbol`!
2. **Wait for a table to finish before summarizing or negating it.** Reading rows (`x <- Table`) can participate in cycles across modules; summarizing (`sort-by`, `group-by`, `count`, `shortest-witness`) or negating (`none?`) waits for the tables it reads to settle—just like a spreadsheet `SUM()` formula waits for its input column.
3. **Compiler outputs are tables you `insert` into.** Need a lint warning or SARIF taint alert? `insert compiler/Diagnostic (...)`. Need a derived instance? `insert compiler/InstanceDecl (...)`. Need to ban unsafe code in `#![safe]` modules? `insert compiler/HideSymbol (...)`. Need a conditional verified rewrite? `insert compiler/RewriteRule (...)`. Need an OpenAPI file? `insert compiler/Artifact (...)`.

#### Quick-reference cheat sheet

| Question | Answer |
| --- | --- |
| *"I want to collect a set of items (routes, DB calls, tests)."* | `meta table Name = { ... }` + `insert Name { ... }` |
| *"I want one merged answer per key (PII tags, intervals, uniqueness check)."* | `meta lattice Name (k: K): Set T` (or `BoolOr`, `Const T`, `Max Nat`, or custom lattice with `widen`) + `join-cell Name k v` |
| *"I want to check if the user wrote a manual override without causing a cycle."* | Query `none?` against **`meta/source-instances`** (frozen source code), not `meta/instances` (which grows as derivers run) |
| *"I want to remove/ban symbols from a module's scope (Safe Cinch, `#![no-alloc]`, layer boundaries)."* | `insert compiler/HideSymbol { in_module, symbol, reason, span }` |
| *"Which scope prefix should I write?"* | `local/` = this file; `package/` = this package + direct dep exports; `world/` = entire linked program (root binaries, tests, deferred `world` rules) |
| *"Which `compiler/*` decl sink should I write to?"* | `compiler/TypeDecl` (emits `data`/`type`), `compiler/InstanceDecl` (emits `instance`), `compiler/ValueDecl` (emits functions/values) |

### 1.3 What this eliminates and unifies

| Legacy problem | How other ecosystems cope | How Cinch's relational spreadsheet solves it |
| --- | --- | --- |
| **Order-dependent macros** | Template Haskell top-to-bottom splice barriers; Zig/Nim imperative `comptime` order sensitivity | Monotone fixed-point evaluation across the whole module/package/world graph—order-independent by construction |
| **Mutually recursive modules** | Haskell `.hs-boot` files | Package-wide declaration header indexing + SCC interface hashing (§4.2); mutually recursive modules and mutually recursive generated code work natively |
| **Cross-module discovery** | Rust `inventory`/`linkme` linker-section hacks; manual route/test registries; out-of-band `build.rs` | Typed `package`- and `world`-scoped fact tables serialized canonically in `.cinchif` |
| **Slow `GHC.Generics` vs hardcoded deriving** | `GHC.Generics` `M1`/`Sum`/`Prod`/`K1`/`Rep` quadratic compile times, or 2,197 lines of hardcoded `seed/src/derive.rs` | Delete `derive.rs`; every library writes a ~30-line `meta rule` emitting flat $O(N)$ instances with full type, instance, and cross-module field knowledge |
| **Separate static-analysis / CodeQL pipelines** | Out-of-band CodeQL DB extraction + YAML Models-as-Data + read-only CI alerts | Full CodeQL parity (parameterized `meta/taint` IFDS libraries, demand-driven AST/SSA/Store-Read/Guard/Dominator tables, `widen` abstract interpretation, `shortest-witness` SARIF `codeFlows`) running incrementally live in the compiler & LSP |
| **Hardcoded safe subsets (`Safe Haskell`)** | Special-purpose compiler flags (`-XSafe`, `-XTrustworthy`) unable to express domain subsets | Monotone `compiler/HideSymbol` turns Safe Cinch, `#![no-alloc]`, and architectural layering into 10-line user queries |
| **Syntactic-only fusion `rewrite` rules** | Unconditional function-composition fusion disconnected from proofs and analyses | `compiler/RewriteRule` backed by kernel-checked lemmas with conditional guard/lattice/effect side conditions shared by both tactics and optimizer |
| **Uninspectable macro magic** | `-ddump-splices` / `cargo expand` text dumps | `cinch meta inspect`, `cinch meta explain` (exact derivation trees), `cinch meta diff`, and live LSP cell badges |

### 1.4 Non-goals

- **No separate SQL/LINQ DSL:** queries are ordinary Cinch `do` blocks over a `Query` monad; the compiler's query planner lifts equality `guard`s into $O(1)$ hash-index joins transparently.
- **No ambient third-party side effects:** importing a dependency never silently executes its `meta rule`s or lets it inject declarations/diagnostics into your package; write permissions are explicit and capability-scoped (§7).
- **No non-deterministic or order-dependent compilation:** parallel builds must produce bit-identical ASTs, `.cinchif` hashes, and object files (§8.3).

---

## 2. Surface Syntax & Formal Grammar

All compile-time definitions use one consistent keyword—**`meta`** (retiring Draft 0.2's `stage`, `macro`, and `generate`)—and follow Draft 0.3's tight-delimiter, `where`-less layout rules ([`surface-syntax-v2-proposal.md`](surface-syntax-v2-proposal.md) §2–§4).

### 2.1 Core declarations (the irreducible primitives)

```cinch
-- 1. Set table with Postgres-style declarative constraints (desugar to stratified lints + FK join hints)
#[key(method, path)]
#[check(not (string/starts-with path "//"), "route path cannot start with //")]
#[foreign-key(handler -> meta/functions.symbol)]
meta table Route = {
  method: types/Method,
  path: String,
  handler: Symbol,
  auth: AuthLevel,
}

-- 2. Join-semilattice table (maps keys to monotonically ascending lattice cells)
meta lattice TouchesPii (fn: Symbol): Set PiiKind
meta lattice NeedsJson  (ty: Symbol): BoolOr
meta lattice FieldDoc   (owner: Symbol, field: String): Const String

-- 3. Typed attribute declaration (Lean 4 `register_attr` meets relational tables!):
--    Typechecks args at attribute sites, catches typos (`#[rute]` -> error), drives LSP autocomplete,
--    AND automatically populates a typed `meta table` (`attr/route`), eliminating manual string parsing!
meta attr route (method: types/Method, path: String) on Function
meta attr db-query () on Function
meta attr reads-pii (kind: PiiKind) on Function

-- 4. Direct top-level fact publication (order-independent, allowed in any module)
fact Route { method = Get, path = "/health", handler = 'health-check, auth = Public }
fact TouchesPii 'db/users/load-email = set/singleton Email

-- Scoped facts & rules (Lean 4 `open scoped` semantics): inactive until a module writes `use meta FastMath`
scoped fact compiler/RewriteRule { ... }

-- 5. Compile-time-only helper function (erased from runtime binaries).
--    Note: ANY ordinary pure, total Cinch function over `MetaData` types (like `data/list/map`
--    or `pascal-case`) can be called directly from `meta rule`s WITHOUT a `meta` prefix!
--    Use `meta` only when a helper references `Query`/`Rule`/`*DeclAst` or should be compile-time-only.
meta has-attr: Symbol -> String -> Bool
meta has-attr sym name = any? (package/meta/attrs { target = sym, name = name })

-- 6. Convergent rule (reads typed `attr/route` directly—zero manual arg parsing!)
meta rule collect-routes = do
  a <- package/attr/route
  f <- package/meta/functions { symbol = a.target }
  insert Route { method = a.method, path = a.path, handler = f.symbol, auth = attr-or f.attrs "auth" Required }

-- 7. Extensible sum type (sealed at package or world scope via compiler/OpenVariant)
open data AppError (scope = world)
  | NotFound String
  | Unauthorized
```

### 2.2 Ergonomic sugar (100% desugared to `meta rule` / `fact`)

To keep common patterns concise without multiplying compiler concepts, five familiar forms are defined as **pure syntactic sugar** over `fact` / `meta rule` + `insert compiler/*` (note that Draft 0.2's standalone `generate` keyword is retired—`meta rule` + `insert compiler/{Type,Instance,Value}Decl (decl/here ...)` replaces it directly):

1. **`deriving (...)` on `data`:**
   ```cinch
   data User = { id: UserId, name: String }
     deriving (Eq, ToJson (json/snake-case))
   ```
   Desugars at parse time into `fact compiler/DeriveRequest` rows:
   ```cinch
   fact compiler/DeriveRequest {
     target = 'User, signature = 'Eq, options = None,
     target_module = current-module, span = <span of Eq>,
   }
   fact compiler/DeriveRequest {
     target = 'User, signature = 'ToJson, options = Some (meta-encode json/snake-case),
     target_module = current-module, span = <span of ToJson>,
   }
   ```

2. **`extend <OpenType> | ...` (extending an `open data` type):**
   ```cinch
   extend core/errors/AppError
     | CardDeclined String
     | InsufficientFunds { needed: Nat, available: Nat }
   ```
   Desugars into `fact compiler/OpenVariant` rows anchored to the enclosing module.

3. **`meta lint <name>`:**
   ```cinch
   meta lint no-n-plus-one = do
     rep <- calls/repeated world
     q   <- calls/reaches-attr world "db-query" { fn = rep.callee }
     warn-at rep.span ("potential N+1 query in " <> show rep.caller)
   ```
   Desugars into a `meta rule` whose `warn-at` / `error-at` / `hint-at` helpers emit rows into `compiler/Diagnostic` with `code = "no-n-plus-one"`, automatically filtering against `compiler/AllowLint`.

4. **`#[rewrite]` / `#[rewrite(target = ...)]` on an equality lemma:**
   ```cinch
   #[rewrite]
   sorted-find-eq: (xs: Array a) -> (k: a) -> %0 (is-sorted xs) -> linear-find xs k == binary-search xs k
   ```
   Desugars into a `fact compiler/RewriteRule` row anchored to the kernel-checked lemma (§11.8).

5. **`#[allow(<lint-code>)]` / `#[deny(<lint-code>)]`:**
   Desugars into `fact compiler/AllowLint` / `fact compiler/DenyLint` rows anchored to the annotated declaration or module.

### 2.3 Query combinators & `do` comprehension surface

Inside a `meta rule` (or any `meta` function returning `Query a` or `Rule`), `do` defaults to the built-in `Query` / `Rule` monad (no `using` / `Sequencing` dictionary boilerplate):

| Combinator | Type | Stratification | Description |
| --- | --- | --- | --- |
| `x <- table` | `Table row -> Query row` | Positive (`+`) | Draw each row from a `meta table`, `meta lattice` (as `(key, val)`), or sub-query |
| `x <- Table { k1 = e1, ... }` | `Table row -> Query row` | Positive (`+`) | **Keyed indexed lookup** — syntactic sugar for `x <- Table; guard (x.k1 == e1 && ...)` that directly specifies an $O(1)$ hash probe and makes accidental Cartesian joins nearly impossible |
| `v <- Lattice[key]` | `Lat k l -> Query l` | Positive (`+`) | **$O(1)$ indexed lattice cell lookup** — binds the non-`bottom` cell value at `key` (skips `bottom` cells automatically) |
| `guard cond` | `Bool -> Query Unit` | Positive (`+`) | Filter rows; equality guards between drawn variables compile to the exact same $O(1)$ hash joins as keyed lookups (§9.2) |
| `insert Table row` | `Table row -> row -> Rule` | Positive (`+`) | Monotonically insert `row` into set table `Table` (user or `compiler/*`) |
| `join-cell Lat key val` | `Lattice l => Lat k l -> k -> l -> Rule` | Positive (`+`) | Monotonically join `val` into lattice cell `Lat[key]` |
| `reach+ edge-q` / `reach* edge-q` | `Query (a, a) -> Query (a, a)` | Positive (`+`) | Built-in transitive / reflexive-transitive closure (compiles directly to semi-naive linear recursion) |
| `any? q` | `Query a -> Bool` | Positive (`+`) | Existential check; monotone over positive sub-queries |
| `none? q` | `Query a -> Bool` | **Negative (`-`)** | Negated existential; forces strict stratum boundary (§8.1) |
| `group-by key-fn q` | `(a -> k) -> Query a -> Query (k, List a)` | **Aggregate (`-`)** | Groups converged rows canonically by `key-fn`; forces strict stratum boundary |
| `sort-by key-fn q` | `Compare k => (a -> k) -> Query a -> Query (List a)` | **Aggregate (`-`)** | Materializes converged rows into a canonically sorted `List a`; forces strict stratum boundary |
| `count q` | `Query a -> Nat` | **Aggregate (`-`)** | Cardinality of converged query; forces strict stratum boundary |
| `to-list q` | `Query a -> Query (List a)` | **Aggregate (`-`)** | Materializes rows in canonical deterministic order (§8.3) |
| `shortest-witness Table row` | `Table row -> row -> Query (List WitnessStep)` | **Aggregate (`-`)** | Deterministic BFS over `DerivationTrace` returning the shortest canonical provenance path for SARIF `codeFlows` (§11.6) |

> **Design rule:** `any?` and `reach+`/`reach*` are monotone and allowed inside recursive cycles; `none?`, `group-by`, `sort-by`, `count`, `to-list`, and `shortest-witness` are stratified and wait for the tables they read to converge.

A draw's pattern may fail to match. `True <- world/UsesUnsafe[c.callee]` keeps the rows whose cell holds `True`, `(fn, True) <- world/UsesUnsafe` draws a lattice row as its keys then its value and keeps those whose value is `True`, and `Some x <- q` keeps the rows holding `Some`, binding `x`. A row the pattern does not match is dropped exactly as a `guard` drops it: a query is a list of rows, and a failed match yields none (list-monad, `MonadFail` semantics). This holds only in `meta rule` and `Query` bodies; an ordinary `do` block still requires an exhaustive pattern.

### 2.4 Ergonomic row builders & multi-slot `quote-decls` templates

Two standard-library ergonomics prevent metaprogramming code from drowning in boilerplate:

1. **Smart row builders (`meta/compiler`):** Instead of filling 7-field record literals on every `insert`, `diag/*`, `decl/*`, `test/*`, and `artifact/*` construct the exact `compiler/*` rows with sensible defaults:
   ```cinch
   insert compiler/Diagnostic (
     diag/warning "no-n-plus-one" rep.span ("potential N+1 query in " <> show rep.caller)
       |> diag/note q.via_span "database query reached here"
       |> diag/path witness-steps
       |> diag/for-symbol rep.caller
       |> diag/fix (lookup-batch-replacement rep.callee rep.span)
   )
   insert compiler/InstanceDecl (decl/in req.target_module req.span inst-ast)
   insert compiler/Artifact     (artifact/json "openapi.json" (render-openapi routes))
   ```

2. **Multi-slot repetition splices in `quote-decls` + `meta/ast` constructors:**
   Legacy Draft 0.2 quotations ([`seed/src/ast.rs:710-716`](../seed/src/ast.rs#L710-L716)) only supported expression splices `$(e)` and declaration-name splices (`Decl::NameSpliced`), which cannot express dynamic constraint lists, `case` alternatives, or record fields cleanly. Draft 0.3 adds **typed structural splice slots** alongside a compact `meta/ast` builder module (`ast/alt`, `ast/pat-ctor`, `ast/field-pat`, `ast/field-init`, `ast/stmt`):

   | Splice slot | Expected type | Where valid |
   | --- | --- | --- |
   | `$(e)` | `ExprAst` / `Symbol` / `TypeExpr` | Expression, name, field-access (`a.$(f.name)`), or type position |
   | `$(#constraints cs)` | `List ConstraintAst` | Instance / function constraint prefix (`$(#constraints ctx) => ...`) |
   | `$(#alts as)` | `List AltAst` | Inside `case scrut of $(#alts ...)` |
   | `$(#fields fs)` | `List FieldAst` | Inside record literals, patterns, or `data` record definitions |
   | `$(#stmts ss)` | `List StmtAst` | Inside `do` blocks |
   | `$(#args xs)` | `List ExprAst` | Among an application's arguments (`$(f) $(#args xs)`) or a constructor pattern's (`Seg $(#args ps)`): as many arguments as `xs` holds |

   A quotation checked as `ExprAst`, `AltAst`, `FieldAst` or `StmtAst` is untyped syntax, checked where it lands: a quoted alternative's pattern is checked against the scrutinee it lands under, never a placeholder. An `ExprAst` spliced where a pattern belongs is the pattern it spells (`Seg a0 a1`, however the application nests). A quotation takes its kind from the type it is expected at, including through a call: `foldr (\x r -> quote-value { if $(x) then $(r) else False }) (quote-value { True }) xs` builds `ExprAst` where the call is expected at `ExprAst` and `Code Bool` where it is expected at `Code Bool`, and a splice of a lambda parameter is checked once the call fixes the parameter's type. In a meta function, a quotation bound by a `let` without a signature takes its kind from its uses (spliced into syntax it is `ExprAst`); one its uses leave undecided is typed code. A quotation's own binders are renamed by hygiene, so a binder that separately built code reads is spliced in: `parse-json $(ast/var "v") = ...`, `\$(ast/var "obj") -> ...`.

   A plain value spliced with `$(e)` reifies to the syntax it stands for: a `Symbol` to the symbol constant, a `Name` to a reference to the binding it names, and a `Nat` or `Int` to the integer literal it is, of whichever numeric type it lands at (`$(list/length-nat c.arg_types)` is `2` at `Int`, `U64`, or `Nat` alike).

   The `meta/ast` builders are ordinary `meta` functions over these quotations, read under the `ast` qualifier (`import meta/ast as ast`):

   | Builder | Builds |
   | --- | --- |
   | `ast/var "a0"` | a reference to the name, a variable or (capitalized) constructor; in a pattern, a binder. Hygiene leaves the name alone, so a pattern and a separately built body agree on it |
   | `ast/vars "a" n` | `a0 ... a(n-1)` as `var`s |
   | `ast/con 'Seg` | the constructor the symbol names, read where the code lands |
   | `ast/app f x`, `ast/apply f xs` | `f x`; `f` applied to every element of `xs` in one flat application |
   | `ast/pat-ctor 'Seg ps` | the constructor pattern `Seg p1 ... pn` |
   | `ast/tuple a b` | the pair `(a, b)`, an expression or a pattern |
   | `ast/alt pat body` | the alternative `pat -> body`, an `AltAst` |
   | `ast/lam pat body` | the lambda `\pat -> body` |
   | `ast/string-lit s`, `ast/bool-lit b` | the literal `"s"`; `True` or `False` |
   | `ast/list xs` | the list `Cons x1 (... (Cons xn Nil))` of the elements of `xs` |
   | `ast/option o` | `Some x` or `None` |

   A quoted instance with no parameter list (`instance $(name): $(#constraints ctx) => Eq $(ty.applied_type)`) quantifies the variables of its head in the order they occur there, then any its context alone mentions, so a derived instance takes the type's parameters in declaration order.

   This turns a complete, flat $O(N)$, type-aware `Eq` deriver into 3 readable lines:
   ```cinch
   meta build-flat-eq: TypeInfo -> List ConstraintAst -> List FieldInfo -> InstanceDeclAst
   meta build-flat-eq ty ctx fields = quote-instance
     instance $(#constraints ctx) => Eq $(ty.applied-type)
       (==) a b = $(fold-and (list/map (\f -> [| a.$(f.name) == b.$(f.name) |]) fields))
   ```

### 2.5 Formal EBNF delta (extending [`surface-syntax-v2-proposal.md`](surface-syntax-v2-proposal.md) §8)

```ebnf
meta_decl       = meta_table_decl
                | meta_lattice_decl
                | meta_attr_decl
                | meta_rule_decl
                | meta_lint_decl
                | meta_test_decl
                | meta_fn_decl
                | fact_decl
                | open_data_decl
                | extend_decl ;

meta_table_decl = "meta", "table", con_id, "=", "{", field_decl_list, "}" ;

meta_lattice_decl
                = "meta", "lattice", con_id, "(", param_list, ")", ":", type_expr ;

meta_attr_decl  = "meta", "attr", var_id, "(", [ param_list ], ")",
                  [ "on", attr_target_list ] ;

meta_rule_decl  = [ "scoped" ], "meta", "rule", var_id, [ ":", type_expr ], "=", expr ;

meta_lint_decl  = [ "scoped" ], "meta", "lint", var_id, "=", expr ;

meta_test_decl  = "meta", "test", string_lit, "=", expr ;

meta_fn_decl    = "meta", var_id, ":", type_expr, decl_sep,
                  "meta", var_id, { pat }, "=", expr ;

fact_decl       = [ "scoped" ], "fact", table_ref, fact_payload ;
fact_payload    = "{", field_init_list, "}"             (* set table row *)
                | { atom_expr }, "=", expr ;            (* lattice cell  *)

open_data_decl  = "open", "data", con_id, [ "(", "scope", "=", ("package" | "world"), ")" ],
                  { binder }, [ ":", type_expr ], { deriving_clause },
                  [ "|", ctor_list ] ;

extend_decl     = "extend", con_path, "|", ctor_list ;

table_ref       = [ ("local" | "package" | "world"), "/" ], qualified_con_or_meta_path ;
table_query     = table_ref, [ "{", field_init_list, "}" | "[", expr_list, "]" ] ;

use_meta_decl   = "use", "meta", module_path,
                  [ "(", expr_list, ")" ],              (* parameterized meta module args *)
                  [ "as", var_id ] ;

deriving_item   = con_path, [ atom_expr ] ;             (* optional strategy value *)

quote_expr      = ("quote-decls" | "quote-type" | "quote-instance" | "quote-value"), decl_block ;
splice_slot     = "$(", [ "#", ("constraints" | "alts" | "fields" | "stmts" | "ctors" | "args") ], expr, ")" ;
```

Lexer / layout notes:
- `meta` and `fact` are new reserved keywords (replacing Draft 0.2's `stage`, `macro`, and `generate`). `open`, `extend`, `scoped`, `attr`, `table`, `lattice`, `rule`, `lint`, `test`, `local`, `package`, `world`, `insert`, `join-cell` are **contextual keywords** (valid identifiers in ordinary runtime code, keyword-interpreted only in their syntactic headers or before tight `/` in `table_ref`).
- `meta/types`, `compiler/InstanceDecl`, etc. lex cleanly under Draft 0.3's tight-slash rule (`surface-syntax-v2-proposal.md` §2.2).

### 2.6 Dead-easy authoring for humans & LLMs (`meta/std`, inline `meta test`, & `cinch meta schema`)

Four design choices make writing correct, fast rules effortless on the first try—both for everyday developers and for LLM coding agents:

1. **Keyed lookups (`Table { k = v }`, `Lattice[k]`) prevent join mistakes:**
   Writing `f <- package/meta/functions { symbol = a.target }` and `pii <- world/TouchesPii[edge.callee]` reads like a direct map lookup instead of a 2-line scan-and-guard, while still lowering to the exact same $O(1)$ `HashJoin` as `guard (f.symbol == a.target)`. If someone omits the join key entirely and creates an accidental cross-product, the compiler immediately emits `W-META-CARTESIAN` at compile time (§9.2).
2. **Batteries-included `meta/std` recipes (cover 90% of rules in 3–5 lines):**
   Pre-indexed, shared-subquery helpers in `meta/std` eliminate boilerplate for the five most common patterns:
   - **`calls/reaches-attr scope "attr"` / `calls/reaches-effect scope 'Eff`:** transitive call-graph reachability across direct calls, `meta/method-calls`, `meta/effect-ops`, AND `meta/arg-fns` callbacks (stopping at optional barrier attributes!).
   - **`calls/repeated scope`:** every call inside a recursive loop or passed to a looping higher-order combinator (`list/map`, `for-each`, `over .[]`).
   - **`scope/forbid-attr-in` / `scope/forbid-module-in`:** one-line `compiler/HideSymbol` rules for Safe Cinch, `#![no-alloc]`, and architectural layering.
   - **`taint/check { sources, sinks, sanitizers, guards }`:** record-configured wrapper around `meta/taint` when you don't need a custom `named instance`.
   - **`meta/derive` (`derived-constraints`, `source-instance`, `fields-of`, `ctors-of`):** one-line constraint & field queries for $O(N)$ flat derivers.

   For example, the full interprocedural N+1 query lint collapses to **4 lines**:
   ```cinch
   meta lint no-n-plus-one = do
     rep <- calls/repeated world
     q   <- calls/reaches-attr world "db-query" { fn = rep.callee }
     warn-at rep.span ("potential N+1 query: " <> show rep.callee <> " reaches " <> show q.target)
   ```
3. **Zero-setup inline `meta test` blocks (~20 ms in-memory feedback loop):**
   Rules, lints, derivers, and `HideSymbol` restrictions can be unit-tested right beside their definitions with zero temp directories or external fixtures:
   ```cinch
   meta test "n-plus-one flags list/map over DB helper" =
     check-snippet """
       #[db-query]
       load: Int -> [IO r] Int
       load x = ...
       helper x = load x
       bad xs = list/map helper xs
     """
     |> expect-diagnostic "no-n-plus-one" (line = 5)
   ```
   `cinch test` runs `meta test` blocks in-memory against the real compiler pipeline (`expect-diagnostic`, `expect-no-diagnostics`, `expect-hidden`, `expect-derives`, `expect-table-contains`), giving both developers and LLMs instant red/green iteration.
4. **Zero-hallucination schema discovery (`cinch meta schema --json`):**
   Unlike CodeQL's language-specific OO class hierarchies, Cinch exposes one flat relational schema. Running `cinch meta schema --json` outputs every `meta/*`, `compiler/*`, and in-scope user table/lattice with exact field names, types, primary keys, and pre-built indices—feeding LSP autocomplete and LLM tool calls directly so field names are never guessed.

---

## 3. Data Model: Tables, Lattices, Scopes, and Visibility

### 3.1 The `MetaValue` universe

Every column of a `meta table` and every key/value of a `meta lattice` must have a type satisfying the compiler-derived `MetaData` constraint. A type `T` satisfies `MetaData` iff:

1. `T` is a ground primitive (`Bool`, `Int`, `Nat`, `U8`..`U64`, `I8`..`I64`, `Char`, `String`, `Bytes`), OR
2. `T` is a built-in reflection handle (`Symbol`, `ModulePath`, `TypeId`, `TypeExpr`, `Scheme`, `Span`, `ExpId`, `DeclAst`, `ExprAst`, `CoreBlockId`, `CoreVarId`), OR
3. `T` is a standard finite container (`Option a`, `List a`, `Set a`, `Map k v`) whose arguments satisfy `MetaData`, OR
4. `T` is a `data` record or sum type whose constructors are non-existential and whose non-erased fields all satisfy `MetaData`.

**Excluded from `MetaData`:** function closures (`a -> b`), suspended effect computations (`[e] a`), `Mut` references, `ForeignPtr`s, and `codata` streams.

**Required operations (automatically synthesized for every `MetaData` type):**
- Structural `Eq` (for set deduplication and hash joins),
- Total structural `Compare` (for canonical deterministic sorting),
- Deterministic 128-bit content hash (`meta-hash`, for hash-join buckets and `.cinchif` fingerprints),
- Canonical `.cinchif` JSON/binary round-trip serialization.

#### Attributes as data (`Attr`, `AttrArg`)

An attribute is relational data, not a handle. `data/reflect` (re-exported by the prelude) declares it, and every `attrs` column below is a `List Attr`:

```cinch
data AttrArg
  | AttrFlag: String -> AttrArg                 -- flatten, C, text/show/Show
  | AttrKeyed: String -> AttrArg -> AttrArg     -- field_label = "snake_case"
  | AttrString: String -> AttrArg               -- "/users"
  | AttrInt: Int -> AttrArg                     -- 2000, -1
  | AttrBool: Bool -> AttrArg                   -- True, false
  | AttrCall: String -> List AttrArg -> AttrArg -- always(fast)
  | AttrText: String -> AttrArg                 -- n - 1 (any other argument, as written)

data Attr = { name: String, args: List AttrArg }
```

The compiler builds the arguments from the attribute's source: the comma-separated items between its parentheses (or the one value after `#[name=...]`), each read in this order as a whole string literal, an integer literal, a boolean literal, a bare (possibly qualified) name, `key = value` (an `=` at the item's top level that is not part of `==`, `/=`, `<=`, `>=` or `!=`, with the value read by the same rules), a call `name(args)`, and otherwise the item's text. `#[json(field_label = "snake_case", omit_nothing)]` is `Attr { name = "json", args = [AttrKeyed "field_label" (AttrString "snake_case"), AttrFlag "omit_nothing"] }`; `meta/attrs.args` is the same argument list.

Two helpers read attribute lists, and a third the attributes of a declaration:

- `has-attr-in: List Attr -> String -> Bool` holds when some attribute matches the key. A key matches an attribute named exactly the key (`"safe"` is `#[safe]` or `#![safe]`, whatever its arguments), or an attribute `name` with a bare flag argument `flag` when the key is `name-flag` (`"json-flatten"` is `#[json(flatten)]`, alone or among other arguments).
- `attr-keyed: List Attr -> String -> String -> Option AttrArg` is the value of `key = value` in the first attribute with the given name that has one (`attr-keyed f.attrs "json" "rename"`).
- `meta has-attr: Symbol -> String -> Bool` holds when the declaration the symbol names carries an attribute matching the key, by the same rule, read from `world/meta/attrs` (every package the program sees): `has-attr c.caller "trustworthy"`. It is a query function, so a rule that calls it plans the read in place.

`Eq` is structural, and `Ord` orders an `AttrArg` by constructor and then its fields and an `Attr` by name and then its arguments, the order the relational engine sorts rows by.

### 3.2 Join-semilattices (`signature Lattice`)

```cinch
signature Lattice a
  bottom: a
  join: a -> a -> a
  -- Optional widening operator for infinite-height abstract-interpretation lattices
  -- (e.g., integer intervals `[lo, hi]`). Defaults to exact `next` for finite-height lattices.
  widen: a -> a -> a
  widen _ next = next

  law join-assoc (x: a) (y: a) (z: a) = join (join x y) z == join x (join y z)
  law join-comm  (x: a) (y: a)        = join x y == join y x
  law join-idem  (x: a)               = join x x == x
  law join-bot   (x: a)               = join bottom x == x
```

> **Widening (`widen`):** When a lattice cell updates more than `widen_threshold` times (default `8`, configurable via `#[widen-after(n)]`) in a recursive stratum, the semi-naive engine applies `widen old (join old val)` instead of `join old val` (§9.3). This makes textbook Cousot & Cousot abstract interpretation—such as integer `Interval` range analysis (`[0, 1] ∇ [0, 2] = [0, +∞]`)—converge in $O(1)$ iterations without hitting the convergence cap.

**Built-in certified lattice combinators (`meta/lattice`):**

| Type | `bottom` | `join a b` | Primary use |
| --- | --- | --- | --- |
| `BoolOr` | `False` | `a \|\| b` | Reachability / taint (`NeedsJson`, `IsRecursive`) |
| `BoolAnd` | `True` | `a && b` | Universal facts (bounded finite inputs) |
| `Max Nat` / `Min Nat` | `0` / `MaxBound` | `max a b` / `min a b` | Cost bounds, nesting depth, stack bounds |
| `Set a` | `set/empty` | `set/union a b` | Accumulated tags/effects (`TouchesPii`, `LocksHeld`) |
| `Map k v` (`Lattice v`) | `map/empty` | pointwise `join` | Nested per-field/per-path summaries |
| `Const a` | `Bottom` | `Bottom` → other; `Value x == Value y` → `Value x`; unequal → `Conflict x y` | Uniqueness / coherence / constant propagation! |
| `Priority p a` (`Compare p`) | `Bottom` | higher `p` wins; equal `p` with unequal `a` → `Conflict` | Explicit precedence (e.g., `Explicit > Derived > Default`) |
| Product records `{ f1: L1, f2: L2 }` | fieldwise `bottom` | fieldwise `join` | Multi-attribute analysis cells |

**`Const a` conflict semantics:**
Whenever a `meta lattice` whose value type contains `Const a` converges with any cell in state `Conflict x y` (and is marked `#[check-conflicts]`, which is the **default** for all `Const` lattices and all `#[key(...)]` tables), the compiler automatically emits a deterministic error into `compiler/Diagnostic` containing:
- The table/lattice name and key,
- Both conflicting values `x` and `y` in canonical order,
- The full `DerivationTrace` (rule name + input facts + source spans) for both `x` and `y`.

**Lattice law certification (honest 3-tier model):**
1. **Certified by construction (99% of lattices):** Any lattice built from the built-in combinators above (`BoolOr`, `BoolAnd`, `Max`, `Min`, `Set`, `Map`, `Const`, `Priority`, and product records thereof) is automatically certified with zero solver wait.
2. **Proof-verified custom lattices:** Custom finite-domain `Lattice` instances (enums, bitvectors, bounded records) can be certified directly via Cinch's `by bv_decide` / SMT law checker.
3. **Explicit `#[unchecked-lattice]` opt-in:** Custom lattices over recursive algebraic carriers (where automated SMT proofs aren't applicable) require `#[unchecked-lattice]` on the `instance Lattice`; in debug/test compiler runs, the evaluator asserts idempotence and commutativity on observed joins.

### 3.3 Query scopes and visibility rules

Separate compilation requires every table read to have an explicit, well-defined universe.

| Scope | Universe of visible rows | Private items visible? | Allowed in |
| --- | --- | --- | --- |
| **`local`** | Current module and its nested submodules only | Yes (current module) | Anywhere |
| **`package`** | All modules in the current package (including mutually recursive siblings) + exported rows from direct dependencies | Yes for current package; **exported only** for dependencies | Anywhere |
| **`world`** | Root package + **all** transitive dependencies' exported rows (merged from `.cinchif` / `.cinchpkg`) | Yes for root package; **exported only** for all dependencies | Root targets (binaries, tests, `foreign export` libs) **and** library-defined rules marked `world` (deferred until root link) |

A dependency's row is exported when its declaration is: its module's export surface (the one ordinary imports see) names it, or the module has no export list. A type's fields and constructors need the type exported with every constructor, so an opaque type or one exported without its constructors shows neither. Instances are global, like Haskell's: every instance in a read's scope is visible whether or not anything exports it, and an instance's `symbol` is always qualified by its module (`'Lib/Twin`), so two named instances sharing a name in different modules are two rows. A plugin's rules run for the packages that activate it (`use meta`, or a manifest grant), so those packages' private rows are visible to them as their own.

**Default unqualified table reference:**
- Inside a `meta rule`, an unqualified user table `Route` means `package/Route` unless the rule reads any `world/...` table, in which case the rule is automatically classified as a **Step 4 (`world`) rule** (and the compiler recommends qualifying `world/Route` explicitly for clarity).
- Built-in tables must always carry a scope prefix (`local/meta/types`, `package/meta/fields`, `world/meta/calls`) so the reader immediately knows the compilation boundary and incremental invalidation blast radius.

**Visibility annotations on user tables:**
- `meta table Foo` (default): **package-public / exportable** — rows published by modules in the package are serialized into `.cinchif` when the table itself is exported by its defining module.
- `#[private] meta table Scratch`: **package-internal only** — never serialized to `.cinchif`, invisible to downstream packages, zero impact on `iface_hash`.

---

## 4. Compilation Pipeline & Mutually Recursive Modules

### 4.1 The four-step pipeline

Because Cinch mandates explicit type signatures on all top-level declarations, the compiler cleanly separates **header discovery** from **body checking** across the entire package:

```text
┌─────────────────────────────────────────────────────────────────────────────┐
│ STEP 1: PARSE (per-module, fully parallel)                                  │
│  • Lex & parse all modules in the package (no import-order dependency).     │
│  • Populate: meta/modules, meta/imports, meta/attrs, meta/source-decls.     │
│  • Desugar: deriving(...) -> compiler/DeriveRequest, extend -> OpenVariant, │
│    #[allow] -> AllowLint, top-level `fact` rows -> user tables.             │
│  • Run Step-1 `meta rule`s (reading only Step-1 tables) to fixed point.     │
└──────────────────────────────────┬──────────────────────────────────────────┘
                                   ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│ STEP 2: RESOLVE & DERIVE (package-wide; mutually recursive modules allowed) │
│  Sub-step 2a (Frozen Source Snapshot):                                      │
│  • Condense intra-package imports into Module SCCs (§4.2.1).                │
│  • Resolve ALL source type heads, record fields, sum constructors,          │
│    type aliases, signatures, effect declarations, function schemes, and     │
│    source instances across ALL package modules simultaneously.              │
│  • Freeze: meta/source-types, meta/source-instances, meta/source-functions. │
│  • Seed growing tables: meta/types, meta/fields, meta/ctors, meta/functions,│
│    meta/signatures, meta/instances, meta/effects, meta/open-types.          │
│                                                                             │
│  Sub-step 2b (Stratified Fixed-Point Derivation):                           │
│  • Run package-scoped `meta rule`s stratified by dependency graph (§8.1):   │
│    - compiler/TypeDecl     -> feeds meta/{types,fields,ctors} (acyclic)     │
│    - compiler/OpenVariant  -> feeds meta/ctors (package-scoped open data)   │
│    - compiler/InstanceDecl -> feeds ONLY meta/instances (never types/fields)│
│    - compiler/ValueDecl    -> feeds ONLY meta/functions                     │
│    - compiler/DeriveRequest, compiler/Diagnostic, compiler/Test, Artifact   │
│  • Post-check: every `compiler/DeriveRequest` must be answered by an        │
│    instance or diagnostic (`E-META-UNHANDLED-DERIVE`).                      │
│  • Seal package-scoped `open data` types (assign dense unboxed tags).       │
└──────────────────────────────────┬──────────────────────────────────────────┘
                                   ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│ STEP 3: CHECK, CORE & LINT (package-wide; bodies parallel per module/SCC)   │
│  • Typecheck, effect-check, ownership-check, totality-check, and proof-check│
│    ALL source + generated function bodies against the converged Step-2      │
│    symbol/instance tables.                                                  │
│  • Lower to Core IR; extract call-graph & dispatch facts:                   │
│    meta/calls, meta/method-calls, meta/effect-ops, meta/handler-bindings,   │
│    meta/param-calls, meta/arg-fns, meta/fn-effects, meta/fn-allocs.         │
│  • (Demand-driven) If any active rule reads meta/core-* (exprs, call-args,  │
│    ssa, stores/reads, cfg, dominates, guards), extract lazily per fn.       │
│  • Run Step-3 package `meta rule`s (interprocedural lints, OptHints,        │
│    ProofObligations, Artifacts) to fixed point.                             │
│  • Emit per-module `.cinchif` (with SCC hash for cyclic modules, exported   │
│    facts, call summary, and `meta_reachable` Core units in `.cpk`) + `.o`.  │
└──────────────────────────────────┬──────────────────────────────────────────┘
                                   ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│ STEP 4: LINK / `world` (root binary, test runner, or `foreign export` lib)  │
│  • Load and union exported meta facts, open variants, instances, and call   │
│    summaries from root + ALL transitive dependency `.cinchif` / `.cinchpkg`.│
│  • Run global instance coherence check (`interface::check_coherence`).      │
│  • Run active deferred `world` rules (stratified):                          │
│    - Seal `world`-scoped `open data` types (emit linker tag symbols §11.2). │
│    - Generate `world` declarations (routers, dispatchers, test harnesses)   │
│      into compiler/{Type,Instance,Value}Decl -> check & compile root unit.  │
│    - Run `world` lints (N+1, PII, lock ordering, orphan events) ->          │
│      compiler/Diagnostic.                                                   │
│    - Emit `world` compiler/Artifact files & compiler/OptHint feeds to       │
│      `Cinch.PartialEval` before final LLVM codegen & link.                  │
└─────────────────────────────────────────────────────────────────────────────┘
```

### 4.2 Why mutually recursive modules work without `.hs-boot`

Consider `app/users.cinch` importing `app/orders (Order, orders-for-user)` while `app/orders.cinch` imports `app/users (User, UserId)`:

1. **Step 1** parses both files independently in parallel. No import needs to be resolved yet.
2. **Step 2a** constructs the package-wide name resolution environment from *all* parsed module headers in one pass:
   - Pass 2a.1: register all type/signature/effect/module symbol names across the package.
   - Pass 2a.2: resolve all type aliases (rejecting cyclic aliases), data field/ctor types, signature method types, function schemes, and source instance heads simultaneously.
   - Because top-level Cinch functions always have explicit type signatures, `orders-for-user`'s full `Scheme` is completely known before `get-user`'s body is ever touched.
3. **Step 2b** runs `meta rule`s over the converged package headers—so a rule in `text/json` can simultaneously see `User` and `Order` and emit mutually recursive `instance ToJson User` and `instance ToJson Order` into `app/users` and `app/orders` in the same fixed-point wave.
4. **Step 3** checks function bodies against the complete converged symbol/instance table. Cyclic value references (`f` calls `g` calls `f`) are checked via standard SCC totality/termination checking (`#[decreases]` / `#[diverges]`) across the package call graph.

#### 4.2.1 Solving `.cinchif` interface hashing and per-module `.o` DAGs for cyclic modules

Today, [`seed/src/interface.rs:360`](../seed/src/interface.rs#L360) and [`seed/src/check_decls.rs:27057`](../seed/src/check_decls.rs#L27057) reject module import cycles because each module's `Iface.imports` embeds every imported module's `iface_hash` ([`seed/src/check_decls.rs:28022`](../seed/src/check_decls.rs#L28022))—which would form an impossible cryptographic hash cycle for `app/users <-> app/orders`!

Draft 0.3 resolves this cleanly via **Module SCC hashing**:
- Condense the intra-package module import graph into strongly connected components (SCCs). Singleton SCCs (99% of modules) behave **identically** to today.
- For any cyclic SCC $C = \{M_1, \dots, M_k\}$:
  1. Compute each member $M_i$'s **own-surface hash** $h_{\text{own}}(M_i)$ (hashing its own exports, contracts, meta facts, and *external* `IfaceRef`s, while recording intra-SCC edges as `in_scc: true` without embedding the cyclic neighbor's final hash).
  2. Compute one canonical **`scc_hash`** $= H(\text{sort}([ (M_1, h_{\text{own}}(M_1)), \dots, (M_k, h_{\text{own}}(M_k)) ]))$ and stamp `scc_hash` on every member's `.cinchif` and intra-SCC `IfaceRef`.
  3. The parallel per-module build DAG (`cinch_bootstrap::module_build`) schedules **SCC nodes**: Step 2a/2b resolves the SCC together, and Step 3 still emits per-module `.o` files for $M_1 \dots M_k$ **in parallel** once their shared SCC interface is settled!
- **Cross-package cycles remain forbidden** (package dependencies in `.cinchpkg` stay a strict DAG).

### 4.3 Frozen `meta/source-*` vs. growing `meta/*` (zero override cycles)

A classic pitfall in reflective metaprogramming is: *"generate `instance Eq T` if `Eq T` does not exist."* Reading and writing the same `meta/instances` table through `none?` creates an unstratifiable negative cycle.

Cinch eliminates this with a dead-simple naming distinction:

| Frozen source table (sealed at Step 2a — safe for `none?`!) | Growing full table (source + generated — converges in Step 2b) |
| --- | --- |
| `meta/source-types` | `meta/types` |
| `meta/source-instances` | `meta/instances` |
| `meta/source-functions` | `meta/functions` |

**One-line rule of thumb:**
- Checking *"did the user manually write an override?"* → query `none?` on **`meta/source-instances`** (frozen before rules run → never cycles!).
- Checking *"does `T` have an instance (manual OR derived)?"* → query positively (`<-` or `any?`) on **`meta/instances`** (monotone → works across arbitrary cycles!).
- If a developer accidentally checks `none?` on `meta/instances` inside a deriver, `E-META-STRATIFY` points straight at the line and suggests `meta/source-instances`.

---

## 5. Built-in Compiler Tables (`meta/*` and `compiler/*`)

### 5.1 Read-only compiler tables (`meta/*`)

All `meta/*` tables are populated exclusively by the compiler. Direct `insert` into `meta/*` is a compile error (use the corresponding writable `compiler/*` table so ownership, hygiene, and coherence invariants are enforced).

> **Stability contract (Postgres `information_schema` vs. `pg_catalog`):**
> - **Stable tier (`meta/modules`, `meta/types`, `meta/fields`, `meta/ctors`, `meta/functions`, `meta/signatures`, `meta/instances`, `meta/calls`, `meta/deps`, `meta/tables`, `meta/columns`, `compiler/*`):** semver-stable, additive-only columns so ecosystem derivers and lints never break across minor compiler updates.
> - **Versioned internal tier (`meta/core-*`, `meta/elab-info`):** explicitly pinned to `core_schema_version` in `.cinchpkg`; `meta/std` provides stable query views over them to shield user rules from Core IR refactors.

#### Self-describing catalog & Step 1 tables (Syntax, Target, & Attributes)

| Table | Row schema | Primary key | Exported to `world`? |
| --- | --- | --- | --- |
| `meta/tables` | `{ name: Symbol, kind: TableKind, scope: Scope, primary_key: List String, is_private: Bool, span: Span }` | `name` | Exported tables (`information_schema.tables`) |
| `meta/columns` | `{ table: Symbol, name: String, col_type: TypeExpr, index: Nat, indexed: Bool }` | `(table, index)` | Exported tables (`information_schema.columns`) |
| `meta/modules` | `{ path: ModulePath, package: String, is_parameterized: Bool, exports: List Symbol, attrs: List Attr, span: Span }` | `path` | Yes (module headers) |
| `meta/imports` | `{ from_module: ModulePath, to_module: ModulePath, alias: Option String, is_meta: Bool, span: Span }` | `(from_module, to_module, span)` | Yes (public edges) |
| `meta/attrs` | `{ target: Symbol, name: String, args: List AttrArg, module: ModulePath, span: Span }` | `(target, name, span)` | Yes (for exported targets; typed `meta attr` also populates `attr/<name>`) |
| `attr/<name>` | `{ target: Symbol, module: ModulePath, span: Span, field: Option String, <one column per declared parameter> }` | `(target, field, span)` | Yes. A typed `meta attr` table; on a record field (`on Field`) `target` is the owning type and `field` the field's name, on a declaration `field` is `None`. Field attributes also appear, as `Attr` values, in `meta/fields.attrs` (not in `meta/attrs`). |
| `meta/target` | `{ arch: Arch, os: Os, abi: Abi, word_size: Nat, features: Set TargetFeature }` | singleton | Active compilation target (replaces bespoke `when` / `target rewrite` syntax) |

#### Step 2 tables (Resolved Types, Signatures, Functions, Instances)

| Table | Row schema | Primary key | Exported to `world`? |
| --- | --- | --- | --- |
| `meta/types` | `{ symbol: Symbol, module: ModulePath, name: String, params: List TypeParam, kind: Kind, shape: TypeShape, is_open: Bool, is_exported: Bool, attrs: List Attr, span: Span }` | `symbol` | Exported types |
| `meta/fields` | `{ owner: Symbol, ctor: Option Symbol, name: String, field_type: TypeExpr, index: Nat, multiplicity: Mult, erased: Bool, dependent_refs: List String, attrs: List Attr, span: Span }` | `(owner, ctor, index)` | Exported types (non-opaque) |
| `meta/ctors` | `{ owner: Symbol, name: String, arg_types: List TypeExpr, return_type: TypeExpr, index: Nat, is_record_ctor: Bool, attrs: List Attr, span: Span }` | `(owner, name)` | Exported types (non-opaque) |
| `meta/type-aliases` | `{ symbol: Symbol, module: ModulePath, params: List TypeParam, rhs: TypeExpr, is_exported: Bool, span: Span }` | `symbol` | Exported aliases |
| `meta/functions` | `{ symbol: Symbol, module: ModulePath, name: String, scheme: Scheme, effects: List EffectRef, constraints: List ConstraintRef, diverges: Bool, is_exported: Bool, attrs: List Attr, span: Span, is_prim: Bool, is_foreign: Bool }` | `symbol` | Exported functions; `is_prim` for a `prim` declaration, `is_foreign` for a `foreign import` binding |
| `meta/signatures` | `{ symbol: Symbol, module: ModulePath, params: List TypeParam, super_sigs: List ConstraintRef, methods: List MethodInfo, laws: List LawInfo, is_exported: Bool, span: Span }` | `symbol` | Exported signatures |
| `meta/source-instances` | `{ symbol: Symbol, module: ModulePath, signature: Symbol, head_type: TypeExpr, head_ctor: Symbol, constraints: List ConstraintRef, is_implicit: Bool, span: Span }` | `symbol` | All instances (global) |
| `meta/instances` | *(same schema as `meta/source-instances`, plus `origin: InstanceOrigin` = `Source \| Derived RuleId Span`)* | `symbol` | All instances (global) |
| `meta/effects` | `{ symbol: Symbol, module: ModulePath, ops: List EffectOpInfo, is_direct: Bool, is_concurrent: Bool, is_par_safe: Bool, is_exported: Bool, span: Span }` | `symbol` | Exported effects |
| `meta/open-types` | `{ symbol: Symbol, scope: OpenScope, module: ModulePath, params: List TypeParam, span: Span }` | `symbol` | Yes (for `world` open types) |

> `TypeShape = Record | Sum | SingleCtorWrapper | Codata | Opaque | OpenSum`.
> Note: `SingleCtorWrapper` identifies zero-cost newtype-shaped single-field records/ADTs so `deriving newtype` rules recognize them cleanly without ad-hoc heuristics. (`meta/source-types` and `meta/source-functions` have identical schemas to `meta/types` and `meta/functions`, frozen at Step 2a.)

#### Step 3 tables (Checked Bodies, Call/Dispatch Graph, and Demand-Driven Core IR)

| Table | Row schema | Populated | Exported to `world`? |
| --- | --- | --- | --- |
| `meta/calls` | `{ caller: Symbol, callee: Symbol, in_loop: Bool, is_tail: Bool, span: Span }` | Always (lightweight) | Compact summary (see §10.2) |
| `meta/method-calls` | `{ caller: Symbol, signature: Symbol, method: String, head_type: Option Symbol, in_loop: Bool, span: Span }` | Always (tracks typeclass dictionary dispatch, static or polymorphic) | Compact summary |
| `meta/effect-ops` | `{ caller: Symbol, effect: Symbol, op: String, in_loop: Bool, span: Span }` | Always (tracks algebraic `perform` / effect calls) | Compact summary |
| `meta/handler-bindings` | `{ handler_fn: Symbol, effect: Symbol, op: String, impl_fn: Symbol, span: Span }` | Always (links `handle ... with Eff` operations to handler implementations) | Compact summary |
| `meta/param-calls` | `{ fn: Symbol, param_index: Nat, in_loop: Bool, call_count: CallMult }` | Always (inferred for all higher-order functions like `list/map`, `for-each`, `over .[]`) | Yes (for exported HOFs) |
| `meta/arg-fns` | `{ caller: Symbol, callee: Symbol, arg_index: Nat, passed_fn: Symbol, span: Span }` | Always (tracks named fn refs and lifted lambda closures passed as callbacks) | Compact summary |
| `meta/fn-effects` | `{ fn: Symbol, effect: Symbol, direct: Bool }` | Always | Yes |
| `meta/fn-allocs` | `{ fn: Symbol, allocates_heap: Bool, alloc_sites: Nat }` | Always (from ownership/Perceus pass) | Yes (summary bool) |
| `meta/core-exprs` | `{ fn: Symbol, expr: CoreExprId, parent: Option CoreExprId, block: CoreBlockId, kind: CoreExprKind, type_id: TypeId, lit_val: Option MetaValue, span: Span }` | **Demand-driven** | Package-local (or opted-in) |
| `meta/core-call-args` | `{ fn: Symbol, call_expr: CoreExprId, callee_kind: CalleeKind, callee: Option Symbol, arg_index: Nat, arg_expr: CoreExprId, in_loop: Bool, span: Span }` | **Demand-driven** | Package-local |
| `meta/core-params` | `{ fn: Symbol, param_index: Nat, ssa_var: CoreVarId, param_type: TypeExpr, span: Span }` | **Demand-driven** | Package-local |
| `meta/core-returns` | `{ fn: Symbol, expr: CoreExprId, block: CoreBlockId, span: Span }` | **Demand-driven** | Package-local |
| `meta/core-ssa` | `{ fn: Symbol, ssa_var: CoreVarId, source_var: String, def_expr: CoreExprId, def_block: CoreBlockId, def_kind: SsaDefKind, span: Span }` | **Demand-driven** (handles both ANF values and `Mut` cells) | Package-local |
| `meta/core-ssa-phi` | `{ fn: Symbol, phi_var: CoreVarId, pred_block: CoreBlockId, incoming_var: CoreVarId }` | **Demand-driven** | Package-local |
| `meta/core-ssa-use` | `{ fn: Symbol, ssa_var: CoreVarId, use_expr: CoreExprId, use_block: CoreBlockId }` | **Demand-driven** | Package-local |
| `meta/core-stores` | `{ fn: Symbol, src_expr: CoreExprId, dst_var: CoreVarId, content: FlowContent, span: Span }` | **Demand-driven** (field/ctor/list/map/closure/Mut store steps) | Package-local |
| `meta/core-reads` | `{ fn: Symbol, src_var: CoreVarId, dst_var: CoreVarId, content: FlowContent, span: Span }` | **Demand-driven** (field/ctor/list/map/closure/Mut read steps) | Package-local |
| `meta/core-cfg` | `{ fn: Symbol, block: CoreBlockId, succ: CoreBlockId, kind: EdgeKind, in_loop: Bool }` | **Demand-driven** | Package-local |
| `meta/core-dominates` | `{ fn: Symbol, dom_block: CoreBlockId, block: CoreBlockId }` | **Demand-driven** (native $O(E)$ Lengauer-Tarjan; also `meta/core-post-dominates`) | Package-local |
| `meta/core-guards` | `{ fn: Symbol, cond_expr: CoreExprId, cond_block: CoreBlockId, guarded_block: CoreBlockId, sense: BranchSense, tested_var: Option CoreVarId, span: Span }` | **Demand-driven** (branch-condition guards for `BarrierGuard` / sanitizer / bounds checks) | Package-local |

> **`FlowContent`:** `FieldContent Symbol String | CtorArgContent Symbol Nat | ListElem | MapKey | MapValue | ClosureCapture Nat | MutCell`.
> **`BranchSense`:** `TrueBranch | FalseBranch | CtorBranch Symbol`.
> **`CoreExprKind`:** `LitInt | LitStr | LitBytes | Var | Call | Ctor | FieldProj | Case | Lam | Perform | Handle | Alloc`.
> **`SsaDefKind`:** `Param | Let | Phi | MutWrite | CallOut`.

#### Step 3 verification tables (Proofs, Assumptions)

| Table | Row schema | Populated | Exported to `world`? |
| --- | --- | --- | --- |
| `meta/lemmas` | `{ symbol: Symbol, conclusion_head: Symbol, lhs_head: Option Symbol, rhs_head: Option Symbol, is_eq: Bool, attrs: List Attr, span: Span }` | Always (for `Prop`-returning defs & `law`s) | Exported lemmas |
| `meta/proofs` | `{ symbol: Symbol, goal_prop: TypeExpr, status: ProofStatus, tactics_used: List String, elapsed_ms: Nat, span: Span }` | Always | Summary (status + elapsed) |
| `meta/assumptions` | `{ symbol: Symbol, kind: AssumptionKind, detail: String, span: Span }` | Always | Yes (strictly transitive!) |
| `meta/deps` | `{ from_sym: Symbol, to_sym: Symbol, kind: DepKind, span: Span }` | Always (unified `pg_depend` across types, calls, instances, effects, wraps) | Compact summary |
| `meta/compile-stats` | `{ symbol: Symbol, core_nodes: Nat, ir_bytes: Nat, proof_ms: Nat, opt_passes: Nat }` | Always (`pg_stat_*` telemetry for code-size / proof-budget lints) | Exported summary |
| `meta/rule-stats` | `{ rule: Symbol, stratum: Nat, iters: Nat, rows_emitted: Nat, elapsed_us: Nat }` | Always (live rule profiling) | Package-local |
| `meta/elab-info` | `{ span: Span, module: ModulePath, expected_ty: Option TypeExpr, inferred_ty: TypeExpr, goal_before: Option String, goal_after: Option String, local_ctx: List (String, TypeExpr) }` | **Demand-driven** (Lean 4 `InfoTree` for LSP Infoview & tactic/meta debugging) | Local / LSP only |

> **`ProofStatus`:** `KernelChecked | LratChecked | SmtChecked | Assumed | Sorry`.
> **`AssumptionKind`:** `PrimAssumed | ForeignImport | Axiom`.
> **`DepKind`:** `TypeRef | ValueCall | InstanceUse | EffectUse | AttrUse | WrapTarget`.

**Call-graph precision note (`meta/calls`, `meta/method-calls`, `meta/effect-ops`, `meta/arg-fns`):**
- `in_loop` is `True` iff the call site resides inside a syntactic/Core loop or inside a recursive function SCC (`f -> ... -> f`) where the call can execute more than once per entry.
- Anonymous lambdas passed to higher-order functions (`list/map (\u -> load-orders u.id) users`) receive a deterministic synthetic symbol (`<caller>$lam#<idx>`) that participates identically in `meta/calls` and `meta/arg-fns`.
- Including `meta/method-calls`, `meta/effect-ops`, and `meta/handler-bindings` ensures interprocedural lints (like N+1 query detection, PII tracking, and SQL injection taint) stay sound even when database calls go through a `Repository` signature or a `[Db r]` algebraic effect!

#### External leaf fact tables (`snapshot` / `import data`)

Existing compile-time I/O forms (`snapshot`, `withDatabase`, `import data` from [`reference/14-staging-and-macros.md`](../reference/14-staging-and-macros.md)) integrate cleanly as **pinned leaf fact tables**:
- A `snapshot` block populates one or more `meta table`s (e.g., `DbTable`, `DbColumn`, `ProtoMessage`) from an external schema or file, recording its content digest in the build's lockfile / snapshot receipt.
- Downstream `meta rule`s query those snapshot tables with ordinary `do` comprehensions—turning external schema codegen and schema-drift lints into standard spreadsheet rules.

---

### 5.2 Writable compiler tables (`compiler/*`)

Every compiler extension point is a typed writable table in the `compiler/` namespace. Crucially, generated declarations are **split into three typed sinks** (`TypeDecl`, `InstanceDecl`, `ValueDecl`) so the stratification feedback DAG is 100% statically exact without inspecting opaque AST values:

```text
compiler/TypeDecl      ──▶ meta/types, meta/fields, meta/ctors
compiler/OpenVariant   ──▶ meta/ctors
compiler/InstanceDecl  ──▶ meta/instances          (NEVER feeds types/fields/ctors!)
compiler/ValueDecl     ──▶ meta/functions          (NEVER feeds types or instances!)
```

Writing to a `compiler/*` table requires the rule's package to hold the corresponding capability grant (§7).

| Writable table | Row schema | Feeds `meta/*`? | Write step | Consumption & invariants |
| --- | --- | --- | --- | --- |
| **`compiler/TypeDecl`** | `{ module: ModulePath, decl: TypeDeclAst, origin: Span }` | `meta/{types,fields,ctors}` | Step 1, 2, or 4 | Injects `data` / `type` declarations into `module`. Acyclic with `meta/types` (prevents infinite type towers §8.2). |
| **`compiler/InstanceDecl`** | `{ module: ModulePath, decl: InstanceDeclAst, origin: Span }` | `meta/instances` only | Step 2 or 4 | Injects `instance` declarations into `module`. Because it never feeds `meta/fields`/`meta/ctors`, derivers may freely `sort-by` fields/ctors! Subject to orphan/coherence rules (§6.2). |
| **`compiler/ValueDecl`** | `{ module: ModulePath, decl: ValueDeclAst, origin: Span }` | `meta/functions` only | Step 1, 2, or 4 | Injects functions/values (e.g., `dispatch`, `prop-json-roundtrip-*`) into `module`, stamped with `ExpSite` + `DerivationTrace`, checked by full type/effect/ownership/totality/proof pipeline. |
| **`compiler/HideSymbol`** | `{ in_module: ModulePath, symbol: Symbol, reason: String, span: Span }` | — | Step 2, 3, or 4 | Monotone scope deletion (§11.7). Step-2 rows hide `symbol` from `in_module`'s Step-3 scope & LSP autocomplete; Step-3/4 rows reject direct references to `symbol` in `in_module` with `E-META-HIDDEN-SYMBOL` + `reason` + `DerivationTrace`. Hiding an implicit `instance` forbids its use rather than altering coherence. |
| **`compiler/DeriveRequest`** | `{ target: Symbol, signature: Symbol, options: Option MetaDyn, target_module: ModulePath, span: Span }` | — | Step 1 or 2 | Populated by `deriving (...)` or `#[derive-tree]`. Every row must be answered by Step 2b end (`E-META-UNHANDLED-DERIVE`). |
| **`compiler/Diagnostic`** | `{ severity: Severity, code: String, span: Span, message: String, notes: List (Span, String), code_flow: List (Span, String), suggest_edit: Option TextEdit, target: Option Symbol }` | — | Step 1, 2, 3, or 4 | Filtered by `compiler/AllowLint` / upgraded by `compiler/DenyLint`. Rendered by CLI, LSP, and SARIF 2.1.0 (`codeFlows`) with full `DerivationTrace`. `Error` fails compilation. Use `diag/warning` / `diag/error` / `diag/path` builders (§2.4). |
| **`compiler/AllowLint`** | `{ target: LintTarget, code: String, reason: Option String, span: Span }` | — | Step 1, 2, 3, or 4 | Suppresses matching `Warning`/`Hint` rows in `compiler/Diagnostic`. Populated by `#[allow(...)]` or user rules. (`Error` cannot be suppressed unless marked `allowable = True`.) |
| **`compiler/DenyLint`** | `{ target: LintTarget, code: String, span: Span }` | — | Step 1, 2, 3, or 4 | Upgrades matching `Warning` rows to `Error`. |
| **`compiler/OpenVariant`** | `{ open_type: Symbol, ctor_name: String, arg_types: List TypeExpr, owner_module: ModulePath, span: Span }` | `meta/ctors` | Step 2 (`package`) or Step 4 (`world`) | Adds a constructor variant to an `open data` type before sealing (§11.2). Populated by `extend T \| ...` or `insert`. Duplicate `ctor_name` triggers a `Const` conflict error. |
| **`compiler/Test`** | `{ name: String, fn_symbol: Symbol, kind: TestKind, tags: List String, timeout_ms: Option Nat, span: Span }` | — | Step 2, 3, or 4 | Consumed directly by `Cinch.TestRunner` (`cinch test`). Unifies `#[test]`, `#[property]`, and deriver-synthesized law/roundtrip tests! |
| **`compiler/Artifact`** | `{ rel_path: String, content: Bytes, format: String, span: Span }` | — | Step 2, 3, or 4 | Writes deterministic outputs under `build/artifacts/<rel_path>`. Keyed by `rel_path` as `Const Bytes` (conflicts fail deterministically; `..`/absolute paths rejected). |
| **`compiler/OptHint`** | `{ target: Symbol, hint: OptHintKind, span: Span }` | — | Step 3 or 4 | Soundness-preserving advisories consumed by `Cinch.PartialEval` and `Cinch.Simp` (`Inline`, `NoInline`, `Cold`, `Specialize (List ConstArg)`, `Unroll Nat`). |
| **`compiler/RewriteRule`** | `{ name: Symbol, lemma: Symbol, lhs: ExprPattern, rhs: ExprTemplate, side_conditions: List SideCond, direction: RewriteDir, cost_delta: Int, target: Option TargetPred, consumers: RewriteConsumers, span: Span }` | — | Step 2 or 3 | Proof-guided, conditional, effect-aware rewrite rules backed by a **kernel-checked `lemma`** (§11.8). Consumed by both [`seed/src/simp.rs`](../seed/src/simp.rs) / `Cinch.MathTactics` AND `Cinch.Simp` / `Cinch.PartialEval`. Replaces bespoke `rewrite` / `target rewrite` syntax. |
| **`compiler/WrapFn`** | `{ target: Symbol, wrapper: Symbol, mode: WrapMode, priority: Int, exclusive: Bool, scope: WrapScope, static_meta: MetaDyn, span: Span }` | — | Step 3 or 4 | Compile-time AOP, auto-instrumentation (OpenTelemetry/metrics), middleware (`Around`), and test-only mocking (`MockReplace`) with strict effect, Perceus `%1`, and proof-preservation invariants. Full specification in [`relational-aop-and-instrumentation-proposal.md`](relational-aop-and-instrumentation-proposal.md). |
| **`compiler/ProofObligation`** | `{ target: Symbol, name: String, prop: PropExpr, tactic: TacticHint, span: Span }` | — | Step 2 or 3 | Discharged by Cinch's verification engine (`bv_decide`, SMT, structural induction). |

**The key architectural win:** adding a new compiler plugin—whether a custom lint pack, a protobuf deriver, an OpenAPI exporter, a benchmark/test collector, or a specialization pass—requires **zero compiler hooks, zero dynamic `.so` plugin ABI, and zero changes to `seed/` or `compiler/`**. It is purely a Cinch package containing `meta rule`s that `insert` into `compiler/*`.

---

## 6. Generics, Deriving, and Instance Generation

This section specifies how Cinch retires the hardcoded 2,197-line `seed/src/derive.rs` and replaces both hardcoded deriving and `GHC.Generics` with type-aware, $O(N)$ flat relational deriving.

### 6.1 How `deriving (...)` works end-to-end

1. **Syntax → `compiler/DeriveRequest`:**
   `data User = { id: UserId, name: String } deriving (Eq, ToJson (json/snake-case))` inserts rows into `compiler/DeriveRequest` during Step 1.
2. **Library-owned `meta rule`s:**
   Each signature's defining package (e.g., `data/eq`, `text/json`, `data/hash`, `data/compare`, `text/show`) exports a `meta rule` listening on `package/compiler/DeriveRequest` for its signature.
3. **Flat $O(N)$ codegen into `compiler/InstanceDecl`:**
   The rule queries `package/meta/types`, `package/meta/fields`, `package/meta/ctors`, and the prelude's pre-converged `derived-constraints` helper (§6.3), and inserts a single flat `instance` declaration directly into **`compiler/InstanceDecl`** with `module = req.target_module`.
4. **Zero `M1`/`Sum`/`Prod`/`K1`/`Rep` overhead:**
   Because generic combinators (`derive-record-eq`, `derive-sum-json`, `wire-field-name`) run as ordinary compile-time `meta fn`s over `List FieldInfo` and `List CtorInfo`, the emitted code has the exact same $O(N)$ AST size, $O(N)$ typechecking time, and zero-allocation runtime performance as handwritten code—while remaining 100% extensible by third-party libraries.
5. **No silent drops (`E-META-UNHANDLED-DERIVE`):**
   At the end of Step 2b, a built-in post-check verifies that every row in `compiler/DeriveRequest` was answered by either a matching `meta/instances` entry or a `compiler/Diagnostic` error; unanswered requests fail immediately with `E-META-UNHANDLED-DERIVE` pointing straight at the `deriving (...)` clause.

### 6.2 Coherence and orphan-instance enforcement

Unrestricted instance injection across packages would destroy typeclass coherence. Cinch enforces **three non-negotiable invariants** on every `instance` inserted into `compiler/InstanceDecl`:

1. **Target-module ownership (strict orphan rule):**
   A `meta rule` may insert an `instance Sig T` into `compiler/InstanceDecl { module = M, ... }` **if and only if** at least one of the following holds:
   - `T`'s head type constructor is defined in `M` (or in `M`'s package when `M` is the module holding `T`'s `DeriveRequest`), **OR**
   - `Sig` is defined in `M`'s package, **OR**
   - The `instance` is a `named instance` (explicit dictionary, never enters implicit instance resolution).

   In particular, when a user writes `deriving (text/json/ToJson)` in `app/users.cinch`, `text/json`'s derive rule emits the instance with `module = req.target_module` (`app/users`), which owns `User`—so the generated instance is a **non-orphan local instance** serialized directly into `app/users.cinchif` with full separate compilation!

2. **Global coherence via `compiler/InstanceIndex` (`Const` lattice):**
   Every implicit `instance` (source or derived) registers a cell in the internal coherence lattice keyed by `(signature, head_type_ctor)` (for concrete heads) and checked for unifiability overlap:
   - Duplicate implicit instances for the same `(Sig, T)`—whether source+source, source+derived, or derived+derived—trigger a deterministic `Const` coherence conflict diagnostic naming both origins and their `DerivationTrace`s.
   - At Step 4 (`world`), [`interface::check_coherence`](../seed/src/interface.rs#L119) re-verifies global coherence across the closed `.cinchif` set, plus full unification overlap checking.

3. **Zero-cycle manual overrides:**
   Derive rules check `guard (none? (source-instance 'ToJson ty.symbol))` against the **frozen** `meta/source-instances` table (Step 2a).
   - If a user writes `#[derive-tree(ToJson)]` on `Order` and manually writes `instance ToJson Money` in `model/money.cinch`, `derive-to-json` cleanly skips `Money` with zero stratification cycle.
   - If a user explicitly writes *both* `deriving (ToJson)` on `Money` AND a manual `instance ToJson Money`, the deriver can emit a targeted warning ("redundant `deriving (ToJson)` shadowed by source instance") or reject it cleanly—a policy expressible in 2 lines of the rule itself!

### 6.3 Exact, minimal constraint inference via a monotone 2-stratum lattice (`meta/derive`)

Parse-time derivers (like Rust `#[derive]` and legacy `seed/src/derive.rs`) guess constraints syntactically—emitting broken `Eq a => Eq (Node a)` bounds for phantom parameters or `Ptr a` fields that don't actually require `Eq a`.

**Why naive constraint minimization breaks stratification (and how Cinch avoids it):**
If a deriver directly queries the *growing* `meta/instances` table to decide *"omit `ToJson a` if `Box a` has an unconstrained `ToJson` instance, else add `ToJson a`"* and emits `compiler/InstanceDecl` in the same stratum, it is **non-monotone**: `Node a` could emit `ToJson a => ToJson (Node a)` on iteration 1 and `ToJson (Node a)` on iteration 2 after `Box a`'s derived instance lands—causing a spurious `E-META-CONFLICT`!

**The clean, provably sound 2-stratum solution (built once into `meta/derive` so library authors never rewrite it):**

1. **Stratum A (purely monotone fixed point in `meta/derive`):**
   The standard library maintains a single `BoolOr` lattice:
   ```cinch
   meta lattice ParamNeeds (sig: Symbol, ty: Symbol, param_idx: Nat): BoolOr
   ```
   Populated monotonically from `meta/source-instances` (frozen!) + `meta/fields` + `meta/ctors` + `compiler/DeriveRequest`:
   - **Base case (external / source instances):** if a field of `ty` has type `C args...` and `meta/source-instances` has `instance (Sig a_j, ...) => Sig (C a_0 ... a_n)`, then for each constrained `a_j`, every type parameter `p_i` of `ty` occurring in `args[j]` joins `ParamNeeds (sig, ty, i) = True`. If `C` has an *unconstrained* source instance (like `instance Eq (Ptr a)`), it joins **nothing**!
   - **Direct bare type parameter:** if a non-erased field of `ty` has bare type `p_i`, join `ParamNeeds (sig, ty, i) = True`.
   - **Propagate across derived types in the package (handles arbitrary `A a <-> B a` cycles!):** if a field of `ty` has type `Inner args...` where `Inner` also has a `DeriveRequest` for `sig`, and `ParamNeeds (sig, Inner, j) == True`, then every parameter `p_i` of `ty` occurring in `args[j]` joins `ParamNeeds (sig, ty, i) = True`!
   - **Type family application:** a field type `F args...` where `F` is a type family joins nothing in `ParamNeeds`: what its instance needs depends on what it reduces to, so when a parameter occurs in it the instance constrains it whole. It is a row `(sig, ty, F args...)` of the table `meta/ContextNeeds`, reached the way parameters are (only through the arguments a source or derived instance constrains, so `List (Col ctx Required Int)` contributes `Col ctx Required Int`), and a derived field type `Inner args...` contributes `Inner`'s own subjects with `Inner`'s parameters replaced by `args`.
   - Because `ParamNeeds` only ever grows (`False -> True`), it converges to the **exact minimal least fixed point** in one monotone pass—even across mutually recursive parameterized types!

2. **Stratum B (deriver consumption — one line in every library!):**
   Every library deriver simply calls `ctx <- derived-constraints 'ToJson ty`, which reads the **already-converged** `ParamNeeds` lattice (then the `meta/ContextNeeds` subjects) and formats the exact minimal `List ConstraintAst` in `Scheme::quantifiers` order—then emits `compiler/InstanceDecl` **exactly once**!

**Exact results (all provably minimal and conflict-free):**
- `data Phantom tag a = { val: a } deriving (Eq)` → `instance Eq a => Eq (Phantom tag a)` (never constrains `tag`).
- `data Node a = { next: Ptr a } deriving (Eq)` → `instance Eq (Node a)` (zero superfluous `Eq a`).
- `data Box a = { tag: Int } deriving (ToJson)` + `data Wrap a = { b: Box a } deriving (ToJson)` → `instance ToJson (Box a)` AND `instance ToJson (Wrap a)` (neither constrains `a`, zero spurious conflict!).
- `data Tree a = { val: a, kids: List (Tree a) } deriving (Eq)` → `instance Eq a => Eq (Tree a)`.
- `data Account ctx = { id: Col ctx Required I32, login: Col ctx Required String } deriving (Eq)`, `Col` a type family → `instance (Eq (Col ctx Required I32), Eq (Col ctx Required String)) => Eq (Account ctx)` (never `Eq ctx`), which resolves at `Account ResultCtx` and at `Account (ExprCtx s)` alike.

### 6.4 Cross-module `#[json(flatten)]`, `deriving newtype`, `#[delegate]`, and optics

1. **Zero-allocation cross-module `#[json(flatten)]`:**
   When a field `meta: AuditMeta` carries `#[json(flatten)]`, `derive-to-json` joins `package/meta/fields` on `f.owner == 'AuditMeta` (even if `AuditMeta` lives in another module or dependency package!) and emits direct flat field serialization—eliminating runtime map buffering completely. A 6-line companion lint groups flattened JSON keys by `(owner, wire_name)` and rejects key collisions at compile time.
2. **Composable strategy values (`deriving (ToJson opts)`):**
   The optional argument in `deriving (ToJson (json/snake-case >>> json/tagged "type"))` is an ordinary `MetaData` value stored in `compiler/DeriveRequest.options`. No phantom `DerivingVia` wrapper newtypes required.
3. **`deriving newtype (...)` & `#[delegate(Sig)]`:**
   A 20-line standard rule in `meta/delegate` reads `package/meta/signatures` for all `methods` of `Sig`, checks `ty.shape == SingleCtorWrapper` (or finds the delegated field), and emits thin forwarding methods into `compiler/InstanceDecl` automatically.
4. **Automatic law & roundtrip tests:**
   Derivers can simultaneously insert into `compiler/ValueDecl` + `compiler/Test` + `compiler/ProofObligation`—e.g., `derive-json` inserting a roundtrip property test `forall x: User. from-json (to-json x) == Ok x` when `Arbitrary User` exists, and `derive-eq` emitting `by bv_decide` reflexivity/symmetry checks for finite enum types.
5. **Optic derivation (connecting to [`surface-syntax-v2-proposal.md`](surface-syntax-v2-proposal.md) §5.3):**
   Built-in `.field` / `.Ctor` optics and user-requested derived optics (`Iso` for `SingleCtorWrapper`, `Traversal` for recursive containers, `Prism` helpers) all read the exact same `meta/fields` and `meta/ctors` tables.

### 6.5 Retiring `seed/src/derive.rs`

Migration path once the meta engine lands:
1. Move `Generic`, `Eq`, `Show`, `ToJson`, `FromJson` derivers from `seed/src/derive.rs` into `packages/stdlib/meta/derive/*.cinch` (`meta/derive/eq.cinch`, `meta/derive/show.cinch`, `text/json/derive.cinch`, etc.).
2. Keep `deriving (...)` surface syntax 100% source-compatible (desugaring to `compiler/DeriveRequest`).
3. Verify Stage 3 fixed point produces identical Core/LLVM IR for existing derived benchmarks (`to-encoding` streaming throughput, zero allocations).
4. Delete `seed/src/derive.rs` and its self-hosted mirror—removing >2,000 lines of duplicated compiler code from both `seed/` and `compiler/`.

Status: the seed's half is done. `Generic`, `Eq`, `Show`, `ToJSON` and `FromJSON` are `scoped meta rule`s in `packages/stdlib/meta/derive/` (`generic`, `eq`, `show`, `to-json`, `from-json`), `#[json(...)]` is the `meta attr` of `packages/stdlib/meta/attr/json`, and `seed/src/derive.rs` is deleted: a deriving clause the base's rules and the program's own rules leave unanswered is `E-META-UNHANDLED-DERIVE`. The self-hosted mirror in `compiler/` remains.

---

## 7. Security, Permissions, and Explicit Plugin Opt-In

A core Cinch principle is **zero ambient magic**: adding a dependency to `.cinchpkg` must never silently inject code into your modules, run arbitrary compile-time computations, or write files to disk without explicit authorization.

### 7.1 Two explicit activation channels

1. **Explicit delegation by `deriving (Sig ...)` or by a declared attribute (zero manifest ceremony for standard deriving):**
   When a module writes `deriving (text/json/ToJson)`, that declaration **explicitly authorizes** the package owning `text/json/ToJson` to run its `DeriveRequest` rules targeting *only* that `target_module` and that specific `target` type (and any `compiler/Diagnostic` / `compiler/Test` rows anchored to that request). No `.cinchpkg` stanza is needed for ordinary deriving!

   Writing an attribute that a `meta attr` declares delegates the same way: `#[json(...)]` on a type or on one of its record fields authorizes the module declaring `meta attr json` to run its scoped rules for that declaration, writing rows anchored to it (a `compiler/Diagnostic` reported `diag/for-symbol` the `attr/json` row's `target`). Every use is checked this way, whether or not a deriving clause reads the attribute. An attribute the base library declares in `meta/attr/<name>` is loaded by its use, as `deriving (Sig)` loads the deriver in `meta/derive/<sig>`.

2. **Package-level plugin opt-in in `.cinchpkg` (for package/world rules, lints, routers, open variants, artifacts):**
   ```json
   {
     "name": "my-service",
     "version": "0.1.0",
     "meta_plugins": [
       {
         "module": "web/router",
         "allow": ["values", "diagnostics", "artifacts", "world"]
       },
       {
         "module": "lints/n-plus-one",
         "allow": ["diagnostics", "world"]
       },
       {
         "module": "security/pii",
         "allow": ["diagnostics", "world"]
       }
     ]
   }
   ```
   A module can also opt into a rule locally for a single file via `use meta lints/n-plus-one`, bounded by the package manifest's capability ceiling.

### 7.2 Capability matrix for `compiler/*` tables

| Capability token | Grants `insert` permission on | Default for own package | Default for dependencies |
| --- | --- | --- | --- |
| `diagnostics` | `compiler/Diagnostic`, `compiler/AllowLint`, `compiler/DenyLint` | Granted | Denied unless opted in |
| `types` | `compiler/TypeDecl` | Granted | Denied unless opted in |
| `instances` | `compiler/InstanceDecl` (subject to orphan rules §6.2) | Granted | Denied unless opted in (or scoped `DeriveRequest`) |
| `values` | `compiler/ValueDecl` | Granted | Denied unless opted in |
| `decls` | Shorthand for `["types", "instances", "values"]` | Granted | Denied unless opted in |
| `scope` | `compiler/HideSymbol` (hiding/banning symbols from module scopes) | Granted | Denied unless opted in |
| `derive` | `compiler/DeriveRequest` | Granted | Denied unless opted in |
| `open_variants` | `compiler/OpenVariant` | Granted | Allowed for `open data` owned by the dependency or explicitly opted in |
| `tests` | `compiler/Test` | Granted | Denied unless opted in |
| `artifacts` | `compiler/Artifact` | Granted | Denied unless opted in |
| `opt_hints` | `compiler/OptHint` | Granted | Denied unless opted in |
| `rewrites` | `compiler/RewriteRule` (must still reference a kernel-checked `lemma`) | Granted | Denied unless opted in |
| `wrap` / `wrap-observe` / `wrap-observe-pure` / `wrap-around` / `wrap-mock` | `compiler/WrapFn` (granular tier grants; see [`relational-aop-and-instrumentation-proposal.md`](relational-aop-and-instrumentation-proposal.md) §7.1) | Tier-dependent | Denied unless opted in |
| `proofs` | `compiler/ProofObligation` | Granted | Denied unless opted in |
| `world` | Running deferred `world`-scoped rules at root link | Granted (root) | Denied unless opted in |

### 7.3 Sandboxing invariants

- **No runtime I/O in `meta rule`s:** `meta` evaluation runs in Cinch's pure compile-time evaluator (`Cinch.StageEval` / [`seed/src/check_decls.rs`](../seed/src/check_decls.rs#L28361)). Network, filesystem, clock, and randomness are unreachable; external data enters *only* through pinned `snapshot` declarations audited in the build lockfile.
- **Artifact path confinement:** `compiler/Artifact.rel_path` must be a normalized relative path with no `..`, no leading `/`, and no symlinks; all outputs land strictly under `build/artifacts/`.
- **Error on unauthorized write:** If a `meta rule` attempts to `insert` into a `compiler/*` table without the capability grant, compilation fails immediately with `E-META-CAPABILITY` printing the exact `.cinchpkg` `"meta_plugins"` entry needed.

---

## 8. Formal Semantics: Stratification, Termination, Determinism, and Hygiene

### 8.1 Stratification algorithm

Before executing Step 1, 2b, 3, or 4, the compiler builds the **Table Dependency Graph** $G = (V, E)$ over all active rules in that step:

- **Vertices $V$:** every `meta table`, `meta lattice`, `meta/*` table, and writable `compiler/*` table.
- **Edges $E$:** for every active rule $r$ writing to destination table $D$ and reading source table $S$:
  - Add a **positive edge** $S \xrightarrow{+} D$ if $r$ reads $S$ only via `<-` or `any?`.
  - Add a **negative/aggregate edge** $S \xrightarrow{-} D$ if $r$ reads $S$ inside `none?`, `group-by`, `sort-by`, `count`, `to-list`, or reads a `Const` cell's `Conflict` state.
- **Exact compiler feedback edges (Step 2b) — zero AST heuristics required:**
  - `compiler/TypeDecl` $\xrightarrow{+}$ `meta/types`, `meta/fields`, `meta/ctors`.
  - `compiler/OpenVariant` $\xrightarrow{+}$ `meta/ctors`.
  - `compiler/InstanceDecl` $\xrightarrow{+}$ `meta/instances` **(never `meta/types`/`meta/fields`/`meta/ctors`!)**.
  - `compiler/ValueDecl` $\xrightarrow{+}$ `meta/functions` **(never types or instances!)**.
  - `meta/source-types`, `meta/source-instances`, and `meta/source-functions` have **in-degree 0** in Step 2b!

**Stratification check (Tarjan SCC):**
1. Compute strongly connected components (SCCs) of $G$.
2. **Reject** iff any SCC contains at least one negative/aggregate edge $\xrightarrow{-}$.
   - Diagnostic prints the exact cycle: e.g., `rule foo reads none? (package/meta/instances) -> inserts compiler/InstanceDecl -> feeds package/meta/instances` and recommends reading `package/meta/source-instances` instead.
3. Topologically sort the condensation DAG of SCCs into strata $\Sigma_0, \Sigma_1, \dots, \Sigma_k$.
4. Execute strata strictly in topological order; within a recursive SCC $\Sigma_i$ (guaranteed to contain only $\xrightarrow{+}$ edges), iterate semi-naive fixed point until no table or lattice cell changes.

### 8.2 Termination & generative acyclicity

Stratified positive Datalog with lattices is guaranteed to terminate if (a) every rule body terminates on finite inputs, and (b) no recursive SCC produces infinitely many distinct rows or climbs an infinite ascending lattice chain.

Cinch enforces this with three concrete rules:

1. **Mandatory totality of `meta fn` and `meta rule`:**
   `#[diverges]` is forbidden on `meta` functions and rules; all recursion inside `meta fn` must pass Cinch's structural / `#[decreases(...)]` termination checker.
2. **Generative acyclicity (trivial with typed `compiler/TypeDecl`):**
   `compiler/TypeDecl` **may NOT** belong to any recursive SCC with `meta/types`, `meta/fields`, or `meta/ctors`—preventing infinite generated type towers like `data Wrap_0`, `data Wrap_1`, `data Wrap_2`, …! (A rule in a non-recursive single-node SCC *may* freely generate new `data` types from `meta/source-types` or from a `snapshot` table—e.g. generating `UserPatch` for every `#[patchable]` type—because it executes exactly once.)
   Conversely, `compiler/InstanceDecl` and `compiler/ValueDecl` may participate in recursive SCCs freely because the set of types in the package is finite once `compiler/TypeDecl` settles.
3. **Deterministic convergence guard (finite-height safety valve):**
   User-defined lattices over unbounded carriers (like `Max Nat` or `Set String` with string concatenation) could in theory diverge if written carelessly inside a recursive cycle. The evaluator enforces a configurable per-stratum iteration/row cap (default: `max_iterations = 256`, `max_rows_per_table = 1_000_000`, overrideable via `#[meta-limit(...)]`). Hitting the cap aborts with `E-META-NONCONVERGENT` showing the offending rule, table, and the last 3 newly inserted rows so the developer immediately sees the runaway cycle.

### 8.3 Canonical determinism (bit-exact builds)

Even when rules run in parallel across worker threads, every observable output is guaranteed bit-for-bit identical:

1. Every `MetaData` type has a deterministic total order `meta-compare` (independent of memory addresses, hash seeds, or thread timing).
2. Whenever a table is materialized (`to-list`, `group-by`, `sort-by`), emitted to `compiler/{Type,Instance,Value}Decl`, serialized to `.cinchif`, or rendered to CLI diagnostics, rows are sorted by:
   - Explicit `sort-by` key (if provided), with tie-breaking by
   - `(module_path, primary_key_or_span, canonical_row_bytes)`.
3. Hash-join tables use a fixed-seed deterministic hasher (no randomized `RandomState`) during iteration, or sort output deltas before commit.
4. Generated synthetic symbols (`<caller>$lam#<idx>`, derived instance names) are derived strictly from `(defining_module, target_symbol, rule_symbol, canonical_row_hash)`—never from global atomic counters!

### 8.4 Macro hygiene & `DerivationTrace` provenance

1. **Lexical hygiene for `quote-decls`, `quote-instance`, `quote-type`, `quote-value`, and `[| ... |]`:**
   Reuses Cinch's existing definition-site `GlobalScope` capture ([`seed/src/ast.rs`](../seed/src/ast.rs#L3105)) so helper functions, constructors, and operators referenced inside a template always resolve to the template's defining module—even when the declaration is inserted into a downstream user module that hasn't imported them!
   - Explicit target-module names are introduced via typed name splices `$(sym)`.
   - Local pattern/let binders inside a quote are automatically alpha-renamed against target-module scope to prevent variable capture.
2. **Rich provenance (`ExpSite` + `DerivationTrace`):**
   Extends [`ExpSite`](../seed/src/lexer.rs#L117-L128) with a compact arena handle `derivation: Option<DerivationId>`:
   ```rust
   pub struct DerivationTrace {
       pub rule: Symbol,
       pub stratum: u32,
       pub iteration: u32,
       pub inputs: Vec<FactRef>, // (TableId, canonical row summary, source Span)
   }
   ```
   Every generated declaration AST node and every `compiler/Diagnostic` carries its `DerivationId`, powering both rich compiler error backtraces and `cinch meta explain`.

---

## 9. Query Planner & Semi-Naive Fixed-Point Engine

Writing queries as list-monad `do` blocks must feel like ordinary functional Cinch while executing at **database speeds** ($O(N)$ indexed joins, never $O(N^2)$ Cartesian loops).

### 9.1 Relational intermediate representation (`RelPlan`)

When compiling a `meta rule`, the frontend desugars the `do` block into a declarative `RelPlan`:

```rust
pub enum RelPlan {
    /// Scan a full table/lattice (or its delta Δ during semi-naive iteration).
    Scan { table: TableId, scope: Scope, delta: bool, bind: VarId },
    /// O(1) hash equi-join between left plan and a secondary index on `right_table`.
    HashJoin {
        left: Box<RelPlan>,
        left_keys: Vec<MetaExpr>,
        right_table: TableId,
        right_scope: Scope,
        right_delta: bool,
        right_keys: Vec<FieldPath>,
        bind_right: VarId,
    },
    /// Pure boolean predicate filter.
    Filter { input: Box<RelPlan>, pred: MetaExpr },
    /// Ordinary list/monad expansion (e.g., `leaf <- type-atoms f.field_type`).
    FlatMap { input: Box<RelPlan>, expr: MetaExpr, bind: VarId },
    /// Stratified anti-join for `guard (none? ...)`.
    AntiJoin { input: Box<RelPlan>, probe_keys: Vec<MetaExpr>, subplan: Box<RelPlan> },
    /// Stratified grouping / canonical sorting.
    GroupBy { input: Box<RelPlan>, key_expr: MetaExpr, bind_key: VarId, bind_rows: VarId },
    SortBy  { input: Box<RelPlan>, key_expr: MetaExpr, bind_list: VarId },
    /// Sinks.
    EmitTable   { input: Box<RelPlan>, target: TableId, row_expr: MetaExpr },
    JoinLattice { input: Box<RelPlan>, target: TableId, key_expr: MetaExpr, val_expr: MetaExpr },
}
```

### 9.2 Automatic hash-join lifting, join reordering, and `W-META-CARTESIAN`

Whether written with explicit keyed lookups (`pc <- world/meta/param-calls { fn = pass.callee, param_index = pass.arg_index, in_loop = True }`) or classic `guard` filters:
```cinch
meta rule repeated-via-ho = do
  pass <- world/meta/arg-fns
  pc   <- world/meta/param-calls
  guard (pc.fn == pass.callee && pc.param_index == pass.arg_index && pc.in_loop)
  insert RepeatedCall { caller = pass.caller, callee = pass.passed_fn, span = pass.span }
```

The planner automatically applies **five zero-effort optimizations** (cleanly mirrored in both `seed/` and `compiler/`):

1. **Conjunction splitting:** split `guard (e1 && e2 && e3)` and keyed `{ k = v }` patterns into atomic predicates.
2. **Early filter pushdown:** push single-table predicates (`a.name == "route"`, `pc.in_loop`) onto the leaf scan before any join runs (shrinking 50,000 rows → 12 rows immediately).
3. **Cardinality-driven join reordering:** using exact row counts of already-frozen strata (and selectivity estimates for constant equality filters), automatically reorder independent table binds **smallest-first**—so even if a dev or LLM writes `f <- meta/functions` (50,000 rows) before `a <- meta/attrs { name = "route" }` (12 rows), the planner scans the 12 routes and probes `functions` in $O(12)$!
4. **Equi-join recognition & projection pruning:** lift equality guards into $O(1)$ `HashJoin` probes over statically-determined secondary indices, and prune unused columns (e.g. `f.scheme`, `f.attrs`) out of intermediate join buffers.
5. **Cross-rule Common Subquery Deduplication (CSE) + `W-META-CARTESIAN`:**
   - Identical `meta/std` subqueries (like `calls/repeated world`) shared across 5 lint plugins are computed **once** and shared via their materialized index.
   - If two table binds in a rule share **zero** join keys (an accidental Cartesian product), the compiler emits **`W-META-CARTESIAN`** at compile time naming both tables and suggesting a keyed join—unless explicitly annotated `#[allow(meta-cartesian)]`.

**Complexity guarantee:** `repeated-via-ho` executes in $O(|\text{arg-fns}| + |\text{param-calls}|)$ instead of $O(|\text{arg-fns}| \times |\text{param-calls}|)$, regardless of bind order.

### 9.3 Semi-naive fixed-point evaluation algorithm

For each recursive SCC $\Sigma_i$ in topological stratum order:

```text
initialize:
  for each table T written in Σ_i:
    Δ[T] := current rows of T (seeded from facts / earlier strata)
    Total[T] := Δ[T]

  iteration := 0
  loop:
    iteration += 1
    if iteration > max_iterations: error(NonConvergingStratum(Σ_i))

    NextΔ := empty map

    for each rule r in Σ_i (with k scanned tables S_1, ..., S_k in Σ_i):
      -- Semi-naive delta expansion: evaluate k variants where the j-th table
      -- reads Δ[S_j] and earlier tables read Total[S_m] \ Δ[S_m] (or Total[S_m])
      for j in 1..=k:
        if Δ[S_j] is empty: continue
        run RelPlan(r, delta_slot = j) emitting candidate rows/cells:
          - For set table D:
              if row ∉ Total[D]:
                insert row into NextΔ[D] (with DerivationTrace)
          - For lattice L:
              old := Total[L].get(key).unwrap_or(L.bottom)
              joined := L.join(old, val)
              merged := if update_count[L][key] >= L.widen_threshold
                          then L.widen(old, joined) else joined
              if merged != old:
                update_count[L][key] += 1
                NextΔ[L][key] := L.join(NextΔ[L].get(key), merged)

    if all NextΔ tables are empty:
      break  // Least fixed point reached!

    -- Commit deltas + update secondary hash indices incrementally
    for each (T, delta) in NextΔ:
      commit delta into Total[T] and Total[T]'s secondary indices
      Δ[T] := delta

    -- Special Step-2b feedback: typed decl sinks feed ONLY their exact meta/* targets
    if Step == 2b:
      if NextΔ[compiler/TypeDecl] or NextΔ[compiler/OpenVariant] non-empty:
        resolve_types_and_variants(NextΔ) -> feed Δ[meta/types], Δ[meta/fields], Δ[meta/ctors]
      if NextΔ[compiler/InstanceDecl] non-empty:
        resolve_and_check_coherence(NextΔ) -> feed Δ[meta/instances]
      if NextΔ[compiler/ValueDecl] non-empty:
        resolve_value_headers(NextΔ) -> feed Δ[meta/functions]
```

**Why semi-naive first (not full Differential Dataflow in v1):**
Semi-naive Datalog with per-key hash indices is ~400 lines of clean, straightforward code that mirrors 1-to-1 between Rust (`seed/`) and self-hosted Cinch (`compiler/`), runs in milliseconds on tens of thousands of declarations, and integrates directly with [`seed/src/query.rs`](../seed/src/query.rs) for incremental caching across edits.

### 9.4 Demand-driven Core IR tables & `#[materialize]` join tuning

The deep analysis tables (`meta/core-exprs`, `meta/core-call-args`, `meta/core-params`, `meta/core-returns`, `meta/core-ssa*`, `meta/core-stores`, `meta/core-reads`, `meta/core-cfg`, `meta/core-dominates`, `meta/core-post-dominates`, `meta/core-guards`) are **never populated eagerly**:
1. Before Step 3, the compiler inspects the static read-set of all active rules in the package/world.
2. If no active rule reads a `meta/core-*` table, extraction is completely skipped (**zero compile-time overhead**).
3. If an active rule joins any `meta/core-*` table on `fn == f.symbol` (e.g., only for functions reachable from a taint source or tagged `#[hot-path]`), the planner extracts those Core tables lazily per queried `fn` via `Query::CoreAnalysisFacts`—computing dominators natively in $O(E)$ via Lengauer-Tarjan rather than in Datalog!
4. **Join-order tuning (`#[materialize]`):** Annotating a reusable `meta` helper query with `#[materialize]` (analogous to CodeQL's `pragma[noinline]`) instructs the planner to materialize and hash-index its intermediate result once rather than inlining it into multi-way joins; `cinch meta stats --explain-plan <rule>` prints exact join order, index usage, row counts, and time per operator.

### 9.5 High-performance execution architecture (blazingly fast by default)

A common failure mode of compile-time metaprogramming is running inner loops over heap-allocated `String`s inside a tree-walking interpreter. Draft 0.3 guarantees **tens of millions of tuples/second** with **zero tuning effort** from rule authors through five concrete engine invariants:

1. **Dense `u32` interning (`InternId`):**
   Every `Symbol`, `ModulePath`, `TypeId`, `CoreExprId`, `CoreVarId`, `CoreBlockId`, and string constant entering the relational engine is interned once into a dense `u32`. A `meta/calls` row is **16 bytes (four `u32`s)** instead of ~200 bytes of heap strings; every join key equality (`q.fn == c.callee`) is a single `u32 == u32` instruction with deterministic WyHash/FxHash probing.
2. **Flat contiguous storage + frozen CSR indices:**
   Tables store rows in flat contiguous arrays (`Vec<PackedRow>`, never `HashSet<HashMap<String, Value>>`). Once a stratum freezes, secondary indices requested by downstream `RelPlan`s are built once as read-only **Compressed Sparse Row (CSR)** or open-addressed flat hash arrays—keeping probes L1/L2 cache-resident and building **zero** unused indices.
3. **Zero-interpreter fast path for relational rules:**
   90% of `meta rule` bodies only perform table scans, hash probes, `u32`/bool/enum comparisons, field projections, and `insert`/`join-cell`. `RelPlan` compiles those scalar expressions into a **native register-bytecode fast path** directly inside compiler code (Rust in `seed/`, native compiled Cinch in `compiler/`)—completely bypassing the [`StageCx`](../seed/src/check_decls.rs#L28361) / [`Cinch.StageEval.cinch`](../compiler/Cinch.StageEval.cinch) AST/Core interpreter in hot join loops!
4. **Memoized scalar leaves + reusable `.cpk` Core closures:**
   Only complex pure `meta fn`s (`parse-route-attr`, `build-flat-to-json`, `render-openapi`) invoke the Core evaluator (reusing `.cpk` packed Core units with `meta_reachable = true`, zero second bytecode format), **memoized per distinct argument tuple** so repeated rows never recompute the same AST/string. Heavy plugin bundles can optionally AOT-compile into `CINCH_SHARED_CACHE` via Cinch's existing LLVM backend.
5. **Lock-free parallel execution & hot LSP indices:**
   - Independent strata in the condensation DAG run concurrently across CPU cores.
   - Large rules partition their outer delta $\Delta S_j$ across worker threads writing to thread-local `NextΔ` buffers, merged and canonically sorted at iteration end (**zero lock contention, 100% bit-exact determinism**).
   - In LSP / `cinch watch`, interned `u32` tables and frozen Step-2/Step-3 indices stay resident in memory across edits; body-only edits that preserve `call_summary` pay **0 ms** for Step-2 derivers and **0 ms** for `world` lints.

### 9.6 Internal data structures & asymptotic guarantees

Every data structure below uses flat contiguous arrays (`Vec<u32>` / `Vec<u64>`) with zero exotic dependencies, so it mirrors 1-to-1 between Rust (`seed/`) and self-hosted Perceus Cinch (`compiler/`) while eliminating every classic Datalog/CodeQL complexity cliff:

| Bottleneck | Naive representation | Cinch internal representation | Asymptotic guarantee |
| --- | --- | --- | --- |
| **Table rows & dedup** | `HashSet<HashMap<String, Value>>` | Flat `Vec<u32>` packed rows + thin open-addressed `(tag, RowId)` dedup set | ~10× less RAM (16 B/row for `meta/calls`); $O(1)$ `u32` comparisons |
| **Frozen indices** | `HashMap` / `BTreeMap` | **Direct-indexed `DenseCsrIndex`** built via $O(N)$ counting sort over dense `u32` keys | **$O(1)$ worst-case lookup** (direct slice `offsets[k]..offsets[k+1]`, **zero hashing**) |
| **Growing SCC indices** | Rebuild CSR per iteration ($O(k \cdot N)$) | **Intrusive flat open-addressed hash** (`heads[h] -> next[row_id]`) | $O(|\Delta|)$ per iter → **$O(N)$ total** across entire fixed point |
| **`BoolOr` & `Set` lattices** | `BTreeMap<K, BTreeSet<V>>` | Dense `BitVec` (`BoolOr`), unboxed `u64` (`\|D\| ≤ 64`), chunked sparse bitset `Vec<(u32, u64)>` (`\|D\| > 64`) | **1 CPU cycle** `a \| b` for small sets; 64 elems/op for large sets; 1 bit/symbol for `BoolOr` |
| **Dominators (`meta/core-dominates`)** | Materialize all `(dom, block)` pairs ($O(B^2)$) | **Euler-tour intervals** `(tin[b], tout[b])` + `idom[b]` from $O(E)$ Lengauer-Tarjan | **$O(B)$ space** (8 B/block); $O(1)$ point check; $O(\|\text{out}\|)$ subtree slice |
| **Provenance (`DerivationTrace`)** | Store all derivations ($O(E^2)$) | **12-byte first-derivation parent pointer** per `RowId` (canonically tie-broken per iteration) | $O(N)$ space; **$O(\text{path length})$** `shortest-witness` (semi-naive is already BFS) |
| **$\ge 3$-way cyclic joins** | Binary joins ($O(N^2)$ temp blowup) | **Leapfrog Triejoin (WCOJ)** directly over sorted CSR `u32` slices | **Worst-case optimal** ($O(N^{1.5})$ for triangles), zero temp materialization |
| **Targeted `reach+`** | All-pairs closure ($O(V \cdot E)$) | **Magic-set seeding** from known target/source set | **$O(\|S\| + E_{\text{reachable}})$** |
| **Term/pattern lookup** (`compiler/RewriteRule`, `meta/lemmas`, `meta/instances`) | Linear scan over all lemmas/instances ($O(R)$ per term) | **Flat `u32` Discrimination Tree (`DiscrTree`)** — Lean 4–style prefix trie over flattened expression skeletons with `*` wildcards | **$O(\text{term depth})$** candidate retrieval regardless of library size |

#### Concrete struct layouts

```rust
/// 1. Two-tier u32 interner (zero LSP memory leaks):
///    - Global package interner maps Symbol / ModulePath / TypeId / String -> dense u32.
///    - CoreExprId / CoreVarId / CoreBlockId are 0-based per-function u32s scoped by `fn_id`;
///      editing a function replaces only its compact CoreSlice (no global interner growth).

/// 2. Flat packed table + thin dedup + 12-byte first-derivation provenance:
struct FlatTable {
    arity: usize,
    /// Row `r` occupies `data[r * arity .. (r + 1) * arity]` (no per-row heap allocs).
    data: Vec<u32>,
    /// Thin SwissTable/Robin-Hood set storing only `(ctrl_tag, RowId)` for O(1) dedup.
    dedup: FlatRowSet,
    /// Parallel 12-byte first-derivation witness table (`rule_id: u32, iter: u16, in_off: u32, in_len: u8`).
    /// Semi-naive expands BFS by iteration; parallel merges sort by `(row_bytes, rule_id, inputs)`
    /// and keep the canonically smallest entry -> bit-exact shortest-hop witness in O(path_len)!
    provenance: Vec<DerivationEntry>,
}

/// 3a. Frozen single-column index: O(N) counting-sort CSR -> O(1) slice lookup, zero hashing!
struct DenseCsrIndex {
    offsets: Vec<u32>, // key `k` owns `row_ids[offsets[k] .. offsets[k + 1]]`
    row_ids: Vec<u32>,
}

/// 3b. Active-SCC growing index: amortized O(1) insert, zero per-bucket Vec allocations.
struct IntrusiveHashIndex {
    heads: Vec<u32>,   // hash bucket -> latest RowId (u32::MAX = empty)
    next:  Vec<u32>,   // parallel to RowId -> previous RowId in same bucket
}

/// 4. Euler-tour virtual table for `meta/core-dominates` & `meta/core-post-dominates`:
///    Never materialize O(B^2) pairs!
struct DomTree {
    idom:      Vec<u32>, // parent in dominator tree (O(E) Lengauer-Tarjan)
    tin:       Vec<u32>, // DFS entry timestamp
    tout:      Vec<u32>, // DFS exit timestamp
    dfs_order: Vec<u32>, // blocks in DFS pre-order
}
// Query modes on DomTree:
//   - (a, b) both bound : `tin[a] <= tin[b] && tout[b] <= tout[a]`   -> O(1)
//   - a bound           : `&dfs_order[tin[a] .. tout[a]]`            -> O(|out|) contiguous slice
//   - b bound           : walk `idom` pointers to entry              -> O(depth)

/// 5. Lean 4-style flat u32 Discrimination Tree (`DiscrTree`) for pattern-indexed tables
///    (`compiler/RewriteRule`, `meta/lemmas`, `meta/instances`):
///    Flattens a pattern term's head-symbol/ctor/literal/wildcard (`*`) skeleton in pre-order
///    into `DiscrKey` tokens; lookup walks both exact token and `*` wildcard branches in
///    O(term_depth) so `by simp`, `Cinch.Simp`, and instance search never scan O(R) rules!
enum DiscrKey { Star, Const(u32 /* SymbolId */, u8 /* arity */), Lit(u32), Arrow, Forall }
struct DiscrNode {
    key:          DiscrKey,
    first_child:  u32, // contiguous slice of children in `nodes` (sorted by `key`)
    child_count:  u16,
    leaf_offset:  u32, // slice into `leaf_row_ids` for rules ending at this node
    leaf_count:   u16,
}
struct DiscrTree {
    nodes:        Vec<DiscrNode>,
    leaf_row_ids: Vec<u32>, // RowIds into `compiler/RewriteRule` / `meta/lemmas` / `meta/instances`
}
```

#### Specialized lattice storage by carrier shape
The engine dispatches statically on each `meta lattice`'s carrier type instead of boxing into `HashMap<Key, MetaValue>`:
- **`BoolOr` over dense key (`Symbol`/`TypeId`):** `Vec<u64>` bitvector (1 bit/symbol; `UsesUnsafe[c.callee]` compiles to `(bits[id >> 6] >> (id & 63)) & 1`).
- **`Set T` (`|T| ≤ 64`, e.g. `PiiKind`, small enums):** `Vec<u64>` indexed directly by `KeyId` (`join = old | new` in 1 CPU cycle, zero allocations).
- **`Set T` (large/open domain):** `Vec<SparseBitset>` (sorted `Vec<(u32, u64)>` 64-bit word blocks) — bitwise union at 64 elements/instruction while staying compact for sparse sets.
- **`Const T` / `Max Nat` / `Interval`:** flat `Vec<Cell>` indexed by `KeyId` with a parallel `Vec<u8>` `update_count` byte per cell triggering `Lattice.widen` once `update_count >= widen_threshold`.

---

## 10. Incremental Compilation, `.cinchif` Format, and Self-Hosted Parity

### 10.1 Integration with [`seed/src/query.rs`](../seed/src/query.rs)

Cinch's query engine already provides Salsa/Shake-style demand-driven memoization, fingerprint early cutoff, and negative-lookup dependencies ([`seed/src/query.rs:1-142`](../seed/src/query.rs#L1-L142)). Relational metaprogramming extends `Query` and `Value` directly:

```rust
pub enum Query {
    // Existing queries...
    Input(String),
    Signature(String),
    ElaboratedBody(String),
    ProofClosure(String),
    InstanceBucket(String, String),
    OptSummary(String),
    Object(String),

    // New relational meta queries:
    /// All converged rows of `table` at `scope` (fingerprint = canonical row hash).
    MetaTable(MetaScope, TableId),
    /// Fine-grained index bucket: rows of `table` matching `index_key` (e.g. owner symbol).
    /// An empty answer is a tracked negative lookup!
    MetaTableBucket(MetaScope, TableId, IndexKey),
    /// Converged state of one topological stratum.
    MetaStratum(MetaScope, StratumId),
    /// Generated declarations emitted into `module` by Step 2b / Step 4.
    GeneratedDecls(ModulePath),
    /// Demand-driven Core analysis facts for a single function.
    CoreAnalysisFacts(Symbol, CoreFactKind),
}

pub enum Value {
    Text(String),
    Instances(Vec<String>),
    /// Canonical sorted table rows or lattice cells, fingerprinted by content hash.
    MetaRows(CanonicalRows),
}
```

**Why incremental rebuilds stay blazingly fast:**
- **Body edit early cutoff:** Editing the body of `app/users/get-user` does not change `meta/modules`, `meta/attrs`, `meta/types`, `meta/fields`, `meta/functions`, or `Route`. Their `MetaRows` fingerprints are unchanged → Shake early cutoff skips all Step 2 derivers and `Route` codegen completely!
- **Negative-lookup precision:** `guard (none? (source-instance 'ToJson 'User))` queries `MetaTableBucket(Package, SourceInstances, ('ToJson, 'User))`. Adding a manual `ToJson` instance for `Order` does **not** invalidate `User`'s bucket!
- **Per-module `.o` reuse:** Adding a new `#[route]` in `app/billing.cinch` changes `world/Route`, which re-emits only `web/router`'s generated `dispatch` unit—existing `.o` files for `app/users` and `app/orders` remain 100% cached.

### 10.2 `.cinchif` schema extension ([`seed/src/interface.rs`](../seed/src/interface.rs))

Bump `SCHEMA_VERSION` (currently `10` at [`seed/src/interface.rs:22`](../seed/src/interface.rs#L22)) to `11` and extend [`Iface`](../seed/src/interface.rs#L888-L934) and [`IfaceRef`](../seed/src/interface.rs#L94):

```rust
pub struct IfaceRef {
    pub module: String,
    pub iface_hash: String,
    /// True when `module` belongs to the same intra-package cyclic Module SCC (§4.2.1);
    /// `iface_hash` then carries the shared `scc_hash` instead of a circular hash.
    pub in_scc: bool,
}

pub struct Iface {
    // ... existing fields ...

    /// Present when this module belongs to a cyclic intra-package Module SCC (§4.2.1).
    pub scc_hash: Option<String>,

    /// Schemas of exported `meta table` and `meta lattice` definitions owned by this module.
    /// Contract-hashed into `iface_hash`.
    pub meta_schemas: Vec<MetaSchemaExport>,

    /// Exported `meta table` rows and `meta lattice` cells published by this module
    /// (excluding `#[private]` tables). Contract-hashed into `iface_hash`.
    pub meta_facts: Vec<MetaFactExport>,

    /// Serialized `RelPlan` IR for exported `meta rule`s (derivers, lint plugins, and
    /// deferred `world` rules). Transitive `meta fn` bodies are NOT duplicated here—they
    /// live in the package's existing `.cpk` packed Core units flagged `meta_reachable = true`.
    /// Contract-hashed into `iface_hash`.
    pub meta_rules: Vec<MetaRuleExport>,

    /// Variants contributed by this module to `world`-scoped `open data` types.
    /// Contract-hashed into `iface_hash`.
    pub open_variants: Vec<OpenVariantExport>,

    /// Compact interprocedural call, dispatch & dataflow summary for `world` analyses:
    /// - exported fn -> direct exported/attributed callees (+ in_loop)
    /// - `meta/method-calls`, `meta/effect-ops`, `meta/handler-bindings` edges
    /// - exported HOF `meta/param-calls` rows & `meta/arg-fns` edges
    /// - `meta/fn-allocs` boolean summary
    /// - `flow_summary`: compiler-inferred IFDS big-step summaries (`Param i [.content] -> Return [.content]`)
    ///   for cross-package context- and field-sensitive taint tracking without dependency source!
    /// Contract-hashed ONLY by its canonical summary digest (NOT full bodies!), so
    /// body edits that preserve call/dispatch/flow structure do not cascade rebuilds.
    pub call_summary: CallSummaryExport,
}
```

**Why `call_summary` + `.cpk` `meta_reachable` units nail separate compilation:**
- `world`-scoped interprocedural lints (N+1 query detection, PII propagation, lock ordering, `#[hot-path]` allocation checks) work **across precompiled dependency packages**—including through typeclass methods and algebraic effects—without needing dependency source code or full function bodies!
- Cross-package `meta rule`s execute their transitive helper `meta fn`s straight from the dependency's already-packed `.cpk` Core units, adding zero duplicate serialization formats.

### 10.3 Self-hosted compiler (`compiler/`) parity plan

Per [`AGENTS.md`](../AGENTS.md), no feature is complete until the self-hosted Cinch compiler (`compiler/`) achieves full Stage 3 fixed-point parity with `seed/`. The architecture is intentionally designed so every component has a clean 1-to-1 module mirror:

| Responsibility | Rust seed (`seed/src/`) | Self-hosted Cinch (`compiler/`) |
| --- | --- | --- |
| Surface syntax & AST (`meta table/lattice/rule`, `fact`, `open data`, `extend`, multi-slot quotes) | `lexer.rs`, `parser.rs`, `ast.rs` | `Cinch.Parse.cinch`, `Cinch.Ast.cinch` |
| Manifest plugin permissions (`meta_plugins`) | `pkg.rs` | `Cinch.Manifest.cinch` |
| Built-in `meta/*` & `compiler/*` schemas + extraction | `meta_tables.rs` *(new)* | `Cinch.MetaTables.cinch` *(new)* |
| Stratification & generative acyclicity checker | `meta_stratify.rs` *(new)* | `Cinch.MetaStratify.cinch` *(new)* |
| `do` → `RelPlan` hash-join planner | `meta_plan.rs` *(new)* | `Cinch.MetaPlan.cinch` *(new)* |
| Native semi-naive fixed-point engine & `DerivationTrace` | `meta_eval.rs` *(new)* | `Cinch.MetaEval.cinch` *(new)* |
| Module SCC hashing, Step-2a/2b resolution & coherence | `check_decls.rs`, `interface.rs` | `Cinch.Resolve.cinch`, `Cinch.Instance.cinch`, `Cinch.Interface.cinch` |
| Incremental query buckets & early cutoff | `query.rs`, `incremental.rs` | `Cinch.Incremental.cinch` |
| `compiler/OptHint` consumption | `simplify.rs` | `Cinch.PartialEval.cinch`, `Cinch.Simp.cinch` |
| `compiler/Test` runner & LSP badges/quick-fixes | `driver.rs` | `Cinch.TestRunner.cinch`, `Cinch.Lsp.cinch`, `Cinch.Driver.cinch` |

---

## 11. Deep Language & Tooling Integrations (Phase 2)

Once the core spreadsheet engine (§2–§10) is stable, the same converged tables unlock five high-leverage capabilities with minimal surface area:

### 11.1 Bridging converged facts into dependent types & `Prop` witnesses

Because Cinch already supports dependent types, refinements (`{ x: T | P }`), and erased proofs (`%0`), converged `meta` tables can feed directly into the type system:

- **`meta-count <Table>`** (type-level `Nat`): yields the exact converged cardinality of a table.
  ```cinch
  type RouteId = Fin (meta-count world/Route)
  -- O(1) bounds-checked jump table with zero runtime bounds checks!
  dispatch-by-id: RouteId -> Request -> [IO r] Response
  ```
- **`meta-witness <Pred>`** (erased `%0 Prop` proof): allows a function signature to require compile-time proof of a converged fact:
  ```cinch
  -- Calling `register-public` is a type error unless `TouchesPii` converged to empty for `handler`!
  register-public: (handler: Symbol) -> %0 (meta-cell world/TouchesPii handler == set/empty) -> Route
  ```
- **Separate-compilation scope rule (strict):**
  - `meta-count package/...` and `meta-witness package/...` are legal anywhere in the package (converged at Step 2b before Step 3 typechecking).
  - `meta-count world/...` and `meta-witness world/...` are legal **only inside Step-4 (`world`) root modules and deferred `world` rules**—a library's public `.cinchif` signature cannot depend on an unlinked `world` count!
- **Type-provider return shapes:** a function returning a record generated from a `snapshot` table (`DbSchema`) exposes fully typed columns directly to callers with zero runtime string lookups.

### 11.2 Extensible `open data` sealed at `package` or `world` scope

`open data` eliminates the expression-problem boilerplate for error enums, event buses, plugin AST nodes, and CLI subcommands:

```cinch
-- core/errors.cinch
open data AppError (scope = world)
  | InternalError String

-- billing/errors.cinch (independent module or package!)
extend core/errors/AppError
  | CardDeclined String
  | InsufficientFunds { needed: Nat, available: Nat }
```

**Separate-compilation ABI (zero library `.o` recompilation):**
- **`open data T (scope = package)`:** sealed at the end of Step 2b before Step 3 codegen. Gets full dense `0..N-1` unboxed tag layout; downstream packages see it as an ordinary closed `data` type.
- **`open data T (scope = world)`:** compiled with a **uniform boxed self-describing representation** matching Cinch's `RUNTIME_ABI_VERSION = 10` self-describing blocks ([`seed/src/interface.rs:36-41`](../seed/src/interface.rs#L36-L41)):
  - Every `extend` constructor in a library `.o` references an external read-only linker symbol `__cinch_open_tag_<Type>_<Module>_<Ctor>` (and its static block descriptor) rather than a hardcoded integer tag.
  - Library modules can construct their own variants, pass `T` polymorphically, and match with a wildcard `_` branch—compiled once into their `.o` file!
  - At Step 4 (`world`), the root link unit seals `T`, assigns canonical dense tags `0..N-1` sorted by `(owner_module, ctor_name)`, defines all `__cinch_open_tag_*` symbols once, and enables exhaustive `world` pattern matching and derived `Show`/`ToJson` instances—zero vtables, zero `Box<dyn Any>` downcasting, and zero recompilation of precompiled library `.o` files!

### 11.3 Compiler-verified quick-fixes (`suggest_edit`)

Rows inserted into `compiler/Diagnostic` may carry an optional `suggest_edit: Option TextEdit`. Unlike regex/text suggestions in external linters:
1. Before surfacing a quick-fix in `Cinch.Lsp.cinch` or applying it via `cinch fix`, the compiler **applies the edit to an in-memory buffer and runs incremental typechecking**.
2. Edits that fail to typecheck are flagged as unverified (or dropped in `--strict` mode), guaranteeing automated lint fixes never break builds.

### 11.4 Live LSP metadata surface (`Cinch.Lsp.cinch`) & `cinch meta diff`

Because the hot in-memory `u32` tables and `DenseCsrIndex` slices stay resident across edits, [`Cinch.Lsp.cinch`](../compiler/Cinch.Lsp.cinch) turns the editor into a **live, programmable X-ray of the entire program** with zero per-feature UI hardcoding:

- **Zero-code inlay badges (`#[lsp-badge]`):**
  Tagging any `meta lattice` with `#[lsp-badge("PII")]` (or built-in effect/alloc/proof badges) automatically renders converged non-bottom cells inline via `textDocument/inlayHint`:
  - `get-profile // [PII: Email] [IO r] [alloc: 3]`
  - `verify-sig  // [pure] [alloc: 0] [✓ bv_decide 4ms]`
  - Hovering any badge unpacks its 12-byte first-derivation witness tree with clickable `file://` jumps.
- **Dynamic CodeLenses & virtual AST expansion (`textDocument/codeLens`):**
  - Above `data Invoice deriving (Eq, ToJson)`: `derived: Eq, ToJson (flat: 5 fields) · 1 generated test — [expand] [run]` (`[expand]` opens a read-only virtual buffer of the stamped `ExpSite` AST—live `cargo expand` in the editor).
  - Above `open data AppError`: `14 variants across 6 modules — [peek all]` (jumps to every `extend AppError` site across `world`).
  - Above any `meta table` / `meta rule`: live `14 rows · 0.3ms — [inspect spreadsheet]`.
- **Interactive Infoview & live rule debugger (`meta/elab-info`, Lean 4 `InfoTree`):**
  Demand-driven `meta/elab-info` records the exact elaboration state at every source span so the LSP powers two Lean-grade interactive views with zero custom backend code:
  - **Proof & tactic state:** placing the cursor on any tactic step inside `by ...` displays exact local hypotheses and goals *before* and *after* that span, plus which `meta/lemmas` / `DiscrTree` rewrite fired.
  - **Live `meta rule` row-count hover:** hovering any bind or `guard` line inside a `meta rule` `do` block shows the exact intermediate row count and 3 sample rows flowing past that step (e.g., `c <- meta/calls { caller = f }  // 142 rows -> after guard: 7 rows`), eliminating "why did my rule match 0 rows?" debugging guesswork.
- **Typed `meta attr` completion & typo checking:**
  `meta attr` declarations populate `textDocument/completion` inside `#[...]` with attribute names, allowed targets (`Function`/`Type`/`Field`/`Module`), and typed field signatures, and emit instant edit-distance diagnostics on typos (`#[rute(...)]` → `unknown attribute 'rute'; did you mean '#[route]'?`).
- **Scope-aware completion (`compiler/HideSymbol`):**
  `textDocument/completion` subtracts `compiler/HideSymbol` rows directly so `#![safe]`, `#![no-alloc]`, and `domain/*` modules never get suggested forbidden functions.
- **Verified `codeAction`, SARIF path stepping & $O(1)$ hierarchies:**
  - `compiler/Diagnostic.suggest_edit` is typechecked in-memory before appearing as a `✓ verified` quick-fix.
  - `compiler/Diagnostic.code_flow` maps to LSP `DiagnosticRelatedInformation` so devs step source → sink in one click.
  - `textDocument/prepareCallHierarchy` and "find all instances" become $O(1)$ CSR lookups over `meta/calls`, `meta/method-calls`, `meta/effect-ops`, and `meta/instances`.
- **Semantic PR diffs (`cinch meta diff <base>..<head>`):**
  Compares converged spreadsheet tables between two git commits:
  ```text
  $ cinch meta diff main..HEAD
  + world/Route:                 POST /v2/refunds -> billing/refund/create-refund (auth: Admin)
  ~ world/TouchesPii:            app/users/export-csv: {Email} -> {Email, PaymentCard}  [!]
  ~ world/TransitiveAssumptions: crypto/aes/encrypt: {} -> {PrimAssumed(simd-xor)}      [!]
  + compiler/Diagnostic:         [warning no-n-plus-one] app/dashboard.cinch:14
  - compiler/Artifact:           openapi.json (diff: +1 path)
  ```
  Teams can gate CI directly on semantic table diffs (e.g., failing PRs that expand `TouchesPii` on `Public` routes or introduce new assumptions into verified crypto modules).

### 11.5 Whole-program partial evaluation via `compiler/OptHint`

A `meta lattice ConstArg (fn: Symbol, param_idx: Nat): Const MetaValue` can propagate constant arguments across the entire `world` call graph (e.g., protocol version, cipher suite, feature flag, static config struct). When a cell converges to `Value v` (same constant at every call site in the program!), a 5-line `meta rule` inserts `OptHint { target = fn, hint = Specialize [(param_idx, v)] }` into `compiler/OptHint`, which [`Cinch.PartialEval.cinch`](../compiler/Cinch.PartialEval.cinch) consumes to specialize away dead branches and dictionary dispatch automatically.

### 11.6 CodeQL parity: parameterized `meta` modules, IFDS dataflow/taint, & SARIF `codeFlows`

Four orthogonal pieces deliver full CodeQL parity—running incrementally live in the compiler and LSP with zero separate database-extraction step:

1. **Parameterized `meta` modules (CodeQL's `TaintTracking::Global<Cfg>`):**
   Cinch's parameterized modules (`module name (params)`) extend naturally to `meta table`, `meta lattice`, and `meta rule` declarations. Each instantiation (`use meta meta/taint (sql-injection-cfg) as sqli`) stamps out an isolated table namespace (`sqli/HasFlow`, `sqli/Summary`) in the stratification graph—so a single 600-line standard library (`meta/dataflow` and `meta/taint`) gives every security query context-sensitive, field-sensitive, barrier-guard-aware taint analysis in ~15 lines of config.
2. **Context-sensitive IFDS summaries + bounded `AccessPath` field sensitivity:**
   - `meta/dataflow` computes big-step function summaries (`FlowSummary(fn, in_pos, out_pos)`) rather than flowing directly across mismatched call/return edges, eliminating call/return mismatch false positives in polynomial time.
   - `meta/core-stores` and `meta/core-reads` over `FlowContent` (with bounded `AccessPath` depth, default `k = 3`) track fields (`u.name` vs `u.id`), ADT constructors, `List`/`Map` elements, closure captures, and `Mut` cells independently.
   - Two-stage pruning (coarse forward-from-sources $\cap$ backward-from-sinks reachability first, then precise context+field-sensitive flow only on surviving nodes) mirrors CodeQL's production performance architecture in plain Cinch rules.
   - **Typed Models-as-Data (`fact dataflow/*`):** libraries publish typed `fact dataflow/Source`, `fact dataflow/Sink`, `fact dataflow/Sanitizer`, and `fact dataflow/Summary` rows right alongside their functions (typechecked and serialized in `.cinchif`), augmented by compiler-inferred `flow_summary` rows in `.cinchif` for precompiled dependencies.
3. **Dominating guard barriers (`BarrierGuard`) & abstract interpretation (`widen`):**
   - `meta/core-guards` + $O(E)$ Lengauer-Tarjan `meta/core-dominates` let rules verify dominating sanitizer, auth, and bounds checks in a 3-line hash join.
   - `signature Lattice.widen` (§3.2, §9.3) supports textbook Cousot & Cousot interval/sign/range abstract interpretation natively—strictly cleaner than emulating `RangeAnalysis` in pure lattice-free Datalog.
4. **Path-problem queries & SARIF 2.1.0:**
   - Keeping `Flow` tables path-free preserves polynomial fixed-point convergence; `shortest-witness world/sqli/HasFlow hit` extracts the shortest canonical source→sink witness chain via BFS over `DerivationTrace` and attaches it via `diag/path` to `compiler/Diagnostic.code_flow`.
   - `cinch check --format sarif` emits standard **SARIF 2.1.0** with full `codeFlows` directly consumable by GitHub Code Scanning and IDE security panels.

### 11.7 Monotone scope deletion (`compiler/HideSymbol`: Safe Cinch & programmable dialects)

Removing symbols from a module's scope ("Safe Haskell", `#![no-alloc]` crypto modules, architecture layer boundaries, deprecation bans) is expressed **without breaking monotonicity** by inserting into the growing tombstone table **`compiler/HideSymbol`**:

- **Two-phase enforcement:**
  1. **Step-2b rows** (based on headers/attributes/modules—e.g. `prim`, `foreign import`, `#[unsafe]`, `#[diverges]`, `infra/*` inside `domain/*`): physically subtract `symbol` from `in_module`'s Step-3 lexical scope (`visible(M) = imported(M) \ hidden(M)`) AND strip it from LSP autocomplete. Referencing it fails with `E-META-HIDDEN-SYMBOL` displaying the rule's `reason` and `DerivationTrace`.
  2. **Step-3 / Step-4 rows** (based on transitive `meta/calls` or `meta/fn-allocs`—e.g. Safe Cinch rejecting any function that transitively calls `prim`/`foreign` without passing through a `#[trustworthy]` boundary): reject any reference inside `in_module` as a hard compile error with the `DerivationTrace` of the row.
- **A row hides exactly its symbol.** In either phase, `HideSymbol { in_module = M, symbol = f }` refuses only a direct reference to `f` from a declaration of `M`: a call, a function passed as an argument, or a method call that resolves to `f`. It says nothing about the functions that call `f`. A function that only reaches `f` is hidden when a rule inserts a row for it too, and the rule decides where that stops: Safe Cinch's `propagate-unsafe` (Walkthrough 7) spreads `UsesUnsafe` up `meta/calls` and stops at a `#[trustworthy]` caller, so a `#![safe]` module can call a `#[trustworthy]` function whose body calls `#[unsafe]` code.
- **Coherence guardrail for implicit instances:**
  Hiding an *implicit* `instance` in `in_module` makes resolving `(Sig, T)` in `in_module` a hard error (`E-META-HIDDEN-SYMBOL`); it **never** causes an overlapping implicit instance to silently take over.
- **Zero ambient magic:** Dependency rules require `"allow": ["scope"]` in `.cinchpkg` (or explicit `use meta ...`) to write `compiler/HideSymbol` rows for your package.

### 11.8 Proofs and tactics

> **Small-TCB invariant ([`design/safety-and-verification.md`](safety-and-verification.md)):** `meta rule`s are **untrusted** proof and obligation producers—never part of the trusted computing base. Every proof term, rewrite step, or certificate emitted by a `meta rule` is independently verified by Cinch's kernel (or LRAT checker); a buggy rule can fail to discharge a goal, never forge a false theorem.

1. **Relational hint databases & sub-millisecond premise search (`meta/lemmas`):**
   - Hint sets (`meta/SimpLemma`, `meta/ElimRule`, `meta/PositivityRule`) are ordinary `meta table`s populated by libraries with `fact` or `meta rule`s.
   - Premise search (`by exact?`, `by apply?`, LSP hole fill) performs an $O(1)$ CSR lookup on `world/meta/lemmas { conclusion_head = goal_head }` across the entire dependency graph, then kernel-checks candidate terms.
2. **Proof-guided, conditional, & effect-aware rewrite rules (`compiler/RewriteRule`, replacing [`RewriteDecl`](../seed/src/ast.rs#L1554-L1567)):**
   Draft 0.2's `rewrite` declarations only match unconditional function-composition patterns and must reject effectful sub-expressions ([`seed/src/check_decls.rs:14403`](../seed/src/check_decls.rs#L14403)). Backing `compiler/RewriteRule` with **kernel-checked lemmas + relational side conditions** lifts rewriting to a full proof-guided engine:
   - **Conditional `%0` side conditions:** tagging a normal conditional theorem `#[rewrite]` (`(xs: Array a) -> (k: a) -> %0 (is-sorted xs) -> linear-find xs k == binary-search xs k`) allows the rewriter to fire at any call site where the `%0` precondition can be discharged via:
     1. Dominating branch checks (`meta/core-guards` + `meta/core-dominates`, e.g. `if is-sorted xs then ...`),
     2. Refinement types in scope (`{ i: Int | 0 <= i && i < len xs }`),
     3. Converged abstract-interpretation lattices (`Interval`, `Sign`, `Const`, `NonEmpty`), or
     4. Background lemmas in `world/meta/lemmas` (`by simp` / `by bv_decide` / `by positivity`).
   - **Automatic `signature` law harvesting:** a 6-line prelude `meta rule` scans `package/meta/signatures` and registers verified `law`s into `compiler/RewriteRule`—giving automatic optics fusion (`view .x (set .x v r) -> v`), monoid identity elimination, functor/applicative fusion, and ring/field identities across every law-checked instance.
   - **Effect-aware commutation & parallelization:** `SideCond::Pure e` / `SideCond::EffectDisjoint e1 e2` (checked via `meta/fn-effects` and `meta/effects`) safely authorizes reordering, deduplication, or parallelization (`foldl op z xs -> par-reduce op z xs` when `op` is proven associative & pure) at call sites where effects do not interfere.
   - **One verified table for both tactics and optimizer:** [`seed/src/simp.rs`](../seed/src/simp.rs) / [`Cinch.MathTactics.cinch`](../compiler/Cinch.MathTactics.cinch) consume `Bidirectional` rules (emitting kernel-checked `cong`/`trans`/`symm` witnesses), while `Cinch.Simp` / `Cinch.PartialEval` consume cost-reducing rules (`cost_delta < 0`, including `#[rewrite(target = Arm64Neon)]` SIMD lowering backed by `by bv_decide` proofs)—with zero TCB expansion.
3. **Transitive trust-boundary auditing (`meta/assumptions`):**
   - Propagating `TransitiveAssumptions (fn: Symbol): Set AssumptionKind` across `world/meta/calls` (never stopped by `#[trustworthy]`) lets teams enforce zero-axiom / zero-`PrimAssumed` gates on security-critical packages and track trust-base shrinkage via `cinch meta diff`.

---

## 12. Complete End-to-End Walkthroughs

### Walkthrough 1: Flat $O(N)$ `ToJson` deriver with cross-module `#[json(flatten)]`, sound minimal constraints, and auto-generated roundtrip tests

This replaces `seed/src/derive.rs` with pure, readable user-space Cinch:

```cinch
-- text/json/derive.cinch (library package `text-json`)
import data/list as list
import meta/compiler (diag, decl, test)
import meta/derive (derived-constraints, source-instance, fields-of, ctors-of)

data JsonOpts = {
  rename: FieldRename,        -- Keep | SnakeCase | CamelCase
  sum_tag: SumTagStrategy,    -- External | Internal String | Adjacent String String
  omit_none: Bool,
}

-- Helper: recursively expand `#[json(flatten)]` fields across ANY module/package!
-- Takes `visited` so cyclic flatten attributes terminate cleanly (required by `meta` totality).
meta expand-record-fields: Set Symbol -> Symbol -> Query (List FieldInfo)
meta expand-record-fields visited owner =
  if set/member? owner visited then pure []
  else do
    let seen = set/insert owner visited
    raw <- sort-by (.index) (fields-of package owner)
    let visible = list/filter (\f -> not f.erased) raw
    nested <- list/traverse (\f ->
      if has-attr-in f.attrs "json-flatten" then
        case head-type-symbol f.field_type of
          Some inner -> expand-record-fields seen inner   -- cross-module join on meta/fields!
          None       -> pure [f]
      else
        pure [f]
    ) visible
    pure (list/concat nested)

-- 1. Main O(N) flat `ToJson` deriver (inserts into `compiler/InstanceDecl` -> zero cycle with fields/ctors!)
meta rule derive-to-json = do
  req <- package/compiler/DeriveRequest
  guard (req.signature == 'text/json/ToJson)
  ty  <- package/meta/types
  guard (ty.symbol == req.target)
  guard (none? (source-instance 'text/json/ToJson ty.symbol))

  let opts = decode-or default-json-opts req.options
  fields  <- expand-record-fields set/empty ty.symbol
  ctors   <- sort-by (.index) (ctors-of package ty.symbol)
  ctx     <- derived-constraints 'text/json/ToJson ty     -- reads converged `ParamNeeds` lattice!

  insert compiler/InstanceDecl (decl/in req.target_module req.span
    (build-flat-to-json-instance ty ctx fields ctors opts))

-- 2. Compile-time lint: catch duplicate JSON keys after `#[json(flatten)]` expansion!
meta rule no-duplicate-flattened-json-keys = do
  req    <- package/compiler/DeriveRequest
  guard (req.signature == 'text/json/ToJson)
  fields <- expand-record-fields set/empty req.target
  let opts = decode-or default-json-opts req.options
  (wire-name, dups) <- group-by (\f -> apply-rename opts.rename f.name) (from-list fields)
  guard (list/length dups > 1)
  insert compiler/Diagnostic (
    diag/error "json-duplicate-key" req.span
      ("flattened JSON object for " <> show req.target <> " emits duplicate key \"" <> wire-name <> "\"")
      |> diag/notes (list/map (\f -> (f.span, "field `" <> f.name <> "` from " <> show f.owner)) dups)
      |> diag/for-symbol req.target
  )

-- 3. Bonus: automatically register a roundtrip property test when `ToJson`, `FromJson`,
--    `Eq`, and `Arbitrary` all exist for a concrete type!
meta rule register-json-roundtrip-test = do
  req <- package/compiler/DeriveRequest
  guard (req.signature == 'text/json/ToJson)
  ty  <- package/meta/types
  guard (ty.symbol == req.target && list/empty? ty.params)
  guard (has-instance package 'text/json/FromJson ty.symbol)
  guard (has-instance package 'data/eq/Eq ty.symbol)
  guard (has-instance package 'test/quickcheck/Arbitrary ty.symbol)
  let test-sym = derived-symbol ty.module ("prop-json-roundtrip-" <> ty.name)
  insert compiler/ValueDecl (decl/in req.target_module req.span (quote-value
    $(test-sym): $(type-ref ty.symbol) -> Bool
    $(test-sym) x = text/json/from-json (text/json/to-json x) == Ok x))
  insert compiler/Test (
    test/property ("json-roundtrip/" <> show ty.symbol) test-sym req.span
      |> test/tags ["json", "derived"]
      |> test/timeout-ms 5000
  )
```

Usage across two modules:
```cinch
-- model/audit.cinch
data AuditMeta = { created-at: Timestamp, updated-by: UserId }

-- model/invoice.cinch
import model/audit (AuditMeta)

data Invoice = {
  id: InvoiceId,
  #[json-flatten]
  meta: AuditMeta,
  amount-cents: Nat,
} deriving (Eq, Arbitrary, ToJson (json/snake-case), FromJson (json/snake-case))
```
At compile time: `Invoice` gets a flat, zero-buffering streaming JSON encoder emitting `{"id": ..., "created_at": ..., "updated_by": ..., "amount_cents": ...}`, any key collision between `Invoice` and `AuditMeta` is caught as a compile error, and `cinch test` automatically runs `json-roundtrip/model/invoice/Invoice`!

---

### Walkthrough 2: Auto-discovered HTTP router + OpenAPI artifact + `open data` across mutually recursive modules

Notice how *every* output—routes, diagnostics, generated `dispatch`, and `build/artifacts/openapi.json`—uses the exact same `insert compiler/*` mechanism with zero boilerplate:

```cinch
-- web/router.cinch (library package `web`)
import meta/compiler (diag, decl, artifact)

data types/Method | Get | Post | Put | Delete
data AuthLevel  | Public | Required | Admin

open data RouteError (scope = world)
  | NotFound
  | BadRequest String

meta table Route = {
  method: types/Method,
  path: String,
  handler: Symbol,
  auth: AuthLevel,
  span: Span,
}

-- Collect `#[route ...]` attributes across the package
meta rule collect-routes = do
  a <- package/meta/attrs
  guard (a.name == "route")
  f <- package/meta/functions
  guard (f.symbol == a.target)
  let (method, path) = parse-route-attr a.args
  insert Route {
    method, path, handler = f.symbol,
    auth = attr-or f.attrs "auth" Required,
    span = a.span,
  }

-- Validate no duplicate routes across the entire `world`
meta rule check-duplicate-routes = do
  ((method, path), dups) <- group-by (\r -> (r.method, r.path)) world/Route
  guard (list/length dups > 1)
  let first = list/head-unsafe dups
  insert compiler/Diagnostic (
    diag/error "duplicate-route" first.span ("duplicate route " <> show method <> " " <> path)
      |> diag/notes (list/map (\r -> (r.span, "registered by " <> show r.handler)) dups)
      |> diag/for-symbol first.handler
  )

-- Generate typed `dispatch` + `build/artifacts/openapi.json` at link time (`world`)
meta rule emit-router-and-openapi = do
  routes <- sort-by (\r -> (r.path, r.method)) world/Route
  insert compiler/ValueDecl (decl/here (quote-value
    dispatch: types/Method -> String -> Request -> [IO r] Response
    dispatch method path req =
      $(build-router-match routes [| method |] [| path |] [| req |])))
  insert compiler/Artifact (artifact/json "openapi.json" (render-openapi routes))
```

Application modules (`app/users.cinch` and `app/orders.cinch`) import each other directly—no `.hs-boot`, no central route list:
```cinch
-- app/users.cinch
import app/orders (Order, orders-for-user)
import web/http (Request, Response, ok-json)

data UserId = { raw: U64 } deriving (Eq, FromParam, ToJson)
data User   = { id: UserId, name: String, orders: List Order } deriving (ToJson)

#[route Get "/users/:id"]
#[auth Required]
get-user: UserId -> Request -> [IO r] Response
get-user id req = do
  orders <- orders-for-user id
  ok-json (load-user id orders)
```
```cinch
-- app/orders.cinch
import app/users (User, UserId)
import web/http (Request, Response)

data Order = { id: U64, buyer-id: UserId, total-cents: Nat } deriving (ToJson)

orders-for-user: UserId -> [IO r] List Order
orders-for-user uid = ...
```

---

### Walkthrough 3: Transitive `#[derive-tree(ToJson)]` across mutually recursive types

Instead of annotating 60 DTO types, tag only the root API response:

```cinch
-- meta/derive-tree.cinch
import meta/derive (source-instance)

meta lattice DeriveTree (sig: Symbol, ty: Symbol): BoolOr

meta rule seed-derive-tree = do
  a   <- package/meta/attrs
  guard (a.name == "derive-tree")
  sig <- parse-symbol-list a.args
  join-cell DeriveTree (sig, a.target) True

-- Propagate monotonically across fields & ctors (handles User <-> Order cycles cleanly)
meta rule prop-derive-tree-fields = do
  ((sig, owner), True) <- package/DeriveTree
  f                    <- package/meta/fields
  guard (f.owner == owner && not f.erased)
  leaf                 <- type-atoms f.field_type
  join-cell DeriveTree (sig, leaf) True

meta rule prop-derive-tree-ctors = do
  ((sig, owner), True) <- package/DeriveTree
  c                    <- package/meta/ctors
  guard (c.owner == owner)
  arg-ty               <- c.arg_types
  leaf                 <- type-atoms arg-ty
  join-cell DeriveTree (sig, leaf) True

-- Emit `compiler/DeriveRequest` for every package-local reachable type lacking a source instance
meta rule emit-tree-derive-requests = do
  ((sig, ty), True) <- package/DeriveTree
  t                 <- package/meta/types
  guard (t.symbol == ty && is-current-package t.module)
  guard (none? (source-instance sig ty))
  insert compiler/DeriveRequest {
    target = ty, signature = sig, options = None, target_module = t.module, span = t.span,
  }
```
Notice the elegance: `emit-tree-derive-requests` doesn't know *how* to derive `ToJson` or `Eq` or `Proto`! It merely inserts rows into `compiler/DeriveRequest`, and whatever library owns `sig` automatically answers them in the same Step 2b fixed point.

---

### Walkthrough 4: Interprocedural N+1 query lint plugin (with keyed lookups, inline `meta test`, and verified quick-fix)

With `meta/std` (§2.6), this is a 4-line lint. Below is the complete, self-contained version written from raw compiler tables—showing how keyed lookups (`Table { k = v }`) keep custom rules concise and guaranteed $O(1)$-indexed, plus inline `meta test` blocks:

```cinch
-- lints/n-plus-one.cinch (standalone lint plugin package)
import meta/compiler (diag)

meta table DoesDbQuery  = { fn: Symbol, query_fn: Symbol, via_span: Span }
meta table RepeatedCall = { caller: Symbol, callee: Symbol, via_hof: Option Symbol, span: Span }

-- 1. Seed DB queries from `#[db-query]` functions AND algebraic `[Db r]` effect operations
meta rule db-query-from-attr = do
  a <- world/meta/attrs { name = "db-query" }
  insert DoesDbQuery { fn = a.target, query_fn = a.target, via_span = a.span }

meta rule db-query-from-effect = do
  op <- world/meta/effect-ops { effect = 'db/Db }
  insert DoesDbQuery { fn = op.caller, query_fn = op.effect, via_span = op.span }

-- 2. Propagate backwards across direct calls (keyed O(1) hash probe on `fn = c.callee`)
meta rule db-query-propagate = do
  c <- world/meta/calls
  q <- world/DoesDbQuery { fn = c.callee }
  insert DoesDbQuery { fn = c.caller, query_fn = q.query_fn, via_span = c.span }

-- 3. Collect repeated calls (loops + higher-order combinators like `list/map` / `over .[]`)
meta rule repeated-direct = do
  c <- world/meta/calls { in_loop = True }
  insert RepeatedCall { caller = c.caller, callee = c.callee, via_hof = None, span = c.span }

meta rule repeated-via-ho = do
  pass <- world/meta/arg-fns
  pc   <- world/meta/param-calls { fn = pass.callee, param_index = pass.arg_index, in_loop = True }
  insert RepeatedCall {
    caller = pass.caller, callee = pass.passed_fn, via_hof = Some pass.callee, span = pass.span,
  }

-- 4. Emit warning (respecting `#[allow(no-n-plus-one)]`)
meta rule lint-n-plus-one = do
  rep <- world/RepeatedCall
  q   <- world/DoesDbQuery { fn = rep.callee }
  guard (none? (allowed-lint world "no-n-plus-one" rep.caller rep.span))
  let hof-note = case rep.via_hof of
    Some h -> " (via " <> show h <> ")"
    None   -> ""
  insert compiler/Diagnostic (
    diag/warning "no-n-plus-one" rep.span
      ("potential N+1 query in " <> show rep.caller
        <> ": repeatedly calls " <> show rep.callee <> hof-note
        <> ", which transitively runs " <> show q.query_fn)
      |> diag/note q.via_span "database query reached here"
      |> diag/for-symbol rep.caller
      |> diag/fix (lookup-batch-replacement rep.callee rep.span)
  )

-- 5. Inline unit tests (run in ~20ms in-memory via `cinch test`)
meta test "catches N+1 through helper inside list/map" =
  check-snippet """
    #[db-query]
    load-orders: U64 -> [IO r] List Order
    load-orders id = ...
    enrich u = load-orders u.id
    dashboard us = list/map enrich us
  """
  |> expect-diagnostic "no-n-plus-one" (line = 5)
```

Enabled by adding `{"module": "lints/n-plus-one", "allow": ["diagnostics", "world"]}` to `.cinchpkg`, this catches `list/map enrich-user users`—even across precompiled dependency packages and `[Db r]` effect boundaries—emitting:
```text
app/dashboard.cinch:14:24: warning [no-n-plus-one]:
  potential N+1 query in app/dashboard/load-dashboard:
  repeatedly calls service/user-view/enrich-user (via data/list/map),
  which transitively runs db/orders/load-orders-for-user
  note: database query reached at service/user-view.cinch:8:13
```

---

### Walkthrough 5: Compile-time PII / audit lattice spreadsheet

```cinch
-- security/pii.cinch
data PiiKind | Email | Ssn | PaymentCard

meta lattice TouchesPii (fn: Symbol): Set PiiKind

meta rule seed-pii = do
  a <- package/meta/attrs { name = "reads-pii" }
  join-cell TouchesPii a.target (set/singleton (parse-pii-kind a.args))

-- Propagate backwards through `world/meta/calls`, stopping at `#[audit-logged]` boundaries
meta rule propagate-pii = do
  edge <- world/meta/calls
  pii  <- world/TouchesPii[edge.callee]       -- O(1) indexed lattice lookup (skips bottom!)
  guard (not (has-attr edge.caller "audit-logged"))
  join-cell TouchesPii edge.caller pii

meta lint no-unlogged-pii-on-public-routes = do
  r   <- world/Route { auth = Public }
  pii <- world/TouchesPii[r.handler]
  error-at r.span
    ("public route " <> r.path <> " transitively accesses unlogged PII: " <> show pii)
```

---

### Walkthrough 6: Database schema snapshot → typed queries + column-drift lint

```cinch
-- db/schema.cinch
import meta/compiler (decl)

meta table DbColumn = { table_name: String, col_name: String, sql_type: SqlType, nullable: Bool }

-- External pinned snapshot feeds leaf facts directly into `DbColumn`
snapshot "postgres-schema" (env = "CINCH_SCHEMA_TOOL") into DbColumn

-- Generate typed record types for every snapshotted DB table (single non-recursive stratum!)
meta rule generate-db-row-types = do
  (tbl, cols) <- group-by (.table_name) package/DbColumn
  insert compiler/TypeDecl (decl/in db/models current-span (build-record-decl (pascal-case tbl) cols))

-- Lint: reject any `#[sql-column "users.email"]` reference whose column disappeared from the schema
meta lint check-sql-column-refs = do
  a <- package/meta/attrs { name = "sql-column" }
  let (tbl, col) = split-dot (parse-string-arg a.args)
  guard (none? (package/DbColumn { table_name = tbl, col_name = col }))
  error-at a.span ("SQL column `" <> tbl <> "." <> col <> "` does not exist in snapshot `postgres-schema`")
```

---

### Walkthrough 7: "Safe Cinch" (`#![safe]` + `#[trustworthy]`) and `#![no-alloc]` subsets via `compiler/HideSymbol`

Instead of hardcoding Safe Haskell or `#![no_std]`/`#![no_alloc]` flags inside the compiler, both are ~15-line monotone rules inserting into `compiler/HideSymbol`:

```cinch
-- meta/safe.cinch
meta lattice UsesUnsafe (fn: Symbol): BoolOr

-- 1. Seed: any `prim`, `foreign import`, or `#[unsafe]` item is unsafe
meta rule seed-unsafe = do
  f <- world/meta/functions
  guard (f.is_prim || f.is_foreign || has-attr f.symbol "unsafe")
  join-cell UsesUnsafe f.symbol True

-- 2. Propagate across calls, stopping at `#[trustworthy]` boundaries
meta rule propagate-unsafe = do
  c    <- world/meta/calls
  True <- world/UsesUnsafe[c.callee]
  guard (not (has-attr c.caller "trustworthy"))
  join-cell UsesUnsafe c.caller True

-- 3. Forbid all unsafe symbols in any `#![safe]` module!
#[allow(meta-cartesian)]
meta rule enforce-safe-modules = do
  m          <- package/meta/modules
  guard (has-attr-in m.attrs "safe")
  (fn, True) <- world/UsesUnsafe
  insert compiler/HideSymbol {
    in_module = m.path,
    symbol    = fn,
    reason    = "transitively uses unsafe/prim/FFI code (forbidden in #![safe] module)",
    span      = m.span,
  }

-- 4. Bonus: `#![no-alloc]` modules hide every heap-allocating function!
#[allow(meta-cartesian)]
meta rule enforce-no-alloc-modules = do
  m <- package/meta/modules
  guard (has-attr-in m.attrs "no-alloc")
  a <- world/meta/fn-allocs { allocates_heap = True }
  insert compiler/HideSymbol {
    in_module = m.path,
    symbol    = a.fn,
    reason    = "allocates heap memory (forbidden in #![no-alloc] module)",
    span      = m.span,
  }
```

---

### Walkthrough 8: CodeQL-grade SQL Injection taint analysis (parameterized `meta/taint`, `BarrierGuard`, SARIF `codeFlows`)

Instantiates the reusable, context-sensitive, field-sensitive IFDS taint library `meta/taint` in ~20 lines—matching CodeQL's `TaintTracking::Global<Cfg>` + `BarrierGuard` + `@kind path-problem` live inside the compiler:

```cinch
-- security/sql-injection.cinch
import meta/compiler (diag)
import meta/taint (TaintConfig, Node)

named instance sql-injection-cfg: TaintConfig
  is-source node = any? do
    a <- world/meta/attrs { name = "untrusted-input" }
    guard (node == Node.ReturnOf a.target)
    pure a

  is-sink node = any? do
    call <- world/meta/core-call-args { callee = Some 'db/sql/exec-raw, arg_index = 0 }
    guard (node == Node.Expr call.arg_expr)
    pure call

  is-sanitizer node = any? do
    call <- world/meta/core-call-args { callee = Some 'db/sql/escape-ident }
    guard (node == Node.CallResult call.call_expr)
    pure call

  -- Dominating branch guard (`meta/core-guards` + `meta/core-dominates`):
  -- safe inside the True branch of `if db/sql/is-valid-identifier x then ...`!
  is-barrier-guard g =
    g.sense == TrueBranch && is-call-to 'db/sql/is-valid-identifier g.cond_expr

-- Instantiate the parameterized IFDS + field-sensitive taint engine under namespace `sqli`
use meta meta/taint (sql-injection-cfg) as sqli

-- Emit SARIF-ready diagnostics with the shortest source -> sink witness path
meta rule report-sql-injection = do
  hit  <- world/sqli/HasFlow
  path <- shortest-witness world/sqli/HasFlow hit
  insert compiler/Diagnostic (
    diag/error "sql-injection" hit.sink_span
      "untrusted input reaches raw SQL sink `db/sql/exec-raw`"
      |> diag/path path
      |> diag/for-symbol hit.sink_fn
  )
```

Running `cinch check --format sarif` emits standard SARIF 2.1.0 `codeFlows` directly into GitHub Code Scanning—and because it runs on Cinch's incremental query engine, fixing the bug or adding `if db/sql/is-valid-identifier x` clears the diagnostic live in the editor!

---

### Walkthrough 9: Zero-assumption crypto audits

Turns the trust-base shrinking of [`design/safety-and-verification.md`](safety-and-verification.md) into live compile-time checks:

```cinch
-- verify/governance.cinch
#[lsp-badge("assumptions")]
meta lattice TransitiveAssumptions (fn: Symbol): Set AssumptionKind

meta rule seed-assumptions = do
  a <- world/meta/assumptions
  join-cell TransitiveAssumptions a.symbol (set/singleton a.kind)

-- Strictly transitive (never stopped by `#[trustworthy]`)
meta rule propagate-assumptions = do
  c <- world/meta/calls
  s <- world/TransitiveAssumptions[c.callee]
  join-cell TransitiveAssumptions c.caller s

-- Enforce zero axioms / unverified prims in `#[zero-assumptions]` modules
meta lint no-unverified-assumptions = do
  m <- package/meta/modules
  guard (has-attr-in m.attrs "zero-assumptions")
  f <- package/meta/functions { module = m.path }
  s <- world/TransitiveAssumptions[f.symbol]
  error-at f.span
    ("function " <> show f.symbol <> " in #[zero-assumptions] module transitively depends on: " <> show s)
```

---

### Walkthrough 10: Conditional proof-guided rewrites & automatic `signature` law harvesting

Ordinary conditional lemmas become proof-guided optimizations (and tactic rules), while verified `signature` laws harvest themselves automatically into `compiler/RewriteRule`:

```cinch
-- 1. Conditional rewrites: normal kernel-checked lemmas tagged `#[rewrite]`
#[rewrite]
sorted-find-eq: (xs: Array a) -> (k: a) -> %0 (is-sorted xs)
  -> linear-find xs k == binary-search xs k
sorted-find-eq xs k h = ...

#[rewrite]
safe-index-eq: (xs: Array a) -> (i: Int) -> %0 (0 <= i && i < array/len xs)
  -> array/get-checked xs i == array/get-unchecked xs i
safe-index-eq xs i h = ...

-- Target-specific SIMD rewrite (replaces bespoke `target rewrite` syntax!)
#[rewrite(target = Arm64Neon)]
xor-bytes-neon-eq: (a: Bytes) -> (b: Bytes) -> xor-bytes-scalar a b == xor-bytes-neon a b
xor-bytes-neon-eq a b = by bv_decide

-- 2. Prelude rule: automatically harvest every verified equality `law` from `meta/signatures`
meta rule harvest-signature-laws = do
  sig <- package/meta/signatures
  law <- sig.laws
  guard (law.is_eq && law.cost_delta < 0)
  insert compiler/RewriteRule {
    name            = derived-symbol sig.module ("law-rewrite-" <> law.name),
    lemma           = law.symbol,
    lhs             = law.lhs,
    rhs             = law.rhs,
    side_conditions = law.hyps,
    direction       = LhsToRhs,
    cost_delta      = law.cost_delta,
    target          = None,
    consumers       = Both,     -- powers BOTH `by simp` tactics AND `Cinch.Simp` optimizer!
    span            = law.span,
  }
```
At any call site guarded by `if is-sorted xs then linear-find xs k else ...` (or where `Interval` range analysis proves `0 <= i < array/len xs`), `Cinch.Simp` discharges the `%0` side condition from `meta/core-guards` / `Interval` / `meta/lemmas` and safely rewrites to `binary-search` / `array/get-unchecked`—with zero TCB expansion.

---

## 13. CLI Tooling, Diagnostic Catalog, and Implementation Roadmap

### 13.1 CLI inspection commands (`cinch meta ...`)

| Command | Behavior |
| --- | --- |
| `cinch meta schema [--json]` | Dumps every available `meta/*`, `compiler/*`, and user table/lattice from `meta/tables` & `meta/columns` with exact field names, types, keys, constraints, and indices (for LSP & LLM discovery) |
| `cinch meta query '<do-expr>' [--format table\|json\|csv]` | `psql`-style ad-hoc read-only query runner against cached `.cinchif` / hot LSP `u32` tables—compiles and runs a one-liner `do` query without editing any `.cinch` file |
| `cinch meta inspect <scope/Table> [--filter key=val]` | Pretty-prints the converged table or lattice in canonical order |
| `cinch meta explain <Table> <key-or-row>` | Prints the full `DerivationTrace` proof tree explaining *why* that row or lattice value exists |
| `cinch meta graph [--strata]` | Prints the table-dependency graph, SCC strata, and positive/negative edges (supports `--dot`) |
| `cinch meta stats [--explain-plan <rule>]` | Prints per-stratum iteration counts, row counts, hash-join hit rates, `RelPlan` join order, and elapsed ms (backed by `meta/compile-stats` & `meta/rule-stats`) |
| `cinch meta diff <git-ref>..<git-ref>` | Semantic diff of converged tables/lattices/diagnostics/artifacts between two commits |
| `cinch check --format sarif` | Emits SARIF 2.1.0 with full `codeFlows` witness paths from `compiler/Diagnostic.code_flow` |

Example `cinch meta query` and `cinch meta explain` output:
```text
$ cinch meta query 'do { s <- meta/compile-stats; guard (s.elab_ms > 50); yield (s.module, s.elab_ms) }'
module                  | elab_ms
------------------------+--------
crypto/tls/handshake    | 142
compiler/Cinch.Infer    | 87

$ cinch meta explain TouchesPii app/users/get-profile
  app/users/get-profile = {Email}
    <- rule security/pii/propagate-pii (stratum 2, iter 2)
       via call edge app/users/get-profile -> db/users/load-email (app/users.cinch:42:10)
       <- rule security/pii/seed-pii (stratum 1, iter 1)
          from #[reads-pii Email] (db/users.cinch:18:1)
```

### 13.2 Diagnostic catalog (required error & warning messages)

Implementers must provide dedicated, structured diagnostics for these nine conditions:

1. **`E-META-STRATIFY` (Unstratifiable negative/aggregate cycle):**
   Names the exact SCC cycle of `(rule, table, edge-kind)`, highlights the `none?`/`group-by`/`sort-by` span, and when `meta/instances` or `meta/types` is involved, explicitly recommends querying `meta/source-instances` / `meta/source-types`.
2. **`E-META-CONFLICT` (`Const` lattice / `#[key]` conflict):**
   Shows key, both conflicting values in canonical order, and both full `DerivationTrace`s.
3. **`E-META-ORPHAN` (Orphan instance insertion into `compiler/InstanceDecl`):**
   Explains why `rule` cannot emit `instance Sig T` into `target_module` (neither `Sig` nor `T` owned, nor scoped `DeriveRequest`), and suggests emitting into `T`'s defining module via `DeriveRequest` or using `named instance`.
4. **`E-META-UNHANDLED-DERIVE` (Unanswered `compiler/DeriveRequest`):**
   Points at the `deriving (Sig)` clause and explains that no active rule emitted an `instance` or diagnostic for `(Sig, T)` (hinting if the signature's package needs a deriver rule or plugin opt-in).
5. **`E-META-HIDDEN-SYMBOL` (Reference to symbol restricted by `compiler/HideSymbol`):**
   Names the referenced symbol, the enclosing module, the rule's `reason` string (e.g. `#![safe]` or `#![no-alloc]`), and the full `DerivationTrace` showing why the symbol is forbidden.
6. **`E-META-CAPABILITY` (Missing `.cinchpkg` plugin permission):**
   Names the rule, the `compiler/*` table it tried to insert into, the missing capability token, and prints the exact JSON snippet for `.cinchpkg`'s `"meta_plugins"`.
7. **`E-META-GEN-CYCLE` (Generative type cycle):**
   Explains that a rule inserting into `compiler/TypeDecl` sits in a recursive SCC reading `meta/types`, `meta/fields`, or `meta/ctors` and prints the cycle.
8. **`E-META-NONCONVERGENT` (Stratum iteration/row cap exceeded):**
   Names the stratum, rule, growing table/lattice, and the last 3 inserted rows/cells to pinpoint the non-finite chain.
9. **`W-META-CARTESIAN` (Accidental Cartesian product warning):**
   Emitted at compile time when two table binds in a rule share zero join keys; suggests adding a keyed `{ field = ... }` probe (suppressible via `#[allow(meta-cartesian)]` for intentional small cross-products like `modules × unsafe-fns`).

### 13.3 Phased implementation roadmap (with Stage 3 parity gates)

Per [`AGENTS.md`](../AGENTS.md), every milestone requires parity between `seed/` and self-hosted `compiler/`, passing `tooling/bootstrap.sh check` (Stage 3 fixed point) and `tooling/run-stage-targets.sh --stage 3`:

| Milestone | Scope | Acceptance gate |
| --- | --- | --- |
| **M1: Core Engine, Typed Sinks & Mutually Recursive Modules** | Surface syntax (`meta table/lattice/attr/rule/test`, `fact`, `scoped` facts/rules, `#[key]`/`#[check]`/`#[foreign-key]`, keyed `Table { k = v }` / `Lattice[k]`, multi-slot `quote-*`, `reach+`/`reach*`), `MetaData` + certified `Lattice` combinators (with optional `widen`), Module SCC interface hashing (`scc_hash`), Step-2a/2b mutually recursive resolution, `meta_stratify`, `RelPlan` optimizer (dense `u32` interning, `FlatTable` + `DenseCsrIndex` + `IntrusiveHashIndex`, cardinality-driven join reordering, native register fast path, `#[materialize]`, `W-META-CARTESIAN`), semi-naive `meta_eval`, Step-1/2 `meta/*` (incl. `meta/target`, `meta/tables`, `meta/columns`, `meta/deps`) & `meta/source-*` tables, `compiler/{Type,Instance,Value}Decl` + `compiler/Diagnostic` + `compiler/AllowLint` + `compiler/HideSymbol`, `.cinchpkg` `"meta_plugins"`, `cinch meta schema/query/inspect/explain/stats`, inline `meta test`. | Mutually recursive 2-module package builds per-module `.o`s without `.hs-boot`; Step-2 `compiler/HideSymbol` hides symbols from scope & LSP; `meta attr` rejects typos & ill-typed args; `#[check]`/`#[foreign-key]` catch malformed rows; `cinch meta query` executes ad-hoc queries in <20ms; `meta test` executes in-memory in <50ms; 50k-row join completes in <20ms; Stage 3 fixed point green. |
| **M2: Relational Deriving & `derive.rs` Retirement** | `compiler/DeriveRequest`, `E-META-UNHANDLED-DERIVE`, `compiler/InstanceIndex` coherence + orphan check, `meta/derive` 2-stratum `ParamNeeds` lattice + `derived-constraints`, move `Generic`/`Eq`/`Show`/`ToJson`/`FromJson` into `packages/stdlib/`, `compiler/Test`, delete `seed/src/derive.rs`. | All existing deriving tests & JSON streaming benchmarks pass with identical or better runtime/compile-time numbers; mutually recursive parameterized `deriving` produces zero spurious conflicts; `derive.rs` deleted from both `seed/` and `compiler/`. |
| **M3: Step-3 Call/Dispatch/Verification Graph, `.cinchif` v11, & `world` Scope** | `meta/calls`, `meta/method-calls`, `meta/effect-ops`, `meta/handler-bindings`, `meta/param-calls`, `meta/arg-fns`, `meta/fn-effects`, `meta/fn-allocs`, `meta/lemmas`, `meta/proofs`, `meta/assumptions`, `meta/compile-stats`, `meta/rule-stats`, `meta/std` recipes (`calls/reaches-attr`, `calls/repeated`, `scope/forbid-*`) with cross-rule CSE, `.cinchif` `SCHEMA_VERSION = 11` (`scc_hash`, `meta_schemas`, `meta_facts`, `meta_rules`, `.cpk` `meta_reachable` Core units, `call_summary` + `flow_summary`), [`seed/src/query.rs`](../seed/src/query.rs) `MetaTable`/`MetaTableBucket` early cutoff, Step-4 `world` link execution, transitive `compiler/HideSymbol` (Safe Cinch `#![safe]`/`#[trustworthy]`), `compiler/Artifact`, `snapshot` leaf integration. | 4-line N+1 lint catches direct, HOF, and `[Db r]` effect queries across 3 files + precompiled dep package; Safe Cinch rejects transitive `prim`/`foreign` calls while allowing `#[trustworthy]` wrappers; `no-unverified-assumptions` passes; HTTP router + `openapi.json` across mutually recursive modules; incremental body edit hits 100% Step-2 early cutoff. |
| **M4: CodeQL Parity, Proof-Guided Rewrites & Phase 2 Power Features** | Parameterized `meta` modules (`use meta mod (cfg) as alias`), demand-driven Core AST/SSA/Store-Read/CFG/Euler-tour `DomTree`/Guards tables (`meta/core-*`), `DiscrTree` flat `u32` discrimination tree index for `compiler/RewriteRule`/`meta/lemmas`/`meta/instances`, demand-driven `meta/elab-info` (`InfoTree`), `meta/dataflow` & `meta/taint` IFDS standard libraries, `shortest-witness` + SARIF 2.1.0 `--format sarif`, `compiler/RewriteRule` (conditional `%0` side conditions, law harvesting, effect-aware rewrites for `seed/src/simp.rs` + `Cinch.Simp`), `compiler/WrapFn` (companion AOP spec), `open data` + `extend` + `compiler/OpenVariant` (linker-resolved self-describing ABI for `scope = world`), `compiler/OptHint` → `Cinch.PartialEval`, `compiler/ProofObligation`, `meta-count`/`meta-witness` type-level bridge, `suggest_edit` verified quick-fixes, `Cinch.Lsp` `#[lsp-badge]` / CodeLenses / Infoview & live rule row-count hover / virtual AST expand, `cinch meta diff`. | End-to-end SQL injection taint test passes with field sensitivity, `BarrierGuard` barrier, and valid SARIF 2.1.0 `codeFlows`; conditional `#[rewrite]` fires via $O(\text{depth})$ `DiscrTree` lookup from dominating guard & `Interval` lattice; `Interval` widening converges in <10 iterations; `world`-sealed `open data` links without library `.o` rebuilds; verified quick-fix rejects ill-typed patches; `cinch meta diff` CI gate green. |

---

## 14. Grammar & Compiler Surface Retired by Relational Metaprogramming

In tandem with [`surface-syntax-v2-proposal.md`](surface-syntax-v2-proposal.md), introducing convergent relational metaprogramming allows Draft 0.3 to **delete nearly a third of Cinch's bespoke Draft 0.2 top-level declaration forms** ([`seed/src/ast.rs:1718-1812`](../seed/src/ast.rs#L1718-L1812)) and hardcoded compiler passes, making the core language dramatically smaller and more uniform:

### 14.1 Retired Draft 0.2 syntax & AST forms

| Retired Draft 0.2 form (`seed/src/ast.rs`) | Draft 0.3 replacement | Net simplification |
| --- | --- | --- |
| `stage`, `macro`, `macro f attributes (...)` (`owned_attrs`), `generate` (`Decl::Generate`) | `meta` tables/rules + `insert compiler/{Type,Instance,Value}Decl` (and ordinary pure total functions require **no** `meta` prefix!) | Deletes 4 keywords, `owned_attrs` plumbing, and imperative splice-ordering barriers |
| `rewrite` / `target rewrite` (`Decl::Rewrite`) | `#[rewrite]` / `#[rewrite(target = ...)]` on normal equality lemmas → `compiler/RewriteRule` (§11.8) | Eliminates bespoke `rewrite` parser grammar while adding conditional, law-harvested, effect-aware rewrites |
| `when <clause> ...` (`Decl::Conditional`) | Ordinary `#[when(target/os == Linux)]` attribute evaluated over Step-1 `meta/target` | Deletes the wrapping `Decl::Conditional` AST node & parser lookahead across every decl and import |
| `upgrade Old to New` (`Decl::Upgrade`) | Standard `instance Upgrade Old New` + 10-line `meta rule` over `meta/fields` for additive record views | Eliminates bespoke `upgrade ... to ...` grammar while preserving verified schema evolution |
| `contract <kind> ... for <def>` (`Decl::Contract`) & `refines C A` (`Decl::Refines`) | `#[recurrence(f)]` on an ordinary predicate for `recur`; tests with `effect/test/explore` for the rest | Deletes 2 block keywords; predicates get normal typechecking & LSP hover |
| `import data "f.ext" as x` (`Decl::ImportData`) | Unified compile-time leaf-data `snapshot` feeding `meta table`s (§5.1) | One concept for external compile-time files & database schemas |
| `data family` / `data instance` (`Decl::DataFamily` / `DataInstance`) | `open data` + `extend` (plus associated `type` members inside `signature`) | Open extensible sums with exhaustiveness & zero injectivity headaches |

### 14.2 Retired hardcoded compiler passes & `.cinchif` special fields

The following hardcoded passes in `seed/` & `compiler/` (and bespoke fields on [`Iface`](../seed/src/interface.rs#L888-L934)) collapse into ordinary prelude `meta rule`s and standard `meta_facts` exports:
- `seed/src/derive.rs` (2,197 lines + self-hosted mirror) → `packages/stdlib/meta/derive/*.cinch`
- `#[profile "jpl"]` → prelude `meta` ruleset inserting into `compiler/HideSymbol` + `compiler/Diagnostic`
- `#[must-use]` (`Iface.must_use`) → 5-line prelude `meta lint` over `meta/core-exprs`
- `#[deny-warnings]` → 3-line prelude rule inserting into `compiler/DenyLint`
- `#[test]` / `#[property]` / `#[mutator]` / `#[check_mutations]` → prelude rules inserting into `compiler/Test`
- `#[hotpatch]` / `upgrades` (`Iface.hotpatch`, `Iface.upgrades`) → exported `meta_facts` rows validated by prelude `meta` rules.
