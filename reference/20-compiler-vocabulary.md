# Compiler-provided vocabulary and special forms

Most types and functions in Cinch come from ordinary `.cinch` modules in the standard library (indexed in the [library reference](../library/00-index.md)). A smaller core surface is built directly into the compiler because it requires runtime memory representation, static ownership checks, or compile-time reflection.

This built-in surface falls into three clear buckets:

| Mechanism | How it works | Where you meet it |
| --- | --- | --- |
| **Installed types and values** | Real bindings registered before parsing begins; user code cannot redeclare them. | Scalars (`Int`, `U32`), containers (`Vec`), effect tokens (`IO r`), and `eval`. |
| **Special forms and optics** | Elaborated directly by syntax at the use site; cannot be passed bare as first-class values. | `decide`, `copyOut`, `borrow`, `unrefine`, and leading-dot optics (`.field`). |
| **Meta and compiler tables** | Read-only program facts (`meta/*`) and writable compiler sinks (`compiler/*`) queried inside `meta rule` blocks. | Deriving instances, emitting custom diagnostics, wrapping slots, and codegen. |

# Installed types

Installed types are in scope before any module source is parsed:

| Type | Kind arity | Role |
| --- | --- | --- |
| `Nat`, `Int`, `Bool`, `Unit`, `Bytes`, `Symbol` | 0 | Core value types. `Nat` and `Int` are arbitrary-precision integers with an immediate fast path; `Bytes` and `Symbol` are reference-counted handles. |
| `Char`, `I8`, `I16`, `I32`, `I64`, `U8`, `U16`, `U32`, `U64`, `F32`, `F64`, `Usize`, `Isize` | 0 | The thirteen fixed-width machine scalars (see [Chapter 05](05-numbers-and-primitives.md)). |
| `Array`, `Tensor`, `Columnar` | 1 | Opaque runtime containers whose layouts cannot be forged by user constructors. |
| `Managed`, `LocalManaged`, `Owned` | 1 | <span class="support-tag support-tag--planned">Coming soon</span> External reclamation wrappers: shareable `Managed`, thread-local `LocalManaged`, and affine move-only `Owned`. `ForeignPtr t` is planned as a `Managed (Ptr t)` alias in `foreign/ptr`. [Ownership and memory](10-ownership-and-memory.md#managed-and-owned-resources) |
| `IO`, `Fs`, `Net`, `Clock`, `Async`, `Cancel` | 1 | Region-indexed runtime effect labels (`[IO r]`, `[Cancel r]`). |
| `Blocking`, `Telemetry` | 0 | Effect labels for blocking foreign calls (`[Blocking]`) and non-interfering observability (`[Telemetry]`). |
| `Direct`, `Concurrent`, `ParSafe` | 1 | Compiler-checked row predicates guaranteeing tail-resumptive (`Direct`), thread-safe (`Concurrent`), and deterministic parallel (`ParSafe`) effects. |
| `Scope`, `Task` | 2, 3 | Structured concurrency handles: `Scope r s` and linear `Task s x a`. |
| `Code` | 1 | Typed code quotation (`[| expr |]`) for compile-time composition or runtime `eval`. |
| `Vec` | 2 | Built-in length-indexed vector family: `Nil: Vec 0 a`, `Cons: a -> Vec k a -> Vec (k + 1) a`. |
| `Fin` | 1 | Built-in bounded natural family: `Fin: (i: Nat) -> (bound: i < n) -> Fin n` (`bound` is erased). |
| `Dec` | 1 | Built-in decidability family: `Yes: (h: p) -> Dec p`, `No: Not p -> Dec p` (both evidence fields are erased). |

`Vec`, `Fin`, and `Dec` are built in because their runtime helpers rely on internal traversals and because `Vec` shares constructor names with `data/list`. User programs can define their own indexed families with the same `data` syntax (see [Chapter 04](04-types-and-kinds.md)).

When a `.wit` adapter is generated, the compiler also synthesizes `WasiStream`, `WasiFuture`, `StreamError`, and `BoundaryError` inside `prelude/generated` rather than registering them unconditionally as built-ins.

# Installed values

## Core values

| Name | Arity | Scheme | Effect row | Notes |
| --- | --- | --- | --- | --- |
| `True`, `False` | 0 | `Bool` | pure | Boolean constructors. |
| `eval` | 1 | `Code a -> a` | pure | Evaluates a typed quotation. Requires a target profile with `allow_eval` (see [targets and components](19-targets-and-components.md)). |
| `laterPure` | 1 | `forall (k: Region) a. a -> Later k a` | pure | Lifts a value into the next step of logical clock `k`. |
| `laterAp` | 2 | `forall (k: Region) a b. Later k (a -> b) -> Later k a -> Later k b` | pure | Applicative composition under logical clock `k`. |
| `laterFix` | 1 | `forall (k: Region) a. (Later k a -> a) -> a` | pure | Guarded fixed point (Löb induction) on clock `k`. |
| `forceClock` | 1 | `(forall (k: Region). Later k a) -> a` | pure | Eliminates a universally quantified clock `k`. |

## Index and evidence values

| Name | Arity | Scheme | Notes |
| --- | --- | --- | --- |
| `toNat` | 1 | `U32 -> Nat` | Total, executable conversion usable inside refinement predicates. |
| `length` | 1 | `Bytes -> Nat` | Installed bare, shadowed by `data/list/length` when `data/list` is imported. |
| `vecStreamStep` | 1 | `Ref region (Vec n a) -> Step (Ref region (Vec n a)) a` | Producer step over a borrowed length-indexed vector. |
| `refl` | 0 | `Eq x x` | Erased reflexivity witness. |
| `congr` | 3 | `Eq a b -> Eq (f a) (f b)` | Erased congruence witness across a total function. |
| `Vec/getCopy` | 2 | `Copy a => Ref region (Vec n a) -> Fin n -> a` | Qualified only; no bare `getCopy` binding exists. |

Referencing `getCopy` unqualified is rejected:

<!-- cinch:reject contains="unknown name getCopy" -->
```cinch
read-at: Ref region (Vec n Nat) -> Fin n -> Nat
read-at v f = getCopy v f

main: Int
main = 0
```

## Runtime capabilities, effects, and concurrency

Instead of passing explicit capability tokens to every I/O function or tagging non-terminating callers with a viral effect, Cinch tracks effect evidence directly inside square-bracket rows like `[IO r]`. Root host authority (`IO r`, `Async r`, `Cancel r`) enters automatically at host boundaries (`main: [IO r] Int`, `foreign export ccall`, and `#[test]` functions), while `#[diverges]` marks non-total functions without polluting effect rows.

To prevent background fibers from stalling shutdown or blocking OS threads, async combinators accept `#[diverges]` tasks only when every recursive cycle passes through a `Cancel r` checkpoint (such as `poll-cancel`), and foreign `[Blocking]` calls must be offloaded explicitly through `run-blocking` or `run-blocking-with-cancel`.

| Name | Arity | Scheme | Notes |
| --- | --- | --- | --- |
| `withScope` | 1 | `Direct e => (Scope r s -> [e] a) -> [e] a` | Creates a lexical concurrency scope `s`. |
| `spawn` | 2 | `Concurrent e => Scope r s -> [e] Result x a %1 -> [Async r] Task s x a` | Spawns a child fiber; auto-thunks the task body. |
| `joinAllOrCancel` | 3 | `Scope r s -> Task s x v %1 -> Task s x w %1 -> [Async r, Cancel r] Result x (v, w)` | Joins one or more linear task handles, cancelling siblings on `Err`. |
| `ioWrite` | 1 | `Bytes -> [IO r] Unit` | Writes bytes to stdout and flushes. |
| `ioRead` | 1 | `Nat -> [IO r] Option Bytes` | Reads up to `n` bytes from stdin (`None` at EOF). |
| `ioSleep` | 1 | `Nat -> [IO r, Cancel r] Unit` | Sleeps for `n` milliseconds, waking early on cancellation. |
| `poll-cancel` | 0 | `[Cancel r] Bool` | Returns `True` if cancellation was requested for the current scope. |
| `run-blocking` | 1 | `Concurrent e => [Blocking, ..e] a -> [Async r, ..e] a` | Offloads a blocking foreign call to the blocking thread pool. |
| `run-blocking-with-cancel` | 2 | `Concurrent e => [IO r] Unit -> [Blocking, ..e] a -> [Async r, Cancel r, ..e] a` | Runs a blocking call paired with a cancellation hook. |
| `run-blocking-or-abandon` | 1 | `Share a => [Blocking] a -> [Async r, Cancel r] Option a` | Returns `None` on cancel while letting an uninterruptible call finish (rejected under `#![profile("jpl")]`). |

Partially applying `spawn` without its task body is rejected:

<!-- cinch:reject contains="spawn takes a scope and one task body" -->
```cinch
bad: Scope r s -> Int
bad s = spawn s

main: Int
main = 0
```

Writing bytes to stdout with `ioWrite` (root `IO r` is supplied by `main` automatically):

<!-- cinch:run exit=0 stdout="hi\n" -->
```cinch
import data/bytes as bytes

main: [IO r] Int
main =
  case ioWrite (bytes/from-u8s [104, 105, 10]) of
    () -> 0
```

Running two tasks inside a structured concurrency scope and consuming both linear task handles via `joinAllOrCancel`:

<!-- cinch:run exit=0 -->
```cinch
work: [Async r, Cancel r, IO] Result Nat (Nat, Nat)
work = withScope (\s -> do
  h <- spawn s (Ok 20)
  h2 <- spawn s (Ok 2)
  joinAllOrCancel s h h2)

main: [Async r, Cancel r, IO] Int
main = case work of
  Ok (a, b) -> if a * 10 + b == 202 then 0 else 1
  Err _ -> 2
```

Dropping a `Task` handle without joining it fails with `consumed exactly once`. See [Chapter 13](13-concurrency-and-runtime.md) for concurrency lifetime and cancellation rules.

## Evidence and indexed bounds

`decide` (indexed under [Special forms](#special-forms)) produces `Yes` or `No` values of the built-in `Dec` family, feeding indexed constructors like `Fin` and bounds-checked accessors like `Vec/getCopy`:

<!-- cinch:run exit=0 -->
```cinch
safe-at: (n: Nat) -> Nat -> Option (Fin n)
safe-at n i = case decide (i < n) of
  Yes bound -> Some (Fin i bound)
  No _ -> None

read-at: Ref region (Vec n Nat) -> Fin n -> Nat
read-at v f = Vec/getCopy v f

main: Int
main = case safe-at 3 1 of
  Some _ -> 0
  None -> 1
```

Combining `toNat`, `refl`, and `eval`:

<!-- cinch:run exit=42 -->
```cinch
proof p: Eq 3 3
p = refl

main: Int
main = case toNat (3: U32) of
  n -> if n == 3 then
         eval [| 41 + 1 |]
       else 1
```

## Compile-time (staging) values

Compile-time code generation in Cinch runs as a convergent relational spreadsheet. Instead of ordering imperative compile-time splices manually, `meta rule` blocks query compiler tables (`meta/*`) and insert generated declarations or diagnostics into compiler sinks (`compiler/*`), while external compile-time inputs enter through `snapshot` blocks.

Referencing compile-time forms such as `snapshot` in runtime code is rejected:

<!-- cinch:reject contains="snapshot is compile-time only" -->
```cinch
main: Int
main = snapshot
```

### Reflection handles and `MetaData`

To inspect program structure without leaking runtime pointers or unhashable closures into compile-time tables, metaprogramming values belong to the `MetaData` universe: ground scalars, finite containers (`Option`, `List`, `Set`, `Map`), non-existential data records, and opaque compiler reflection handles. Every `ExpId` and `Span` tracks where generated declarations came from so errors point back to the rule and source line that emitted them.

| Type | Role |
| --- | --- |
| `Symbol`, `ModulePath` | Interned declaration symbols and slash-separated module paths. |
| `TypeId`, `TypeExpr`, `Scheme` | Resolved type identifiers, types as data, and polymorphic schemes. A `TypeExpr` is the same value whether reflection produced it or `quote-type { T }` built it: its canonical text names each type by its declaration (`data/string.String`, `Main.Point`), so a quoted and a reflected type compare with `==`. |
| `Span`, `ExpId` | Source locations and expansion provenance IDs. |
| `Attr`, `AttrArg` | An attribute as data: its name and its arguments, each a flag, `key = value`, a literal, a nested call, or other text as written. `has-attr-in attrs "json-flatten"` tests a list of them; `attr-keyed` reads a `key = value` argument. |
| `DeclAst`, `ExprAst`, `Code a` | Untyped declaration/expression ASTs and typed quotations (`[| ... |]`). |
| `CoreBlockId`, `CoreVarId` | Core SSA basic-block and variable handles for dataflow queries. |

### Read-only `meta/*` reflection tables

The compiler populates `meta/*` tables automatically across the four compilation steps so user lints, derivers, and security rules can query them with ordinary `do` syntax:

| Step | Table | What it records |
| --- | --- | --- |
| Step 1 | `meta/modules`, `meta/imports`, `meta/attrs` | Module paths, import graph edges, and declaration attributes. |
| Step 1 | `meta/source-decls`, `meta/target` | Raw parsed items and the active `--target` profile (`arch`, `os`, `word_size`, `features`). |
| Step 1 | `meta/tables`, `meta/columns` | Catalog of all declared `meta` tables and column schemas. |
| Step 2 | `meta/source-types`, `meta/source-instances`, `meta/source-functions` | Frozen source-only snapshots queried safely without stratification cycles. |
| Step 2 | `meta/types`, `meta/fields`, `meta/ctors`, `meta/type-aliases` | Resolved data types (a type's `applied_type` is the type over its own parameters, `Box a`, the head a derived instance is written over), record fields, constructors, and type aliases. |
| Step 2 | `meta/functions`, `meta/signatures`, `meta/instances`, `meta/effects`, `meta/open-types` | Resolved signatures, instances (with provenance), effect declarations, and `open data` heads. |
| Step 3 | `meta/calls`, `meta/method-calls`, `meta/effect-ops`, `meta/handler-bindings` | Call graph, typeclass dispatch, algebraic effect operations, and handlers. |
| Step 3 | `meta/param-calls`, `meta/arg-fns`, `meta/fn-effects`, `meta/fn-allocs` | Higher-order flow, inferred effect rows, and allocation counts. |
| Step 3 | `meta/lemmas`, `meta/proofs`, `meta/assumptions` | Checked lemmas, proof status, and transitive assumption records. |
| Step 3 | `meta/machines`, `meta/machine-actions`, `meta/machine-contracts`, `meta/refinements` | Verified state machines, action kernels, temporal contracts, and refinements. |
| Step 3 | `meta/deps`, `meta/compile-stats`, `meta/rule-stats` | Dependency edges, IR/proof telemetry, and rule execution timings. |
| Demand | `meta/core-*`, `meta/machine-states`, `meta/machine-transitions`, `meta/elab-info` | Lazy Core SSA/CFG/dominator/guard IR, state-machine graphs, and LSP `InfoTree` goals. |

### Writable `compiler/*` tables

`meta rule` blocks emit code, lints, wrappers, and build outputs by inserting rows into the sixteen writable `compiler/*` tables (subject to `.cinchpkg` `"meta_plugins"` grants):

| Table | Step | Purpose |
| --- | --- | --- |
| `compiler/TypeDecl` | 1, 2, 4 | Injects `data` or `type` declarations into a module. |
| `compiler/InstanceDecl` | 2, 4 | Injects `instance` declarations (subject to coherence and orphan checks). |
| `compiler/ValueDecl` | 1, 2, 4 | Injects functions and bindings checked through the full type and proof pipeline. |
| `compiler/HideSymbol` | 2, 3, 4 | Removes symbols from scope and LSP completion (`#![safe]`, `#![no-alloc]`). |
| `compiler/DeriveRequest` | 1, 2 | Records `deriving (...)` requests answered by Step-2b rules. |
| `compiler/Diagnostic` | 1 to 4 | Emits errors, warnings, notes, SARIF `code_flow` paths, and verified `suggest_edit` fixes. |
| `compiler/AllowLint`, `compiler/DenyLint` | 1 to 4 | Suppresses warnings or upgrades them to hard errors (`#[allow]`, `#[deny]`). |
| `compiler/OpenVariant` | 2, 4 | Adds constructors to `open data` types before `package` or `world` sealing. |
| `compiler/Test` | 2, 3, 4 | Registers `#[test]`, property, and synthesized roundtrip tests for `cinch test`. |
| `compiler/Artifact` | 2, 3, 4 | Writes deterministic files under `build/artifacts/`. |
| `compiler/OptHint` | 3, 4 | Emits inlining, specialization, or unroll hints for the partial evaluator. |
| `compiler/RewriteRule` | 2, 3 | Registers lemma-backed rewrite rules (`#[rewrite]`) for tactics and optimization. |
| `compiler/WrapFn` | 3, 4 | Registers `Observe`, `Around`, or `MockReplace` function wrappers. |
| `compiler/ProofObligation` | 2, 3 | Submits proof goals to `bv_decide`, SMT, or induction tactics. |
| `compiler/InstanceIndex` | Internal | Enforces global instance coherence via a `Const` conflict lattice. |

### Quotations, splices, and `meta/*` helper modules

Declaration templates (`quote-decls`, `quote-type`, `quote-instance`, `quote-value`) and typed quotations (`[| ... |]`) support structural splice slots so rules can generate multi-field records, case arms, and constraint lists without string concatenation:

| Splice slot | Expected type | Valid position |
| --- | --- | --- |
| `$(e)` | `ExprAst` / `Symbol` / `TypeExpr` | Expression, name, field access (`a.$(f.name)`), or type position |
| `$(quoteRef s)` | `Symbol` (qualified) | Expression position: a reference to the declaration `s` names, whatever the receiving module imports |
| `$(#constraints cs)` | `List DerivedConstraint` (what `derived-constraints` returns) or a list of quoted constraints | Constraint prefix before `=>` |
| `$(#alts as)` | `List AltAst` | Alternatives inside `case scrut of $(#alts ...)` |
| `$(#fields fs)` | `List FieldAst` | Record fields or patterns |
| `$(#stmts ss)` | `List StmtAst` | Statements inside `do` blocks |

Standard-library `meta/*` modules provide ergonomic row builders and reusable analyses:

| Module | Contents |
| --- | --- |
| `meta/attr` | Zero-keyword typed attributes as sealed `Table Closed (Attached a)` bindings (`attr`, `attr-defaults`, `AttrTarget`, `Attached`). |
| `meta/tables` | First-class `Table Closed` compiler reflection tables (`modules`, `types`, `fields`, `ctors`, `functions`, `calls`, `derive-requests`) and `Table Open` compiler sinks (`diagnostics`, `type-decls`, `instance-decls`, `value-decls`, `tests`, `artifacts`). |
| `meta/compiler` | Smart builders (`diag/*`, `decl/*`, `test/*`, `artifact/*`, `wrap/*`) for `compiler/*` inserts. |
| `meta/ast` | Structural constructors (`ast/alt`, `ast/pat-ctor`, `ast/field-pat`, `ast/field-init`, `ast/stmt`, `type-ref`). |
| `meta/lattice` | `Lattice` signature (`bottom`, `join`, `widen`) and combinators (`BoolOr`, `BoolAnd`, `Max`, `Min`, `Set`, `Map`, `Const`, `Priority`). |
| `meta/derive` | The queries a deriver asks: `fields-of`, `ctors-of`, `source-instance`, `has-instance`, and `derived-constraints`, which reads the minimal constraint bounds the compiler computes across recursive types (`meta/ParamNeeds`). |
| `meta/delegate` | `deriving newtype` and `#[delegate(Sig)]` forwarding rules. |
| `meta/std` | Pre-indexed call-graph and scope recipes (`calls/reaches-attr`, `calls/reaches-effect`, `calls/repeated`, `scope/forbid-attr-in`, `scope/forbid-module-in`, `taint/check`). |
| `meta/dataflow`, `meta/taint` | Context-sensitive interprocedural dataflow summaries (`FlowSummary`, `Source`, `Sink`, `Sanitizer`) and field-sensitive taint tracking with branch guards (`TaintConfig`, `Node`). |

Using `quote-value` and `compiler/ValueDecl` to emit `answer = 42` at compile time:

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

See [Chapter 14](14-staging-and-macros.md) for stratification, capabilities, and hygiene rules.

## WIT stream and future bindings

A generated WIT adapter installs its raw functions under qualified names (`raw/<fn>`). When the adapter includes streams or futures, three bare operations are also installed with `[Foreign Component]` effects:

| Name | Arity | Scheme |
| --- | --- | --- |
| `wasiStreamRead` | 1 | `WasiStream a -> [Foreign Component] Result StreamError (Option a)` |
| `wasiStreamWrite` | 2 | `WasiStream a -> a -> [Foreign Component] Result StreamError Unit` |
| `wasiFutureWait` | 1 | `WasiFuture a -> [Foreign Component] a` |

Without a discovered `.wit` adapter, these bindings are absent:

<!-- cinch:reject contains="unknown name wasiStreamRead" -->
```cinch
main: Int
main = wasiStreamRead
```

# Special forms

Special forms have no standalone binding or polymorphic value type. The checker elaborates them directly at application sites, so referencing a special form unapplied is a type error.

| Form | Arity | Semantics |
| --- | --- | --- |
| `decide p` | 1 | Evaluates proposition `p` to `Dec p` (`Yes` proof or `No` refutation). Static numeral propositions fold at compile time; runtime decisions scope evidence to the examined values. |
| `ignore e` | 1 | Explicitly discards a must-use value (such as `Result`), returning `Unit`. |
| `copyOut e` | 1 | Copies a value out of `Ref`/`Mut`, or duplicates a `Copy` value bound `%many`. |
| `refSet m v` | 2 | Writes `v` into `Mut region a`, returning `Unit` and invalidating prior refinement facts on that cell. Mutations must be sequenced in `do`; they are rejected inside `let`/`where`/`letrec` value bindings. |
| `borrow x` | 1 | Creates a shared borrow `Ref region a`; requires a region annotation from context or ascription. Function calls requiring `Ref T` auto-borrow locals without an explicit `borrow`. |
| `mutBorrow x` | 1 | Creates a mutable borrow `Mut region a`; requires a region annotation. Function calls requiring `Mut T` auto-borrow uniquely owned locals; `mutBorrow` is for cells mutated through `refSet`. |
| `demand x` | 1 | Forces a memo cell `~x` and returns a borrow of the cached value under `[Eval region]`. |
| `unrefine x` | 1 | Projects a refined value to its underlying carrier type at zero runtime cost. |
| `<-?` | infix | Short-circuits on `Result` or `Option` inside `do`, lowering directly to a flat `case` with zero closure allocation (`do (Result)` / `do (Option)` / `do (Stm)` select local sequencing providers without leaking into signatures). |
| `handle e with Eff` | inline | Handles algebraic effects inline without an explicit `handler ... where` wrapper. |
| `.field`, `.Ctor`, `.[]`, `.[k]` | optic | First-class optic paths that compose with `>>>` to read or update nested fields, constructors, and containers (see [Optics](#optics-and-leading-dot-paths)). |

## Optics and leading-dot paths

Updating a field several levels deep inside an immutable data structure usually requires verbose nested record reconstruction or closure-heavy lens libraries. Cinch avoids both by providing built-in leading-dot optic paths backed by concrete, unboxed representations in `optic` and `optic/mapped`. When the target value is uniquely owned (`%1`), updates mutate in place with zero extra allocations.

```cinch
import optic

city-of: Order -> String
city-of = get .user.address.city

move-city: String -> Order %1 -> Order
move-city new-city = set .user.address.city new-city
```

| Form or operation | Module | Role |
| --- | --- | --- |
| `.field`, `.Ctor`, `.[]`, `.[k]` | Special syntax | Focuses a record field (`Lens`), constructor (`Prism`), all elements (`IxTraversal`), or a single key (`IxAffine`). |
| `Optic`, `IxOptic`, `Optic'` | `optic` | Concrete kind-indexed optic types (with aliases such as `Lens`, `Prism`, `Affine`, `Traversal`, `Getter`, `Fold`, `Setter`). |
| `>>>` (`Compose`, `Join`, `Append`) | `optic` | Composes optics and plain functions, joining kinds and appending index tuples automatically. |
| `get`, `preview`, `review`, `to-list` | `optic` | Reads one focus, an optional focus, constructs from a prism, or collects all focuses (checked via `Is` sub-kind constraints). |
| `set`, `over`, `iover`, `borrow-at`, `mut-at` | `optic`, `optic/mapped` | Writes or maps focuses linearly (`%1`), or projects `Ref`/`Mut` borrows without copying; a `HasField "f" r a` constraint lets a generic helper read `.f` of a type parameter (`HasLens` is specified but not yet in the seed). |

## `decide`

`decide` bridges runtime checks and static proof obligations:

<!-- cinch:run exit=0 -->
```cinch
import data/nat as nat

safe-div: Nat -> Nat -> Option Nat
safe-div n d = case decide (NonZero d) of
  Yes w -> Some (nat/div n (NonZero d w))
  No _ -> None

main: Int
main = case safe-div 10 2 of
  Some 5 -> 0
  Some _ -> 1
  None -> 2
```

## `copyOut`

`copyOut` requires `Copy` evidence and a `%many` binder (or a borrow). Copying a `%1` binder is rejected because linear values cannot be duplicated:

<!-- cinch:run exit=0 -->
```cinch
dup: Copy a => a -> (a, a)
dup x = (copyOut x, copyOut x)

main: Int
main = case dup 7 of
  (a, b) -> if a == b then 0 else 1
```

<!-- cinch:reject contains="no Copy evidence for a" -->
```cinch
dup: a -> (a, a)
dup x = (copyOut x, x)

main: Int
main = 0
```

## `borrow`, `mutBorrow`, and `refSet`

`mutBorrow` and `refSet` introduce and mutate cells; writing through a `Mut` invalidates prior branch facts about that cell:

<!-- cinch:run exit=0 -->
```cinch
bump: Mut Int -> Int
bump m = do
  refSet m 9
  copyOut m

update: Int -> Int
update x = bump (mutBorrow x)

main: Int
main = case update 3 of
  9 -> 0
  _ -> 1
```

`borrow` and `mutBorrow` are explicit constructors for a region-scoped borrow (ordinary calls to `Ref T`/`Mut T` parameters auto-borrow their arguments). `borrow` requires a known region from its context or an explicit type ascription:

<!-- cinch:reject contains="cannot infer the region of borrow" -->
```cinch
read: Ref region Int -> Int
read r = copyOut r

main: Int
main =
  let v = 41
  in case borrow v of
    r -> case read r of
      41 -> 0
      _ -> 1
```

<!-- cinch:run exit=0 -->
```cinch
read: Ref Int -> Int
read r = copyOut r

peek: Int -> Int
peek x = read x

main: Int
main = case peek 41 of
  41 -> 0
  _ -> 1
```

## Computation thunks and demand

Deferred computations use first-class `[E] T` computation types instead of explicit `delay` and `force` wrappers. Value-expecting sites force `[E] T` automatically, while `[E] T`-expecting sites auto-thunk expressions (use `[] a` for pure delayed computations). `demand` evaluates a memo binding (`~name`) and returns a borrow of the cached cell:

<!-- cinch:run exit=0 -->
```cinch
thunk-of: [] Int
thunk-of = 41 + 1

main: Int
main = case thunk-of of
  42 -> 0
  _ -> 1
```

<!-- cinch:run exit=0 -->
```cinch
cell: Int -> Int
cell x = copyOut (demand y)
  where ~y = x + 1

main: Int
main = case cell 41 of
  42 -> 0
  _ -> 1
```

## `unrefine` and `ignore`

`unrefine` strips a refinement wrapper at zero runtime cost; `ignore` explicitly acknowledges and discards a must-use value:

<!-- cinch:run exit=0 -->
```cinch
total: { n: Nat | n <= 255 } -> Nat
total n = unrefine n

discard: Result String Int -> Int
discard r = case ignore r of
  () -> 0

main: Int
main = case total 65 of
  65 -> discard (Ok 1)
  _ -> 1
```

# Qualified aliases and reserved namespaces

## Slash presentation aliases

The checker installs qualified presentation aliases that resolve directly to their standard-library definitions:

| Alias | Target |
| --- | --- |
| `u32/zero` | `zero-u32` |
| `u32/wrapping-add` | `wrapping-add-u32` |
| `vec/stream` | `vec-stream` |
| `stream/fold`, `stream/map` | `prod-fold`, `prod-map` |
| `scalar/sum-wrap32` | `scalar-sum-wrap32` |
| `simd/sum-wrap32` | `simd-sum-wrap32` |
| `target/detect-vec-u32` | `detect-vec-u32` |
| `sum-proofs/scalar-to-simd` | `scalar-to-simd` |

## `proof/search`

`proof/search` is a qualified-only proof-elaboration form valid only where an expected proposition is known from context. It has no runtime representation and cannot be inferred standalone (`proof/search needs an expected proposition; it cannot be inferred or used at runtime`).

## Reserved foreign symbol prefixes

`cinch.prim.*` and `cinch.runtime.*` are reserved foreign symbol namespaces owned by the Prelude and C runtime. User code must not bind against them directly; use admitted `prim` declarations or ordinary `foreign import` declarations with explicit ABI and effect contracts (see [Chapter 15](15-ffi-layout-and-attributes.md)).

# Standard library vs. compiler-installed names

Everything outside the tables above lives in standard-library `.cinch` modules (re-exported through `prelude` or imported explicitly). An `unknown name` diagnostic for a library operation means its module has not been imported; compiler-installed names always resolve.

| Family | Home modules | Representative names |
| --- | --- | --- |
| Arithmetic classes & operators | `algebra/arithmetic` | `Add`, `Div`, `NonZero`, `+`, `/` |
| Bitwise classes & operators | `algebra/bits` | `Bits`, `&`, `<<` |
| Equality & ordering | `relation/eq`, `relation/ord` | `Eq`, `Ord`, `==`, `<` |
| Arbitrary-precision integers | `data/nat`, `data/int` | `nat/add`, `checked-div`, `int/mod-nat` |
| Machine scalars | `data/machine` | `checked-add-u8`, `u8-to-i32`, `max-bound-i64` |
| Text, bytes, symbols, chars | `data/string`, `data/bytes`, `data/symbol`, `data/char` | `string/to-bytes`, `bytes/get`, `intern`, `char/code` |
| Containers | `data/list`, `data/option`, `data/result`, `data/map` | `option/map`, `Ok`, `map-lookup` |
| Generic conversions | `data/convert`, `meta/derive/convert` | `From`, `TryFrom`, `As`, `FromK`, `AsK`, `into`, `via`, `try-into`, `into-k`, `retype`, `Iso`, `Prism`, `FromCommutes`, `Convert` (with built-in constraints `Apart` / `s # t` and `ReprInto`) |
| Relational tables & Datalog | `data/table`, `data/query`, `data/finite` | `Table`, `TotalTable`, `Open`, `Closed`, `Equiv`, `close-total`, `lookup-total`, `open-equiv`, `Query`, `by`, `explain`, `min`, `fold` |
| Optics | `optic`, `optic/mapped` | `Optic`, `IxOptic`, `get`, `preview`, `set`, `over`, `>>>` |
| Relational metaprogramming | `meta/attr`, `meta/tables`, `meta/derive/finite`, `meta/compiler`, `meta/ast`, `meta/lattice`, `meta/derive`, `meta/std`, `meta/taint` | `attr`, `attr-defaults`, `Attached`, `foreign-key`, `diag/error`, `Lattice`, `ParamNeeds`, `TaintConfig` |
| High-level I/O & concurrency | `effect/sequencing`, `effect/io`, `effect/concurrent`, `effect/fs` | `fs/read`, `read-config-bytes`, `fetch` |

Prefer the high-level wrappers in `effect/io` and `effect/concurrent` over calling low-level installed primitives (`ioRead`, `ioWrite`, `spawn`) directly. Compile-time table and stratification diagnostics (`E-TABLE-INCOMPLETE`, `E-TABLE-KEY-CONFLICT`, `E-QUERY-STRATIFY`, `E-META-STRATIFY`, `E-META-TARGET`, `E-META-CONVERGENCE`) are cataloged in [Chapter 14](14-staging-and-macros.md#cli-tools-editor-feedback-and-diagnostics) and [Chapter 21](21-editors-and-diagnostics.md#metaprogramming-and-wrapper-diagnostic-codes).
