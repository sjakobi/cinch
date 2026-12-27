# Self-hosted Cinch compiler (`compiler/`)

`compiler/` contains the Cinch compiler written in Cinch: 232 `cinch/**/*.cinch` modules implementing lexing, layout, parsing, macro expansion, module and interface loading, type/effect/refinement/proof/tactic/ownership/temporal checking, formal primitive verification, Core verification, interactive LSP proof goals, and typed LLVM IR + native object emission (including multi-tier CPU ISA multiversioning).

Both `compiler/` and the Rust seed (`seed/`) speak **interface schema 10** and **runtime ABI 10** (`cinch/runtime-abi.cinch`), including memory-mapped packed interfaces (`.cpk`).

## Two compiler trees

- **`compiler/` (this directory)** is the self-hosted Cinch compiler. All compiler modules live under the `cinch/` namespace and can import any module from `packages/stdlib/` via automatic stdlib closure bundling.
- **`seed/` (beside this directory)** is the Rust bootstrap seed: it builds Stage 1 from scratch, owns the `cinchruntime` archive, and holds the `packages/stdlib/` standard library sources.

## Directory layout

`tooling/check-compiler-layout.sh` enforces a clean top level:

| Path | Contents |
| --- | --- |
| `cinch/` | The compiler implementation modules (one module per file matching its kebab-case slash path) |
| `programs/` | Standalone rung drivers (`Run.<Rung>.cinch`) |
| `pins/` | Lockfiles (`stage0.lock.json`, `library-provider.lock.json`) and `--object-roots` tables |
| `evidence/` | Live gate inputs and telemetry baselines (`current/current-frontend-acceptance-scope.json`, `other/bootstrap-telemetry-*.json*`) |
| `notes/` | Detailed working notes and implementation reviews |
| `CHECKPOINT.md`, `CONFORMANCE.md` | Latest bootstrap checkpoint log and specification conformance matrix |

### Regression tests

Keep standalone regressions in [the Cinch corpus](../seed/tests/cinch/), grouped by the Rust suite that owns them. Add an `-- expect:` directive for cases the corpus runner can check independently. Keep multi-file projects and replay inputs together in [fixtures](../seed/tests/fixtures/). Reserve `programs/` for the bootstrap drivers.

Frozen investigations, logs, obsolete probes and source snapshots are in Git at `3a498ab51`. For example, run `git show 3a498ab51:compiler/repros/pcg-wide-reuse-v1/review.md` from the repository root. To recover the full investigation tree, use `git archive 3a498ab51 compiler/repros | tar -x -C /path/to/scratch`.

### Stage 0 calling convention

Stage 0 builds the unmodified revision in [the seed lock](pins/stage0.lock.json).
The bootstrap checks the source hash before using the compiler. If the seed
and library provider pin identical sources, they can use the same executable.

The [Darwin investigation](CHECKPOINT.md) records a Stage 1 crash after LLVM
`tailcc` was introduced. Revision `22825184d` added a targeted AArch64 guard
in [the Rust emitter](../seed/src/codegen.rs). Functions whose arguments spill
past the eight integer registers use the C convention with widened tail workers.
An `i128` counts as a pair of aligned registers. Register-only functions remain
eligible for `tailcc`. Test both paths when updating the seed, including Stage 1
compiling Stage 2, since checking alone missed the original crash.

Historical compiler patches are available in the [proposal archive](https://github.com/iand675/cinch/tree/3d319606838d2e326362a4da76b2067b303bf1c1/compiler/proposals) and [reproducer archive](https://github.com/iand675/cinch/tree/3d319606838d2e326362a4da76b2067b303bf1c1/compiler/repros). Use the same relative paths at revision `3d3196068` to recover patches named in old receipts.

### Module architecture

| Pipeline stage | Modules |
| --- | --- |
| **Syntax & AST** | `cinch/ast`, `cinch/parse`, `cinch/layout`, `cinch/report`, `cinch/document`, `cinch/target`, `cinch/target-literals`, `cinch/expand` |
| **Resolution & interfaces** | `cinch/resolve`, `cinch/nominal`, `cinch/load`, `cinch/interface`, `cinch/manifest`, `cinch/package`, `cinch/package-hash`, `cinch/package-write`, `cinch/packed-body`, `cinch/export`, `cinch/export-nominal`, `cinch/export-type`, `cinch/inputs`, `cinch/index` |
| **Static checking & Core** | `cinch/builtin`, `cinch/contracts`, `cinch/body-contract`, `cinch/body-scope`, `cinch/type`, `cinch/promote`, `cinch/infer`, `cinch/instance`, `cinch/dictionary`, `cinch/check`, `cinch/core`, `cinch/core-body`, `cinch/global`, `cinch/kinds`, `cinch/typing`, `cinch/foreign`, `cinch/logical`, `cinch/proof`, `cinch/proof-goals`, `cinch/simp`, `cinch/prim-verify`, `cinch/eval`, `cinch/partial-eval`, `cinch/total`, `cinch/total-rules`, `cinch/total-semantics`, `cinch/guarded`, `cinch/eager`, `cinch/usage`, `cinch/borrow`, `cinch/ownership`, `cinch/temporal`, `cinch/temporal-check`, `cinch/temporal-mc`, `cinch/unpack`, `cinch/unpack-match`, `cinch/stage`, `cinch/stage-eval`, `cinch/ad` |
| **Parallel, tooling & codegen** | `cinch/parallel`, `cinch/incremental`, `cinch/lsp`, `cinch/runtime-abi`, `cinch/ir`, `cinch/runtime-ir`, `cinch/object`, `cinch/driver`, `cinch/pipeline`, `cinch/test`, `cinch/test-runner`, `cinch/bench-runner` |

`cinch/ast` and `cinch/report` form the shared frontend/backend contract. Explicit `*Unmodeled` AST nodes ensure any parsed grammar form not yet modeled is counted (`program-unmodeled-count`) and refused by name rather than silently dropped.

Arithmetic inference checks both operands before defaulting an unresolved integer
literal to `Int`: `1 + finite/count values` retains the checked `Nat` carrier.
Subtraction and division still require ordering and nonzero evidence in the
final unified context; this does not add implicit floating-point conversions.

## Build prerequisites

`devenv shell` supplies everything the bootstrap needs. Without it, install:

- **Rust 1.88 or newer** with Cargo, and a C compiler available as `cc`.
- **Clang 19 or newer**, as `clang` on `PATH`. Older versions reject the generated LLVM IR with `error: expected type`.
- **`llvm-profdata`** from the same LLVM version, for profile-guided optimization. Builds with `--no-pgo` don't need it.

The bootstrap builds Stage 0 and the base library from pinned earlier revisions. A shallow clone lacks them, and the bootstrap stops with `git ls-tree failed`. Fetch them first (this needs `jq`):

```sh
git fetch --depth 1 origin $(jq -r .revision compiler/pins/{stage0,library-provider}.lock.json)
```

A first build may take more than an hour and needs about 6 GiB of memory and 8 GB of disk. Its two Rust builds use one core to save memory. With `CINCH_CARGO_JOBS=4` they run more than twice as fast and need about 7 GiB.

With Nix you can skip the first build: `tooling/dev-ladder.sh modules` downloads the checked build of `main` that your branch starts from (about 10 GB unpacked) and builds your compiler on top of it in a few minutes. It still needs Rust and Clang. See [Working against a checked main](../tooling/nix/README.md#working-against-a-checked-main).

## The four-stage bootstrap ladder

Self-hosting builds progress through four isolated stages under `build/bootstrap/stageN/`:

1. **Stage 0 (pinned Rust seed):** built from the revision, patch, and hashes pinned in `pins/stage0.lock.json`, loading `packages/stdlib/package.toml` from disk at runtime (`CINCH_BASE` / sysroot / repo tree). Local edits to `seed/` do not silently alter Stage 0.
2. **Stage 1 (Cinch built by Stage 0):** compiles the frozen `cinch/**/*.cinch` snapshot into per-module LLVM IR (`emit-ir --per-module`) and parallel `.o` files, links against the pinned `--release` `cinchruntime`, and keys its cache on `base_prelude_sha256` as well as compiler sources.
3. **Stage 2 (Cinch built by Stage 1):** compiles each `cinch/**/*.cinch` module in parallel via `--emit-object` (`cinch_bootstrap::module_build`) with decoupled frontend/backend caching, linking with the prebuilt base library object from `pins/library-provider.lock.json` (which provides base library units only, never `cinch/*`).
4. **Stage 3 (fixed-point verification):** compiles the frozen snapshot again with Stage 2, asserts byte-identical per-module LLVM IR (`modules.json`), compiled interfaces (`compiler.ll.cpk`), and linked executables between Stage 2 and Stage 3 (failing fast before Clang link on any module divergence), followed by a changed-source diagnostic probe.

Run the ladder via `tooling/bootstrap.sh` (or iterate with `tooling/module-build.sh`):

```sh
tooling/bootstrap.sh build --stage 0         # build pinned Rust seed
tooling/bootstrap.sh build --stage 1         # build Stage 1 Cinch compiler
tooling/bootstrap.sh build --stage 2         # build Stage 2 with Stage 1
tooling/bootstrap.sh smoke --stage 1         # run positive + refusal smoke programs
tooling/bootstrap.sh check                   # full cold Stage 0 -> 3 fixed-point verification
tooling/bootstrap.sh --seed-stage3 auto check  # fast lane check using cached N-1 Stage 3 seed
tooling/bootstrap.sh status                  # print current stage build & shared cache status
tooling/bootstrap.sh cache gc                # prune old entries from CINCH_SHARED_CACHE
tooling/module-build.sh [--fixpoint]         # fast incremental per-module compiler build
```

Each invocation freezes its compiler source snapshot up front so concurrent edits cannot mix versions mid-chain. Missing base-library or module specialization variants are reported in `requested-roots.json` / `discovered-roots.json` and can be merged via `tooling/bootstrap.sh add-roots` (see [`tooling/README.md`](../tooling/README.md)).

## Self-hosted driver CLI modes

```sh
cinch --check [--interfaces MANIFEST] SOURCE DIAGNOSTICS_BASE
cinch --emit-ir [--interfaces MANIFEST] SOURCE IR
cinch --emit-interfaces [--interfaces PACKAGE] SOURCE PREFIX
cinch --emit-ir-only --interfaces MANIFEST --objects CONFIG SOURCE IR
cinch --serve-ir --interfaces PACKAGE.cpk --objects CONFIG SOURCE IR
cinch --emit-ir-with-interfaces --interfaces MANIFEST --objects CONFIG SOURCE IR
cinch --emit-object --interfaces MANIFEST --objects CONFIG SOURCE IR OBJECT PACKAGE.cpk
cinch --compile-only [--interfaces MANIFEST] SOURCE IR EXECUTABLE REPORT
cinch --interfaces PACKAGE.cpk --objects CONFIG build [--clang PATH] RUNTIME PREFIX SOURCE
cinch --interfaces PACKAGE.cpk --objects CONFIG run [--clang PATH] RUNTIME PREFIX SOURCE [-- ARGS...]
```

- `--interfaces` accepts either a JSON manifest (`{"schema":1,"interfaces":[["Module","hash","path"]]}`) or a memory-mapped `.cpk` package. Transitive dependencies are verified before parsing so fixities come from checked interfaces.
- Packed `build` and `run` link against the authenticated base object, write `PREFIX.exe`, and reuse `PREFIX.ll` when `PREFIX.ll.receipt` matches compiler, source, target, flags, and IR. Programs with metaprograms (including `deriving` and `#[allow]`) or syntax islands may read other files, so they get no receipt and a rebuild goes through the query cache.
- `--serve-ir` keeps decoded contracts and object metadata resident in memory across edits: wait for `ready` on stdout, send a newline on stdin after each save, and read the status line back. Close stdin to exit.
- `--emit-object` emits `.o`, `.ll`, and `.cpk` outputs (pass `-` as `OBJECT` to emit IR plus the contract/ABI delta package for external linking).

## Verification

Full end-to-end verification (frozen snapshot, private caches, serial compiler/runtime/tooling/bootstrap gates through Stage 3):

```sh
tooling/verify-bootstrap.sh --evidence /tmp/cinch-verification-NAME
```

Focused checks:

```sh
tooling/run-bootstrap-ladder.sh                           # type-check all compiler modules
tooling/run-bootstrap-ladder.sh --all-programs            # build and run every rung program
tooling/run-bootstrap-ladder.sh programs/Run.Parse.cinch  # run a single rung program
tooling/check-compiler-layout.sh                         # enforce directory layout rules
cargo test --offline --manifest-path tools/cinch-bootstrap/Cargo.toml
cargo test --offline --manifest-path tools/cinch-tooling/Cargo.toml
cargo test --manifest-path seed/Cargo.toml --test bootstrap_contract
cargo test --release --manifest-path seed/Cargo.toml --test header_machine_proof -- --nocapture
```

Symbolic machine-valued proof calls retain their checked callee and arguments
instead of expanding shared circuits into index trees during header collection.
Concrete calls and Nat/inductive promotion keep their evaluator. Source proof
requests are provisional until the complete checked body and dependencies pass
the strict kernel seal; a failed or unsupported seal rejects admission.
Boolean evidence obtains its carrier and truth value from the actual checked
`BoolLit` declaration, not a builtin spelling or a synthesized function body.
Named zero-argument values execute their actual checked bodies through the same
Core evaluator used for runtime globals; function-valued heads keep their arity.
Scalar LLVM primitives keep their selected checked-payload route when the
physical dispatcher has no matching memory, vector, or runtime-dispatch case.
Proof bindings include the actual inline declaration's unit, immediate parameters,
and full scheme as well as the entire selected primitive plan and LLVM ABI.
The bit-blaster cancels parity only through its actual XOR gate definitions;
opaque atoms retain ordinary CNF. Both LRAT checkers reconstruct the versioned
encoding, and evidence cache keys include that same encoding version.
Inferred numeric conditionals join the predicates of their actual branch results,
not the first branch's observation identity. Both branches still undergo the
existing carrier/refinement checks; structural predicates and expected types
keep their original checking path.
Inferred numeric let results rebase private values through their actual local
identities before joining; unresolved predicate metavariables are not retained
as parent-visible facts.
Saved refinements with an actual mutable-region footprint keep their original
evidence epoch and use the same write invalidation as propositions. Predicates
over immutable values remain ordinary persistent facts.
A known checked runtime entry checks its preconditions before its own may-writes.
Only exact, unambiguous emitted arity with pure preceding stages permits this
ordering; nested argument writes and computed/effectful prefixes keep their
actual earlier execution order.
Copies of checked definitions retain captured evidence births and remap only
their owned local identities. Byte-proof closures check those observations
after strict argument evaluation, before each stage's own may-writes.
Conditional byte carriers conservatively retain the oldest global byte epoch;
this is not a way to combine independent mutable-region proofs.
A call's result that can carry byte evidence is no fresher than the oldest
evidence passed into the call, erased proofs and arguments at type variables
included, and a field or projection that can carry it keeps its value's epoch.
A saturated call of a checked unit whose body observes no byte content advances
no byte epoch.
A computed prefix without an established returned-capture identity remains
conservatively byte-dependent, even when its erased proof is not a runtime
free variable; this is not a complete closure call-stage parity receipt.
The native regression is not a self-hosted parity receipt: the same test must
also run with a matched staged compiler and library/provider.

The Source Core evaluator keeps captured lambdas with their lexical typed values
and proof context. Machine-to-integer promotion preserves signedness before
comparison. Scalar calls resolve the unique actual primitive owner, full scheme,
selected implementation and physical ABI; Bool parameters use byte registers
and only canonical zero/one results become Bool literals. Bitvector certificate
strings are parsed data, never proof operands: replay still checks the actual
typed goal, lexical facts and defining bodies.

Fixed-width `by refl` may request that same independently replayed bitvector
certificate; ordinary Nat conversion is unchanged. Successfully checked named
proof bodies stay in the live source index across SCC publication. Finite
expression checking uses actual declaration arity, executes strict arguments
and let RHSs, and rejects world-changing evaluation. It does not establish
universal totality of a returned function or replace the proof-body audit.

Imported foreign values retain their defining module and complete source scheme,
including dependent binders, requirements and effects. The public resolved
scheme must agree before the existing runtime factory is used. Mutation-law
execution sends typed scalar values to the same selected Core LLVM evaluator;
it does not synthesize native implementations from public names.

### Routing Rust integration tests through a staged compiler

`seed/tests/common/mod.rs` routes portable integration tests through an explicit staged binary when both variables are set:

- `CINCH_TEST_COMPILER`: path to the staged Cinch compiler binary
- `CINCH_TEST_INTERFACES`: path to the checked base-library interface manifest or `.cpk`
- `CINCH_TEST_OBJECTS` (optional, for `--emit-object` tests): object provider configuration

Failures report directly without falling back to the Rust frontend, and test artifacts land in `.cinch-self-tests/`.

## Coding discipline for `cinch/**/*.cinch`

Modules in `compiler/` follow the bootstrap subset rules:

- **Full equation arity:** bind the exact number of parameters matching the signature's arrow count (eta-expand partial applications).
- **Top-level polymorphism only:** lift polymorphic or `using`-constrained helpers to top-level declarations.
- **Acyclic modules:** one module per file, named by its relative path (`cinch/foo.cinch` is `cinch/foo`) with no import cycles.
- **Declaring-module fixity:** declare operator fixities only in the defining module.
- **Case patterns:** match constructors, tuples, lists, and integer literals; compare strings/chars with `string/compare`, `char/eq`/`char/code`, or intern to `Symbol`.
- **Escaped string literals:** standard escapes only (`\n`, `\r`, `\t`, `\\`, `\"`, `\'`, `\u{HEX}`).
- **Reserved keywords:** never use keywords (`as`, `implicit`, `target`, `data`, `type`, `to`, `stage`, `spec`, `macro`, `law`, `prim`, `using`, `forall`, `import`, `module`, `if`, `then`, `else`, `where`, `in`, `of`, `let`, `case`) as binders.
- **Recursive ADT spines:** represent recursive sequences inside mutually recursive groups with explicit spine constructors (see `*-spine` types in `cinch/ast`).
- **Guarded recursion:** recurse through top-level functions, lambdas, or `letrec`; eager cyclic value bindings are rejected.
- **ASCII dashes only:** avoid em dashes and en dashes in Cinch source and comments.

## Status and tracking

- **Latest checkpoint and Stage 3 grid results:** [`CHECKPOINT.md`](CHECKPOINT.md)
- **Specification conformance matrix:** [`CONFORMANCE.md`](CONFORMANCE.md)
- **Self-hosting architecture and acceptance criteria:** [`design/self-hosting.md`](../design/self-hosting.md)
