# text/lzw

Variable-width-code LZW compression and decompression in either bit order, as used by GIF, TIFF and PDF.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/lzw</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/lzw/source/">View source</a><a href="/packages/search/?q=%2Btext/lzw">Search module</a><a href="/reference-sources/text/lzw.cinch" download="lzw.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [algebra/bits](../algebra/bits.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/bytes/word](../data/bytes/word.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md), [text/show](show.md).

<details class="doc-notes"><summary>Module notes</summary>

Lempel-Ziv-Welch compression with variable-width codes, as used by GIF, TIFF and PDF.
Codes start one bit wider than the literal width (2 to 8 bits) and grow to twelve bits.
Compression uses a `%1`-linearly-threaded open-addressed hash table with Knuth multiplicative
hashing and a 64-bit word-flushing growable output buffer. Decompression expands each code
directly backwards into a `%1`-linearly-threaded growable output buffer with zero per-code
allocations, preserving exact bit-for-bit parity on both LSB and MSB bit orders.

</details>

<details class="doc-synopsis" open><summary>Synopsis (7 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-End">End</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">End</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Order">Order</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Order</strong></code></li><li><a class="syn-name" href="#v-compress">compress</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-Order" title="text/lzw.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-Error" title="text/lzw.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-decompress">decompress</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decompress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-Order" title="text/lzw.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-Error" title="text/lzw.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-decompress-bounded">decompress-bounded</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decompress-bounded</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-Order" title="text/lzw.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-Error" title="text/lzw.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-End" title="text/lzw.End">End</a>)</code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-Error" title="text/lzw.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-End">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">End</strong></code><span class="doc-sig-links"><a href="#t-End" title="Permalink">#</a><a href="/packages/stdlib/text/lzw/source/#L59" title="View source at line 59">Source</a></span></div>
<div class="doc-body">

How a bounded decompression stopped.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-LzwEnded"><code><strong class="tok-constructor">LzwEnded</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-End" title="text/lzw.End">End</a></code><div class="doc-child-prose">The end-of-data code was read; the output may be shorter than the limit.</div></li><li id="k-LzwExhausted"><code><strong class="tok-constructor">LzwExhausted</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-End" title="text/lzw.End">End</a></code><div class="doc-child-prose">The input ran out without an end-of-data code after the limit was reached.</div></li><li id="k-LzwOverflow"><code><strong class="tok-constructor">LzwOverflow</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-End" title="text/lzw.End">End</a></code><div class="doc-child-prose">More output follows the limit: the bytes returned extend past it, or another data code was read.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/lzw/source/#L40" title="View source at line 40">Source</a></span></div>
<div class="doc-body">

A rejected parameter or malformed compressed stream.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidLiteralWidth"><code><strong class="tok-constructor">InvalidLiteralWidth</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-Error" title="text/lzw.Error">Error</a></code><div class="doc-child-prose">The literal width must be between 2 and 8 bits.</div></li><li id="k-LiteralTooLarge"><code><strong class="tok-constructor">LiteralTooLarge</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-Error" title="text/lzw.Error">Error</a></code><div class="doc-child-prose">An input byte at this offset does not fit in the literal width.</div></li><li id="k-InvalidLzwCode"><code><strong class="tok-constructor">InvalidLzwCode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-Error" title="text/lzw.Error">Error</a></code><div class="doc-child-prose">A code that names no dictionary entry, with the number of codes read before it.</div></li><li id="k-UnexpectedLzwEnd"><code><strong class="tok-constructor">UnexpectedLzwEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-Error" title="text/lzw.Error">Error</a></code><div class="doc-child-prose">The data ended before the end-of-data code.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Order">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Order</strong></code><span class="doc-sig-links"><a href="#t-Order" title="Permalink">#</a><a href="/packages/stdlib/text/lzw/source/#L33" title="View source at line 33">Source</a></span></div>
<div class="doc-body">

Bit order used to pack codes into bytes.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Lsb"><code><strong class="tok-constructor">Lsb</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-Order" title="text/lzw.Order">Order</a></code><div class="doc-child-prose">Least-significant bit first, as in GIF.</div></li><li id="k-Msb"><code><strong class="tok-constructor">Msb</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-Order" title="text/lzw.Order">Order</a></code><div class="doc-child-prose">Most-significant bit first, as in TIFF and PDF.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-compress">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-Order" title="text/lzw.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-Error" title="text/lzw.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-compress" title="Permalink">#</a><a href="/packages/stdlib/text/lzw/source/#L335" title="View source at line 335">Source</a></span></div>
<div class="doc-body">

Compress a complete input. Every byte must be below `2^width`.

</div>
</article>

<article class="doc-entry" id="v-decompress">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decompress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-Order" title="text/lzw.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-Error" title="text/lzw.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decompress" title="Permalink">#</a><a href="/packages/stdlib/text/lzw/source/#L418" title="View source at line 418">Source</a></span></div>
<div class="doc-body">

Decompress a complete stream through its end-of-data code.

</div>
</article>

<article class="doc-entry" id="v-decompress-bounded">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decompress-bounded</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-Order" title="text/lzw.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-Error" title="text/lzw.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-End" title="text/lzw.End">End</a>)</code><span class="doc-sig-links"><a href="#v-decompress-bounded" title="Permalink">#</a><a href="/packages/stdlib/text/lzw/source/#L426" title="View source at line 426">Source</a></span></div>
<div class="doc-body">

Decompress until the end-of-data code or until `limit` bytes have been produced, whichever comes first.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-Error" title="text/lzw.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/lzw/source/#L51" title="View source at line 51">Source</a></span></div>
<div class="doc-body">

Render an LZW error.

</div>
</article>
