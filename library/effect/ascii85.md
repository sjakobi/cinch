# effect/ascii85

ASCII85 encoding writers and decoding byte readers with explicit finalization, bounded read-ahead and sticky stream errors.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/ascii85</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/ascii85/source/">View source</a><a href="/packages/search/?q=%2Beffect/ascii85">Search module</a><a href="/reference-sources/effect/ascii85.cinch" download="ascii85.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bytes](../data/bytes.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [effect/stream](stream.md), [text/ascii85](../text/ascii85.md).

<details class="doc-notes"><summary>Module notes</summary>

Incremental ASCII85 writers and decoding byte readers.
Writers buffer at most three input bytes between writes; finish explicitly
flushes that tail and returns the advanced underlying sink. Neither adapter
closes descriptors. Decoder failures report the encoding name, original byte
offset and diagnostic through StreamEncodingError. Read/write failures are
sticky and never replay already consumed input or accepted output.

</details>

<details class="doc-synopsis" open><summary>Synopsis (6 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Writer">Writer</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Writer</strong></code></li><li><a class="syn-name" href="#v-finish">finish</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/ascii85/#t-Writer" title="effect/ascii85.Writer">Writer</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a>)</code></li><li><a class="syn-name" href="#v-reader">reader</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code></li><li><a class="syn-name" href="#v-write">write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/ascii85/#t-Writer" title="effect/ascii85.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/ascii85/#t-Writer" title="effect/ascii85.Writer">Writer</a>)</code></li><li><a class="syn-name" href="#v-writer">writer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/ascii85/#t-Writer" title="effect/ascii85.Writer">Writer</a></code></li><li><a class="syn-name" href="#v-writer-sink">writer-sink</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">writer-sink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/ascii85/#t-Writer" title="effect/ascii85.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Writer">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Writer</strong></code><span class="doc-sig-links"><a href="#t-Writer" title="Permalink">#</a><a href="/packages/stdlib/effect/ascii85/source/#L30" title="View source at line 30">Source</a></span></div>
<div class="doc-body">

An explicitly advanced encoding continuation and its underlying sink.

</div>
</article>

# Values

<article class="doc-entry" id="v-finish">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/ascii85/#t-Writer" title="effect/ascii85.Writer">Writer</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a>)</code><span class="doc-sig-links"><a href="#v-finish" title="Permalink">#</a><a href="/packages/stdlib/effect/ascii85/source/#L58" title="View source at line 58">Source</a></span></div>
<div class="doc-body">

Flush a final short quantum and return the underlying sink on either outcome.
The returned sink can be inspected, flushed, closed or used for later unencoded data.

</div>
</article>

<article class="doc-entry" id="v-reader">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code><span class="doc-sig-links"><a href="#v-reader" title="Permalink">#</a><a href="/packages/stdlib/effect/ascii85/source/#L103" title="View source at line 103">Source</a></span></div>
<div class="doc-body">

Wrap a reader as a decoding source. Zero reads do not advance either source.
The adapter reads bounded 4096-byte input chunks and retains decoded surplus.

</div>
</article>

<article class="doc-entry" id="v-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/ascii85/#t-Writer" title="effect/ascii85.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/ascii85/#t-Writer" title="effect/ascii85.Writer">Writer</a>)</code><span class="doc-sig-links"><a href="#v-write" title="Permalink">#</a><a href="/packages/stdlib/effect/ascii85/source/#L48" title="View source at line 48">Source</a></span></div>
<div class="doc-body">

Accept all input, writing complete quanta and retaining at most three bytes.
Short underlying writes are retried; any failure is retained in the next handle.

</div>
</article>

<article class="doc-entry" id="v-writer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/ascii85/#t-Writer" title="effect/ascii85.Writer">Writer</a></code><span class="doc-sig-links"><a href="#v-writer" title="Permalink">#</a><a href="/packages/stdlib/effect/ascii85/source/#L37" title="View source at line 37">Source</a></span></div>
<div class="doc-body">

Begin encoding to a sink. Finish before inspecting the complete encoded output.

</div>
</article>

<article class="doc-entry" id="v-writer-sink">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">writer-sink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/ascii85/#t-Writer" title="effect/ascii85.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code><span class="doc-sig-links"><a href="#v-writer-sink" title="Permalink">#</a><a href="/packages/stdlib/effect/ascii85/source/#L41" title="View source at line 41">Source</a></span></div>
<div class="doc-body">

Observe the advanced underlying sink, including after a failed write.

</div>
</article>
