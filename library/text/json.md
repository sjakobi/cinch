# text/json

JSON parsing and rendering over data/json, with explicit errors and builder-based output.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/json</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/json/source/">View source</a><a href="/packages/search/?q=%2Btext/json">Search module</a><a href="/reference-sources/text/json.cinch" download="json.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes-builder](../data/bytes-builder.md), [data/bytes/word](../data/bytes/word.md), [data/char](../data/char.md), [data/hash-map](../data/hash-map.md), [data/int](../data/int.md), [data/json](../data/json.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/ordering](../data/ordering.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md), [text/builder](builder.md), [text/codec](codec.md), [text/lex](lex.md), [text/parse](parse.md), [text/sha256](sha256.md), [text/show](show.md).

<details class="doc-notes"><summary>Module notes</summary>

Text.Json: JSON text to `Json` values and back, canonically.

Module scheme (design/base-library.md): `Text.*` is conversion to and
from String/Bytes. This module is the P31 JSON family over the P30
parsing toolkit's error vocabulary and the `Json` value family
(decision D148): a real JSON parser (RFC 8259 section 2's grammar)
with megaparsec-style error bundles, a total printer, the canonical
form (sorted object keys, fixed number formatting, no insignificant
whitespace) for manifests and `.cinchif` round trips, a
SHA-256-strength deterministic content hash, and `JsonCodec`
instances in `Text.Codec`'s law shape over the A6 schema vocabulary.

The parser is built ON the P30 toolkit: the combinator vocabulary
(`parse-pure`, `parse-bind`, `attempt-p`, `or-else`, `label-p`,
`many-p`, `sep-by-p`, `choice-p`, `expect-eof`, ...) is the same
megaparsec shape as `Text.Parse`, carrying the toolkit's own error
types (`ParseError`, `ErrorItem`, `ParseErrorBundle`) and span model,
so `render-bundle` renders JSON errors exactly as it renders grammar
errors. Where the two modules export the same name they are distinct
types (`Text.Parse.Parser` over tokens, `Text.Json.JParser` over the
character stream); import renames or qualification (`import Text.Json
as Json`, `Json.or-else`) disambiguate at use (P19/D108).

WHY THE CHARACTER STREAM AND NOT `Text.Parse`'S TOKEN STREAM
(reported): JSON text cannot be lexed by `Text.Lex` first. The two
escape vocabularies are mutually exclusive in both directions (JSON
`\u0041` is not a Cinch escape, Cinch `\u{41}` is not a JSON
escape; JSON `"\/"` and `"\b"`/`"\f"` are unknown Cinch escapes),
and `Text.Lex` folds numeric spellings (hex folded, underscores
dropped, leading zeros stripped), so `007` and `0x1f` could not be
refused as the JSON grammar demands. A JSON tokenizer feeding
`Text.Parse`'s literal `Parser` would also need `Text.Lex` to export
its `LTok` constructor (module-private after D308's ctor rule); the
combinator shape is carried here over the raw bytes instead, which
keeps every grammar rule honest. When `LTok` is exported this
module's scanners can move onto `List LToken` without API change.

THE CANONICAL FORM (reported): object keys sorted by `string-compare`
(byte order), duplicate keys refused at parse (RFC 8785 requires
unique names; canonical identity needs it), no insignificant
whitespace, integers as canonical decimal (`int-to-string`), floats
as the shortest round-trip scientific text (`textF64ToDecimal`,
`-d.dddde[-]d+`, so `2.5` renders `2.5e0` and `0.5` renders `5e-1`),
strings with exactly the `\"`, `\\`, `\b`, `\f`, `\n`, `\r`, `\t` and
`\u00xx` escapes (other scalars raw UTF-8). Two prints of one value
are byte identical, and the canonical form is a fixed point of
parse-then-print. A non-finite `JFloat` renders `null` (aeson's
choice; JSON numbers are finite), the one rendering that is not a
round trip: the law covers the JSON-representable values.

Total printing (reported): the `Json` family documents the object
and array spines (`JObj`/`JArr` ended by `JObjEnd`/`JArrEnd`) but
cannot enforce them, so a spine tail outside its own family (for
example `JArr x JNull`) renders as one trailing item (arrays) or one
trailing entry under the empty key (objects). Parsing only produces
well-formed spines.

Named refusals (unproductions this module deliberately does not
implement; each is a named boundary, never a silent gap):
  parse recovery and soft notes (`parse-note`, `with-recovery-p`):
    JSON documents report their first error as the bundle; the
    toolkit's recovery vocabulary composes on top when a caller
    wants it;
  comments, `NaN`/`Infinity`, trailing commas and unquoted keys
    (JSON5/JSONC extensions): not RFC 8259;
  lone surrogate escapes: refused with a named error (RFC 8259
    leaves them unpredictable; UTF-8 output cannot carry them);
  streaming/incremental parsing: the document is parsed whole
    (the P30 runner's shape).

</details>

<details class="doc-synopsis"><summary>Synopsis (31 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-JParser">JParser</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">JParser</strong> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#t-JReply">JReply</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">JReply</strong> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#t-JState">JState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">JState</strong></code></li><li><a class="syn-name" href="#v-attempt">attempt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attempt</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-between">between</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">between</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">open</span> <span class="tok-variable">close</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">open</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">close</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-canonical">canonical</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">canonical</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-canonical-bytes">canonical-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">canonical-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-canonical-hash">canonical-hash</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">canonical-hash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-choice">choice</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">choice</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-digest-hex">digest-hex</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">digest-hex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-eq">eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-expect-eof">expect-eof</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">expect-eof</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-fail">fail</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fail</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-label">label</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">label</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-look-ahead">look-ahead</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">look-ahead</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-many">many</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">many</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span>)</code></li><li><a class="syn-name" href="#v-optional">optional</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">optional</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span>)</code></li><li><a class="syn-name" href="#v-or-else">or-else</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">or-else</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-ordered-bytes">ordered-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ordered-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-parse-bind">parse-bind</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-bind</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">b</span></code></li><li><a class="syn-name" href="#v-parse-fmap">parse-fmap</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-fmap</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">b</span></code></li><li><a class="syn-name" href="#v-parse-json">parse-json</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-json</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/parse/#t-Outcome" title="text/parse.Outcome">Outcome</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a></code></li><li><a class="syn-name" href="#v-parse-pure">parse-pure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-pure</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-print">print</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">print</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-run-jparser-fn">run-jparser-fn</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">run-jparser-fn</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JState" title="text/json.JState">JState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JReply" title="text/json.JReply">JReply</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-satisfy-byte">satisfy-byte</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">satisfy-byte</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/parse/#t-ErrorItem" title="text/parse.ErrorItem">ErrorItem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-sep-by">sep-by</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sep-by</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">s</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span>)</code></li><li><a class="syn-name" href="#v-some">some</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">some</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span>)</code></li><li><a class="syn-name" href="#v-space-end">space-end</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">space-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-value">value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a></code></li><li><a class="syn-name" href="#v-value-end">value-end</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-JParser">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">JParser</strong> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#t-JParser" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L217" title="View source at line 217">Source</a></span></div>
<div class="doc-body">

A parser: a function from cursor to reply (the P30 `Parser`
shape). Recursive parsers wrap in `MkJParser` so their references
sit under a lambda (the D302 top-level value discipline).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MkJParser"><code><strong class="tok-constructor">MkJParser</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JState" title="text/json.JState">JState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JReply" title="text/json.JReply">JReply</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-JReply">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">JReply</strong> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#t-JReply" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L210" title="View source at line 210">Source</a></span></div>
<div class="doc-body">

A reply: the consumed/empty success and failure distinction of
`Text.Parse`'s `Reply` (the expected-set hint merges exactly as
there).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-JOk"><code><strong class="tok-constructor">JOk</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JState" title="text/json.JState">JState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/parse/#t-ErrorItem" title="text/parse.ErrorItem">ErrorItem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JReply" title="text/json.JReply">JReply</a> <span class="tok-variable">a</span></code></li><li id="k-JErr"><code><strong class="tok-constructor">JErr</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/parse/#t-Error" title="text/parse.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JReply" title="text/json.JReply">JReply</a> <span class="tok-variable">a</span></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-JState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">JState</strong></code><span class="doc-sig-links"><a href="#t-JState" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L188" title="View source at line 188">Source</a></span></div>
<div class="doc-body">

The cursor into the source: the buffer, the byte offset, and the
position as line and character column (a UTF-8 continuation byte
does not advance the column, so columns count scalars like the
compiler's spans).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-JState"><code><strong class="tok-constructor">JState</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JState" title="text/json.JState">JState</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-attempt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attempt</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-attempt" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L245" title="View source at line 245">Source</a></span></div>
<div class="doc-body">

Backtracking (megaparsec's `try`).

</div>
</article>

<article class="doc-entry" id="v-between">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">between</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">open</span> <span class="tok-variable">close</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">open</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">close</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-between" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L320" title="View source at line 320">Source</a></span></div>
</article>

<article class="doc-entry" id="v-canonical">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">canonical</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-canonical" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L1273" title="View source at line 1273">Source</a></span></div>
<div class="doc-body">

The canonical form (the header's rules): object keys sorted.

</div>
</article>

<article class="doc-entry" id="v-canonical-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">canonical-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-canonical-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L1278" title="View source at line 1278">Source</a></span></div>
</article>

<article class="doc-entry" id="v-canonical-hash">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">canonical-hash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-canonical-hash" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L1283" title="View source at line 1283">Source</a></span></div>
<div class="doc-body">

The content identity of a value: SHA-256 over its canonical bytes
(the hex digest).

</div>
</article>

<article class="doc-entry" id="v-choice">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">choice</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-choice" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L262" title="View source at line 262">Source</a></span></div>
</article>

<article class="doc-entry" id="v-digest-hex">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">digest-hex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-digest-hex" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L144" title="View source at line 144">Source</a></span></div>
<div class="doc-body">

The lowercase hex rendering of a digest: one buffer of two ASCII
digits per byte, filled in place.

</div>
</article>

<article class="doc-entry" id="v-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-eq" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L1473" title="View source at line 1473">Source</a></span></div>
</article>

<article class="doc-entry" id="v-expect-eof">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">expect-eof</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-expect-eof" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L326" title="View source at line 326">Source</a></span></div>
<div class="doc-body">

The end of input (the runner appends it: whole-input enforcement
is the default, as in `Text.Parse`'s runner).

</div>
</article>

<article class="doc-entry" id="v-fail">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fail</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-fail" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L284" title="View source at line 284">Source</a></span></div>
<div class="doc-body">

The explicit failure (megaparsec's `fail`): a fancy error at the
current position.

</div>
</article>

<article class="doc-entry" id="v-label">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">label</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-label" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L270" title="View source at line 270">Source</a></span></div>
<div class="doc-body">

Naming a parser's expectation (megaparsec's `label`).

</div>
</article>

<article class="doc-entry" id="v-look-ahead">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">look-ahead</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-look-ahead" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L288" title="View source at line 288">Source</a></span></div>
<div class="doc-body">

Look-ahead: parse without consuming.

</div>
</article>

<article class="doc-entry" id="v-many">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">many</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span>)</code><span class="doc-sig-links"><a href="#v-many" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L295" title="View source at line 295">Source</a></span></div>
<div class="doc-body">

Repetition and separators (`many-p` never fails; both stop at the
first empty failure and propagate consumed failures).

</div>
</article>

<article class="doc-entry" id="v-optional">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">optional</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span>)</code><span class="doc-sig-links"><a href="#v-optional" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L317" title="View source at line 317">Source</a></span></div>
</article>

<article class="doc-entry" id="v-or-else">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">or-else</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-or-else" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L253" title="View source at line 253">Source</a></span></div>
<div class="doc-body">

Choice (megaparsec's `<|>`): the right parser runs only when the
left failed without consuming; two empty failures merge.

</div>
</article>

<article class="doc-entry" id="v-ordered-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ordered-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-ordered-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L1269" title="View source at line 1269">Source</a></span></div>
<div class="doc-body">

Render in object spine order. This is canonical when the input order is
already checked, so a structured reader need not sort every object again.

</div>
</article>

<article class="doc-entry" id="v-parse-bind">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-bind</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">b</span></code><span class="doc-sig-links"><a href="#v-parse-bind" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L232" title="View source at line 232">Source</a></span></div>
</article>

<article class="doc-entry" id="v-parse-fmap">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-fmap</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">b</span></code><span class="doc-sig-links"><a href="#v-parse-fmap" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L241" title="View source at line 241">Source</a></span></div>
</article>

<article class="doc-entry" id="v-parse-json">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-json</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/parse/#t-Outcome" title="text/parse.Outcome">Outcome</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a></code><span class="doc-sig-links"><a href="#v-parse-json" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L912" title="View source at line 912">Source</a></span></div>
</article>

<article class="doc-entry" id="v-parse-pure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-pure</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-parse-pure" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L229" title="View source at line 229">Source</a></span></div>
</article>

<article class="doc-entry" id="v-print">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">print</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-print" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L1262" title="View source at line 1262">Source</a></span></div>
<div class="doc-body">

The total printer: object entries in spine order, no whitespace.
Uses `%1`-linear `BytesBuilder` for single-buffer growth with zero
linked-list node allocation and zero `bytes-slice` copies per run.

</div>
</article>

<article class="doc-entry" id="v-run-jparser-fn">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">run-jparser-fn</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JState" title="text/json.JState">JState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JReply" title="text/json.JReply">JReply</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-run-jparser-fn" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L220" title="View source at line 220">Source</a></span></div>
</article>

<article class="doc-entry" id="v-satisfy-byte">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">satisfy-byte</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/parse/#t-ErrorItem" title="text/parse.ErrorItem">ErrorItem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-satisfy-byte" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L333" title="View source at line 333">Source</a></span></div>
<div class="doc-body">

The cursor primitive (the character stream's `token-p`): consume
one byte when the predicate decodes it.

</div>
</article>

<article class="doc-entry" id="v-sep-by">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sep-by</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">s</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span>)</code><span class="doc-sig-links"><a href="#v-sep-by" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L310" title="View source at line 310">Source</a></span></div>
</article>

<article class="doc-entry" id="v-some">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">some</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span>)</code><span class="doc-sig-links"><a href="#v-some" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L307" title="View source at line 307">Source</a></span></div>
</article>

<article class="doc-entry" id="v-space-end">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">space-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-space-end" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L1145" title="View source at line 1145">Source</a></span></div>
<div class="doc-body">

The offset after the insignificant whitespace at `i`.

</div>
</article>

<article class="doc-entry" id="v-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/#t-JParser" title="text/json.JParser">JParser</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a></code><span class="doc-sig-links"><a href="#v-value" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L450" title="View source at line 450">Source</a></span></div>
<div class="doc-body">

`json-value` dispatches on the first byte (an empty failure at
anything unexpected, so `or-else` over fragments composes); each
arm consumes its own syntax with consumed-failure errors.

</div>
</article>

<article class="doc-entry" id="v-value-end">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-value-end" title="Permalink">#</a><a href="/packages/stdlib/text/json/source/#L1156" title="View source at line 1156">Source</a></span></div>
<div class="doc-body">

The offset after the value that starts at `i`, or 0 when no value ends.

This finds where a value stops and decides nothing else: brackets are
counted and not matched by kind, a string ends at its first unescaped
quotation mark, and a scalar ends at the next separator. It is for a
reader that will either compare the span with bytes it has already
parsed or hand the span to `parse-json`, which is where a malformed
value is refused. A value is at least one byte, so 0 is never an end.

</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-JsonCodec_Json"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/codec/#c-JsonCodec" title="text/codec.JsonCodec">JsonCodec</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a></code> <span class="doc-inst-meta">Implicit · <code>text/json.JsonCodec_Json</code></span></li>
</ul>
