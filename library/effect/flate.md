# effect/flate

Incremental raw DEFLATE streaming readers and writers over effect/stream with sync flush and preset dictionaries.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/flate</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/flate/source/">View source</a><a href="/packages/search/?q=%2Beffect/flate">Search module</a><a href="/reference-sources/effect/flate.cinch" download="flate.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [effect/stream](stream.md), [text/flate](../text/flate.md).

<details class="doc-notes"><summary>Module notes</summary>

Streaming raw DEFLATE (RFC 1951) readers and writers over Effect.Stream.
Writers buffer uncompressed input into bounded blocks, support explicit
byte-aligned sync flushes and idempotent finish, retain a 32 KiB sliding
window across chunks and preset dictionaries, and keep failures sticky.
Readers decode incrementally one DEFLATE block at a time with optional
preset dictionaries and output byte limits, stopping at the final block.

</details>

<details class="doc-synopsis" open><summary>Synopsis (11 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Writer">Writer</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Writer</strong></code></li><li><a class="syn-name" href="#v-finish">finish</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/flate/#t-Writer" title="effect/flate.Writer">Writer</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/flate/#t-Writer" title="effect/flate.Writer">Writer</a>)</code></li><li><a class="syn-name" href="#v-flush">flush</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flush</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/flate/#t-Writer" title="effect/flate.Writer">Writer</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/flate/#t-Writer" title="effect/flate.Writer">Writer</a>)</code></li><li><a class="syn-name" href="#v-reader">reader</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code></li><li><a class="syn-name" href="#v-reader-dict">reader-dict</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reader-dict</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code></li><li><a class="syn-name" href="#v-reader-limit">reader-limit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reader-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code></li><li><a class="syn-name" href="#v-write">write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/flate/#t-Writer" title="effect/flate.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/flate/#t-Writer" title="effect/flate.Writer">Writer</a>)</code></li><li><a class="syn-name" href="#v-writer">writer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/flate/#t-Compression" title="text/flate.Compression">Compression</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/flate/#t-Error" title="text/flate.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/flate/#t-Writer" title="effect/flate.Writer">Writer</a></code></li><li><a class="syn-name" href="#v-writer-dict">writer-dict</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">writer-dict</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/flate/#t-Compression" title="text/flate.Compression">Compression</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/flate/#t-Error" title="text/flate.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/flate/#t-Writer" title="effect/flate.Writer">Writer</a></code></li><li><a class="syn-name" href="#v-writer-reset">writer-reset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">writer-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/flate/#t-Writer" title="effect/flate.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/flate/#t-Writer" title="effect/flate.Writer">Writer</a></code></li><li><a class="syn-name" href="#v-writer-sink">writer-sink</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">writer-sink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/flate/#t-Writer" title="effect/flate.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Writer">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Writer</strong></code><span class="doc-sig-links"><a href="#t-Writer" title="Permalink">#</a><a href="/packages/stdlib/effect/flate/source/#L112" title="View source at line 112">Source</a></span></div>
<div class="doc-body">

Explicitly advanced raw DEFLATE compressing sink with sticky error state
and explicit flush and finish transitions.

</div>
</article>

# Values

<article class="doc-entry" id="v-finish">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/flate/#t-Writer" title="effect/flate.Writer">Writer</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/flate/#t-Writer" title="effect/flate.Writer">Writer</a>)</code><span class="doc-sig-links"><a href="#v-finish" title="Permalink">#</a><a href="/packages/stdlib/effect/flate/source/#L207" title="View source at line 207">Source</a></span></div>
<div class="doc-body">

Compress any remaining buffered input as the final DEFLATE block (BFINAL=1),
pad to a byte boundary, write it to the sink, and transition to finished state.
Calling flate-finish on an already finished writer succeeds without writing.

</div>
</article>

<article class="doc-entry" id="v-flush">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flush</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/flate/#t-Writer" title="effect/flate.Writer">Writer</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/flate/#t-Writer" title="effect/flate.Writer">Writer</a>)</code><span class="doc-sig-links"><a href="#v-flush" title="Permalink">#</a><a href="/packages/stdlib/effect/flate/source/#L183" title="View source at line 183">Source</a></span></div>
<div class="doc-body">

Compress all pending buffered input as a non-final block and emit an RFC 1951
byte-aligned sync flush so a reader can immediately decode everything written so far.

</div>
</article>

<article class="doc-entry" id="v-reader">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code><span class="doc-sig-links"><a href="#v-reader" title="Permalink">#</a><a href="/packages/stdlib/effect/flate/source/#L236" title="View source at line 236">Source</a></span></div>
<div class="doc-body">

Decompress a raw DEFLATE byte stream incrementally without a preset dictionary.

</div>
</article>

<article class="doc-entry" id="v-reader-dict">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reader-dict</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code><span class="doc-sig-links"><a href="#v-reader-dict" title="Permalink">#</a><a href="/packages/stdlib/effect/flate/source/#L240" title="View source at line 240">Source</a></span></div>
<div class="doc-body">

Decompress a raw DEFLATE byte stream incrementally using a preset dictionary.

</div>
</article>

<article class="doc-entry" id="v-reader-limit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reader-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code><span class="doc-sig-links"><a href="#v-reader-limit" title="Permalink">#</a><a href="/packages/stdlib/effect/flate/source/#L245" title="View source at line 245">Source</a></span></div>
<div class="doc-body">

Decompress a raw DEFLATE byte stream incrementally with an explicit output
byte bound and preset dictionary (up to its last 32 KiB).

</div>
</article>

<article class="doc-entry" id="v-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/flate/#t-Writer" title="effect/flate.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/flate/#t-Writer" title="effect/flate.Writer">Writer</a>)</code><span class="doc-sig-links"><a href="#v-write" title="Permalink">#</a><a href="/packages/stdlib/effect/flate/source/#L153" title="View source at line 153">Source</a></span></div>
<div class="doc-body">

Buffer input bytes and emit complete non-final DEFLATE blocks whenever the
pending buffer reaches 32 KiB. Reports accepted input bytes on success.

</div>
</article>

<article class="doc-entry" id="v-writer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/flate/#t-Compression" title="text/flate.Compression">Compression</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/flate/#t-Error" title="text/flate.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/flate/#t-Writer" title="effect/flate.Writer">Writer</a></code><span class="doc-sig-links"><a href="#v-writer" title="Permalink">#</a><a href="/packages/stdlib/effect/flate/source/#L123" title="View source at line 123">Source</a></span></div>
<div class="doc-body">

Create a streaming raw DEFLATE writer at the given compression level.
Returns FlateBadLevel if the requested level is out of range.

</div>
</article>

<article class="doc-entry" id="v-writer-dict">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">writer-dict</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/flate/#t-Compression" title="text/flate.Compression">Compression</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/flate/#t-Error" title="text/flate.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/flate/#t-Writer" title="effect/flate.Writer">Writer</a></code><span class="doc-sig-links"><a href="#v-writer-dict" title="Permalink">#</a><a href="/packages/stdlib/effect/flate/source/#L128" title="View source at line 128">Source</a></span></div>
<div class="doc-body">

Create a streaming raw DEFLATE writer seeded with a preset dictionary (last 32 KiB).
Returns FlateBadLevel if the requested level is out of range.

</div>
</article>

<article class="doc-entry" id="v-writer-reset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">writer-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/flate/#t-Writer" title="effect/flate.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/flate/#t-Writer" title="effect/flate.Writer">Writer</a></code><span class="doc-sig-links"><a href="#v-writer-reset" title="Permalink">#</a><a href="/packages/stdlib/effect/flate/source/#L145" title="View source at line 145">Source</a></span></div>
<div class="doc-body">

Reset a writer to compress a fresh stream into a new sink while preserving
its validated compression level and initial preset dictionary.

</div>
</article>

<article class="doc-entry" id="v-writer-sink">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">writer-sink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/flate/#t-Writer" title="effect/flate.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code><span class="doc-sig-links"><a href="#v-writer-sink" title="Permalink">#</a><a href="/packages/stdlib/effect/flate/source/#L137" title="View source at line 137">Source</a></span></div>
<div class="doc-body">

Inspect the advanced underlying sink, including after flush, finish, or failure.

</div>
</article>
