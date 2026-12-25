<div align="center">
  <img src="website/public/brand/cinch-wordmark-instrument-v2.webp" alt="Cinch" width="540">
</div>

<p align="center">
  <strong>Strict functional systems language with dependent and refinement types, row-typed effects, linear ownership, and precise reference counting.</strong><br>
  Compiles through LLVM and WebAssembly to native binaries without a garbage collector.
</p>

<p align="center">
  <a href="https://cinch.systems">Website</a> &middot;
  <a href="https://cinch.systems/documentation/">Documentation</a> &middot;
  <a href="learn/00-tutorial.md">Tutorial</a> &middot;
  <a href="reference/00-guide.md">User guide</a> &middot;
  <a href="https://cinch.systems/downloads/">Downloads</a>
</p>

This repository contains the language, the Rust bootstrap compiler (`seed/`), the self-hosted Cinch compiler (`compiler/`), the runtime and standard library, first-party packages, tooling, and the source for [cinch.systems](https://cinch.systems).

## When to try Cinch

Cinch suits programs where you want to model valid states with data types, keep effects visible in function signatures, and compile to native code. If you like Elm's pattern matching, try writing the pure part of a program first. You can add [refinements](reference/06-refinements.md) for properties such as valid array indices and [ownership constraints](reference/10-ownership-and-memory.md) for resources that must be consumed exactly once.

For an on-device music library, a useful first project is matching tracks from existing fingerprints. Represent a match as unique, ambiguous or missing, and test that ambiguous candidates stay separate. Keep file scanning and audio decoding at the [I/O boundary](reference/09-effects-and-capabilities.md). A type can enforce that a fingerprint has the expected length. Deciding whether two recordings are the same still needs real examples and a tested matching policy.

Check the [support matrix](reference/16-support-and-roadmap.md) and build on your target device before committing to a port. If you already have reliable Rust or Zig decoders, keep them behind a [foreign interface](reference/15-ffi-layout-and-attributes.md). If the team already uses Rust, compare the code for ambiguous matches, the diagnostics for invalid states, and the work of packaging both builds. Rust has a broader choice of audio libraries. Cinch lets you state constraints such as fingerprint length at the function boundary and track I/O in the result type. For an array-heavy fingerprinting kernel, benchmark the same workload in a specialized array language such as Futhark. Measure scan time, peak memory and latency on the target hardware.

## Highlights

Cinch lets you put a rule in a type and have the compiler enforce it at every call site:

```cinch
import data/nat as nat
import data/non-zero as non-zero

ratio: Nat -> Nat -> Option Nat
ratio n d = case non-zero/nat d of
  None -> None
  Some divisor -> Some (nat/div n divisor)
```

`nat/div` accepts only a `NonZero Nat` divisor, so `ratio` validates `d` once and passes the evidence along. Proofs and indices are erased before code generation, and the same type system covers dependent types (`Fin n`, `Vec n a`) and proof tactics.

- **Memory without a garbage collector.** Linear and affine multiplicities (`%1`, `%aff`), region-scoped borrows, and Perceus reference counting manage memory, with stack allocation and typed arenas for predictable allocation.
- **Effects in every signature.** A row such as `[IO r]` states what a function may do; pure code cannot perform I/O. Handlers and lexical capabilities keep errors, state, and environment access explicit and composable.
- **Native code and wider targets.** LLVM generates native binaries for Linux and macOS and compiles to WebAssembly; `foreign import` and `cinch cxx` connect C and C++; structured concurrency, STM, automatic differentiation, and data-parallel GPU backends are built in.
- **A compiler that builds itself.** `compiler/` is written in Cinch and bootstraps through four stages to a verified Stage 2/Stage 3 fixed point, starting from the Rust compiler in `seed/`.

> [!NOTE]
> Cinch is under active development. The [support matrix](reference/16-support-and-roadmap.md) records the current implementation boundary.

## Get started

### Install a nightly binary

Install the latest checked Stage 3 compiler on Apple Silicon macOS or Linux (x86-64, ARM64):

```sh
curl --proto '=https' --tlsv1.2 -fsSL https://cinch.systems/install.sh | sh
```

This verifies the SHA-256 checksum, installs `cinch` to `~/.local/bin/cinch`, and avoids macOS browser quarantine. Manual downloads and checksums are also available on the [downloads page](https://cinch.systems/downloads/).

### Build from source

The following source build uses Rust with Cargo, Python 3 to read the runtime path, and `clang` 19 or newer (`devenv shell` supplies these along with LLVM, Tree-sitter, and Node 24):

```sh
devenv shell

# Builds the self-hosted compiler at build/bootstrap/stage3/cinch:
tooling/bootstrap.sh build --stage 3
stage="$PWD/build/bootstrap/stage3"
export PATH="$stage:$PATH"
objects="$stage/base-objects.json"
runtime=$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["runtime_archive"])' "$objects")

cinch check examples/compiler/fib.cinch
cinch --interfaces "$stage/base.cpk" --objects "$objects" run "$runtime" fib examples/compiler/fib.cinch
```

If the toolchain is already installed, skip `devenv shell`. To also run the full fixed-point verification check, use `tooling/bootstrap.sh check` (see [tooling/README.md](tooling/README.md) for caching and build options). Note that the Rust compiler in `seed/` is only an internal bootstrap seed for building the self-hosted compiler from scratch and is not intended for direct user consumption. Next, work through [Chapter 1: Build and run your first program](learn/01-first-program.md).

The native commands below use the matching compiler, interfaces, objects and runtime from the source build above. The standalone nightly can check a self-contained file without these artifacts.

| Task | Command |
| --- | --- |
| Check a program | `cinch check main.cinch` (add `--lint` or `-w` to re-check on save) |
| Run a program | `cinch --interfaces "$stage/base.cpk" --objects "$objects" run "$runtime" answer main.cinch` |
| Build an executable | `cinch --interfaces "$stage/base.cpk" --objects "$objects" build "$runtime" answer main.cinch` (writes `answer.exe`) |
| Format source files | `cinch fmt` (use `--check` in CI) |
| Lint source files | `cinch lint` |
| Apply safe automated fixes | `cinch fix` (add `--dry-run` to preview) |
| Emit LLVM IR or Core IR | `cinch emit ir main.cinch -o main.ll` / `cinch emit core main.cinch` |
| Start the REPL or language server | `cinch repl` / `cinch lsp` |

See [Using the compiler](reference/01-using-the-compiler.md) for the full command reference, compiler flags, targets, and build artifacts.

## Documentation

| Resource | Use it for |
| --- | --- |
| [Documentation hub](documentation.md) | Entry point for all guides and task-based links (published at [cinch.systems/documentation](https://cinch.systems/documentation/)) |
| [Language tutorial](learn/00-tutorial.md) | Guided 24-chapter introduction from your first native binary through concurrency and proofs |
| [Compiler user's guide](reference/00-guide.md) | Exact syntax, types, effects, memory model, CLI, FFI, packages, and diagnostics |
| [Standard library reference](library/00-index.md) | Generated API reference for `cinch/stdlib`, also searchable at [cinch.systems/packages/search](https://cinch.systems/packages/search/) |
| [Support matrix](reference/16-support-and-roadmap.md) | What each compiler stage implements today |
| [Specifications](specifications/) | Normative language, grammar, FFI, concurrency, runtime, and Wasm specifications |
| [Design notes](design/README.md) | Architecture, compilation modes, ownership, runtime design, and roadmap |

## Repository layout

| Path | Contents |
| --- | --- |
| [`seed/`](seed/README.md) | Internal Rust bootstrap seed (Stage 0, not for end-user consumption) and the `cinchruntime` runtime crate |
| [`compiler/`](compiler/README.md) | Self-hosted Cinch compiler, bootstrap pins, conformance notes, and verification evidence |
| `learn/`, `reference/`, `library/` | Tutorial, compiler user's guide, and generated standard library reference |
| `specifications/`, [`design/`](design/README.md) | Normative specifications and architecture documentation |
| `examples/` | Runnable examples and the [example catalogue](examples/catalogue.md) |
| `packages/` | First-party Cinch packages and package catalogue |
| [`tooling/`](tooling/README.md), `tools/` | Bootstrap and build scripts, Tree-sitter grammars, editor integrations, and verification/benchmark drivers |
| [`website/`](website/README.md) | Astro + Starlight site published at [cinch.systems](https://cinch.systems) |
| `registry/`, `benchmarks/`, `tests/` | Package registry prototype, benchmarks, and cross-cutting tests |

## Building and testing

The self-hosted compiler is built by a four-stage ladder: the Rust seed compiles the Stage 1 Cinch compiler, then Stage 1 compiles Stage 2 and Stage 2 compiles Stage 3. Stage 2 and Stage 3 must produce byte-identical output.

```mermaid
flowchart LR
    seed["Rust seed (seed/)"] --> stage1["Stage 1"]
    sources["Cinch compiler sources (compiler/)"] --> stage1
    stage1 --> stage2["Stage 2"]
    stage2 -->|"byte-identical check"| stage3["Stage 3 (fixed point)"]
```

```sh
# Rust compiler and runtime tests
cargo test --manifest-path seed/Cargo.toml --lib
cargo test --manifest-path seed/runtime/Cargo.toml

# Full four-stage self-hosting bootstrap ladder, including the fixed-point check
tooling/bootstrap.sh check

# Fast incremental build of the self-hosted compiler
tooling/module-build.sh
```

[Buck2 targets](ci/README.md) drive compiler, website, registry and [hosting](infra/README.md) checks.

[tooling/README.md](tooling/README.md) covers per-module builds, the shared bootstrap cache, PGO, nightly publishing, and CI tooling. Compiler internals are in [compiler/README.md](compiler/README.md) and [seed/README.md](seed/README.md); website development is in [website/README.md](website/README.md).

## License

Cinch is licensed under the [Apache License, Version 2.0 with the LLVM Exception](LICENSE) (`Apache-2.0 WITH LLVM-exception`).
