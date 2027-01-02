# text/utf16

UTF-16 scalar and surrogate operations, code-unit sequences and explicit-order byte codecs with SWAR ASCII blocks.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/utf16</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/utf16/source/">View source</a><a href="/packages/search/?q=%2Btext/utf16">Search module</a><a href="/reference-sources/text/utf16.cinch" download="utf16.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bytes](../data/bytes.md), [data/bytes/word](../data/bytes/word.md), [data/char](../data/char.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [text/binary](binary.md).

<details class="doc-notes"><summary>Module notes</summary>

UTF-16 code units, surrogate pairs and explicit-byte-order text conversion.
Invalid scalar inputs and unpaired surrogates become U+FFFD. Byte decoders
reject an odd final byte; a byte-order mark is ordinary text, never inferred
or removed. Buffer codecs process four ASCII units at once using portable
SWAR widening and narrowing, with bounded loads and exact scalar tails.

</details>

<details class="doc-synopsis" open><summary>Synopsis (10 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#v-append-rune">append-rune</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-decode">decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code></li><li><a class="syn-name" href="#v-decode-bytes">decode-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/#t-ByteOrder" title="text/binary.ByteOrder">ByteOrder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/utf16/#t-Error" title="text/utf16.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-decode-rune">decode-rune</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-encode">encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-encode-bytes">encode-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/#t-ByteOrder" title="text/binary.ByteOrder">ByteOrder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode-rune">encode-rune</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>)</code></li><li><a class="syn-name" href="#v-is-surrogate">is-surrogate</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-surrogate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-rune-length">rune-length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rune-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/utf16/source/#L26" title="View source at line 26">Source</a></span></div>
<div class="doc-body">

An incomplete byte sequence, carrying the offset of its unpaired final byte.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-OddUtf16ByteCount"><code><strong class="tok-constructor">OddUtf16ByteCount</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/utf16/#t-Error" title="text/utf16.Error">Error</a></code><div class="doc-child-prose">The zero-based offset of a final byte without its second code-unit byte.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-append-rune">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-append-rune" title="Permalink">#</a><a href="/packages/stdlib/text/utf16/source/#L71" title="View source at line 71">Source</a></span></div>
<div class="doc-body">

Append one scalar to an immutable code-unit list, preserving its existing units.
This copies the list spine in linear time; byte codecs avoid list-spine construction.

</div>
</article>

<article class="doc-entry" id="v-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code><span class="doc-sig-links"><a href="#v-decode" title="Permalink">#</a><a href="/packages/stdlib/text/utf16/source/#L81" title="View source at line 81">Source</a></span></div>
<div class="doc-body">

Decode code units in order, replacing each unpaired surrogate independently.

</div>
</article>

<article class="doc-entry" id="v-decode-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/#t-ByteOrder" title="text/binary.ByteOrder">ByteOrder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/utf16/#t-Error" title="text/utf16.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-decode-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/utf16/source/#L177" title="View source at line 177">Source</a></span></div>
<div class="doc-body">

Decode explicit-order UTF-16 bytes. An odd byte count is an error before conversion.
Unpaired surrogates become U+FFFD; byte-order marks remain in the resulting text.

</div>
</article>

<article class="doc-entry" id="v-decode-rune">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-decode-rune" title="Permalink">#</a><a href="/packages/stdlib/text/utf16/source/#L50" title="View source at line 50">Source</a></span></div>
<div class="doc-body">

Decode a high/low surrogate pair, returning U+FFFD if either position is invalid.

</div>
</article>

<article class="doc-entry" id="v-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-encode" title="Permalink">#</a><a href="/packages/stdlib/text/utf16/source/#L64" title="View source at line 64">Source</a></span></div>
<div class="doc-body">

Encode numeric scalar values in order; invalid scalar values each produce one replacement unit.

</div>
</article>

<article class="doc-entry" id="v-encode-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/#t-ByteOrder" title="text/binary.ByteOrder">ByteOrder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/utf16/source/#L143" title="View source at line 143">Source</a></span></div>
<div class="doc-body">

Encode valid UTF-8 text to explicit-order UTF-16 bytes, with no added byte-order mark.

</div>
</article>

<article class="doc-entry" id="v-encode-rune">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>)</code><span class="doc-sig-links"><a href="#v-encode-rune" title="Permalink">#</a><a href="/packages/stdlib/text/utf16/source/#L41" title="View source at line 41">Source</a></span></div>
<div class="doc-body">

Encode a supplementary scalar as a surrogate pair. All other inputs return two U+FFFD units.

</div>
</article>

<article class="doc-entry" id="v-is-surrogate">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-surrogate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-surrogate" title="Permalink">#</a><a href="/packages/stdlib/text/utf16/source/#L31" title="View source at line 31">Source</a></span></div>
<div class="doc-body">

Whether a numeric code point lies in the high or low surrogate range.

</div>
</article>

<article class="doc-entry" id="v-rune-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rune-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-rune-length" title="Permalink">#</a><a href="/packages/stdlib/text/utf16/source/#L35" title="View source at line 35">Source</a></span></div>
<div class="doc-body">

One or two code units for a scalar, or None for a negative, surrogate or out-of-range input.

</div>
</article>
