# Native `cinch lint` & `cinch fix`: Architectural Deslopping, Law-Aware `hlint`, and AI-Slop Guardrails

**Status:** Active Design & Implementation Specification (builds on [`relational-metaprogramming-proposal.md`](relational-metaprogramming-proposal.md), [`surface-syntax-v2-proposal.md`](surface-syntax-v2-proposal.md), [`cli-hierarchy.md`](cli-hierarchy.md), [`hlint-catalog.md`](hlint-catalog.md), and [`formatter.md`](formatter.md)).

---

## 1. Executive Thesis: Bridging Cinch's Two Halves

[`deslop-please`](https://github.com/deterministic-machines/deslop-please) demonstrates three high-leverage ideas for architectural quality:
1. **Ousterhoutian structural metrics** (*deep modules, narrow interfaces*, bounded by Miller's `HELD_IN_MIND = 7`) rather than bikeshedding formatting.
2. **Visual topology diagnostics ("Pictures")**—box-drawing cycle cuts, field-leak fan-out trees, and shown-vs-hidden depth bars that tell a human or agent *where the abstraction boundary is broken*.
3. **A monotone debt ratchet** keyed by semantic identity (with subset matching so *shrinking* a cycle never fails CI) paired with **first-principles anti-gaming guidance** so coding agents fix architecture holistically instead of hiding symptoms.

Cinch leapfrogs `tree-sitter`-based linters and untyped AST linters (`hlint`) by connecting its **two native compiler subsystems**:

| Subsystem | Compiler Modules | What It Provides |
| --- | --- | --- |
| **Convergent Relational `meta` Engine** | `seed/src/meta_*.rs`, `compiler/cinch/meta/*`, `packages/stdlib/meta/*` | Whole-program types, fields, exports, instances, effects, Perceus allocations (`meta/fn-allocs`), call/HOF/effect dispatch (`meta/calls`, `meta/param-calls`, `meta/effect-ops`), Core SSA/CFG/guards (`meta/core-*`), verification assumptions (`meta/assumptions`, `meta/machines`), and SARIF `shortest-witness` provenance. |
| **Exactprint + Identity-Verified Codemod & Formatter Engine** | `compiler/cinch/exactprint/*`, `compiler/cinch/fmt/*`, `compiler/cinch/library/*`, `compiler/cinch/refactor/*`, `seed/src/fmt/*` | Byte-preserving `ExactEdit` over `ConcreteFile` CST nodes, lossless `TriviaMap` comment attachment, Wadler-Lindig fragment formatting, collision-free import qualification & narrowing (`choose-qualified`, `free-alias`), and post-edit `check-identities` + Step-3 re-typecheck verification. |

**Unifying rule:** Every check—Ousterhoutian architecture (`arch/*`), interprocedural runtime hazards (`perf/*`, `sql/*`, `test/*`), algebraic/style idioms (`idiom/*`), and AI-slop guardrails (`slop/*`)—is a declarative check over converged `meta/*` + demand-driven `meta/cst-*` tables. Rules with mechanical fixes emit **structured `CodemodFix` operations** verified by `cinch/refactor` + `cinch/fmt`; rules requiring design judgment carry **`FixPolicy::Architectural`**—refusing mechanical `cinch fix` and emitting **structural `DiagPicture` diagrams** + **ratcheted `.cinch-lint.baseline` keys** instead.

---

## 2. Four Rule Pillars

### 2.1 Pillar 1: Architecture & Deep Modules (`arch/*` — Ousterhout / `deslop-please` + Frontiers)

| Rule code | What it detects in Cinch | `DiagPicture` | Policy |
| --- | --- | --- | --- |
| `arch/sibling-cycle` | Sibling modules forming an import/call SCC (`meta/imports` / `meta/deps`) without `#![module-scc("reason")]`, highlighting the **minimum-weight call/type edge** to cut. | `PicCycle` | `Architectural` |
| `arch/tangle` | Strongly connected components of definitions (`meta/deps` over types + functions) spanning `> 1` module without `#![module-scc]` or exceeding `HELD_IN_MIND = 7` items. | `PicCycle` | `Architectural` |
| `arch/field-leak` | Non-DTO `data` records whose home module defines domain operations / keeps invariants internal, yet external modules project (`r.field`) or record-update (`{ ..r, field = x }`) fields directly instead of using narrow functions or an `opaque` type. Passive wire/config records (`deriving (ToJson, FromJson)` with no home-module operations) are excluded. | `PicSpread` | `Architectural` |
| `arch/shallow-module` | Modules whose externally referenced working functions (`shown > 7`) equal or exceed hidden internal working functions (`hidden <= shown`), excluding `instance` methods and 1-call pass-through wrappers. | `PicDepthBars` | `Architectural` |
| `arch/internal-frontier` | Imports of `<a>/internal/**` modules from outside `<a>/**` and test modules (unless explicitly granted in `lint-rules/*.cinch`). | — | `Architectural` |
| `arch/missing-export-list` | Non-`Main` modules lacking an explicit `export` declaration ([`coding-style.md` §8](coding-style.md)). | — | `Suggested` |
| `arch/wide-import-closure` | Non-driver modules exceeding `12` direct intra-package imports or importing re-export mega-facades. | `PicDepthBars` | `Architectural` |
| `arch/long-module` & `arch/wide-directory` | Files exceeding `2,000` LOC or directories holding `> 15` immediate entries (`meta/files`). | `PicBar` | `Architectural` |

### 2.2 Pillar 2: Semantic Performance, Resource Scopes, & Test Hazards (`perf/*`, `sql/*`, `test/*`)

- **`perf/n-plus-one`:** Loops or HOF traversals (`list/map`, `foldable/for-each`, `traversable/traverse`, optics `over .[]` via `meta/param-calls { in_loop = True }`) whose callback transitively calls `#[db-query]` / `#[rpc]` or performs `[Db]`, `[Http]`, or `[Fs]` effects.
- **`perf/quadratic-concat`:** `String`, `Bytes`, or `List` accumulators updated via `acc <> chunk` inside a self-recursive loop instead of `data/string/Builder` / `data/bytes/build`.
- **`perf/quadratic-nub`:** `list/nub` (`O(N^2)`), steering to `hash-nub` from `data/list/distinct` (`O(N)`) for element types with `Hash`.
- **`perf/hoist-guard-out-of-resource-scope`:** Pure `pure x` bodies or pure `when` / `unless` / `foldable/for_` guards inside `#[resource-scope]` calls (`db/transact (when b act)` → `when b (db/transact act)`), avoiding empty transactions and pool/lock contention.
- **`perf/uneliminated-abstraction`:** Unspecialized dictionary calls or unexpected Perceus heap allocations (`meta/fn-allocs`) inside `#[hot-path]` or `#[fip]` functions.
- **`sql/use-exists-over-get` & `sql/null-equality-trap`:** `is-some <$> db/get id` → `db/exists id`, and SQL `NULL` equality (`== None` / `/= None` in SQL DSL queries) → `sql/is-null`.
- **`test/real-clock-or-sleep` (`time-in-test`):** Tests calling wall-clock/sleep primitives instead of deterministic virtual clocks (`PicCallTree`).
- **`test/no-focused-test` & `test/no-test-module-imports`:** Hard error in CI on leftover focused tests (`#[test(focus)]` / `focus`), and ban on non-runner modules importing `*_test` / `*Spec` modules.

### 2.3 Pillar 3: Wholesale Law- & Strictness-Aware `hlint` (`idiom/*` — Auto-Fixable)

See [`hlint-catalog.md`](hlint-catalog.md) for the complete mapping of all 21 upstream `Hint/*.hs` AST passes and all 28 `data/hlint.yaml` rule groups, guarded by Cinch's **strictness (`is-pure`), Perceus `%1` linearity (`%many`), total-`Ord` (`NaN`-aware), and `[lints.style]` house-style preservation** (`|>` vs. `$` vs. `compose`).

### 2.4 Pillar 4: AI-Slop Guardrails (`slop/*` — Semantic & Anti-Gaming)

| Rule code | Pattern caught | Detection & Policy |
| --- | --- | --- |
| `slop/sentinel-swallow` | Silent fallback literals (`Err _ -> 0`, `None -> ""`, `Err _ -> Ok empty`) swallowing errors in domain logic. | `meta/core-exprs` `Case` on `Result`/`Option` discarding error payload for a zero/empty literal (`Architectural`). |
| `slop/catchall-closed-adt` | Wildcard `_ -> ...` collapsing `>= 2` constructors of a closed sum type (`>= 3` variants, not `#[non-exhaustive]`). | `meta/cst-nodes` + `meta/elab-info` (`Architectural` / `Suggested` constructor-arm expansion). |
| `slop/passthrough-wrapper` | Trivial 1-line getters/setters/forwarders added to hide `arch/field-leak` or inflate `hidden` depth in `arch/shallow-module`. | Single-projection / 1-to-1 forwarder in `meta/core-exprs`; excluded from `working` depth and flagged when exported (`Architectural`). |
| `slop/impure-kernel` | Declaring `[IO]` / `[MVar]` on functions whose `meta/fn-effects` perform zero operations of that effect, or inside `#![pure-kernel]` modules. | `SafeAuto` (unused effect removal) / `Architectural`. |
| `slop/totality-dodge` | Unused `#[diverges]` on non-recursive/non-looping functions, or new `meta/assumptions` (`Sorry`, `Axiom`, `PrimAssumed`, `CappedModel`). | Hard `Error` in CI / lane diff gates. |
| `slop/unwired-machine` | `machine` actions never called by shipped runtime code, or runtime state mutations bypassing verified kernel actions. | `meta/machine-actions` ⋈ `world/meta/calls` (`Error`). |
| `slop/stringly-error` & `slop/bool-blindness` | Exported library functions returning `Result String a` or taking `>= 2` bare `Bool` parameters. | `meta/functions` scheme inspection (`Architectural`). |
| `slop/reinvented-stdlib` | Raw ASCII byte-range ladders (`b >= 48 && b <= 57`) instead of `data/char` predicates. | `meta/core-exprs` range-comparison matcher (`Suggested`). |
| `slop/leftover-debug-output` | `data/trace/*` or raw `io/print` / `io/put-line` inside library/service modules outside `Main`/CLI/REPL. | `meta/calls` (`Architectural`). |
| `slop/structural-clone` | Alpha-equivalent 25+ node AST subtrees duplicated across 3+ sites. | Canonical subtree digest over `meta/core-exprs` (`Architectural`). |

---

## 3. Diagnostic Pictures, Verified Fixes, and Un-Gameable Baselines

### 3.1 `DiagPicture` Topologies
`compiler/Diagnostic` supports four box-drawing structural pictures (`cinch/report/picture`):
- `PicCycle`: directed dependency cycle with heavy highlight (`┌─▶` / `┃`) on the minimum-cut edge.
- `PicSpread`: `OwnerType.field ◀━┳━ count module` fan-out tree + sibling leaked fields + kept private fields.
- `PicDepthBars` / `PicBar`: proportional Unicode bar chart against cognitive/size thresholds (`HELD_IN_MIND = 7`, `2,000` LOC).
- `PicCallTree`: repeated/clock/effect call fan-out sorted by frequency.

### 3.2 Governance: `lint-rules/*.cinch`, `forbid_inline_allow`, & `.cinch-lint.baseline`
1. **Team-owned `lint-rules/*.cinch`:** Auto-discovered per workspace/package so domain teams own boundary rules under `.github/CODEOWNERS`.
2. **`package.toml` `[lints]` & `[lints.style]`:**
   - `forbid_inline_allow = ["arch/*", "slop/*"]` rejects inline `#[allow(...)]` for architectural and slop rules (`E-LINT-FORBIDDEN-ALLOW`), routing debt waivers exclusively through `.cinch-lint.baseline`.
   - `require_allow_reason = true` requires `#[allow(code, reason = "...")]` on locally allowable rules, and `idiom/unused-allow-lint` flags stale suppressions.
3. **Subset-monotone `.cinch-lint.baseline`:**
   - Sorted `<lint-code> <semantic-key>` lines (no line numbers).
   - Shrinking an allowed cycle/tangle `{A, B, C}` to `{A, B}` passes via subset coverage (`covers`); `cinch lint --ratchet` tightens the file monotonically; `cinch lint --diff main..@` rejects any new debt or trust assumption in feature lanes.
