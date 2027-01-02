# text/url/parser

Checked general and request URL parsing with precise scheme, host, port and escape rules.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/url/parser</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/url/parser/source/">View source</a><a href="/packages/search/?q=%2Btext/url/parser">Search module</a><a href="/reference-sources/text/url/parser.cinch" download="parser.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/list](../../data/list.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [text/url/codec](codec.md), [text/url/error](error.md), [text/url/ip](ip.md), [text/url/model](model.md), [text/url/scan](scan.md), [text/url/userinfo](userinfo.md).

<details class="doc-synopsis" open><summary>Synopsis (4 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#v-parse">parse</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-parse-request-uri">parse-request-uri</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-request-uri</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-parse-text">parse-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-unmarshal-binary">unmarshal-binary</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unmarshal-binary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li></ul>
</details>

# Values

<article class="doc-entry" id="v-parse">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-parse" title="Permalink">#</a><a href="/packages/stdlib/text/url/parser/source/#L172" title="View source at line 172">Source</a></span></div>
<div class="doc-body">

Parse an arbitrary byte URL/reference; fragment failures retain full original input context.

</div>
</article>

<article class="doc-entry" id="v-parse-request-uri">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-request-uri</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-parse-request-uri" title="Permalink">#</a><a href="/packages/stdlib/text/url/parser/source/#L186" title="View source at line 186">Source</a></span></div>
<div class="doc-body">

Parse an absolute request URL, absolute path or asterisk without treating hash as a fragment delimiter.

</div>
</article>

<article class="doc-entry" id="v-parse-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-parse-text" title="Permalink">#</a><a href="/packages/stdlib/text/url/parser/source/#L182" title="View source at line 182">Source</a></span></div>
<div class="doc-body">

Parse a UTF-8 URL while retaining arbitrary percent-decoded field bytes.

</div>
</article>

<article class="doc-entry" id="v-unmarshal-binary">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unmarshal-binary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-unmarshal-binary" title="Permalink">#</a><a href="/packages/stdlib/text/url/parser/source/#L190" title="View source at line 190">Source</a></span></div>
<div class="doc-body">

Decode the byte serialization by parsing a fresh immutable URL value.

</div>
</article>
