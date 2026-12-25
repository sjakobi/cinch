# Runtime upgrades

Long-running services fail during updates when new code misreads old in-memory state. In Cinch, an `Upgrade` instance names the function that turns the old state into the new one. This chapter covers these instances, the runtime functions that switch versions (`cinch_evo_*`), and `compiler/WrapFn`, which wraps functions with logging, retries or mocks.

The compiler rejects a migration whose type doesn't match, and records the checked `Upgrade` instances in the module's `.cpk` package.

# Schema upgrades and live wrapping

Instead of introducing a dedicated upgrade syntax, Cinch models state migrations with a standard `Upgrade` signature and validates additive views with relational `meta rule` checks.

## Declaring linear migrations (`instance Upgrade`)

An `Upgrade` instance defines how to consume an old state value once (`%1`) and produce the new state, plus an optional reverse migration for live rollback. The instance names symbols rather than defining methods inline: `migrate = f` with `f: Old %1 -> New`, `rollback = Some g` with `g: New %1 -> Old` (or `rollback = None`), and `strategy` picking how in-flight calls meet the switch. `Drain` lets them finish on the old code, `Coexist` runs both revisions side by side until the old frames retire, and `Checkpoint` switches at the next checkpoint the program declares. There is no migration-free record view: an `Upgrade` with no `migrate` is rejected.

<!-- cinch:run exit=0 -->
```cinch
import data/upgrade

data StateV1 = { value: Nat }

data StateV2 = { base: Nat, delta: Nat }

migrate-v1: StateV1 %1 -> StateV2
migrate-v1 s = StateV2 { base = s.value, delta = 0 }

rollback-v1: StateV2 %1 -> StateV1
rollback-v1 s = StateV1 { value = s.base + s.delta }

instance Upgrade StateV1 StateV2
  migrate = migrate-v1
  rollback = Some rollback-v1
  strategy = Drain

#[inline(never)]
view-v2: StateV2 -> Nat
view-v2 s = s.base + s.delta

main: Int
main = if view-v2 (migrate (StateV1 { value = 5 })) == 5 then 0 else 1
```

Marking live entry points `#[inline(never)]` (or `#[wrappable]`) stops callers from inlining a stale function body before a slot swap.

## Migration obligations and compatibility

Every `Upgrade` migration obeys strict ownership and structural checks:

- **Linear forward migration (`Old %1 -> New`):** the function named by `migrate` must consume the old state exactly once and return the new state. Any mismatched signature fails typechecking:

<!-- cinch:reject contains="type mismatch" -->
```cinch
import data/upgrade

data StateV1 = { value: Nat }

data StateV2 = { base: Nat }

unchanged: StateV1 %1 -> StateV1
unchanged s = s

instance Upgrade StateV1 StateV2
  migrate = unchanged
  strategy = Drain

main: Int
main = 0
```

- **Linear rollback (`New %1 -> Old`):** `rollback = Some g` names a function that consumes the new state once and returns the old state, authorizing live rollback across a state representation change; `rollback = None` declares that no rollback is authorized, which the interface evidence records so `cinch hotpatch verify` can tell the two cases apart.
- **Additive compatibility checks (`meta rule`):** For a purely additive evolution you still write the `migrate` function, and a `meta rule` over `meta/fields` additionally verifies that no field was removed or retyped, emitting a `compiler/Diagnostic` error otherwise:

<!-- cinch:reject contains="incompatible field change" -->
```cinch
import algebra/semigroup ((<>))
import meta/compiler (diag)

meta table AdditiveView = { old_ty: Symbol, new_ty: Symbol }

data StateV1 = { value: Nat }

data StateV2 = { value: Int }

fact AdditiveView { old_ty = 'Main/StateV1, new_ty = 'Main/StateV2 }

meta rule check-additive-view = do
  req <- package/AdditiveView
  old-f <- package/meta/fields { owner = req.old_ty }
  new-f <- package/meta/fields { owner = req.new_ty, name = old-f.name }
  guard (old-f.field_type /= new-f.field_type)
  insert compiler/Diagnostic (
    diag/error "incompatible-field-change" new-f.span
      ("incompatible field change on `" <> new-f.name <> "`: write an explicit Upgrade instance")
  )

main: Int
main = 0
```

- **Additive changes and layout drift:** A purely additive field change still needs a `migrate` function; what it does not need is a `meta rule` proving the old fields survive, because the added fields are the only difference. Changing a type's `#[repr(...)]` alters its ABI layout and `.cpk` interface hash, marking downstream dependents stale until recompiled.

## Live instrumentation and slot wrapping (`compiler/WrapFn`)

Teams often need live telemetry, retry middleware, or deterministic test stubs without manually threading wrappers through every caller. Rather than relying on runtime reflection proxies, Cinch compiles function wrappers statically through the `compiler/WrapFn` table.

| Mode | Purpose | Soundness guarantee |
| --- | --- | --- |
| `Observe` | Telemetry, logging, and spans | Receives read-only `%borrow` views; cannot mutate arguments, alter control flow, or pollute pure signatures (uses write-only `[Telemetry]` sinks, forbidden in `#[constant-time]`). |
| `Around` | Retries, auth checks, and caching | Preserves the target's exact type, effect row, `%1` linearity, and totality; rejected (`E-META-WRAP-VERIFIED`) on functions that a checked `proof` or `#[rewrite]` lemma names, unless marked `#[allow-wrap]`. |
| `MockReplace` | Test-only stubbing | Sets `exclusive = True` to catch duplicate mocks (`E-META-CONFLICT`) and fails in production builds (`E-META-MOCK-IN-PROD`). |

Wrappers targeting functions inside the current package inline directly at Step 3 (`target$inner` calling convention). Wrappers targeting precompiled dependencies apply at Step 4 `world` linking through native `--wrap` linker flags or Mach-O thunks; annotate exported targets with `#[wrappable]` or build dependencies with `--preserve-wrap-hooks` so cross-module inlining does not bypass them.

<!-- cinch:check -->
```cinch
import meta/compiler (wrap, has-attr)

-- The observer receives the wrapped function's symbol.
record-span: Symbol -> Unit
record-span _ = ()

#[wrappable]
slot-update: I64 -> I64 -> I64
slot-update packed inc = wrapping-add-i64 packed inc

meta rule trace-hot-slots = do
  fn <- package/meta/functions
  guard (has-attr fn.symbol "wrappable")
  insert compiler/WrapFn (
    wrap/observe fn.symbol 'Main/record-span
  )
```

To protect allocation-critical paths or cryptographic code from any `Observe` or `Around` advice, annotate the function or module with `#[no-instrument]` (or `#![no-instrument]`).

## Recorded interface evidence

Checking writes `Upgrade` instance facts and `WrapFn` bindings into the binary `.cpk` package archive (schema version `11`). You can inspect the recorded interface metadata as JSON through the CLI:

```sh
cinch iface dump --json build/main.cpk
```

# CLI workflow (`cinch hotpatch` and `cinch meta`)

Use the CLI to inspect, verify, bundle, and roll back live-patchable modules alongside relational metadata:

| Command | Purpose |
| --- | --- |
| `cinch hotpatch inspect <file.cinch> [--json]` | Typecheck `<file.cinch>` and print registered slots, state schemas, verified `Upgrade` instances, foreign C exports, and ABI layouts. |
| `cinch hotpatch verify <old.cinch> <new.cinch> [--json]` | Check cross-revision compatibility: slot preservation, `state_repr` transitions, linear migrations, rollback authorization, and dependent staleness. |
| `cinch hotpatch bundle <file.cinch> --out-dir <dir> [options]` | Compile a content-addressed native shared library (`.so`/`.dylib`) and atomically publish `<dir>/<Module>.hotpatch.json` (plus `<Module>.hotpatch.history.json`). |
| `cinch hotpatch watch <file.cinch> --out-dir <dir> [--interval-ms <N>]` | Watch `<file.cinch>` and re-bundle + atomically swap the manifest on save; failed compiles leave the previous active epoch untouched. |
| `cinch hotpatch rollback <manifest.hotpatch.json> [--json]` | Atomically publish the prior authorized revision from `<Module>.hotpatch.history.json` into the active manifest. |

# Standard library (`effect/evolution`) and runtime (`cinch_evo_*`)

The standard library module `effect/evolution` wraps the runtime's `cinch_evo_*` C ABI behind typed handles such as `evolution/Module` and `evolution/Version`:

- **Live bundle loading and manifest watching:** `evolution/bundle-load` opens a shared library with `RTLD_NOW | RTLD_LOCAL` so coexisting revisions never collide globally. `evolution/watch-poll` checks an atomically updated `.hotpatch.json` manifest and activates new epochs, running migration callbacks when `state_repr` changes.
- **Frame-guarded dispatch:** `evolution/call0` through `evolution/call4` and `evolution/call-state` enter a tracked frame on the active epoch, invoke the exported slot, and exit cleanly so retired shared libraries unload only once zero live frames remain.
- **Authorized rollback:** `evolution/rollback` restores the previous epoch and runs the authorized rollback callback across state representation changes, returning `Err evolution/OldOverNewState` (`-4`) if no reverse transition exists.

You can also call the low-level `cinch_evo_*` C ABI directly via `foreign import ccall` under `[Global, IO r]`:

<!-- cinch:run exit=0 -->
```cinch
foreign import ccall "cinch_evo_module_new" evo-new: I64 -> [Global, IO r] I64
foreign import ccall "cinch_evo_version_new" evo-ver: I64 -> I64 -> I64 -> [Global, IO r] I64
foreign import ccall "cinch_evo_current_version" evo-cur: I64 -> [Global, IO r] I64
foreign import ccall "cinch_evo_update_begin" evo-beg: I64 -> I64 -> [Global, IO r] I64
foreign import ccall "cinch_evo_add_replacement" evo-add: I64 -> I64 -> I64 -> [Global, IO r] I64
foreign import ccall "cinch_evo_mark_complete" evo-cmp: I64 -> I64 -> I64 -> [Global, IO r] I64
foreign import ccall "cinch_evo_activate" evo-act: I64 -> [Global, IO r] I64

main: [Global, IO r] Int
main = do
  m <- evo-new 0
  v1 <- evo-ver m 0 0
  b <- evo-beg m v1
  _ <- evo-add b 0 v1
  _ <- evo-cmp b 1 0
  _ <- evo-act b
  v2 <- evo-ver m 1 0
  u2 <- evo-beg m v2
  _ <- evo-add u2 1 v2
  act <- evo-act u2
  cur <- evo-cur m
  if act == -2 then (if cur == v1 then 0 else 1) else 2
```

In this program, `v1` activates cleanly, while `u2` is incomplete: `cinch_evo_activate` returns `-2` and leaves `v1` active. Key runtime error codes across `cinch_evo_*` include:

| Code | `evolution/Error` | Meaning |
| --- | --- | --- |
| `-1` | `evolution/NoHandle` | Unknown module, version, update, or frame handle. |
| `-2` | `evolution/IncompleteUpdateSet` | Incomplete update set rejected before activation. |
| `-3` | `evolution/TargetUnavailable` | Target instruction or capability requirement failed compatibility check. |
| `-4` | `evolution/OldOverNewState` | Attempt to resume old code or roll back over migrated state without an authorized reverse transition. |
| `-5` | `evolution/InvalidUpdate` | Invalid update set or live `state_repr` mismatch. |
| `-6` | `evolution/RetainedCode` | Cannot drop a code version while live frames still execute it. |
| `-7` | `evolution/UnsafeDeopt` | Deoptimization cannot transfer linear (`%1`) obligations safely. |
| `-8` | `evolution/BundleLoadFailed` | Shared library `dlopen` or symbol `dlsym` lookup failed. |
| `-9` | `evolution/ManifestInvalid` | Unreadable or malformed `.hotpatch.json` manifest. |
| `-10` | `evolution/MigrationFailed` | Missing or incompatible live state migration callback. |
| `-11` | `evolution/NoRollback` | No previous revision is available on the rollback stack. |
| `-12` | `evolution/QuiescenceRequired` | `drain` strategy activation refused while live frames remain active. |

See [`examples/hotpatch/`](../examples/hotpatch/README.md) for four runnable live-migration examples and [`examples/game-playground/`](../examples/game-playground/README.md) for a live-hotpatchable OpenGL arena game.

Active frames retain their code version (`cinch_evo_frame_enter`, `cinch_evo_version_retired`) until all in-flight calls drain.

<span class="support-tag support-tag--planned">Coming soon</span> **Operator-facing upgrade CLI and rollout tooling.** There is no `cinch upgrade` service supervisor, package activation command, or distributed rollout controller yet; driving `cinch_evo_*` directly from compiled code is the current workflow.

For a guided walkthrough, see [upgrading running programs](../learn/21-upgrading-running-programs.md).
