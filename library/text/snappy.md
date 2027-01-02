# text/snappy

* Raw Snappy block format * Official Snappy Framing Format (`sNaPpY` stream identifier + masked CRC-32C) * Xerial Snappy Framing (`\x82SNAPPY\0`, used by Kafka / Hadoop / Spark)

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/snappy</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/snappy/source/">View source</a><a href="/packages/search/?q=%2Btext/snappy">Search module</a><a href="/reference-sources/text/snappy.cinch" download="snappy.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes-builder](../data/bytes-builder.md), [data/bytes/build](../data/bytes/build.md), [data/core](../data/core.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md), [text/crc32](crc32.md).

<details class="doc-notes"><summary>Module notes</summary>

High-speed Snappy compression and decompression:
  * Raw Snappy block format
  * Official Snappy Framing Format (`sNaPpY` stream identifier + masked CRC-32C)
  * Xerial Snappy Framing (`\x82SNAPPY\0`, used by Kafka / Hadoop / Spark)

Performance architecture:
  * Compressor splits input into 64 KiB blocks (matching Google Snappy's
    `kBlockSize`) with an L1-resident 8 KiB flat `Bytes` hash table (4096
    `U16` entries, zero-branch `mask-i64` indexing), 64-bit word match-length
    extension (`bit-xor-u64` + `trailing-zeros-u64 >> 3`), and skip-step
    acceleration on incompressible runs.
  * Decompressor allocates the exact uncompressed length upfront, copies
    literals via bulk `bytes-copy-range`, and copies matches 8 bytes at a
    time (`bytes-load-le64-at` / `bytes-store-le64-at`, with 8-byte RLE splat
    for `offset == 1`).

</details>

<details class="doc-synopsis" open><summary>Synopsis (15 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#v-compress">compress</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-decompress">decompress</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decompress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/snappy/#t-Error" title="text/snappy.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-decompress-limit">decompress-limit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decompress-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/snappy/#t-Error" title="text/snappy.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/snappy/#t-Error" title="text/snappy.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-frame-compress">frame-compress</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-compress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-frame-decompress">frame-decompress</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-decompress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/snappy/#t-Error" title="text/snappy.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-frame-decompress-limit">frame-decompress-limit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-decompress-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/snappy/#t-Error" title="text/snappy.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-mask-crc32c">mask-crc32c</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mask-crc32c</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-max-compressed-len">max-compressed-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-compressed-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-uncompressed-len">uncompressed-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">uncompressed-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/snappy/#t-Error" title="text/snappy.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-unmask-crc32c">unmask-crc32c</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unmask-crc32c</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-xerial-compress">xerial-compress</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xerial-compress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-xerial-decompress">xerial-decompress</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xerial-decompress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/snappy/#t-Error" title="text/snappy.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-xerial-decompress-limit">xerial-decompress-limit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xerial-decompress-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/snappy/#t-Error" title="text/snappy.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/snappy/source/#L47" title="View source at line 47">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-CorruptInput"><code><strong class="tok-constructor">CorruptInput</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/snappy/#t-Error" title="text/snappy.Error">Error</a></code></li><li id="k-Truncated"><code><strong class="tok-constructor">Truncated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/snappy/#t-Error" title="text/snappy.Error">Error</a></code></li><li id="k-InvalidOffset"><code><strong class="tok-constructor">InvalidOffset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/snappy/#t-Error" title="text/snappy.Error">Error</a></code></li><li id="k-ChecksumMismatch"><code><strong class="tok-constructor">ChecksumMismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/snappy/#t-Error" title="text/snappy.Error">Error</a></code></li><li id="k-OutputLimitExceeded"><code><strong class="tok-constructor">OutputLimitExceeded</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/snappy/#t-Error" title="text/snappy.Error">Error</a></code></li><li id="k-InvalidHeader"><code><strong class="tok-constructor">InvalidHeader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/snappy/#t-Error" title="text/snappy.Error">Error</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-compress">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-compress" title="Permalink">#</a><a href="/packages/stdlib/text/snappy/source/#L302" title="View source at line 302">Source</a></span></div>
<div class="doc-body">

Compress `src` using the raw Snappy block format.

</div>
</article>

<article class="doc-entry" id="v-decompress">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decompress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/snappy/#t-Error" title="text/snappy.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decompress" title="Permalink">#</a><a href="/packages/stdlib/text/snappy/source/#L464" title="View source at line 464">Source</a></span></div>
<div class="doc-body">

Decompress a raw Snappy block (default 256 MiB limit).

</div>
</article>

<article class="doc-entry" id="v-decompress-limit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decompress-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/snappy/#t-Error" title="text/snappy.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decompress-limit" title="Permalink">#</a><a href="/packages/stdlib/text/snappy/source/#L447" title="View source at line 447">Source</a></span></div>
<div class="doc-body">

Decompress a raw Snappy block with a maximum output size limit.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/snappy/#t-Error" title="text/snappy.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/snappy/source/#L55" title="View source at line 55">Source</a></span></div>
</article>

<article class="doc-entry" id="v-frame-compress">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-compress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-frame-compress" title="Permalink">#</a><a href="/packages/stdlib/text/snappy/source/#L586" title="View source at line 586">Source</a></span></div>
<div class="doc-body">

Compress `src` using the official Snappy Framing Format (`sNaPpY`).

</div>
</article>

<article class="doc-entry" id="v-frame-decompress">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-decompress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/snappy/#t-Error" title="text/snappy.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-frame-decompress" title="Permalink">#</a><a href="/packages/stdlib/text/snappy/source/#L660" title="View source at line 660">Source</a></span></div>
<div class="doc-body">

Decompress a Snappy Framing Format stream (default 256 MiB limit).

</div>
</article>

<article class="doc-entry" id="v-frame-decompress-limit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-decompress-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/snappy/#t-Error" title="text/snappy.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-frame-decompress-limit" title="Permalink">#</a><a href="/packages/stdlib/text/snappy/source/#L652" title="View source at line 652">Source</a></span></div>
<div class="doc-body">

Decompress a Snappy Framing Format stream with an output size limit.

</div>
</article>

<article class="doc-entry" id="v-mask-crc32c">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mask-crc32c</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-mask-crc32c" title="Permalink">#</a><a href="/packages/stdlib/text/snappy/source/#L473" title="View source at line 473">Source</a></span></div>
<div class="doc-body">

Snappy masked CRC-32C: `((crc >> 15) | (crc << 17)) + 0xa282ead8`.

</div>
</article>

<article class="doc-entry" id="v-max-compressed-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-compressed-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-max-compressed-len" title="Permalink">#</a><a href="/packages/stdlib/text/snappy/source/#L114" title="View source at line 114">Source</a></span></div>
<div class="doc-body">

Maximum worst-case raw Snappy compressed size for an input of `n` bytes.

</div>
</article>

<article class="doc-entry" id="v-uncompressed-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">uncompressed-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/snappy/#t-Error" title="text/snappy.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-uncompressed-len" title="Permalink">#</a><a href="/packages/stdlib/text/snappy/source/#L131" title="View source at line 131">Source</a></span></div>
<div class="doc-body">

Inspect the declared uncompressed length of a raw Snappy block without decompressing.

</div>
</article>

<article class="doc-entry" id="v-unmask-crc32c">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unmask-crc32c</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-unmask-crc32c" title="Permalink">#</a><a href="/packages/stdlib/text/snappy/source/#L479" title="View source at line 479">Source</a></span></div>
<div class="doc-body">

Inverse of `snappy-mask-crc32c`: recovers the raw CRC-32C from a Snappy masked checksum.

</div>
</article>

<article class="doc-entry" id="v-xerial-compress">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xerial-compress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-xerial-compress" title="Permalink">#</a><a href="/packages/stdlib/text/snappy/source/#L691" title="View source at line 691">Source</a></span></div>
<div class="doc-body">

Compress `src` using Xerial Snappy framing (`\x82SNAPPY\0`).

</div>
</article>

<article class="doc-entry" id="v-xerial-decompress">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xerial-decompress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/snappy/#t-Error" title="text/snappy.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-xerial-decompress" title="Permalink">#</a><a href="/packages/stdlib/text/snappy/source/#L728" title="View source at line 728">Source</a></span></div>
<div class="doc-body">

Decompress Xerial Snappy framing (or raw Snappy block fallback, 256 MiB limit).

</div>
</article>

<article class="doc-entry" id="v-xerial-decompress-limit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xerial-decompress-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/snappy/#t-Error" title="text/snappy.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-xerial-decompress-limit" title="Permalink">#</a><a href="/packages/stdlib/text/snappy/source/#L719" title="View source at line 719">Source</a></span></div>
<div class="doc-body">

Decompress either Xerial Snappy framing (`\x82SNAPPY\0`) or a raw Snappy block
with an output size limit.

</div>
</article>
