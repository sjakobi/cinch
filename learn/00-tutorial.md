# Learn Cinch

This 25-chapter tutorial teaches you how to build native executables in Cinch, from modeling data with exhaustive checks to catching bugs like invalid inputs or leaked resources before your code runs. You need no prior Haskell or proof-assistant background.

[Start chapter 1: build and run a program](01-first-program.md)

# Prerequisites

You need a terminal, a text editor, and `clang` on `PATH` to link native executables. [Chapter 1](01-first-program.md) walks through installing `cinch` (or building it from source) and running your first binary.

# How to use the book

Work through the first ten chapters in order. Save each complete example as `main.cinch` in a fresh directory unless the chapter specifies a multi-file project (the filename supplies the module name, so no `module` header is needed). Commands assume `cinch` is on `PATH`. Runnable examples state their expected output or exit status, deliberately rejected programs quote the compiler diagnostic, and unmarked fragments cannot run on their own.

Chapters 1 to 21 and 23 to 25 each end with exercises and answers. Chapters 11 to 21 and 23 to 25 extend the foundations into effects, verification, and systems programming, while Chapter 22 builds a complete order calculator.

<span class="support-tag support-tag--planned">Coming soon</span> marks specified behavior that the compiler does not enforce yet, alongside the current boundary. The [support matrix](../reference/16-support-and-roadmap.md) summarizes these boundaries, and no runnable example depends on planned features.

# If you already know Haskell

Cinch shares curried functions, algebraic data types, pattern matching, type classes (`signature` and `instance`), and `do` notation, so you can skim familiar parts quickly. These five areas differ directly:

| Familiar ground | Chapter | What differs in Cinch |
| --- | --- | --- |
| Curried functions and arrow types | [3](03-functions.md) | Top-level definitions require signatures; `forall` is optional unless you need higher-rank types or custom `@T` order; `where` is strictly for function-local helpers. |
| `data` declarations and pattern matching | [4](04-data-and-matching.md) | `data` unifies variants and records (`data Item = { price: Nat, quantity: Nat }`); fields project with `item.price`, updates use `Item { ..item, price = 10 }`, and `.price` is a first-class optic. |
| Type classes | [9](09-signatures-and-instances.md) | Constraints use `=>`; `instance` declarations are implicit and unnamed by default (`named instance` opts into explicit naming); superclass entailment is explicit. |
| `do` notation | [11](11-handlers-and-sequencing.md) | Plain `do` is direct let-sequencing; `<-?` short-circuits `Result` and `Option` without changing signatures; `do (Result)` selects local sequencing; effects sit in prefix `[E] T` rows; `handle ... with Eff` works inline. |
| Lazy evaluation and infinite lists | [2](02-values-and-layout.md), [15](15-streams-and-producers.md), [16](16-explicit-laziness.md) | Evaluation is strict by default. Delay work explicitly with `[] T` computations or `~` memo bindings; infinite `codata` streams must be productive at each observation. |

Start at [chapter 2](02-values-and-layout.md) for literal, layout, and operator rules. Chapters [11](11-handlers-and-sequencing.md) through [14](14-dependent-types-and-proofs.md) introduce effect handlers, multiplicities, regions, refinements, and dependent indices with no direct Haskell equivalent.

# Part I: write and understand programs

| Chapter | What it covers |
| --- | --- |
| [1. Build and run your first program](01-first-program.md) | Build the compiler, save a complete program, check/format/lint/run it, and see a type error on purpose. |
| [2. Values, expressions, and layout](02-values-and-layout.md) | Types and literals, indentation blocks, function application, and tight punctuation. |
| [3. Functions, types, and local definitions](03-functions.md) | Arrow types, curried application, optional `forall` quantifiers, default totality, and `where` helpers. |
| [4. Model data and handle every case](04-data-and-matching.md) | Unified `data` for variants and records, deep updates, optics, coverage, and pattern order. |
| [5. Recursion, lists, and maps](05-recursion-and-collections.md) | Structural recursion, folds, tail accumulators, and ordered maps. |
| [6. Missing values, errors, and validation](06-options-results-and-validation.md) | `Option`, `Result` with named errors, `<-?` propagation, and boundary refinements. |
| [7. Numbers, text, and bytes](07-numbers-text-and-bytes.md) | Arbitrary-precision and machine integers, Unicode `String` and `Bytes` buffers, and explicit formatting. |
| [8. Split a program into modules](08-modules.md) | Multi-file projects, path-derived module names, export surfaces, nested modules, and standard library imports. |
| [9. Signatures, instances, and reusable operations](09-signatures-and-instances.md) | `signature` declarations, default-implicit `instance`s, `=>` constraints, and parameterized modules. |
| [10. Effects, capabilities, and a program that prints](10-effects-and-io.md) | Write prefix `[IO r]` effect rows, sequence steps with `do`, and share pure lexical config with `effect/reader`. |

# Part II: effects, resources, and evidence

| Chapter | What it covers |
| --- | --- |
| [11. Handle effects and select sequencing](11-handlers-and-sequencing.md) | Declare an operation, write inline `handle ... with` blocks (`effect/throw`), and use `<-?` or local `do (Result)`. |
| [12. Ownership, borrowing, and regions](12-ownership-and-regions.md) | Read a multiplicity annotation, put `%1` on a resource type, borrow without consuming, follow loan liveness, and see why mutation invalidates evidence. |
| [13. Refine values and make unsafe cases explicit](13-refinements-and-safe-operations.md) | Express `{ x: T \| P }` refinements, divide by a `NonZero` divisor, and discharge proof obligations. |
| [14. Dependent types, finite indices, and proofs](14-dependent-types-and-proofs.md) | Check an index before constructing it, track a vector's length, and compute with proofs. |
| [15. Productive streams and partial producers](15-streams-and-producers.md) | Build `codata` one layer at a time, see what mapping and filtering preserve, and bisimulate two streams. |
| [16. Delay work and memoize deliberately](16-explicit-laziness.md) | Delay work with `[] T`, share a result with a `~` memo binding, and match the tool to the lifetime. |
| [17. Structured tasks and cancellation](17-structured-concurrency.md) | Spawn and join tasks, handle cancellation checkpoints, and read capture modes on handles. |

# Part III: compilation, targets, and a complete program

| Chapter | What it covers |
| --- | --- |
| [18. Compile-time rules, queries, and macros](18-staging-and-macros.md) | Query compile-time and runtime tables with `data/table` and `data/query`, write recursive `query` fixed points, define typed `meta/attr` attributes, and generate checked declarations with `meta insert` and `quote-*`. |
| [19. Laws, rewrites, and performance](19-rewrites-and-performance.md) | Register rewrite laws with `#[rewrite]`, verify purity and linear barriers, apply attribute hints, and inspect optimizer reports. |
| [20. Foreign code, layouts, and target profiles](20-foreign-code-and-targets.md) | Declare a foreign boundary, handle imports, exports, and blocking, and read target evidence. |
| [21. State evolution and temporal contracts](21-upgrades-and-contracts.md) | Version live state with `Upgrade` instances, guard transitions with temporal invariants, and compose instrumentation safely. |
| [22. Build a small order calculator](22-putting-it-together.md) | Requirements, a complete implementation, boundary tests, and extensions in stages. |
| [23. State machines, fairness, and model checking](23-state-machines-and-model-checking.md) | Model protocols with `machine`, check safety and liveness under fairness, and verify `#[refines]` between models. |
| [24. Composing state machines and debugging models](24-composing-state-machines.md) | Compose multi-actor machines, verify assume-guarantee contracts, and inspect counterexamples with `cinch verify model`. |
| [25. Proving programs and mathematics](25-proving-programs-and-math.md) | Write pure-ASCII proofs from scratch with algebraic tactics, `calc` chains, `assert ... by`, and `data ... : Prop` predicates. |

# Keep a reference nearby

- [Compiler user's guide](../reference/00-guide.md): precise syntax, checking rules, commands, artifacts, and runtime controls.
- [Built-in and shipped libraries](../library/00-index.md): module APIs extracted from checked interfaces, with search and examples.
- [Compiler-provided vocabulary](../reference/20-compiler-vocabulary.md): special forms and operations installed by the checker.
- [Support matrix](../reference/16-support-and-roadmap.md): current compiler support and planned features.
