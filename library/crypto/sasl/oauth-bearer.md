# crypto/sasl/oauth-bearer

RFC 7628 SASL/OAUTHBEARER client encoder and server parser.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import crypto/sasl/oauth-bearer</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/crypto/sasl/oauth-bearer/source/">View source</a><a href="/packages/search/?q=%2Bcrypto/sasl/oauth-bearer">Search module</a><a href="/reference-sources/crypto/sasl/oauth-bearer.cinch" download="oauth-bearer.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../../algebra/arithmetic.md), [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/bytes-builder](../../data/bytes-builder.md), [data/bytes/build](../../data/bytes/build.md), [data/char](../../data/char.md), [data/core](../../data/core.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md).

<details class="doc-notes"><summary>Module notes</summary>

RFC 7628 SASL/OAUTHBEARER client encoder and server parser.

</details>

<details class="doc-synopsis" open><summary>Synopsis (7 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Config">Config</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Config</strong></code></li><li><a class="syn-name" href="#t-Parsed">Parsed</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Parsed</strong></code></li><li><a class="syn-name" href="#v-oauthbearer-error-ack">oauthbearer-error-ack</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">oauthbearer-error-ack</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-oauthbearer-initial-response">oauthbearer-initial-response</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">oauthbearer-initial-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/sasl/oauth-bearer/#t-Config" title="crypto/sasl/oauth-bearer.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-oauthbearer-mechanism-name">oauthbearer-mechanism-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">oauthbearer-mechanism-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-oauthbearer-parse-initial-response">oauthbearer-parse-initial-response</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">oauthbearer-parse-initial-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/sasl/oauth-bearer/#t-Parsed" title="crypto/sasl/oauth-bearer.Parsed">Parsed</a></code></li><li><a class="syn-name" href="#v-oauthbearer-reauth-delay-ms">oauthbearer-reauth-delay-ms</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">oauthbearer-reauth-delay-ms</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Config">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Config</strong></code><span class="doc-sig-links"><a href="#t-Config" title="Permalink">#</a><a href="/packages/stdlib/crypto/sasl/oauth-bearer/source/#L31" title="View source at line 31">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Config"><code><strong class="tok-constructor">Config</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/sasl/oauth-bearer/#t-Config" title="crypto/sasl/oauth-bearer.Config">Config</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">token</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><code><span class="tok-variable">authzid</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><code><span class="tok-variable">extensions</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Parsed">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Parsed</strong></code><span class="doc-sig-links"><a href="#t-Parsed" title="Permalink">#</a><a href="/packages/stdlib/crypto/sasl/oauth-bearer/source/#L36" title="View source at line 36">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Parsed"><code><strong class="tok-constructor">Parsed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/sasl/oauth-bearer/#t-Parsed" title="crypto/sasl/oauth-bearer.Parsed">Parsed</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">authzid</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><code><span class="tok-variable">token</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><code><span class="tok-variable">extensions</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-oauthbearer-error-ack">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">oauthbearer-error-ack</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-oauthbearer-error-ack" title="Permalink">#</a><a href="/packages/stdlib/crypto/sasl/oauth-bearer/source/#L66" title="View source at line 66">Source</a></span></div>
<div class="doc-body">

RFC 7628 §3.2.2 dummy client response (`\x01`) acknowledging a server JSON error.

</div>
</article>

<article class="doc-entry" id="v-oauthbearer-initial-response">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">oauthbearer-initial-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/sasl/oauth-bearer/#t-Config" title="crypto/sasl/oauth-bearer.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-oauthbearer-initial-response" title="Permalink">#</a><a href="/packages/stdlib/crypto/sasl/oauth-bearer/source/#L53" title="View source at line 53">Source</a></span></div>
<div class="doc-body">

Build the RFC 7628 client initial response:
`n,[a=<authzid>],\x01auth=Bearer <token>\x01[<k>=<v>\x01]*\x01`

</div>
</article>

<article class="doc-entry" id="v-oauthbearer-mechanism-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">oauthbearer-mechanism-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-oauthbearer-mechanism-name" title="Permalink">#</a><a href="/packages/stdlib/crypto/sasl/oauth-bearer/source/#L28" title="View source at line 28">Source</a></span></div>
</article>

<article class="doc-entry" id="v-oauthbearer-parse-initial-response">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">oauthbearer-parse-initial-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/sasl/oauth-bearer/#t-Parsed" title="crypto/sasl/oauth-bearer.Parsed">Parsed</a></code><span class="doc-sig-links"><a href="#v-oauthbearer-parse-initial-response" title="Permalink">#</a><a href="/packages/stdlib/crypto/sasl/oauth-bearer/source/#L150" title="View source at line 150">Source</a></span></div>
<div class="doc-body">

Parse an RFC 7628 client initial response on the server side.

</div>
</article>

<article class="doc-entry" id="v-oauthbearer-reauth-delay-ms">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">oauthbearer-reauth-delay-ms</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-oauthbearer-reauth-delay-ms" title="Permalink">#</a><a href="/packages/stdlib/crypto/sasl/oauth-bearer/source/#L70" title="View source at line 70">Source</a></span></div>
<div class="doc-body">

Compute proactive re-authentication delay (85% of broker session lifetime, min 1000 ms).

</div>
</article>
