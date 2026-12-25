# Interactive programming with the REPL

<span class="support-tag support-tag--current">Current</span> **When you want to test an expression or check a type without creating a file on disk, run `cinch repl`.** Attached to a terminal, it opens a full-screen workspace with completion and history; with input or output redirected, it switches to a plain line loop suited for scripts and editors. Both modes share the compiler's own typechecker, evaluator, and module loader.

Start a session from your project root:

```sh
cinch repl
```

Your current working directory becomes the session's project root. Imports and `:load` resolve local files using the same rules as `cinch check` and `cinch run`, and the REPL never downloads or installs packages.

# Frontend selection

At startup, `cinch repl` chooses its frontend based on whether standard input and output are terminals:

- **Terminal attached:** launches the full-screen TUI with live sidebar bindings, completion popups, and multi-line paste support.
- **Either stream redirected** (for example, `cinch repl > log.txt`): runs a plain line loop with no banner and no `cinch> ` prompt, reading until EOF and exiting `0` on normal shutdown (or `1` on startup failure).

# Walkthrough session

The transcript below shows definitions, expressions, multi-line continuations, data declarations, query commands, and a type error. Lines prefixed with `>` show user input; piped sessions print only the response lines:

```text
> x: Int
noted x (add its definition)
> x = 5
defined x: Int
> x + 2
7: Int
> double: Int -> Int
noted double (add its definition)
> double n = n + n
defined double: Int -> Int
> double 21
42: Int
> result = if True then
>   10 else 20
defined result: Int
> result
10: Int
> total = (1 +
>   2) * 3
defined total: Int
> total
9: Int
> data Colour | Red | Green
defined Colour: Type
defined Green: Colour
defined Red: Colour
> :type double
Int -> Int
> :type x + 2
Int
> :kind Colour
Colour: Type
> :browse
Colour: Type
Green: Colour
Red: Colour
double: Int -> Int
result: Int
total: Int
x: Int
> :history
1: x: Int
...
18: :history
> :help
:type <expr>, :kind <type>, :browse [module], :load <file>, :reload, :history, :quit
> 1 + True
error: no instance for Add Bool
  at 1:3
  1 + True
    ^
> :quit
```

# Definitions and expressions

Each submitted input produces one of four outcomes:

| Output | Meaning |
| --- | --- |
| `defined NAME: TYPE` | Checked the declaration and added it to the session. |
| `noted NAME (add its definition)` | Recorded a type signature while awaiting its defining equation. |
| `VALUE: TYPE` | Evaluated an expression without adding a binding. |
| `error: ...` | Rejected the input without modifying session state. |

When a polymorphic function's type parameters appear in natural left-to-right order, `:type` and `:browse` omit the leading `forall` so signatures stay compact (printing `map: (a -> b) -> List a -> List b`). They print an explicit `forall` only when a signature reorders type arguments or declares inferred parameters in braces (`forall {r: Region}. ...`).

Provide explicit signatures for polymorphic, constrained, effectful, or dependent definitions; the REPL enforces the same signature rules as source files. When an experiment is ready to keep, save the definitions in a `.cinch` file for `cinch check` and `cinch run`:

<!-- cinch:run exit=0 -->
```cinch
double: Int -> Int
double n = n + n

main: Int
main = double 21 - 42
```

# Multi-line input

The plain line loop waits for another line whenever the buffer is still open: for example, when parentheses or quotes remain unclosed, or when a line ends with a keyword or operator that expects more input (such as `=`, `->`, `do`, or a function-local `where`).

```text
result = if True then
  10 else 20
```

Because completeness is checked after each line, a multi-line `data` declaration written one line at a time in the line loop can commit early once the header forms a valid empty type:

```text
> data Colour
defined Colour: Type
>   | Red
error: unexpected token |
```

In the line loop, keep short variant declarations on a single line (`data Colour | Red | Green`), or wrap braced blocks in `{ ... }` (for example, `data Point = { x: Int, y: Int }`). In the full-screen TUI, pasting a multi-line declaration inserts newlines into the editor buffer so `Enter` submits the entire block together.

# Commands

Commands start with `:` at the beginning of a line:

| Command | Alias | Action |
| --- | --- | --- |
| `:type EXPR` | `:t` | Elaborate `EXPR` and print its canonical type scheme without running it. |
| `:kind NAME` | `:k` | Print the kind of a type constructor or signature declared in the session or loaded modules. |
| `:browse` | `:b` | List names and schemes in scope across the session and loaded modules. |
| `:browse MODULE` | `:b MODULE` | List names and schemes exported by `MODULE`. |
| `:load FILE` | `:l FILE` | Load a source entry file and its local module closure. |
| `:reload` | `:r` | Re-read and recheck all loaded source files. |
| `:history` | `:hist` | Print numbered session inputs, including commands and errors. |
| `:help` | `:h` | Print the command summary line. |
| `:quit` | `:q` | Exit the session. |

Unknown commands print `error: unknown command :name` without changing session state. Missing arguments print a `usage:` hint (such as `usage: :type <expression>`).

A few command boundaries to keep in mind:

- `:type` elaborates without evaluating, so it never triggers I/O or foreign calls.
- `:kind` shows arity for polymorphic constructors (such as `Shape: Type -> Type`), but currently resolves only types declared in the session or loaded modules; querying a prelude type such as `:kind List` returns `error: no type or class named List`.
- `:browse` inspects loaded modules and session bindings; querying an unloaded module prints nothing.
- `:history` lives in memory for the current process only.

## Inspecting named slots

Enter `shape` and `effects` declarations as separate entries. Later signatures in the same session can use those names. Use `:browse` to see signatures in a loaded source module. A declaration
such as `start: e.input -> Engine { ..e } -> e.output` keeps its named
remainder. Use `:type` on an expression to inspect the inferred type. Where
the defining interface supplies all the labels, a fully applied type can
show the selected arguments, including defaulted slots. See
[named type parameters](04-types-and-kinds.md#named-type-parameters).

# Loading and reloading projects

`:load` checks an entry file together with every local module it imports and reports each module checked:

```text
> :load main.cinch
loaded main.cinch
rechecked main
rechecked util
> quad 21
84: Int
```

Subsequent expression probes reuse the checked project without rechecking unchanged files.

Reloading is **transactional**. If an edit introduces a type error, `:reload` reports the diagnostic and keeps the previous checked session active:

```text
> :reload
error: reload failed; kept the previous checked session
util.cinch:4: type mismatch: expected String, got Int (in util.cinch)
> quad 21
84: Int
```

Once you fix the file, `:reload` rechecks the project alongside `ReplSession` (the synthetic module holding interactive bindings):

```text
> :reload
rechecked main
rechecked ReplSession
rechecked util
```

Missing files follow the same rule (`error: missing.cinch: No such file or directory (os error 2); kept the previous checked session`). If the previous session also fails to recheck after a failed load, the REPL prints `error: previous session also fails: ...`.

`:load` and `:reload` operate on local source files; install external packages first with `cinch pkg`.

# Querying project metadata (`cinch meta`)

While `cinch repl` tests expressions and definitions, `cinch meta` answers structural questions about your checked codebase (such as which functions allocate, which effects a module reaches, or why a derived instance exists) by running fast read-only queries against cached `.cpk` interfaces and compiler tables without editing source files.

Run an ad-hoc query directly from the command line:

```sh
cinch meta query 'do { r <- meta/fn-allocs; guard (r.alloc_sites > 0); yield (r.fn, r.alloc_sites) }' --format table
cinch meta inspect meta/fn-allocs --filter fn=build
```

Use these subcommands alongside the REPL when auditing a project:

| Subcommand | Purpose |
| --- | --- |
| `cinch meta query '<do-expr>' [--format table\|json\|csv]` | Compile and run a one-line read-only relational query against cached project tables. |
| `cinch meta schema [--json]` | List every built-in and user-defined metadata table with its columns, keys, and constraints. |
| `cinch meta inspect <Table> [--filter key=val]` | Print all converged rows in a table or lattice in deterministic order. |
| `cinch meta explain <Table> <key-or-row>` | Print the derivation trace showing which rules and source spans produced a row or wrapper. |
| `cinch meta graph [--strata] [--dot]` | Show table dependencies and evaluation strata, optionally as Graphviz DOT. |

# Diagnostics and recovery

Rejected inputs print the diagnostic message, block-relative `line:column`, offending source line, and caret:

```text
error: integer literal cannot have type Bool
  at 1:1
  9
  ^
```

**Known limitation (literal defaulting after a type error):** an input that fails during numeric or instance constraint solving (such as `1 + True`) can leave a stale literal-defaulting constraint in the session, causing later bare numeric literals like `9` to fail with `integer literal cannot have type Bool`. Unrelated errors (such as unknown names) recover cleanly. If you hit stale literal defaulting, start a fresh session.

# Full-screen terminal frontend

When attached to a TTY, `cinch repl` enables raw mode, the alternate screen, and bracketed paste, restoring all three on normal exit or panic.

## Layout

| Region | Height | Contents |
| --- | --- | --- |
| Header | 3 rows | `cinch / interactive`, session root path, status indicator (`ready` or `error`), and definition count |
| Body | flexible | Scrollable transcript on the left; 34-column `Session` sidebar on the right listing active bindings and command hints |
| Input | 3 to 8 rows | Multi-line editor titled `Input` with `cinch> ` / `...> ` prompts |
| Completion | 0 or 2 to 8 rows | `Complete` popup showing up to 6 candidates while completing |
| Status | 1 row | Key-hint bar (`Enter run · Tab complete · ↑↓ history · Ctrl+J newline · Ctrl+C clear · Ctrl+D quit`) |

Transcript output is colour-coded by outcome (`error` in red; `defined`, `loaded`, and `rechecked` in green; `noted` in yellow), and Cinch expressions use tree-sitter syntax highlighting.

## Key bindings

| Key | Action |
| --- | --- |
| `Enter` | Submit input buffer, or accept the highlighted completion |
| `Alt+Enter`, `Ctrl+J` | Insert a newline |
| `Tab`, `Shift+Tab` | Start completion or cycle candidates forward/backward |
| `Up`, `Down` | Navigate input history (or cycle completions when popup is open) |
| `Esc` | Dismiss the completion popup |
| `Left`, `Right`, `Home`, `End`, `Ctrl+A`, `Ctrl+E` | Move the cursor |
| `Ctrl+U` | Clear the current input buffer |
| `Backspace`, `Delete` | Delete character before or at the cursor |
| `PageUp`, `PageDown` | Scroll the transcript by 8 lines |
| `Ctrl+L` | Clear the transcript and reset scroll |
| `Ctrl+C` | Discard current input and any pending multi-line block (or quit if empty) |
| `Ctrl+D` | Quit |

`Tab` completion queries commands after `:` and session, imported, and prelude identifiers otherwise. A single match inserts inline; multiple matches open the completion popup.

Evaluation runs synchronously on the UI loop, so `Ctrl+C` discards pending input rather than interrupting a running typecheck or native evaluation probe.

# Embedding API (`cinch::repl::Repl`)

Both frontends wrap `cinch::repl::Repl`:

| Method | Purpose |
| --- | --- |
| `Repl::with_root(path)` | Create a session rooted at `path` |
| `Repl::with_compiler(root, binary)` | Create a session using an explicit compiler binary for native probes |
| `eval(&str)` | Submit an input; returns `ReplOutcome::Output(String)`, `Incomplete`, or `Quit` |
| `complete(prefix)` | Return completion candidates for `prefix` |
| `history()` | Access submitted inputs |
| `session_source()` | Retrieve the synthesized `ReplSession` source text |
| `abort_pending()` | Discard an unfinished multi-line buffer |
| `analysis()` | Access the underlying shared analysis state |

Callers must treat `ReplOutcome::Incomplete` as a request for additional lines rather than a finished declaration or error.

# Feature status

| Capability | Status |
| --- | --- |
| Full-screen TUI and piped line loop | **Available** |
| Persistent in-session bindings, pending signatures, imports, history | **Available** |
| `:type`, `:kind`, `:browse`, `:history`, `:help` | **Available** (`:kind` excludes prelude types) |
| Transactional `:load` and `:reload` | **Available** |
| Expression evaluation (interpreter and native probe) | **Available** |
| Prefix completion (commands, session, imports, prelude) | **Available** |
| Literal defaulting recovery after failed numeric constraint | **Partial** (stale constraint can require a fresh session) |
| Persistent cross-session history / replay | **Not implemented** |
| Interrupting a running evaluation with `Ctrl+C` | **Not implemented** |

See [language server and editor integration](27-language-server.md) for the editor frontend over the same analysis layer, and [using the compiler](01-using-the-compiler.md) for file-based builds.
