# text/bzip2

Decompress concatenated bzip2 streams with table-driven Huffman decoding and verified block and stream CRCs.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/bzip2</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/bzip2/source/">View source</a><a href="/packages/search/?q=%2Btext/bzip2">Search module</a><a href="/reference-sources/text/bzip2.cinch" download="bzip2.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [algebra/bits](../algebra/bits.md), [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [text/show](show.md).

<details class="doc-notes"><summary>Module notes</summary>

Bzip2 decompression: concatenated streams of Burrows-Wheeler blocks with Huffman and move-to-front coding.
Bits are read from a 64-bit big-endian register refilled in 64-bit words, canonical Huffman symbols
use a 1024-entry direct table with unboxed run accumulators, the Burrows-Wheeler inverse transform
packs each byte and its 24-bit successor link into one merged 32-bit Seward vector word, and block
CRCs use a precomputed Slice-by-8 MSB-first table. Every in-place buffer mutation is threaded
strictly through linear `%1` ownership.

</details>

<details class="doc-synopsis" open><summary>Synopsis (3 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#v-decompress">decompress</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decompress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/bzip2/#t-Error" title="text/bzip2.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/bzip2/#t-Error" title="text/bzip2.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/bzip2/source/#L28" title="View source at line 28">Source</a></span></div>
<div class="doc-body">

A malformed or corrupted bzip2 stream.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-BadHeader"><code><strong class="tok-constructor">BadHeader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/bzip2/#t-Error" title="text/bzip2.Error">Error</a></code><div class="doc-child-prose">A stream does not begin with &quot;BZh&quot; and a block size digit from 1 to 9.</div></li><li id="k-BadBlock"><code><strong class="tok-constructor">BadBlock</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/bzip2/#t-Error" title="text/bzip2.Error">Error</a></code><div class="doc-child-prose">A block's structure is invalid at this bit offset.</div></li><li id="k-Truncated"><code><strong class="tok-constructor">Truncated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/bzip2/#t-Error" title="text/bzip2.Error">Error</a></code><div class="doc-child-prose">The input ends inside a block or before an end-of-stream marker.</div></li><li id="k-ChecksumMismatch"><code><strong class="tok-constructor">ChecksumMismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/bzip2/#t-Error" title="text/bzip2.Error">Error</a></code><div class="doc-child-prose">A block or stream CRC does not match the decoded data.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-decompress">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decompress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/bzip2/#t-Error" title="text/bzip2.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decompress" title="Permalink">#</a><a href="/packages/stdlib/text/bzip2/source/#L456" title="View source at line 456">Source</a></span></div>
<div class="doc-body">

Decompress a complete input of one or more concatenated bzip2 streams.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/bzip2/#t-Error" title="text/bzip2.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/bzip2/source/#L39" title="View source at line 39">Source</a></span></div>
<div class="doc-body">

Render a bzip2 error.

</div>
</article>
