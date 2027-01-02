# Cinch-Syntax Datalog & Zero-Magic Relational Metaprogramming

This document records the design of Cinch's unified runtime and compile-time relational Datalog surface (`data/table`, `data/query`, `meta/attr`, `query` fixed-point functions, `meta insert`, and `.rodata` pre-indexed static tables), simplifying and generalizing [`relational-metaprogramming-proposal.md`](relational-metaprogramming-proposal.md).

---

## 1. Core Principles

1. **Ordinary Cinch types and functions instead of a separate DSL:**
   - Row schemas are ordinary `data` declarations (supporting `deriving`, `.field` getters/lenses, and normal helper functions).
   - Tables are ordinary values of type `Table Open a` or `Table Closed a` (`data/table`), using uninhabited phantom types `Open` and `Closed` to enforce write authority in the typechecker.
   - Queries are ordinary `do` comprehensions over `Query a` (`data/query`), ending in `pure`, combining branches with `<>` (`Algebra.Semigroup`), unnesting `Foldable` containers (`Table`, `List`, `Set`, `Option`, `Array`) via `each`, and probing indexed columns via `by .field key`.
2. **One language across runtime and `meta`:**
   - `query f: ... -> Query b` tabulates a recursive or relational function via semi-naive least fixed point at **both** runtime and compile time.
   - `meta insert <open-table> <rows>` is the sole top-level compile-time write statement, replacing `fact`, `meta rule`, and `meta lint`.
   - Typed attributes are ordinary `Table Closed (Attached a)` bindings constructed with `meta/attr/attr` or `meta/attr/attr-defaults`—eliminating `meta attr` grammar, the global `attr/*` pseudo-module, and manual `AttrArg` string parsing.
3. **Static table storage.** Representable converged tables can use immortal LLVM constants with precomputed CSR indexes. A static table can still participate in a query that allocates.

---

## 2. Surface Summary

| Concept | Cinch form |
| --- | --- |
| Fixed-point query (runtime & `meta`) | `query reachable: Table mode Edge -> Node -> Query Node` |
| Monotone summaries in recursive cycles | `query/min`, `query/max`, `query/fold` (`Algebra.Semilattice`), `query/fold-widen` |
| Open compile-time collector table | `routes: Table Open Route = table/open` (or `table/open-keyed .key`) |
| Sealed / runtime / snapshot table | `table/close`, `table/from-list`, `table/from-json` -> `Table Closed a` |
| Compile-time row contribution | `meta insert routes [Route { ... }]` or `meta insert routes $ do ...` |
| Typed module-scoped attribute | `route: Table Closed (Attached (Method, String)) = attr [OnFunction]` |
| Indexed probe & container unnest | `r <- routes \|> by .method Get`, `x <- each row.items` |

---

## 3. Algorithmic Engine & `.rodata` Binary Layout

- The self-hosted compiler builds a source scope before evaluating rules. It uses the resolver's import selection, renaming and re-export rules to look up the defining module and member. The Rust seed stages user sources before it loads library interfaces, so its early scope covers direct imports.
- Graph construction and evaluation share those definitions. Edges through `data/query` operations `none?`, `count`, `one`, `group-by`, `sort-by`, `to-list` and `to-set` are negative or aggregate dependencies. Tarjan's algorithm groups mutually dependent queries and tables. A negative edge inside a group raises `E-QUERY-STRATIFY` or `E-META-STRATIFY`. Renaming `none?` keeps the edge negative. A user function named `count` gets no special treatment.
- Only free references can create module dependencies. A query parameter, pattern or local binding can hide either a table or an imported aggregate. With a strict local binding, the initializer still sees the preceding scope. With a recursive group, each initializer sees the entire group.
- When emitting a table, the declared row type supplies its record constructor. The ordinary checker supplies expected types for nested anonymous fields. Two records can both have a single field named `id` and still designate different types.
- Recursive queries use semi-naive deltas, demand-driven evaluation for parameterized queries, and monotone summaries for `min`, `max`, and `fold`.
- Table discovery first maps direct imports and local shadows to builder identities. A matching suffix on a user function confers no table semantics.
- Recursive calls share a demand cell only when the defining module, member, and argument values agree. Display text is unsuitable as an identity because it loses tuple boundaries.
- Static emission requires a stable table stratum. A stratum still growing at the 128-round limit reports `E-META-CONVERGENCE`. The limit can reject a finite chain that needs more rounds.
- The [relational IR](typed-relational-ir.md) records resolved operations, row declarations and field owners. Static probes evaluate the key once. First-result fusion requires a direct probe and identity or field projection. An intervening guard must see every candidate until it succeeds.
- `table/member` normally scans the array in order. A known scalar table can carry a whole-row index. A candidate still has to compare equal to the requested row.
- Ordinary comprehensions retain source order. The explicit `solve-wcoj-triangles` helper requires one ordered key type. A future planner must establish key types, source independence, and observable row semantics before selecting such a join. An equality between projections alone supplies none of those guarantees.
- **`.rodata` `XIDT` CSR Hash Index (`Bytes` `KIND_BYTES_STATIC`):**
  - 16-byte LE header: `[magic = 0x54494458 : U32, mask : U32, bucket_count : U32, entry_count : U32]`
  - `bucket_count` (`2^k`) 16-byte open-addressed buckets: `[hash64 : U64, csr_start : U32, csr_len : U32]` (`hash64 == 0` marks empty; keys use deterministic 64-bit FNV-1a clamped to `>= 1`)
  - `entry_count` 4-byte `U32` row indices into the `.rodata` `Array a` (`KIND_ARRAY`) row slab.
