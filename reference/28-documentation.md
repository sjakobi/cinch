# Documentation comments and API search

When API documentation lives in separate files, signatures drift out of date as code changes. Cinch keeps documentation beside each declaration in structured comments and pairs those comments with checked `.cpk` interfaces (`CINCHPK1` v1) so extracted JSON, rendered pages, cross-links, and search results stay faithful to what the compiler verified.

Editing documentation comments never changes a module's interface hash, invalidates a `.cpk` artifact, or triggers downstream recompilation.

# Comment markers

Place doc comments immediately before or after the declaration, constructor, field, or signature method they describe:

| Marker | Attaches to |
| --- | --- |
| `-- \|` | Next declaration (continues across following `--` lines until a blank line or new marker) |
| `-- ^` | Preceding declaration (line form) |
| `{-\| ... -}` | Next declaration (block form) |
| `{-^ ... -}` | Preceding declaration (block form) |
| `--` | Implementation comment (ignored by `cinch doc`) |

Leading doc comments skip `#[...]` attributes to reach their declaration and attach cleanly to constructors, record fields, and methods inside type, signature, and metadata declarations (such as `data`, `signature`, and `meta table`). Import and export statements break association so stray doc blocks trigger an orphan diagnostic instead of attaching to an unrelated item. Two doc blocks on the same declaration emit a `duplicate-doc` diagnostic, and the nearest block wins.

<!-- cinch:run exit=0 -->
```cinch
-- | A rectangle measured in integer units.
--
-- The area is $w \times h$.
data Rect
  -- | Construct a rectangle from width and height.
  | Rect: (w: Int) -> (h: Int) -> Rect

-- | Compute the area of a rectangle.
--
-- @param r rectangle to measure
-- @returns area in square units
area: (r: Rect) -> Int
area r = case r of
  Rect w h -> w * h

main: Int
main = area (Rect 3 4) - 12
```

# Documenting slots, shapes and effect aliases

Put `-- |` above a `shape` or `effects` declaration just as you would above
`data`. The [editor example](27-language-server.md#reading-a-signature-in-the-editor)
uses all three. The synopsis lists `Options` and `App` under **Types**.
It shows the complete multiline header of `Engine`, including the default
type, and keeps `Engine { ..e }` in the signature of `start`. The fields
of a shape belong to that declaration.

Checked interfaces provide symbol identities. For inferred types the
documentation renderer can reconstruct a fully applied named type from
its slot labels in declaration order. The source supplies the original
projection names and the original shape and effect aliases. Neither presentation changes
the type stored in the interface.

# Metadata tags, symbol links, and math

Tag lines starting with `@` turn parameter notes, return descriptions, and safety preconditions into structured fields instead of raw prose:

| Tag | Meaning |
| --- | --- |
| `@param NAME TEXT` / `@arg NAME TEXT` | Parameter documentation, merged with named binders such as `(w: Int)`. |
| `@typeparam NAME TEXT` | Type parameter documentation. |
| `@field NAME TEXT` | Record or constructor field documentation. |
| `@returns TEXT` | Return value description. |
| `@safety TEXT`, `@errors TEXT` | Preconditions and failure modes. |
| `@law TEXT`, `@effect TEXT` | Algebraic laws or effect obligations (repeatable). |
| `@since VER`, `@deprecated TEXT`, `@experimental TEXT` | Stability and lifecycle metadata. |
| `@see SYMBOL[, SYMBOL]` | Related symbols. |

Cross-references use the `symbol:` scheme, such as ``[`Rect`](symbol:shapes/Rect)``. Without `--iface`, constructor references use provisional `module/Type/Constructor` names; pass `--iface build/shapes.cpk` to resolve checked identities and type schemes from the compiled `.cpk` package interface. Unresolved targets emit an `unresolved-symbol` diagnostic and render as plain text.

Inline math (`$...$`), display math (`$$...$$`), and `mermaid` code fences carry through to `.cinchdoc` output, while code fences and inline backticks are excluded from math scanning.

# Extracting `.cinchdoc` JSON

Extract machine-readable documentation for downstream tools or custom renderers:

```sh
cinch doc extract shapes.cinch --iface build/shapes.cpk --out shapes.cinchdoc
```

`extract` writes deterministic canonical JSON with sorted keys, source-ordered declarations, the SHA-256 of the source file, and no timestamps. Each entry records the symbol's identity, checked signature, parsed `doc` metadata (summary, tags, links, doctests, and math), parameters or fields, and source line.

When `--iface` is supplied, signatures use the compiler's canonical formatting: `forall` is omitted whenever type parameters appear in left-to-right order (such as `map: (a -> b) -> List a -> List b`) and printed explicitly only when a signature reorders parameters or marks inferred brace binders (`forall {r: Region}. ...`).

| Flag | Effect |
| --- | --- |
| `--out PATH`, `-o PATH` | Write to a file instead of stdout |
| `--iface PACKAGE.cpk` | Pull checked identities and canonical schemes from a `.cpk` (`CINCHPK1`) interface |
| `--module NAME` | Override the derived module name |

`extract` still writes output when the file contains unattached doc blocks, then exits `1` naming the orphan location.

# Rendering Hackage-style HTML and Markdown

## Standalone searchable HTML (`cinch doc html`)

Generate a self-contained static documentation site with offline type search for any source tree or single file:

```sh
cinch doc html src/ --out-dir docs/ --title "My Package" && \
  cinch doc html src/ --out-dir docs/ --iface-dir build/
```

The generated site contains:

- `index.html`: module directory grouped by path namespace with a live client-side Hoogle search bar (press `/` to focus).
- `<module>.html`: module page with a collapsible **Synopsis**, grouped **Types**, **Signatures**, **Values**, **Operator fixities**, and **Instances**, hyperlinked type constructors, nested constructors/fields/methods, and cross-module **Instances** drawers.
- `source/<module>.html`: line-numbered, tree-sitter highlighted source viewer (`#L<line>` anchors with target highlighting).
- `search-index.json`, `style.css`, and `search.js`: themeable light/dark palette and offline search index.

## Markdown and syntax highlighting

```sh
cinch doc render shapes.cinch --iface build/shapes.cpk
cinch doc render shapes.cinch --plain
cinch doc highlight shapes.cinch
cinch doc markdown < page.md
```

`render` produces Hackage-style Markdown with a Synopsis, grouped sections, readable anchors (`#t-Rect`, `#v-area`), and canonical signatures. By default, `cinch` code blocks are pre-highlighted with tree-sitter (`<pre class="cinch-highlight">`); pass `--plain` to emit standard ` ```cinch ` fences. `highlight` marks up a `.cinch` file, while `markdown` highlights ` ```cinch ` fences inside a Markdown stream and leaves `cinch test` and non-Cinch fences untouched.

# Hoogle-style API search and indexing

## Searching from the CLI (`cinch doc search`)

When you know the shape of a function you need but not its name, `cinch doc search` ranks declarations across the library by name, type signature, module prefix, and declaration kind:

```sh
cinch doc search "(a -> b) -> List a -> List b"
cinch doc search "Result e a -> Option a"
cinch doc search "Ord a => List a -> List a"
cinch doc search "+data/map lookup"
cinch doc search "-crypto is:type Bytes"
cinch doc search "map: (a -> b) -> List a -> List b"
```

Type search normalizes `forall` binders and module qualifiers, matches renamed type variables (`(x -> y) -> List x -> List y` finds `map`), matches polymorphic generalizations (`Int -> Int` finds `id: a -> a`), tolerates reordered arguments (`List a -> (a -> b) -> List b`), and respects constraints and effect rows.

| Query form | Meaning |
| --- | --- |
| `(a -> b) -> List a -> List b` | Type signature match |
| `partition-results` | Name, prefix, segment, fuzzy, or summary match |
| `map: List a -> List b` | Combined name and type filter |
| `+data/list` / `module:text` | Restrict to modules matching the prefix |
| `-crypto` | Exclude modules matching the prefix |
| `is:type`, `is:value`, `is:class`, `is:method`, `is:ctor`, `is:instance` | Filter by declaration kind |

| Flag | Effect |
| --- | --- |
| `--dir PATH` | Directory of `.cinch` sources to scan (default `packages/stdlib`) |
| `--index PATH` | Query a prebuilt `cinch doc index` or website `stdlib-search-index.json` file |
| `--limit N`, `-n N` | Maximum results to display (default `25`) |
| `--json` | Emit ranked matches as canonical JSON |

On the web, [**API Search**](/packages/search/) runs the same query engine over checked `stdlib` interfaces with clickable type links and line-anchored source views.

## Exact lookup and indexing (`lookup`, `index`)

```sh
cinch doc index src/ --out symbols.json
cinch doc lookup shapes/area --dir .
cinch doc lookup Rect --dir . --json
```

`index` walks a directory and writes `{"schema": 1, "symbols": [...]}` where each symbol entry records its qualified ID, module, kind, formatted signature, summary, and source location. `lookup` matches an exact `id` first and then the first bare `name`, exiting `1` if missing. Pass the qualified `id` when a type and constructor share a name.

# Executable documentation tests

Code examples in docs rot when they are never compiled. A `cinch test` fence inside a doc comment defines an executable doctest with `--- input` and expectation sections (such as `--- expect` or `--- exit`):

````markdown
```cinch test name=rect-area
--- input
width: Int
width = 3

main: Int
main = if width * 4 == 12 then 0 else 1
--- exit
0
```
````

Run every doctest in a file or directory:

```sh
cinch doc test src/ --compiler seed/target/debug/cinch
```

Each case runs in an isolated temporary directory as `main.cinch`, with `prelude` in scope automatically and `cinch/stdlib` modules resolved on demand; sibling project modules are not copied. `--- expect` compares trimmed stdout, `--- exit` compares exit status (default `0`), and `--- error` requires a nonzero exit whose output contains the given substring. `>` REPL transcripts are recorded in `.cinchdoc` without a batch runner and fail under `cinch doc test`.

| Flag | Effect |
| --- | --- |
| `--compiler PATH` | Compiler binary used to run cases (default `cinch` on `PATH`) |
| `--match TEXT` | Run only cases whose `OWNER.TESTNAME` contains `TEXT` |
| `--timeout SECONDS` | Per-case timeout (default `90`) |
| `--report PATH` | Write a JSON report with compiler SHA-256 and per-case outcomes |

# Standard-library doc generation

The website's standard-library pages and Hoogle index are generated from checked `.cpk` (`CINCHPK1`) interfaces by `website/scripts/generate-library-reference.mjs`:

```sh
node website/scripts/generate-library-reference.mjs --compiler seed/target/debug/cinch
node website/scripts/generate-library-reference.mjs --check
node website/scripts/generate-library-reference.mjs --compiler seed/target/debug/cinch --validate-docs
```

# Scanner model and limits

`cinch doc` uses an indentation-aware lexical scanner rather than a full compiler AST pass. Pass `--iface` with a compiled `.cpk` interface whenever you need checked symbol identities, resolved cross-references, and canonical compiler-formatted type schemes.
