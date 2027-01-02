# effect/stream/section

Positional byte sources, immutable bounded sections, signed seeks and sequential reader adapters.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/stream/section</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/stream/section/source/">View source</a><a href="/packages/search/?q=%2Beffect/stream/section">Search module</a><a href="/reference-sources/effect/stream/section.cinch" download="section.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bytes](../../data/bytes.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [effect/stream](../stream.md).

<details class="doc-synopsis" open><summary>Synopsis (14 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-ByteReaderAt">ByteReaderAt</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ByteReaderAt</strong></code></li><li><a class="syn-name" href="#t-ByteSection">ByteSection</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ByteSection</strong></code></li><li><a class="syn-name" href="#t-SeekOrigin">SeekOrigin</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SeekOrigin</strong></code></li><li><a class="syn-name" href="#v-outer">outer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">outer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteSection" title="effect/stream/section.ByteSection">ByteSection</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteReaderAt" title="effect/stream/section.ByteReaderAt">ByteReaderAt</a>, (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>))</code></li><li><a class="syn-name" href="#v-position">position</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteSection" title="effect/stream/section.ByteSection">ByteSection</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-read">read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteSection" title="effect/stream/section.ByteSection">ByteSection</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteSection" title="effect/stream/section.ByteSection">ByteSection</a>)</code></li><li><a class="syn-name" href="#v-read-at">read-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteSection" title="effect/stream/section.ByteSection">ByteSection</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-reader">reader</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteSection" title="effect/stream/section.ByteSection">ByteSection</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code></li><li><a class="syn-name" href="#v-reader-at">reader-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reader-at</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteReaderAt" title="effect/stream/section.ByteReaderAt">ByteReaderAt</a></code></li><li><a class="syn-name" href="#v-reader-at-bytes">reader-at-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reader-at-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteReaderAt" title="effect/stream/section.ByteReaderAt">ByteReaderAt</a></code></li><li><a class="syn-name" href="#v-reader-section">reader-section</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reader-section</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteReaderAt" title="effect/stream/section.ByteReaderAt">ByteReaderAt</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteSection" title="effect/stream/section.ByteSection">ByteSection</a></code></li><li><a class="syn-name" href="#v-seek">seek</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">seek</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteSection" title="effect/stream/section.ByteSection">ByteSection</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-SeekOrigin" title="effect/stream/section.SeekOrigin">SeekOrigin</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteSection" title="effect/stream/section.ByteSection">ByteSection</a></code></li><li><a class="syn-name" href="#v-size">size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteSection" title="effect/stream/section.ByteSection">ByteSection</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-stream-read-at">stream-read-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-read-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteReaderAt" title="effect/stream/section.ByteReaderAt">ByteReaderAt</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-ByteReaderAt">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ByteReaderAt</strong></code><span class="doc-sig-links"><a href="#t-ByteReaderAt" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/section/source/#L18" title="View source at line 18">Source</a></span></div>
<div class="doc-body">

A source addressed by absolute offset. Each call is independent of cursor position.

</div>
</article>

<article class="doc-entry" id="t-ByteSection">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ByteSection</strong></code><span class="doc-sig-links"><a href="#t-ByteSection" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/section/source/#L64" title="View source at line 64">Source</a></span></div>
<div class="doc-body">

A source, absolute start, declared size, and cursor relative to the start.

</div>
</article>

<article class="doc-entry" id="t-SeekOrigin">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SeekOrigin</strong></code><span class="doc-sig-links"><a href="#t-SeekOrigin" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/section/source/#L84" title="View source at line 84">Source</a></span></div>
<div class="doc-body">

Reference point for a signed seek offset.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Start"><code><strong class="tok-constructor">Start</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-SeekOrigin" title="effect/stream/section.SeekOrigin">SeekOrigin</a></code></li><li id="k-Current"><code><strong class="tok-constructor">Current</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-SeekOrigin" title="effect/stream/section.SeekOrigin">SeekOrigin</a></code></li><li id="k-End"><code><strong class="tok-constructor">End</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-SeekOrigin" title="effect/stream/section.SeekOrigin">SeekOrigin</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-outer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">outer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteSection" title="effect/stream/section.ByteSection">ByteSection</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteReaderAt" title="effect/stream/section.ByteReaderAt">ByteReaderAt</a>, (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>))</code><span class="doc-sig-links"><a href="#v-outer" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/section/source/#L72" title="View source at line 72">Source</a></span></div>
<div class="doc-body">

Recover the original source, absolute start and declared size.

</div>
</article>

<article class="doc-entry" id="v-position">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteSection" title="effect/stream/section.ByteSection">ByteSection</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-position" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/section/source/#L80" title="View source at line 80">Source</a></span></div>
<div class="doc-body">

The sequential cursor relative to the beginning of the view.

</div>
</article>

<article class="doc-entry" id="v-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteSection" title="effect/stream/section.ByteSection">ByteSection</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteSection" title="effect/stream/section.ByteSection">ByteSection</a>)</code><span class="doc-sig-links"><a href="#v-read" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/section/source/#L116" title="View source at line 116">Source</a></span></div>
<div class="doc-body">

Advance only by the number of bytes returned. Errors preserve the cursor.

</div>
</article>

<article class="doc-entry" id="v-read-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteSection" title="effect/stream/section.ByteSection">ByteSection</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-read-at" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/section/source/#L105" title="View source at line 105">Source</a></span></div>
<div class="doc-body">

Read at a section-relative offset without changing its cursor or crossing its end.

</div>
</article>

<article class="doc-entry" id="v-reader">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteSection" title="effect/stream/section.ByteSection">ByteSection</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code><span class="doc-sig-links"><a href="#v-reader" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/section/source/#L128" title="View source at line 128">Source</a></span></div>
<div class="doc-body">

Consume a section through the generic sequential reader protocol.

</div>
</article>

<article class="doc-entry" id="v-reader-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reader-at</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteReaderAt" title="effect/stream/section.ByteReaderAt">ByteReaderAt</a></code><span class="doc-sig-links"><a href="#v-reader-at" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/section/source/#L23" title="View source at line 23">Source</a></span></div>
<div class="doc-body">

Wrap a positional read callback. It receives offset and maximum byte count.

</div>
</article>

<article class="doc-entry" id="v-reader-at-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reader-at-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteReaderAt" title="effect/stream/section.ByteReaderAt">ByteReaderAt</a></code><span class="doc-sig-links"><a href="#v-reader-at-bytes" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/section/source/#L38" title="View source at line 38">Source</a></span></div>
<div class="doc-body">

Snapshot the caller's bytes. Each successful read returns independently owned bytes.

</div>
</article>

<article class="doc-entry" id="v-reader-section">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reader-section</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteReaderAt" title="effect/stream/section.ByteReaderAt">ByteReaderAt</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteSection" title="effect/stream/section.ByteSection">ByteSection</a></code><span class="doc-sig-links"><a href="#v-reader-section" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/section/source/#L68" title="View source at line 68">Source</a></span></div>
<div class="doc-body">

Create a view at position zero. Its declared size can extend beyond the source.

</div>
</article>

<article class="doc-entry" id="v-seek">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">seek</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteSection" title="effect/stream/section.ByteSection">ByteSection</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-SeekOrigin" title="effect/stream/section.SeekOrigin">SeekOrigin</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteSection" title="effect/stream/section.ByteSection">ByteSection</a></code><span class="doc-sig-links"><a href="#v-seek" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/section/source/#L96" title="View source at line 96">Source</a></span></div>
<div class="doc-body">

Return a repositioned view, or None on underflow/overflow. Seeking beyond EOF is valid.

</div>
</article>

<article class="doc-entry" id="v-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteSection" title="effect/stream/section.ByteSection">ByteSection</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-size" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/section/source/#L76" title="View source at line 76">Source</a></span></div>
<div class="doc-body">

The declared number of bytes in the view.

</div>
</article>

<article class="doc-entry" id="v-stream-read-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-read-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteReaderAt" title="effect/stream/section.ByteReaderAt">ByteReaderAt</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-stream-read-at" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/section/source/#L27" title="View source at line 27">Source</a></span></div>
<div class="doc-body">

Read a bounded prefix. Zero-length reads skip the callback.

</div>
</article>
