# Cinch design documentation

Architecture and design documents for the Cinch language, compilers (`seed/` and `compiler/`), runtime, and standard library.

## How the repository's docs fit together

| Directory | Role |
| --- | --- |
| [`learn/`](../learn/00-tutorial.md) | 24-chapter language tutorial (published at `/learn/`) |
| [`reference/`](../reference/00-guide.md) | 31-chapter compiler user's guide & support matrix (published at `/reference/`) |
| [`library/`](../library/00-index.md) | Generated API reference for the standard library (published at `/packages/stdlib/`) |
| [`specifications/`](../specifications/) | Normative language, grammar, FFI, concurrency, and runtime specifications |
| `design/` (this directory) | Architecture decisions, compiler internals, runtime designs, and roadmap |

## Architecture index

### Language & type system
- [**Named type parameters and defaults**](named-type-parameters-proposal.md) — Record syntax for type arguments, default types and polymorphic SQL signatures.
- [**Type system & dependent core**](type-system.md) — Stratified universes, dependent functions/pairs, indexed families, mutual data groups and SCC positivity, refinement types and implication/linear solvers, IEEE float refinements, Rank-N polymorphism, codata/guardedness, and proof automation.
- [**Ownership, reclamation & allocators**](ownership-and-reclamation.md) — Usage multiplicities (`%0`/`%1`/`%aff`/`%many`), regions and borrows (`Ref`/`Mut`), Perceus precise reference counting, self-describing block headers (ABI 10), stack allocation of non-escaping blocks, arenas, and proven allocation budgets.
- [**Linear resources, borrow elision, Perceus bypass & structured exceptions**](linear-resources-and-exceptions-proposal.md) — Type-level multiplicities (`data %1`/`%aff`), `Managed a` / `Owned a` external reclamation, region-elided `Ref`/`Mut` borrows, Perceus RC & `cinch_mark_mt` elision, `using` cleanup over mockable `#[direct]` effects + `Throw`, paired `try ... catch` traces with format-agnostic `Serde`, coherent `resolve instance` ladders, relative `WrapFn` DAGs, and strict `let`/`where` purity.
- [**Effects, concurrency & parallelism**](effects-and-concurrency.md) — Row-typed effects, handlers, lexical capabilities, sequencing modules, `Comp {e} a`, draft effect policies, green-thread fiber scheduler, native `MVar`, TL2 STM, pure parallelism, and data-parallel arrays / multi-backend GPU execution (Metal, OpenCL, CUDA, HIP, WebGPU, ISPC, multicore CPU).
- [**Effect refinements**](effect-refinements.md) — Proposed inference of callback and result contracts, termination conditions and cooperative shutdown proofs using existing effect syntax.
- [**Pluggable schedulers, linear fibers & zero-overhead I/O drivers**](pluggable-schedulers-and-io-proposal.md) — Unscheduled `%1` linear fibers (`prim/fiber`), cross-scheduler `Waker` & `Scheduler` capabilities, operation-level `effect/io/driver`, `CINCH_RUNTIME_ACTIVE` zero-overhead direct bypass + `LoweringWhole` DCE, hybrid `EPOLLET`/`EV_CLEAR` `PollDesc` readiness + `RWF_NOWAIT`/`io_uring` cancel-safe completion, and pure-Cinch custom schedulers (`PinnedLocal` non-atomic RC & `engine/sim` DST).
- [**Surface syntax & attributes**](surface-and-attributes.md) — AST attribute annotations (`#[...]`) and surface ergonomics (`letrec`, tail calls, identifiers).

### Compiler, IR & code generation
- [**A typed relational IR for Cinch**](typed-relational-ir.md) — Compilation stages, identity rules, physical planning and migration tests for Datalog.
- [**Loop specialization**](loop-specialization.md) — Recursive entry invariants, effect order and a proposal for checking generated workers.
- [**Layouts, optimization & code generation**](layouts-and-codegen.md) — Representation classes (`Raw`, `Obj`, `TObj`, `Wide`), narrow boundary crossings, unboxed `I128`/`U128`, CPS-to-direct compilation (`tailcc`, contification, call-pattern specialization, constructed product results), inlining, inline target IR (`prim`), LLVM contract attributes, debug/unwind info, and JIT/supercompilation.
- [**Textual Core format**](core-output.md) — Annotated, verifiable textual Core IR (`cinch core emit|verify|diff`), stage mappings, editor support, and normative Core text grammar.
- [**Compilation modes & tradeoffs**](compilation-modes.md) — Direct Native fast SoA mode (`RAGreedy`, in-process Mach-O/ELF64 linker, APFS `clonefile`/reflink patching), `MAP_JIT`, `LoweringScope` modular incremental builds, LLVM `--opt-level 2|3` + PGO release mode, and verification invariants across modes.
- [**Compilation, interfaces & performance**](compilation-and-interfaces.md) — Compiled interfaces (`.cinchif`, `.cpk`, schema 10 / ABI 10), standalone and package library objects, incremental/modular builds, IR sharding, PGO, and compilation-speed architecture.
- [**Checking against compiled interfaces**](interface-checking.md): Design (awaiting approval) for checking a program against a dependency's CINCHPK1 interface instead of its source: inventory of what the checker reads, the shared schema 12 declaration, provenance and sealed-fact tables, the header-replay importer, differential testing, and the slice plan that retires the base cache.
- [**Self-hosting & bootstrap**](self-hosting.md) — Four-stage bootstrap ladder, pinned Stage 0 and library provider, fixed-point verification, and numbered acceptance criteria.

### Safety, verification & ecosystem
- [**Safety, no-faults & verification**](safety-and-verification.md) — Bulletproof/no-faults execution model, resource exhaustion boundaries, compile-time safety assertions (JPL profile), verified primitives, and formal verification roadmap.
- [**Negative testing, property testing & mutation testing**](testing-and-mutation.md) — Compile-time `#[compile_fail]`, automatic vacuity checks, `Effect.Test.Property` (`Sample` / `MutateValue` / algebraic laws), Core-level `cinch mutate`, and language-level pure-Cinch `#[mutator]` plugins.
- [**Linting, architectural deslopping & AI-slop guardrails**](lint-and-deslop.md) — `cinch lint` and `cinch fix` bridging relational `meta` queries with exactprint/identity-verified codemods, Ousterhoutian `DiagPicture` diagrams, and subset-monotone `.cinch-lint.baseline` ratchets.
- [**Wholesale HLint & production rule catalog**](hlint-catalog.md) — Full mapping of upstream HLint (`src/Hint/*.hs` + `data/hlint.yaml`) and production boundary/SQL/test rules with strictness, effect, `%1` linearity, and `NaN` guards.
- [**Conventional code formatter (`cinch fmt`)**](formatter.md) — Zero-config Draft 0.3 Wadler-Lindig formatter over `ConcreteFile` + `TriviaMap` with mandatory lexical-tightness & AST roundtrip verification.
- [**Consolidated CLI hierarchy**](cli-hierarchy.md) — Two-level verb/noun CLI tree (`fmt` / `lint` / `fix`, `verify`, `emit`, `meta`, `pkg`, `doc`, `daemon`) and `-C` / `-V` / `-W,-D,-A` / `-Z` option namespaces.
- [**Package management & registry**](package-management.md) — Content-addressed release identity (`package_id`), checked interface compatibility, lockfiles, base-library package split, official packages, registry protocol, and SLSA provenance.
- [**Standard library architecture**](stdlib-architecture.md) — Arrays, mutable containers, datetime, JSON representation, and Go standard-library parity tracking (`stdlib-surface.json`).
- [**Roadmap & open decisions**](roadmap.md) — Active engineering priorities and unsettled design questions.
- [**References & related work**](references-and-related-work.md) — Primary literature and system inspirations.
