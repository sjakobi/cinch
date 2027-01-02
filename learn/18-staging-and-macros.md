# 18. Compile-time rules, queries, and macros

Cinch uses the same table types, `do` comprehensions and recursive `query` functions for runtime lookups and compile-time rules. You can use them to collect HTTP status codes from several modules, follow cycles in a dependency graph or check an architectural rule over tagged declarations.

Prerequisites: [modules](08-modules.md) for imports and package boundaries, [signatures and instances](09-signatures-and-instances.md) for typeclasses, and [handlers and sequencing](11-handlers-and-sequencing.md) for `do` blocks. The full specification is in [relational metaprogramming, Datalog, and wrapping](../reference/14-staging-and-macros.md).

# Phantom-moded tables and indexed lookups (`data/table`)

In Cinch, a table schema is an ordinary `data` record, and a table is a value of type `Table Open a`, `Table Closed a`, `Table Equiv (a, a)`, or `TotalTable k a` from [`data/table`](../library/data/table.md). The uninhabited phantom types `Open`, `Closed`, and `Equiv` track write authority through `WritableTable mode`:

- `Table Open a` (`open`, `open-keyed .field`) is an extensible compile-time collector table. Any module with the table in scope can contribute rows at compile time using `meta insert`.
- `Table Equiv (a, a)` (`open-equiv`, `equiv-from-pairs`) is an equivalence relation maintained in `O(N * alpha(N))` time, storing one canonical `(element, rep)` row per distinct element instead of `O(N^2)` transitive-closure pairs.
- `Table Closed a` (`close`, `from-list`, `from-json`) is a sealed, read-only table. Trying to `meta insert` into a `Table Closed a` is a compile-time type error because `Closed` has no `WritableTable` instance.

Compile-time tables settle during compilation and require no startup initialization at runtime. For eligible scalar and composite keys, the compiler also builds precomputed `O(1)` lookup indexes automatically. Each lookup still checks key equality on candidate rows, so distinct keys with colliding hashes never alias.

<!-- cinch:run exit=0 -->
```cinch
import data/query as query
import data/table (Closed, Open, Table, close, from-list, open-keyed)

data MimeEntry = {
  ext: String,
  media: String,
  compressible: Bool,
} deriving (Eq)

data StatusInfo = {
  code: Int,
  reason: String,
} deriving (Eq)

-- Open collector table keyed uniquely by `.ext`
mimes: Table Open MimeEntry
mimes = open-keyed (.ext)

meta insert mimes
  [ MimeEntry { ext = "html", media = "text/html", compressible = True }
  , MimeEntry { ext = "json", media = "application/json", compressible = True }
  , MimeEntry { ext = "png", media = "image/png", compressible = False }
  ]

meta insert mimes
  [ MimeEntry { ext = "wasm", media = "application/wasm", compressible = True } ]

-- Sealed view derived from `mimes`
text-mimes: Table Closed MimeEntry
text-mimes = close $ do
  m <- query/by (.compressible) True mimes
  pure m

-- Sealed table constructed directly from a list
statuses: Table Closed StatusInfo
statuses = from-list
  [ StatusInfo { code = 200, reason = "OK" }
  , StatusInfo { code = 404, reason = "Not Found" }
  ]

-- A compatible static index lets the compiler find the first matching row
-- and return its media type without building a list of matches.
media-for-ext: String -> Option String
media-for-ext k = query/one $ do
  m <- query/by (.ext) k mimes
  pure m.media

reason-for-code: Int -> Option String
reason-for-code c = query/one $ do
  s <- query/by (.code) c statuses
  pure s.reason

main: Int
main =
  if media-for-ext "wasm" == Some "application/wasm"
     && media-for-ext "unknown" == None
     && reason-for-code 404 == Some "Not Found"
     && query/count text-mimes == 3
  then 0
  else 1
```

Because `Closed` is enforced by the type system, sealed tables cannot be mutated by downstream `meta insert` statements:

<!-- cinch:reject contains="Closed" -->
```cinch
import data/table (Closed, Table, from-list)

sealed: Table Closed Int
sealed = from-list [1, 2, 3]

meta insert sealed [4]

main: Int
main = 0
```

Under Datalog set semantics, inserting the *exact same* row twice into an `open-keyed` table is idempotent, while inserting two unequal rows for the same key fails compilation with `E-META-CONFLICT`:

<!-- cinch:reject contains="E-META-CONFLICT" -->
```cinch
import data/table (Open, Table, open-keyed)

data Mime = {
  ext: String,
  media: String,
} deriving (Eq)

mimes: Table Open Mime
mimes = open-keyed (.ext)

meta insert mimes [Mime { ext = "json", media = "application/json" }]
meta insert mimes [Mime { ext = "json", media = "text/json" }]

main: Int
main = 0
```

## Exhaustive total tables (`TotalTable` and `deriving (Finite)`)

Open-ended keys like `String` require `Option` on lookup because a key might not exist. When a table is keyed over a finite enum, sum, tuple, or record implementing [`Finite`](../library/data/finite.md) (including types with `deriving (Eq, Finite)` via [`meta/derive/finite`](../library/meta/derive/finite.md)), sealing it with `close-total` checks at compile time that every inhabitant of `k` appears exactly once. `lookup-total` then returns `a` directly in `O(1)` time without `Option`:

<!-- cinch:run exit=0 -->
```cinch
import data/finite (Finite)
import data/table (Open, Table, TotalTable, close-total, lookup-total, open)

data Role
  | Guest
  | Member
  | Admin
  deriving (Eq, Finite)

data RolePolicy = {
  role: Role,
  quota: Int,
} deriving (Eq)

raw-policies: Table Open RolePolicy
raw-policies = open

meta insert raw-policies
  [ RolePolicy { role = Admin, quota = 100 }
  , RolePolicy { role = Guest, quota = 5 }
  , RolePolicy { role = Member, quota = 25 }
  ]

role-policies: TotalTable Role RolePolicy
role-policies = close-total (.role) raw-policies

main: Int
main =
  if (lookup-total Admin role-policies).quota == 100
     && (lookup-total Member role-policies).quota == 25
  then 0
  else 1
```

Forgetting a key in a `TotalTable` fails compilation with `E-TABLE-INCOMPLETE` (and conflicting rows for the same finite key fail with `E-TABLE-KEY-CONFLICT`):

<!-- cinch:reject contains="E-TABLE-INCOMPLETE" -->
```cinch
import data/finite (Finite)
import data/table (Open, Table, TotalTable, close-total, lookup-total, open)

data Phase | Parse | Check | Emit deriving (Eq, Finite)

data Budget = { phase: Phase, ms: Int } deriving (Eq)

raw-budgets: Table Open Budget
raw-budgets = open

meta insert raw-budgets
  [ Budget { phase = Parse, ms = 10 }
  , Budget { phase = Check, ms = 40 }
  ]

budgets: TotalTable Phase Budget
budgets = close-total (.phase) raw-budgets

main: Int
main = (lookup-total Parse budgets).ms
```

## Equivalence relations (`Table Equiv`)

Computing symmetric, transitive equivalence classes with naive Datalog rules materializes `O(N^2)` pairs per connected component. Declaring `open-equiv` (or building `equiv-from-pairs` at runtime) maintains equivalence classes in `O(N * alpha(N))` time, storing one canonical `(element, rep)` row per seen value so `equiv-rep` and `same-equiv?` use precomputed `O(1)` lookups on converged tables:

<!-- cinch:run exit=0 -->
```cinch
import data/table (Equiv, Table, equiv-from-pairs, equiv-rep, open-equiv, same-equiv?, size)

aliases: Table Equiv (String, String)
aliases = open-equiv

meta insert aliases
  [ ("u64", "uint64")
  , ("uint64", "Word64")
  , ("Word64", "size_t")
  , ("i32", "int32")
  ]

main: Int
main =
  let rt = equiv-from-pairs [(1, 2), (2, 3), (10, 20)]
  in if size aliases == 6
        && equiv-rep "size_t" aliases == "u64"
        && same-equiv? "Word64" "uint64" aliases
        && not (same-equiv? "u64" "i32" aliases)
        && equiv-rep "unseen" aliases == "unseen"
        && same-equiv? 1 3 rt
     then 0
     else 1
```

# Relational comprehensions (`data/query`)

Queries in [`data/query`](../library/data/query.md) are ordinary `do` blocks whose expected type is `Query a`:

- `x <- src` draws rows from any `IntoQuery` source (`Table mode`, `TotalTable k`, `Query`, `List`, `Set`, or `Option`), and `x <- query/each row.items` unnests any `Foldable` field (`Array`, `List`, `Set`, `Option`, `Table`).
- `r <- query/by (.field) key src` selects rows by equality. Two direct fields, as in `query/by (\r -> (r.method, r.path)) (m, p) src`, can use a precomputed two-column index automatically when the table and field types are statically known.
- `query/guard cond` filters rows where it appears. In a first-result query, a guard can discard the first match and let a later one through.
- `q1 <> q2` (from `algebra/semigroup`) or `query/union q1 q2` combines branches.
- `any?`, `none?`, `count`, `one`, `min`, `max`, `fold`, `group-by`, `sort-by`, `to-list`, and `to-set` test, summarize, or materialize results according to the operator. `one` observes the first row in source order. A direct `one (by (.field) key table)` or a single generator followed by a field projection can return the matching value without building an intermediate list.

<!-- cinch:run exit=0 -->
```cinch
import algebra/semigroup ((<>))
import data/query as query
import data/table (Closed, Table, from-list)

data Endpoint = {
  method: String,
  path: String,
  auth: Bool,
  tags: List String,
} deriving (Eq)

endpoints: Table Closed Endpoint
endpoints = from-list
  [ Endpoint { method = "GET", path = "/health", auth = False, tags = ["ops"] }
  , Endpoint { method = "GET", path = "/users", auth = True, tags = ["api", "read"] }
  , Endpoint { method = "POST", path = "/users", auth = True, tags = ["api", "write"] }
  ]

-- Indexed composite lookup on `(.method, .path)`, fused with `query/one`
route-requires-auth: String -> String -> Option Bool
route-requires-auth m p = query/one $ do
  ep <- query/by (\r -> (r.method, r.path)) (m, p) endpoints
  pure ep.auth

authed-tags: query/Query String
authed-tags = do
  ep <- query/by (.auth) True endpoints
  tag <- query/each ep.tags
  pure tag

public-or-post-paths: query/Query String
public-or-post-paths =
  (do
    ep <- query/by (.auth) False endpoints
    pure ep.path)
  <> (do
    ep <- query/by (.method) "POST" endpoints
    pure ep.path)

main: Int
main =
  let sorted-tags = query/sort-by (\t -> t) authed-tags
      by-method = query/group-by (.method) endpoints
      has-health = query/any? (query/by (.path) "/health" endpoints)
      no-admin = query/none? (query/by (.path) "/admin" endpoints)
  in if sorted-tags == ["api", "read", "write"]
        && route-requires-auth "POST" "/users" == Some True
        && route-requires-auth "DELETE" "/users" == None
        && query/count public-or-post-paths == 2
        && query/count by-method == 2
        && has-health
        && no-admin
     then 0
     else 1
```

<a id="accumulate-facts-across-callers-with-meta-lattice"></a>
# Recursive fixed-point `query` functions

Joining a table once only follows a single hop. When data forms a graph—such as module dependencies, call chains, or workflow transitions—cycles would make a naive recursive function loop forever.

Prefixing a function with **`query`** (either at the top level or locally inside `where`) tells Cinch to evaluate it as a **tabulated least fixed point** using semi-naive delta iteration. Parameterized `query` functions apply **Magic-Set demand seeding**: calling `reachable 1` explores only the subgraph reachable from `1`, ignoring disconnected cycles, and the exact same `query` function can run both inside `meta insert` at compile time and inside `main` at runtime:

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

-- Cycle 1 -> 2 -> 3 -> 1 with branch 3 -> 4, plus disconnected cycle 10 <-> 11
meta insert edges
  [ Edge { src = 1, dst = 2 }
  , Edge { src = 2, dst = 3 }
  , Edge { src = 3, dst = 1 }
  , Edge { src = 3, dst = 4 }
  , Edge { src = 10, dst = 11 }
  , Edge { src = 11, dst = 10 }
  ]

query reachable: Int -> query/Query Int
reachable start =
  pure start <> do
    e <- query/by (.src) start edges
    reachable e.dst

-- Evaluate `reachable 1` at compile time into a static table
entry-reachable: Table Open Int
entry-reachable = open

meta insert entry-reachable (reachable 1)

-- Stratified negation: runs in a higher stratum after `reachable 1` converges
unreachable-from-one: List Int -> query/Query Int
unreachable-from-one candidates = do
  n <- candidates
  query/guard (query/none? $ do
    r <- reachable 1
    query/guard (r == n)
    pure r)
  pure n

main: Int
main =
  let runtime-nodes = query/sort-by (\n -> n) (reachable 1)
      static-nodes = query/sort-by (\n -> n) entry-reachable
      missed = query/sort-by (\n -> n) (unreachable-from-one [1, 2, 4, 10])
  in if runtime-nodes == [1, 2, 3, 4]
        && static-nodes == [1, 2, 3, 4]
        && missed == [10]
     then 0
     else 1
```

## Stratification and monotone semilattice summaries

To guarantee a unique, order-independent fixed point, Cinch groups `query` functions and `Table Open` rules into dependency layers (**stratification**):

- **Positive operations** (`<-`, `by`, `each`, `<>`, `any?`, `min`, `max`, `fold`) only grow monotonically and may participate freely in recursive cycles.
- **Negative and aggregate barriers** (`none?`, `one`, `count`, `group-by`, `sort-by`) wait until their input stratum settles. If a `query` negates itself in a cycle, Cinch rejects it at compile time with `E-QUERY-STRATIFY`:

<!-- cinch:reject contains="E-QUERY-STRATIFY" -->
```cinch
import data/query as query

query paradox: Int -> query/Query Int
paradox x = do
  query/guard (query/none? (paradox x))
  pure x

main: Int
main = 0
```

When a recursive query needs a best value or abstract summary per key—such as shortest paths across a cyclic weighted graph, longest DAG paths, or `Algebra.Semilattice` taint sets—wrap its body in **`query/min`**, **`query/max`**, or **`query/fold`**. Instead of accumulating unbounded path lists, the solver maintains **one monotone cell per key** in place until every distance stabilizes:

<!-- cinch:run exit=0 -->
```cinch
import algebra/semigroup ((<>))
import data/query as query
import data/table (Open, Table, open)

data WeightedEdge = {
  src: Int,
  dst: Int,
  cost: Int,
} deriving (Eq)

roads: Table Open WeightedEdge
roads = open

-- Positive-weight cycle 1 -> 2 (5) -> 3 (4) -> 1 (1), slow direct 1 -> 3 (20), and 3 -> 4 (2)
meta insert roads
  [ WeightedEdge { src = 1, dst = 2, cost = 5 }
  , WeightedEdge { src = 2, dst = 3, cost = 4 }
  , WeightedEdge { src = 3, dst = 1, cost = 1 }
  , WeightedEdge { src = 1, dst = 3, cost = 20 }
  , WeightedEdge { src = 3, dst = 4, cost = 2 }
  ]

query shortest-from-one: Int -> Option Int
shortest-from-one target =
  query/min $
    (if target == 1 then pure 0 else query/empty) <> do
      e <- query/by (.dst) target roads
      d <- shortest-from-one e.src
      pure (d + e.cost)

main: Int
main =
  if shortest-from-one 1 == Some 0
     && shortest-from-one 3 == Some 9
     && shortest-from-one 4 == Some 11
     && shortest-from-one 99 == None
  then 0
  else 1
```

## Explaining derivations (`query/labeled` and `query/explain`)

When a recursive `query` derives an unexpected fact, you can reconstruct its minimal breadth-first proof tree at zero cost to ordinary queries. `Query a` keeps row lists eager while deferring provenance inside lazy thunks; tagging rule branches with **`query/labeled`** and calling **`query/explain`**, **`query/trace-steps`**, or **`query/explain-all`** returns a topologically ordered `ProofTrace a` of `ProofStep a` records (`{ id, fact, rule, depth, premise-ids, premises }`):

<!-- cinch:run exit=0 -->
```cinch
import algebra/semigroup ((<>))
import data/list as list
import data/query as query
import data/table (Open, Table, open)

data Edge = { src: Int, dst: Int } deriving (Eq)

edges: Table Open Edge
edges = open

-- 2-hop path 1 -> 2 -> 4, slower 3-hop path 1 -> 5 -> 6 -> 4, and cycle edge 4 -> 1
meta insert edges
  [ Edge { src = 1, dst = 2 }
  , Edge { src = 2, dst = 4 }
  , Edge { src = 1, dst = 5 }
  , Edge { src = 5, dst = 6 }
  , Edge { src = 6, dst = 4 }
  , Edge { src = 4, dst = 1 }
  ]

query reach-pairs: query/Query (Int, Int)
reach-pairs =
  query/labeled "direct-edge" (do
    e <- edges
    pure (e.src, e.dst))
  <> query/labeled "trans-step" (do
    (u, mid) <- reach-pairs
    e <- query/by (.src) mid edges
    pure (u, e.dst))

main: Int
main =
  case query/explain (1, 4) reach-pairs of
    None -> 1
    Some tr ->
      if tr.goal == (1, 4)
         && tr.rule == "trans-step"
         && tr.depth == 1
         && list/length-nat tr.steps == 2
         && query/explain (99, 100) reach-pairs == None
      then 0
      else 1
```

<a id="define-a-macro-and-use-it"></a>
<a id="query-declarations-and-enforce-rules-with-meta"></a>
# Typed attributes (`meta/attr`) and compiler rules (`meta/tables`)

Compile-time metaprogramming uses the exact same `Table` and `Query` vocabulary:

1. An attribute from [`meta/attr`](../library/meta/attr.md) is an exported `Table Closed (Attached a)` binding created with `attr [OnFunction]` or `attr-defaults defaults [OnType]` (`AttrTarget`: `OnFunction`, `OnType`, `OnField`, `OnConstructor`, `OnModule`, `OnInstance`). At `#[...]` sites, the attribute resolves through normal Cinch module imports, validates its target kind, typechecks its payload as a Cinch value, and records an `Attached a` row (`{ target, module, span, member, value }`). Because the table is `Closed`, no external module can forge attribute attachments with `meta insert`.
2. [`meta/tables`](../library/meta/tables.md) exposes read-only `Table Closed` reflection tables (`modules`, `types`, `fields`, `ctors`, `functions`, `calls`, `derive-requests`), writable `Table Open` sinks (`diagnostics`, `type-decls`, `instance-decls`, `value-decls`, `tests`, `artifacts`), and the referential-integrity query `foreign-key`.

Here we declare two typed attributes (`route` and `require-auth`) and write a `meta insert` rule into `meta/tables/diagnostics` that fails `cinch check` whenever an `/admin` endpoint forgets `#[require-auth]`:

<!-- cinch:reject contains="admin route must carry #[require-auth]" -->
```cinch
import data/query as query
import data/table (Closed, Table)
import meta/attr (Attached, OnFunction, attr)
import meta/tables (diagnostics)

route: Table Closed (Attached (String, String))
route = attr [OnFunction]

require-auth: Table Closed (Attached Unit)
require-auth = attr [OnFunction]

meta insert diagnostics $ do
  r <- route
  case r.value of
    (_, path) -> do
      query/guard (path == "/admin")
      query/guard (query/none? (query/by (.target) r.target require-auth))
      pure (CompilerDiagnostic {
        severity = 'Error,
        code = "unauthed-admin",
        span = r.span,
        message = "admin route must carry #[require-auth]",
        notes = [],
        code_flow = [],
        suggest_edit = None,
        target = Some r.target,
      })

#[require-auth]
#[route("GET", "/profile")]
get-profile: Int -> Int
get-profile id = id

#[route("POST", "/admin")]
reset-cluster: Int -> Int
reset-cluster _ = 0

main: Int
main = 0
```

Attaching a typed attribute to the wrong declaration kind or passing the wrong payload type also fails immediately:

<!-- cinch:reject contains="OnFunction" -->
```cinch
import data/table (Closed, Table)
import meta/attr (Attached, OnFunction, attr)

audit: Table Closed (Attached Unit)
audit = attr [OnFunction]

#[audit]
data UserRecord = { id: Int }

main: Int
main = 0
```

And record-valued attributes defined with `attr-defaults` let callers override only the fields they care about (`#[json-cfg(flatten = True)]` desugars to `{ ..defaults, flatten = True }`, while bare `#[json-cfg]` supplies `defaults`):

<!-- cinch:run exit=0 -->
```cinch
import data/query as query
import data/table (Closed, Table)
import meta/attr (Attached, OnType, attr-defaults)

data JsonOpts = {
  rename: String,
  flatten: Bool,
} deriving (Eq)

defaults: JsonOpts
defaults = JsonOpts { rename = "camel", flatten = False }

json-cfg: Table Closed (Attached JsonOpts)
json-cfg = attr-defaults defaults [OnType]

#[json-cfg(flatten = True)]
data Envelope = { body: String }

#[json-cfg]
data Health = { ok: Bool }

main: Int
main =
  let flat-count = query/count $ do
        c <- json-cfg
        query/guard (c.value.flatten && c.value.rename == "camel")
        pure c.target
  in if query/count json-cfg == 2 && flat-count == 1 then 0 else 1
```

## Foreign-key checks and causal diagnostic traces

Cross-table checks, such as verifying that every registered order or permission references a declared parent key, take a single line with `meta/tables/foreign-key`. When a `meta insert diagnostics` rule reads rows derived through multi-hop `Table Open` strata (such as taint or call reachability), the compiler attaches multi-span causal `derivation step` notes showing each hop from source to sink:

<!-- cinch:reject contains="E-FK-USER" -->
```cinch
import data/reflect (Span)
import data/table (Closed, Open, Table, open)
import meta/attr (Attached, OnFunction, attr)
import meta/tables (diagnostics, foreign-key)

decl-user: Table Closed (Attached Int)
decl-user = attr [OnFunction]

decl-order: Table Closed (Attached (Int, Int))
decl-order = attr [OnFunction]

data UserRow = { id: Int, span: Span } deriving (Eq)
data OrderRow = { order-id: Int, user-id: Int, span: Span } deriving (Eq)

users: Table Open UserRow
users = open

orders: Table Open OrderRow
orders = open

meta insert users $ do
  u <- decl-user
  pure (UserRow { id = u.value, span = u.span })

meta insert orders $ do
  o <- decl-order
  case o.value of
    (oid, uid) -> pure (OrderRow { order-id = oid, user-id = uid, span = o.span })

meta insert diagnostics (foreign-key "E-FK-USER" (.span) orders (.user-id) users (.id))

#[decl-user(1)]
#[decl-order(101, 1)]
valid-order: Int -> Int
valid-order x = x

#[decl-order(102, 999)]
dangling-order: Int -> Int
dangling-order x = x

main: Int
main = valid-order 1 + dangling-order 2
```

<a id="quote-typed-code-and-splice-it"></a>
<a id="generate-typed-declarations-with-quote-decls"></a>
# Generate typed declarations with quotations

When a compile-time rule needs to synthesize constants, functions, or typeclass instances, construct a typed declaration template (`quote-value`, `quote-instance`, `quote-type`, or `quote-decls`) and insert it into `compiler/ValueDecl` (or `meta/tables/value-decls`) using `decl/here` or `decl/in` from `meta/compiler`. Inside a template, `[| ... |]` quotes an expression and `$(...)` splices a computed expression into place:

<!-- cinch:run exit=0 -->
```cinch
import meta/compiler (decl)

meta rule emit-answer = do
  let offset = [| 21 |]
  insert compiler/ValueDecl (decl/here (quote-value
    answer: Int
    answer = $(offset) + 21))

main: Int
main = if answer == 42 then 0 else 1
```

Every generated declaration passes through the ordinary Cinch type, effect, and ownership checker after expansion. If a template splices the wrong type, the diagnostic points back to both the template and the splice site:

<!-- cinch:reject contains="type mismatch" -->
```cinch
import meta/compiler (decl)

meta rule emit-broken = do
  let bad-val = [| "not an int" |]
  insert compiler/ValueDecl (decl/here (quote-value
    broken: Int
    broken = $(bad-val)))

main: Int
main = 0
```

# Templates are hygienic

Generated code never accidentally captures local variables from the surrounding module, and free names inside a template resolve in the module where the template was written:

<!-- cinch:run exit=0 -->
```cinch
import meta/compiler (decl)

x: Int
x = 41

meta rule emit-hygienic = do
  let arg = [| x |]
  insert compiler/ValueDecl (decl/here (quote-value
    result: Int
    result = let x = 1 in x + $(arg)))

main: Int
main = if result == 42 then 0 else 1
```

Here `result` evaluates to `42`: the template's local `let x = 1` stays isolated from the spliced `arg` (`x = 41`).

Compile-time `meta insert` rules obey the same stratification discipline as `query` functions. If two `Table Open` tables depend on each other through `query/none?`, neither "empty" nor "non-empty" is consistent, and Cinch rejects the cycle with `E-META-STRATIFY`:

<!-- cinch:reject contains="E-META-STRATIFY" -->
```cinch
import data/query as query
import data/table (Open, Table, open)

left-tbl: Table Open Int
left-tbl = open

right-tbl: Table Open Int
right-tbl = open

meta insert left-tbl $ do
  x <- right-tbl
  pure x

meta insert right-tbl $ do
  query/guard (query/none? left-tbl)
  pure 1

main: Int
main = 0
```

# Compile-time input is a capability

Compile-time queries have no ambient access to the filesystem, network, clock, or random numbers, so builds stay deterministic and cacheable. External data enters only through explicit, content-hashed declarations:

- `table/from-json "fixtures.json"` loads a relative JSON array at compile time into a sealed `Table Closed a` binding (`Closed` so rules cannot mutate the snapshot rows).
- `snapshot` runs a declared external schema or configuration tool into a table and pins its content digest in the build lockfile receipt (`CINCH_STAGE_MODE=replay` verifies reproducible CI builds without invoking the external tool):

```cinch
import meta/compiler (decl)

meta table BuildConfig = { env_name: String, value_expr: ExprAst }

snapshot "config" (env = "CINCH_CONFIG_TOOL") into BuildConfig

meta rule emit-build-config = do
  cfg <- local/BuildConfig
  insert compiler/ValueDecl (decl/here (quote-value
    configured-flag: Bool
    configured-flag = $(cfg.value_expr)))
```

<a id="where-the-boundary-still-holds"></a>
# Extend variants with open data

Sometimes a plugin or subsystem needs to add constructors to a shared sum type without editing a central file. Declare the type with `open data` and a sealing scope (`package` or `world`), and contribute constructors from other modules with `extend`:

<!-- cinch:run exit=0 -->
```cinch
open data Command (scope = package)
  | Ping

extend Command
  | Status

describe: Command -> Int
describe cmd = case cmd of
  Ping -> 1
  Status -> 2

main: Int
main = if describe Status == 2 then 0 else 1
```

At the end of the package (for `scope = package`) or at final link time (for `scope = world`), the compiler seals the variant set so pattern matches like `describe` remain exhaustive.

<a id="cinch_stage_mode-selects-where-compile-time-input-comes-from"></a>
# Inspect tables and rules with cinch meta

Because compile-time rules populate structured tables rather than running opaque imperative scripts, you can inspect schemas, run ad-hoc queries, trace derivations, and diff converged outputs between commits from the CLI:

```sh
# List every table, column, and key constraint in scope
cinch meta schema --json

# Run an ad-hoc read-only query against the package's converged tables
cinch meta query 'do { f <- package/meta/functions; guard (f.name == "main"); pure f }' --format table

# Print converged rows or explain why a specific derived row exists
cinch meta inspect package/meta/functions
cinch meta explain entry-reachable 4

# View dependency strata and rule timings, or diff rule outputs across commits
cinch meta graph --strata && \
  cinch meta stats && \
  cinch meta diff HEAD~1..HEAD
```

In your editor, [`cinch lsp`](../reference/27-language-server.md) surfaces the same converged facts live. Hovering a `Table`, `TotalTable`, `Table Equiv`, or `meta/attr` binding shows its converged row count, `meta insert` site count, indexed lookup keys, and sample rows. Code lenses summarize `<N> converged row(s) · <M> meta insert site(s)` above table definitions, and indexed `query/by` lookups display inline `[indexed]` badges. The badge refers to expected directory access; the cost of hashing and comparing candidate rows depends on the key and data distribution.

# What the compiler enforces

- `WritableTable mode` enforces write authority statically across `Table Open a`, `Table Equiv (a, a)`, and `Table Closed a`. Only static `Open` and `Equiv` bindings accept `meta insert` (`E-META-TARGET` rejects dynamic target expressions), and converged top-level tables require no startup initialization and build precomputed single-column and two-column `O(1)` lookup indexes automatically.
- `TotalTable k a` (`close-total`) verifies at compile time that every inhabitant of `Finite k` is covered (`E-TABLE-INCOMPLETE`) without conflicting payloads (`E-TABLE-KEY-CONFLICT`), ordering rows densely so `lookup-total` runs in `O(1)` without `Option`.
- `attr` and `attr-defaults` in `meta/attr` return `Table Closed (Attached a)` bindings scoped through ordinary module imports, validating `AttrTarget` attachment sites and typechecking payloads before sealing against forgery.
- Tarjan SCC stratification orders `query` definitions and `meta insert` / `meta rule` dependencies so cycles through negation (`none?`), first-row selection (`one`) or aggregates (`count`, `group-by`, `sort-by`) fail with `E-QUERY-STRATIFY` or `E-META-STRATIFY`, and cyclic type generation fails with `E-META-GEN-CYCLE`. A compile-time stratum or recursive query that keeps growing through round 128 fails with `E-META-CONVERGENCE`.
- Code templates (`quote-value`, `quote-instance`, `quote-type`, `quote-decls`) enforce lexical hygiene, and every emitted declaration passes normal type, effect, and ownership checking with expansion provenance attached.
- Compile-time evaluation runs in a pure deterministic sandbox; external inputs enter only via `table/from-json` or `snapshot`, and package manifests control which `compiler/*` sinks a plugin module may write (`E-META-CAPABILITY`).

# Diagnostics you will meet

| You wrote | The compiler says |
| --- | --- |
| `meta insert` targeting a `Table Closed a` (such as `from-list` or `meta/attr`) | `no instance for WritableTable Closed` |
| `meta insert (if flag then t1 else t2) rows` | `E-META-TARGET` (`meta insert` requires a static `Table Open` or `Table Equiv` binding) |
| Two unequal rows with the same key in `table/open-keyed` | `E-META-CONFLICT` |
| `close-total` omitting an inhabitant of `Finite k` | `E-TABLE-INCOMPLETE` |
| `close-total` receiving two unequal rows for the same `Finite k` inhabitant | `E-TABLE-KEY-CONFLICT` |
| `#[my-attr(...)]` on a disallowed declaration kind or wrong payload type | disallowed `AttrTarget` or payload `type mismatch` |
| A recursive `query` or `meta insert` cycle through `none?`, `one`, `count`, `group-by`, or `sort-by` | `E-QUERY-STRATIFY` or `E-META-STRATIFY` |
| A compile-time table or recursive query is still growing after 128 rounds | `E-META-CONVERGENCE` |
| A quotation template that splices a mismatched type | `type mismatch` with template and expansion provenance |
| Writing a `compiler/*` sink without manifest permission | `E-META-CAPABILITY` |

# Exercises

**Exercise 1.** You want a lookup table of HTTP status codes that several modules populate at compile time, with indexed first-row lookups by numeric code at runtime and a compile-time error if two modules register different reason phrases for `404`. How should you declare, populate, and query the table?

<details><summary>Answer</summary>

Declare `statuses: Table Open Status = open-keyed (.code)` in a shared module, let modules contribute rows with `meta insert statuses [...]`, and look up codes at runtime with `query/one $ do { s <- query/by (.code) code statuses; pure s.reason }`. `open-keyed (.code)` rejects conflicting definitions for `404` with `E-META-CONFLICT`, and the converged table builds a precomputed `O(1)` lookup index on `.code`. A miss gives `None`. If the planner cannot prove that an index applies, the same expression scans the rows in order.

</details>

**Exercise 2.** You need shortest travel times from node `1` across a transit graph that contains cyclic loops with positive edge weights. Why should your recursive `query` use `query/min` rather than collecting all path lengths into a `Query Int` and sorting them afterward?

<details><summary>Answer</summary>

On a cyclic graph, there are infinitely many distinct walks of increasing cost, so collecting every walk length before summarizing would never terminate. Wrapping the recursive `query` body in `query/min` stores a single monotone distance cell per node and updates it only when a strictly shorter path is found, terminating as soon as every reachable node reaches its true shortest distance.

</details>

**Exercise 3.** Why does `meta/attr/attr` return `Table Closed (Attached a)` instead of `Table Open (Attached a)`?

<details><summary>Answer</summary>

Returning `Table Closed (Attached a)` guarantees that every row in the attribute table came from a real, target-checked, payload-typechecked `#[...]` annotation in source code; downstream modules can query the table freely at compile time or runtime, but the typechecker prevents `meta insert` from injecting forged attribute rows.

</details>

Next: [laws, rewrites, and performance](19-rewrites-and-performance.md).
