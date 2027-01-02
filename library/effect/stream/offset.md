# effect/stream/offset

Positional byte writers, signed cursor movement and streaming at a base offset.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/stream/offset</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/stream/offset/source/">View source</a><a href="/packages/search/?q=%2Beffect/stream/offset">Search module</a><a href="/reference-sources/effect/stream/offset.cinch" download="offset.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bytes](../../data/bytes.md), [data/machine](../../data/machine.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [effect/stream](../stream.md).

<details class="doc-synopsis" open><summary>Synopsis (12 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-ByteWriterAt">ByteWriterAt</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ByteWriterAt</strong></code></li><li><a class="syn-name" href="#t-Writer">Writer</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Writer</strong></code></li><li><a class="syn-name" href="#v-outer">outer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">outer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-ByteWriterAt" title="effect/stream/offset.ByteWriterAt">ByteWriterAt</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>)</code></li><li><a class="syn-name" href="#v-position">position</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-seek-current">seek-current</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">seek-current</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a></code></li><li><a class="syn-name" href="#v-seek-start">seek-start</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">seek-start</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a></code></li><li><a class="syn-name" href="#v-stream-write-at">stream-write-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-write-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-ByteWriterAt" title="effect/stream/offset.ByteWriterAt">ByteWriterAt</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-ByteWriterAt" title="effect/stream/offset.ByteWriterAt">ByteWriterAt</a>)</code></li><li><a class="syn-name" href="#v-stream-writer">stream-writer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code></li><li><a class="syn-name" href="#v-write">write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a>)</code></li><li><a class="syn-name" href="#v-write-at">write-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a>)</code></li><li><a class="syn-name" href="#v-writer">writer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-ByteWriterAt" title="effect/stream/offset.ByteWriterAt">ByteWriterAt</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a></code></li><li><a class="syn-name" href="#v-writer-at">writer-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">writer-at</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-ByteWriterAt" title="effect/stream/offset.ByteWriterAt">ByteWriterAt</a>)) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-ByteWriterAt" title="effect/stream/offset.ByteWriterAt">ByteWriterAt</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-ByteWriterAt">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ByteWriterAt</strong></code><span class="doc-sig-links"><a href="#t-ByteWriterAt" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/offset/source/#L15" title="View source at line 15">Source</a></span></div>
<div class="doc-body">

A sink addressed by absolute offset, with explicit continuation state.

</div>
</article>

<article class="doc-entry" id="t-Writer">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Writer</strong></code><span class="doc-sig-links"><a href="#t-Writer" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/offset/source/#L34" title="View source at line 34">Source</a></span></div>
<div class="doc-body">

A base offset and relative sequential cursor over a positional sink.

</div>
</article>

# Values

<article class="doc-entry" id="v-outer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">outer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-ByteWriterAt" title="effect/stream/offset.ByteWriterAt">ByteWriterAt</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>)</code><span class="doc-sig-links"><a href="#v-outer" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/offset/source/#L46" title="View source at line 46">Source</a></span></div>
<div class="doc-body">

Recover the latest sink continuation and its original base offset.

</div>
</article>

<article class="doc-entry" id="v-position">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-position" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/offset/source/#L42" title="View source at line 42">Source</a></span></div>
<div class="doc-body">

Current position relative to the base.

</div>
</article>

<article class="doc-entry" id="v-seek-current">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">seek-current</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a></code><span class="doc-sig-links"><a href="#v-seek-current" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/offset/source/#L60" title="View source at line 60">Source</a></span></div>
<div class="doc-body">

Move the cursor by a signed distance. Underflow or overflow returns None.

</div>
</article>

<article class="doc-entry" id="v-seek-start">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">seek-start</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a></code><span class="doc-sig-links"><a href="#v-seek-start" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/offset/source/#L50" title="View source at line 50">Source</a></span></div>
<div class="doc-body">

Set an absolute position within the view.

</div>
</article>

<article class="doc-entry" id="v-stream-write-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-write-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-ByteWriterAt" title="effect/stream/offset.ByteWriterAt">ByteWriterAt</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-ByteWriterAt" title="effect/stream/offset.ByteWriterAt">ByteWriterAt</a>)</code><span class="doc-sig-links"><a href="#v-stream-write-at" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/offset/source/#L24" title="View source at line 24">Source</a></span></div>
<div class="doc-body">

Submit bytes at an absolute offset. Empty writes preserve the sink, and
an invalid reported count returns an error together with the advanced sink.

</div>
</article>

<article class="doc-entry" id="v-stream-writer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code><span class="doc-sig-links"><a href="#v-stream-writer" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/offset/source/#L85" title="View source at line 85">Source</a></span></div>
<div class="doc-body">

Adapt an offset writer to generic streaming and full-write retry operations.

</div>
</article>

<article class="doc-entry" id="v-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a>)</code><span class="doc-sig-links"><a href="#v-write" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/offset/source/#L75" title="View source at line 75">Source</a></span></div>
<div class="doc-body">

Advance the cursor by the accepted count. On an error the cursor stays at
the last confirmed position while the sink continues from its returned state.

</div>
</article>

<article class="doc-entry" id="v-write-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a>)</code><span class="doc-sig-links"><a href="#v-write-at" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/offset/source/#L66" title="View source at line 66">Source</a></span></div>
<div class="doc-body">

Write at a relative offset, preserving the cursor and retaining the advanced sink.

</div>
</article>

<article class="doc-entry" id="v-writer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-ByteWriterAt" title="effect/stream/offset.ByteWriterAt">ByteWriterAt</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-Writer" title="effect/stream/offset.Writer">Writer</a></code><span class="doc-sig-links"><a href="#v-writer" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/offset/source/#L38" title="View source at line 38">Source</a></span></div>
<div class="doc-body">

Start a sequential writer at relative position zero.

</div>
</article>

<article class="doc-entry" id="v-writer-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">writer-at</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-ByteWriterAt" title="effect/stream/offset.ByteWriterAt">ByteWriterAt</a>)) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/offset/#t-ByteWriterAt" title="effect/stream/offset.ByteWriterAt">ByteWriterAt</a></code><span class="doc-sig-links"><a href="#v-writer-at" title="Permalink">#</a><a href="/packages/stdlib/effect/stream/offset/source/#L19" title="View source at line 19">Source</a></span></div>
<div class="doc-body">

Wrap a positional callback reporting the count accepted and the next sink.

</div>
</article>
