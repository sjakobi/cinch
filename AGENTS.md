# Agent guidance

## Shipping and landing work

**Ship through the [CI integration train](.github/workflows/integration-train.yml).** When asked to land, merge or ship work, follow this sequence. Only the train advances GitHub `main`. Do not use `jws land`, push `main`, merge a PR directly or enable auto-merge. Respect requests to keep work local or stop at a PR.

1. **Start from published main.** Run `jj git fetch --remote origin`, then `jws new <lane> -r main@origin`. Work in that workspace. Check the lane diff against `main@origin` for unrelated changes, especially if local `main` has unpublished commits.
2. **Publish the lane.** Keep the applicable gates, including the fixed point, `cargo test --lib`, target set against the baseline, smokes and leak checks. Commit with `jj commit -m "..."`. After each passing increment, create or advance the lane bookmark with `jj bookmark set lane/<lane> -r @-` and run `jj git push --bookmark lane/<lane>`. Push only the lane. If jj reports a non-tracking bookmark, verify ownership before running `jj bookmark track lane/<lane>@origin` and retrying.
3. **Queue the PR.** Reuse the open PR from `lane/<lane>` to `main` or open one. Check that it is out of draft and points at the tested commit. Run `tooling/integration-train.sh board <PR_NUMBER>`, then `tooling/integration-train.sh status` to confirm `train:ready` and check recent runs.
4. **Choose the departure.** The scheduled train runs every four hours. For immediate landing, follow any run already covering the PR. Otherwise use `tooling/integration-train.sh dispatch` to run the full queue on all platforms. To limit an immediate run to specific PRs, add `--lanes 42,43`. Reserve `tooling/integration-train.sh dispatch --lanes 42,43 --mode dry-run --platforms linux` for diagnosis. A dry run can update labels and comments but cannot land work.
5. **Verify the result.** For a queue request, report the PR and queue state. For a landing request, follow the run and confirm the tested PR head reached GitHub `main` with `git fetch origin main` and `git merge-base --is-ancestor <tested-sha> FETCH_HEAD` before reporting success or cleaning up. A green run can skip a PR or defer the wave if `main` moved. Leave queued work for retry in that case. Preserve any divergent local commits.

For `train:conflict` or `train:failed`, inspect the run, fix the conflict, policy violation or failing checks in the lane, retest, push and board again. If blocked, report the PR, run and blocker. Keep the workspace until integration is confirmed and `jws rm <lane>` considers it safe.

## Definition of done

The self-hosted Stage 3 Cinch compiler (`compiler/`) is the authoritative compiler. Implementing a feature only in the Rust seed / Stage 0 bootstrap compiler (`seed/`) is never sufficient (unless the user explicitly asks for a seed-only experiment). Conversely, for `seed/`, we only care about compilation, syntax, checking soundness, and bootstrap compatibility working—performance optimizations no longer need to be implemented in or ported to `seed/`.

Specifically, before considering a compiler feature complete:

- **Self-hosted implementation:** Implement the full feature (surface parsing, name resolution, type/effect/verification checking, Core/IR optimizations and lowering, interface/manifest emission, and diagnostics) in `compiler/`, plus any `seed/runtime/` support needed by native binaries. Only port surface syntax, checking, or ABI changes to `seed/` when required to parse, typecheck, or bootstrap `compiler/` and the Cinch test corpus—do not duplicate performance optimizations in `seed/`.
- **Stage 3 fixed point:** Rebuild the bootstrap ladder and pass `tooling/bootstrap.sh check` (or `tooling/bootstrap.sh --seed-stage3 auto check` / `tooling/module-build.sh --fixpoint` inside a feature lane, followed by a full cold `tooling/bootstrap.sh check` on the `main` integration wave) so Stages 2 and 3 reach a verified fixed point (with all smokes, interface self-check, and changed-source probe passing).
- **Stage 3 test verification:** Route integration tests through `common::source_frontend` / `common::drive_with_profile` (never hardcoding Rust-seed-only entry points) and verify they pass directly against the Stage 3 self-hosted compiler via `tooling/run-stage-targets.sh --stage 3 ...`. Performance-optimization assertions (IR shape, allocation/reuse counts, specialization, devirtualization) target Stage 3; `seed/` only needs syntax, checking, and functional execution to work.

## Design principles

Before adding or changing a language feature, read [design/principles.md](design/principles.md).

## Tests and the Cinch corpus

Cinch programs must not be embedded in Rust test source: no raw strings,
escaped literals, `format!` templates, or `concat!` chunks. Cinch text in a
Rust test binary slows compilation and cannot feed the same program to the
self-hosted compiler.

- Put every program or template under `seed/tests/cinch/<suite>/<case>.cinch`.
  The suite is the test file's stem (or `src_<module>` for `#[cfg(test)]`
  unit tests in `seed/src/`); the case is the test or fixture name, with
  `_2`, `_3`, ... for additional cases in the same test.
- Load cases at run time with `common::cinch_corpus::source("suite", "case")`
  (`crate::cinch_corpus::source` inside `seed/src` unit tests). Render
  templates with `cinch_corpus::fill(&source(...), &[("name", value)])` and
  `{{name}}` placeholders in the `.cinch` file; keep no template inline.
  `source` and `fill` are not `const`: use an accessor function instead of a
  `const` item, and give a renamed `const` used in a format string a named
  format argument.
- Every standalone program a test checks or runs should carry a
  `-- expect:` comment (`check`, `refuse "needle" ...`, or `run N`) so
  `cargo test --test cinch_corpus` exercises it through the selected
  frontend. The seed runs by default; `CINCH_TEST_COMPILER` and
  `CINCH_TEST_INTERFACES` (set by `tooling/run-stage-targets.sh --stage 3`)
  select the bootstrapped compiler.
- Route checking, building, and running through `common::source_frontend::*`
  or `common::drive_with_profile`, never seed-only entry points, so the same
  test passes against both the seed and the Stage 3 compiler. Keep
  genuinely non-Cinch strings (JSON/TOML manifests, C/JS fixtures, LLVM IR,
  expected diagnostic needles) inline.

## Cinch coding style

Before writing or refactoring Cinch code (`compiler/`, `packages/stdlib/`, `packages/`, `examples/`), read [design/coding-style.md](design/coding-style.md). In particular: reuse `packages/stdlib/` instead of reinventing helpers, avoid sprawling `if-else` chains, rely on qualified modules rather than type-prefixed function/field/constructor names, use Haskell-style typeclasses (`Foldable`, `Functor`, `Semigroup`, etc.), `do` blocks (`OptionSequencing`/`ResultSequencing`), `$`, and combinators, choose `%0`/`%1`/`%aff`/`%many` multiplicities deliberately, prefer single grouped `let` blocks or `where` blocks over chained `let ... in` nesting, use instances and effects tastefully in `compiler/`, and verify that new abstractions lower to optimal Core/LLVM IR (or raise any uneliminated overhead to the user).

## Formal verification and TLA+-style state machines

Never write standalone or simulated `machine` / `refines` models that duplicate protocol or state-machine logic separately from the shipped implementation.

- **Single source of truth:** Extract the sans-I/O state-transition logic into an executable kernel module (following `Crypto.Tls.Kernel` and `Kafka.Client.Kernel`) that is wired directly into **both** the actual shipped runtime implementation and the `machine` / `refines` specifications.
- **Proofs over real code:** Attach `by bv_decide`, refinement, and dependent-type proofs directly to those shipped kernel/runtime functions, and include a negative mutation test verifying that breaking a real runtime guard fails compilation.
- **Uncapped Stage 3 parity:** Verify `machine` models under `CINCH_MODEL_FAIL_ON_CAPPED=1` on both the Rust seed and the Stage 3 self-hosted compiler.

## Website work

Before changing the Cinch website, read [website/AGENTS.md](website/AGENTS.md). It routes to the detailed [design handbook](website/design/design-handbook.md) and [inspiration atlas](website/design/inspiration-atlas.md), including the user's archived images, source links, and design decisions.

Open the relevant visual references before interpreting or extending the aesthetic. Preserve the selected typography, material language, bold composition, and reading-page themes unless the user's current request changes them. Consult the website instructions for implementation ownership and verification.

These website-specific notes apply to site work. Keep unrelated compiler, bootstrap, tooling, and deployment changes intact when working on the site.

## Compiler module architecture & design hygiene

Before adding a pass, subsystem, or >150 lines to `compiler/`, read [compiler/AGENTS.md](compiler/AGENTS.md). Every compiler change must uphold these structural invariants (enforced by `tooling/check-compiler-layout.sh`):

- **Separate data contracts from engines:** Never bundle IR/contract types with solvers, evaluators, or code generators. Downstream subsystems import `*.Syntax`, `*.Types`, or `Cinch.Elaboration` — never an engine module (`Infer.*`, `Core.Grind.*`, `PrimVerify.Verify`, `RuntimeIr.Expr`) just to read a record or constant.
- **No layer inversions or mega-facade imports:** Backend and export modules (`RuntimeIr.*`, `Export.*`, `Object`, `Mutate`, `Ir`) must never depend on `Infer.*` or `Check`. Type/Core/IR modules must never depend on the full parser (`Parse.Decl`/`Parse.Expr`) — use `Parse.Type` (`parse-scheme`) or `Builtin.Names`. `Foreign`, `Layout`, and `Infer.*` must never depend on `Tv.*` (`verify-codegen`). Internal compiler modules must never import legacy `export module` facades (`Cinch.Core`, `Cinch.Infer`, `Cinch.RuntimeIr`, `Cinch.PrimVerify`).
- **Design passes to be pure, per-item, and query-friendly:** Write checking, proof, optimization, and emission passes as pure functions over a single `DefId` / `CoreDefinition` taking immutable `Share` environments, merging outputs in deterministic source/key order. Never thread unnecessary global mutable counters or cross-function state that blocks `parMap`, pipelined headers, or Salsa-style red-green memoization.
- **Respect `LoweringScope` in every optimization & lowering pass:** Never let defunctionalization, LSS/lambda-web devirtualization, polyvariant specialization, CPR/WW, or inlining cross a boundary forbidden by `LoweringScope` (`LoweringLocal` = single `DefId` uniform ABI, `LoweringModule` = opaque module exports, `LoweringWhole` = closed-world cross-module/package). Local body edits must never invalidate downstream `.o` files in `local` or `module` scope.
- **Never weaken proofs, refinements, or contracts across incremental caches:** Proof-bearing items (`proof`, `spec`, `law`, `rewrite`, `prim`, `machine`, `refines`, `contract`, `corec`) must expose `item_sealed_fact` (statement + seal status + trust receipt), `Transparent` items (`total`, `refine`, `spec`, `type family`, `stage`, `machine`) must expose their span-free body in the contract, and all verification/refinement/ownership/`#[fip]`/`#[alloc]` checks must run *before* `LoweringScope`. Incremental caching is strictly advisory and must never drop or loosen an invariant.
- **Keep modules small and focused:** Target **400–1,500 LOC** per module (hard ceiling **2,000 LOC** for new/edited modules; **2,600 LOC** only for irreducible mutual-recursion cores like `Infer.Expr`). Existing monoliths are ratcheted in `tools/cinch-tooling/src/layout.rs`; if a feature pushes a module past its budget, **split out a cohesive submodule first** rather than appending to an existing file.
- **Keep dependency closures narrow:** Remember `module_build` hashes every module's *entire transitive dependency closure* into its cache key. Use explicit import lists across subsystems, aim for **≤ 12 direct `Cinch.*` imports** on non-driver modules, and never pull a heavy solver or codegen module for a small helper or string constant.
- **Preserve the `CheckedProgram` authority seal:** Keep `CheckedProgram`'s constructor private to `Cinch.Check`. Backend modules accept `Program` + `Elaboration`; only the thin top-level gate (`Cinch.Backend` / `Cinch.Pipeline`) unwraps `CheckedProgram`.
- **Avoid mega-functions:** Do not grow monolithic multi-hundred-branch functions (which spike Stage 1 peak RSS and Clang compile times); decompose dispatch tables by opcode/feature family.

## Workspaces and parallel lanes

The repository is a colocated jj and git repository. Parallel work happens in jj workspaces, one per lane, never in the main checkout.

- Keep the main checkout (`designing-a-safe-language`) free of lane edits. Its local `main` may differ from GitHub.
- Every lane gets its own workspace as a sibling directory, made with `jws` (`~/.local/bin/jws`): `jws new <lane> -r main@origin` creates `../dasl-<lane>` on the fetched GitHub base. A lane is one agent, one stage-chain build, or one frozen test snapshot. Use `jws list`, `jws path <lane>`, `jws log <lane>`.
- Agents in a lane: your tools may start in the main checkout. Use absolute paths under your lane (`/Users/ian/Code/personal/dasl-<lane>/...`) for every read, edit and command, or `cd` into the lane first. A relative path edits the main checkout and leaks into every other lane's integration.
- Build outputs live inside the tree (`seed/target`, `build/bootstrap`, `build/modules`), so each lane has its own isolated working outputs, while content-addressed caches (pin-keyed `stage0`/`library-provider`, per-module `layer.cpk`/`.o` cache, LLVM `.o` cache, PGO profiles, the latest verified Stage 3 N-1 seed, and the seed's checked base library) are shared automatically across lanes via `CINCH_SHARED_CACHE` (default `~/.cache/cinch-bootstrap`; disable with `--no-shared-cache` or `CINCH_SHARED_CACHE=0`).
  - The checked base library cache (`base-check` bucket, `seed/src/base_cache.rs`): seed `cinch check`/`build`/`run` keep the checker state of the base library after checking it, keyed by the base's bytes, the seed binary, the `CINCH_*` environment and the target and checker settings, and later invocations with the same key start from it instead of re-checking `packages/stdlib` (about 4.8 s to 1.4 s per debug-build invocation). Turn it off alone with `CINCH_BASE_CACHE=0`; `CINCH_DEBUG_BASE_CACHE=1` logs each hit, miss, store, and the reason a program checks the base inline instead (a module named like a base module, WIT adapters, package objects, an orphan instance of a base class, and the like). A damaged entry is a miss and is rewritten. Stage 3 does not use it.
  - The base library artifact (`base-artifact` bucket, `seed/src/base_artifact.rs`): the base package built once into package-object form (`base.o`, `base.ll`, the CINCHPK1 `build/package.cpk` with one interface per base module and the package execution metadata), keyed by the base's bytes, the seed binary, the target profile and the `CINCH_*` environment, built on a miss and verified on every lookup. Seed `cinch build`/`run` of an ordinary native program link the base units the artifact defines from `base.o` instead of emitting them again; the program's own specialisations of base code are private copies. The base is still checked from source in every compile (the checker cannot yet start from interfaces). `cinch base-artifact` builds or finds the host artifact and prints its directory; `CINCH_BASE_ARTIFACT=0` turns linking from it off; `CINCH_DEBUG_BASE_ARTIFACT=1` logs each hit, miss, store and rebuild.
  - Inspect or prune the shared cache when disk usage grows: `tooling/bootstrap.sh cache status` shows usage by bucket; `tooling/bootstrap.sh cache gc` (default: 14-day age limit and 8 GiB cap, LRU eviction, supports `--max-gb N`, `--max-mb N`, `--max-age-days D`, `--dry-run`) removes stale pins, old `.o` files, dangling `module-cache` entries, older PGO profiles, and least recently used `base-check` entries and `base-artifact` directories while keeping the current checkout's active pins and latest Stage 3 N-1 seed; `tooling/bootstrap.sh cache clear` wipes the entire shared cache.
- **Never bump lockfiles or telemetry baselines inside feature lanes.** `compiler/pins/stage0.lock.json`, `compiler/pins/library-provider.lock.json`, and `compiler/evidence/other/bootstrap-telemetry-baseline.json` are `main`-only integration updates.
  - Keep `stage0.lock.json` frozen across normal features; bump it only on explicit bootstrap epochs when `compiler/` needs a new `seed/` language/ABI capability. Note that `seed` loads `packages/stdlib/cinch-base.cinchpkg` and base prelude modules from disk at runtime (`CINCH_BASE` / sysroot / repo tree) instead of `include_str!`-embedding them into the Rust binary.
  - If a lane changes `packages/stdlib/` or `seed/runtime/` and needs Stage 3 tests to see the new base library before landing, build an ephemeral local base artifact (`cinch-build-base-artifact` + `--library-artifact`) instead of editing `library-provider.lock.json`.
  - Use `tooling/bootstrap.sh add-roots <requested-roots.json>` when new base library roots are required (or `--into compiler/pins/module-object-roots.json` for `discovered-roots.json`); run `tooling/setup-git-drivers.sh` once per clone to enable automatic conflict-free 3-way set merges on `compiler/pins/*-roots.json`.
- **Per-module `.o` compilation across all stages; N-1 in lanes and cold ladder on `main` integration waves.**
  - Stages 1, 2, and 3 compile per-module `.o` files (Stage 0 -> Stage 1 via `emit-ir --per-module` / per-module IR splitting; Stages 2 and 3 via `cinch_bootstrap::module_build` parallel DAG `--emit-object` + `modules.json` receipts, with no `compiler.cinch` string bundling or synthetic `CompilerSource` imports).
  - For fast inner-loop compiler edits in a lane, run `tooling/module-build.sh` (reuses unchanged modules and `.o` files from `CINCH_SHARED_CACHE`, then test with `tooling/run-stage-targets.sh --compiler build/modules/cinch ...`), or `tooling/module-build.sh --fixpoint` for a parallel per-module self-hosting fixed-point check.
  - For full Stage 3 receipt parity (with PGO, smokes, interface self-check, and changed-source probe) in a lane, run `tooling/bootstrap.sh --seed-stage3 auto check` (skips Rust Stage 0 and Stage 1, reuses cached per-module artifacts and PGO profiles).
  - The integration train runs the full cold `tooling/bootstrap.sh check` (Rust Stage 0 -> 1 -> 2 -> 3) on the combined wave. Keep the lane gates above.
- Do not run `jj op restore` or `jj undo` in the main checkout while lanes are running.

## Debugging

- **Do not use or trust `lldb` on this machine.** `lldb` is unreliable/unusable in this environment and can hang or mislead. Debug native binaries and codegen issues using direct print/log instrumentation, `cinch emit-ir` / `cinch core emit`, `CINCH_RC_DEBUG=1 CINCH_LEAK_CHECK=1`, or targeted minimal reproducer tests instead.

## Bootstrap telemetry & regression thresholds

Each newly built bootstrap stage emits sibling telemetry without modifying `stage.json`'s `inputs` cache keys:

- `build/bootstrap/stage<N>/telemetry.json` (`schema: 1`): per-stage `host`, `config`, `totals` (`wall_ms`, `user_cpu_ms`, `sys_cpu_ms`, `peak_rss_bytes` via `wait4` / `rusage`), per-step `steps`, `artifacts_bytes` (`cinch`, `cinch.ll`, `compiler.ll`, `base.cpk`, `compiler.ll.cpk`, `compiler.shard*.o`), and `ir_stats` (`define_count`, `global_count`, `max_fn_bytes`, `max_fn_name`, `pgo_hash_mismatch_warnings`).
- `build/bootstrap/telemetry.jsonl`: append-only one-line JSON summaries across stage builds, plus a one-line console summary (`stage<N> telemetry: wall ... | cpu ... | rss ... | ll ... | cpk ... | bin ...`).
- Regression warnings: if `compiler/evidence/other/bootstrap-telemetry-baseline.json` exists, `cinch-bootstrap` emits `telemetry WARNING:` lines when `compiler.ll`/`cinch.ll` grows > +25%, `ir_stats.max_fn_bytes` exceeds 5 MiB, `base.cpk`/`compiler.ll.cpk` grows > +25%, `totals.peak_rss_bytes` grows > +30%, or `totals.user_cpu_ms + totals.sys_cpu_ms` grows > +20%.
