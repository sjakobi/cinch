# Editors, analysis APIs, and diagnostics

A single incremental analysis engine serves all three compiler front ends: the CLI (`cinch`), the language server (`cinch lsp`), and the interactive REPL (`cinch repl`). Because they share one module graph, typechecker, and incremental cache, diagnostics and type queries in your editor always match terminal builds.

```sh
cinch check main.cinch                 # typecheck without codegen or linking (fastest loop)
cinch check --lint main.cinch          # typecheck and run lints together
cinch check --format sarif main.cinch  # export diagnostics and trace paths as SARIF
cinch fmt --check                      # verify standard formatting without modifying files
cinch lint --format sarif              # run static lints and export SARIF
cinch fix --strict main.cinch          # apply compiler-verified quick-fixes in place
cinch run main.cinch                   # typecheck, compile, link, and execute
cinch lsp                              # run the shared analysis over LSP stdio
```

`cinch check` exits with status `1` when it reports an error (`2` on CLI argument errors). `cinch run` forwards the compiled program's own exit code once execution starts, so inspect stderr rather than relying on exit status alone.

# Diagnostic ordering and message formats

Each compiler phase emits diagnostics in strict pipeline order, stopping before the next phase runs:

1. **Front end (lexer, layout engine, parser):** Reports syntax, tight-punctuation, layout, and attribute-lexing errors first.
2. **Module loader and checker (elaboration, types, effects, ownership, totality, proofs, safety assertions, `meta` rules):** Reports whole-module import failures and span-located semantic diagnostics.
3. **Lowering, codegen, and linking (`emit ir`, `emit object`, `build`, `run`):** Reports entry-point requirements, target-profile or capability admission errors, and native or WebAssembly linker failures.

Each producer formats its messages distinctly so the prefix immediately identifies which phase rejected your program:

| Format | Producer | Example |
| --- | --- | --- |
| `cinch: FILE: LINE:COL: message` | Lexer, layout engine, and parser | `cinch: main.cinch: 5:1: expected an expression, found end of input` |
| `cinch: LINE:COL: message (in FILE)` | Checker, elaborator, and `meta` rules | `cinch: 2:8: type mismatch: expected String, got Int (in main.cinch)` |
| `cinch: message` | Whole-module, import-graph, or driver rule without a single token span | `cinch: module nonexistent/module is imported, but nonexistent/module.cinch does not exist...` |

In interactive sessions, `cinch repl` wraps the same diagnostic with a source excerpt and caret:

```text
error: no instance for Add Bool
  at 1:3
  1 + True
    ^
```

Line and column numbers are **1-based**. Columns point to the start of the offending token, expression, or declaration (for example, the opening `"` of `"abc"`).

## Common parser diagnostics

Because the parser runs before name or type resolution, it names unexpected tokens by grammar class:

| Message | Typical cause |
| --- | --- |
| `expected an expression, found end of input` | Truncated expression or missing right-hand side at EOF. |
| ``expected `else`, found RBrace`` | An `if ... then ...` missing its `else` branch before the enclosing layout block ends. |
| ``expected `:`, found Where`` | A `where` clause written on a module, signature, instance, or data header instead of a function-local definition block. |
| ``expected `;` or `}` in the declaration block, found Equals`` | Explicit `{ ... }` block missing a separator or closing brace. |

# Checker diagnostics by category

| Category | Example message | Rule violated |
| --- | --- | --- |
| Type mismatch | `type mismatch: expected String, got Int` | Two unified types disagree (see the `expected`/`got` order note below). |
| Named slot mismatch | `slot input expected String, found Bool` | Compare the labelled arguments of the two applications of the same type. Check defaults on omitted slots. |
| Shape mismatch | `shape mismatch` | Check required field names and types, then check whether the defining module exports the record constructor. An inline literal must have exactly the requested fields. |
| Open shape update | `open shape must preserve its row` | Use the same named remainder and the same field types on both sides of the final arrow. |
| Literal type | `integer literal cannot have type String` | Numeric literal does not inhabit the expected type. |
| Application | `cannot apply a value of type Int` | Non-function value in callee position. |
| Unknown name | `unknown name quad` | Identifier is not declared or imported in scope. |
| Unknown type | `unknown type Nope` | Type constructor is not declared or imported in scope. |
| Missing module | `module nonexistent/module is imported, but nonexistent/module.cinch does not exist` | Import cannot be resolved in sibling files, vendored packages, or `cinch/stdlib`. |
| Missing instance | `no instance for Pretty Color` | Required type-class constraint has no matching instance in scope. |
| Effect row | `effect rows do not match: [] vs [IO r#844, ..r894]` | Expression performs effects not permitted by its declared effect row. |
| Multiplicity | `multiplicity %1: x must be used exactly once on every path, but is never used` | Linear (`%1`) or affine (`%aff`) usage count violated, including linear payloads of `Option`, tuples, records, and `data` declarations. |
| Signature honesty | `... %1 ... annotated ... linear ...` | A parameter whose type is linear (`%1`) omitted its explicit `%1` arrow annotation, or a `%1` value was passed to an unrestricted polymorphic parameter. |
| Region elision | `region-elided ... input parameter ... return` | `Ref T` or `Mut T` omitted its region outside an input parameter position (return type, `data` field, or type alias). |
| Borrow liveness | `use of consumed ... already consumed` | A local was borrowed or moved after being consumed, or consumed while a cursor view or partial application still holds a live loan. |
| Conflicting borrows | `conflicting arguments ... exclusively ... Mut` | Two exclusive borrows, a `Ref` and `Mut`, or a consume and borrow alias the same place in one call. |
| Auto-borrow | `cannot auto-borrow shared ... %many ... Mut` | A `Mut` argument auto-borrow requires a uniquely owned `%1`/`%aff` or `Mut` place; an ordinary shared local cannot be borrowed mutably. |
| Mutation purity | ``cannot mutate a `Mut` borrow`` | `refSet` or a mutating helper appears inside a pure `let`/`where`/`letrec` value binding instead of `do` sequencing. |
| Linear overwrite | `cannot overwrite linear or affine ... refSet` | `refSet` attempted to replace an entire `%1` or `%aff` resource, which would implicitly drop it. |
| Proof obligation | ``the obligation `n > 0` needs `Dec` evidence or a branch fact at this use`` | Refinement or index predicate not discharged by static facts or `decide`. |
| Exhaustiveness | `non-exhaustive patterns: constructor Green is not covered` | `case` expression or function clauses omit a reachable constructor. |
| Fixity | ``there is no fixity declared for the operator `<>`, and there is no default for an undeclared operator`` | Infix operator used without an `infix`/`infixl`/`infixr` declaration in scope. |
| Duplicate declaration | `duplicate signature for f` | Duplicate type signature or constructor name in one module (multiple defining equations for one function are valid clauses, not duplicates). |
| Field projection | `P is not a record; field projection needs a record type` | `.field` applied to a type without record fields (such as a plain sum `data` type). |
| Attribute placement | `` `#[inline]` is a hint on a function declaration `` | Attribute attached to an unsupported construct. |
| Entry point | ``this program has no `main`; `emit-ir`, `build`, and `run` need `main: Int` in the entry module`` | Executable/IR mode invoked on a library module, or `main` has an unsupported entry type. |

## Reading `expected` / `got` order

The unifier prints `type mismatch: expected <A>, got <B>` using the argument order passed at the checking site:

- At **function argument sites**, the checker passes the parameter's declared domain first and the argument's type second (`expected <param-type>, got <arg-type>`).
- At **bidirectional checking sites** (such as checking a definition body against its declared signature), the checker passes `(inferred, contextual)` to the unifier. As a result, `main: Int` paired with `main = "abc"` prints `expected String, got Int`.

Read both types alongside the column span rather than assuming `expected` is always the signature type.

## Internal metavariables in effect-row errors

When an expression performs an effect absent from its signature, the compiler reports the row mismatch along with internal region and row-tail metavariables (such as `r#844` and `..r894`) whose numeric suffixes vary per compilation:

<!-- cinch:reject contains="effect rows do not match" -->
```cinch
f: ([IO r] Unit) -> Unit -> Unit
f action _ = action

main: Int
main = 0
```

```text
cinch: 2:14: effect rows do not match: [] vs [IO r#844, ..r894] (in main.cinch)
```

Focus on the effect labels (`IO`, `Async`, `Cancel`, and so on) rather than the generated numeric suffixes.

# Worked diagnostics

## Type mismatch against a signature

<!-- cinch:reject contains="type mismatch: expected String, got Int" -->
```cinch
main: Int
main = "abc"
```

```text
cinch: 2:8: type mismatch: expected String, got Int (in main.cinch)
```

Column `8` points to `"abc"`. Fix whichever side carries the wrong contract: the signature or the body.

## Unknown name

<!-- cinch:reject contains="unknown name show" -->
```cinch
main: Int
main = show 1
```

```text
cinch: 2:8: unknown name show (in main.cinch)
```

`prelude` does not re-export `show`. Import `text/show` (or the module defining the operation you want), or call a formatting function already in scope.

## Missing imported module

<!-- cinch:reject contains="is imported, but nonexistent/module.cinch does not exist" -->
```cinch
import nonexistent/module

main: Int
main = 0
```

```text
cinch: module nonexistent/module is imported, but nonexistent/module.cinch does not exist beside the entry file or in any configured package
```

Toolchain standard library modules resolve automatically through the `cinch-base` package manifest. Any other import must resolve to a path-matched `.cinch` file beside the entry module or come from an installed package under `vendor/`.

## Non-exhaustive pattern match

<!-- cinch:reject contains="non-exhaustive patterns: constructor Green is not covered" -->
```cinch
data Color | Red | Green

main: Int
main = case Red of
  Red -> 0
```

```text
cinch: 4:8: non-exhaustive patterns: constructor Green is not covered (in main.cinch)
```

Cover every reachable constructor, or match a refined value whose type excludes the missing branch.

## Missing class instance

<!-- cinch:reject contains="no instance for Pretty Color" -->
```cinch
signature Pretty a
  pretty: a -> Int

data Color | Red

instance Pretty Int
  pretty n = n

render-color: Color -> Int
render-color c = pretty c

main: Int
main = 0
```

```text
cinch: 10:18: no instance for Pretty Color (in main.cinch)
```

Declare an `instance Pretty Color` block (all `instance` blocks are implicit by default), or add a constraint (`Pretty Color => Color -> Int`) so callers supply the instance.

# Programmable diagnostics, SARIF, and auto-fix

Teams often need project-specific rules (such as forbidding blocking calls in request handlers, or tracing untrusted HTTP inputs to SQL queries) to fail the build with the same clarity as built-in type errors. In Cinch, relational `meta rule` and `meta lint` blocks emit custom warnings and errors by writing rows to `compiler/Diagnostic`, while `#[allow(...)]` and `#[deny(...)]` write to `compiler/AllowLint` and `compiler/DenyLint` to tune severity per item or module.

| `compiler/Diagnostic` field | Purpose |
| --- | --- |
| `severity` | Diagnostic level (`Error`, `Warning`, or `Note`). |
| `code` | Stable diagnostic code (used by `#[allow]` / `#[deny]` and SARIF `ruleId`). |
| `span` | Source span highlighted in CLI and editor diagnostics. |
| `message` | Primary single-line diagnostic text. |
| `notes` | Additional context lines attached beneath the error. |
| `code_flow` | Ordered list of `(span, message)` steps explaining multi-hop dataflow or taint paths. |
| `suggest_edit` | Machine-applicable replacement edit verified before exposure. |
| `target` | Enclosing declaration target for lint suppression matching. |

## Exporting SARIF 2.1.0 (`cinch check --format sarif`)

Security and code-scanning pipelines need multi-step witness paths, not just a single error line, to show how an untrusted value reaches a dangerous sink. Running `cinch check --format sarif` emits standard **SARIF 2.1.0** JSON and populates each finding's `codeFlows` array directly from `compiler/Diagnostic.code_flow` (for example, stepping from an HTTP source through sanitizers to a database sink in `meta/dataflow` or `meta/taint` analyses).

## Applying verified quick-fixes (`cinch fix`)

Manual cleanups across dozens of lint sites waste developer time, while unverified regex replacements risk breaking builds. Running `cinch fix` applies patches recorded in `compiler/Diagnostic.suggest_edit` directly to your `.cinch` files. Pass `--strict` to re-run the incremental typechecker in memory after each patch and discard any suggestion that fails to compile cleanly.

## Explaining derived diagnostics (`cinch meta explain` and causal witnesses)

When a custom rule fires an unexpected error, you need to see which source declarations triggered the chain. Whenever a `meta insert diagnostics` rule draws premises from a derived `Table Open` relation (such as multi-hop taint or call reachability), the compiler automatically attaches multi-span `derivation step` notes tracing each hop from base facts to the failing site. Running `cinch meta explain <Table> <key>` prints the full recorded `DerivationTrace` (including `compiler/WrapFn` wrapper selections), and [`query/explain`](../library/data/query.md) reconstructs breadth-first `ProofTrace` trees inside Cinch code.

## Metaprogramming and wrapper diagnostic codes

Errors from Cinch-syntax Datalog tables, `query` stratification, custom `meta` rules, and `compiler/WrapFn` instrumentation carry stable codes so you can look them up or suppress warnings selectively:

| Code | Cause |
| --- | --- |
| `E-QUERY-STRATIFY` | Recursive `query` dependency cycle crosses a negative or aggregate barrier (`none?`, `count`, `group-by`, `sort-by`). |
| `E-META-STRATIFY` | Cyclic compile-time rule dependency crosses a negative or aggregate boundary (`none?`, `count`, etc.). |
| `E-META-TARGET` | `meta insert` target is a dynamic expression rather than a static top-level `Table Open` or `Table Equiv` binding. |
| `E-META-CONFLICT` | Two rules write conflicting values to the same key in `table/open-keyed`, a `Const` lattice, or a `#[check-conflicts]` lattice. |
| `E-TABLE-INCOMPLETE` | `table/close-total` omits one or more inhabitants of `Finite k`. |
| `E-TABLE-KEY-CONFLICT` | `table/close-total` receives conflicting unequal rows for the same inhabitant of `Finite k`. |
| `E-META-CONVERGENCE` | Compile-time `Table Open` / `Table Equiv` stratum did not converge within the 128-round limit. |
| `E-META-ORPHAN` | Generated `InstanceDecl` violates instance coherence or orphan ownership rules. |
| `E-META-UNHANDLED-DERIVE` | `deriving (...)` names a signature with no matching deriver rule in scope. |
| `E-META-HIDDEN-SYMBOL` | Reference touches a symbol hidden by `compiler/HideSymbol` in that scope. |
| `E-META-CAPABILITY` | Package `meta` plugin attempts a write outside its `.cinchpkg` `meta_plugins` grants. |
| `E-META-GEN-CYCLE` | Generated declaration cycle feeds back into `meta/types` or `meta/fields`. |
| `E-META-NONCONVERGENT` | Rule evaluation exceeded `#[meta-limit(...)]` iterations or row limits without converging. |
| `W-META-CARTESIAN` | Query joins unrelated tables without a shared key (silence with `#[allow(meta-cartesian)]`). |
| `E-CONVERT-REFL` | Reflexive `From` instance whose head unifies its source and target types (`As_Refl` owns identity conversions; see [Chapter 34](34-generic-conversions.md)). |
| `W-CONVERT-CYCLE` | Mutual `From` edges `A -> B` and `B -> A` without an `Iso` witness (control with `#![allow(convert-cycle)]` / `#![deny(convert-cycle)]`). |
| `W-CONVERT-DIAMOND` | Direct `From A C` edge and two-hop path `A -> B -> C` without a `FromCommutes A B C` witness (control with `#![allow(convert-diamond)]` / `#![deny(convert-diamond)]`). |

| Wrapper code | Cause |
| --- | --- |
| `E-META-WRAP-FORBIDDEN` | `compiler/WrapFn` targets a forbidden symbol (such as a `#[no-instrument]` function or primitive). |
| `E-META-WRAP-VERIFIED` | `Around` wrapper targets a verified `machine` or `#[rewrite]` function without `#[allow-wrap]`. |
| `E-META-WRAP-TYPE` | Wrapper function signature, effect row, or `%1` multiplicity mismatches the wrapped target, or its first parameter cannot hold the row's `static_meta` (`MetaDyn`, or `Symbol` for a `reflect/Symbol`). |
| `E-META-WRAP-UNORDERED` | Two `Around` middleware wrappers target the same function without a relative `outer_of` / `inner_of` / `compiler/WrapOrder` ordering edge. |
| `E-META-WRAP-CYCLE` | Relative wrapper ordering edges (`outer_of`, `inner_of`, `compiler/WrapOrder`) form a cycle. |
| `E-META-MOCK-IN-PROD` | `MockReplace` wrapper remains active during a non-test `cinch build`. |
| `W-META-WRAP-INLINED` | Cross-module inlining bypassed a `world` `WrapFn` hook (pass `--preserve-wrap-hooks` or mark exports `#[wrappable]`). |

# Isolating failures by compiler phase

Run the narrowest subcommand that reaches the failing stage:

| Command | Phases executed | Best used for |
| --- | --- | --- |
| `cinch check main.cinch` | Lexer, layout, parser, checker, `meta` rules | Syntax, imports, types, effects, ownership, and safety assertions (never invokes `clang`). |
| `cinch check --format sarif main.cinch` | Same as `check` + SARIF 2.1.0 output | Exporting diagnostics and `codeFlows` paths to CI code-scanning dashboards. |
| `cinch fix --strict main.cinch` | `check` + verified `suggest_edit` application | Automatically applying typechecked quick-fixes across a module or package. |
| `cinch emit-ir main.cinch -o out.ll` | `check` + specialization, RC lowering, LLVM emission | Separating typechecking from code-generation failures. |
| `cinch build main.cinch -o prog` | `emit-ir` + `clang` / `wasm-ld` linking | External C/Wasm symbol and archive link issues. |
| `cinch run main.cinch` | `build` + execution | Runtime exit codes and stdout/stderr behavior. |
| `cinch check main.cinch --rebuild` | `check` + unconditional package-store rewrite | Repairing a suspect package-store cache entry (see [Chapter 18](18-artifacts-and-incremental.md)). |

Diagnostic spans point either to your source token or to the generated AST provenance site (`ExpSite`) of a `meta rule` expansion. When an error originates inside generated code, fix the originating rule or declaration rather than weakening downstream signatures.

See [Chapter 01](01-using-the-compiler.md) for all CLI flags and [Chapter 16](16-support-and-roadmap.md) for intentional language and target boundaries.

# Editor integration and analysis APIs

The shared language server (`cinch/lsp`) surfaces compiler checks, optic exploration, and metaprogramming state directly inside your editor:

| Feature | How it helps while editing |
| --- | --- |
| **Optic recovery and hover** | Trailing `.` in paths like `.user.` recovers without breaking the parse tree, offers bidirectional field and constructor completion, and shows segment-by-segment optic kinds and focus types on hover. |
| **Readable signature hover** | Hover displays polymorphic type variables in canonical left-to-right order and omits leading `forall` unless custom binder ordering or `{inferred}` parameters require it. |
| **Inline badges (`#[lsp-badge]`)** | Lattices tagged with `#[lsp-badge("...")]` render converged facts inline (alongside effect, allocation, proof, and `[indexed]` table-lookup badges) with clickable `DerivationTrace` source spans on hover. |
| **Dynamic CodeLenses** | Live action links above declarations let you expand derived definitions, jump to `open data` constructors across modules, inspect `machine` state counts, browse converged `Table` / `meta rule` rows, or trace wrapper chains (`[inspect]`/`[why?]`). |
| **Interactive Infoview and rule rows** | Placing the cursor inside a `by ...` proof tactic displays hypotheses and goals before and after that step, while hovering a converged table, `[indexed]` lookup, or `meta rule` step shows row counts, index keys, and sample rows (backed by `meta/elab-info`: `convergedTable`, `indexedTableLookup`, `metaRuleStep`). |
| **Custom attribute help and scope hiding** | User-defined `meta attr` declarations populate `#[...]` completions with typo suggestions, and `compiler/HideSymbol` removes hidden items from completion lists. |
| **Verified fixes and call hierarchies** | Compiler-checked `suggest_edit` patches appear as verified code actions, `code_flow` maps to related diagnostic locations, and `prepareCallHierarchy` answers in $O(1)$ time. |

## Bundled editor support

The repository ships syntax grammars and editor configurations under `tooling/editors/` (not yet published to external marketplaces):

| Editor | Path | Provided features |
| --- | --- | --- |
| VS Code, Cursor | `tooling/editors/vscode/` | `.cinch` language definition, TextMate grammar, bracket/comment config, and LSP client |
| Vim | `tooling/editors/vim/` | Filetype detection (`ftdetect/cinch.vim`) and syntax highlighting (`syntax/cinch.vim`) |
| Emacs | `tooling/editors/emacs/cinch-mode.el` | `cinch-mode` (`prog-mode` derivative) with font-lock and `.cinch` `auto-mode-alist` |
| Sublime Text | `tooling/editors/sublime/Cinch.sublime-syntax` | Syntax definition for `.cinch` |
| Zed | `tooling/editors/zed/` | Extension manifest using `tooling/tree-sitter-cinch` |

For LSP launch commands (`cinch lsp` and `tooling/lsp-driver`), client configuration, supported JSON-RPC methods, and open-document behavior, see [Chapter 27](27-language-server.md). For interactive evaluation and `:t`/`:i`/`:browse` queries, see [Chapter 26](26-repl.md).

## Shared Rust analysis API (`cinch::analysis::Analysis`)

Custom tools and front ends can drive the incremental analyzer directly through `cinch::analysis::Analysis`:

| Method | Behavior |
| --- | --- |
| `set_document`, `remove_document` | Register or drop an in-memory buffer that overrides the on-disk file. |
| `update` | Incrementally recheck dirty modules and return an `UpdateReport` (`rechecked`, `kept`, `chain_ok`). |
| `file_diagnostics` | Return current diagnostics for a workspace-relative path. |
| `hover`, `definition`, `completions`, `kind_of`, `browse` | Type, symbol, and module queries used by the LSP and REPL. |
| `semantic_tokens` | Return classified token spans for one document. |

All paths returned by `Analysis` are workspace-relative; absolute paths appear only in URIs supplied by the caller.

# Reporting compiler bugs

Include the compiler commit or version, the exact command line, a minimal self-contained reproducer (including any sibling modules or `.wit` files), and the full diagnostic output. For LSP issues, include the editor client, workspace root, buffer save state, and failing request, redacting any private source text or rule inputs from protocol logs before sharing.
