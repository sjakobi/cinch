# effect/json

Incremental streaming JSON decoder and encoder over `effect/stream` (`ByteReader r` and `ByteWriter r`), providing incremental `NewDecoder` / `NewEncoder` semantics for concatenated JSON values and NDJSON.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/json</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/json/source/">View source</a><a href="/packages/search/?q=%2Beffect/json">Search module</a><a href="/reference-sources/effect/json.cinch" download="json.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [effect/stream](stream.md), [text/json/value](../text/json/value.md).

<details class="doc-notes"><summary>Module notes</summary>

Incremental streaming JSON decoder and encoder over `Effect.Stream`
(`ByteReader` and `ByteWriter`), providing incremental
`NewDecoder` / `NewEncoder` semantics for concatenated JSON values and NDJSON.

</details>

<details class="doc-synopsis" open><summary>Synopsis (16 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-StreamDecoder">StreamDecoder</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamDecoder</strong></code></li><li><a class="syn-name" href="#t-StreamEncoder">StreamEncoder</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamEncoder</strong></code></li><li><a class="syn-name" href="#t-StreamError">StreamError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamError</strong></code></li><li><a class="syn-name" href="#v-stream-decoder">stream-decoder</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-decoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamDecoder" title="effect/json.StreamDecoder">StreamDecoder</a></code></li><li><a class="syn-name" href="#v-stream-decoder-chunk-size">stream-decoder-chunk-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-decoder-chunk-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamDecoder" title="effect/json.StreamDecoder">StreamDecoder</a></code></li><li><a class="syn-name" href="#v-stream-encode-bytes">stream-encode-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-encode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamEncoder" title="effect/json.StreamEncoder">StreamEncoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamError" title="effect/json.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamEncoder" title="effect/json.StreamEncoder">StreamEncoder</a>)</code></li><li><a class="syn-name" href="#v-stream-encode-document">stream-encode-document</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-encode-document</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamEncoder" title="effect/json.StreamEncoder">StreamEncoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Document" title="text/json/value.Document">Document</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamError" title="effect/json.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamEncoder" title="effect/json.StreamEncoder">StreamEncoder</a>)</code></li><li><a class="syn-name" href="#v-stream-encoder">stream-encoder</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-encoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamEncoder" title="effect/json.StreamEncoder">StreamEncoder</a></code></li><li><a class="syn-name" href="#v-stream-encoder-escape-html">stream-encoder-escape-html</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-encoder-escape-html</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamEncoder" title="effect/json.StreamEncoder">StreamEncoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamEncoder" title="effect/json.StreamEncoder">StreamEncoder</a></code></li><li><a class="syn-name" href="#v-stream-encoder-indent">stream-encoder-indent</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-encoder-indent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamEncoder" title="effect/json.StreamEncoder">StreamEncoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamEncoder" title="effect/json.StreamEncoder">StreamEncoder</a></code></li><li><a class="syn-name" href="#v-stream-encoder-writer">stream-encoder-writer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-encoder-writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamEncoder" title="effect/json.StreamEncoder">StreamEncoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code></li><li><a class="syn-name" href="#v-stream-error-message">stream-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamError" title="effect/json.StreamError">StreamError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-stream-more">stream-more</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-more</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamDecoder" title="effect/json.StreamDecoder">StreamDecoder</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamError" title="effect/json.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamDecoder" title="effect/json.StreamDecoder">StreamDecoder</a>)</code></li><li><a class="syn-name" href="#v-stream-next">stream-next</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-next</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamDecoder" title="effect/json.StreamDecoder">StreamDecoder</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamError" title="effect/json.StreamError">StreamError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Document" title="text/json/value.Document">Document</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamDecoder" title="effect/json.StreamDecoder">StreamDecoder</a>)</code></li><li><a class="syn-name" href="#v-stream-next-bytes">stream-next-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-next-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamDecoder" title="effect/json.StreamDecoder">StreamDecoder</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamError" title="effect/json.StreamError">StreamError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamDecoder" title="effect/json.StreamDecoder">StreamDecoder</a>)</code></li><li><a class="syn-name" href="#v-stream-offset">stream-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamDecoder" title="effect/json.StreamDecoder">StreamDecoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-StreamDecoder">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamDecoder</strong></code><span class="doc-sig-links"><a href="#t-StreamDecoder" title="Permalink">#</a><a href="/packages/stdlib/effect/json/source/#L40" title="View source at line 40">Source</a></span></div>
<div class="doc-body">

Incremental JSON decoder state over a `ByteReader`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-StreamDecoder"><code><strong class="tok-constructor">StreamDecoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamDecoder" title="effect/json.StreamDecoder">StreamDecoder</a></code><div class="doc-child-prose">Source reader, unread buffer, cursor inside buffer, total consumed bytes, chunk size, and EOF flag.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-StreamEncoder">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamEncoder</strong></code><span class="doc-sig-links"><a href="#t-StreamEncoder" title="Permalink">#</a><a href="/packages/stdlib/effect/json/source/#L233" title="View source at line 233">Source</a></span></div>
<div class="doc-body">

Streaming JSON encoder writing newline-delimited JSON values to a `ByteWriter`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-StreamEncoder"><code><strong class="tok-constructor">StreamEncoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamEncoder" title="effect/json.StreamEncoder">StreamEncoder</a></code><div class="doc-child-prose">Underlying writer, optional (prefix, indent) formatting, and HTML-escape flag.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-StreamError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamError</strong></code><span class="doc-sig-links"><a href="#t-StreamError" title="Permalink">#</a><a href="/packages/stdlib/effect/json/source/#L27" title="View source at line 27">Source</a></span></div>
<div class="doc-body">

Streaming JSON error: underlying stream I/O failure or JSON syntax failure.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-StreamIo"><code><strong class="tok-constructor">StreamIo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamError" title="effect/json.StreamError">StreamError</a></code><div class="doc-child-prose">Underlying byte reader or writer failed.</div></li><li id="k-StreamSyntax"><code><strong class="tok-constructor">StreamSyntax</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamError" title="effect/json.StreamError">StreamError</a></code><div class="doc-child-prose">Malformed JSON syntax.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-stream-decoder">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-decoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamDecoder" title="effect/json.StreamDecoder">StreamDecoder</a></code><span class="doc-sig-links"><a href="#v-stream-decoder" title="Permalink">#</a><a href="/packages/stdlib/effect/json/source/#L45" title="View source at line 45">Source</a></span></div>
<div class="doc-body">

Create a streaming JSON decoder with default 4096-byte read chunks.

</div>
</article>

<article class="doc-entry" id="v-stream-decoder-chunk-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-decoder-chunk-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamDecoder" title="effect/json.StreamDecoder">StreamDecoder</a></code><span class="doc-sig-links"><a href="#v-stream-decoder-chunk-size" title="Permalink">#</a><a href="/packages/stdlib/effect/json/source/#L49" title="View source at line 49">Source</a></span></div>
<div class="doc-body">

Create a streaming JSON decoder with an explicit positive chunk size.

</div>
</article>

<article class="doc-entry" id="v-stream-encode-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-encode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamEncoder" title="effect/json.StreamEncoder">StreamEncoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamError" title="effect/json.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamEncoder" title="effect/json.StreamEncoder">StreamEncoder</a>)</code><span class="doc-sig-links"><a href="#v-stream-encode-bytes" title="Permalink">#</a><a href="/packages/stdlib/effect/json/source/#L258" title="View source at line 258">Source</a></span></div>
<div class="doc-body">

Validate, format (compact or indented, with optional HTML escaping), and write one JSON value plus `\n`.

</div>
</article>

<article class="doc-entry" id="v-stream-encode-document">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-encode-document</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamEncoder" title="effect/json.StreamEncoder">StreamEncoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Document" title="text/json/value.Document">Document</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamError" title="effect/json.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamEncoder" title="effect/json.StreamEncoder">StreamEncoder</a>)</code><span class="doc-sig-links"><a href="#v-stream-encode-document" title="Permalink">#</a><a href="/packages/stdlib/effect/json/source/#L272" title="View source at line 272">Source</a></span></div>
<div class="doc-body">

Encode a `JsonDocument` to the underlying `ByteWriter` followed by `\n`.

</div>
</article>

<article class="doc-entry" id="v-stream-encoder">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-encoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamEncoder" title="effect/json.StreamEncoder">StreamEncoder</a></code><span class="doc-sig-links"><a href="#v-stream-encoder" title="Permalink">#</a><a href="/packages/stdlib/effect/json/source/#L238" title="View source at line 238">Source</a></span></div>
<div class="doc-body">

Create a streaming JSON encoder (compact output, HTML-escaping enabled by default).

</div>
</article>

<article class="doc-entry" id="v-stream-encoder-escape-html">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-encoder-escape-html</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamEncoder" title="effect/json.StreamEncoder">StreamEncoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamEncoder" title="effect/json.StreamEncoder">StreamEncoder</a></code><span class="doc-sig-links"><a href="#v-stream-encoder-escape-html" title="Permalink">#</a><a href="/packages/stdlib/effect/json/source/#L249" title="View source at line 249">Source</a></span></div>
<div class="doc-body">

Enable or disable HTML escaping (`<`, `>`, `&`) on a `JsonStreamEncoder`.

</div>
</article>

<article class="doc-entry" id="v-stream-encoder-indent">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-encoder-indent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamEncoder" title="effect/json.StreamEncoder">StreamEncoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamEncoder" title="effect/json.StreamEncoder">StreamEncoder</a></code><span class="doc-sig-links"><a href="#v-stream-encoder-indent" title="Permalink">#</a><a href="/packages/stdlib/effect/json/source/#L242" title="View source at line 242">Source</a></span></div>
<div class="doc-body">

Configure indentation prefix and indent string on a `JsonStreamEncoder`.

</div>
</article>

<article class="doc-entry" id="v-stream-encoder-writer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-encoder-writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamEncoder" title="effect/json.StreamEncoder">StreamEncoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code><span class="doc-sig-links"><a href="#v-stream-encoder-writer" title="Permalink">#</a><a href="/packages/stdlib/effect/json/source/#L254" title="View source at line 254">Source</a></span></div>
<div class="doc-body">

Recover the underlying `ByteWriter` from a `JsonStreamEncoder`.

</div>
</article>

<article class="doc-entry" id="v-stream-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamError" title="effect/json.StreamError">StreamError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-stream-error-message" title="Permalink">#</a><a href="/packages/stdlib/effect/json/source/#L34" title="View source at line 34">Source</a></span></div>
<div class="doc-body">

Render a streaming JSON error as text.

</div>
</article>

<article class="doc-entry" id="v-stream-more">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-more</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamDecoder" title="effect/json.StreamDecoder">StreamDecoder</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamError" title="effect/json.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamDecoder" title="effect/json.StreamDecoder">StreamDecoder</a>)</code><span class="doc-sig-links"><a href="#v-stream-more" title="Permalink">#</a><a href="/packages/stdlib/effect/json/source/#L116" title="View source at line 116">Source</a></span></div>
<div class="doc-body">

Check whether another non-whitespace byte remains in the stream (top-level stream lookahead).

</div>
</article>

<article class="doc-entry" id="v-stream-next">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-next</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamDecoder" title="effect/json.StreamDecoder">StreamDecoder</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamError" title="effect/json.StreamError">StreamError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Document" title="text/json/value.Document">Document</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamDecoder" title="effect/json.StreamDecoder">StreamDecoder</a>)</code><span class="doc-sig-links"><a href="#v-stream-next" title="Permalink">#</a><a href="/packages/stdlib/effect/json/source/#L224" title="View source at line 224">Source</a></span></div>
<div class="doc-body">

Decode the next top-level JSON value as a validated `JsonDocument` (`None` at clean EOF).

</div>
</article>

<article class="doc-entry" id="v-stream-next-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-next-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamDecoder" title="effect/json.StreamDecoder">StreamDecoder</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamError" title="effect/json.StreamError">StreamError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamDecoder" title="effect/json.StreamDecoder">StreamDecoder</a>)</code><span class="doc-sig-links"><a href="#v-stream-next-bytes" title="Permalink">#</a><a href="/packages/stdlib/effect/json/source/#L192" title="View source at line 192">Source</a></span></div>
<div class="doc-body">

Read the raw bytes of the next top-level JSON value from the stream (`None` at clean EOF).

</div>
</article>

<article class="doc-entry" id="v-stream-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/json/#t-StreamDecoder" title="effect/json.StreamDecoder">StreamDecoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-stream-offset" title="Permalink">#</a><a href="/packages/stdlib/effect/json/source/#L55" title="View source at line 55">Source</a></span></div>
<div class="doc-body">

Total byte offset consumed from the underlying stream so far.

</div>
</article>
