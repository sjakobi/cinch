# Consolidated Cinch CLI Hierarchy

**Status:** Active Design & Implementation Specification (companion to [`lint-and-deslop.md`](lint-and-deslop.md) and [`formatter.md`](formatter.md)).

---

## 1. Two-Level Command Tree

`cinch --help` presents **9 daily developer verbs** at the root, **8 domain noun groups**, and **4 structured option namespaces** (`-C`, `-V`, `-W/-D/-A`, `-Z`), keeping all legacy flat bootstrap flags as silent parser aliases for `stage0.lock.json` compatibility.

```text
cinch — compiler and toolchain for the Cinch programming language

Daily commands:
  check       Type, effect, ownership, totality, and proof check (-w/--watch, --lint)
  build       Compile packages or files into binaries, libraries, or objects
  run         Compile and run a target (--backend llvm|fast|jit, -w/--watch)
  test        Run unit, property, doc (--doc), meta (--meta), or mutation (--mutate) tests
  bench       Run benchmarks
  fmt         Format Cinch source files conventionally (--check, --diff, --stdin)
  lint        Run architectural (deslop), perf, boundary, idiom (hlint), and slop lints
  fix         Apply verified lint fixes, symbol renames, qualifications, and codemods
  repl        Start an interactive REPL session

Toolchains & introspection:
  pkg         Manage dependencies, lockfiles, and base artifacts (add, install, base-artifact)
  doc         Build, serve, search, and query documentation (build, search, lookup, render)
  verify      Formal verification (prims, codegen, proof-state, mutate)
  meta        Inspect compile-time relational tables & rules (schema, query, inspect, explain, graph, stats, diff)
  emit        Emit or diff intermediate artifacts (core, ir, object, interfaces, bodies, cxx)
  hotpatch    Inspect, verify, bundle, and roll back live-patchable modules
  lsp         Run the Language Server Protocol server over stdio
  daemon      Manage the resident compiler server (start, status, ping, stop)
```

---

## 2. Subcommand Consolidation

- **Quality Triad (`fmt`, `lint`, `fix`):**
  - `cinch fmt [paths...] [--check] [--diff [<rev>..<rev>]] [--stdin]`
  - `cinch lint [paths...] [-W <rule>] [-D <rule>] [-A <rule>] [--only <packs>] [--ignore <rules>] [--baseline [<file>]] [--update-baseline] [--ratchet] [--diff <rev>..<rev>] [--format human|agent|json|sarif] [-w]`
  - `cinch fix [paths...] [--dry-run] [--suggested] [--rule <code|pack>] [--diff <rev>..<rev>]`
  - `cinch fix rename --module <m> --from <old> --to <new> [--kind value|type|class|constructor|field] [--owner <T>] [--dry-run]`
  - `cinch fix qualify --module <m> --alias <a> [paths...] [--dry-run]`
  - `cinch fix imports [paths...] [--dry-run]`
  - `cinch fix codemod [<rules.json>] [--plugin <mod>:<entry>|all] [--list-plugins] [--dry-run]`
- **Unified Backends & Watch Mode:**
  - `--backend llvm|fast|jit` on `build` / `run` / `test` / `bench` absorbs top-level `stage4` and `jit` (`--fast` remains shorthand for `--backend fast`).
  - `-w` / `--watch` on `check`, `build`, `run`, `test`, and `lint` absorbs `cinch watch <cmd>`.
- **Unified `verify`:**
  - `cinch verify <prims|codegen|model|proof-state|mutate>` unifies `verify-prims`, `verify-codegen`, `model`, `proof-state`, and `mutate --verify`.
- **Unified `emit`:**
  - `cinch emit <core|core-check|core-diff|ir|object|interfaces|bodies|cxx>` unifies `emit-ir`, `emit-object`, `core`, `cxx`, `--emit-interfaces`, and `--emit-bodies`.
- **Unified `daemon` & `pkg`:**
  - `cinch daemon <start|status|ping|stop>` replaces `--serve` / `serve`, while internal bootstrap workers move to `-Z worker=object|ir|stream`.
  - `cinch pkg base-artifact` absorbs top-level `base-artifact`.

---

## 3. Scoped Option Namespaces (`-C`, `-V`, `-W/-D/-A`, `-Z`)

| Namespace | Options |
| --- | --- |
| **`-C <k>[=<v>]` (Codegen)** | `opt-level=0..3`, `inline=on\|off\|threshold\|benefit`, `simplifier-iters=<n>`, `stack-alloc=on\|off`, `stack-frame-limit=<bytes>`, `reclaim=perceus\|none`, `unfoldings=emit\|consume=<pkg>\|omit`, `link-obj=<path>`, `runtime-archive=<path>`, `allow-raw-link=<pkg>`, `shared` |
| **`-V <k>[=<v>]` (Verify)** | `profile=dev\|strict\|jpl`, `prims=default\|strict\|lax\|off`, `deny-todo`, `proof-cache=<dir>`, `replay-only` |
| **`-W / -D / -A` (Lints)** | `-W <pack\|code>` (warn), `-D <pack\|code>` (deny as error; `-D warnings`), `-A <pack\|code>` (allow/ignore) |
| **`-Z <k>[=<v>]` (Internal)** | `dict-calls=direct\|indirect`, `saturate-partial=on\|off`, `late-known-ctor=on\|off`, `contify=on\|off`, `specialise-args=on\|off`, `escape-report`, `rc-debug`, `print-link-plan`, `dump-core=<stage>`, `dep-check=interface\|source`, `iface-private=<mod>`, `check-platform=<spec>`, `worker=ir\|stream\|object` |
