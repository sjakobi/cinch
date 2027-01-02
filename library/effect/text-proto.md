# effect/text-proto

Streaming text-protocol reader, writer, and connection over `effect/stream` and `effect/net` (text-protocol `Reader`, `Writer`, and `Conn`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/text-proto</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/text-proto/source/">View source</a><a href="/packages/search/?q=%2Beffect/text-proto">Search module</a><a href="/reference-sources/effect/text-proto.cinch" download="text-proto.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes-builder](../data/bytes-builder.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [effect/net](net.md), [effect/stream](stream.md), [text/show](../text/show.md), [text/text-proto](../text/text-proto.md).

<details class="doc-notes"><summary>Module notes</summary>

Streaming text-protocol reader, writer, and connection over `Effect.Stream`
and `Effect.Net` (text-protocol `Reader`, `Writer`, and `Conn`).

</details>

<details class="doc-synopsis"><summary>Synopsis (22 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Conn">Conn</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Conn</strong></code></li><li><a class="syn-name" href="#t-Reader">Reader</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Reader</strong></code></li><li><a class="syn-name" href="#t-StreamError">StreamError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamError</strong></code></li><li><a class="syn-name" href="#t-Writer">Writer</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Writer</strong></code></li><li><a class="syn-name" href="#v-tp-conn-close">tp-conn-close</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tp-conn-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Conn" title="effect/text-proto.Conn">Conn</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-tp-conn-cmd">tp-conn-cmd</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tp-conn-cmd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Conn" title="effect/text-proto.Conn">Conn</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Conn" title="effect/text-proto.Conn">Conn</a>)</code></li><li><a class="syn-name" href="#v-tp-conn-from-socket">tp-conn-from-socket</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tp-conn-from-socket</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/net/#t-Socket" title="effect/net.Socket">Socket</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Conn" title="effect/text-proto.Conn">Conn</a></code></li><li><a class="syn-name" href="#v-tp-conn-reader">tp-conn-reader</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tp-conn-reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Conn" title="effect/text-proto.Conn">Conn</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a></code></li><li><a class="syn-name" href="#v-tp-conn-writer">tp-conn-writer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tp-conn-writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Conn" title="effect/text-proto.Conn">Conn</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Writer" title="effect/text-proto.Writer">Writer</a></code></li><li><a class="syn-name" href="#v-tp-dial">tp-dial</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tp-dial</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Conn" title="effect/text-proto.Conn">Conn</a></code></li><li><a class="syn-name" href="#v-tp-read-code-line">tp-read-code-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tp-read-code-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a>)</code></li><li><a class="syn-name" href="#v-tp-read-continued-line">tp-read-continued-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tp-read-continued-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a>)</code></li><li><a class="syn-name" href="#v-tp-read-dot-bytes">tp-read-dot-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tp-read-dot-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a>)</code></li><li><a class="syn-name" href="#v-tp-read-line">tp-read-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tp-read-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a>)</code></li><li><a class="syn-name" href="#v-tp-read-mime-header">tp-read-mime-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tp-read-mime-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a>)</code></li><li><a class="syn-name" href="#v-tp-read-response">tp-read-response</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tp-read-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a>)</code></li><li><a class="syn-name" href="#v-tp-reader">tp-reader</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tp-reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a></code></li><li><a class="syn-name" href="#v-tp-stream-error-message">tp-stream-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tp-stream-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-tp-write-dot-bytes">tp-write-dot-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tp-write-dot-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Writer" title="effect/text-proto.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Writer" title="effect/text-proto.Writer">Writer</a>)</code></li><li><a class="syn-name" href="#v-tp-write-line">tp-write-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tp-write-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Writer" title="effect/text-proto.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Writer" title="effect/text-proto.Writer">Writer</a>)</code></li><li><a class="syn-name" href="#v-tp-writer">tp-writer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tp-writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Writer" title="effect/text-proto.Writer">Writer</a></code></li><li><a class="syn-name" href="#v-tp-writer-sink">tp-writer-sink</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tp-writer-sink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Writer" title="effect/text-proto.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Conn">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Conn</strong></code><span class="doc-sig-links"><a href="#t-Conn" title="Permalink">#</a><a href="/packages/stdlib/effect/text-proto/source/#L279" title="View source at line 279">Source</a></span></div>
<div class="doc-body">

A text-protocol client connection combining a `Socket`, `TextProtoReader`, and `TextProtoWriter`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Conn"><code><strong class="tok-constructor">Conn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/net/#t-Socket" title="effect/net.Socket">Socket</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Writer" title="effect/text-proto.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Conn" title="effect/text-proto.Conn">Conn</a></code><div class="doc-child-prose">Live socket, buffered reader, and writer.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Reader">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Reader</strong></code><span class="doc-sig-links"><a href="#t-Reader" title="Permalink">#</a><a href="/packages/stdlib/effect/text-proto/source/#L50" title="View source at line 50">Source</a></span></div>
<div class="doc-body">

Incremental text-protocol reader over `Effect.Stream.ByteReader`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Reader"><code><strong class="tok-constructor">Reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a></code><div class="doc-child-prose">Source reader, unread buffer, cursor inside buffer, and EOF flag.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-StreamError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamError</strong></code><span class="doc-sig-links"><a href="#t-StreamError" title="Permalink">#</a><a href="/packages/stdlib/effect/text-proto/source/#L34" title="View source at line 34">Source</a></span></div>
<div class="doc-body">

Errors produced by streaming text-protocol operations.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-StreamIo"><code><strong class="tok-constructor">StreamIo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a></code><div class="doc-child-prose">Underlying byte stream I/O failure.</div></li><li id="k-NetError"><code><strong class="tok-constructor">NetError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/net/#t-Error" title="effect/net.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a></code><div class="doc-child-prose">Underlying network socket error.</div></li><li id="k-ProtocolError"><code><strong class="tok-constructor">ProtocolError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-Error" title="text/text-proto.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a></code><div class="doc-child-prose">Protocol framing or response code mismatch.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Writer">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Writer</strong></code><span class="doc-sig-links"><a href="#t-Writer" title="Permalink">#</a><a href="/packages/stdlib/effect/text-proto/source/#L249" title="View source at line 249">Source</a></span></div>
<div class="doc-body">

Text-protocol writer over `Effect.Stream.ByteWriter`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Writer"><code><strong class="tok-constructor">Writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Writer" title="effect/text-proto.Writer">Writer</a></code><div class="doc-child-prose">Underlying byte sink.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-tp-conn-close">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tp-conn-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Conn" title="effect/text-proto.Conn">Conn</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-tp-conn-close" title="Permalink">#</a><a href="/packages/stdlib/effect/text-proto/source/#L338" title="View source at line 338">Source</a></span></div>
<div class="doc-body">

Close the underlying socket of a `TextProtoConn`.

</div>
</article>

<article class="doc-entry" id="v-tp-conn-cmd">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tp-conn-cmd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Conn" title="effect/text-proto.Conn">Conn</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Conn" title="effect/text-proto.Conn">Conn</a>)</code><span class="doc-sig-links"><a href="#v-tp-conn-cmd" title="Permalink">#</a><a href="/packages/stdlib/effect/text-proto/source/#L328" title="View source at line 328">Source</a></span></div>
<div class="doc-body">

Send a command line and read a response expecting `expect-code` (0 accepts any code).

</div>
</article>

<article class="doc-entry" id="v-tp-conn-from-socket">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tp-conn-from-socket</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/net/#t-Socket" title="effect/net.Socket">Socket</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Conn" title="effect/text-proto.Conn">Conn</a></code><span class="doc-sig-links"><a href="#v-tp-conn-from-socket" title="Permalink">#</a><a href="/packages/stdlib/effect/text-proto/source/#L310" title="View source at line 310">Source</a></span></div>
<div class="doc-body">

Wrap an already-connected `Effect.Net.Socket` in a `TextProtoConn`.

</div>
</article>

<article class="doc-entry" id="v-tp-conn-reader">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tp-conn-reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Conn" title="effect/text-proto.Conn">Conn</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a></code><span class="doc-sig-links"><a href="#v-tp-conn-reader" title="Permalink">#</a><a href="/packages/stdlib/effect/text-proto/source/#L320" title="View source at line 320">Source</a></span></div>
<div class="doc-body">

Access the connection's `TextProtoReader`.

</div>
</article>

<article class="doc-entry" id="v-tp-conn-writer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tp-conn-writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Conn" title="effect/text-proto.Conn">Conn</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Writer" title="effect/text-proto.Writer">Writer</a></code><span class="doc-sig-links"><a href="#v-tp-conn-writer" title="Permalink">#</a><a href="/packages/stdlib/effect/text-proto/source/#L324" title="View source at line 324">Source</a></span></div>
<div class="doc-body">

Access the connection's `TextProtoWriter`.

</div>
</article>

<article class="doc-entry" id="v-tp-dial">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tp-dial</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Conn" title="effect/text-proto.Conn">Conn</a></code><span class="doc-sig-links"><a href="#v-tp-dial" title="Permalink">#</a><a href="/packages/stdlib/effect/text-proto/source/#L314" title="View source at line 314">Source</a></span></div>
<div class="doc-body">

Connect over TCP to `(host, port)` and return a `TextProtoConn`.

</div>
</article>

<article class="doc-entry" id="v-tp-read-code-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tp-read-code-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a>)</code><span class="doc-sig-links"><a href="#v-tp-read-code-line" title="Permalink">#</a><a href="/packages/stdlib/effect/text-proto/source/#L196" title="View source at line 196">Source</a></span></div>
<div class="doc-body">

Parse a single-line status response `NNN message` checking `expect-code` (0 accepts any 3-digit code).

</div>
</article>

<article class="doc-entry" id="v-tp-read-continued-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tp-read-continued-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a>)</code><span class="doc-sig-links"><a href="#v-tp-read-continued-line" title="Permalink">#</a><a href="/packages/stdlib/effect/text-proto/source/#L128" title="View source at line 128">Source</a></span></div>
<div class="doc-body">

Read a possibly folded (continuation-indented) line matching `textproto.Reader.ReadContinuedLine`.

</div>
</article>

<article class="doc-entry" id="v-tp-read-dot-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tp-read-dot-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a>)</code><span class="doc-sig-links"><a href="#v-tp-read-dot-bytes" title="Permalink">#</a><a href="/packages/stdlib/effect/text-proto/source/#L228" title="View source at line 228">Source</a></span></div>
<div class="doc-body">

Read a dot-encoded block terminated by a line containing only `.`, unstuffing leading `..`.

</div>
</article>

<article class="doc-entry" id="v-tp-read-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tp-read-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a>)</code><span class="doc-sig-links"><a href="#v-tp-read-line" title="Permalink">#</a><a href="/packages/stdlib/effect/text-proto/source/#L92" title="View source at line 92">Source</a></span></div>
<div class="doc-body">

Read a single `\r\n`- or `\n`-terminated line (stripping the line ending).

</div>
</article>

<article class="doc-entry" id="v-tp-read-mime-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tp-read-mime-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a>)</code><span class="doc-sig-links"><a href="#v-tp-read-mime-header" title="Permalink">#</a><a href="/packages/stdlib/effect/text-proto/source/#L176" title="View source at line 176">Source</a></span></div>
<div class="doc-body">

Read a MIME header block terminated by an empty line.

</div>
</article>

<article class="doc-entry" id="v-tp-read-response">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tp-read-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a>)</code><span class="doc-sig-links"><a href="#v-tp-read-response" title="Permalink">#</a><a href="/packages/stdlib/effect/text-proto/source/#L206" title="View source at line 206">Source</a></span></div>
<div class="doc-body">

Read a single- or multi-line response (`NNN-...\r\nNNN ...`) checking `expect-code` (0 accepts any).

</div>
</article>

<article class="doc-entry" id="v-tp-reader">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tp-reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Reader" title="effect/text-proto.Reader">Reader</a></code><span class="doc-sig-links"><a href="#v-tp-reader" title="Permalink">#</a><a href="/packages/stdlib/effect/text-proto/source/#L55" title="View source at line 55">Source</a></span></div>
<div class="doc-body">

Create a `TextProtoReader` wrapping `reader`.

</div>
</article>

<article class="doc-entry" id="v-tp-stream-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tp-stream-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-tp-stream-error-message" title="Permalink">#</a><a href="/packages/stdlib/effect/text-proto/source/#L43" title="View source at line 43">Source</a></span></div>
<div class="doc-body">

Render a streaming text-protocol error as text.

</div>
</article>

<article class="doc-entry" id="v-tp-write-dot-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tp-write-dot-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Writer" title="effect/text-proto.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Writer" title="effect/text-proto.Writer">Writer</a>)</code><span class="doc-sig-links"><a href="#v-tp-write-dot-bytes" title="Permalink">#</a><a href="/packages/stdlib/effect/text-proto/source/#L271" title="View source at line 271">Source</a></span></div>
<div class="doc-body">

Dot-encode `body` (byte-stuffing leading dots and appending `.\r\n`) and write it to the stream.

</div>
</article>

<article class="doc-entry" id="v-tp-write-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tp-write-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Writer" title="effect/text-proto.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-StreamError" title="effect/text-proto.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Writer" title="effect/text-proto.Writer">Writer</a>)</code><span class="doc-sig-links"><a href="#v-tp-write-line" title="Permalink">#</a><a href="/packages/stdlib/effect/text-proto/source/#L262" title="View source at line 262">Source</a></span></div>
<div class="doc-body">

Write a single line followed by `\r\n`.

</div>
</article>

<article class="doc-entry" id="v-tp-writer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tp-writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Writer" title="effect/text-proto.Writer">Writer</a></code><span class="doc-sig-links"><a href="#v-tp-writer" title="Permalink">#</a><a href="/packages/stdlib/effect/text-proto/source/#L254" title="View source at line 254">Source</a></span></div>
<div class="doc-body">

Create a `TextProtoWriter` wrapping `writer`.

</div>
</article>

<article class="doc-entry" id="v-tp-writer-sink">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tp-writer-sink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/text-proto/#t-Writer" title="effect/text-proto.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code><span class="doc-sig-links"><a href="#v-tp-writer-sink" title="Permalink">#</a><a href="/packages/stdlib/effect/text-proto/source/#L258" title="View source at line 258">Source</a></span></div>
<div class="doc-body">

Recover the underlying `ByteWriter` from a `TextProtoWriter`.

</div>
</article>
