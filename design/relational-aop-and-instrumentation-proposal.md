# Relational AOP, Auto-Instrumentation, and Safe Function Wrapping Proposal

**Status:** Draft 0.3 Companion Design Specification (builds on [`relational-metaprogramming-proposal.md`](relational-metaprogramming-proposal.md) and [`surface-syntax-v2-proposal.md`](surface-syntax-v2-proposal.md)).

---

## Table of Contents

1. [Motivation: Why Traditional AOP & Monkey-Patching Fail](#1-motivation-why-traditional-aop--monkey-patching-fail)
2. [Core Primitive: The `compiler/WrapFn` Writable Table](#2-core-primitive-the-compilerwrapfn-writable-table)
3. [Three Soundness Tiers (`Observe`, `Around`, `MockReplace`)](#3-three-soundness-tiers-observe-around-mockreplace)
4. [Type, Effect, Linearity (`%1`), and Verification Invariants](#4-type-effect-linearity-1-and-verification-invariants)
5. [Composition Order, Conflicts, and Re-entrancy](#5-composition-order-conflicts-and-re-entrancy)
6. [Compilation & Separate-Compilation ABI (Zero-Overhead Inlining + Linker Wrapping)](#6-compilation--separate-compilation-abi-zero-overhead-inlining--linker-wrapping)
7. [Security, Permissions, and LSP Transparency (Zero Invisible Magic)](#7-security-permissions-and-lsp-transparency-zero-invisible-magic)
8. [End-to-End Walkthroughs](#8-end-to-end-walkthroughs)
9. [Diagnostic Catalog & Implementation Milestones](#9-diagnostic-catalog--implementation-milestones)

---

## 1. Motivation: Why Traditional AOP & Monkey-Patching Fail

Teams repeatedly reach for Aspect-Oriented Programming (AspectJ), bytecode agents (Java/JVM OpenTelemetry agents), or dynamic monkey-patching (Python `unittest.mock.patch`, Ruby `alias_method_chain`) to solve genuinely cross-cutting concerns:

- **Auto-instrumentation & observability:** OpenTelemetry spans, Prometheus histograms, structured logging, slow-query tracing, and continuous profiling across every HTTP route, RPC handler, and database call—without hand-wrapping 400 functions.
- **Cross-cutting policies:** auth/RBAC enforcement on `#[auth Admin]` routes, automatic retry/timeout/circuit-breaker wrappers on `#[external-rpc]` calls, memoization caches, and rate limiting.
- **Testing & fault injection:** monkey-patching a clock, database driver, or external HTTP client in tests, or injecting deterministic chaos faults (`Err Timeout`) across `[IO r]` boundaries.

Traditional AOP and monkey-patching earned a bad reputation for four concrete reasons—all four of which Cinch's **convergent relational spreadsheet** fixes structurally:

| Traditional AOP / monkey-patching flaw | How Cinch relational wrapping solves it |
| --- | --- |
| **1. Fragile regex pointcuts** (`execution(* com..*Service.*(..))`) that break on renames and know nothing about types, effects, or dataflow | **Typed relational pointcuts:** ordinary `meta rule` `do` queries over `meta/functions`, `meta/attrs`, `meta/effects`, `meta/calls`, `Route`, and `TouchesPii` |
| **2. Invisible "spooky action at a distance"** — reading a function hides what actually runs | Explicit `.cinchpkg` `"wrap"` capability opt-in + **live LSP CodeLenses & badges** showing the exact wrapper chain and `DerivationTrace` on every wrapped function (§7) |
| **3. Silently breaks purity, types, linearity, or proofs** | Three strictly enforced **Soundness Tiers** (`Observe`, `Around`, `MockReplace`) checked by Cinch's type, effect, Perceus ownership, and proof checkers (§3–§4) |
| **4. Runtime proxy / reflection overhead & non-deterministic order** | **Compile-time Core IR / linker wrapping** with constant-folded metadata and full LLVM inlining; relative `outer_of`/`inner_of` + `compiler/WrapOrder` DAG composition with mandatory ordering on non-commuting `Around` pairs (§5–§6) |

---

## 2. Core Primitive: The `compiler/WrapFn` Writable Table

No new AOP sub-language or runtime proxy mechanism is needed. Wrapping functions is simply **one more writable compiler table** in the `compiler/` namespace:

```cinch
compiler/WrapFn = {
  target: Symbol,                -- function, instance method impl, or effect handler impl to wrap
  wrapper: Symbol,               -- advice function (or polymorphic/macro wrapper template)
  mode: WrapMode,                -- Observe | Around | MockReplace
  outer_of: List Symbol,         -- wrappers this row must run OUTSIDE of (before entry / after exit)
  inner_of: List Symbol,         -- wrappers this row must run INSIDE of
  exclusive: Bool,               -- if True, two exclusive wrappers on `target` trigger E-META-CONFLICT
  scope: WrapScope,              -- Package (Step 3 inline) | World (Step 4 link-time wrap)
  static_meta: MetaDyn,          -- compile-time constants baked into the wrapper (span name, route, safe arg indices!)
  span: Span,
}

-- Standalone ordering fact table so applications can order two independent
-- third-party wrappers without editing either library:
compiler/WrapOrder = {
  outer: Symbol,
  inner: Symbol,
  target: Option Symbol,         -- None = global edge; Some fn = target-specific override
  span: Span,
}
```

### Smart builders (`meta/compiler`, `wrap/*`)

Just like `diag/*` and `decl/*`, standard-library builders eliminate record boilerplate:

```cinch
insert compiler/WrapFn (
  wrap/observe 'app/users/get-user 'otel/observe-span
    |> wrap/meta (SpanMeta { name = "GET /users/:id", safe_arg_indices = [0] })
)

insert compiler/WrapFn (
  wrap/around 'payments/charge-card 'resilience/with-retry
    |> wrap/inner-of 'web/auth/require-admin
    |> wrap/meta (RetryPolicy { max_attempts = 3, backoff_ms = 50 })
)

insert compiler/WrapFn (
  wrap/mock 'db/orders/load-orders 'test/fixtures/fake-load-orders
)
```

### What can be targeted (`target: Symbol`)?

1. **Top-level functions** (in the current package at Step 3, or in precompiled dependencies at Step 4 `world` scope).
2. **Concrete typeclass method implementations** (e.g., wrapping `instance Repo Postgres`'s `fetch` method without affecting `instance Repo InMemory`).
3. **Algebraic effect handler implementations** (from `meta/handler-bindings` — e.g., automatically instrumenting every `Db.query` operation handled by `run-postgres`!).
4. **Forbidden targets (compile error `E-META-WRAP-FORBIDDEN`):**
   - `prim` inline LLVM/Wasm intrinsics (unless wrapped at their safe wrapper boundary),
   - `meta` compile-time rules/functions (prevents self-referential metaprogramming loops),
   - `Prop` / erased `%0` proof terms (proofs are erased at runtime and cannot be observed or altered).

---

## 3. Three Soundness Tiers (`Observe`, `Around`, `MockReplace`)

Mixing read-only observability, behavioral middleware, and test monkey-patching under one unchecked hook destroys equational reasoning. Cinch separates them into **three explicit, compiler-enforced tiers**:

### Tier 1: `Observe` — Strictly non-interfering observability

Designed for **OpenTelemetry spans, metrics, structured logging, and continuous profiling**.

- **Advice contract:**
  An `Observe` wrapper supplies two typed hooks (or a single `ObserveSpec` template specialized to `target`'s parameter and return types):
  - `on-enter: StaticMeta -> BorrowedArgs -> [ObsEff] Ctx`
  - `on-exit:  StaticMeta -> Ctx -> BorrowedResult -> [ObsEff] Unit`
  *(Plus optional `on-cancel` when `target` runs inside a structured-concurrency `Cancel r` scope!)*
- **Non-interference guarantee:**
  1. **Cannot modify arguments or return value:** `BorrowedArgs` and `BorrowedResult` are strictly read-only borrowed views—the wrapper cannot replace, drop, or mutate the arguments or return value, and cannot alter control flow (no early return, no swallowing `Err`).
  2. **Total & non-blocking:** `on-enter` and `on-exit` must be total (no `#[diverges]`, no `[Blocking]`).
  3. **Effect handling (two clean sub-modes):**
     - **Typed effect evidence (default):** When `target`'s effect row already contains `[Trace r]` / `[Metrics r]` / `[IO r]` (or an open `[..e]` row), `Observe` uses that ambient evidence directly—zero hidden side effects.
     - **Non-interfering telemetry sink (`[Telemetry]` — requires `.cinchpkg` `"allow": ["wrap-observe-pure"]`):** To instrument *pure* functions (e.g., `compiler/infer`, `text/json/parse`, `crypto/verify`) without viral `[IO r]` signature pollution, an `Observe` wrapper may emit events into Cinch's **write-only, non-interfering telemetry sink** (lock-free ring buffer / OTel span exporter / hardware perf counters).
       - **Strict confinement:** `[Telemetry]` is write-only—no runtime function can ever read back from it, it cannot allocate unboundedly (drops/samples on full ring buffer), and it cannot fault or diverge.
       - **Proof & optimizer preservation:** Because `[Telemetry]` is observationally invisible to program values (strict bisimulation!), **every `Prop` proof, totality check, and `compiler/RewriteRule` on the wrapped pure function remains 100% sound!**
       - *(Caveat: `[Telemetry]` is forbidden inside `#[constant-time]` crypto functions by default so timing side channels are never accidentally introduced!)*

### Tier 2: `Around` — Typed behavioral middleware

Designed for **retries, circuit breakers, timeouts, auth/RBAC checks, caching/memoization, rate-limiting, and chaos fault injection**.

- **Advice contract:**
  An `Around` wrapper takes `(static_meta, proceed, args...)` where `proceed` has the **exact same type, effect row `[E]`, and multiplicity** as `target`, and must return `target`'s exact return type and effect row `[E]`:
  ```cinch
  -- Generic polymorphic `Around` wrapper (checked per wrapped target!)
  with-retry: RetryPolicy -> (a -> [IO r, Cancel r] Result e b) -> a -> [IO r, Cancel r] Result e b
  with-retry policy proceed arg = ...
  ```
- **Strict safety invariants:**
  1. **Signature & effect preservation:** An `Around` wrapper **cannot** add `[IO r]` to a pure function, cannot add `#[diverges]` to a total function, and cannot weaken a return refinement type (`{ x: Int | x > 0 }`) without discharging the refinement itself!
  2. **Verification protection:** `Around` is **rejected (`E-META-WRAP-VERIFIED`)** on any function referenced by a checked `proof` or a `compiler/RewriteRule` lemma unless explicitly marked `#[allow-wrap]`—preventing middleware from silently invalidating verified invariants or algebraic rewrites!

### Tier 3: `MockReplace` — Scoped monkey-patching for tests (`cinch test`)

Designed for **deterministic unit/integration test stubbing** without threading mock interfaces through 15 layers of production code.

- **Build-mode confinement:**
  - `MockReplace` is **only permitted in test targets** (`cinch test`) with `.cinchpkg` `"allow": ["wrap-mock"]` (or inline inside a `#[test]` module).
  - Attempting to activate a `MockReplace` rule in a production binary or library build fails immediately with **`E-META-MOCK-IN-PROD`**.
- **Conflict detection:**
  - `MockReplace` sets `exclusive = True` automatically: if two rules try to mock the same function in the same test target, the internal `Const` lattice immediately fails with **`E-META-CONFLICT`** showing both rules and spans (eliminating flaky "last mock wins" ordering bugs!).
- **Type exactness:**
  - The replacement function must typecheck against `target`'s exact `Scheme` (including effect row, constraints, and refinement postconditions).

---

## 4. Type, Effect, Linearity (`%1`), and Verification Invariants

Wrapping in a language with **Perceus linear/affine ownership (`%1` / `%aff`)**, **algebraic effects (`[E]`)**, and **formal verification** requires four explicit rules:

1. **Perceus `%1` linearity preservation (borrow-only observation):**
   Suppose `close-socket: Socket %1 -> [IO r] Unit` consumes a linear `%1` handle.
   - An `Observe` wrapper receives `Socket` as a **scoped read-only borrow (`%borrow`)** during `on-enter`—it can read `sock.fd` or `sock.peer_addr` to record span attributes, **cannot** store or drop the socket, and ownership passes untouched to `close-socket`!
   - An `Around` wrapper must respect `%1` linearly (calling `proceed` exactly once, or consuming/returning the `%1` value linearly on every branch).
2. **Tail-call & stack safety:**
   - If a wrapped function is self-tail-recursive (`loop`), wrapping applies to the **external entry point** (`loop`), NOT to recursive self-calls inside `loop`'s body—so instrumenting a recursive function creates **1 span per invocation** instead of 10,000 nested spans, and preserves $O(1)$ tail-call stack space!
   - *(Opt-in per-iteration tracing is available explicitly via `wrap/each-recursion`.)*
3. **Zero-cost `static_meta` specialization:**
   Every `WrapFn.static_meta` value (span name `"GET /users/:id"`, HTTP method, module name, source `file:line`, list of non-PII arg indices) is a **compile-time constant** baked directly into the generated wrapper body (and fed to `Cinch.PartialEval`)—zero runtime string formatting or metadata map allocation on every call!
4. **Interaction with `compiler/RewriteRule`:**
   - `Observe` (with `[Telemetry]` or pure observation) **preserves** all `compiler/RewriteRule`s (since semantics are unchanged).
   - `Around` / `MockReplace` **disables** optimizer `compiler/RewriteRule`s anchored to `target` (because behavior was intentionally overridden), while keeping tactic proofs untouched.

---

## 5. Composition Order, Conflicts, and Re-entrancy

When multiple rules wrap the same `target` (e.g., `otel/span`, `metrics/latency`, `auth/require-admin`, `resilience/retry`):

1. **Relative DAG composition & non-commuting `Around` safety (Russian-doll nesting):**
   Wrappers for `target` form a directed `outer -> inner` graph from `outer_of`, `inner_of`, `compiler/WrapOrder` facts, and the default `Observe -> Around` tier dominance (unless an explicit path puts `Around` outside `Observe`, e.g., one span per retry attempt):
   ```text
   caller -> otel/span [Observe]
               -> metrics/latency [Observe]
                    -> auth/require-admin [Around, outer-of retry]
                         -> resilience/retry [Around]
                              -> original target body
   ```
   - Cycles in `target`'s wrapper graph fail deterministically with **`E-META-WRAP-CYCLE`**.
   - Two `Observe` wrappers with no directed path between them commute semantically (read-only borrows, no control-flow change) and canonicalize deterministically by `(wrapper_symbol ASC, canonical_meta_hash ASC)`.
   - Two distinct `Around` wrappers on the same `target` with **no directed path between them** fail compilation with **`E-META-WRAP-UNORDERED`** (refusing to break ties alphabetically when `'cache/with-cache` vs `'security/require-admin` or `'with-retry` vs `'with-timeout` do not commute!).
2. **Exclusive conflict checking (`Const` lattice):**
   If two rows for the same `target` both set `exclusive = True` (e.g., two `MockReplace` stubs, or two exclusive caching wrappers), compilation fails deterministically with `E-META-CONFLICT` showing both `DerivationTrace`s.
3. **Anti-recursion / re-entrancy safety:**
   What if an `Observe` wrapper (`otel/observe-span`) calls `time/now` or `bytes/append`, and a broad pointcut accidentally matched `time/now` too?
   - **Rule 1 (Automatic non-reentrancy):** The compiler automatically excludes any function transitively reachable from a `WrapFn.wrapper` (via `meta/calls`) from being wrapped by **that same wrapper** (or marks `#[no-instrument]` on telemetry internals)—making infinite instrumentation recursion structurally impossible!
   - **Rule 2 (Explicit guard):** Any module/function annotated `#[no-instrument]` (or `#![no-instrument]` on a module) is excluded from all `Observe` and `Around` pointcuts by default.

---

## 6. Compilation & Separate-Compilation ABI (Zero-Overhead Inlining + Linker Wrapping)

Cinch supports wrapping **both** functions in the current package AND functions inside precompiled dependency `.o` files—with **zero runtime proxies and zero recompilation of dependency `.o`s**:

### Case A: Package-scoped wrapping (Step 3 — 90% of use cases)
When `target` lives in the current package:
1. After Step-2/3 `meta rule`s converge on `package/compiler/WrapFn`, the compiler rewrites `target`'s Core definition into:
   - `target$inner` (original body; self-tail-calls target `target$inner` directly so recursion stays $O(1)$ stack and 1 span!), and
   - `target` (the composed wrapper chain calling `target$inner`, with `static_meta` constant-folded).
2. Normal Core simplification + LLVM inlining collapses small wrappers directly into flat native code inside `target`'s own `.o` file.
3. Callers in other modules call `target`'s unchanged ABI symbol—**zero caller recompilation, zero dynamic dispatch!**

### Case B: `world`-scoped wrapping of precompiled dependency `.o`s (Step 4)
Suppose your root application wants to auto-instrument `pg/driver/exec-query` from a precompiled third-party `postgres` dependency package (or mock it in `cinch test`):
1. The precompiled `postgres` `.o` file is **never recompiled**.
2. At Step 4 (`world`), the root link unit emits a single thin wrapper function `__wrap_<mangled_sym>` calling `__real_<mangled_sym>`, compiled into the root `world.o`.
3. Cinch passes the standard native linker wrapping flag (`-Wl,--wrap=<mangled_sym>` on ELF/lld, or equivalent symbol-alias thunk on Mach-O) at final link!
4. Every call site across the entire binary transparently routes through `__wrap_<mangled_sym>` → original `__real_<mangled_sym>`—and under ThinLTO / `-O2`, LLVM can even inline the wrapper across `.o` boundaries!

*(Note: Dependency functions that were already inlined into *another* precompiled dependency's `.o` at Step 3 cannot be intercepted at internal inlined call sites unless the dependency was built with `--preserve-wrap-hooks` or marked `#[wrappable]`. The compiler emits a clear warning `W-META-WRAP-INLINED` whenever a `world` wrapper targets an exported function that was previously cross-module inlined!)*

---

## 7. Security, Permissions, and LSP Transparency (Zero Invisible Magic)

Traditional AOP failed largely because developers could read a function and have **no idea** five invisible aspects were executing around it. Cinch fixes this permanently with two hard rules:

### 7.1 Explicit `.cinchpkg` capability grants
No dependency can silently wrap your functions. `.cinchpkg` gates each tier with granular capabilities:

| Capability token in `.cinchpkg` | Permits | Default (own pkg) | Default (deps) |
| --- | --- | --- | --- |
| `wrap-observe` | `Observe` wrappers on effectful functions | Granted | Denied unless opted in |
| `wrap-observe-pure` | `Observe` wrappers using `[Telemetry]` on pure functions | Opt-in | Denied unless opted in |
| `wrap-around` | `Around` behavioral middleware | Granted | Denied unless opted in |
| `wrap-mock` | `MockReplace` (test targets only; forbidden in prod) | Granted in `cinch test` | Denied unless opted in |
| `wrap` | Shorthand for `["wrap-observe", "wrap-around"]` | Granted | Denied unless opted in |

Example `.cinchpkg`:
```json
{
  "name": "my-service",
  "meta_plugins": [
    { "module": "otel/auto-instrument", "allow": ["wrap-observe", "world"] },
    { "module": "resilience/policies",  "allow": ["wrap-around"] }
  ]
}
```

### 7.2 Mandatory LSP & CLI visibility (`Cinch.Lsp.cinch`)
- **Automatic CodeLens on every wrapped function:**
  ```cinch
  -- ⚡ wrapped: otel/span [Observe, p=10] → resilience/retry [Around, p=20] — [inspect] [why?]
  #[route Get "/users/:id"]
  #[external-rpc]
  get-user: UserId -> Request -> [IO r, Cancel r] Response
  ```
- Clicking **`[inspect]`** opens a read-only virtual buffer showing the exact composed wrapper code with `static_meta` already constant-folded.
- Clicking **`[why?]`** (or running `cinch meta explain compiler/WrapFn app/users/get-user`) prints the exact `DerivationTrace` of which pointcut rule matched `get-user` and why.
- `cinch meta diff main..HEAD` shows every wrapper added/removed across commits:
  ```text
  $ cinch meta diff main..HEAD
  + compiler/WrapFn: app/billing/charge -> otel/span [Observe] (redacted args: [1])
  ```

---

## 8. End-to-End Walkthroughs

### Walkthrough A: OpenTelemetry auto-instrumentation with compile-time PII redaction

Combines `world/Route`, `meta/attrs`, `meta/fields`, and `TouchesPii` (from [`relational-metaprogramming-proposal.md`](relational-metaprogramming-proposal.md) Walkthrough 5) so every HTTP route and DB query gets zero-allocation OTel spans—and **sensitive/PII arguments are excluded at compile time**!

```cinch
-- otel/auto-instrument.cinch (library package `otel`)
import meta/compiler (wrap)

data SpanMeta = {
  span_name: String,
  kind: SpanKind,              -- Server | Client | Internal
  module_name: String,
  recorded_args: List (Nat, String),  -- ONLY non-PII, non-#[secret] parameter indices!
}

-- Compute safe-to-log parameters at compile time (excludes #[secret] and PII-typed params!)
meta safe-params: Symbol -> Query (List (Nat, String))
meta safe-params fn-sym = do
  p <- world/meta/core-params { fn = fn-sym }
  guard (none? (world/meta/attrs { target = head-type-symbol p.param_type, name = "secret" }))
  guard (none? (world/meta/attrs { target = head-type-symbol p.param_type, name = "pii" }))
  pure (p.param_index, p.name)

-- 1. Auto-instrument every HTTP route handler in `world`
meta rule instrument-routes = do
  r    <- world/Route
  args <- to-list (safe-params r.handler)
  insert compiler/WrapFn (
    wrap/observe r.handler 'otel/observe-span
      |> wrap/scope World
      |> wrap/meta (SpanMeta {
           span_name     = show r.method <> " " <> r.path,
           kind          = Server,
           module_name   = symbol-module r.handler,
           recorded_args = args,
         })
  )

-- 2. Auto-instrument every `#[db-query]` function (and `[Db r]` handler impls!)
meta rule instrument-db-queries = do
  a    <- world/meta/attrs { name = "db-query" }
  args <- to-list (safe-params a.target)
  insert compiler/WrapFn (
    wrap/observe a.target 'otel/observe-span
      |> wrap/scope World
      |> wrap/meta (SpanMeta {
           span_name     = "db:" <> symbol-name a.target,
           kind          = Client,
           module_name   = a.module,
           recorded_args = args,
         })
  )
```

**What gets compiled:**
- `app/users/get-user (id: UserId) (req: Request)` automatically records an OTel `Server` span named `"GET /users/:id"` with `id` attached as an attribute (while automatically omitting any `#[secret] ApiKey` or `#[pii] Email` argument!).
- Zero manual `with-span` boilerplate anywhere in application code; adding a new route or DB query instruments it immediately.

---

### Walkthrough B: Automatic auth & retry policies (`Around` middleware)

```cinch
-- web/policies.cinch
import meta/compiler (wrap)

-- 1. Enforce `#[auth Admin]` automatically on every Admin route handler
meta rule enforce-admin-auth = do
  r <- world/Route { auth = Admin }
  insert compiler/WrapFn (
    wrap/around r.handler 'web/auth/require-admin-middleware
      |> wrap/outer-of 'resilience/retry-with-backoff
      |> wrap/meta r.path
  )

-- 2. Attach exponential-backoff retry to every `#[idempotent-rpc]` returning `Result rpc/Error a`
meta rule attach-rpc-retries = do
  a <- package/meta/attrs { name = "idempotent-rpc" }
  f <- package/meta/functions { symbol = a.target }
  guard (returns-result-of f.scheme 'rpc/Error)
  guard (has-effect f.effects 'IO && has-effect f.effects 'Cancel)
  insert compiler/WrapFn (
    wrap/around f.symbol 'resilience/retry-with-backoff
      |> wrap/meta (parse-retry-policy a.args)
  )
```
Notice how the rule **statically checks** `has-effect f.effects 'Cancel` before attaching retry advice—so a function that doesn't support cancellation gets a clean compile-time lint error instead of silently hanging during shutdown!

---

### Walkthrough C: Targeted instrumentation of N+1 hotspots (combining CodeQL analysis + AOP!)

Because analysis tables and `compiler/WrapFn` live in the **exact same spreadsheet**, you can instrument *only* functions flagged by a static analysis:

```cinch
-- perf/watch-n-plus-one.cinch
import meta/compiler (wrap)

-- Attach a lightweight query-count histogram ONLY to callers that repeatedly hit DB!
meta rule profile-looped-db-callers = do
  rep <- calls/repeated world
  q   <- calls/reaches-attr world "db-query" { fn = rep.callee }
  insert compiler/WrapFn (
    wrap/observe rep.caller 'metrics/count-db-calls-per-entry
      |> wrap/meta (show rep.caller <> "->" <> show q.target)
  )
```
Zero overhead on the 99% of functions that don't loop over DB calls; exact production query-amplification telemetry on the ones that do.

---

### Walkthrough D: Safe test-only monkey-patching & deterministic chaos injection (`MockReplace` & `Around`)

```cinch
-- test/checkout-chaos.cinch
#![test-only]
import meta/compiler (wrap)

-- 1. Monkey-patch `stripe/charge-card` cleanly across the entire call graph for this test binary
fact compiler/WrapFn (
  wrap/mock 'stripe/charge-card 'test/fakes/deterministic-stripe-charge
)

-- 2. Inject deterministic transient timeouts on EVERY `#[external-rpc]` call in chaos tests!
meta rule inject-rpc-chaos = do
  a <- world/meta/attrs { name = "external-rpc" }
  insert compiler/WrapFn (
    wrap/around a.target 'test/chaos/maybe-inject-timeout
      |> wrap/outer-of 'resilience/retry-with-backoff
      |> wrap/meta (symbol-name a.target)
  )
```
- Guaranteed **cannot leak into production** (`E-META-MOCK-IN-PROD`).
- If two test modules both mock `stripe/charge-card`, `exclusive = True` catches the collision immediately (`E-META-CONFLICT`).

---

## 9. Diagnostic Catalog & Implementation Milestones

### 9.1 Dedicated diagnostics

1. **`E-META-WRAP-FORBIDDEN`:** Attempted to wrap a `prim`, `meta` function, `Prop` proof, or `#[constant-time]` function with `[Telemetry]`.
2. **`E-META-WRAP-VERIFIED`:** Attempted to apply behavioral `Around` wrapping to a function named by a checked `proof` or `compiler/RewriteRule` lemma without explicit `#[allow-wrap]`.
3. **`E-META-WRAP-TYPE`:** An `Around` or `MockReplace` wrapper does not preserve `target`'s exact type, effect row `[E]`, `%1` linearity, totality, or refinement postcondition.
4. **`E-META-MOCK-IN-PROD`:** A `MockReplace` row was active in a non-test build target.
5. **`E-META-WRAP-CYCLE` / `E-META-WRAP-UNORDERED`:** A cycle exists in `target`'s relative wrapper graph (`outer_of`/`inner_of`/`compiler/WrapOrder`), or two non-commuting `Around` wrappers target the same function with no directed path ordering them.
6. **`W-META-WRAP-INLINED`:** A Step-4 `world` wrapper targeted an exported dependency function that had already been cross-module inlined into another precompiled `.o` (recommends building the dep with `--preserve-wrap-hooks` or tagging the function `#[wrappable]`).

### 9.2 Implementation roadmap (integrating with [`relational-metaprogramming-proposal.md`](relational-metaprogramming-proposal.md) §13.3)

| Phase | Scope | Acceptance gate |
| --- | --- | --- |
| **W1 (with M3):** Package-scoped `compiler/WrapFn` | `Observe` (typed effects + `[Telemetry]` ring buffer) & `Around` in Step 3 Core lowering (`target$inner` + tail-call preservation + `%1` borrow checking), relative DAG (`outer_of`/`inner_of`/`compiler/WrapOrder`) nesting, non-reentrancy exclusion, `.cinchpkg` `"wrap-*"` capabilities, `Cinch.Lsp` CodeLens + `[inspect]` virtual preview. | OTel span wrapper compiles to zero-alloc flat LLVM IR; linear `%1` handle observed without copy/move violation; tail-recursive function emits 1 span and runs in $O(1)$ stack; Stage 3 fixed point green. |
| **W2 (with M4):** `world` Linker Wrapping & `MockReplace` | Step-4 `--wrap=<mangled_sym>` / Mach-O thunk emission for precompiled dependency `.o`s, `W-META-WRAP-INLINED`, test-only `MockReplace` (`E-META-MOCK-IN-PROD`, `exclusive` conflict check), PII-redacted OTel auto-instrumentation & deterministic chaos test suites. | Precompiled dependency wrapped at `world` link with zero `.o` rebuilds; duplicate mocks fail with `E-META-CONFLICT`; `MockReplace` rejected in `cinch build`; PII params excluded at compile time. |
