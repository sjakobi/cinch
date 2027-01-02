# Cinch compiler user's guide

This manual specifies the Cinch language, compiler CLI, type and effect systems, memory model, and toolchain for working developers. Use it when you need exact syntax, flags, or diagnostic rules; start with the [language tutorial](../learn/00-tutorial.md) if you want guided lessons with exercises.

# Reading a signature with braces

| Form | What it means |
| --- | --- |
| [`data Engine @{ input, output, error = String }`](04-types-and-kinds.md#named-type-parameters) | Declare named type slots. A missing kind means `Type`. |
| [`Engine { input = Bytes, ..e }`](04-types-and-kinds.md#named-type-parameters) | Fix one slot and capture the rest. Use `e.output` elsewhere in this signature. |
| [`forall b {..}.`](04-types-and-kinds.md#partially-explicit-quantification) | Choose `b` with `@T` and infer the remaining free variables. |
| [`{ port: Int } -> Int`](03-expressions-and-patterns.md#shape-arguments) | Accept one argument with a public `port` field. Name and compose these requirements with `shape`. |
| [`{ port = 8080 }` and `{ ..config, port = 8080 }`](03-expressions-and-patterns.md#contextual-construction-and-record-bindings) | Construct a record from context or update a known record. |
| [`listen _ { port = _ }`](03-expressions-and-patterns.md#argument-holes) | Leave two arguments for later, in written order. |
| [`effects App = [..Base, STM]`](09-effects-and-capabilities.md#effect-row-aliases) | Compose a named effect row with another effect. |

For a complete program, see [Reading a signature in the editor](27-language-server.md#reading-a-signature-in-the-editor).

# Chapters

## Toolchain and workflow
- [01 · Using the compiler](01-using-the-compiler.md): CLI commands, formatting and linting, compiler flags, cross-compilation, and build artifacts
- [18 · Artifacts, interfaces, and stores](18-artifacts-and-incremental.md): `.cpk` packed interfaces, manifests, package store, and incremental APIs
- [19 · Targets, platform proofs, SIMD, and Wasm](19-targets-and-components.md): target triples, capability proofs, SIMD dispatch, and Wasm/WIT
- [21 · Editors and diagnostics](21-editors-and-diagnostics.md): reading diagnostics by compiler phase and analysis APIs
- [26 · Interactive programming with the REPL](26-repl.md): session commands, TUI, and project reloading
- [27 · Language server and editor integration](27-language-server.md): `cinch lsp` protocol support and editor setup
- [28 · Documentation comments and API search](28-documentation.md): `-- |` comments, `cinch doc search`, HTML docs, and doctests
- [29 · Packages, manifests, and the registry](29-package-management.md): `.cinchpkg`, lockfiles, vendoring, publishing, and provenance
- [32 · File watching and reload-on-save](32-file-watching.md): kernel file watching and incremental reloading on save

## Core language
- [02 · Lexical structure and layout](02-lexical-structure.md): identifiers, tight punctuation rules, literals, operators, and indentation layout
- [03 · Expressions, bindings, and patterns](03-expressions-and-patterns.md): writing expressions, matching every case exhaustively, and updating records or optics
- [04 · Types, kinds, declarations, and inference](04-types-and-kinds.md): defining data types, tracking effects and ownership in signatures, and type inference rules
- [05 · Numbers, primitives, symbols, and text](05-numbers-and-primitives.md): choosing unbounded or fixed-width numbers, overflow policies, UTF-8 text, and byte buffers
- [07 · Modules, signatures, instances, and packages](07-modules-and-packages.md): organizing files into modules, controlling exports, and writing type-class instances
- [20 · Compiler-provided vocabulary](20-compiler-vocabulary.md): built-in types, values, special forms, and reserved compiler namespaces
- [34 · Generic conversions and zero-cost coercions](34-generic-conversions.md): `From`, `TryFrom`, `As`, `FromK`/`AsK`, apartness (`s # t`), `Iso`/`Prism` laws, refinement-upgraded narrowing, coherence audits, `ReprInto`/`retype`, `#[role(...)]`, and `deriving (Convert)`

## Safety, effects, and memory
- [06 · Refinements, narrowing, and obligations](06-refinements.md): enforcing bounds and invariants at compile time with refinement types
- [08 · Dependent types, proofs, and erasure](08-dependent-types-and-proofs.md): encoding length-indexed invariants and machine-checked proofs with zero runtime cost
- [09 · Effects, handlers, capabilities, and sequencing](09-effects-and-capabilities.md): tracking side effects, handling failures, scoping capabilities safely, and planned `using`/`try ... catch` cleanup and traces
- [10 · Ownership, regions, and reclamation](10-ownership-and-memory.md): preventing memory leaks and use-after-free with type-level multiplicities, region-elided borrows, path-sensitive loans, and planned external reclamation
- [11 · Laziness, memoization, and codata](11-laziness-and-codata.md): deferring evaluation, caching work on demand, and defining productive infinite streams
- [13 · Structured concurrency and runtime](13-concurrency-and-runtime.md): running scoped tasks with cancellation, transactions, fair handoffs, and safe blocking calls
- [17 · Runtime upgrades and temporal contracts](17-upgrades-and-temporal-contracts.md): migrating live state safely and model-checking state machines for safety and liveness
- [30 · Guide for TLA+ users and checkable value domains](30-tla-plus-guide-and-value-domains.md): translating TLA+ specs to Cinch and bounding state domains for model checking
- [22 · Safety assertions, must-use, and LLVM contracts](22-safety-assertions-and-llvm.md): enforcing strict safety profiles, checked boundaries, and LLVM contracts

## Systems programming and optimization
- [12 · Rewrites, laws, and optimization](12-rewrites-and-optimization.md): turning verified laws into compiler optimizations and inspecting optimizer reports
- [14 · Relational metaprogramming, Datalog, and wrapping](14-staging-and-macros.md): querying `Table Open` and `Table Closed` relations at runtime and compile time, recursive `query` fixed points, typed `meta/attr` attributes, `meta insert` rules, quotations, and safe function wrappers
- [15 · FFI, representation, and inline primitives](15-ffi-layout-and-attributes.md): calling C code safely, controlling ABI layout, and writing inline primitives
- [23 · Attributes and pragmas](23-attributes-and-pragmas.md): complete index of compiler-owned `#[...]` attributes and user-defined typed `meta/attr` attributes
- [24 · Type layout and runtime representation](24-type-layout.md): C layout, alignment, packing, transparent wrappers, and FFI boundaries
- [25 · Allocators and heap tuning](25-allocators.md): runtime memory variables, leak checking, heap caps, composable `mem/heap` strategies, destination-typed `In r a` allocation, and `#[global-heap]`
- [31 · How memory layout works](31-memory-layout.md): representation classes, niche fusion, bit-packing, pointer tagging, and block headers

## Status
- [16 · Current support and roadmap](16-support-and-roadmap.md): feature-by-feature status matrix across language, runtime, and tooling

# Finding library APIs

Use [**API Search**](/packages/search/) to query standard-library declarations by name or type signature (for example `(a -> b) -> List a -> List b` or `Result e a -> Option a`), or browse the [`stdlib` package](../library/00-index.md). Compiler-installed forms that live outside source modules appear in [compiler vocabulary](20-compiler-vocabulary.md).

# Reference conventions

## Support labels

A support tag applies to the specific construct beside it, not to an entire chapter:

| Tag | Meaning |
| --- | --- |
| <span class="support-tag support-tag--current">Current</span> | Implemented end to end in the compiler. |
| <span class="support-tag support-tag--partial">Partial</span> | A defined subset works; the chapter states the boundary directly. |
| <span class="support-tag support-tag--api">API only</span> | Exposed through library APIs or optional build features without a standard CLI command. |
| <span class="support-tag support-tag--planned">Coming soon</span> | Specified design direction not yet implemented. |

## Executable examples

`website/scripts/verify-doc-examples.mjs` checks and executes complete examples in `cinch` fences against `cinch` using HTML comment markers immediately before each fence:

| Marker | Assertion |
| --- | --- |
| `<!-- cinch:run exit=N [stdout="..."] -->` | Checks, builds, and runs the program, asserting exit status and optional exact stdout (JSON-encoded string). |
| `<!-- cinch:check -->` | Passes `cinch check` without linking (used for declarations such as external `foreign` symbols). |
| `<!-- cinch:reject contains="..." -->` | Fails `cinch check` with exit code 1 and stderr containing the quoted text. |
| `<!-- cinch:project group=NAME file=FILE -->` | Multi-file project sharing `group`; `exit=` and `stdout=` sit on the entry file (`file=main.cinch`). |

Unmarked `cinch` blocks are isolated syntax fragments, not standalone modules. (`cinch test` doctest fences are a separate mechanism for library documentation comments; see [Chapter 28](28-documentation.md).)

## Reading diagnostics

Compiler diagnostics follow three formats depending on which stage rejected the program:

```text
cinch: main.cinch: 3:1: expected `=`, found identifier `x`          -- lexer, layout, parser
cinch: 4:8: type mismatch: expected String, got Int (in main.cinch) -- checker and later stages
cinch: main.cinch: No such file or directory (os error 2)           -- driver, linker, store
```

The compiler numbers generated placeholder IDs per run (regions such as `r#845`, metavariables such as `?i550` and `?r895`, and memo placeholders such as `?m2015`), so only the surrounding text stays fixed across runs.

## Signature notation

Lowercase letters (`a`, `b`, `e`) in signatures denote type or row variables; `r` denotes a runtime or region identity.
