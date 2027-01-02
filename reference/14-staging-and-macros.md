# Relational metaprogramming, Datalog, and wrapping

Most languages split relational queries, static lookup tables, compile-time rules, and aspect instrumentation across separate DSLs and external tools. Cinch unifies them behind **Cinch-syntax Datalog** and **relational metaprogramming**:

1. Row schemas are ordinary `data` records, tables are phantom-moded `Table Open a`, `Table Closed a`, `Table Equiv (a, a)`, or exhaustive `TotalTable k a` values ([`data/table`](../library/data/table.md)), and queries are `do` comprehensions over `Query a` ([`data/query`](../library/data/query.md)).
2. Recursive `query` functions use demand-driven fixed-point evaluation, semi-naive delta iteration, and monotone semilattice summaries, and run unchanged at compile time or runtime.
3. Converged top-level tables require no startup initialization and automatically build precomputed `O(1)` single-column and two-column lookup indexes for eligible keys.
4. Typed attributes ([`meta/attr`](../library/meta/attr.md)) are `Table Closed (Attached a)` bindings, compiler reflection tables ([`meta/tables`](../library/meta/tables.md)) are `Table Closed` bindings, and compiler sinks (`diagnostics`, `value-decls`, `instance-decls`, `compiler/WrapFn`) accept rows from `meta insert` (including declarative `foreign-key` checks with causal derivation witnesses) or `meta rule` / `meta lint` blocks.

Here is an end-to-end compile-time rule and indexed lookup table using typed attributes, `meta insert`, and `query/by`:

<!-- cinch:run exit=0 -->
```cinch
import data/query as query
import data/table (Closed, Open, Table, open-keyed)
import meta/attr (Attached, OnFunction, attr)

data RouteEntry = {
  path: String,
  method: String,
} deriving (Eq)

route: Table Closed (Attached (String, String))
route = attr [OnFunction]

routes-by-path: Table Open RouteEntry
routes-by-path = open-keyed (.path)

meta insert routes-by-path $ do
  r <- route
  case r.value of
    (m, p) -> pure (RouteEntry { path = p, method = m })

#[route("GET", "/health")]
health: Int -> Int
health x = x

#[route("POST", "/orders")]
create-order: Int -> Int
create-order x = x + 1

method-for: String -> Option String
method-for p = query/one $ do
  e <- query/by (.path) p routes-by-path
  pure e.method

main: Int
main =
  if method-for "/orders" == Some "POST"
     && method-for "/missing" == None
     && health 0 + create-order 0 == 1
  then 0
  else 1
```

# Phantom-moded tables (`data/table`), `TotalTable`, `Table Equiv`, and `meta insert`

[`data/table`](../library/data/table.md) exports three uninhabited phantom mode tags (`Open`, `Closed`, `Equiv`), the `WritableTable mode` capability restricting `meta insert` to `Open` and `Equiv`, an abstract table type `Table mode a`, and an abstract finite-domain lookup table `TotalTable k a`:

```cinch
data Open
data Closed
data Equiv

signature WritableTable mode

data Table mode a
data TotalTable k a
```

Placing `mode` (or `k`) first gives `Table mode : Type -> Type` and `TotalTable k : Type -> Type`, so `Foldable`, `Eq`, and `IntoQuery` work across all table modes while the typechecker enforces write authority and total key coverage statically:

| Binding / operation | Signature | Semantics |
| --- | --- | --- |
| `table/open` | `forall a. Table Open a` | Declares an extensible compile-time collector table populated by `meta insert`. |
| `table/open-keyed` | `forall a k. Eq k => (a -> k) -> Table Open a` | Declares an extensible collector table enforcing functional uniqueness on `key-fn`. Identical duplicate rows are idempotent; unequal rows with equal keys fail compilation with `E-META-CONFLICT`. |
| `table/close` | `forall f a. Foldable f => f a -> Table Closed a` | Seals any `Foldable` source (`Table Open a`, `TotalTable k a`, `Query a`, `List a`, `Option a`) into a read-only `Table Closed a` view. |
| `table/close-total` | `forall k a. (Finite k, Eq k) => (a -> k) -> Table Open a -> TotalTable k a` | Verifies exhaustive (`E-TABLE-INCOMPLETE`) and conflict-free (`E-TABLE-KEY-CONFLICT`) coverage over every inhabitant of [`Finite k`](../library/data/finite.md) (`deriving (Finite)`). |
| `table/lookup-total` | `forall k a. (Finite k, Eq k) => k -> TotalTable k a -> a` | Total lookup returning `a` directly without `Option`, using `O(1)` key indexing on converged tables. |
| `table/total-to-table`, `total-size` | `TotalTable k a -> Table Closed a` / `Nat` | Zero-copy conversion from `TotalTable k a` to `Table Closed a` and `O(1)` cardinality. |
| `table/open-equiv`, `equiv-from-pairs` | `Eq a => Table Equiv (a, a)` / `List (a, a) -> Table Equiv (a, a)` | Compile-time (`meta insert`) or runtime equivalence relation maintained in $O(N \cdot \alpha(N))$ time, storing one canonical `(element, representative)` row per distinct element instead of $O(N^2)$ closure pairs. |
| `table/equiv-rep`, `same-equiv?`, `equiv-classes` | `Eq a => a -> Table Equiv (a, a) -> a` / `Bool` / `List (a, List a)` | Canonical class representative (reflexive on unseen values), equivalence test, and class partition, using precomputed `O(1)` lookups on eligible static tables. |
| `table/from-list` | `forall a. Eq a => List a -> Table Closed a` | Deduplicates a list in first-seen order into a sealed `Table Closed a`. |
| `table/from-json` | `forall a. String -> Table Closed a` | Loads a JSON array file relative to the declaring module at compile time into a sealed `Table Closed a`. |
| `table/to-array`, `to-list`, `to-set` | `Table mode a -> Array a` / `Table Closed a -> List a` / `Set a` | Views contiguous rows as an `Array a` or materializes a `Table Closed a` as a `List a` or ordered `Set a`. |
| `table/size`, `table/is-empty` | `Table mode a -> Nat` / `Table mode a -> Bool` | Reads the row count in `O(1)`. |
| `table/member` | `Eq a => a -> Table mode a -> Bool` | Tests row membership, using a precomputed whole-row `O(1)` index on eligible static scalar tables and scanning up to `n` rows otherwise. |

Here `TotalTable` over a composite `(Role, Bool)` finite domain (`deriving (Eq, Finite)`) and `Table Equiv` use static tables:

<!-- cinch:run exit=0 -->
```cinch
import data/finite (Finite)
import data/query as query
import data/table (
  Equiv, Open, Table, TotalTable, close-total, equiv-rep, lookup-total, open, open-equiv,
  same-equiv?, size, total-size
)

data Role | Reader | Writer deriving (Eq, Finite)

data Tier = { key: (Role, Bool), quota: Int } deriving (Eq)

raw-tiers: Table Open Tier
raw-tiers = open

meta insert raw-tiers $ do
  r <- query/each [Reader, Writer]
  burst <- [False, True]
  let base = case r of Reader -> 10; Writer -> 50
  pure (Tier { key = (r, burst), quota = if burst then base * 2 else base })

tiers: TotalTable (Role, Bool) Tier
tiers = close-total (.key) raw-tiers

aliases: Table Equiv (String, String)
aliases = open-equiv

meta insert aliases [("u64", "uint64"), ("uint64", "Word64"), ("Word64", "size_t")]

main: Int
main =
  if total-size tiers == 4
     && (lookup-total (Writer, True) tiers).quota == 100
     && size aliases == 4
     && equiv-rep "size_t" aliases == "u64"
     && same-equiv? "Word64" "u64" aliases
  then 0
  else 1
```

Conflicting rows on the same finite key in `close-total` fail compilation with `E-TABLE-KEY-CONFLICT` (while omitting any inhabitant of `Finite k` fails with `E-TABLE-INCOMPLETE`):

<!-- cinch:reject contains="E-TABLE-KEY-CONFLICT" -->
```cinch
import data/finite (Finite)
import data/table (Open, Table, TotalTable, close-total, lookup-total, open)

data Mode | Fast | Safe deriving (Eq, Finite)
data Cfg = { mode: Mode, retries: Int } deriving (Eq)

raw-cfgs: Table Open Cfg
raw-cfgs = open

meta insert raw-cfgs [Cfg { mode = Fast, retries = 1 }, Cfg { mode = Safe, retries = 3 }]
meta insert raw-cfgs [Cfg { mode = Fast, retries = 9 }]

cfgs: TotalTable Mode Cfg
cfgs = close-total (.mode) raw-cfgs

main: Int
main = (lookup-total Fast cfgs).retries
```

## Compile-time row contributions (`meta insert`)

`meta insert <target> <rows>` (and `scoped meta insert <target> <rows>`, active only when imported via `use meta`) is the top-level compile-time write statement in Cinch-syntax Datalog:

1. `<target>` must resolve statically to an in-scope top-level `Table Open a` or `Table Equiv (a, a)` binding (including `meta/tables` open compiler sinks). Dynamic target expressions fail compilation with `E-META-TARGET`.
2. Every `meta insert` checks `WritableTable mode` on `target : Table mode a` and accepts any `IntoQuery` row source (`Query`, `List`, `Option`, `Set`, `Table mode`, or `TotalTable k`). Targeting a `Table Closed a` binding fails typechecking because `Closed` lacks `WritableTable`.
3. After compile-time fixed-point evaluation and typechecking, `meta insert` items erase from the runtime module while converged table contents settle into static constants.

<!-- cinch:reject contains="E-META-TARGET" -->
```cinch
import data/table (Open, Table, open)

left-routes: Table Open Int
left-routes = open

right-routes: Table Open Int
right-routes = open

meta insert (if True then left-routes else right-routes) [1]

main: Int
main = 0
```

# Relational comprehensions (`data/query`) and `query` fixed-point functions

[`data/query`](../library/data/query.md) provides the abstract comprehension carrier `Query a` (backed by eager row lists paired with lazy on-demand provenance thunks so ordinary queries allocate no provenance metadata), implementing `QuerySequencing` (for `do` blocks whose expected type is `Query a`), `Semigroup` (`<>` union), `Monoid` (`mempty`), `Functor`, `Applicative`, `Monad`, and `Foldable`.

| Combinator | Signature | Role & polarity |
| --- | --- | --- |
| `into-query` (`IntoQuery`) | `IntoQuery f => f a -> Query a` | Coherent input lift for `Query`, `Table mode`, `TotalTable k`, `List`, `Set`, and `Option` (`+`). |
| `query/from-list` | `List a -> Query a` | Builds a `Query a` yielding each element of a list in order (`+`). |
| `query/each` | `Foldable f => f a -> Query a` | Unnests any `Foldable` container (including `Array` and nested record list fields) (`+`). |
| `query/by` | `(IntoQuery f, Eq k) => (a -> k) -> k -> f a -> Query a` | Equality filter (`+`). A direct field or a pair of fields on a static table uses a precomputed `O(1)` index automatically; nested paths and dynamic sources scan in order. |
| `query/guard` | `Bool -> Query Unit` | Keeps or discards the current branch in source order (`+`). |
| `query/labeled` | `String -> Query a -> Query a` | Tags a rule or union branch with a human-readable rule label for `explain` provenance (`+`). |
| `<>` / `query/union`, `empty`, `singleton` | `Query a -> Query a -> Query a` | Branch union, empty relation, and single-row relation (`+`). |
| `query/any?` | `IntoQuery f => f a -> Bool` | Monotone existential semi-join; legal inside recursive strata (`+`). |
| `query/min`, `query/max` | `(IntoQuery f, Ord a) => f a -> Option a` | Monotone minimum / maximum summary; backed by one cell per key inside recursive `query` definitions (`+`). |
| `query/fold` | `(IntoQuery f, Semigroup l, Monoid l, Semilattice l) => f l -> l` | Monotone bounded-semilattice join summary starting at `mempty` (`+`). |
| `query/fold-widen` | `(IntoQuery f, Semigroup l, Monoid l, Semilattice l, Eq l) => Nat -> (l -> l -> l) -> f l -> l` | Monotone semilattice summary applying `widen-fn prev joined` once updates on a key exceed `threshold` (`+`). |
| `query/one` | `IntoQuery f => f a -> Option a` | Returns the first row or `None`. This is a negative dependency (`-`) because adding a row can change the answer. See the [static probe rules](#static-probe-selection). |
| `query/explain`, `trace-steps`, `explain-all` | `(IntoQuery f, Eq a) => a -> f a -> Option (ProofTrace a)` / `List (ProofStep a)` | Reconstructs the minimal breadth-first derivation lineage for `goal` (or every distinct derived fact) on demand (`-`). |
| `query/none?` | `IntoQuery f => f a -> Bool` | Stratified negated existential anti-join (`-`). |
| `query/count` | `(IntoQuery f, Eq a) => f a -> Nat` | Stratified distinct row count (`-`). |
| `query/group-by` | `(IntoQuery f, Eq a, Eq k, Ord k) => (a -> k) -> f a -> Query (k, List a)` | Stratified canonical grouping ordered by `Ord k` (`-`). |
| `query/sort-by` | `(IntoQuery f, Eq a, Ord k) => (a -> k) -> f a -> List a` | Stratified deduplicated sort by `key-fn` (`-`). |
| `query/to-list`, `query/to-set` | `f a -> List a` / `Set a` | Deduplicated list or ordered `Set` materialization (`-`). |

## Top-level and local `query` declarations

Prefixing a signature and equation with the contextual keyword `query` declares a tabulated fixed-point relation:

```cinch
query reachable: Int -> query/Query Int
reachable u =
  pure u <> do
    e <- query/by (.src) u edges
    reachable e.dst
```

- `query` declarations are allowed at module top level and locally inside `where` or `let` blocks.
- `query` acts as a declaration keyword only before `name:` or `name pats =` (unless an explicit signature in the enclosing block declares a function named `query`), so `import data/query as query` and variables named `query` remain valid everywhere.
- A relational `query` returns `Query b`; a monotone summary `query` whose body is `query/min ...` or `query/max ...` returns `Option b`, and `query/fold ...` / `query/fold-widen ...` returns the semilattice carrier `l`.
- Calling a `query` function at runtime evaluates the compiled fixed point; calling the same `query` function inside `meta insert` or `table/close` evaluates the fixed point during compilation.

<!-- cinch:run exit=0 -->
```cinch
import algebra/semigroup ((<>))
import data/query as query
import data/table (Open, Table, open)

data Edge = {
  src: Int,
  dst: Int,
} deriving (Eq)

edges: Table Open Edge
edges = open

-- 4-cycle 1 -> 2 -> 3 -> 4 -> 1 plus isolated node 5
meta insert edges
  [ Edge { src = 1, dst = 2 }
  , Edge { src = 2, dst = 3 }
  , Edge { src = 3, dst = 4 }
  , Edge { src = 4, dst = 1 }
  ]

-- Mutually recursive parameterized SCC
query even-from: Int -> query/Query Int
even-from x =
  pure x <> do
    e <- query/by (.src) x edges
    odd-from e.dst

query odd-from: Int -> query/Query Int
odd-from x = do
  e <- query/by (.src) x edges
  even-from e.dst

-- Stratified negation in a higher stratum + local `where` query
non-odd-count: Int -> Nat
non-odd-count start = query/count (non-odd start)
  where
    query non-odd: Int -> query/Query Int
    non-odd s = do
      n <- [1, 2, 3, 4, 5]
      query/guard (query/none? $ do
        o <- odd-from s
        query/guard (o == n)
        pure o)
      pure n

main: Int
main =
  if query/sort-by (\n -> n) (even-from 1) == [1, 3]
     && query/sort-by (\n -> n) (odd-from 1) == [2, 4]
     && non-odd-count 1 == 3
  then 0
  else 1
```

# Evaluation model and index selection

## Tarjan SCC stratification (`E-QUERY-STRATIFY` and `E-META-STRATIFY`)

Before evaluating compile-time `meta insert` strata or lowering runtime `query` functions, the compiler builds a directed dependency graph labeled with positive (`+`) and negative (`-`) polarities and decomposes it into strongly connected components (SCCs):

- Every edge inside a recursive SCC must have positive polarity (`<-`, `each`, `by`, `<>`, `any?`, `min`, `max`, `fold`, `fold-widen`).
- Any negative edge (`none?`, `one`, `table/member`, `not (any? ...)`, `count`, `group-by`, `sort-by`, `query/to-list`, `query/to-set`) whose source and destination belong to the same SCC fails compilation with `E-QUERY-STRATIFY` for recursive `query` cycles and `E-META-STRATIFY` for compile-time `Table Open` / `meta insert` / `meta rule` cycles:

<!-- cinch:reject contains="E-QUERY-STRATIFY" -->
```cinch
import data/query as query

query barber: Int -> query/Query Int
barber x = do
  query/guard (query/none? (barber x))
  pure x

main: Int
main = 0
```

## Multi-premise Bancilhon semi-naive evaluation

Naive fixed-point iteration re-joins already discovered tuples on every round. For recursive `query` SCCs, the compiler separates non-recursive base branches from recursive delta branches and applies multi-premise Bancilhon delta expansion: a rule body containing $k$ recursive premises $R_1, \dots, R_k$ expands into $k$ union terms where premise $i$ reads $\Delta R_i$ while the remaining premises read the accumulated relation. For a 2-premise nonlinear transitive closure `p1 <- tc; p2 <- tc`, each round evaluates $(\Delta\text{tc} \bowtie \text{tc}) \cup (\text{tc} \bowtie \Delta\text{tc})$.

A runtime solver publishes an answer only after it establishes closure. An empty relation, `None` and an empty trace can all be valid answers. If the iteration limit is reached while another round is required, the native program reports `E-QUERY-CONVERGENCE` and exits with status 73. The current rows, aggregate and trace are incomplete and cannot be inspected as a query result.

## Magic-Set demand evaluation

Top-down parameterized queries (`query f: k -> Query v`) do not materialize unreachable components of a graph. Parameterized unary and mutually recursive `query` SCCs maintain `(Demand_f, Ans_f)` memo tables seeded from the caller's argument key. Recursive calls share a demand entry only when the defining module, member, and structural argument values agree. Subcalls record newly demanded keys into `Demand_f` and read current answers from `Ans_f` until neither set grows, running in $O(\text{reachable})$ work over cyclic graphs.

## Cyclic triangle joins and nonlinear recursion

Declarative `do` comprehensions compose single-column and composite `query/by` lookups directly across cyclic multi-way joins such as directed triangles $R(a, b) \wedge R(b, c) \wedge R(a, c)$, pruning high-degree fan-out vertices without materializing dead-end two-hop paths:

<!-- cinch:run exit=0 -->
```cinch
import algebra/semigroup ((<>))
import data/query as query
import data/table (Open, Table, open)

data Edge = {
  src: Int,
  dst: Int,
} deriving (Eq)

edges: Table Open Edge
edges = open

-- Two directed triangles (1,2,3) and (2,3,4), plus fan-out hub edges forming no triangles
meta insert edges
  [ Edge { src = 1, dst = 2 }
  , Edge { src = 2, dst = 3 }
  , Edge { src = 1, dst = 3 }
  , Edge { src = 3, dst = 4 }
  , Edge { src = 2, dst = 4 }
  , Edge { src = 1, dst = 100 }
  , Edge { src = 1, dst = 101 }
  , Edge { src = 200, dst = 3 }
  , Edge { src = 201, dst = 3 }
  ]

-- Declarative 3-way cyclic triangle query using single-key and composite `query/by` lookups
query triangles: query/Query (Int, Int, Int)
triangles = do
  e1 <- edges
  e2 <- query/by (.src) e1.dst edges
  _ <- query/by (\r -> (r.src, r.dst)) (e1.src, e2.dst) edges
  pure (e1.src, e1.dst, e2.dst)

-- Nonlinear 2-premise transitive closure evaluated with Bancilhon semi-naive deltas
chain: Table Open Edge
chain = open

meta insert chain
  [ Edge { src = 1, dst = 2 }
  , Edge { src = 2, dst = 3 }
  , Edge { src = 3, dst = 4 }
  ]

query tc: query/Query Edge
tc =
  (do
    e <- chain
    pure e)
  <> (do
    p1 <- tc
    p2 <- tc
    query/guard (p1.dst == p2.src)
    pure (Edge { src = p1.src, dst = p2.dst }))

main: Int
main =
  if query/count triangles == 2 && query/count tc == 6
  then 0
  else 1
```

## Monotone `Semilattice` folding and widening

When a recursive `query` body is wrapped in `query/min`, `query/max`, `query/fold` (over `Algebra.Semilattice`), or `query/fold-widen threshold widen-fn`, evaluation keeps one monotone cell per demanded key:

- Updates merge monotonically (`min`, `max`, or `prev <> incoming` initialized from `mempty` with the `Semilattice` witness) and schedule further rounds only when a cell strictly changes (`merged /= prev`).
- Positive-weight cycles in shortest-path queries terminate automatically because revisiting a cycle yields a larger cost that `min` discards.
- For tall or infinite abstract domains (such as interval bounds), `query/fold-widen threshold widen-fn` switches to `widen-fn prev (prev <> incoming)` once a key exceeds `threshold` updates, guaranteeing finite convergence.

## Derivation provenance (`explain` and causal diagnostic witnesses)

`Query a` pairs its row list with lazy provenance thunks. Ordinary queries evaluate only the rows and pay no provenance allocation; calling `query/explain`, `query/trace-steps`, or `query/explain-all` reconstructs the minimal breadth-first first-discovery derivation lineage ending at `goal`:

- `ProofStep a`: `{ id: Nat, fact: a, rule: String, depth: Nat, premise-ids: List Nat, premises: List a }`.
- `ProofTrace a`: `{ goal: a, rule: String, depth: Nat, steps: List (ProofStep a) }`.
- `query/labeled label q` overrides the default `<name>:base` / `<name>:step` label on branches of a comprehension or union.
- During compile-time `meta insert` evaluation, the compiler records derivation steps and source spans for derived `Table Open` facts. Whenever a `meta insert diagnostics` rule draws premises from a derived table (such as multi-hop taint or call reachability), the diagnostic automatically carries multi-span `derivation step` notes from the base facts to the failing site:

<!-- cinch:run exit=0 -->
```cinch
import algebra/semigroup ((<>))
import data/list as list
import data/query as query
import data/table (Open, Table, open)

data Edge = { src: Int, dst: Int } deriving (Eq)

edges: Table Open Edge
edges = open

meta insert edges
  [ Edge { src = 1, dst = 2 }
  , Edge { src = 2, dst = 4 }
  , Edge { src = 1, dst = 5 }
  , Edge { src = 5, dst = 6 }
  , Edge { src = 6, dst = 4 }
  , Edge { src = 4, dst = 1 }
  ]

query reach-from: Int -> query/Query Int
reach-from start =
  query/labeled "seed" (pure start) <> query/labeled "step" (do
    u <- reach-from start
    e <- query/by (.src) u edges
    pure e.dst)

main: Int
main =
  case query/explain 4 (reach-from 1) of
    None -> 1
    Some tr ->
      if tr.goal == 4
         && tr.rule == "step"
         && tr.depth == 2
         && list/length-nat tr.steps == 3
         && query/trace-steps 99 (reach-from 1) == []
      then 0
      else 1
```

## Compile-time table convergence and precomputed indexes

Table discovery follows imports and lexical shadowing. A compile-time table stratum must complete a full round without growth within 128 rounds. If round 128 still adds rows, compilation fails with `E-META-CONVERGENCE` and emits no partial table.

Once a top-level table converges, the compiler stores representable row arrays and lookup indexes directly in the binary so table initialization performs no runtime work. Evaluating a lookup key, projecting a result, or materializing a query can still allocate as normal.

### Static probe selection

The compiler recognizes `data/table` and `data/query` operations through module aliases and local scopes:

- A direct `query/by (.col) key tbl` uses a precomputed `O(1)` index when `tbl` is a known static table, the declared field `.col` has a supported scalar or enum type, and every row can be encoded. Dynamic table arguments and arbitrary computed projections retain the ordinary linear scan.
- For `query/one (query/by (.col) key tbl)` (or a single `query/by` generator followed immediately by `pure row` or `pure row.field`), the compiler fuses the lookup so it evaluates the key once, checks matching candidates in row order, and returns the first match or `None` without building an intermediate list. Additional guards, extra generators, or computed projections keep the surrounding comprehension intact.
- A two-field projection `query/by (\r -> (r.method, r.path)) (m, p) tbl` uses a precomputed composite two-column index under the same static table and scalar field rules, including single-row fusion under `query/one`.
- A direct `table/member` on an eligible static scalar table uses a whole-row precomputed index; other membership checks scan the row array without copying it to a list.
- Converged `TotalTable k a` rows are ordered by `Finite k` ordinal so `lookup-total` indexes the target slot directly in `O(1)`.
- Converged `Table Equiv (a, a)` bindings index canonical `(element, representative)` pairs by element so `equiv-rep` and `same-equiv?` run in `O(1)` expected time.

Use `cinch meta stats --explain-plan media-for-ext file.cinch` to inspect the selected access plan for a function in a source file.

<!-- cinch:run exit=0 -->
```cinch
import data/query as query
import data/table (Closed, Open, Table, from-list, open)

data Endpoint = { method: String, path: String, handler: String } deriving (Eq)
data Cell = { gx: Int, gy: Int, weight: Int } deriving (Eq)

endpoints: Table Open Endpoint
endpoints = open

meta insert endpoints
  [ Endpoint { method = "GET", path = "/users", handler = "list_users" }
  , Endpoint { method = "POST", path = "/users", handler = "create_user" }
  ]

grid: Table Closed Cell
grid = from-list [Cell { gx = 0, gy = 0, weight = 11 }, Cell { gx = 2, gy = 3, weight = 42 }]

-- Uses a precomputed composite index on `(.method, .path)` fused with `query/one`
handler-for: String -> String -> Option String
handler-for m p = query/one $ do
  e <- query/by (\r -> (r.method, r.path)) (m, p) endpoints
  pure e.handler

-- The guard checks both fields on each candidate row.
weight-at: Int -> Int -> Option Int
weight-at x y = query/one $ do
  c <- grid
  query/guard (c.gx == x && c.gy == y)
  pure c.weight

main: Int
main =
  if handler-for "POST" "/users" == Some "create_user"
     && handler-for "DELETE" "/users" == None
     && weight-at 2 3 == Some 42
  then 0
  else 1
```

# Zero-keyword typed attributes (`meta/attr`) and `meta/tables` facades

## Zero-keyword typed attributes (`meta/attr`)

Declaring a user-defined attribute requires no special grammar: export a top-level `Table Closed (Attached a)` binding defined with `attr` or `attr-defaults` from [`meta/attr`](../library/meta/attr.md):

```cinch
import data/table (Closed, Table)
import meta/attr (Attached, OnFunction, OnType, attr, attr-defaults)

db-query: Table Closed (Attached Unit)
db-query = attr [OnFunction]

route: Table Closed (Attached (String, String))
route = attr [OnFunction]

json-opts: Table Closed (Attached Options)
json-opts = attr-defaults default-options [OnType]
```

- `AttrTarget` values are `OnFunction`, `OnType`, `OnField`, `OnConstructor`, `OnModule`, and `OnInstance`.
- Each attachment row has type `Attached a = { target: Symbol, module: ModulePath, span: Span, member: Option String, value: a }`.
- Attributes resolve through normal Cinch imports (supporting qualified `#[pkg.route(...)]` attachments), validate their `AttrTarget`, typecheck payloads as ordinary Cinch expressions (desugaring `#[json-opts(field = val)]` to `{ ..default-options, field = val }`), and seal into `Table Closed (Attached a)` so `meta insert` cannot forge attachments. See [Attributes and pragmas](23-attributes-and-pragmas.md#macro-owned-attributes) for attachment grammar and rejection rules.

## First-class reflection and compiler sink tables (`meta/tables`)

[`meta/tables`](../library/meta/tables.md) exports phantom-moded `Table Closed` and `Table Open` bindings alongside `foreign-key` so `meta insert` rules and `Query` comprehensions read compiler metadata and emit diagnostics or declarations through ordinary imports:

| Mode | Exported `meta/tables` bindings | Row types |
| --- | --- | --- |
| **Read-only reflection (`Table Closed`)** | `modules`, `types`, `fields`, `ctors`, `functions`, `instances`, `source-instances`, `resolved-instances`, `calls`, `derive-requests` | `MetaModules`, `MetaTypes`, `MetaFields`, `MetaCtors`, `MetaFunctions`, `MetaInstances`, `MetaSourceInstances`, `MetaResolvedInstances`, `MetaCalls` (`{ caller, callee, span }`), `CompilerDeriveRequest` |
| **Writable compiler sinks (`Table Open`)** | `diagnostics`, `type-decls`, `instance-decls`, `value-decls`, `hide-symbols`, `allow-lints`, `deny-lints`, `tests`, `artifacts`, `open-variants` | `CompilerDiagnostic`, `CompilerTypeDecl`, `CompilerInstanceDecl`, `CompilerValueDecl`, `CompilerHideSymbol`, `CompilerAllowLint`, `CompilerDenyLint`, `CompilerTest`, `CompilerArtifact`, `CompilerOpenVariant` |
| **Referential integrity (`Query CompilerDiagnostic`)** | `foreign-key` | `(IntoQuery fc, IntoQuery fp, Eq k) => String -> (c -> Span) -> fc c -> (c -> k) -> fp p -> (p -> k) -> Query CompilerDiagnostic` |

# Core declarations and table constraints

Alongside `Table Open` / `Table Closed` / `Table Equiv`, `TotalTable`, `query`, `meta insert`, and `meta/attr`, Cinch supports the declarative `meta table`, `meta lattice`, `meta attr`, `meta rule`, and `meta lint` forms:

| Form | Role |
| --- | --- |
| `Table Open a` / `Table Closed a` / `Table Equiv (a, a)` (`data/table`) | Phantom-moded relational and equivalence tables with precomputed single-column and two-column `O(1)` lookup indexes. |
| `TotalTable k a` (`close-total`, `lookup-total`) | Compile-time exhaustive, conflict-free lookup table over `Finite k` (`deriving (Finite)` via [`meta/derive/finite`](../library/meta/derive/finite.md)). |
| `query name: ... -> Query b` | Top-level or `where`-local semi-naive / Magic-Set / semilattice fixed-point query function with lazy `explain` provenance. |
| `meta insert <writable-table> <rows>` | Contributes rows from any `IntoQuery` expression into a static `Table Open a`, `Table Equiv (a, a)`, or `meta/tables` open sink. |
| `attr` / `attr-defaults` (`meta/attr`) | Zero-keyword module-scoped typed attributes as `Table Closed (Attached a)` bindings. |
| `meta table Name = { ... }` | Legacy declarative set table populated by `fact` or `meta rule`. |
| `meta lattice Name (k: K): L` | Key-indexed map whose cell values combine monotonically using a `Lattice` (`meta/lattice`). |
| `meta attr name (params) on Target` | Legacy declarative typed attribute registering `#[name(...)]` and its table `attr/name` (`target`, `module`, `span`, `field`, and one column per parameter). |
| `fact Table { ... }` / `fact Lattice[k] = v` | Inserts a fixed row or lattice cell directly into a `meta table` or `meta lattice`. |
| `meta rule name = do ...` | Fixed-point derivation rule reading `meta/*` / user tables and `insert`ing rows or `compiler/*` outputs. |
| `meta lint name = do ...` | Convenience rule checked across every module in scope (suppressible via `#[allow(...)]`). |
| `meta test "name" = ...` | Inline compile-time test executed by `cinch test`. |
| `meta name: ...` | Pure compile-time helper callable inside `meta` rules, tests, and splices. |
| `use meta mod [(args)] [as alias]` | Imports (and optionally instantiates) a reusable `meta` rule module, activating `scoped` rules and `scoped meta insert` items. |
| `snapshot` | Captures external files or command output reproducibly into a table with lockfile digest receipts. |

`meta` and `fact` are reserved keywords. Contextual names (`query`, `insert`, `table`, `lattice`, `attr`, `rule`, `lint`, `test`, `on`) act as syntax keywords only in their declaration headers, so ordinary runtime variables and imports with those names remain valid.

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

To serialize cleanly into compiled `.cpk` interfaces and static constant tables without side effects, compile-time table rows and lattice keys belong to the `MetaData` universe:

| Category | Admitted types |
| --- | --- |
| **Primitives** | `Bool`, `Int`, `Nat`, `Char`, `I64`, `U64`, `String`, `Bytes` |
| **Reflection handles** | `Symbol`, `ModulePath`, `TypeId`, `TypeExpr`, `Scheme`, `Span`, `ExprAst`, `DeclAst`, and related AST/Core handles |
| **Containers & pure `data`** | `Option`, `List`, `Set`, `Map`, tuples, and non-existential `data` records/sums of `MetaData` fields |

Closures, computation types (`[E] T`), mutable borrows, `ForeignPtr`, and `codata` are excluded. Every `MetaData` type gets structural equality and ordering, a canonical 128-bit `meta-hash`, and deterministic `.cpk` serialization automatically.

## Converging summaries with `Lattice`

In `query` functions, monotone summaries use `query/min`, `query/max`, `query/fold`, and `query/fold-widen` over `Algebra.Semilattice`. In `meta lattice` declarations, per-key cells merge through **`Lattice`** (`meta/lattice`):

- Operations: `bottom`, `join`, and optional `widen` (defaults to `widen _ next = next`).
- Laws: `join` must be associative, commutative, and idempotent, with `bottom` as identity.

Eight built-in combinators cover common static analyses without manual proofs:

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

Both Cinch-syntax `Query a` comprehensions (`meta insert`) and legacy `meta rule` / `meta lint` blocks partition operations into positive (`+`) monotone steps and negative/aggregate (`-`) stratum barriers:

| Kind | Combinators | Rule |
| --- | --- | --- |
| Positive (`+`) | `x <- src`, `each`, `by (.col) key`, `<>` / `union`, `guard cond`, `any?`, `min`, `max`, `fold`, `fold-widen`, `x <- Table { k = v }`, `v <- Lattice[k]`, `insert Table row`, `join-cell Lattice[k] val`, `reach+`, `reach*` | May participate in recursive cycles within a stratum. |
| Negative / Aggregate (`-`) | `none?`, `one`, `table/member`, `not (any? ...)`, `group-by`, `sort-by`, `count`, `to-list`, `to-set`, `shortest-witness` | Forces all dependencies into an earlier stratum; fails `E-QUERY-STRATIFY` or `E-META-STRATIFY` if cyclic. |

First-class `Table Open` / `Table Closed` and `meta/attr` bindings follow ordinary Cinch `import` and `export` visibility. For `meta/*` reflection tables and `meta table` declarations, prefix names with `local/`, `package/`, or `world/` when disambiguating visibility across boundaries:

- **`local/`**: visible only within the current module and its nested submodules.
- **`package/`**: unions rows across all modules in the current package (available after Step 2 resolution).
- **`world/`**: unions exported facts across the entire dependency graph at final link (Step 4).

Unqualified `meta table` names default to `package/`. A `scoped` rule, `scoped meta insert`, or `scoped fact` stays inactive until a module opts in with `use meta`.

# Compilation pipeline and built-in tables

In real packages, two modules such as `users` and `orders` often reference each other. Rather than requiring manual header-stub files, Cinch separates header discovery from body checking across four deterministic steps, grouping intra-package import cycles into **strongly connected components (SCCs)** and hashing each cycle canonically (`scc_hash`):

| Step | Scope | What runs | Key tables populated / frozen |
| --- | --- | --- | --- |
| **1. Parse** | Parallel per module | Lex/parse syntax, desugar `deriving`/`extend`/lint attributes, validate `meta/attr` targets, run Step-1 rules (`#[when(...)]`). | `meta/modules`, `meta/attrs`, `meta/target`, `Table Closed (Attached a)` |
| **2a. Resolve** | Package-wide | Group import cycles into module SCCs and freeze source declarations so `none?` checks are safe. | Frozen `meta/source-types`, `meta/source-instances`, `meta/source-functions`; seeds `meta/types` and `meta/functions` |
| **2b. Derive** | Package-wide | Run stratified fixed-point `meta insert` and `meta rule` strata, lower converged `Table` bindings and precomputed lookup indexes into static constants, lower `query` definitions, check unhandled derives, and seal `package`-scoped `open data`. | `compiler/TypeDecl`, `compiler/InstanceDecl`, `compiler/ValueDecl`, `compiler/OpenVariant` (and `meta/tables/*-decls`) |
| **3. Check & Core** | Parallel per module/SCC | Check source and generated bodies, lower to Core, apply package wrappers, and emit `.cpk` v1 (`CINCHPK1`) interfaces plus `.o` objects. | `meta/calls`, `meta/fn-effects`, `meta/lemmas`, plus demand-driven `meta/core-*` (CFG/SSA/dominance) and `meta/elab-info` (editor goals) |
| **4. `world` Link** | Whole program | Union exported facts/variants across dependencies, check instance coherence, seal `world` `open data`, apply `world` wrappers, and link. | Reads `world/*`; writes `compiler/Artifact`, `compiler/OptHint`, `compiler/WrapFn` |

Surface metadata tables such as `meta/modules` and `meta/calls` follow semantic versioning stability, while low-level Core IR and editor tables (`meta/core-*`, `meta/elab-info`) follow the compiler's internal core schema version.

## Writable `compiler/*` sinks

Build compiler extensions by inserting rows into these built-in sinks (via `meta/tables` open bindings with `meta insert`, or `compiler/*` inside `meta rule`), using helpers from [`meta/compiler`](../library/meta/compiler.md) (such as `diag/warning` and `decl/in`) so you rarely construct full records by hand:

| Sink (`compiler/*` / `meta/tables`) | Row payload | Step consumed |
| --- | --- | --- |
| `compiler/TypeDecl` (`type-decls`) | `{ module, decl: TypeDeclAst, origin: Span }` | Step 2b (acyclic) |
| `compiler/InstanceDecl` (`instance-decls`) | `{ module, decl: InstanceDeclAst, origin: Span }` | Step 2b |
| `compiler/ValueDecl` (`value-decls`) | `{ module, decl: ValueDeclAst, origin: Span }` | Step 2b |
| `compiler/HideSymbol` (`hide-symbols`) | `{ in_module, symbol, reason, span }`; `symbol` is qualified (`'Helper/secret-api`) and hides exactly that declaration | Step 2b / LSP completion |
| `compiler/DeriveRequest` (`derive-requests`, read-only in Step 2b) | `{ target, signature, options, target_module, span }` | Step 1 -> 2b |
| `compiler/Diagnostic` (`diagnostics`) | `{ severity, code, span, message, notes, code_flow, suggest_edit, target }` | Step 1 to 4 / SARIF / `cinch fix` |
| `compiler/AllowLint` (`allow-lints`) | `{ target: LintTarget, code, reason, span }` | Step 1 to 4 |
| `compiler/DenyLint` (`deny-lints`) | `{ target: LintTarget, code, span }` | Step 1 to 4 |
| `compiler/OpenVariant` (`open-variants`) | `{ open_type, ctor_name, arg_types, owner_module, span }` | Step 2b / Step 4 |
| `compiler/Test` (`tests`) | `{ name, fn_symbol, kind, tags, timeout_ms, span }` | `cinch test` |
| `compiler/Artifact` (`artifacts`) | `{ rel_path, content: Bytes, format, span }` | Step 4 (`build/artifacts/...`) |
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
| `quote-type`, `quote-instance`, `quote-value` | Typed declaration templates (`TypeDeclAst`, `InstanceDeclAst`, `ValueDeclAst`) for `compiler/*Decl` (`meta/tables/*-decls`) sinks. |
| `quote-decls`, `[| ... |]` | Multi-declaration block (`List DeclAst`) and typed expression quotation (`ExprAst` / `Code a`). |
| `$(expr)` | Splices a single expression, type, or identifier. |
| `quoteRef sym` | Code referring to the declaration the qualified symbol `sym` names (`quoteRef 'app/commands/greet`), bound by its identity rather than by the imports where the code lands. The declaration must be visible there as an import would make it (exported from its module, or in that module), and `compiler/HideSymbol` still applies. A spliced `Symbol` itself (`$(sym)`) is a symbol constant. |
| `$(#constraints cs)`, `$(#alts as)`, `$(#fields fs)`, `$(#stmts ss)` | Splices lists of constraints, `case` arms, record fields, or `do` statements. |

**Lexical hygiene and provenance.** Free names inside a quotation always resolve in the macro's defining module (`GlobalScope`), and local bindings rename apart from caller identifiers automatically so generated code never captures user variables. Every generated AST node also carries a `DerivationTrace` (`ExpSite`) linking the rule back to the target declaration:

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

Hand-written deriving logic in compilers often guesses overly strict type constraints on recursive or mutually recursive types. In Cinch a `deriving (Sig)` clause adds a `compiler/DeriveRequest` row (`meta/tables/derive-requests`), and a deriver is an ordinary rule over those rows. The base module [`meta/derive`](../library/meta/derive.md) provides the queries a deriver asks: `fields-of` and `ctors-of` read a type's fields and constructors, `source-instance` finds a hand-written instance (so the deriver can skip the type), `has-instance` asks whether any instance exists, and `derived-constraints` gives the instance context.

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
| `Around` | Behavioral middleware delegating to the wrapped function. | Must preserve exact signature, `[E]` row, `%1` linearity, totality, and refinements (`E-META-WRAP-VERIFIED` on `machine` / `#[rewrite]` targets without `#[allow-wrap]`). |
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

Metaprogramming rules run inside a pure sandbox with no ambient filesystem, network, clock, or random I/O; emitted files from `compiler/Artifact` (`meta/tables/artifacts`) stay confined under `build/artifacts/`. Packages must grant write permissions explicitly per plugin module inside `.cinchpkg`:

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

For static JSON fixtures relative to a module, `table/from-json "data.json"` loads a JSON array at compile time into a `Table Closed a` binding that requires no runtime parsing or initialization. When a compile-time rule needs external tool output or database schemas, `snapshot` invokes an external source, populates a `meta table`, and pins its content digest in the build's lockfile snapshot receipt:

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

A helper or a local binding can carry an existence test. The compiler follows that test to its use. For example, `if present rows then [] else [1]` observes absence when `present` returns `any? rows`. The false arm contributes the row. Double negation of existence is increasing. If both arms may contribute different rows, the compiler requires the observed relation to finish first.

A compile-time rule cannot check that a table is empty and insert into that same table in one cycle, because adding the row immediately invalidates the `none?` condition that triggered it. Positive edges may cycle inside one stratum, while any negative or aggregate edge across a compile-time cycle fails with `E-META-STRATIFY` (and `compiler/TypeDecl` cannot cycle with type-introspection tables, `E-META-GEN-CYCLE`):

<!-- cinch:reject contains="E-META-STRATIFY" -->
```cinch
import data/query as query
import data/table (Open, Table, open)

flag: Table Open Bool
flag = open

meta insert flag $ do
  query/guard (query/none? flag)
  pure True

main: Int
main = 0
```

The engine interns symbols deterministically, hashes index keys with portable 64-bit FNV-1a, and sorts emitted rows canonically, so identical inputs always yield bit-identical `.cpk` interfaces and `.o` objects.

## CLI tools, editor feedback, and diagnostics

| Command | Purpose |
| --- | --- |
| `cinch meta schema [--json]` | Prints schemas, keys, and indices for all active `Table`, `TotalTable`, `meta/*`, `compiler/*`, and user tables. |
| `cinch meta query '<do-expr>' [--format table\|json\|csv]` | Runs an ad-hoc read-only query against cached `.cpk` tables. |
| `cinch meta inspect <scope/Table> [--filter key=val]` | Prints converged table or lattice rows in canonical order. |
| `cinch meta explain <Table> <key-or-row>` | Prints the full `DerivationTrace` proof tree (including `compiler/WrapFn` stacks). |
| `cinch meta graph [--strata] [--dot]` | Prints the table-dependency graph and SCC strata. |
| `cinch meta stats [--explain-plan <rule>]` | Reports stratum iterations, row counts, join plans, and timing. |
| `cinch meta diff <git-ref>..<git-ref>` | Computes a semantic diff of converged tables, diagnostics, and wrappers across commits. |
| `cinch lsp` | Serves live table hovers (converged row counts, `meta insert` counts, `Indexed by` keys, sample rows), table CodeLenses, and `[indexed]` inlay badges (`indexedTableLookup` in `meta/elab-info`) on indexed table lookups ([Chapter 27](27-language-server.md)). |
| `cinch check --format sarif` | Emits SARIF 2.1.0 JSON with `codeFlows` paths from `compiler/Diagnostic`. |
| `cinch fix [--strict]` | Applies compiler-verified `suggest_edit` quick-fixes cleanly. |
| `cinch test` | Runs `#[test]`, `#[property]`, deriver-emitted tests, and inline `meta test` blocks with `MockReplace`. |
| `cinch build --preserve-wrap-hooks` | Keeps exported functions hookable across `.o` boundaries for `world` `WrapFn` wrappers. |

| Code | Condition |
| --- | --- |
| `E-QUERY-CONVERGENCE` | A runtime solve or trace exhausted its iteration budget. A finite chain can exceed this budget too. |
| `E-QUERY-STRATIFY` | Negative or aggregate barrier (`none?`, `one`, `table/member`, `not (any? ...)`, `count`, `group-by`, `sort-by`, `query/to-list`, `query/to-set`) inside a recursive `query` SCC. |
| `E-META-STRATIFY` | Negative or aggregate edge inside a compile-time `Table Open` / `meta insert` / `meta rule` dependency cycle. |
| `E-META-FUEL` | A compile-time expression exhausted its evaluation budget. Inspect the reported operation and source location for deep or unbounded recursion. The compiler discards the incomplete solve. |
| `E-META-CONVERGENCE` | A compile-time table stratum or recursive query still changed in round 128. Check the named tables for an unbounded rule or a chain that exceeds the round limit. |
| `E-META-TARGET` | `meta insert` target is a dynamic expression rather than a static top-level `Table Open a` or `Table Equiv (a, a)` binding. |
| `E-META-CONFLICT` | Conflicting unequal rows on the same key in `table/open-keyed`, `#[check-conflicts]` key collision, coherent `Const` collision, or duplicate `exclusive` wrapper. |
| `E-TABLE-INCOMPLETE` | `table/close-total` omits one or more inhabitants of `Finite k`. |
| `E-TABLE-KEY-CONFLICT` | `table/close-total` receives conflicting unequal rows for the same inhabitant of `Finite k`. |
| `E-META-ORPHAN` | `compiler/InstanceDecl` violates the orphan rule (neither type nor signature owned). |
| `E-META-UNHANDLED-DERIVE` | `compiler/DeriveRequest` left unhandled after Step 2b fixed point. |
| `E-META-HIDDEN-SYMBOL` | Reference to a symbol hidden via `compiler/HideSymbol`. |
| `E-META-HIDE-UNQUALIFIED` | A `compiler/HideSymbol` row names a bare `'name`; write the qualified symbol `'module/name`. |
| `E-META-CAPABILITY` | Rule writes to a `compiler/*` sink not listed in `.cinchpkg` `meta_plugins`. |
| `E-META-GEN-CYCLE` | `compiler/TypeDecl` depends cyclically on type introspection tables. |
| `E-META-NONCONVERGENT` | Fixed point exceeded `#[meta-limit]` iterations or row bounds without widening. |
| `W-META-CARTESIAN` | Query joins two tables with no shared variable (silence with `#[allow(meta-cartesian)]`). |
| `E-META-WRAP-FORBIDDEN` | Wrapper targets a forbidden compiler intrinsic or `#[no-instrument]` function. |
| `E-META-WRAP-VERIFIED` | `Around` wrapper targets a `machine` or `#[rewrite]` lemma without `#[allow-wrap]`. |
| `E-META-WRAP-TYPE` | `Around` wrapper changes the target's type, `[E]` row, `%1` linearity, or totality, or a wrapper's first parameter cannot hold the row's `static_meta` (it must be `MetaDyn`, or `Symbol` for a `reflect/Symbol`). |
| `E-META-MOCK-IN-PROD` | `MockReplace` wrapper remains active during a non-test `cinch build`. |
| `W-META-WRAP-INLINED` | Cross-module inlining bypassed a `world` linker hook (rebuild dependency with `--preserve-wrap-hooks`). |

For a guided walkthrough, see the [compile-time rules, queries, and macros tutorial](../learn/18-staging-and-macros.md).
