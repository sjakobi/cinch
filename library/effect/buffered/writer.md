# effect/buffered/writer

Buffered byte output with sticky failures, exact partial progress and independently owned reservations.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/buffered/writer</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/buffered/writer/source/">View source</a><a href="/packages/search/?q=%2Beffect/buffered/writer">Search module</a><a href="/reference-sources/effect/buffered/writer.cinch" download="writer.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/bytes/build](../../data/bytes/build.md), [data/bytes/utf8](../../data/bytes/utf8.md), [data/char](../../data/char.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [effect/buffered/core](core.md), [effect/io](../io.md), [effect/stream](../stream.md).

<details class="doc-synopsis"><summary>Synopsis (31 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-BufferSpace">BufferSpace</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BufferSpace</strong></code></li><li><a class="syn-name" href="#t-Writer">Writer</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Writer</strong></code></li><li><a class="syn-name" href="#v-as-sink">as-sink</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">as-sink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSink" title="effect/buffered/core.BufferSink">BufferSink</a></code></li><li><a class="syn-name" href="#v-available">available</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">available</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-buffer-space-append">buffer-space-append</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">buffer-space-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-BufferSpace" title="effect/buffered/writer.BufferSpace">BufferSpace</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferError" title="effect/buffered/core.BufferError">BufferError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-BufferSpace" title="effect/buffered/writer.BufferSpace">BufferSpace</a></code></li><li><a class="syn-name" href="#v-buffer-space-bytes">buffer-space-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">buffer-space-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-BufferSpace" title="effect/buffered/writer.BufferSpace">BufferSpace</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-buffer-space-capacity">buffer-space-capacity</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">buffer-space-capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-BufferSpace" title="effect/buffered/writer.BufferSpace">BufferSpace</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-buffer-space-length">buffer-space-length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">buffer-space-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-BufferSpace" title="effect/buffered/writer.BufferSpace">BufferSpace</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-buffer-space-reserve">buffer-space-reserve</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">buffer-space-reserve</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-BufferSpace" title="effect/buffered/writer.BufferSpace">BufferSpace</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-BufferSpace" title="effect/buffered/writer.BufferSpace">BufferSpace</a></code></li><li><a class="syn-name" href="#v-buffered">buffered</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">buffered</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-finish">finish</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferError" title="effect/buffered/core.BufferError">BufferError</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSink" title="effect/buffered/core.BufferSink">BufferSink</a>)</code></li><li><a class="syn-name" href="#v-flush">flush</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flush</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferError" title="effect/buffered/core.BufferError">BufferError</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a>)</code></li><li><a class="syn-name" href="#v-flush-through">flush-through</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flush-through</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferError" title="effect/buffered/core.BufferError">BufferError</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a>)</code></li><li><a class="syn-name" href="#v-from-stream">from-stream</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a></code></li><li><a class="syn-name" href="#v-from-stream-sized">from-stream-sized</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-stream-sized</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a></code></li><li><a class="syn-name" href="#v-read-from">read-from</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-from</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSource" title="effect/buffered/core.BufferSource">BufferSource</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-TransferEvent" title="effect/buffered/core.TransferEvent">TransferEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSource" title="effect/buffered/core.BufferSource">BufferSource</a>)</code></li><li><a class="syn-name" href="#v-rebuffer">rebuffer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rebuffer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a></code></li><li><a class="syn-name" href="#v-reset">reset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSink" title="effect/buffered/core.BufferSink">BufferSink</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a></code></li><li><a class="syn-name" href="#v-reset-self">reset-self</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reset-self</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a></code></li><li><a class="syn-name" href="#v-sink">sink</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSink" title="effect/buffered/core.BufferSink">BufferSink</a></code></li><li><a class="syn-name" href="#v-size">size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sized">sized</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sized</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSink" title="effect/buffered/core.BufferSink">BufferSink</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a></code></li><li><a class="syn-name" href="#v-space">space</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">space</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-BufferSpace" title="effect/buffered/writer.BufferSpace">BufferSpace</a></code></li><li><a class="syn-name" href="#v-write">write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-WriteEvent" title="effect/buffered/core.WriteEvent">WriteEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a>)</code></li><li><a class="syn-name" href="#v-write-byte">write-byte</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferError" title="effect/buffered/core.BufferError">BufferError</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a>)</code></li><li><a class="syn-name" href="#v-write-char">write-char</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-char</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-WriteEvent" title="effect/buffered/core.WriteEvent">WriteEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a>)</code></li><li><a class="syn-name" href="#v-write-rune">write-rune</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-WriteEvent" title="effect/buffered/core.WriteEvent">WriteEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a>)</code></li><li><a class="syn-name" href="#v-write-space">write-space</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-space</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-BufferSpace" title="effect/buffered/writer.BufferSpace">BufferSpace</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-WriteEvent" title="effect/buffered/core.WriteEvent">WriteEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a>)</code></li><li><a class="syn-name" href="#v-write-text">write-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-WriteEvent" title="effect/buffered/core.WriteEvent">WriteEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a>)</code></li><li><a class="syn-name" href="#v-write-text-bytes">write-text-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-text-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-WriteEvent" title="effect/buffered/core.WriteEvent">WriteEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a>)</code></li><li><a class="syn-name" href="#v-writer">writer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSink" title="effect/buffered/core.BufferSink">BufferSink</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-BufferSpace">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BufferSpace</strong></code><span class="doc-sig-links"><a href="#t-BufferSpace" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L38" title="View source at line 38">Source</a></span></div>
<div class="doc-body">

A fresh bounded reservation snapshots appended bytes independently of any writer's private buffer.

</div>
</article>

<article class="doc-entry" id="t-Writer">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Writer</strong></code><span class="doc-sig-links"><a href="#t-Writer" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L33" title="View source at line 33">Source</a></span></div>
<div class="doc-body">

An advanced buffered output with immutable private pending chunks and sticky failure state.

</div>
</article>

# Values

<article class="doc-entry" id="v-as-sink">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">as-sink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSink" title="effect/buffered/core.BufferSink">BufferSink</a></code><span class="doc-sig-links"><a href="#v-as-sink" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L282" title="View source at line 282">Source</a></span></div>
<div class="doc-body">

Forward a buffered writer as a raw sink with both direct-read and arbitrary-byte text-write capabilities.

</div>
</article>

<article class="doc-entry" id="v-available">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">available</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-available" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L104" title="View source at line 104">Source</a></span></div>
<div class="doc-body">

Observe remaining private buffer capacity, excluding bytes already accepted into the buffer.

</div>
</article>

<article class="doc-entry" id="v-buffer-space-append">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">buffer-space-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-BufferSpace" title="effect/buffered/writer.BufferSpace">BufferSpace</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferError" title="effect/buffered/core.BufferError">BufferError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-BufferSpace" title="effect/buffered/writer.BufferSpace">BufferSpace</a></code><span class="doc-sig-links"><a href="#v-buffer-space-append" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L264" title="View source at line 264">Source</a></span></div>
<div class="doc-body">

Snapshot bytes into a reservation, refusing capacity overflow without changing either prior value or caller bytes.

</div>
</article>

<article class="doc-entry" id="v-buffer-space-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">buffer-space-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-BufferSpace" title="effect/buffered/writer.BufferSpace">BufferSpace</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-buffer-space-bytes" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L273" title="View source at line 273">Source</a></span></div>
<div class="doc-body">

Produce fresh mutable bytes from a reservation; mutation cannot affect earlier observations or its stored pieces.

</div>
</article>

<article class="doc-entry" id="v-buffer-space-capacity">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">buffer-space-capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-BufferSpace" title="effect/buffered/writer.BufferSpace">BufferSpace</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-buffer-space-capacity" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L256" title="View source at line 256">Source</a></span></div>
<div class="doc-body">

Observe a reservation's advertised capacity, independent of later writer changes.

</div>
</article>

<article class="doc-entry" id="v-buffer-space-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">buffer-space-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-BufferSpace" title="effect/buffered/writer.BufferSpace">BufferSpace</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-buffer-space-length" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L260" title="View source at line 260">Source</a></span></div>
<div class="doc-body">

Observe the exact byte length appended to a reservation so far.

</div>
</article>

<article class="doc-entry" id="v-buffer-space-reserve">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">buffer-space-reserve</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-BufferSpace" title="effect/buffered/writer.BufferSpace">BufferSpace</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-BufferSpace" title="effect/buffered/writer.BufferSpace">BufferSpace</a></code><span class="doc-sig-links"><a href="#v-buffer-space-reserve" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L388" title="View source at line 388">Source</a></span></div>
<div class="doc-body">

Increase a fresh reservation's advertised capacity without copying earlier immutable pieces or affecting its originating writer.
This is explicit growth for callers that need to append beyond the writer's originally available capacity.

</div>
</article>

<article class="doc-entry" id="v-buffered">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">buffered</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-buffered" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L100" title="View source at line 100">Source</a></span></div>
<div class="doc-body">

Observe pending bytes that still require a successful flush.

</div>
</article>

<article class="doc-entry" id="v-finish">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferError" title="effect/buffered/core.BufferError">BufferError</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSink" title="effect/buffered/core.BufferSink">BufferSink</a>)</code><span class="doc-sig-links"><a href="#v-finish" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L410" title="View source at line 410">Source</a></span></div>
<div class="doc-body">

Finish buffered output through owned sink layers and return their advanced transport capability without private buffer exposure.

</div>
</article>

<article class="doc-entry" id="v-flush">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flush</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferError" title="effect/buffered/core.BufferError">BufferError</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a>)</code><span class="doc-sig-links"><a href="#v-flush" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L131" title="View source at line 131">Source</a></span></div>
<div class="doc-body">

Offer all pending bytes once, converting unexplained short writes into sticky BufferShortWrite failures.
A partial failure retains exactly the unaccepted suffix in fresh private storage.

</div>
</article>

<article class="doc-entry" id="v-flush-through">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flush-through</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferError" title="effect/buffered/core.BufferError">BufferError</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a>)</code><span class="doc-sig-links"><a href="#v-flush-through" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L400" title="View source at line 400">Source</a></span></div>
<div class="doc-body">

Flush this buffer and then any optional underlying flush capability, retaining advanced handles and failures at every layer.
Ordinary buffered-flush remains a single-layer operation. This explicit
operation drains nested buffered-writer adapters all the way to their transport.

</div>
</article>

<article class="doc-entry" id="v-from-stream">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a></code><span class="doc-sig-links"><a href="#v-from-stream" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L88" title="View source at line 88">Source</a></span></div>
<div class="doc-body">

Buffer a stream sink while preserving its original failure and short-count event semantics.

</div>
</article>

<article class="doc-entry" id="v-from-stream-sized">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-stream-sized</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a></code><span class="doc-sig-links"><a href="#v-from-stream-sized" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L92" title="View source at line 92">Source</a></span></div>
<div class="doc-body">

Select explicit output capacity while adapting an existing stream sink.

</div>
</article>

<article class="doc-entry" id="v-read-from">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-from</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSource" title="effect/buffered/core.BufferSource">BufferSource</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-TransferEvent" title="effect/buffered/core.TransferEvent">TransferEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSource" title="effect/buffered/core.BufferSource">BufferSource</a>)</code><span class="doc-sig-links"><a href="#v-read-from" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L373" title="View source at line 373">Source</a></span></div>
<div class="doc-body">

Buffer a complete source, dispatching an underlying sink's optional direct-read capability only after pending output is flushed.
End-of-input succeeds and flushes an exactly full final buffer; a partially full
final buffer remains pending. Source failures retain their accepted prefix without becoming sticky sink failures.

</div>
</article>

<article class="doc-entry" id="v-rebuffer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rebuffer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a></code><span class="doc-sig-links"><a href="#v-rebuffer" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L318" title="View source at line 318">Source</a></span></div>
<div class="doc-body">

Reuse a sufficiently large writer; otherwise add an independent outer buffer around its advancing sink.

</div>
</article>

<article class="doc-entry" id="v-reset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSink" title="effect/buffered/core.BufferSink">BufferSink</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a></code><span class="doc-sig-links"><a href="#v-reset" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L108" title="View source at line 108">Source</a></span></div>
<div class="doc-body">

Replace the underlying sink, discard pending data and clear sticky failure while retaining capacity.

</div>
</article>

<article class="doc-entry" id="v-reset-self">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reset-self</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a></code><span class="doc-sig-links"><a href="#v-reset-self" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L112" title="View source at line 112">Source</a></span></div>
<div class="doc-body">

Resetting a buffered output to itself is an explicit no-op.

</div>
</article>

<article class="doc-entry" id="v-sink">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSink" title="effect/buffered/core.BufferSink">BufferSink</a></code><span class="doc-sig-links"><a href="#v-sink" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L394" title="View source at line 394">Source</a></span></div>
<div class="doc-body">

Observe the authoritative underlying sink after applying the buffered writer's returned advanced handle.
This exposes transport capabilities, never private buffered bytes or storage.

</div>
</article>

<article class="doc-entry" id="v-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-size" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L96" title="View source at line 96">Source</a></span></div>
<div class="doc-body">

Observe the fixed output buffer capacity without invoking a sink.

</div>
</article>

<article class="doc-entry" id="v-sized">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sized</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSink" title="effect/buffered/core.BufferSink">BufferSink</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a></code><span class="doc-sig-links"><a href="#v-sized" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L84" title="View source at line 84">Source</a></span></div>
<div class="doc-body">

Select any positive capacity; zero and negative requests select the default 4096 bytes.

</div>
</article>

<article class="doc-entry" id="v-space">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">space</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-BufferSpace" title="effect/buffered/writer.BufferSpace">BufferSpace</a></code><span class="doc-sig-links"><a href="#v-space" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L252" title="View source at line 252">Source</a></span></div>
<div class="doc-body">

Obtain a fresh empty bounded reservation advertising the writer's currently unused capacity.

</div>
</article>

<article class="doc-entry" id="v-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-WriteEvent" title="effect/buffered/core.WriteEvent">WriteEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a>)</code><span class="doc-sig-links"><a href="#v-write" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L200" title="View source at line 200">Source</a></span></div>
<div class="doc-body">

Write arbitrary bytes, directly forwarding a large input when the buffer is empty and retaining smaller suffixes.

</div>
</article>

<article class="doc-entry" id="v-write-byte">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferError" title="effect/buffered/core.BufferError">BufferError</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a>)</code><span class="doc-sig-links"><a href="#v-write-byte" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L213" title="View source at line 213">Source</a></span></div>
<div class="doc-body">

Buffer one byte, flushing a full buffer first; a preceding sticky error accepts no byte.

</div>
</article>

<article class="doc-entry" id="v-write-char">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-char</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-WriteEvent" title="effect/buffered/core.WriteEvent">WriteEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a>)</code><span class="doc-sig-links"><a href="#v-write-char" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L248" title="View source at line 248">Source</a></span></div>
<div class="doc-body">

Write a scalar character using its exact shortest UTF-8 encoding.

</div>
</article>

<article class="doc-entry" id="v-write-rune">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-WriteEvent" title="effect/buffered/core.WriteEvent">WriteEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a>)</code><span class="doc-sig-links"><a href="#v-write-rune" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L239" title="View source at line 239">Source</a></span></div>
<div class="doc-body">

Write a numeric Unicode scalar; invalid, negative and surrogate values encode one replacement scalar.

</div>
</article>

<article class="doc-entry" id="v-write-space">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-space</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-BufferSpace" title="effect/buffered/writer.BufferSpace">BufferSpace</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-WriteEvent" title="effect/buffered/core.WriteEvent">WriteEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a>)</code><span class="doc-sig-links"><a href="#v-write-space" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L277" title="View source at line 277">Source</a></span></div>
<div class="doc-body">

Commit a reservation through the ordinary checked writer, even if another write advanced the original writer meanwhile.

</div>
</article>

<article class="doc-entry" id="v-write-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-WriteEvent" title="effect/buffered/core.WriteEvent">WriteEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a>)</code><span class="doc-sig-links"><a href="#v-write-text" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L208" title="View source at line 208">Source</a></span></div>
<div class="doc-body">

Write a valid immutable string and report accepted encoded bytes, preserving sticky write failure semantics.

</div>
</article>

<article class="doc-entry" id="v-write-text-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-text-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-WriteEvent" title="effect/buffered/core.WriteEvent">WriteEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a>)</code><span class="doc-sig-links"><a href="#v-write-text-bytes" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L204" title="View source at line 204">Source</a></span></div>
<div class="doc-body">

Write arbitrary text bytes through fixed-buffer string semantics without requiring UTF-8 validity.

</div>
</article>

<article class="doc-entry" id="v-writer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSink" title="effect/buffered/core.BufferSink">BufferSink</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/writer/#t-Writer" title="effect/buffered/writer.Writer">Writer</a></code><span class="doc-sig-links"><a href="#v-writer" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/writer/source/#L80" title="View source at line 80">Source</a></span></div>
<div class="doc-body">

Buffer a raw sink using the default 4096-byte capacity.

</div>
</article>
