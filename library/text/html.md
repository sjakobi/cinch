# text/html

HTML text/byte escaping, complete HTML5 character references, exact escaped sizing and SIMD/SWAR scanning.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/html</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/html/source/">View source</a><a href="/packages/search/?q=%2Btext/html">Search module</a><a href="/reference-sources/text/html.cinch" download="html.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/string](../data/string.md), [data/wide](../data/wide.md).

<details class="doc-notes"><summary>Module notes</summary>

HTML text escaping and HTML5 named and numeric character references.
Escaping replaces only ampersand, both quotation marks and angle brackets.
Unescaping recognizes semicolon-terminated names, the documented legacy
semicolon-free names, decimal/hexadecimal numeric references and Windows-1252
numeric replacements. Unknown references remain unchanged. Reference expansion
is a single pass: newly decoded ampersands are not decoded again.
Byte APIs preserve unrelated arbitrary bytes; text APIs preserve valid UTF-8.
All returned byte buffers are fresh. Complete scanning blocks use portable
16-byte SIMD classification over checked byte buffers.

</details>

<details class="doc-synopsis" open><summary>Synopsis (9 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-HtmlReference">HtmlReference</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">HtmlReference</strong></code></li><li><a class="syn-name" href="#v-escape">escape</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-escape-bytes">escape-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">escape-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-escaped-length">escaped-length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">escaped-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-reference-bytes">reference-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reference-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-token-reference">token-reference</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">token-reference</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-token-reference-packed">token-reference-packed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">token-reference-packed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/#t-HtmlReference" title="text/html.HtmlReference">HtmlReference</a></code></li><li><a class="syn-name" href="#v-unescape">unescape</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unescape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-unescape-bytes">unescape-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unescape-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-HtmlReference">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">HtmlReference</strong></code><span class="doc-sig-links"><a href="#t-HtmlReference" title="Permalink">#</a><a href="/packages/stdlib/text/html/source/#L287" title="View source at line 287">Source</a></span></div>
<div class="doc-body">

A decoded reference's source end and packed UTF-8 replacement; zero means no reference matched.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Reference"><code><strong class="tok-constructor">Reference</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/#t-HtmlReference" title="text/html.HtmlReference">HtmlReference</a></code><div class="doc-child-prose">Original source end and up to six little-endian UTF-8 bytes with the length in the high byte.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-escape">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-escape" title="Permalink">#</a><a href="/packages/stdlib/text/html/source/#L222" title="View source at line 222">Source</a></span></div>
<div class="doc-body">

Escape ampersand, apostrophe, double quotation mark and angle brackets in UTF-8 text.
Apostrophes use &#39; and double quotation marks use &#34;.

</div>
</article>

<article class="doc-entry" id="v-escape-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">escape-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-escape-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/html/source/#L217" title="View source at line 217">Source</a></span></div>
<div class="doc-body">

Escape arbitrary input bytes into fresh storage. Unrelated non-UTF-8 bytes are preserved exactly.

</div>
</article>

<article class="doc-entry" id="v-escaped-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">escaped-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-escaped-length" title="Permalink">#</a><a href="/packages/stdlib/text/html/source/#L88" title="View source at line 88">Source</a></span></div>
<div class="doc-body">

Exact escaped byte count. Only five ASCII bytes expand; all other bytes retain their size.

</div>
</article>

<article class="doc-entry" id="v-reference-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reference-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-reference-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/html/source/#L441" title="View source at line 441">Source</a></span></div>
<div class="doc-body">

Materialize the nonempty bytes of a packed reference in source order.

</div>
</article>

<article class="doc-entry" id="v-token-reference">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">token-reference</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-token-reference" title="Permalink">#</a><a href="/packages/stdlib/text/html/source/#L403" title="View source at line 403">Source</a></span></div>
<div class="doc-body">

Decode a tokenizer reference at an ampersand, yielding its end offset and replacement.
Attribute context suppresses legacy names followed by an ASCII letter, digit or equals sign.

</div>
</article>

<article class="doc-entry" id="v-token-reference-packed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">token-reference-packed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/#t-HtmlReference" title="text/html.HtmlReference">HtmlReference</a></code><span class="doc-sig-links"><a href="#v-token-reference-packed" title="Permalink">#</a><a href="/packages/stdlib/text/html/source/#L409" title="View source at line 409">Source</a></span></div>
<div class="doc-body">

Decode a tokenizer reference without allocating its replacement buffer.
A zero replacement indicates that the ampersand remains literal.

</div>
</article>

<article class="doc-entry" id="v-unescape">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unescape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-unescape" title="Permalink">#</a><a href="/packages/stdlib/text/html/source/#L492" title="View source at line 492">Source</a></span></div>
<div class="doc-body">

Decode named and numeric HTML references once, preserving unknown reference text.
Legacy names can omit a semicolon; invalid numeric scalars become U+FFFD.
Numeric accumulation wraps at 32 bits before scalar replacement.

</div>
</article>

<article class="doc-entry" id="v-unescape-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unescape-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-unescape-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/html/source/#L486" title="View source at line 486">Source</a></span></div>
<div class="doc-body">

Decode HTML5 references into fresh arbitrary bytes, retaining unrelated bytes exactly.
Complete named references may expand: for example, &nLt; produces two scalars and six UTF-8 bytes.

</div>
</article>
