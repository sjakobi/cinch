# text/lz4

* Raw LZ4 Block format (fast hash-table encoder + LZ4-HC hash-chain encoder) * Complete LZ4 Frame Format v1.6.4 (magic `0x184D2204`, 64 KiB..4 MiB blocks, independent & linked blocks with 64 KiB prefix window, header/block/content XXH32 checksums, content size, skippable frames, and multi-frame streams)

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/lz4</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/lz4/source/">View source</a><a href="/packages/search/?q=%2Btext/lz4">Search module</a><a href="/reference-sources/text/lz4.cinch" download="lz4.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes-builder](../data/bytes-builder.md), [data/bytes/build](../data/bytes/build.md), [data/core](../data/core.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [text/xx-hash](xx-hash.md).

<details class="doc-notes"><summary>Module notes</summary>

High-speed LZ4 compression and decompression:
  * Raw LZ4 Block format (fast hash-table encoder + LZ4-HC hash-chain encoder)
  * Complete LZ4 Frame Format v1.6.4 (magic `0x184D2204`, 64 KiB..4 MiB blocks,
    independent & linked blocks with 64 KiB prefix window, header/block/content
    XXH32 checksums, content size, skippable frames, and multi-frame streams)

Performance architecture:
  * Fast block compressor uses an L1-resident 16 KiB flat `Bytes` hash table
    (4096 `U32` entries, zero-branch `mask-i64`), 64-bit word match-length
    extension (`bit-xor-u64` + `trailing-zeros-u64 >> 3`), and acceleration
    strides on incompressible spans.
  * LZ4-HC uses 64 KiB circular hash chains with lazy `pos+1` evaluation.
  * Decompressor uses bulk `bytes-copy-range` for literals and 8-byte word
    copies (`bytes-load-le64-at` / `bytes-store-le64-at`, with 8-byte RLE
    splat for `offset == 1`) for matches.

</details>

<details class="doc-synopsis" open><summary>Synopsis (15 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-BlockMaxSize">BlockMaxSize</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BlockMaxSize</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-FrameOptions">FrameOptions</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FrameOptions</strong></code></li><li><a class="syn-name" href="#v-block-compress">block-compress</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">block-compress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-block-compress-accel">block-compress-accel</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">block-compress-accel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-block-compress-hc">block-compress-hc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">block-compress-hc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-block-decompress">block-decompress</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">block-decompress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-Error" title="text/lz4.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-block-decompress-with-dict">block-decompress-with-dict</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">block-decompress-with-dict</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-Error" title="text/lz4.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-compress-bound">compress-bound</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compress-bound</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-default-options">default-options</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">default-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-FrameOptions" title="text/lz4.FrameOptions">FrameOptions</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-Error" title="text/lz4.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-frame-compress">frame-compress</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-compress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-frame-compress-with">frame-compress-with</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-compress-with</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-FrameOptions" title="text/lz4.FrameOptions">FrameOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-frame-decompress">frame-decompress</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-decompress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-Error" title="text/lz4.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-frame-decompress-limit">frame-decompress-limit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-decompress-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-Error" title="text/lz4.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-BlockMaxSize">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BlockMaxSize</strong></code><span class="doc-sig-links"><a href="#t-BlockMaxSize" title="Permalink">#</a><a href="/packages/stdlib/text/lz4/source/#L76" title="View source at line 76">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Block64KB"><code><strong class="tok-constructor">Block64KB</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-BlockMaxSize" title="text/lz4.BlockMaxSize">BlockMaxSize</a></code></li><li id="k-Block256KB"><code><strong class="tok-constructor">Block256KB</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-BlockMaxSize" title="text/lz4.BlockMaxSize">BlockMaxSize</a></code></li><li id="k-Block1MB"><code><strong class="tok-constructor">Block1MB</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-BlockMaxSize" title="text/lz4.BlockMaxSize">BlockMaxSize</a></code></li><li id="k-Block4MB"><code><strong class="tok-constructor">Block4MB</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-BlockMaxSize" title="text/lz4.BlockMaxSize">BlockMaxSize</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/lz4/source/#L51" title="View source at line 51">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidMagic"><code><strong class="tok-constructor">InvalidMagic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-Error" title="text/lz4.Error">Error</a></code></li><li id="k-UnsupportedVersion"><code><strong class="tok-constructor">UnsupportedVersion</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-Error" title="text/lz4.Error">Error</a></code></li><li id="k-HeaderChecksumMismatch"><code><strong class="tok-constructor">HeaderChecksumMismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-Error" title="text/lz4.Error">Error</a></code></li><li id="k-BlockChecksumMismatch"><code><strong class="tok-constructor">BlockChecksumMismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-Error" title="text/lz4.Error">Error</a></code></li><li id="k-ContentChecksumMismatch"><code><strong class="tok-constructor">ContentChecksumMismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-Error" title="text/lz4.Error">Error</a></code></li><li id="k-ContentSizeMismatch"><code><strong class="tok-constructor">ContentSizeMismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-Error" title="text/lz4.Error">Error</a></code></li><li id="k-CorruptBlock"><code><strong class="tok-constructor">CorruptBlock</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-Error" title="text/lz4.Error">Error</a></code></li><li id="k-Truncated"><code><strong class="tok-constructor">Truncated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-Error" title="text/lz4.Error">Error</a></code></li><li id="k-OutputLimitExceeded"><code><strong class="tok-constructor">OutputLimitExceeded</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-Error" title="text/lz4.Error">Error</a></code></li><li id="k-InvalidOffset"><code><strong class="tok-constructor">InvalidOffset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-Error" title="text/lz4.Error">Error</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-FrameOptions">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FrameOptions</strong></code><span class="doc-sig-links"><a href="#t-FrameOptions" title="Permalink">#</a><a href="/packages/stdlib/text/lz4/source/#L96" title="View source at line 96">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-FrameOptions"><code><strong class="tok-constructor">FrameOptions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-BlockMaxSize" title="text/lz4.BlockMaxSize">BlockMaxSize</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-FrameOptions" title="text/lz4.FrameOptions">FrameOptions</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">block-max-size</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-BlockMaxSize" title="text/lz4.BlockMaxSize">BlockMaxSize</a></code></li><li><code><span class="tok-variable">block-independent</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">block-checksum</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">content-checksum</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">write-content-size</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">hc-level</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-block-compress">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">block-compress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-block-compress" title="Permalink">#</a><a href="/packages/stdlib/text/lz4/source/#L315" title="View source at line 315">Source</a></span></div>
<div class="doc-body">

Compress a raw LZ4 block using the default fast encoder.

</div>
</article>

<article class="doc-entry" id="v-block-compress-accel">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">block-compress-accel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-block-compress-accel" title="Permalink">#</a><a href="/packages/stdlib/text/lz4/source/#L292" title="View source at line 292">Source</a></span></div>
<div class="doc-body">

Compress a raw LZ4 block with configurable acceleration (`1` = default).

</div>
</article>

<article class="doc-entry" id="v-block-compress-hc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">block-compress-hc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-block-compress-hc" title="Permalink">#</a><a href="/packages/stdlib/text/lz4/source/#L420" title="View source at line 420">Source</a></span></div>
<div class="doc-body">

High-compression LZ4-HC raw block compressor (`level` 3..12).

</div>
</article>

<article class="doc-entry" id="v-block-decompress">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">block-decompress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-Error" title="text/lz4.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-block-decompress" title="Permalink">#</a><a href="/packages/stdlib/text/lz4/source/#L558" title="View source at line 558">Source</a></span></div>
<div class="doc-body">

Decompress a raw LZ4 block into at most `max-out` bytes.

</div>
</article>

<article class="doc-entry" id="v-block-decompress-with-dict">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">block-decompress-with-dict</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-Error" title="text/lz4.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-block-decompress-with-dict" title="Permalink">#</a><a href="/packages/stdlib/text/lz4/source/#L544" title="View source at line 544">Source</a></span></div>
<div class="doc-body">

Decompress a raw LZ4 block with an optional prefix dictionary (last <= 64 KiB used).

</div>
</article>

<article class="doc-entry" id="v-compress-bound">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compress-bound</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-compress-bound" title="Permalink">#</a><a href="/packages/stdlib/text/lz4/source/#L181" title="View source at line 181">Source</a></span></div>
<div class="doc-body">

Maximum worst-case raw LZ4 block compressed size for `n` bytes.

</div>
</article>

<article class="doc-entry" id="v-default-options">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">default-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-FrameOptions" title="text/lz4.FrameOptions">FrameOptions</a></code><span class="doc-sig-links"><a href="#v-default-options" title="Permalink">#</a><a href="/packages/stdlib/text/lz4/source/#L104" title="View source at line 104">Source</a></span></div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-Error" title="text/lz4.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/lz4/source/#L63" title="View source at line 63">Source</a></span></div>
</article>

<article class="doc-entry" id="v-frame-compress">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-compress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-frame-compress" title="Permalink">#</a><a href="/packages/stdlib/text/lz4/source/#L739" title="View source at line 739">Source</a></span></div>
<div class="doc-body">

Compress `src` into an LZ4 Frame using default options (64 KiB independent blocks, content size & checksum).

</div>
</article>

<article class="doc-entry" id="v-frame-compress-with">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-compress-with</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-FrameOptions" title="text/lz4.FrameOptions">FrameOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-frame-compress-with" title="Permalink">#</a><a href="/packages/stdlib/text/lz4/source/#L716" title="View source at line 716">Source</a></span></div>
<div class="doc-body">

Compress `src` into an LZ4 Frame v1.6.4 with explicit `Lz4FrameOptions`.

</div>
</article>

<article class="doc-entry" id="v-frame-decompress">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-decompress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-Error" title="text/lz4.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-frame-decompress" title="Permalink">#</a><a href="/packages/stdlib/text/lz4/source/#L869" title="View source at line 869">Source</a></span></div>
<div class="doc-body">

Decompress an LZ4 Frame stream (default 256 MiB limit).

</div>
</article>

<article class="doc-entry" id="v-frame-decompress-limit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-decompress-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lz4/#t-Error" title="text/lz4.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-frame-decompress-limit" title="Permalink">#</a><a href="/packages/stdlib/text/lz4/source/#L862" title="View source at line 862">Source</a></span></div>
<div class="doc-body">

Decompress an LZ4 Frame stream (including concatenated and skippable frames)
with an output size limit.

</div>
</article>
