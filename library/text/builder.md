# text/builder

An efficient text-construction vocabulary for assembling many fragments before rendering.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/builder</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/builder/source/">View source</a><a href="/packages/search/?q=%2Btext/builder">Search module</a><a href="/reference-sources/text/builder.cinch" download="builder.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/string](../data/string.md), [text/show](show.md).

<details class="doc-notes"><summary>Module notes</summary>

Text.Builder: an append-cheap text and byte builder (the codegen rung's
accumulator).

The ladder's IR rung renders LLVM IR as TEXT with `string-concat`, which
copies its LEFT operand, so emitting a module piece by piece is quadratic in
the number of pieces: survivable for a toy function, hostile for the whole
prelude's 55 modules, and the same shape would bite the manifest writer and
every diagnostic renderer. This module is the efficient accumulator the text
homes did not have.

The representation is a SPINE of pending pieces (the `Bootstrap.Ast`
`*-spine` convention, D387's answer to a data type that cannot nest a `List`
of itself): each append allocates one cell and RETAINS its argument, so an
append of a string or a byte slice copies NOTHING and runs in constant time,
independent of the piece's length. The spine holds the pieces most-recent
first; the flatten lays them out in APPEND order by filling the output
backward from its end. `builder-run`/`builder-bytes` measure the whole spine
once (`builder-size`), allocate ONE output buffer, and copy each piece
exactly once: O(total bytes) time and one allocation, never quadratic.

`builder-size` is EXACT (the sum of each piece's byte length, computed
without flattening) and O(number of pieces). `builder-chunks` counts the
pending pieces, one per append (an append of a line is still one piece), so
a caller can assert that appends do not re-copy.

`builder-add-nat`/`builder-add-int` render through `Text.Show`'s
`nat-to-string`/`int-to-string` and append the resulting `String` as one
piece. `builder-add-line` appends the text and a single LF as one piece, so
the line semantics are the builder's, not a caller's.

`builder-run` decodes the flattened UTF-8. A builder built only through the
string, line, nat and int surface is always valid UTF-8, so the decode never
fails there; a raw byte chunk that is not valid UTF-8 (only
`builder-add-bytes` can insert one) still flattens exactly through
`builder-bytes`, and `builder-run` then yields the empty string. That is the
defined total fallback, the same shape `Text.Show`'s `wrap-bytes` uses.

Module scheme (design/base-library.md): `Text.*` is conversion to and from
String/Bytes, so the builder lives here.

</details>

<details class="doc-synopsis" open><summary>Synopsis (14 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Builder">Builder</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Builder</strong></code></li><li><a class="syn-name" href="#v-add-bytes">add-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">add-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a></code></li><li><a class="syn-name" href="#v-add-i64">add-i64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">add-i64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a></code></li><li><a class="syn-name" href="#v-add-int">add-int</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">add-int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a></code></li><li><a class="syn-name" href="#v-add-line">add-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">add-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a></code></li><li><a class="syn-name" href="#v-add-nat">add-nat</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">add-nat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a></code></li><li><a class="syn-name" href="#v-add-string">add-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">add-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a></code></li><li><a class="syn-name" href="#v-add-u64">add-u64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">add-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a></code></li><li><a class="syn-name" href="#v-bytes">bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-chunks">chunks</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">chunks</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-is-empty">is-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a></code></li><li><a class="syn-name" href="#v-run">run</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">run</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-size">size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Builder">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Builder</strong></code><span class="doc-sig-links"><a href="#t-Builder" title="Permalink">#</a><a href="/packages/stdlib/text/builder/source/#L60" title="View source at line 60">Source</a></span></div>
<div class="doc-body">

A pending piece, each a retained argument with no copy made at append
time. `BEnd` is the spine's end marker; `BLine` carries the text before
its newline; `BBytes` carries a raw byte slice (which need not be UTF-8).

</div>
</article>

# Values

<article class="doc-entry" id="v-add-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">add-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a></code><span class="doc-sig-links"><a href="#v-add-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/builder/source/#L85" title="View source at line 85">Source</a></span></div>
<div class="doc-body">

Append a raw byte slice as one piece: O(1), no copy of the slice.

</div>
</article>

<article class="doc-entry" id="v-add-i64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">add-i64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a></code><span class="doc-sig-links"><a href="#v-add-i64" title="Permalink">#</a><a href="/packages/stdlib/text/builder/source/#L105" title="View source at line 105">Source</a></span></div>
<div class="doc-body">

Append a decimal `I64`.

</div>
</article>

<article class="doc-entry" id="v-add-int">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">add-int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a></code><span class="doc-sig-links"><a href="#v-add-int" title="Permalink">#</a><a href="/packages/stdlib/text/builder/source/#L97" title="View source at line 97">Source</a></span></div>
<div class="doc-body">

Append a decimal `Int` (rendered by `Text.Show`).

</div>
</article>

<article class="doc-entry" id="v-add-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">add-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a></code><span class="doc-sig-links"><a href="#v-add-line" title="Permalink">#</a><a href="/packages/stdlib/text/builder/source/#L89" title="View source at line 89">Source</a></span></div>
<div class="doc-body">

Append the text and a single LF as one piece.

</div>
</article>

<article class="doc-entry" id="v-add-nat">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">add-nat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a></code><span class="doc-sig-links"><a href="#v-add-nat" title="Permalink">#</a><a href="/packages/stdlib/text/builder/source/#L93" title="View source at line 93">Source</a></span></div>
<div class="doc-body">

Append a decimal `Nat` (rendered by `Text.Show`).

</div>
</article>

<article class="doc-entry" id="v-add-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">add-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a></code><span class="doc-sig-links"><a href="#v-add-string" title="Permalink">#</a><a href="/packages/stdlib/text/builder/source/#L81" title="View source at line 81">Source</a></span></div>
<div class="doc-body">

Append a string as one piece: O(1), no copy of the string's bytes.

</div>
</article>

<article class="doc-entry" id="v-add-u64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">add-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a></code><span class="doc-sig-links"><a href="#v-add-u64" title="Permalink">#</a><a href="/packages/stdlib/text/builder/source/#L101" title="View source at line 101">Source</a></span></div>
<div class="doc-body">

Append a decimal `U64`.

</div>
</article>

<article class="doc-entry" id="v-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/builder/source/#L205" title="View source at line 205">Source</a></span></div>
<div class="doc-body">

Exact size and fixed-length pieces make the checked copy pass succeed.
Preserve the original semantics if those private invariants ever disagree:
recompute with the range-checked fill, never return truncated text.

</div>
</article>

<article class="doc-entry" id="v-chunks">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">chunks</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-chunks" title="Permalink">#</a><a href="/packages/stdlib/text/builder/source/#L110" title="View source at line 110">Source</a></span></div>
<div class="doc-body">

How many pieces are pending: one per append, so a test can assert that
appends do not re-copy. O(number of pieces).

</div>
</article>

<article class="doc-entry" id="v-is-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-empty" title="Permalink">#</a><a href="/packages/stdlib/text/builder/source/#L73" title="View source at line 73">Source</a></span></div>
<div class="doc-body">

Whether a builder has no pending pieces. Structural: a builder is empty
exactly when it was never appended to, so an appended empty string counts
as a piece.

</div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/text/builder/source/#L67" title="View source at line 67">Source</a></span></div>
<div class="doc-body">

The empty builder (no pending pieces).

</div>
</article>

<article class="doc-entry" id="v-run">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">run</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-run" title="Permalink">#</a><a href="/packages/stdlib/text/builder/source/#L242" title="View source at line 242">Source</a></span></div>
<div class="doc-body">

The flattened string: pure-text builders emit straight into a pre-sized
linear `StringBuilder` (zero `string-to-bytes` copies, zero UTF-8 rescan);
builders with raw `BBytes` chunks fall back to full UTF-8 validation.

</div>
</article>

<article class="doc-entry" id="v-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/builder/#t-Builder" title="text/builder.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-size" title="Permalink">#</a><a href="/packages/stdlib/text/builder/source/#L127" title="View source at line 127">Source</a></span></div>
<div class="doc-body">

The exact total byte length of the flattened result, without flattening
(a line piece counts its LF). O(number of pieces).

</div>
</article>
