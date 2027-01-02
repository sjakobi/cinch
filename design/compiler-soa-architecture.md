# SoA & Arena-Centric Compiler Architecture Specification

This document specifies the target end-state architecture of the self-hosted Cinch compiler (`compiler/`): its Structure-of-Arrays (SoA) IR slabs, scoped arena lifetime hierarchy, machine-integer verification discipline, pass-fusion model, zero-copy `.cpk` wire layout, and enforced subsystem boundaries.

---

## 1. Architectural Thesis & Invariants

1. **Slabs for state, arenas for scratch, `U32` handles everywhere.**
   - Every persistent compiler table and IR (`SymPool`, `TypePool`, `SyntaxSlab`, `CoreSlab`, `AnfSlab`, `PhysSlab`) lives in contiguous, byte-packed SoA columns (`ColBuilder idx a %1` during construction, `FrozenCol idx a` once sealed).
   - Every cross-reference uses an unboxed `#[repr(unboxed)]` typed index (`SymId`, `TypeId`, `DefId`, `LocalId`, `NodeId`, `BlockId`, `InstId`) backed by `U32` inside columns (widened to unboxed `U64` in registers) and governed by `ArenaIndex`.
   - `String` names, arbitrary-precision `Nat` IDs, and pointer-linked cons-lists (`CArgument`/`CArgumentsEnd`, `EArg`/`EArgsEnd`) never appear inside middle-end or backend IR columns.
2. **Post-order topological numbering (`child < parent`).**
   - Every tree/DAG slab (`SyntaxSlab`, `CoreSlab`, `AnfSlab`) numbers children strictly below their parent (`idx(child) < idx(parent)`).
   - Bottom-up analyses and online rewrites execute as flat `0 .. N-1` linear loops over contiguous byte arrays with zero recursion, zero call-stack growth, and hardware-prefetched L1 sequential access.
   - Top-down demand, dead-code elimination, liveness, and Perceus reference-count insertion execute as flat `N-1 .. 0` reverse scans.
3. **Hot/cold column separation.**
   - Source spans (`CompactSpan`, 16 bytes: `start: U32, end: U32, line: U32, col: U32`) live in a separate cold column (`spans: FrozenCol NodeId CompactSpan`), never inline in node headers or structural columns.
   - Optimization, specialization, ownership, and codegen passes never pull `CompactSpan` bytes into cache unless formatting a diagnostic or DWARF/source trace.
   - Salsa early-cutoff hashes (`fnv64a` / `sha256`) hash the raw bytes of structural columns directly in $O(\text{bytes})$ without traversing nodes or stripping spans.
4. **Linear column construction and persistent updates.**
   - `data %1 ColBuilder idx a` owns its backing storage. The private constructor only receives fresh storage or storage moved from the previous builder. An empty builder allocates before the first write. `cbuild-push` and `cbuild-set` write in place, copying the live prefix only when capacity grows. Lowering may retain temporary references across a move, so a runtime `rc == 1` test can trigger a needless full copy at every row.
   - `cbuild-length` and `cbuild-is-empty` consume the builder. Use `cbuild-length-keep` to continue building. `freeze-col : (ColBuilder idx a) %1 -> FrozenCol idx a` consumes the last writer in $O(1)$ and returns an immutable, shareable view. A `PackedCol` can have live snapshots, so it still uses copy-on-write.
   - Whenever updating functional COW columns (`ArrayList`, `PackedCol`, `DenseCol`, `DenseBitSet`, `SlotIndex`, `CellStore`), destructure enclosing records via `case` before mutating fields and guard point updates with borrowed length bounds (`if lt-u64 i (arraylist-length xs)`) rather than `None -> xs` fallback arms—keeping `xs` out of fallback arms prevents Perceus from inserting a pre-call `dup` that would force `rc == 2` $O(N)$ buffer cloning.
5. **Zero-`Nat` hot paths & machine-checked bit-vector proofs.**
   - Column `peek`/`poke`, `.cpk` package/body decoding (`cinch/package`, `cinch/packed-body`, `cinch/body-scope`) and encoding (`cinch/package-write`), binary query-cache snapshots (`cinch/query/codec` `CQC3`), bounds checks, bitsets, hash-consing, and slab loops operate exclusively on fixed-width machine integers (`U8`, `U16`, `U32`, `U64`, `I64`), never converting binary offsets to big-num `Nat` via FFI (`packageOffset`). Dense `ArrayList` / `DenseBitSet` tables indexed by unboxed `U32`/`U64` body IDs replace `HashMap Nat` maps on `.cpk` validation, range hashing, and reachability closures.
   - Bit-packed `Represent` layouts (`NodeHeader`, `OptIdx`, `SummaryFlags`) carry machine-checked `proof`s discharged `by bv_decide`—never unproved axiomatic `signature *Laws` assumptions.
   - Finite loops over `U8`/`U16`/`U32`/`U64`/`I64` and `#[repr(unboxed)]` `ArenaIndex` handles discharge termination statically via guard-synthesized or `#[decreases(...)]` measures rather than `#[diverges]` escape hatches.
6. **Wire format == in-memory `FrozenCol` layout.**
   - Every `Storable` element defines an exact little-endian byte stride (`1`, `2`, `4`, `8`, or `16` bytes).
   - `.cpk` package interfaces and `CQC3` (`0x33435143`, 56-byte LE header + 48-byte entry table + 8-byte dep table + UTF-8 slab) `.query-cache` snapshots map aligned binary sections directly via `mmap` / zero-`Nat` LE readers + header bounds/epoch verification (`< 1 us` epoch mismatch rejection), eliminating JSON AST/type deserialization on module startup.

---

## 2. Three-Tier Memory & Arena Hierarchy

| Tier | Storage Mechanism | Contents | Lifetime & Concurrency |
| --- | --- | --- | --- |
| **T0: Session / Package** | `mmap` + `FrozenCol` (`RC_IMMORTAL`) | `SymPool` (pre-seeded builtins `0..K` + source symbols), admitted `.cpk` `TypePool` & `AnfSlab` slices | Process / resident-daemon lifetime; `Share`-safe zero-copy reads across all threads |
| **T1: Phase Arena** | `arena-enter-phase` / `with-bump-allocator` | Phase-wide driver tables, module import graphs, `Grind` E-graphs, `Simplex` tableaux, `CDCL` clauses | Bump-allocated (`RC_IMMORTAL`); pointer-free blocks skip `arena.served` tracking; freed wholesale in $O(1)$ when the phase freezes its output slab |
| **T2: Worker / SCC Arena** | Nested thread-local bump arena per `parMap` item / SCC | Per-`DefId` unifier scratch, `remap` & `val_dom` transducer arrays, liveness bitsets, `StringBuilder` chunks | Thread-local (zero atomic contention); reset immediately after freezing each `DefId` / SCC output slice |

**Peak-RSS rule:** Two non-adjacent phase IRs are never kept live simultaneously. Once `CoreSlab` freezes, `SyntaxSlab` drops; once `AnfSlab` freezes (after all verification, refinement, `#[fip]`, and `#[alloc]` checks complete), `CoreSlab` and all proof witnesses drop; once `PhysSlab` freezes, `AnfSlab` drops.

---

## 3. Canonical Binary Schemas

### 3.1 `SymPool` (`compiler/cinch/soa/sym-pool.cinch`, L0)

- `spool-strings : ArrayList String` / `bytes : FrozenCol ByteIdx U8` — flat symbol storage with O(1) `SymId` lookup.
- `spool-flags : PackedCol SymId U16` — one-time semantic classification bitmask computed on interning (`sflag-readonly-builtin`, `sflag-frame-readonly`, `sflag-concurrency`, `sflag-par`, `sflag-view-proxy`, `sflag-auto-borrow`, `sflag-auto-borrow-call`, `sflag-closure-inspect`, `sflag-closure-env`, `sflag-bool-ctor`, `sflag-main-entry`, `sflag-proxy-step`), eliminating repeated string-prefix/equality cascades across analyses.
- **Canonical Builtin Prefix (`0 .. 26`):** Pre-populated identically in every compile with primitive scalar types (`Unit`, `Bool`, `Int`, `Nat`, `Char`, `String`, `Bytes`, `I8`..`I128`, `Isize`, `U8`..`U128`, `Usize`, `F32`, `F64`, `Symbol`) and core constructors (`True`, `False`, `#tuple`, `main`, `Main.main`), reducing builtin name checks to O(1) `eq-u32 sym SYM_*`.

### 3.2 `TypePool` (`compiler/cinch/soa/type-pool.cinch`, 16 B/row + `tpool-heads`)

| Column | Type | Width | Purpose |
| --- | --- | --- | --- |
| `tag` | `PackedCol TypeId U8` | 1 B | `TCon`, `TApp`, `TFun`, `TFunEff`, `TPi`, `TRefine`, `TBound`, `TRigid`, `TMeta`, `TTuple`, `TRow`, `TForall`, `TQual`, `TUsage`, `TIndex`, ... |
| `rep_hint` | `PackedCol TypeId U8` | 1 B | Cached physical `RepClass`: `RepErased (0)`, `RepWord (1)`, `RepWide (2)`, `RepF64 (3)`, `RepF32 (4)`, `RepBoxed (5)`, `RepUnknown (6)` |
| `flags` | `PackedCol TypeId U16` | 2 B | Compositional bitmask computed on interning: `HAS_META`, `HAS_RIGID`, `HAS_BOUND`, `HAS_FAMILY`, `HAS_REFINE`, `HAS_TASK`, `IS_PROP`, `NEEDS_STORAGE`, `IS_ARROW`, `NON_ARENA_LEAF` |
| `a` | `PackedCol TypeId U32` | 4 B | Child `TypeId`, `SymId`, `MetaId`, or `ExtraRange.start` |
| `b` | `PackedCol TypeId U32` | 4 B | Child `TypeId`, `KindId`, `Usage`, or `ExtraRange.len` |
| `hash` | `PackedCol TypeId U32` | 4 B | Structural hash for $O(1)$ dedup probe |
| `heads` | `PackedCol TypeId U32` | 4 B | Peeled nominal head `SymId` (through `UApp`, `URefine`, `UForall`, `UVia`) for $O(1)$ Perceus reuse-compatibility & `#uniq:` checks |

- **Pre-Seeded Primitive Constants (`TypeId 0 .. 22`):** `Error` (`0`) plus the 22 primitive scalar constructors (`Unit`..`Symbol`) are pre-seeded once per `TypePool` so `UCon` interning returns constant `TypeId`s in $O(1)$ without hashing.

- **O(1) Predicates:** `closed-type t` is `(flags[t] & (HAS_META | HAS_RIGID)) == 0`; `erased-type t` is `(flags[t] & IS_PROP) != 0`; structural equality of canonical types is `t1 == t2`.
- **Vectorized Zonking:** Solving unification metas produces a flat dense table `zonk : PackedCol TypeId TypeId` bottom-up over `TypePool` (`0 .. type_count`), followed by one linear array remap `node_types[i] = zonk[node_types[i]]`—never walking term trees to normalize types.

### 3.3 `NodeHeader` (Verified 64-Bit Packed Header via `Represent NodeHeader U64`)

```
 63      56 55      48 47              32 31                              0
┌──────────┬──────────┬──────────────────┬─────────────────────────────────┐
│  tag: U8 │ flags:U8 │    arity: U16    │            aux: U32             │
└──────────┴──────────┴──────────────────┴─────────────────────────────────┘
```

Proved round-trip exact over `(U8, U8, U16, U32)` and `U64` via `by bv_decide` in `cinch/soa/packed`.

### 3.4 Phase IR Slabs

1. **`SyntaxSlab` (`AstNodeId : U32`, L1)**
   - Hot: `headers: PackedCol AstNodeId NodeHeader` (8 B), `lhs: PackedCol AstNodeId U32` (4 B), `rhs: PackedCol AstNodeId U32` (4 B), `extra: ExtraPool` (`U32` slices).
   - Cold: `spans: PackedCol AstNodeId CompactSpan` (16 B).
   - Salsa `ItemTree` projects top-level signatures directly; `BodyMap` records `NodeRange { start: U32, len: U32 }` per `DefId`, and span-free body hashing hashes the byte slice `(headers, lhs, rhs)` directly.

2. **`CoreSlab` (Typed Proof-Bearing Core, L2/L3)**
   - Retains dependent indices, refinements, proof terms, capabilities, and `types: PackedCol CoreNodeId TypeId`.
   - Consumed exclusively by elaboration, `Grind`/`Simplex`/`CDCL` proof checking, termination/SCT, temporal model checking, and `#[fip]`/`#[alloc]`/ownership verification (*strictly before `LoweringScope`*).

3. **`AnfSlab` (`compiler/cinch/anf/{slab,lower,opt,summary,ownership}.cinch`, L2/L3; `TypeId` isolated in L0 `cinch/soa/type-id.cinch`)**
   - **15 post-order opcodes** (down from ~45 `CoreTerm` constructors; zero proof, cast, or refinement nodes):
     `anf-tag-local`, `anf-tag-global`, `anf-tag-lit`, `anf-tag-app`, `anf-tag-prim`, `anf-tag-ctor`, `anf-tag-let`, `anf-tag-join`, `anf-tag-jump`, `anf-tag-if`, `anf-tag-switch`, `anf-tag-alt`, `anf-tag-lambda`, `anf-tag-region`, `anf-tag-error`.
   - Hot columns (**28 B/node**):
     - `headers   : FrozenCol AnfNodeId NodeHeader` (`tag:8 | flags:8 | arity:16 | aux:32`)
     - `types     : FrozenCol AnfNodeId TypeId` (4 B)
     - `a, b, ext : FrozenCol AnfNodeId U32` (12 B)
     - `sub-start : FrozenCol AnfNodeId U32` (4 B — contiguous post-order subtree bound `[sub-start, nid]`)
     - `extra     : ExtraPool` (contiguous `U64`/`U32` slices for call args, switch arms, pattern binder IDs, and clause parameter descriptors)
   - Cold column: `spans : FrozenCol AnfNodeId CompactSpan` (16 B/node).
   - Clause & definition directories:
     - `anf-clauses : FrozenCol ClauseId AnfClauseRow` (16 B/clause: `body_root`, `body_type`, `param_start`, `param_count`)
     - `anf-defs    : FrozenCol DefId AnfDefRow` (24 B/def: `name_sym`, `start_node`, `root_node`, `arity | max_local`, `clause_start`, `clause_len | def_flags`).
   - **Fused Post-Order Forward Optimizer & Reverse `DenseBitSet` Compactor (`cinch/anf/opt.cinch`):** Zero-`#[diverges]`, zero-`Nat` single-pass `0..N-1` forward transducer (alias propagation, known-branch folding, dead pure `let` elimination) paired with a `N-1..0` reverse `DenseBitSet` reachability sweep (`anf-compact-slab`) that compacts dead subtrees while keeping `DefId` indices synchronized with `CoreDefinition` lists.
   - **Fused SoA Ownership & Perceus RC Engine (`cinch/anf/ownership.cinch`):** Settles Perceus reuse-scrutinee exclusions, `#b` borrow inference, `RC_FRAME` frame-safe borrows, non-escaping `consumed` stack parameters, and `returns-unique` over a single `AnfBundle` using `U64` parameter bitmasks indexed by `DefId`/`SymId` and machine-proved terminating `U32` worklists, paired with `rc == 1` Perceus ownership transfer across polymorphic workers (`opening-value-types`), `inline-copy` wrappers, and consuming runtime intrinsics (`bytesEnsureUnique`, `slotsEnsureUnique`).

4. **`PhysSlab` (Basic-Block + Perceus RC Machine IR, `cinch/stage4/{slab,rewrite,verify}`, L4b)**
   - Built via two-phase linear `IrSlabBuilder %1` → `freeze-ir-slab` → `FrozenCol`-backed `IrSlab`:
     - `blocks : FrozenCol BlockId BlockRow` (16 B `Storable`: `param_start: U32`, `inst_start: U32`, `inst_len: U32`, `param_count: U16`, `term_op: U8`, `flags: U8`)
     - `ops, reps : FrozenCol IrInstId U8`; `dsts, src-a, src-b : FrozenCol IrInstId U32`; `live-after : FrozenCol IrInstId U64`
     - Explicit Perceus RC & heap cell opcodes (`ir-op-alloc-ctor`, `ir-op-load-field`, `ir-op-store-field`, `ir-op-alloc-closure`, `ir-op-rc-dup`, `ir-op-rc-drop`, `ir-op-rc-unique`, `ir-op-rc-reset`, `ir-op-rc-reuse-alloc`, `ir-op-frame-release`) and calling-convention tags (`ir-cc-fast`, `ir-cc-lent`, `ir-cc-c-abi`, `ir-cc-closure`).
   - Feeds `simplify-ir-slab` (linear `IrSlabBuilder %1` algebraic rewriter), `verify-ir-alloc` (`NoAlloc` / `FipReuse` checking where `ir-op-rc-reuse-alloc` satisfies zero-net-allocation FIP invariants), and `cinch/stage4/*` direct AArch64 / x86_64 machine-code emission.

---

## 4. Pass Fusion & SCC Execution Model

### 4.1 Single Unified Backend Lowering Pipeline
Executable builds, `.cpk` object builds, `#[test]` harnesses, and `#[bench]` harnesses share **one** pipeline function `lower-checked-program : LoweringConfig -> CheckedProgram -> Result (List Diagnostic) PhysModule`, differing only in root selection and entry-stub synthesis.

### 4.2 Fused Forward Transducer (`CoreSlab` → `AnfSlab` & Bottom-Up SCC Optimizer)
1. Partition `DefTable` into **Call-Graph SCCs** once.
2. Visit SCCs **bottom-up** inside a T2 scratch bump arena:
   - Allocate dense scratch arrays `remap : ColBuilder OldNodeId NewNodeId` and `val_dom : ColBuilder NewNodeId AbstractVal`.
   - Scan `i = 0 .. node_len - 1` once:
     - Erase proof/cast/poly wrappers by aliasing `remap[i] = remap[child]` (0 bytes emitted).
     - Flatten curried `CApply` chains into `AnfCall` / `AnfCallDirect`.
     - Evaluate `val_dom[i]` online from `val_dom[remap[child]]` (already computed since `child < i`), folding known branches (`AnfIf`/`AnfCase`), propagating aliases, contifying single-target tail continuations into `AnfJoin`/`AnfJump`, and devirtualizing known closures (LSS) in the **same forward sweep**.
   - Freeze the SCC's `AnfDefSummary` (inline unfolding slice, LSS parameter/return flow summary, allocation/effect flags) so higher SCCs consult callees in $O(1)$ without re-traversing settled lower SCCs.
   - Respect `LoweringScope` strictly (`LoweringLocal` = intra-`DefId` only; `LoweringModule` = exported roots opaque; `LoweringWhole` = closed-world).

### 4.3 Fused Pre-Emission `AnfBundle` Summary, Ownership & `BindingIndex`
Eliminates the legacy whole-program `CoreTerm` fixpoint solvers (deleted from `cinch/borrow` and `cinch/ownership`) and per-callsite `analyze-worker` / `definition-uses-ev` `CoreTerm` re-walks across `cinch/runtime-ir/*`:

1. **Single `AnfBundle` Lowering & Local Fact Extraction (`index-bindings-and-anf`):** Lowers the compilation unit once to `AnfBundle` (`SymPool` + `TypePool` + `AnfSlab`) and extracts `PackedCol DefId LocalDefFacts` (`lfact-uses-ev`, `lfact-has-val-ops`, `lfact-uses-concurrency`, `lfact-uses-view-proxies`, `lfact-has-non-word`, `lfact-has-test-ref`, `lfact-has-bench-ref`, plus compact `call_edges: ExtraRange`), populating `BindingIndex` (`WorkerBinding { uses-ev, has-val-ops }`) in $O(1)$ per definition so `function-call`, `cpr-plan`, `csr-plan`, `trmc-worker-eligible`, `def-frame-borrow-unsafe`, and `tail` never re-walk callee ASTs.
2. **Fused `AnfBundle` Propagation (`settled-workers-with-plan-cached-anf` / `anf-propagate-foreign-isa-bundle`):** Settles all five interprocedural ownership & Perceus RC fixed points (`anf-compute-all-ownership`), foreign ISA feature propagation, tail-call planning, and worker specialization over the same `AnfBundle`, then drops `AnfBundle` before LLVM IR emission to uphold the Peak-RSS rule.
3. **Single-Pass Demand & `MethodVersion` Closure (`cinch/runtime-ir/{foreign,array,post-pass}.cinch`):** Pre-seeds `MethodVersion` slots from `settled-workers-with-plan` into `initial-writer-with-inline-versions` and drains newly discovered dictionary versions incrementally on the same `Writer` without discarding and re-emitting all definitions (cutting 402-module entry frontend emission from `4.77 s` to `0.88–1.24 s`, and full PGO 402-module Stage 2 compilation to `101.4 s`).

---

## 5. Enforced Subsystem Directory Layout & Layer DAG

Imports point **strictly downward** (`L5 → L4 → L3 → L2 → L1 → L0`), enforced by `tooling/check-compiler-layout.sh` (`tools/cinch-tooling/src/layout.rs`):

| Layer | Subsystem Roots | Rule |
| --- | --- | --- |
| **L0: Support & SoA** | `cinch/soa/*`, `cinch/document`, `cinch/packed-body`, `cinch/parallel`, `cinch/report*`, `cinch/target*`, `cinch/runtime-abi`, `cinch/builtin/names` | Zero dependencies on syntax, types, Core, solvers, or backends |
| **L1: Syntax & Loading** | `cinch/ast*`, `cinch/parse/*`, `cinch/syntax-island/*`, `cinch/expand`, `cinch/exactprint/*`, `cinch/resolve*`, `cinch/load`, `cinch/interface`, `cinch/package*` | No `infer/*`, `core/grind/*`, `anf/*`, `runtime-ir/*`, or `tv/*` |
| **L2: Pure Data Contracts** | `cinch/type/syntax`, `cinch/core/syntax`, `cinch/anf/slab`, `cinch/nominal`, `cinch/foreign`, `cinch/layout`, `cinch/elaboration`, `cinch/lowering-scope` | **Pure data types & O(1) projections only.** Must NEVER import L3/L4 engines (`core/reduce`, `core/grind/*`, `core/bytes`, `type/subst`, `prim-verify/verify`, `infer/*`, `runtime-ir/*`) |
| **L3: Verification & Mid-End Opts** | `cinch/type/subst`, `cinch/core/*` (`grind`, `reduce`, `sct`, `verify`), `cinch/elaboration/verify`, `cinch/prim-verify/*`, `cinch/temporal*`, `cinch/anf/*`, `cinch/partial-eval/*`, `cinch/lambda-set/*`, `cinch/ownership`, `cinch/borrow`, `cinch/ad*` | Must not import `infer/*`, `check`, `runtime-ir/*`, or `pipeline/*` |
| **L4: Elaboration & Backends** | **Lane A:** `cinch/infer/*` → `cinch/check`<br>**Lane B:** `cinch/runtime-ir/*`, `cinch/stage4/*`, `cinch/export*`, `cinch/object*`, `cinch/mutate`<br>**Lane C:** `cinch/tv/*` | Sibling lanes meet **only** at L2 (`cinch/elaboration`, `cinch/anf/slab`); no cross-lane imports |
| **L5: Driver, Query DB & Tools** | `cinch/pipeline/*`, `cinch/query/*`, `cinch/cli/*`, `cinch/library*`, `cinch/lsp*`, `cinch/fmt/*`, `cinch/lint/*`, `cinch/refactor/*`, `cinch/repl/*`, `cinch/doc/*`, `cinch/watch/*`, `cinch/cxx/*`, `cinch/meta/*` | Top layer; nothing in L0–L4 may import L5 |
