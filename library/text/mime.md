# text/mime

Byte-preserving media types, encoded words, immutable parameter maps and explicit extension registries.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/mime</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/mime/source/">View source</a><a href="/packages/search/?q=%2Btext/mime">Search module</a><a href="/reference-sources/text/mime.cinch" download="mime.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/utf8](../data/bytes/utf8.md), [data/char](../data/char.md), [data/hash](../data/hash.md), [data/hash-map](../data/hash-map.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/ordering](../data/ordering.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/unicode/kernel](../data/unicode/kernel.md), [data/wide](../data/wide.md), [relation/eq](../relation/eq.md), [text/base64/encoding](base64/encoding.md), [text/show](show.md).

<details class="doc-synopsis"><summary>Synopsis (36 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-HeaderPart">HeaderPart</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">HeaderPart</strong></code></li><li><a class="syn-name" href="#t-MediaResult">MediaResult</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MediaResult</strong></code></li><li><a class="syn-name" href="#t-Parameters">Parameters</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Parameters</strong></code></li><li><a class="syn-name" href="#t-Registry">Registry</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Registry</strong></code></li><li><a class="syn-name" href="#t-WordEncoder">WordEncoder</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">WordEncoder</strong></code></li><li><a class="syn-name" href="#t-WordToken">WordToken</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">WordToken</strong></code></li><li><a class="syn-name" href="#v-b-encoding">b-encoding</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">b-encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-WordEncoder" title="text/mime.WordEncoder">WordEncoder</a></code></li><li><a class="syn-name" href="#v-charset-name">charset-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">charset-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-convert-known-charset">convert-known-charset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">convert-known-charset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-format-media-type">format-media-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">format-media-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Parameters" title="text/mime.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-header-step">header-step</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-step</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-HeaderPart" title="text/mime.HeaderPart">HeaderPart</a></code></li><li><a class="syn-name" href="#v-media-base">media-base</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">media-base</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-MediaResult" title="text/mime.MediaResult">MediaResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-media-error">media-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">media-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-MediaResult" title="text/mime.MediaResult">MediaResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a></code></li><li><a class="syn-name" href="#v-media-parameters">media-parameters</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">media-parameters</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-MediaResult" title="text/mime.MediaResult">MediaResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Parameters" title="text/mime.Parameters">Parameters</a></code></li><li><a class="syn-name" href="#v-mime-registry-type">mime-registry-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mime-registry-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Registry" title="text/mime.Registry">Registry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-parameter-find">parameter-find</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parameter-find</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Parameters" title="text/mime.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-parameter-pairs">parameter-pairs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parameter-pairs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Parameters" title="text/mime.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-parameter-set">parameter-set</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parameter-set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Parameters" title="text/mime.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Parameters" title="text/mime.Parameters">Parameters</a></code></li><li><a class="syn-name" href="#v-parameters">parameters</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parameters</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Parameters" title="text/mime.Parameters">Parameters</a></code></li><li><a class="syn-name" href="#v-parameters-empty">parameters-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parameters-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Parameters" title="text/mime.Parameters">Parameters</a></code></li><li><a class="syn-name" href="#v-parse-media-type">parse-media-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-media-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-MediaResult" title="text/mime.MediaResult">MediaResult</a></code></li><li><a class="syn-name" href="#v-q-encoding">q-encoding</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">q-encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-WordEncoder" title="text/mime.WordEncoder">WordEncoder</a></code></li><li><a class="syn-name" href="#v-quote-bytes">quote-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">quote-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-registry-add">registry-add</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">registry-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Registry" title="text/mime.Registry">Registry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Registry" title="text/mime.Registry">Registry</a></code></li><li><a class="syn-name" href="#v-registry-associations">registry-associations</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">registry-associations</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Registry" title="text/mime.Registry">Registry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Registry" title="text/mime.Registry">Registry</a></code></li><li><a class="syn-name" href="#v-registry-default">registry-default</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">registry-default</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Registry" title="text/mime.Registry">Registry</a></code></li><li><a class="syn-name" href="#v-registry-empty">registry-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">registry-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Registry" title="text/mime.Registry">Registry</a></code></li><li><a class="syn-name" href="#v-registry-extensions">registry-extensions</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">registry-extensions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Registry" title="text/mime.Registry">Registry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-word-encode-bytes">word-encode-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">word-encode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-WordEncoder" title="text/mime.WordEncoder">WordEncoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-word-encode-text">word-encode-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">word-encode-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-WordEncoder" title="text/mime.WordEncoder">WordEncoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-word-encoder-byte">word-encoder-byte</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">word-encoder-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-WordEncoder" title="text/mime.WordEncoder">WordEncoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-word-token">word-token</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">word-token</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-WordToken" title="text/mime.WordToken">WordToken</a></code></li><li><a class="syn-name" href="#v-word-token-charset">word-token-charset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">word-token-charset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-WordToken" title="text/mime.WordToken">WordToken</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-word-token-content">word-token-content</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">word-token-content</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-WordToken" title="text/mime.WordToken">WordToken</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L44" title="View source at line 44">Source</a></span></div>
<div class="doc-body">

A precise syntax, registration or encoded-word failure without mutable payloads.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-NoMediaType"><code><strong class="tok-constructor">NoMediaType</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a></code><div class="doc-child-prose">No initial media type token was found.</div></li><li id="k-ExpectedSlash"><code><strong class="tok-constructor">ExpectedSlash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a></code><div class="doc-child-prose">Content after the first token did not begin with a slash.</div></li><li id="k-ExpectedSubtype"><code><strong class="tok-constructor">ExpectedSubtype</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a></code><div class="doc-child-prose">A slash was not followed by a subtype token.</div></li><li id="k-UnexpectedContent"><code><strong class="tok-constructor">UnexpectedContent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a></code><div class="doc-child-prose">Extra bytes followed a complete media subtype.</div></li><li id="k-InvalidMediaParameter"><code><strong class="tok-constructor">InvalidMediaParameter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a></code><div class="doc-child-prose">Parameter syntax failed after a valid normalized base was found.</div></li><li id="k-DuplicateParameter"><code><strong class="tok-constructor">DuplicateParameter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a></code><div class="doc-child-prose">Equal normalized parameter names had unequal raw values.</div></li><li id="k-InvalidExtension"><code><strong class="tok-constructor">InvalidExtension</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a></code><div class="doc-child-prose">A registration key lacked a leading dot; its quoted spelling is immutable.</div></li><li id="k-InvalidWord"><code><strong class="tok-constructor">InvalidWord</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a></code><div class="doc-child-prose">An encoded word or Q body has invalid structure.</div></li><li id="k-InvalidHexByte"><code><strong class="tok-constructor">InvalidHexByte</strong>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 255 } <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a></code><div class="doc-child-prose">The exact invalid hexadecimal byte in a Q body.</div></li><li id="k-Base64Corruption"><code><strong class="tok-constructor">Base64Corruption</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a></code><div class="doc-child-prose">Original Base64 body offset of corruption, including ignored line endings.</div></li><li id="k-UnhandledCharset"><code><strong class="tok-constructor">UnhandledCharset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a></code><div class="doc-child-prose">Original unsupported charset label, retained as an immutable quoted spelling.</div></li><li id="k-InvalidUtf8"><code><strong class="tok-constructor">InvalidUtf8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a></code><div class="doc-child-prose">A checked String convenience found a non-UTF-8 output byte.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-HeaderPart">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">HeaderPart</strong></code><span class="doc-sig-links"><a href="#t-HeaderPart" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L1096" title="View source at line 1096">Source</a></span></div>
<div class="doc-body">

A single header scan observation, preserving literal prefixes and candidate spelling.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-HeaderEnd"><code><strong class="tok-constructor">HeaderEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-HeaderPart" title="text/mime.HeaderPart">HeaderPart</a></code><div class="doc-child-prose">A fresh literal suffix; no further candidate is parsed after structural failure.</div></li><li id="k-HeaderWord"><code><strong class="tok-constructor">HeaderWord</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-WordToken" title="text/mime.WordToken">WordToken</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-HeaderPart" title="text/mime.HeaderPart">HeaderPart</a></code><div class="doc-child-prose">Fresh prefix, exact candidate bytes, next original offset and parsed transfer result.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-MediaResult">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MediaResult</strong></code><span class="doc-sig-links"><a href="#t-MediaResult" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L204" title="View source at line 204">Source</a></span></div>
<div class="doc-body">

Media parsing observations preserve a valid base but no parameter map on parameter errors.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MediaResult"><code><strong class="tok-constructor">MediaResult</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Parameters" title="text/mime.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-MediaResult" title="text/mime.MediaResult">MediaResult</a></code><div class="doc-child-prose">Private normalized base, nullable parameter context and precise first failure.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Parameters">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Parameters</strong></code><span class="doc-sig-links"><a href="#t-Parameters" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L153" title="View source at line 153">Source</a></span></div>
<div class="doc-body">

Persistent exact-key parameter map with privately copied values.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Parameters"><code><strong class="tok-constructor">Parameters</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/hash-map/#t-HashMap" title="data/hash-map.HashMap">HashMap</a> <span class="tok-constructor">MimeKey</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Parameters" title="text/mime.Parameters">Parameters</a></code><div class="doc-child-prose">Private hash-indexed storage; original spelling is retained until formatting.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Registry">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Registry</strong></code><span class="doc-sig-links"><a href="#t-Registry" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L1130" title="View source at line 1130">Source</a></span></div>
<div class="doc-body">

Explicit persistent association context. Exact spellings and lowercase
fallbacks are distinct; inverse lists preserve historical registered types.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Registry"><code><strong class="tok-constructor">Registry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/hash-map/#t-HashMap" title="data/hash-map.HashMap">HashMap</a> <span class="tok-constructor">MimeKey</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/hash-map/#t-HashMap" title="data/hash-map.HashMap">HashMap</a> <span class="tok-constructor">MimeKey</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/hash-map/#t-HashMap" title="data/hash-map.HashMap">HashMap</a> <span class="tok-constructor">MimeKey</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Registry" title="text/mime.Registry">Registry</a></code><div class="doc-child-prose">Private exact lookup, lowercase fallback and normalized-type inverse index.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-WordEncoder">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">WordEncoder</strong></code><span class="doc-sig-links"><a href="#t-WordEncoder" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L832" title="View source at line 832">Source</a></span></div>
<div class="doc-body">

Complete byte-valued encoded-word selector. Byte 98 selects Base64;
other values select a Q body while retaining the exact supplied header byte.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-WordEncoder"><code><strong class="tok-constructor">WordEncoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-WordEncoder" title="text/mime.WordEncoder">WordEncoder</a></code><div class="doc-child-prose">Preserve any U8 selector, including nonstandard values, without silently restricting it.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-WordToken">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">WordToken</strong></code><span class="doc-sig-links"><a href="#t-WordToken" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L939" title="View source at line 939">Source</a></span></div>
<div class="doc-body">

A parsed encoded-word charset label and decoded transfer body.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-WordToken"><code><strong class="tok-constructor">WordToken</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-WordToken" title="text/mime.WordToken">WordToken</a></code><div class="doc-child-prose">Private independent byte snapshots; getters always return new buffers.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-b-encoding">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">b-encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-WordEncoder" title="text/mime.WordEncoder">WordEncoder</a></code><span class="doc-sig-links"><a href="#v-b-encoding" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L837" title="View source at line 837">Source</a></span></div>
<div class="doc-body">

Standard Base64 encoded-word selector, with canonical byte value 98.

</div>
</article>

<article class="doc-entry" id="v-charset-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">charset-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-charset-name" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L1061" title="View source at line 1061">Source</a></span></div>
<div class="doc-body">

Produce the lowercase callback label, repairing each malformed source byte separately.

</div>
</article>

<article class="doc-entry" id="v-convert-known-charset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">convert-known-charset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-convert-known-charset" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L1053" title="View source at line 1053">Source</a></span></div>
<div class="doc-body">

Convert the built-in UTF-8, Latin-1 and US-ASCII charsets. UTF-8-labelled
payload bytes pass through without validation; an unknown label returns None.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L86" title="View source at line 86">Source</a></span></div>
<div class="doc-body">

Render exact familiar wire diagnostics without discarding their error kind.

</div>
</article>

<article class="doc-entry" id="v-format-media-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">format-media-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Parameters" title="text/mime.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-format-media-type" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L597" title="View source at line 597">Source</a></span></div>
<div class="doc-body">

Serialize a valid token or major/subtype pair with sorted parameter names.
Invalid type/name arguments return empty; arbitrary value bytes are preserved
through quoted or extended encoding, and all successful output is UTF-8 ASCII.

</div>
</article>

<article class="doc-entry" id="v-header-step">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-step</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-HeaderPart" title="text/mime.HeaderPart">HeaderPart</a></code><span class="doc-sig-links"><a href="#v-header-step" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L1110" title="View source at line 1110">Source</a></span></div>
<div class="doc-body">

Parse one header candidate using permissive header rules, which differ from
full-word rules: empty charsets and literal question marks in Q bodies remain observable.

</div>
</article>

<article class="doc-entry" id="v-media-base">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">media-base</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-MediaResult" title="text/mime.MediaResult">MediaResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-media-base" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L209" title="View source at line 209">Source</a></span></div>
<div class="doc-body">

Observe the normalized base, or empty when the base/duplicate policy failed.

</div>
</article>

<article class="doc-entry" id="v-media-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">media-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-MediaResult" title="text/mime.MediaResult">MediaResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a></code><span class="doc-sig-links"><a href="#v-media-error" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L217" title="View source at line 217">Source</a></span></div>
<div class="doc-body">

Observe the exact parse failure without flattening it to text.

</div>
</article>

<article class="doc-entry" id="v-media-parameters">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">media-parameters</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-MediaResult" title="text/mime.MediaResult">MediaResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Parameters" title="text/mime.Parameters">Parameters</a></code><span class="doc-sig-links"><a href="#v-media-parameters" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L213" title="View source at line 213">Source</a></span></div>
<div class="doc-body">

Observe a non-null successful parameter context, including an empty context.

</div>
</article>

<article class="doc-entry" id="v-mime-registry-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mime-registry-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Registry" title="text/mime.Registry">Registry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-mime-registry-type" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L1173" title="View source at line 1173">Source</a></span></div>
<div class="doc-body">

Resolve the exact spelling first, then its Unicode lowercase fallback.
Unknown extensions return a fresh empty buffer. Observations never alias a context.

</div>
</article>

<article class="doc-entry" id="v-parameter-find">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parameter-find</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Parameters" title="text/mime.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-parameter-find" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L178" title="View source at line 178">Source</a></span></div>
<div class="doc-body">

Observe one value through a fresh copy; absence remains distinct from an empty value.

</div>
</article>

<article class="doc-entry" id="v-parameter-pairs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parameter-pairs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Parameters" title="text/mime.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-parameter-pairs" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L199" title="View source at line 199">Source</a></span></div>
<div class="doc-body">

Return fresh key/value buffers in original raw-key order, before case folding.

</div>
</article>

<article class="doc-entry" id="v-parameter-set">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parameter-set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Parameters" title="text/mime.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Parameters" title="text/mime.Parameters">Parameters</a></code><span class="doc-sig-links"><a href="#v-parameter-set" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L162" title="View source at line 162">Source</a></span></div>
<div class="doc-body">

Insert one exact key/value snap-bytes; later equal exact keys replace earlier values.

</div>
</article>

<article class="doc-entry" id="v-parameters">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parameters</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Parameters" title="text/mime.Parameters">Parameters</a></code><span class="doc-sig-links"><a href="#v-parameters" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L167" title="View source at line 167">Source</a></span></div>
<div class="doc-body">

Construct a context in source order, so the last equal exact key wins.

</div>
</article>

<article class="doc-entry" id="v-parameters-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parameters-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Parameters" title="text/mime.Parameters">Parameters</a></code><span class="doc-sig-links"><a href="#v-parameters-empty" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L158" title="View source at line 158">Source</a></span></div>
<div class="doc-body">

Begin with an empty, non-null parameter context.

</div>
</article>

<article class="doc-entry" id="v-parse-media-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-media-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-MediaResult" title="text/mime.MediaResult">MediaResult</a></code><span class="doc-sig-links"><a href="#v-parse-media-type" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L540" title="View source at line 540">Source</a></span></div>
<div class="doc-body">

Parse media syntax and RFC 2231 continuations. Successful parameters are non-null;
parameter errors retain the valid base, while conflicting duplicates clear it.

</div>
</article>

<article class="doc-entry" id="v-q-encoding">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">q-encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-WordEncoder" title="text/mime.WordEncoder">WordEncoder</a></code><span class="doc-sig-links"><a href="#v-q-encoding" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L841" title="View source at line 841">Source</a></span></div>
<div class="doc-body">

Standard Q encoded-word selector, with canonical byte value 113.

</div>
</article>

<article class="doc-entry" id="v-quote-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">quote-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-quote-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L1092" title="View source at line 1092">Source</a></span></div>
<div class="doc-body">

Return an immutable quoted diagnostic spelling of arbitrary bytes.

</div>
</article>

<article class="doc-entry" id="v-registry-add">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">registry-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Registry" title="text/mime.Registry">Registry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Registry" title="text/mime.Registry">Registry</a></code><span class="doc-sig-links"><a href="#v-registry-add" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L1150" title="View source at line 1150">Source</a></span></div>
<div class="doc-body">

Register one exact association atomically. Text defaults apply only to a
literal lowercase text/ prefix, and missing or empty charsets become utf-8.

</div>
</article>

<article class="doc-entry" id="v-registry-associations">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">registry-associations</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Registry" title="text/mime.Registry">Registry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Registry" title="text/mime.Registry">Registry</a></code><span class="doc-sig-links"><a href="#v-registry-associations" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L1205" title="View source at line 1205">Source</a></span></div>
<div class="doc-body">

Import associations explicitly in order, returning the first registration
error without modifying the supplied context. Host-specific data is supplied
as ordinary associations rather than read through ambient initialization.

</div>
</article>

<article class="doc-entry" id="v-registry-default">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">registry-default</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Registry" title="text/mime.Registry">Registry</a></code><span class="doc-sig-links"><a href="#v-registry-default" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L1215" title="View source at line 1215">Source</a></span></div>
<div class="doc-body">

Stable built-in associations. Additional host-specific records are imported
through mime-registry-associations, keeping configuration explicit and reproducible.

</div>
</article>

<article class="doc-entry" id="v-registry-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">registry-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Registry" title="text/mime.Registry">Registry</a></code><span class="doc-sig-links"><a href="#v-registry-empty" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L1135" title="View source at line 1135">Source</a></span></div>
<div class="doc-body">

Begin with no hidden host or process-wide registry state.

</div>
</article>

<article class="doc-entry" id="v-registry-extensions">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">registry-extensions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Registry" title="text/mime.Registry">Registry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-registry-extensions" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L1192" title="View source at line 1192">Source</a></span></div>
<div class="doc-body">

Return sorted historical lowercase extensions after full media-type validation.
Parameters do not affect the inverse lookup, but parameter errors remain visible.

</div>
</article>

<article class="doc-entry" id="v-word-encode-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">word-encode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-WordEncoder" title="text/mime.WordEncoder">WordEncoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-word-encode-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L923" title="View source at line 923">Source</a></span></div>
<div class="doc-body">

Encode arbitrary source bytes. Plain ASCII including tab is returned freshly
unchanged. Only UTF-8-labelled encoded words split at scalar boundaries;
other labels remain unvalidated and unsplit, with no implicit transcoding.

</div>
</article>

<article class="doc-entry" id="v-word-encode-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">word-encode-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-WordEncoder" title="text/mime.WordEncoder">WordEncoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-word-encode-text" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L931" title="View source at line 931">Source</a></span></div>
<div class="doc-body">

Checked String convenience retaining exact byte-valued selector behavior.
Use the byte API when a nonstandard selector creates non-UTF-8 header bytes.

</div>
</article>

<article class="doc-entry" id="v-word-encoder-byte">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">word-encoder-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-WordEncoder" title="text/mime.WordEncoder">WordEncoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-word-encoder-byte" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L845" title="View source at line 845">Source</a></span></div>
<div class="doc-body">

Observe the exact byte-valued selector used in an encoded-word header.

</div>
</article>

<article class="doc-entry" id="v-word-token">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">word-token</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-Error" title="text/mime.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-WordToken" title="text/mime.WordToken">WordToken</a></code><span class="doc-sig-links"><a href="#v-word-token" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L1024" title="View source at line 1024">Source</a></span></div>
<div class="doc-body">

Parse a complete single encoded word with exactly four question delimiters.
Empty transfer bodies are accepted; charset labels remain unvalidated bytes.

</div>
</article>

<article class="doc-entry" id="v-word-token-charset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">word-token-charset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-WordToken" title="text/mime.WordToken">WordToken</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-word-token-charset" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L944" title="View source at line 944">Source</a></span></div>
<div class="doc-body">

Observe an independent copy of the exact unnormalized charset label.

</div>
</article>

<article class="doc-entry" id="v-word-token-content">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">word-token-content</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mime/#t-WordToken" title="text/mime.WordToken">WordToken</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-word-token-content" title="Permalink">#</a><a href="/packages/stdlib/text/mime/source/#L948" title="View source at line 948">Source</a></span></div>
<div class="doc-body">

Observe independent decoded transfer bytes before any charset conversion.

</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Eq_MimeKey"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-constructor">MimeKey</span></code> <span class="doc-inst-meta">Implicit · <code>text/mime.Eq_MimeKey</code></span><div class="doc-child-prose">Compare only private immutable key contents, without changing buffer equality policies.</div></li>
<li id="i-Hash_MimeKey"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/hash/#c-Hash" title="data/hash.Hash">Hash</a> <span class="tok-constructor">MimeKey</span></code> <span class="doc-inst-meta">Implicit · <code>text/mime.Hash_MimeKey</code></span><div class="doc-child-prose">Reuse stable byte hashing only over immutable privately owned snapshots.</div></li>
</ul>
