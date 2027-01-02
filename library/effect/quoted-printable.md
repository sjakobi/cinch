# effect/quoted-printable

Incremental quoted-printable readers and writers with explicit binary policy, partial progress and sticky errors.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/quoted-printable</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/quoted-printable/source/">View source</a><a href="/packages/search/?q=%2Beffect/quoted-printable">Search module</a><a href="/reference-sources/effect/quoted-printable.cinch" download="quoted-printable.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bytes](../data/bytes.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [effect/stream](stream.md), [text/quoted-printable](../text/quoted-printable.md).

<details class="doc-notes"><summary>Module notes</summary>

Quoted-printable stream continuations with explicit input and error progress.
Writers retain an immutable partial line and return the advanced borrowed sink.
Readers preserve decoded bytes returned alongside a terminal status. The generic
ByteReader bridge drains those bytes before reporting the error. Zero reads and
empty byte writes follow Effect.Stream's inert-operation contract.

</details>

<details class="doc-synopsis" open><summary>Synopsis (13 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-ReadStatus">ReadStatus</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ReadStatus</strong></code></li><li><a class="syn-name" href="#t-Reader">Reader</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Reader</strong></code></li><li><a class="syn-name" href="#t-Writer">Writer</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Writer</strong></code></li><li><a class="syn-name" href="#v-finish">finish</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Writer" title="effect/quoted-printable.Writer">Writer</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a>)</code></li><li><a class="syn-name" href="#v-read">read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Reader" title="effect/quoted-printable.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-ReadStatus" title="effect/quoted-printable.ReadStatus">ReadStatus</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Reader" title="effect/quoted-printable.Reader">Reader</a>)</code></li><li><a class="syn-name" href="#v-reader">reader</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Reader" title="effect/quoted-printable.Reader">Reader</a></code></li><li><a class="syn-name" href="#v-reader-as-stream">reader-as-stream</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reader-as-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Reader" title="effect/quoted-printable.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code></li><li><a class="syn-name" href="#v-reader-source">reader-source</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reader-source</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Reader" title="effect/quoted-printable.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code></li><li><a class="syn-name" href="#v-write">write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Writer" title="effect/quoted-printable.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Writer" title="effect/quoted-printable.Writer">Writer</a>)</code></li><li><a class="syn-name" href="#v-writer">writer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Mode" title="text/quoted-printable.Mode">Mode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Writer" title="effect/quoted-printable.Writer">Writer</a></code></li><li><a class="syn-name" href="#v-writer-mode">writer-mode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">writer-mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Mode" title="text/quoted-printable.Mode">Mode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Writer" title="effect/quoted-printable.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Writer" title="effect/quoted-printable.Writer">Writer</a></code></li><li><a class="syn-name" href="#v-writer-policy">writer-policy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">writer-policy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Writer" title="effect/quoted-printable.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Mode" title="text/quoted-printable.Mode">Mode</a></code></li><li><a class="syn-name" href="#v-writer-sink">writer-sink</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">writer-sink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Writer" title="effect/quoted-printable.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-ReadStatus">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ReadStatus</strong></code><span class="doc-sig-links"><a href="#t-ReadStatus" title="Permalink">#</a><a href="/packages/stdlib/effect/quoted-printable/source/#L93" title="View source at line 93">Source</a></span></div>
<div class="doc-body">

Status returned alongside decoded bytes, so a partial read never loses its prefix.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Ready"><code><strong class="tok-constructor">Ready</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-ReadStatus" title="effect/quoted-printable.ReadStatus">ReadStatus</a></code><div class="doc-child-prose">The requested count was satisfied; a zero request is also ready and inert.</div></li><li id="k-Eof"><code><strong class="tok-constructor">Eof</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-ReadStatus" title="effect/quoted-printable.ReadStatus">ReadStatus</a></code><div class="doc-child-prose">Genuine EOF was reached before the requested count was filled.</div></li><li id="k-ReadFailure"><code><strong class="tok-constructor">ReadFailure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-ReadStatus" title="effect/quoted-printable.ReadStatus">ReadStatus</a></code><div class="doc-child-prose">A codec or source failure follows the bytes returned in this same read.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Reader">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Reader</strong></code><span class="doc-sig-links"><a href="#t-Reader" title="Permalink">#</a><a href="/packages/stdlib/effect/quoted-printable/source/#L103" title="View source at line 103">Source</a></span></div>
<div class="doc-body">

Explicit decoder continuation owning its line state and decoded surplus.
Always continue with the returned handle; descriptor sources share their OS cursor.

</div>
</article>

<article class="doc-entry" id="t-Writer">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Writer</strong></code><span class="doc-sig-links"><a href="#t-Writer" title="Permalink">#</a><a href="/packages/stdlib/effect/quoted-printable/source/#L27" title="View source at line 27">Source</a></span></div>
<div class="doc-body">

An explicitly advanced encoder and its borrowed output sink.

</div>
</article>

# Values

<article class="doc-entry" id="v-finish">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Writer" title="effect/quoted-printable.Writer">Writer</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a>)</code><span class="doc-sig-links"><a href="#v-finish" title="Permalink">#</a><a href="/packages/stdlib/effect/quoted-printable/source/#L84" title="View source at line 84">Source</a></span></div>
<div class="doc-body">

Quote the final trailing whitespace, flush retained bytes and return the
advanced sink on either outcome. The borrowed sink is never closed. Use the
returned sink for later unencoded data; the encoder handle is now complete.

</div>
</article>

<article class="doc-entry" id="v-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Reader" title="effect/quoted-printable.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-ReadStatus" title="effect/quoted-printable.ReadStatus">ReadStatus</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Reader" title="effect/quoted-printable.Reader">Reader</a>)</code><span class="doc-sig-links"><a href="#v-read" title="Permalink">#</a><a href="/packages/stdlib/effect/quoted-printable/source/#L169" title="View source at line 169">Source</a></span></div>
<div class="doc-body">

Read up to the request while preserving a simultaneous partial prefix and
terminal status. EOF and failures remain sticky; zero reads are always inert.

</div>
</article>

<article class="doc-entry" id="v-reader">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Reader" title="effect/quoted-printable.Reader">Reader</a></code><span class="doc-sig-links"><a href="#v-reader" title="Permalink">#</a><a href="/packages/stdlib/effect/quoted-printable/source/#L108" title="View source at line 108">Source</a></span></div>
<div class="doc-body">

Begin decoding an independently owned continuation over a borrowed source.

</div>
</article>

<article class="doc-entry" id="v-reader-as-stream">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reader-as-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Reader" title="effect/quoted-printable.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code><span class="doc-sig-links"><a href="#v-reader-as-stream" title="Permalink">#</a><a href="/packages/stdlib/effect/quoted-printable/source/#L225" title="View source at line 225">Source</a></span></div>
<div class="doc-body">

Adapt explicit read statuses to the generic byte-reader protocol. A
partial prefix is returned first; its error is retained for the next read.
Neither returned chunks nor later calls can mutate codec continuation state.

</div>
</article>

<article class="doc-entry" id="v-reader-source">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reader-source</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Reader" title="effect/quoted-printable.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code><span class="doc-sig-links"><a href="#v-reader-source" title="Permalink">#</a><a href="/packages/stdlib/effect/quoted-printable/source/#L112" title="View source at line 112">Source</a></span></div>
<div class="doc-body">

Observe the source after its exact buffered read-ahead, even after failure.

</div>
</article>

<article class="doc-entry" id="v-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Writer" title="effect/quoted-printable.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Writer" title="effect/quoted-printable.Writer">Writer</a>)</code><span class="doc-sig-links"><a href="#v-write" title="Permalink">#</a><a href="/packages/stdlib/effect/quoted-printable/source/#L70" title="View source at line 70">Source</a></span></div>
<div class="doc-body">

Accept one input buffer and return its reportable input count. On failure
the error carries that count and the advanced handle retains the exact sink
prefix. Printable batches count only after their entire batch succeeds.
Short underlying writes are retried; failures are sticky and never replayed.
An empty input succeeds with zero and leaves even a failed handle untouched.

</div>
</article>

<article class="doc-entry" id="v-writer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Mode" title="text/quoted-printable.Mode">Mode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Writer" title="effect/quoted-printable.Writer">Writer</a></code><span class="doc-sig-links"><a href="#v-writer" title="Permalink">#</a><a href="/packages/stdlib/effect/quoted-printable/source/#L34" title="View source at line 34">Source</a></span></div>
<div class="doc-body">

Begin writing with an explicit text or binary newline policy.

</div>
</article>

<article class="doc-entry" id="v-writer-mode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">writer-mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Mode" title="text/quoted-printable.Mode">Mode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Writer" title="effect/quoted-printable.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Writer" title="effect/quoted-printable.Writer">Writer</a></code><span class="doc-sig-links"><a href="#v-writer-mode" title="Permalink">#</a><a href="/packages/stdlib/effect/quoted-printable/source/#L38" title="View source at line 38">Source</a></span></div>
<div class="doc-body">

Change the mode for subsequent input without flushing the retained line.

</div>
</article>

<article class="doc-entry" id="v-writer-policy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">writer-policy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Writer" title="effect/quoted-printable.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Mode" title="text/quoted-printable.Mode">Mode</a></code><span class="doc-sig-links"><a href="#v-writer-policy" title="Permalink">#</a><a href="/packages/stdlib/effect/quoted-printable/source/#L50" title="View source at line 50">Source</a></span></div>
<div class="doc-body">

Observe the current policy, including after failure or a later policy update.

</div>
</article>

<article class="doc-entry" id="v-writer-sink">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">writer-sink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/quoted-printable/#t-Writer" title="effect/quoted-printable.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code><span class="doc-sig-links"><a href="#v-writer-sink" title="Permalink">#</a><a href="/packages/stdlib/effect/quoted-printable/source/#L44" title="View source at line 44">Source</a></span></div>
<div class="doc-body">

Observe the advanced borrowed sink, including after a failed write.

</div>
</article>
