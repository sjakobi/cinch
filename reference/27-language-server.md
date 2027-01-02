# Language server and editor integration

<span class="support-tag support-tag--current">Current</span> **Cinch ships a built-in stdio Language Server Protocol (LSP) server (`cinch lsp`) so your editor displays the exact types, effect rows, proof goals, allocation bounds, and diagnostics that `cinch check` produces.** Because the server runs on the same incremental analysis engine as the CLI and REPL, editor feedback never drifts from compiler checks.

Syntax highlighting (TextMate grammars or tree-sitter) and language-server analysis are separate: coloured tokens in your editor do not by themselves mean `cinch lsp` is running.

# Launching the server

Start the language server over standard input and output:

```sh
cinch lsp
```

`cinch lsp` speaks JSON-RPC 2.0 framed with `Content-Length` headers over stdin and stdout, reserving stderr for logs. Running it interactively in a shell blocks while it waits for the first framed request.

Clients that expect a standalone executable can run the wrapper binary in `tooling/lsp-driver/`:

```sh
cargo run --quiet --manifest-path tooling/lsp-driver/Cargo.toml --release
```

Generic LSP client settings:

| Setting | Value |
| --- | --- |
| Command | `cinch` (or the absolute path to the compiler binary) |
| Arguments | `["lsp"]` |
| Transport | stdio |
| Language ID | `cinch` |
| File extension | `.cinch` |
| Workspace root | Project root directory (`rootUri`) |

# Supported protocol methods

Any request outside the table below returns JSON-RPC error `-32601` (`method not found`).

| Method | Kind | Behaviour |
| --- | --- | --- |
| `initialize` | request | Records `rootUri`, initializes project analysis, and returns server capabilities. |
| `initialized` | notification | No-op. |
| `workspace/didChangeConfiguration` | notification | No-op. |
| `textDocument/didOpen` | notification | Registers the buffer and publishes diagnostics for open documents. |
| `textDocument/didChange` | notification | Replaces the buffer with the final entry of `contentChanges` (full sync) and republishes diagnostics. |
| `textDocument/didClose` | notification | Drops the buffer from analysis and clears its diagnostics. |
| `textDocument/hover` | request | Shows proof goal state inside tactics/holes, segment types on optics, `machine` summaries, derivation traces on badges, or canonical `name: scheme` signatures. |
| `textDocument/definition` | request | Jumps to the signature line of a declaration, `machine` action, or `extend` variant. |
| `textDocument/completion` | request | Suggests in-scope symbols, optic segments after `.`, and attribute fields inside `#[...]`, excluding hidden symbols. |
| `textDocument/inlayHint` | request | Renders inline effect, allocation, proof, and custom `#[lsp-badge]` annotations. |
| `textDocument/codeLens` | request | Renders interactive lenses on derived types, `open data`, `machine`, metadata tables/rules, and wrapped functions. |
| `textDocument/codeAction` | request | Offers `✓ verified` quick-fixes that passed an in-memory incremental typecheck. |
| `textDocument/formatting` | request | Formats the document using `cinch fmt`. |
| `textDocument/prepareCallHierarchy` | request | Opens caller and callee hierarchies in $O(1)$ from indexed call tables. |
| `textDocument/semanticTokens/full` | request | Returns the delta-encoded full-document semantic token array. |
| `cinch/proofGoal` | request | Returns structured proof goals at `{ textDocument, position }`. |
| `cinch/proofGoals` | request | Returns every proof goal in `{ textDocument }` in source order. |
| `meta/elab-info` | request | Returns tactic step before/after goals and live `meta rule` intermediate rows at `{ textDocument, position }`. |
| `shutdown` | request | Marks shutdown and returns `null`. |
| `exit` | notification | Exits the message loop. |

Because the server advertises full synchronization (`textDocumentSync: 1`), `didChange` uses only the last entry's `text`; clients configured to send incremental range edits will corrupt server buffers.

# Protocol walkthrough

Consider a two-file project with `util.cinch` and `main.cinch`:

<!-- cinch:project group=27-language-server-session file=util.cinch -->
```cinch
double: Int -> Int
double n = n + n

quad: Int -> Int
quad n = double (double n)
```

<!-- cinch:project group=27-language-server-session file=main.cinch exit=84 -->
```cinch
import util

main: Int
main = quad 21
```

`cinch run main.cinch` compiles both modules and exits **84**. The wire transcript below omits `Content-Length` headers, using `-->` for client messages and `<--` for server responses.

## `initialize`

```text
--> {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"processId": null, "rootUri": "file:///path/to/project", "capabilities": {}}}
<-- {"id": 1, "jsonrpc": "2.0", "result": {"capabilities": {"callHierarchyProvider": true, "codeActionProvider": true, "codeLensProvider": {"resolveProvider": false}, "completionProvider": {"resolveProvider": false, "triggerCharacters": [".", "["]}, "definitionProvider": true, "experimental": {"elabInfoProvider": true, "proofGoalProvider": true}, "hoverProvider": true, "inlayHintProvider": true, "semanticTokensProvider": {"full": true, "legend": {"tokenModifiers": [], "tokenTypes": ["keyword", "variable", "function", "type", "class", "enumMember", "method", "property", "namespace", "number", "string", "operator", "comment"]}}, "textDocumentSync": 1}, "serverInfo": {"name": "cinch", "version": "0.1.0"}}}
```

## `textDocument/didOpen`

Opening `util.cinch` and then `main.cinch` publishes diagnostics for open buffers on each update:

```text
--> {"jsonrpc": "2.0", "method": "textDocument/didOpen", "params": {"textDocument": {"uri": "file:///path/to/project/util.cinch", "languageId": "cinch", "version": 1, "text": "double: Int -> Int\ndouble n = n + n\n\nquad: Int -> Int\nquad n = double (double n)\n"}}}
<-- {"jsonrpc": "2.0", "method": "textDocument/publishDiagnostics", "params": {"diagnostics": [], "uri": "file:///path/to/project/util.cinch"}}
--> {"jsonrpc": "2.0", "method": "textDocument/didOpen", "params": {"textDocument": {"uri": "file:///path/to/project/main.cinch", "languageId": "cinch", "version": 1, "text": "import util\n\nmain: Int\nmain = quad 21\n"}}}
<-- {"jsonrpc": "2.0", "method": "textDocument/publishDiagnostics", "params": {"diagnostics": [], "uri": "file:///path/to/project/main.cinch"}}
<-- {"jsonrpc": "2.0", "method": "textDocument/publishDiagnostics", "params": {"diagnostics": [], "uri": "file:///path/to/project/util.cinch"}}
```

**Open-buffers-only rule:** the server does not read unopened sibling files from disk. Opening `main.cinch` while `util.cinch` is closed produces `unknown module util` until `util.cinch` is opened.

## `textDocument/hover`

Querying `{line: 3, character: 7}` (the `q` of `quad` in `main = quad 21`) returns the canonical type signature:

```text
--> {"jsonrpc": "2.0", "id": 2, "method": "textDocument/hover", "params": {"textDocument": {"uri": "file:///path/to/project/main.cinch"}, "position": {"line": 3, "character": 7}}}
<-- {"id": 2, "jsonrpc": "2.0", "result": {"contents": {"kind": "markdown", "value": "```cinch\nquad: Int -> Int\n```"}}}
```

Written signatures keep explicit `forall` binders. Inferred signatures may omit `forall` when type variables appear in left-to-right order.

Positions without a recorded symbol or expression site (such as integer literals) return `null`:

```text
--> {"jsonrpc": "2.0", "id": 6, "method": "textDocument/hover", "params": {"textDocument": {"uri": "file:///path/to/project/main.cinch"}, "position": {"line": 3, "character": 12}}}
<-- {"id": 6, "jsonrpc": "2.0", "result": null}
```

Hovering over a `machine` name (or a `#[refines]` target) returns a summary with explored state and edge counts, deadlocks, symmetry/POR statistics, action domains, and `PASS`/`FAIL` verdicts for every `#[invariant]` and `#[liveness]` property, even while a check is failing so you can inspect the model as you fix it.

Hovering over a converged Cinch-syntax Datalog table (`Table Open a`, `Table Closed a`, `Table Equiv (a, a)`, `TotalTable k a`, or `meta/attr` binding) appends its converged row count, `meta insert` site count, indexed keys (such as `.path`, `(.method, .path)`, `total key`, or `element`), and sample rows. Hovering over an indexed `query/by`, `lookup-total`, `equiv-rep`, or `same-equiv?` lookup displays **Indexed lookup** `` `[indexed]` `` along with the target table, key, and whether `query/one` fused to a single-row scalar lookup.

## Reading a signature in the editor

Open this file and hover over `start` in `main`. Its argument is
`e.input`, and the engine supplies the collection of slots named `e`.
The same spelling appears in completion details. Hover over `read-port`
to see `Options -> Int`. Go to definition on `Options` to see which fields
the caller must supply.

<!-- cinch:run exit=42 -->
```cinch
-- | Conversion with a caller-selected result.
data Engine @{
  input,
  output,
  error = String,
} = { apply: input -> output, err: error }
-- | Request parameters.
shape Options = { port: Int }
-- | Effects needed to serve a request.
effects App = [IO, STM]
-- | Convert the input.
start:
  e.input ->
  Engine { ..e } ->
  e.output
start arg engine = engine.apply arg
engine: Engine { input = Bool, output = Int }
engine = { apply = (\b -> if b then 40 else 0), err = "" }
-- | Read the port.
read-port: Options -> Int
read-port config = config.port
serve: { port: Int } -> App Int
serve config = config.port
choose: forall b {..}. a -> b -> b
choose x y = y
main: Int
main = start True engine + read-port { port = 2 }
```

The two compilers use the source signature for editor display when it is
available. This keeps named slots, projections, `forall b {..}`, shapes
and effect aliases readable after type checking. Generated adapter names
are omitted from completion lists. A compiled interface can retain slot
labels without retaining the author's exact choice of puns or aliases.

To check the self-hosted server directly, run
`build/bootstrap/stage3/cinch --interfaces build/bootstrap/stage3/base.cpk lsp`.
The Stage 3 tests exercise framed JSON-RPC requests, including a document
change that renames the shape and updates the next hover.

## Optic path hover and completion

Chaining field and container optics such as `.user.address.city` often happens while the path is half-typed, and a trailing dot would normally cause a syntax error that wipes out editor assistance. The parser recovers from an incomplete trailing dot (`OpticSeg::Incomplete` internally) so hover and completion stay live mid-expression.

When you trigger `textDocument/completion` after `.` (for example `order |> set .user.` or `set .user. "Portland" order`), the checker infers the source type from either the left pipe expression or sibling arguments on the right:

- **Record fields** appear with their field type, flagging fields referenced by later proof or dependent fields as read-only `Getter` optics.
- **Sum constructors** appear as `Prism` steps (`.Some`, `.Ok`).
- **Container traversals and lookups** appear as `.[]` (`IxTraversal` with its index type) and `.[key]` (`Affine`).

Hovering any individual segment inside a completed path shows that step's type, the cumulative optic kind up to the cursor (`Lens`, `Prism`, `Affine`, `Traversal`, `Getter`), accumulated index types (such as `IxTraversal [GroupId, Nat] Org Member`), and the focus type at that segment.

## Interactive proof Infoview (`cinch/proofGoal`, `meta/elab-info`)

When writing a proof or debugging a metadata query, you need to see what facts hold at each step rather than only whether the whole block passed. The compiler captures live proof snapshots during checking (including when a proof fails or contains a `_` hole) and serves them on hover and through the InfoView queries `cinch/proofGoal` and `meta/elab-info`.

Hovering anywhere inside a tactic block (`by ...`, `by todo`), a `proof/` helper (such as `proof/search`), or a `_` hole shows:

- Status (`✓ Proved by <tactic>`, `Unfinished proof (\`by todo\`)`, `✗ Unsolved goal`, or `Typed hole`) and enclosing declaration.
- Local bindings and hypotheses (`name: prop`), flagging mutable facts invalidated by a later write (`-- [invalidated: stale evidence: ...]`).
- Expected goal (`⊢ <goal>`) and simplified form (`-- reduced: ...`), plus a step-by-step trace on compound tactics such as `by { refl; assumption; linear }` or `by t1 <|> t2`.

Editor InfoViews query structured goal JSON and elaboration traces directly:

```text
--> {"jsonrpc": "2.0", "id": 10, "method": "cinch/proofGoal", "params": {"textDocument": {"uri": "file:///path/to/project/main.cinch"}, "position": {"line": 4, "character": 25}}}
<-- {"id": 10, "jsonrpc": "2.0", "result": {"goals": [{"declaration": "frame-bound", "goal": "(n + 22) <= 16406", "hypotheses": [{"kind": "local", "name": "n", "status": "active", "type": "Nat"}, {"kind": "fact", "name": "h", "status": "active", "type": "n <= 16384"}], "range": {"end": {"character": 31, "line": 4}, "start": {"character": 23, "line": 4}}, "reducedGoal": null, "refinedVars": [], "siteKind": "tactic", "status": {"byTactic": "omega", "kind": "proved", "usedHypotheses": ["h"]}, "steps": [{"outcome": "succeeded", "tactic": "omega"}], "tactic": "omega"}]}}
```

For Datalog, `meta/elab-info` reports the result at the cursor.

- A converged `Table` or `TotalTable` returns `convergedTable` with `rowCount`, `insertSites`, `indexes` and `sampleRows`.
- An indexed lookup returns `indexedTableLookup` with `table`, `column`, `fusedOne` and `reason`. Its badge is `[indexed]`.
- A generic call returns `relationalFallback` with a `reason` when the planner can explain why a rewrite did not apply. An outer call can stay generic while its inner generator uses an index.
- A `meta rule` bind or guard shows intermediate row counts and sample rows.

Clients should dispatch on `kind` and treat badges as display text. An index may check multiple candidates. The badge identifies the access method without promising a fixed lookup cost.

Hovering a tactic step inside `by ...` shows the goals before and after that step along with any rewrite lemma that fired.

Surviving `by todo` obligations publish a `severity: 2` (Warning) diagnostic unless `#![profile("jpl")]` or a `#[deny(...)]` rule promotes them to an error. Run the stdio LSP regression suite with `sh tooling/tests/run_stage3_lsp.sh` after building Stage 3 (requires `build/bootstrap/stage3/{cinch,base.cpk}`, where `base.cpk` uses the `.cpk` v1 `CINCHPK1` format).

## Inlay badges (`textDocument/inlayHint`)

Function signatures tell you inputs and return types, but they do not always show at a glance whether a call touches I/O, allocates heap blocks, handles sensitive data, or carries a verified proof. `textDocument/inlayHint` renders converged compiler properties inline beside declarations and indexed table lookups:

```text
get-profile: UserId -> [IO r] Profile    -- [PII: Email] [IO r] [alloc: 3]
verify-sig: Bytes -> Bytes -> Bool       -- [pure] [alloc: 0] [✓ bv_decide 4ms]
r <- query/by (.path) p routes           -- [indexed]
```

Built-in badges cover effects, allocation counts (from `meta/fn-allocs`), proof status, and `[indexed]` hints on precomputed table lookups; any `meta lattice` annotated with `#[lsp-badge("Label")]` renders its non-bottom cells the same way. Hovering any badge unpacks the 12-byte derivation trace showing the rule and clickable `file://` source span that produced it.

## Dynamic CodeLenses (`textDocument/codeLens`)

Code lenses surface live compiler outputs (generated implementations, cross-module extensions, model-checker verdicts, converged Datalog tables, and call wrappers) directly above the declaration that owns them:

| Declaration | CodeLens summary and actions |
| --- | --- |
| Derived types | `derived: Eq, ToJson (flat: 5 fields) · 1 generated test: [expand] [run]` (`[expand]` opens the stamped AST in a read-only buffer). |
| `open data` | `14 variants across 6 modules: [peek all]` (jumps to every `extend` site across the package or program). |
| `machine` | `✓ 1,428 states (uncapped) · 4 invariants · 2 liveness · refines TlsSpec [inspect]` |
| `Table` / `TotalTable` / `meta/attr` | `3 converged row(s) · 2 meta insert site(s)` (`cinch.meta.inspect`). |
| `meta table` / `meta rule` | `14 rows · 0.3ms: [inspect spreadsheet]` |
| Wrapped functions (`compiler/WrapFn`) | `-- ⚡ wrapped: otel/span [Observe] -> resilience/retry [Around]: [inspect] [why?]` (`[inspect]` shows the folded wrapper; `[why?]` prints its derivation trace). |

## `textDocument/completion` and attribute safety

Good autocomplete suggests only symbols your module is allowed to call and catches mistyped attributes before you run a build.

```text
--> {"jsonrpc": "2.0", "id": 3, "method": "textDocument/completion", "params": {"textDocument": {"uri": "file:///path/to/project/main.cinch"}, "position": {"line": 3, "character": 10}}}
<-- {"id": 3, "jsonrpc": "2.0", "result": {"isIncomplete": false, "items": [{"detail": "Int -> Int", "kind": 3, "label": "quad"}]}}
```

The server handles three completion contexts:

- **Identifier completion:** filters visible session, imported, and prelude symbols by prefix, automatically subtracting any symbol suppressed by `compiler/HideSymbol` (so `#![safe]`, `#![no-alloc]`, and restricted modules never suggest forbidden APIs).
- **Optic completion (`.`):** suggests valid fields, constructors, `.[]`, and `.[key]` steps after a trailing dot.
- **Attribute completion (`#[`):** suggests declared `meta attr` names, valid targets, and typed field names, while typo checking suggests near matches (`#[rute(...)]` prompts `unknown attribute 'rute'; did you mean '#[route]'?`).

LSP `CompletionItemKind` mapping: value, law, instance, or effect operation = `3` (Function), method = `2` (Method), constructor = `4` (Constructor), field = `5` (Field), signature = `7` (Class), type or effect = `25` (TypeParameter).

## `textDocument/definition` and `prepareCallHierarchy`

Jumping to a declaration or tracing callers across a package stays instant even as a codebase grows. Go-to-definition resolves declarations within a file and across open modules, pointing to the start of the signature line (as well as `machine` actions and `extend` variants):

```text
--> {"jsonrpc": "2.0", "id": 4, "method": "textDocument/definition", "params": {"textDocument": {"uri": "file:///path/to/project/util.cinch"}, "position": {"line": 4, "character": 9}}}
<-- {"id": 4, "jsonrpc": "2.0", "result": {"range": {"end": {"character": 1, "line": 0}, "start": {"character": 0, "line": 0}}, "uri": "file:///path/to/project/util.cinch"}}

--> {"jsonrpc": "2.0", "id": 5, "method": "textDocument/definition", "params": {"textDocument": {"uri": "file:///path/to/project/main.cinch"}, "position": {"line": 3, "character": 7}}}
<-- {"id": 5, "jsonrpc": "2.0", "result": {"range": {"end": {"character": 1, "line": 3}, "start": {"character": 0, "line": 3}}, "uri": "file:///path/to/project/util.cinch"}}
```

For caller and callee navigation, `textDocument/prepareCallHierarchy` (and instance lookups) query pre-indexed compressed sparse row (CSR) tables built from call and instance metadata (such as `meta/calls` and `meta/instances`), returning results in $O(1)$ time without scanning ASTs.

## Diagnostics, verified quick-fixes (`codeAction`), and `code_flow`

Diagnostics should explain how a problem occurred and offer fixes you can trust not to introduce a new error. Sending a type error via `didChange` republishes diagnostics for every open document:

```text
--> {"jsonrpc": "2.0", "method": "textDocument/didChange", "params": {"textDocument": {"uri": "file:///path/to/project/main.cinch", "version": 2}, "contentChanges": [{"text": "import util\n\nmain: Int\nmain = quad \"x\"\n"}]}}
<-- {"jsonrpc": "2.0", "method": "textDocument/publishDiagnostics", "params": {"diagnostics": [{"message": "type mismatch: expected String, got Int (in main.cinch)", "range": {"end": {"character": 13, "line": 3}, "start": {"character": 12, "line": 3}}, "severity": 1, "source": "cinch"}], "uri": "file:///path/to/project/main.cinch"}}
<-- {"jsonrpc": "2.0", "method": "textDocument/publishDiagnostics", "params": {"diagnostics": [], "uri": "file:///path/to/project/util.cinch"}}
```

Diagnostic properties and related tooling:

- **Severity and location:** `1` (error), `2` (warning), or `3` (information), with `source` set to `"cinch"`.
- **Flow paths (`DiagnosticRelatedInformation` and SARIF 2.1.0):** diagnostics populated with `compiler/Diagnostic.code_flow` (such as taint or missing-sanitizer reports) emit LSP `relatedInformation` steps from source to sink. On the CLI, `cinch check --format sarif` exports the same paths as standard SARIF 2.1.0 `codeFlows`.
- **Verified quick-fixes (`textDocument/codeAction`):** before offering an edit from `compiler/Diagnostic.suggest_edit`, the server applies it to an in-memory buffer and runs an incremental typecheck, tagging fixes that compile cleanly as `✓ verified`.

## Incremental performance on edits

Large projects stay responsive across edits because the server retains compact `u32` symbol indices and Step-2/Step-3 tables in memory. When you edit a function body without changing its call summary, the server skips package-wide derivation and cross-module lints (0 ms for those phases) and rechecks only that function.

## `didClose`, unsupported methods, and shutdown

```text
--> {"jsonrpc": "2.0", "method": "textDocument/didClose", "params": {"textDocument": {"uri": "file:///path/to/project/main.cinch"}}}
<-- {"jsonrpc": "2.0", "method": "textDocument/publishDiagnostics", "params": {"diagnostics": [], "uri": "file:///path/to/project/main.cinch"}}

--> {"jsonrpc": "2.0", "id": 7, "method": "textDocument/rename", "params": {"textDocument": {"uri": "file:///path/to/project/main.cinch"}, "position": {"line": 3, "character": 7}, "newName": "twice"}}
<-- {"error": {"code": -32601, "message": "method not found: textDocument/rename"}, "id": 7, "jsonrpc": "2.0"}

--> {"jsonrpc": "2.0", "id": 8, "method": "shutdown", "params": null}
<-- {"id": 8, "jsonrpc": "2.0", "result": null}
--> {"jsonrpc": "2.0", "method": "exit", "params": null}
```

Closing a document removes it from the active buffer set rather than falling back to the file on disk.

# Positions and Unicode encoding

| Convention | Current behaviour |
| --- | --- |
| Indexing | LSP requests use 0-based `line` and `character`; internally the checker stores 1-based positions and converts at the protocol boundary. |
| Exact site matching | `hover` and `definition` require the exact **start column** of the identifier; querying mid-identifier returns `null`. |
| Unicode columns | `initialize` does not negotiate `positionEncoding`. The lexer counts Unicode scalar values (`char`), whereas default LSP clients count UTF-16 code units, so lines with non-BMP characters (such as emoji) can diverge until encoding negotiation lands. |

# Semantic tokens

The server implements `textDocument/semanticTokens/full` (no delta requests) with this 13-entry legend:

| Index | Token type |
| --- | --- |
| 0 | `keyword` |
| 1 | `variable` |
| 2 | `function` |
| 3 | `type` |
| 4 | `class` |
| 5 | `enumMember` |
| 6 | `method` |
| 7 | `property` |
| 8 | `namespace` |
| 9 | `number` |
| 10 | `string` |
| 11 | `operator` |
| 12 | `comment` |

For `main.cinch` with both files open:

```text
--> {"jsonrpc": "2.0", "id": 2, "method": "textDocument/semanticTokens/full", "params": {"textDocument": {"uri": "file:///path/to/project/main.cinch"}}}
<-- {"id": 2, "jsonrpc": "2.0", "result": {"data": [0, 0, 6, 0, 0, 0, 7, 4, 8, 0, 2, 0, 4, 2, 0, 0, 6, 3, 3, 0, 1, 0, 4, 2, 0, 0, 7, 4, 2, 0, 0, 5, 2, 9, 0]}}
```

Each 5-integer tuple is `(deltaLine, deltaStart, length, tokenType, tokenModifiers)` where `deltaStart` is relative to the previous token on the same line and absolute on a new line:

| Line | Columns | Text | Token type |
| --- | --- | --- | --- |
| 0 | 0..6 | `import` | `keyword` |
| 0 | 7..11 | `util` | `namespace` |
| 2 | 0..4 | `main` | `function` |
| 2 | 6..9 | `Int` | `type` |
| 3 | 0..4 | `main` | `function` |
| 3 | 7..11 | `quad` | `function` |
| 3 | 12..14 | `21` | `number` |

Two details affect editor rendering:

- **Comments:** comments are lexical trivia omitted from the syntax tree, so the server emits explicit `comment` semantic tokens (one per line of a block comment). Editors that disable semantic tokens by default (such as Zed) must enable them for Cinch to highlight comments from the server.
- **Unresolved references:** a reference is tagged `function` only when its declaration is present in open buffers; if `util.cinch` is closed, `quad` falls back to `variable`.

# Current limitations

| Limitation | Consequence |
| --- | --- |
| No disk discovery or file watching | Unopened sibling modules remain invisible until opened; external disk edits require reopening the buffer. |
| No closed-buffer fallback | Closing a file removes its definitions from open importers. |
| Full text sync only | Incremental range edits are not supported. |
| Unimplemented requests | `rename`, `references`, `formatting`, and `signatureHelp` return `-32601`. |
| No cancellation or version tagging | In-flight updates cannot be cancelled and published diagnostics carry no document version. |
| Single workspace root | One `rootUri` per server process. |

When diagnosing build issues across unopened files, run `cinch check` on disk.

# Planned capabilities

<span class="support-tag support-tag--planned">Coming soon</span> Planned editor-integration work includes disk-backed workspace discovery and file watching, incremental document sync, version-tagged diagnostics, auto-import completion edits, go-to-references, semantic rename, signature help, formatting, and packaged editor extensions.

# Editor integrations in the repository

The repository ships unpublished editor grammars and a VS Code client scaffold:

| Editor | Path | Included |
| --- | --- | --- |
| VS Code / Cursor | `tooling/editors/vscode/` | `cinch` language ID, TextMate grammar (`source.cinch`), LSP client |
| Vim | `tooling/editors/vim/` | `ftdetect` for `.cinch` and syntax highlighting |
| Emacs | `tooling/editors/emacs/cinch-mode.el` | `cinch-mode` font-lock rules |
| Sublime Text | `tooling/editors/sublime/Cinch.sublime-syntax` | Syntax definition |
| Zed | `tooling/editors/zed/` | Extension manifest over `tooling/tree-sitter-cinch` |

## Using the Stage 3 compiler in VS Code

Open the compiler checkout as a trusted workspace with the Cinch extension
installed. The bundled launcher looks for `build/bootstrap/stage3/cinch`
and `base.cpk` in that workspace first. It then tries `cinch lsp` on
`PATH`. A development copy of the extension in the checkout can also run
`tooling/lsp-driver`. In restricted mode only the grammar is active.

To select a particular build, put the executable and its arguments in
separate settings. Replace the paths below with absolute paths on your
machine and reload the window. Spaces in paths need no shell quoting.

```json
{
  "cinch.lsp.command": "/path/to/build/bootstrap/stage3/cinch",
  "cinch.lsp.args": ["--interfaces", "/path/to/build/bootstrap/stage3/base.cpk", "lsp"],
  "[cinch]": { "editor.semanticHighlighting.enabled": true }
}
```

Open the [example above](#reading-a-signature-in-the-editor), hover over
`start` in the last line and use Go to Definition on `Options`. Change
both occurrences of `Options` to `Settings`. Hovering over `read-port`
now shows `Settings -> Int` even though the fields stayed the same.

The base package supplies the standard library. For project imports, open
the corresponding source buffers or provide a checked package of their
dependencies. Avoid loading the same module as both source and interface.

# Troubleshooting

| Symptom | Cause and fix |
| --- | --- |
| Highlighting works, no diagnostics or hover | Verify the LSP client started `cinch lsp`, the buffer language ID is `cinch`, and the executable path is valid. |
| Running `cinch lsp` in a shell hangs | Expected: it waits for `Content-Length`-framed JSON-RPC input on stdin. |
| Startup protocol parse failure | Something wrote non-LSP output to stdout; redirect logs to stderr. |
| Garbled parse errors after editing | The client sent incremental range edits instead of full document text. |
| Imported symbol reported as unknown | Open the defining `.cinch` file in the editor so it enters the server's active buffer set. |
| Hover returns nothing on a valid symbol | Place the cursor on the first character of the identifier. |
| Diagnostics persist after external git/disk edits | Reopen the buffer; file watching is not yet implemented. |

See [diagnostics and error messages](21-editors-and-diagnostics.md) for interpreting compiler diagnostics and [the REPL](26-repl.md) for interactive exploration over the same analysis layer.
