# text/zstd

Full RFC 8878 Zstandard (Zstd) compression and decompression in pure Cinch.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/zstd</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/zstd/source/">View source</a><a href="/packages/search/?q=%2Btext/zstd">Search module</a><a href="/reference-sources/text/zstd.cinch" download="zstd.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes-builder](../data/bytes-builder.md), [data/core](../data/core.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [text/xx-hash](xx-hash.md).

<details class="doc-notes"><summary>Module notes</summary>

Full RFC 8878 Zstandard (Zstd) compression and decompression in pure Cinch.

Supported RFC 8878 features:
  * Framing: magic `0xFD2FB528`, skippable frames (`0x184D2A50..0x184D2A5F`),
    concatenated multi-frame streams, Single_Segment, Window_Descriptor,
    Frame_Content_Size (0/1/2/4/8 bytes), and 32-bit XXH64 content checksum.
  * Decompression (all block types):
    - Raw blocks (type 0) and RLE blocks (type 1, 8-byte word splat)
    - Compressed blocks (type 2):
      * Literals: Raw, RLE, Huffman Compressed (direct 4-bit weights AND
        FSE-compressed 2-state interleaved weights), Huffman Treeless
        (cross-block table reuse), 1-stream and 4-stream parallel decoding.
      * Sequences: Predefined_Mode, RLE_Mode, FSE_Compressed_Mode, and
        Repeat_Mode FSE tables; full reverse bitstream reader; repeat-offset
        history (`rep1=1, rep2=4, rep3=8`) including the `ll == 0` rule.
  * Compression:
    - 128 KiB block splitting, automatic RLE detection, hash-table LZ77 match
      finder with 64-bit word match-length extension (`trailing-zeros-u64 >> 3`)
      and repeat-offset preference (`rep1/rep2/rep3`).
    - Canonical length-limited Huffman literal encoder (direct 4-bit weights,
      1-stream and 4-stream encoding, automatic Raw/RLE fallback).
    - FSE sequence encoder using RFC 8878 Predefined FSE tables and RLE mode,
      with automatic Raw block fallback when compressed >= raw.

</details>

<details class="doc-synopsis" open><summary>Synopsis (10 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Options">Options</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Options</strong></code></li><li><a class="syn-name" href="#v-compress">compress</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-compress-level">compress-level</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compress-level</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-compress-with">compress-with</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compress-with</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Options" title="text/zstd.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-decompress">decompress</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decompress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Error" title="text/zstd.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-decompress-limit">decompress-limit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decompress-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Error" title="text/zstd.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-default-options">default-options</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">default-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Options" title="text/zstd.Options">Options</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Error" title="text/zstd.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-frame-content-size">frame-content-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-content-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Error" title="text/zstd.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/zstd/source/#L56" title="View source at line 56">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidMagic"><code><strong class="tok-constructor">InvalidMagic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Error" title="text/zstd.Error">Error</a></code></li><li id="k-CorruptHeader"><code><strong class="tok-constructor">CorruptHeader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Error" title="text/zstd.Error">Error</a></code></li><li id="k-CorruptBlock"><code><strong class="tok-constructor">CorruptBlock</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Error" title="text/zstd.Error">Error</a></code></li><li id="k-CorruptLiterals"><code><strong class="tok-constructor">CorruptLiterals</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Error" title="text/zstd.Error">Error</a></code></li><li id="k-CorruptHuffman"><code><strong class="tok-constructor">CorruptHuffman</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Error" title="text/zstd.Error">Error</a></code></li><li id="k-CorruptFse"><code><strong class="tok-constructor">CorruptFse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Error" title="text/zstd.Error">Error</a></code></li><li id="k-CorruptSequences"><code><strong class="tok-constructor">CorruptSequences</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Error" title="text/zstd.Error">Error</a></code></li><li id="k-ChecksumMismatch"><code><strong class="tok-constructor">ChecksumMismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Error" title="text/zstd.Error">Error</a></code></li><li id="k-SizeMismatch"><code><strong class="tok-constructor">SizeMismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Error" title="text/zstd.Error">Error</a></code></li><li id="k-OutputLimitExceeded"><code><strong class="tok-constructor">OutputLimitExceeded</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Error" title="text/zstd.Error">Error</a></code></li><li id="k-Truncated"><code><strong class="tok-constructor">Truncated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Error" title="text/zstd.Error">Error</a></code></li><li id="k-DictionaryRequired"><code><strong class="tok-constructor">DictionaryRequired</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Error" title="text/zstd.Error">Error</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Options">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Options</strong></code><span class="doc-sig-links"><a href="#t-Options" title="Permalink">#</a><a href="/packages/stdlib/text/zstd/source/#L85" title="View source at line 85">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Options"><code><strong class="tok-constructor">Options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Options" title="text/zstd.Options">Options</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">level</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">content-checksum</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">write-content-size</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-compress">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-compress" title="Permalink">#</a><a href="/packages/stdlib/text/zstd/source/#L2634" title="View source at line 2634">Source</a></span></div>
<div class="doc-body">

Compress `src` with default options (level 3, content size + XXH64 checksum).

</div>
</article>

<article class="doc-entry" id="v-compress-level">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compress-level</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-compress-level" title="Permalink">#</a><a href="/packages/stdlib/text/zstd/source/#L2629" title="View source at line 2629">Source</a></span></div>
<div class="doc-body">

Compress `src` at explicit compression level (`0` = raw/RLE, `1` = LZ77+FSE, `2..9` = LZ77+FSE+Huffman).

</div>
</article>

<article class="doc-entry" id="v-compress-with">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compress-with</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Options" title="text/zstd.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-compress-with" title="Permalink">#</a><a href="/packages/stdlib/text/zstd/source/#L2595" title="View source at line 2595">Source</a></span></div>
<div class="doc-body">

Compress `src` into a complete RFC 8878 Zstd frame with explicit `ZstdOptions`.

</div>
</article>

<article class="doc-entry" id="v-decompress">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decompress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Error" title="text/zstd.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decompress" title="Permalink">#</a><a href="/packages/stdlib/text/zstd/source/#L1539" title="View source at line 1539">Source</a></span></div>
<div class="doc-body">

Decompress a Zstd stream (default 256 MiB limit).

</div>
</article>

<article class="doc-entry" id="v-decompress-limit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decompress-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Error" title="text/zstd.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decompress-limit" title="Permalink">#</a><a href="/packages/stdlib/text/zstd/source/#L1530" title="View source at line 1530">Source</a></span></div>
<div class="doc-body">

Decompress a Zstd stream (including multi-frame and skippable frames)
enforcing an explicit maximum output size.

</div>
</article>

<article class="doc-entry" id="v-default-options">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">default-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Options" title="text/zstd.Options">Options</a></code><span class="doc-sig-links"><a href="#v-default-options" title="Permalink">#</a><a href="/packages/stdlib/text/zstd/source/#L90" title="View source at line 90">Source</a></span></div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Error" title="text/zstd.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/zstd/source/#L70" title="View source at line 70">Source</a></span></div>
</article>

<article class="doc-entry" id="v-frame-content-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-content-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zstd/#t-Error" title="text/zstd.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code><span class="doc-sig-links"><a href="#v-frame-content-size" title="Permalink">#</a><a href="/packages/stdlib/text/zstd/source/#L1403" title="View source at line 1403">Source</a></span></div>
<div class="doc-body">

Inspect the declared Frame Content Size of a Zstd frame without decompressing.

</div>
</article>
