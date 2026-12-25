# 21. Upgrading running programs

Upgrading a live service safely requires more than checking that the new code compiles. Old in-memory state must convert cleanly to the new layout, and instrumentation or retry middleware must preserve signatures and linearity. This chapter shows how Cinch checks state migrations (`Upgrade`) and adds typed function wrappers.

Prerequisites: [modules](08-modules.md) for records and packages, [ownership and regions](12-ownership-and-regions.md) for `%1` multiplicity, and [structured concurrency](17-structured-concurrency.md) for `withScope` and `spawn`.

# Version the state

When a service changes its state layout from one field (`value`) to two (`base` and `delta`), declare a `signature Upgrade` instance to map the old record to the new one:

<!-- cinch:run exit=0 -->
```cinch
import data/upgrade

data StateV1 = { value: Nat }

data StateV2 = { base: Nat, delta: Nat }

migrate-v1: StateV1 %1 -> StateV2
migrate-v1 s = StateV2 { base = s.value, delta = 0 }

instance Upgrade StateV1 StateV2
  migrate = migrate-v1
  strategy = Drain

view-v2: StateV2 -> Nat
view-v2 s = s.base + s.delta

main: Int
main = if view-v2 (migrate (StateV1 { value = 5 })) == 5 then 0 else 1
```

`migrate: old %1 -> new` requires the old state at multiplicity `%1`. Consuming the old state once prevents callers from accidentally keeping or double-freeing stale state after the migration runs.

An `Upgrade` instance names the pieces rather than defining them inline. `migrate` names the function from `Old` to `New`, `rollback` is either `Some f` (with `f: New %1 -> Old`) or `None`, and `strategy` picks how in-flight calls are treated during the switch: `Drain` finishes them on the old code, `Coexist` runs both revisions side by side, and `Checkpoint` switches at the next checkpoint the program declares. The instance records those symbols and the field mapping as interface evidence, which `cinch hotpatch` reads back.

# The migration must match the declared change

The compiler checks the `Upgrade` instance signature strictly. Returning the old state unchanged when `StateV2` is required fails checking immediately:

<!-- cinch:reject contains="type mismatch" -->
```cinch
import data/upgrade

data StateV1 = { value: Nat }

data StateV2 = { base: Nat, delta: Nat }

unchanged: StateV1 %1 -> StateV1
unchanged s = s

instance Upgrade StateV1 StateV2
  migrate = unchanged
  strategy = Drain

main: Int
main = 0
```

When a schema evolution is purely additive (every existing field keeps its name and type), you can enforce compatibility across revisions without writing a manual migration by using a `meta rule` over `meta/fields` to reject retyped or removed fields (prefixing a name with `'`, such as `'StateV1`, passes its compile-time `Symbol`):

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
      ("incompatible field change on `" <> new-f.name <> "`: write an Upgrade instance")
  )

main: Int
main = 0
```

Changing `value` from `Nat` to `Int` breaks prefix compatibility, so the rule emits a compile-time error instructing the author to write an `Upgrade` instance instead.

# The evidence an upgrade leaves

Checking records `Upgrade` instances and layout identities in the module's compiled `.cpk` interface and `build/main.manifest.json`. Inspect the compiled interface from the CLI:

```sh
cinch emit ir main.cinch -o main.ll && \
  cinch iface dump --json build/main.cpk
```

Changing a `#[repr(...)]` layout attribute changes the ABI hash recorded in `.cpk`, so dependents compiled against the old representation are flagged as stale and rebuilt automatically.

<a id="registering-hotpatch-support-and-shipping-live-updates"></a>
# Safe function wrapping and live updates

Production services often need telemetry spans, retry policies, or test mocks applied across functions without rewriting every call site. Instead of unsafe runtime monkey-patching, Cinch lets `meta rule`s register typed wrappers in `compiler/WrapFn` across three checked tiers:

| Tier | What it does | Safety check |
| --- | --- | --- |
| `Observe` | Emits logs, metrics, or traces | Receives read-only borrows; cannot alter arguments or return values |
| `Around` | Adds retries, auth, or caching | Must preserve exact signature, effect row, `%1` linearity, and totality |
| `MockReplace` | Replaces a target in tests | Forbidden in production builds (`E-META-MOCK-IN-PROD`) |

To wrap an exported function across precompiled module boundaries (so cross-module inlining does not bypass the hook), mark the function `#[wrappable]` or build dependencies with `--preserve-wrap-hooks`. This rule matches every `#[wrappable]` function in the package and attaches a span-recording observer, `record-span`, defined alongside it:

<!-- cinch:check -->
```cinch
import meta/compiler (wrap, has-attr)

-- The observer receives the wrapped function's symbol.
record-span: Symbol -> Unit
record-span _ = ()

#[wrappable]
step: I64 -> I64 -> I64
step packed inc = wrapping-add-i64 packed inc

meta rule trace-wrappable = do
  fn <- package/meta/functions
  guard (has-attr fn.symbol "wrappable")
  insert compiler/WrapFn (
    wrap/observe fn.symbol 'Main/record-span
  )
```

Wrappers on the same target are ordered by a relative outer-to-inner graph, not integer priorities: `wrap/outer-of` and `wrap/inner-of` add edges to the wrapper row, and `compiler/WrapOrder` rows order third-party wrappers externally. `Observe` wrappers default outside `Around` wrappers unless a path says otherwise; cycles fail `E-META-WRAP-CYCLE`, and two `Around` wrappers with no directed path between them fail `E-META-WRAP-UNORDERED` instead of silently using name order.

Sensitive or cryptographic functions opt out of all wrapping with `#[no-instrument]` or `#[constant-time]`. When swapping shared-library updates in a running process, `effect/evolution` tracks active call frames so older code stays loaded until in-flight calls finish, while running your `Upgrade` migration on live state. See [`examples/hotpatch/`](../examples/hotpatch/README.md) and [`examples/game-playground/`](../examples/game-playground/README.md) for runnable walkthroughs.

# What the compiler enforces

- `Upgrade` requires `migrate: old %1 -> new`, consuming the old state once; the instance names that function, and there is no implicit record view standing in for it.
- `rollback` is `None` or `Some f` with `f: new %1 -> old`, and `strategy` is one of `Drain`, `Coexist`, or `Checkpoint`.
- `compiler/WrapFn` preserves signatures, effect rows, and `%1` linearity for `Around`, keeps `Observe` read-only, and rejects `MockReplace` in production builds (`E-META-MOCK-IN-PROD`).

# Diagnostics you will meet

| You wrote | The compiler says |
| --- | --- |
| `migrate = unchanged` where `unchanged: StateV1 %1 -> StateV1` | `type mismatch` between `StateV1` and `StateV2` |
| `rollback s = ...` inside `instance Upgrade` | `an Upgrade rollback is written None or Some f` |
| Additive view across a retyped field | `incompatible field change` |
| `MockReplace` wrapper in `cinch build` | `E-META-MOCK-IN-PROD` |
| `Around` wrapper on a function named by a `proof` or `#[rewrite]`, without `#[allow-wrap]` | `E-META-WRAP-VERIFIED` |

# Exercises

**Exercise 1.** A migration adds an `extra: Nat` field initialized to `0`, while an older function from version 1 is still running on a background thread. Why does consuming the old state once (`StateV1 %1 -> StateV2`) not solve in-flight call safety by itself?

<details><summary>Answer</summary>

`migrate: StateV1 %1 -> StateV2` guarantees the old state value is consumed once when migrating, but a function compiled against version 1's layout can still be executing on an active call frame. Runtime activation (`effect/evolution`) tracks active frames (`drain` or `coexist`) so old code finishes before its shared library unloads or before state layouts swap.

</details>

**Exercise 2.** Why should you mark an exported function `#[wrappable]` (or compile dependencies with `--preserve-wrap-hooks`) when attaching a `compiler/WrapFn` hook?

<details><summary>Answer</summary>

Without `#[wrappable]` or `--preserve-wrap-hooks`, cross-module inlining can copy the function body directly into callers in another package, bypassing the linker hook (`W-META-WRAP-INLINED`). Marking the target `#[wrappable]` keeps the call boundary intact so `Observe` and `Around` wrappers intercept every call reliably.

</details>

Next: [build a small order calculator](22-putting-it-together.md).
