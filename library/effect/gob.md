# effect/gob

Streaming Go gob encoders and decoders over effect/stream preserving type IDs across multi-message streams.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/gob</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/gob/source/">View source</a><a href="/packages/search/?q=%2Beffect/gob">Search module</a><a href="/reference-sources/effect/gob.cinch" download="gob.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [effect/stream](stream.md), [text/gob](../text/gob.md), [text/show](../text/show.md).

<details class="doc-notes"><summary>Module notes</summary>

Streaming gob binary encoders and decoders over Effect.Stream byte handles.
Encoders and decoders preserve transmitted user type IDs across multiple
messages so repeated struct, slice, array and map descriptors are sent once.
Every operation returns the advanced handle on both success and failure.
Clean EOF between messages yields GobStreamEndOfInput; EOF after a type
definition or mid-frame yields a truncation format error. Borrowed streams
are never closed or flushed.

</details>

<details class="doc-synopsis" open><summary>Synopsis (14 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Decoder">Decoder</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Decoder</strong></code></li><li><a class="syn-name" href="#t-Encoder">Encoder</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Encoder</strong></code></li><li><a class="syn-name" href="#t-StreamError">StreamError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamError</strong></code></li><li><a class="syn-name" href="#v-stream-decode">stream-decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Decoder" title="effect/gob.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-StreamError" title="effect/gob.StreamError">StreamError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Decoder" title="effect/gob.Decoder">Decoder</a>)</code></li><li><a class="syn-name" href="#v-stream-decode-all">stream-decode-all</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-decode-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Decoder" title="effect/gob.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-StreamError" title="effect/gob.StreamError">StreamError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>)), <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Decoder" title="effect/gob.Decoder">Decoder</a>)</code></li><li><a class="syn-name" href="#v-stream-decoder">stream-decoder</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-decoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Decoder" title="effect/gob.Decoder">Decoder</a></code></li><li><a class="syn-name" href="#v-stream-decoder-source">stream-decoder-source</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-decoder-source</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Decoder" title="effect/gob.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code></li><li><a class="syn-name" href="#v-stream-decoder-state">stream-decoder-state</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-decoder-state</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Decoder" title="effect/gob.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-DecoderState" title="text/gob.DecoderState">DecoderState</a></code></li><li><a class="syn-name" href="#v-stream-encode">stream-encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Encoder" title="effect/gob.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-StreamError" title="effect/gob.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Encoder" title="effect/gob.Encoder">Encoder</a>)</code></li><li><a class="syn-name" href="#v-stream-encode-all">stream-encode-all</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-encode-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Encoder" title="effect/gob.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-StreamError" title="effect/gob.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Encoder" title="effect/gob.Encoder">Encoder</a>)</code></li><li><a class="syn-name" href="#v-stream-encoder">stream-encoder</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-encoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Encoder" title="effect/gob.Encoder">Encoder</a></code></li><li><a class="syn-name" href="#v-stream-encoder-sink">stream-encoder-sink</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-encoder-sink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Encoder" title="effect/gob.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code></li><li><a class="syn-name" href="#v-stream-encoder-state">stream-encoder-state</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-encoder-state</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Encoder" title="effect/gob.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-EncoderState" title="text/gob.EncoderState">EncoderState</a></code></li><li><a class="syn-name" href="#v-stream-error-message">stream-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-StreamError" title="effect/gob.StreamError">StreamError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Decoder">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Decoder</strong></code><span class="doc-sig-links"><a href="#t-Decoder" title="Permalink">#</a><a href="/packages/stdlib/effect/gob/source/#L62" title="View source at line 62">Source</a></span></div>
<div class="doc-body">

Immutable streaming gob decoder pairing a ByteReader with persistent wire-type state.

</div>
</article>

<article class="doc-entry" id="t-Encoder">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Encoder</strong></code><span class="doc-sig-links"><a href="#t-Encoder" title="Permalink">#</a><a href="/packages/stdlib/effect/gob/source/#L57" title="View source at line 57">Source</a></span></div>
<div class="doc-body">

Immutable streaming gob encoder pairing a ByteWriter with persistent type-ID state.

</div>
</article>

<article class="doc-entry" id="t-StreamError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamError</strong></code><span class="doc-sig-links"><a href="#t-StreamError" title="Permalink">#</a><a href="/packages/stdlib/effect/gob/source/#L36" title="View source at line 36">Source</a></span></div>
<div class="doc-body">

Named errors produced by streaming gob encoders and decoders.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-StreamEndOfInput"><code><strong class="tok-constructor">StreamEndOfInput</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-StreamError" title="effect/gob.StreamError">StreamError</a></code><div class="doc-child-prose">Clean end of input before starting the next gob value message.</div></li><li id="k-StreamInputFailure"><code><strong class="tok-constructor">StreamInputFailure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-StreamError" title="effect/gob.StreamError">StreamError</a></code><div class="doc-child-prose">Underlying byte reader failure with the count of bytes read in the current frame.</div></li><li id="k-StreamOutputFailure"><code><strong class="tok-constructor">StreamOutputFailure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-StreamError" title="effect/gob.StreamError">StreamError</a></code><div class="doc-child-prose">Underlying byte writer failure with the count of bytes written in the current frame.</div></li><li id="k-StreamFormatFailure"><code><strong class="tok-constructor">StreamFormatFailure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-StreamError" title="effect/gob.StreamError">StreamError</a></code><div class="doc-child-prose">Wire-format, truncation, overflow, depth or type-mismatch failure from Text.Gob.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-stream-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Decoder" title="effect/gob.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-StreamError" title="effect/gob.StreamError">StreamError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Decoder" title="effect/gob.Decoder">Decoder</a>)</code><span class="doc-sig-links"><a href="#v-stream-decode" title="Permalink">#</a><a href="/packages/stdlib/effect/gob/source/#L245" title="View source at line 245">Source</a></span></div>
<div class="doc-body">

Decode the next value from the gob stream, updating persistent wire-type state.
Returns GobStreamEndOfInput at clean EOF before the next message.

</div>
</article>

<article class="doc-entry" id="v-stream-decode-all">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-decode-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Decoder" title="effect/gob.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-StreamError" title="effect/gob.StreamError">StreamError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>)), <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Decoder" title="effect/gob.Decoder">Decoder</a>)</code><span class="doc-sig-links"><a href="#v-stream-decode-all" title="Permalink">#</a><a href="/packages/stdlib/effect/gob/source/#L259" title="View source at line 259">Source</a></span></div>
<div class="doc-body">

Decode all remaining values from the gob stream until clean EOF.

</div>
</article>

<article class="doc-entry" id="v-stream-decoder">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-decoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Decoder" title="effect/gob.Decoder">Decoder</a></code><span class="doc-sig-links"><a href="#v-stream-decoder" title="Permalink">#</a><a href="/packages/stdlib/effect/gob/source/#L81" title="View source at line 81">Source</a></span></div>
<div class="doc-body">

Create a new streaming gob decoder over the given ByteReader.

</div>
</article>

<article class="doc-entry" id="v-stream-decoder-source">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-decoder-source</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Decoder" title="effect/gob.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code><span class="doc-sig-links"><a href="#v-stream-decoder-source" title="Permalink">#</a><a href="/packages/stdlib/effect/gob/source/#L85" title="View source at line 85">Source</a></span></div>
<div class="doc-body">

Extract the underlying advanced ByteReader from a streaming gob decoder.

</div>
</article>

<article class="doc-entry" id="v-stream-decoder-state">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-decoder-state</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Decoder" title="effect/gob.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-DecoderState" title="text/gob.DecoderState">DecoderState</a></code><span class="doc-sig-links"><a href="#v-stream-decoder-state" title="Permalink">#</a><a href="/packages/stdlib/effect/gob/source/#L90" title="View source at line 90">Source</a></span></div>
<div class="doc-body">

Extract the persistent GobDecoderState from a streaming gob decoder.

</div>
</article>

<article class="doc-entry" id="v-stream-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Encoder" title="effect/gob.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-StreamError" title="effect/gob.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Encoder" title="effect/gob.Encoder">Encoder</a>)</code><span class="doc-sig-links"><a href="#v-stream-encode" title="Permalink">#</a><a href="/packages/stdlib/effect/gob/source/#L145" title="View source at line 145">Source</a></span></div>
<div class="doc-body">

Encode one typed value onto the stream, reusing previously transmitted type IDs.
Type-mismatch errors fail before touching the sink or advancing encoder state.

</div>
</article>

<article class="doc-entry" id="v-stream-encode-all">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-encode-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Encoder" title="effect/gob.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-StreamError" title="effect/gob.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Encoder" title="effect/gob.Encoder">Encoder</a>)</code><span class="doc-sig-links"><a href="#v-stream-encode-all" title="Permalink">#</a><a href="/packages/stdlib/effect/gob/source/#L164" title="View source at line 164">Source</a></span></div>
<div class="doc-body">

Encode every (GobType, GobValue) pair onto the stream, reusing transmitted type IDs.

</div>
</article>

<article class="doc-entry" id="v-stream-encoder">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-encoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Encoder" title="effect/gob.Encoder">Encoder</a></code><span class="doc-sig-links"><a href="#v-stream-encoder" title="Permalink">#</a><a href="/packages/stdlib/effect/gob/source/#L67" title="View source at line 67">Source</a></span></div>
<div class="doc-body">

Create a new streaming gob encoder over the given ByteWriter.

</div>
</article>

<article class="doc-entry" id="v-stream-encoder-sink">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-encoder-sink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Encoder" title="effect/gob.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code><span class="doc-sig-links"><a href="#v-stream-encoder-sink" title="Permalink">#</a><a href="/packages/stdlib/effect/gob/source/#L71" title="View source at line 71">Source</a></span></div>
<div class="doc-body">

Extract the underlying advanced ByteWriter from a streaming gob encoder.

</div>
</article>

<article class="doc-entry" id="v-stream-encoder-state">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-encoder-state</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-Encoder" title="effect/gob.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-EncoderState" title="text/gob.EncoderState">EncoderState</a></code><span class="doc-sig-links"><a href="#v-stream-encoder-state" title="Permalink">#</a><a href="/packages/stdlib/effect/gob/source/#L76" title="View source at line 76">Source</a></span></div>
<div class="doc-body">

Extract the persistent GobEncoderState from a streaming gob encoder.

</div>
</article>

<article class="doc-entry" id="v-stream-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/gob/#t-StreamError" title="effect/gob.StreamError">StreamError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-stream-error-message" title="Permalink">#</a><a href="/packages/stdlib/effect/gob/source/#L47" title="View source at line 47">Source</a></span></div>
<div class="doc-body">

Render a human-readable diagnostic message for a GobStreamError.

</div>
</article>
