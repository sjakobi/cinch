# Compiler module design & organization guide

This guide governs how code in `compiler/` is structured so per-module parallel builds (`tooling/module-build.sh`, Stages 2–3), function-level `parMap` / query-driven compilation, and incremental rebuilds stay fast, deterministic, and maintainable.

## 1. The layering model (strict DAG, no inversions)

Modules are named by their relative path under `cinch/` (e.g. `cinch/runtime-ir/expr`) and belong to one of six layers. Imports may only point **strictly downward** (or within the same subsystem following an acyclic order):

| Layer | Purpose | Examples | Must NOT import |
| --- | --- | --- | --- |
| **L0: Foundation** | Spans, JSON/bytes, canonical names, target profiles, diagnostics | `cinch/packed-body`, `cinch/document`, `cinch/builtin/names`, `cinch/ast`, `cinch/report`, `cinch/target`, `cinch/parallel`, `cinch/runtime-abi` | Parsers, type-checker, Core, solvers, backend |
| **L1: Surface & Syntax** | Lexing, fixities, parsing, macro expansion, name resolution, interface loading | `cinch/parse/*`, `cinch/expand`, `cinch/resolve/*`, `cinch/load` | `Infer.*`, `RuntimeIr.*`, `Tv.*`, `PrimVerify` solvers |
| **L2: Type & Core Contracts** | Stable IR definitions & pure accessors only | `cinch/nominal`, `cinch/type/*`, `cinch/core/syntax`, `cinch/core/ops`, `cinch/prim-verify/types`, `cinch/foreign`, `cinch/layout`, `cinch/elaboration` | `Parse.{Expr,Decl}`, `Core.Grind.*`, `PrimVerify.Verify`, `Tv.*`, `Infer.*`, `RuntimeIr.*` |
| **L3: Analysis, Solvers & Core Opts** | Independent parallel passes over Core/Types | `cinch/type/subst`, `cinch/core/{proof-scope,grind,reduce,bytes}`, `cinch/prim-verify/*`, `cinch/core/eval*`, `cinch/ownership`, `cinch/partial-eval/*`, `cinch/ad*`, `cinch/typing/*`, `cinch/vector-memory*` | `Infer.*`, `Check`, `RuntimeIr.*`, `Pipeline.*` |
| **L4: Elaboration & Backends (PARALLEL!)** | Sibling lanes meeting only at `cinch/elaboration` | **Lane A:** `cinch/infer/*` -> `cinch/check`<br>**Lane B:** `cinch/runtime-ir/*`, `cinch/export*`, `cinch/object`, `cinch/mutate`, `cinch/ir`, `cinch/stage-eval`, `cinch/test-runner`, `cinch/bench-runner`<br>**Lane C:** `cinch/tv/*` (`verify-codegen`) | Lane B must NOT import Lane A; Lane A must NOT import Lane B or Lane C |
| **L5: Orchestration, Query DB & CLI** | Unwraps `CheckedProgram`, runs `cinch/query` / `--serve-workspace` / CLI | `cinch/backend`, `cinch/query`, `cinch/pipeline/*`, `cinch/lsp` | Nothing in L0–L4 may import L5 |

## 2. Decision rules for placing new code

When adding a new feature, pass, or helper, run through this checklist **before editing**:

1. **Is it a new compiler pass, check, optimization, or verification stage?**
   → Create a **new module** (`cinch/<subsystem>/<feature>.cinch`) instead of appending to an existing driver/monolith. Wire it in at the narrowest call site.
2. **Does another subsystem need a type, constant, or small predicate from this module?**
   → Move that type/constant into the subsystem's **contract module** (`cinch/core/syntax`, `cinch/*/types`, `cinch/builtin/names`, `cinch/elaboration`, `cinch/runtime-ir/discovery`, `cinch/runtime-ir/cache`) rather than adding a cross-subsystem import to an engine module.
3. **Will this edit push a module over 1,500 LOC (soft) or 2,000 LOC (hard)?**
   → Stop and extract a cohesive submodule first (ideally in a preparatory commit or cleanly separated in the same lane). Existing >2,000 LOC monoliths are ratcheted in `tools/cinch-tooling/src/layout.rs` so they cannot grow further.
4. **Does adding an import widen the module's transitive closure significantly?**
   → Check what you actually use from the imported module. If you only need 1–3 constants, a data type, or a small pure helper, extract a leaf contract rather than importing a heavy module.
5. **Am I tempted to import a top-level facade (`cinch/core`, `cinch/infer`, `cinch/runtime-ir`, `cinch/prim-verify`)?**
   → **Never** do this from inside `compiler/cinch/**/*.cinch`. Facades exist solely as backward-compatible entry points for external/rung programs (`compiler/programs/Run.*.cinch`). Always import the exact submodule directly.

## 3. Query-friendly, function-parallel & sound pass design

To keep intra-module `parMap`, `LoweringScope`, and Salsa-style `DefId` query memoization fast and sound:

- **Signature vs. body separation:** Checking a function body (`item_body_core`) must depend only on callee *signatures* (and explicitly `Transparent` `total`/`refine`/`spec`/`stage` bodies), never on arbitrary sibling runtime bodies.
- **Proof, refinement & contract soundness:** Proof-bearing items (`proof`, `spec`, `law`, `rewrite`, `prim`, `corec`) must expose `item_sealed_fact` (statement + seal status + trust receipt). All verification, refinement, ownership, `#[fip]`, and `#[alloc]` checks run strictly *before* `LoweringScope` optimizations.
- **Respect `LoweringScope`:** Never let defunctionalization, LSS/lambda-web devirtualization, polyvariant specialization, CPR/WW, or inlining cross a boundary forbidden by `LoweringScope` (`LoweringLocal` = single `DefId` uniform ABI; `LoweringModule` = opaque module exports; `LoweringWhole` = closed-world cross-module/package).
- **Per-item pure workers + deterministic merge:** Take an immutable, `Share`-safe read-only context + one item (or chunk), use item-local fresh IDs (renumbered deterministically during merge, as in `cinch/runtime-ir` renumbering and per-definition `Store` numbering), and merge outputs in canonical source/key order. Output must remain byte-identical for any `-j N`.
- **Span-insensitive identity:** Never embed raw byte offsets or line numbers into cached fingerprints or contract hashes (follow `cinch/incremental.strip-source-spans`) so comment/whitespace edits hit early cutoff.
- **Never couple global mutable state across functions:** Avoid threading a single sequential accumulator across all definitions in a module when a map-reduce (parallel worker + ordered fold) works.

## 4. Handling mutual recursion without recreating god-modules

Cinch modules must form an acyclic import DAG (`module_build` rejects cycles). When splitting a large module:

- **Keep small, tight mutual-recursion cores together** (e.g., `Parse.Expr`, `Infer.TypeConv`, `Infer.Expr` ≤ 2,600 LOC) rather than contorting them into unreadable indirection.
- **Break large cross-feature cycles via explicit hook records** (e.g., `EmitHooks` in `RuntimeIr.*` passing `emit-term` / `emit-call` / `request-demand`), so feature lowering passes (`Case`, `Handler`, `Trmc`, `Par`, `Array`, `Foreign`) live in independent parallel modules. Always verify hook-record splits with `tooling/bootstrap.sh --seed-stage3 auto check` and `bench-compiler` so closure devirtualization / PGO inlining leaves zero runtime regression.
- **Never resolve a cycle by merging two subsystems back into one file.** Find the data type or callback seam that breaks the cycle cleanly.

## 5. Import, export, and function-size hygiene

- **Explicit import lists:** Prefer `import cinch/foo (TypeA, fn-b)` across subsystem boundaries so accidental coupling is obvious in review and diffs.
- **Minimal exports:** Export only the module's public contract—keep internal helpers private so body-only edits preserve `iface_hash` and `delta` (giving downstream 100% cache hits in `module_build`).
- **Break up giant pattern-match / dispatch functions:** A single huge function (like an all-opcodes folder or giant AST encoder) inflates per-function LLVM IR (`max_fn_bytes` in `telemetry.json`) and hurts Clang parallelism and Stage 1 RSS. Dispatch to small per-family helper functions (e.g. arithmetic / bitwise / shift / compare / float).
- **Root pins:** When moving exported functions between modules, run `tooling/module-build.sh` and check `<out>/discovered-roots.json`; update `compiler/pins/module-object-roots.json` via `tooling/bootstrap.sh add-roots` if any new cross-module specialization roots are needed.

## 6. Verification before finishing a compiler lane

1. `tooling/check-compiler-layout.sh` — verifies layout, layer rules, no internal facade imports, and module size budgets.
2. `tooling/module-build.sh --fixpoint` — fast parallel per-module build + self-hosting fixed-point check.
3. `tooling/bootstrap.sh --seed-stage3 auto check` — full Stage 3 receipt/PGO/smoke parity check.
