# text/gzip

Whole-buffer gzip member encoding, checked decompression and concatenated members.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/gzip</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/gzip/source/">View source</a><a href="/packages/search/?q=%2Btext/gzip">Search module</a><a href="/reference-sources/text/gzip.cinch" download="gzip.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/bits](../algebra/bits.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/bytes/word](../data/bytes/word.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [text/flate](flate.md), [text/zlib](zlib.md).

<details class="doc-notes"><summary>Module notes</summary>

Whole-buffer gzip members (RFC 1952). Decoding accepts stored, fixed and
dynamic DEFLATE blocks and checks each member's header, CRC-32 and ISIZE.
Encoders use a zero timestamp and unknown OS. Choose default DEFLATE
compression, an explicit compression level, stored blocks, or a
fixed-Huffman run encoder with stored fallback.

</details>

<details class="doc-synopsis" open><summary>Synopsis (7 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#v-decode">decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gzip/#t-Error" title="text/gzip.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-decode-member">decode-member</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-member</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gzip/#t-Error" title="text/gzip.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code></li><li><a class="syn-name" href="#v-encode">encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode-level">encode-level</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-level</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/flate/#t-Compression" title="text/flate.Compression">Compression</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode-rle">encode-rle</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-rle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode-stored">encode-stored</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-stored</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/gzip/source/#L24" title="View source at line 24">Source</a></span></div>
<div class="doc-body">

Errors distinguish malformed framing, truncation, compressed data and trailer mismatches.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidHeader"><code><strong class="tok-constructor">InvalidHeader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gzip/#t-Error" title="text/gzip.Error">Error</a></code></li><li id="k-Truncated"><code><strong class="tok-constructor">Truncated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gzip/#t-Error" title="text/gzip.Error">Error</a></code></li><li id="k-InvalidDeflate"><code><strong class="tok-constructor">InvalidDeflate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gzip/#t-Error" title="text/gzip.Error">Error</a></code></li><li id="k-ChecksumMismatch"><code><strong class="tok-constructor">ChecksumMismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gzip/#t-Error" title="text/gzip.Error">Error</a></code></li><li id="k-SizeMismatch"><code><strong class="tok-constructor">SizeMismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gzip/#t-Error" title="text/gzip.Error">Error</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gzip/#t-Error" title="text/gzip.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decode" title="Permalink">#</a><a href="/packages/stdlib/text/gzip/source/#L152" title="View source at line 152">Source</a></span></div>
<div class="doc-body">

Decode a complete sequence of one or more members in order.

</div>
</article>

<article class="doc-entry" id="v-decode-member">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-member</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gzip/#t-Error" title="text/gzip.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code><span class="doc-sig-links"><a href="#v-decode-member" title="Permalink">#</a><a href="/packages/stdlib/text/gzip/source/#L82" title="View source at line 82">Source</a></span></div>
<div class="doc-body">

Decode one member at an absolute byte position and return the next position.

</div>
</article>

<article class="doc-entry" id="v-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode" title="Permalink">#</a><a href="/packages/stdlib/text/gzip/source/#L42" title="View source at line 42">Source</a></span></div>
<div class="doc-body">

Encode one member using default DEFLATE compression with no optional header fields.

</div>
</article>

<article class="doc-entry" id="v-encode-level">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-level</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/flate/#t-Compression" title="text/flate.Compression">Compression</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-level" title="Permalink">#</a><a href="/packages/stdlib/text/gzip/source/#L47" title="View source at line 47">Source</a></span></div>
<div class="doc-body">

Encode one member at the given DEFLATE compression level, falling back
to stored blocks if the level is invalid.

</div>
</article>

<article class="doc-entry" id="v-encode-rle">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-rle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-rle" title="Permalink">#</a><a href="/packages/stdlib/text/gzip/source/#L60" title="View source at line 60">Source</a></span></div>
<div class="doc-body">

Encode runs using distance-one matches, falling back to stored blocks
for data that would expand beyond the stored representation.

</div>
</article>

<article class="doc-entry" id="v-encode-stored">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-stored</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-stored" title="Permalink">#</a><a href="/packages/stdlib/text/gzip/source/#L55" title="View source at line 55">Source</a></span></div>
<div class="doc-body">

Encode one member using uncompressed stored DEFLATE blocks.

</div>
</article>
