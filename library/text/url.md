# text/url

Immutable byte-preserving URLs, percent escaping, query multimaps, parsing and reference resolution.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/url</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/url/source/">View source</a><a href="/packages/search/?q=%2Btext/url">Search module</a><a href="/reference-sources/text/url.cinch" download="url.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [text/url/codec](url/codec.md), [text/url/error](url/error.md), [text/url/model](url/model.md), [text/url/parser](url/parser.md), [text/url/query](url/query.md), [text/url/resolve](url/resolve.md), [text/url/userinfo](url/userinfo.md).

<details class="doc-synopsis"><summary>Synopsis (92 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Components">Components</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Components</strong></code></li><li><a class="syn-name" href="#t-Encoding">Encoding</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Encoding</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong> <span class="tok-variable">cause</span></code></li><li><a class="syn-name" href="#t-Failure">Failure</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Failure</strong></code></li><li><a class="syn-name" href="#t-FailureKind">FailureKind</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FailureKind</strong></code></li><li><a class="syn-name" href="#t-Url">Url</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Url</strong></code></li><li><a class="syn-name" href="#t-Userinfo">Userinfo</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Userinfo</strong></code></li><li><a class="syn-name" href="#t-Values">Values</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Values</strong></code></li><li><a class="syn-name" href="#v-append-binary">append-binary</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-binary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-bytes">bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-cause">cause</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cause</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">cause</span></code></li><li><a class="syn-name" href="#v-clone">clone</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">clone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-components">components</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Components" title="text/url/model.Components">Components</a></code></li><li><a class="syn-name" href="#v-empty">empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-error">error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-escape">escape</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-escaped-fragment">escaped-fragment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">escaped-fragment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-escaped-length">escaped-length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">escaped-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-escaped-path">escaped-path</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">escaped-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-failure">failure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">failure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a></code></li><li><a class="syn-name" href="#v-failure-detail">failure-detail</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">failure-detail</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-failure-kind">failure-kind</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">failure-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code></li><li><a class="syn-name" href="#v-failure-message">failure-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">failure-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-failure-offset">failure-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">failure-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-failure-shift">failure-shift</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">failure-shift</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a></code></li><li><a class="syn-name" href="#v-force-query">force-query</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">force-query</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-fragment">fragment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fragment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-from-components">from-components</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Components" title="text/url/model.Components">Components</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-host">host</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">host</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-hostname">hostname</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hostname</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-input">input</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">input</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-is-absolute">is-absolute</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-absolute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-join">join</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">join</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-join-path">join-path</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">join-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-join-path-checked">join-path-checked</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">join-path-checked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-marshal-binary">marshal-binary</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">marshal-binary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-omit-host">omit-host</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">omit-host</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-operation">operation</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">operation</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-parse">parse</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-parse-query">parse-query</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-query</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>)</code></li><li><a class="syn-name" href="#v-parse-query-limit">parse-query-limit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-query-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>)</code></li><li><a class="syn-name" href="#v-parse-reference">parse-reference</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-reference</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-parse-request-uri">parse-request-uri</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-request-uri</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-parse-text">parse-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-password">password</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">password</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-path">path</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-path-escape">path-escape</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">path-escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-path-escape-text">path-escape-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">path-escape-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-path-unescape">path-unescape</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">path-unescape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-port">port</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">port</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-query">query</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">query</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code></li><li><a class="syn-name" href="#v-query-escape">query-escape</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">query-escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-query-escape-text">query-escape-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">query-escape-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-query-unescape">query-unescape</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">query-unescape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-quote-bytes">quote-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">quote-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-raw-fragment">raw-fragment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-fragment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-raw-path">raw-path</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-raw-query">raw-query</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-query</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-redacted">redacted</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redacted</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-render">render</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">render</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. (<span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-request-uri">request-uri</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">request-uri</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-resolve-reference">resolve-reference</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">resolve-reference</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-scheme">scheme</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scheme</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-temporary">temporary</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">temporary</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-timeout">timeout</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">timeout</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-to-bytes">to-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-to-text">to-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-unescape">unescape</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unescape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-unescape-fragment-hint">unescape-fragment-hint</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unescape-fragment-hint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-unescape-path-hint">unescape-path-hint</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unescape-path-hint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-unmarshal-binary">unmarshal-binary</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unmarshal-binary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-url-opaque">url-opaque</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">url-opaque</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-user">user</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">user</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a></code></li><li><a class="syn-name" href="#v-user-password">user-password</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">user-password</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a></code></li><li><a class="syn-name" href="#v-userinfo">userinfo</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">userinfo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a></code></li><li><a class="syn-name" href="#v-username">username</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">username</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-values-add">values-add</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code></li><li><a class="syn-name" href="#v-values-clone">values-clone</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-clone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code></li><li><a class="syn-name" href="#v-values-delete">values-delete</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-delete</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code></li><li><a class="syn-name" href="#v-values-empty">values-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code></li><li><a class="syn-name" href="#v-values-encode">values-encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-values-from-pairs">values-from-pairs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-from-pairs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code></li><li><a class="syn-name" href="#v-values-get">values-get</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-values-get-all">values-get-all</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-get-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-values-has">values-has</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-has</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-values-pairs">values-pairs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-pairs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-values-set">values-set</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code></li><li><a class="syn-name" href="#v-values-set-all">values-set-all</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-set-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code></li><li><a class="syn-name" href="#v-values-size">values-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-with-fragment">with-fragment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-fragment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-with-path">with-path</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Components">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Components</strong></code><span class="doc-sig-links"><a href="#t-Components" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L34" title="View source at line 34">Source</a></span></div>
<div class="doc-body">

Explicit URL fields: scheme, opaque, user, host, path, fragment, raw query,
raw path hint, raw fragment hint, forced query delimiter and omitted host.
Byte fields may contain arbitrary bytes; constructing a URL snapshots them.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Parts"><code><strong class="tok-constructor">Parts</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Components" title="text/url/model.Components">Components</a></code><div class="doc-child-prose">A complete field bundle, including explicit user/password and delimiter presence.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Encoding">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Encoding</strong></code><span class="doc-sig-links"><a href="#t-Encoding" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L27" title="View source at line 27">Source</a></span></div>
<div class="doc-body">

The independent byte grammar of one URL component.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Path"><code><strong class="tok-constructor">Path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a></code><div class="doc-child-prose">A complete path, preserving path separators and path punctuation.</div></li><li id="k-PathSegment"><code><strong class="tok-constructor">PathSegment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a></code><div class="doc-child-prose">One path segment, escaping slashes, semicolons, commas and question marks.</div></li><li id="k-Host"><code><strong class="tok-constructor">Host</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a></code><div class="doc-child-prose">A complete host and optional port, preserving accepted host punctuation.</div></li><li id="k-Zone"><code><strong class="tok-constructor">Zone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a></code><div class="doc-child-prose">An IPv6 zone identifier, with restricted percent-decoded bytes.</div></li><li id="k-UserPassword"><code><strong class="tok-constructor">UserPassword</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a></code><div class="doc-child-prose">One username or password, escaping structural authority delimiters.</div></li><li id="k-QueryComponent"><code><strong class="tok-constructor">QueryComponent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a></code><div class="doc-child-prose">One query key or value, using plus for spaces and escaping reserved bytes.</div></li><li id="k-Fragment"><code><strong class="tok-constructor">Fragment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a></code><div class="doc-child-prose">A fragment, preserving its allowed reserved punctuation.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong> <span class="tok-variable">cause</span></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L160" title="View source at line 160">Source</a></span></div>
<div class="doc-body">

A typed cause and the original input for one named URL operation.

</div>
</article>

<article class="doc-entry" id="t-Failure">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Failure</strong></code><span class="doc-sig-links"><a href="#t-Failure" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L54" title="View source at line 54">Source</a></span></div>
<div class="doc-body">

An immutable failure class, component-relative byte offset and exact copied byte detail.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Failure"><code><strong class="tok-constructor">Failure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a></code><div class="doc-child-prose">Private owned diagnostic payload; getters never expose its mutable storage.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-FailureKind">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FailureKind</strong></code><span class="doc-sig-links"><a href="#t-FailureKind" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L25" title="View source at line 25">Source</a></span></div>
<div class="doc-body">

A precise class of malformed URL, percent escape or query input.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidEscape"><code><strong class="tok-constructor">InvalidEscape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">A percent sign is not followed by two allowed hexadecimal digits.</div></li><li id="k-InvalidHost"><code><strong class="tok-constructor">InvalidHost</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">An unescaped ASCII byte is not permitted in a host or zone.</div></li><li id="k-ControlByte"><code><strong class="tok-constructor">ControlByte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">The URL contains an ASCII control byte or DEL.</div></li><li id="k-MissingScheme"><code><strong class="tok-constructor">MissingScheme</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">A colon appears without a nonempty valid scheme prefix.</div></li><li id="k-InvalidRequest"><code><strong class="tok-constructor">InvalidRequest</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">A request target is neither an absolute URL nor an absolute path.</div></li><li id="k-EmptyRequest"><code><strong class="tok-constructor">EmptyRequest</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">A request target is empty.</div></li><li id="k-PathColon"><code><strong class="tok-constructor">PathColon</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">A relative URL's first path segment contains a colon.</div></li><li id="k-InvalidPort"><code><strong class="tok-constructor">InvalidPort</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">A host suffix after a colon is not an optional decimal port.</div></li><li id="k-MissingBracket"><code><strong class="tok-constructor">MissingBracket</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">A bracketed IP literal has no closing bracket.</div></li><li id="k-InvalidIpLiteral"><code><strong class="tok-constructor">InvalidIpLiteral</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">A bracketed address is not a valid IPv6 literal with an optional nonempty zone.</div></li><li id="k-InvalidUserinfo"><code><strong class="tok-constructor">InvalidUserinfo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">An authority contains unsupported unescaped user-information bytes.</div></li><li id="k-QuerySemicolon"><code><strong class="tok-constructor">QuerySemicolon</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">A query setting contains an unescaped semicolon.</div></li><li id="k-TooManyParameters"><code><strong class="tok-constructor">TooManyParameters</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">The raw query contains more fields than its configured limit.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Url">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Url</strong></code><span class="doc-sig-links"><a href="#t-Url" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L39" title="View source at line 39">Source</a></span></div>
<div class="doc-body">

An immutable URL whose component byte buffers have no external mutable aliases.

</div>
</article>

<article class="doc-entry" id="t-Userinfo">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Userinfo</strong></code><span class="doc-sig-links"><a href="#t-Userinfo" title="Permalink">#</a><a href="/packages/stdlib/text/url/userinfo/source/#L16" title="View source at line 16">Source</a></span></div>
<div class="doc-body">

Private copied username and optional copied password; an empty password remains present.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Userinfo"><code><strong class="tok-constructor">Userinfo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a></code><div class="doc-child-prose">Immutable owned user-information payload.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Values">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Values</strong></code><span class="doc-sig-links"><a href="#t-Values" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L43" title="View source at line 43">Source</a></span></div>
<div class="doc-body">

An immutable query multimap with present-but-empty lists represented explicitly.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Values"><code><strong class="tok-constructor">Values</strong>: <span class="tok-constructor">Tree</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code><div class="doc-child-prose">Private root; sharing it is safe because no external mutable alias escapes.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-append-binary">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-binary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-binary" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L237" title="View source at line 237">Source</a></span></div>
<div class="doc-body">

Append serialized URL bytes to a copied prefix without mutating either input.

</div>
</article>

<article class="doc-entry" id="v-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/url/userinfo/source/#L37" title="View source at line 37">Source</a></span></div>
<div class="doc-body">

Escape the username and optional colon-separated password to fresh ASCII bytes.

</div>
</article>

<article class="doc-entry" id="v-cause">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cause</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">cause</span></code><span class="doc-sig-links"><a href="#v-cause" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L177" title="View source at line 177">Source</a></span></div>
<div class="doc-body">

Unwrap the original typed cause without erasing its type or information.

</div>
</article>

<article class="doc-entry" id="v-clone">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">clone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-clone" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L59" title="View source at line 59">Source</a></span></div>
<div class="doc-body">

Retain an independent immutable URL version without copying private buffers.

</div>
</article>

<article class="doc-entry" id="v-components">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Components" title="text/url/model.Components">Components</a></code><span class="doc-sig-links"><a href="#v-components" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L49" title="View source at line 49">Source</a></span></div>
<div class="doc-body">

Return a fresh editable component snapshot without exposing the private owners.

</div>
</article>

<article class="doc-entry" id="v-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-empty" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L55" title="View source at line 55">Source</a></span></div>
<div class="doc-body">

Construct the empty relative reference.

</div>
</article>

<article class="doc-entry" id="v-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span></code><span class="doc-sig-links"><a href="#v-error" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L165" title="View source at line 165">Source</a></span></div>
<div class="doc-body">

Wrap any typed cause with copied input and caller-supplied temporary/timeout flags.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L195" title="View source at line 195">Source</a></span></div>
<div class="doc-body">

Render a URL parsing or escaping context with its structured built-in failure.

</div>
</article>

<article class="doc-entry" id="v-escape">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-escape" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L278" title="View source at line 278">Source</a></span></div>
<div class="doc-body">

Encode one complete component into fresh bytes, preserving no caller aliases.

</div>
</article>

<article class="doc-entry" id="v-escaped-fragment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">escaped-fragment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-escaped-fragment" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L116" title="View source at line 116">Source</a></span></div>
<div class="doc-body">

Choose a valid raw fragment spelling only when it decodes to the stored fragment.

</div>
</article>

<article class="doc-entry" id="v-escaped-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">escaped-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-escaped-length" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L189" title="View source at line 189">Source</a></span></div>
<div class="doc-body">

Exact percent-encoded byte count; query-space substitution does not change length.

</div>
</article>

<article class="doc-entry" id="v-escaped-path">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">escaped-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-escaped-path" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L107" title="View source at line 107">Source</a></span></div>
<div class="doc-body">

Choose a valid raw path spelling only when it decodes to the stored path.

</div>
</article>

<article class="doc-entry" id="v-failure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">failure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a></code><span class="doc-sig-links"><a href="#v-failure" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L64" title="View source at line 64">Source</a></span></div>
<div class="doc-body">

Construct a byte-precise failure without losing non-UTF-8 detail.

</div>
</article>

<article class="doc-entry" id="v-failure-detail">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">failure-detail</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-failure-detail" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L76" title="View source at line 76">Source</a></span></div>
<div class="doc-body">

Return a fresh copy of the exact offending bytes, including non-UTF-8 bytes.

</div>
</article>

<article class="doc-entry" id="v-failure-kind">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">failure-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><span class="doc-sig-links"><a href="#v-failure-kind" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L68" title="View source at line 68">Source</a></span></div>
<div class="doc-body">

Observe the named failure class.

</div>
</article>

<article class="doc-entry" id="v-failure-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">failure-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-failure-message" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L142" title="View source at line 142">Source</a></span></div>
<div class="doc-body">

Render a named failure while retaining its raw detail separately for programmatic handling.

</div>
</article>

<article class="doc-entry" id="v-failure-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">failure-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-failure-offset" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L72" title="View source at line 72">Source</a></span></div>
<div class="doc-body">

Observe the zero-based byte position within the component being processed.

</div>
</article>

<article class="doc-entry" id="v-failure-shift">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">failure-shift</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a></code><span class="doc-sig-links"><a href="#v-failure-shift" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L80" title="View source at line 80">Source</a></span></div>
<div class="doc-body">

Rebase a component-relative failure into a larger original byte interval.

</div>
</article>

<article class="doc-entry" id="v-force-query">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">force-query</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-force-query" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L99" title="View source at line 99">Source</a></span></div>
<div class="doc-body">

Observe force query without exposing mutable storage.

</div>
</article>

<article class="doc-entry" id="v-fragment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fragment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-fragment" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L83" title="View source at line 83">Source</a></span></div>
<div class="doc-body">

Observe fragment as a fresh byte buffer.

</div>
</article>

<article class="doc-entry" id="v-from-components">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Components" title="text/url/model.Components">Components</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-from-components" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L44" title="View source at line 44">Source</a></span></div>
<div class="doc-body">

Snapshot every externally mutable byte field in a component bundle.

</div>
</article>

<article class="doc-entry" id="v-host">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">host</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-host" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L75" title="View source at line 75">Source</a></span></div>
<div class="doc-body">

Observe host as a fresh byte buffer.

</div>
</article>

<article class="doc-entry" id="v-hostname">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hostname</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-hostname" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L203" title="View source at line 203">Source</a></span></div>
<div class="doc-body">

Return host bytes without a valid optional port and without enclosing IP brackets.

</div>
</article>

<article class="doc-entry" id="v-input">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">input</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-input" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L173" title="View source at line 173">Source</a></span></div>
<div class="doc-body">

Return a fresh copy of the original operation input, without requiring valid UTF-8.

</div>
</article>

<article class="doc-entry" id="v-is-absolute">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-absolute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-absolute" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L188" title="View source at line 188">Source</a></span></div>
<div class="doc-body">

A URL is absolute precisely when its scheme is nonempty.

</div>
</article>

<article class="doc-entry" id="v-join">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">join</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-join" title="Permalink">#</a><a href="/packages/stdlib/text/url/resolve/source/#L139" title="View source at line 139">Source</a></span></div>
<div class="doc-body">

Parse a base and join escaped elements, wrapping join failures with the original base bytes.

</div>
</article>

<article class="doc-entry" id="v-join-path">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">join-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-join-path" title="Permalink">#</a><a href="/packages/stdlib/text/url/resolve/source/#L135" title="View source at line 135">Source</a></span></div>
<div class="doc-body">

Join escaped paths; malformed percent escapes retain the original immutable URL value.

</div>
</article>

<article class="doc-entry" id="v-join-path-checked">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">join-path-checked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-join-path-checked" title="Permalink">#</a><a href="/packages/stdlib/text/url/resolve/source/#L123" title="View source at line 123">Source</a></span></div>
<div class="doc-body">

Join escaped path elements with lexical separator/dot cleaning and report malformed escapes.
Traversal above the root is clamped; the base path's absolute/relative form is preserved.

</div>
</article>

<article class="doc-entry" id="v-marshal-binary">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">marshal-binary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-marshal-binary" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L233" title="View source at line 233">Source</a></span></div>
<div class="doc-body">

Serialize a URL to its fresh byte representation.

</div>
</article>

<article class="doc-entry" id="v-omit-host">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">omit-host</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-omit-host" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L103" title="View source at line 103">Source</a></span></div>
<div class="doc-body">

Observe omit host without exposing mutable storage.

</div>
</article>

<article class="doc-entry" id="v-operation">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">operation</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-operation" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L169" title="View source at line 169">Source</a></span></div>
<div class="doc-body">

Observe the operation name associated with the failure.

</div>
</article>

<article class="doc-entry" id="v-parse">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-parse" title="Permalink">#</a><a href="/packages/stdlib/text/url/parser/source/#L172" title="View source at line 172">Source</a></span></div>
<div class="doc-body">

Parse an arbitrary byte URL/reference; fragment failures retain full original input context.

</div>
</article>

<article class="doc-entry" id="v-parse-query">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-query</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>)</code><span class="doc-sig-links"><a href="#v-parse-query" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L260" title="View source at line 260">Source</a></span></div>
<div class="doc-body">

Parse a query with a maximum of ten thousand raw ampersand-separated fields.

</div>
</article>

<article class="doc-entry" id="v-parse-query-limit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-query-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>)</code><span class="doc-sig-links"><a href="#v-parse-query-limit" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L253" title="View source at line 253">Source</a></span></div>
<div class="doc-body">

Parse query bytes with an inclusive field limit; zero disables the bound.
Valid fields survive malformed escapes and raw-semicolon fields. Excess raw
fields reject the complete query before decoding; offsets address original bytes.

</div>
</article>

<article class="doc-entry" id="v-parse-reference">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-reference</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-parse-reference" title="Permalink">#</a><a href="/packages/stdlib/text/url/resolve/source/#L108" title="View source at line 108">Source</a></span></div>
<div class="doc-body">

Parse and resolve reference bytes, retaining a typed parse failure and its exact input.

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

<article class="doc-entry" id="v-password">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">password</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-password" title="Permalink">#</a><a href="/packages/stdlib/text/url/userinfo/source/#L33" title="View source at line 33">Source</a></span></div>
<div class="doc-body">

Return a copied optional password, distinguishing absence from an empty password.

</div>
</article>

<article class="doc-entry" id="v-path">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-path" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L79" title="View source at line 79">Source</a></span></div>
<div class="doc-body">

Observe path as a fresh byte buffer.

</div>
</article>

<article class="doc-entry" id="v-path-escape">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">path-escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-path-escape" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L480" title="View source at line 480">Source</a></span></div>
<div class="doc-body">

Escape one arbitrary-byte path segment, including every slash inside the segment.

</div>
</article>

<article class="doc-entry" id="v-path-escape-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">path-escape-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-path-escape-text" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L496" title="View source at line 496">Source</a></span></div>
<div class="doc-body">

Escape UTF-8 text as an ASCII path segment; decoding remains byte based.

</div>
</article>

<article class="doc-entry" id="v-path-unescape">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">path-unescape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-path-unescape" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L484" title="View source at line 484">Source</a></span></div>
<div class="doc-body">

Percent-decode a path component without treating plus as a space.

</div>
</article>

<article class="doc-entry" id="v-port">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">port</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-port" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L210" title="View source at line 210">Source</a></span></div>
<div class="doc-body">

Return lexical decimal port bytes, including an empty result for an absent or empty port.

</div>
</article>

<article class="doc-entry" id="v-query">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">query</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code><span class="doc-sig-links"><a href="#v-query" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L214" title="View source at line 214">Source</a></span></div>
<div class="doc-body">

Parse raw query fields with the default bound, discarding malformed pairs and their diagnostics.

</div>
</article>

<article class="doc-entry" id="v-query-escape">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">query-escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-query-escape" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L488" title="View source at line 488">Source</a></span></div>
<div class="doc-body">

Escape one arbitrary-byte query key or value, using plus for space.

</div>
</article>

<article class="doc-entry" id="v-query-escape-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">query-escape-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-query-escape-text" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L500" title="View source at line 500">Source</a></span></div>
<div class="doc-body">

Escape UTF-8 text as an ASCII query component; decoding remains byte based.

</div>
</article>

<article class="doc-entry" id="v-query-unescape">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">query-unescape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-query-unescape" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L492" title="View source at line 492">Source</a></span></div>
<div class="doc-body">

Decode a query key or value, mapping plus to space and retaining arbitrary decoded bytes.

</div>
</article>

<article class="doc-entry" id="v-quote-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">quote-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-quote-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L131" title="View source at line 131">Source</a></span></div>
<div class="doc-body">

Produce an ASCII byte-exact quoted diagnostic; non-ASCII bytes use hexadecimal escapes.

</div>
</article>

<article class="doc-entry" id="v-raw-fragment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-fragment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-raw-fragment" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L95" title="View source at line 95">Source</a></span></div>
<div class="doc-body">

Observe raw fragment as a fresh byte buffer.

</div>
</article>

<article class="doc-entry" id="v-raw-path">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-raw-path" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L91" title="View source at line 91">Source</a></span></div>
<div class="doc-body">

Observe raw path as a fresh byte buffer.

</div>
</article>

<article class="doc-entry" id="v-raw-query">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-query</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-raw-query" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L87" title="View source at line 87">Source</a></span></div>
<div class="doc-body">

Observe raw query as a fresh byte buffer.

</div>
</article>

<article class="doc-entry" id="v-redacted">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redacted</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-redacted" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L218" title="View source at line 218">Source</a></span></div>
<div class="doc-body">

Return fresh URL bytes with a present password replaced by five lowercase x bytes.

</div>
</article>

<article class="doc-entry" id="v-render">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">render</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. (<span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-render" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L189" title="View source at line 189">Source</a></span></div>
<div class="doc-body">

Render any typed contextual error using its supplied cause formatter.

</div>
</article>

<article class="doc-entry" id="v-request-uri">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">request-uri</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-request-uri" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L225" title="View source at line 225">Source</a></span></div>
<div class="doc-body">

Render a request target, excluding fragment and using slash for an empty hierarchical path.

</div>
</article>

<article class="doc-entry" id="v-resolve-reference">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">resolve-reference</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-resolve-reference" title="Permalink">#</a><a href="/packages/stdlib/text/url/resolve/source/#L88" title="View source at line 88">Source</a></span></div>
<div class="doc-body">

Resolve an already parsed reference against a base with independent immutable result ownership.

</div>
</article>

<article class="doc-entry" id="v-scheme">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scheme</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-scheme" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L63" title="View source at line 63">Source</a></span></div>
<div class="doc-body">

Observe scheme as a fresh byte buffer.

</div>
</article>

<article class="doc-entry" id="v-temporary">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">temporary</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-temporary" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L181" title="View source at line 181">Source</a></span></div>
<div class="doc-body">

Observe explicit temporary classification; pure parsing failures are not temporary.

</div>
</article>

<article class="doc-entry" id="v-timeout">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">timeout</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-timeout" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L185" title="View source at line 185">Source</a></span></div>
<div class="doc-body">

Observe explicit timeout classification; pure parsing failures do not time out.

</div>
</article>

<article class="doc-entry" id="v-to-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-to-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L169" title="View source at line 169">Source</a></span></div>
<div class="doc-body">

Reassemble fresh URL bytes, preserving raw query and opaque bytes exactly.

</div>
</article>

<article class="doc-entry" id="v-to-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-to-text" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L184" title="View source at line 184">Source</a></span></div>
<div class="doc-body">

Decode rendered bytes as UTF-8 only when every preserved byte is valid text.

</div>
</article>

<article class="doc-entry" id="v-unescape">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unescape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-unescape" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L415" title="View source at line 415">Source</a></span></div>
<div class="doc-body">

Decode a complete component to fresh arbitrary bytes, or return a precise failure without partial output.

</div>
</article>

<article class="doc-entry" id="v-unescape-fragment-hint">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unescape-fragment-hint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-unescape-fragment-hint" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L476" title="View source at line 476">Source</a></span></div>
<div class="doc-body">

Decode a raw fragment hint only when its pchar spellings and percent triplets are valid.

</div>
</article>

<article class="doc-entry" id="v-unescape-path-hint">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unescape-path-hint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-unescape-path-hint" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L472" title="View source at line 472">Source</a></span></div>
<div class="doc-body">

Decode a raw path hint only when its pchar spellings and percent triplets are valid.

</div>
</article>

<article class="doc-entry" id="v-unmarshal-binary">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unmarshal-binary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-unmarshal-binary" title="Permalink">#</a><a href="/packages/stdlib/text/url/parser/source/#L190" title="View source at line 190">Source</a></span></div>
<div class="doc-body">

Decode the byte serialization by parsing a fresh immutable URL value.

</div>
</article>

<article class="doc-entry" id="v-url-opaque">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">url-opaque</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-url-opaque" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L67" title="View source at line 67">Source</a></span></div>
<div class="doc-body">

Observe opaque as a fresh byte buffer.

</div>
</article>

<article class="doc-entry" id="v-user">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">user</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a></code><span class="doc-sig-links"><a href="#v-user" title="Permalink">#</a><a href="/packages/stdlib/text/url/userinfo/source/#L21" title="View source at line 21">Source</a></span></div>
<div class="doc-body">

Construct user information without a password, copying arbitrary username bytes.

</div>
</article>

<article class="doc-entry" id="v-user-password">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">user-password</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a></code><span class="doc-sig-links"><a href="#v-user-password" title="Permalink">#</a><a href="/packages/stdlib/text/url/userinfo/source/#L25" title="View source at line 25">Source</a></span></div>
<div class="doc-body">

Construct user information with a present password, copying both byte buffers.

</div>
</article>

<article class="doc-entry" id="v-userinfo">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">userinfo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a></code><span class="doc-sig-links"><a href="#v-userinfo" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L71" title="View source at line 71">Source</a></span></div>
<div class="doc-body">

Observe user without exposing mutable storage.

</div>
</article>

<article class="doc-entry" id="v-username">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">username</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-username" title="Permalink">#</a><a href="/packages/stdlib/text/url/userinfo/source/#L29" title="View source at line 29">Source</a></span></div>
<div class="doc-body">

Return fresh username bytes without decoding them as text.

</div>
</article>

<article class="doc-entry" id="v-values-add">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code><span class="doc-sig-links"><a href="#v-values-add" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L141" title="View source at line 141">Source</a></span></div>
<div class="doc-body">

Append a copied value to a key and return a new multimap version.

</div>
</article>

<article class="doc-entry" id="v-values-clone">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-clone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code><span class="doc-sig-links"><a href="#v-values-clone" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L137" title="View source at line 137">Source</a></span></div>
<div class="doc-body">

Retain an independent immutable version with no externally mutable aliases.

</div>
</article>

<article class="doc-entry" id="v-values-delete">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-delete</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code><span class="doc-sig-links"><a href="#v-values-delete" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L157" title="View source at line 157">Source</a></span></div>
<div class="doc-body">

Remove a key and all its values while retaining earlier versions unchanged.

</div>
</article>

<article class="doc-entry" id="v-values-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code><span class="doc-sig-links"><a href="#v-values-empty" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L129" title="View source at line 129">Source</a></span></div>
<div class="doc-body">

Construct an empty immutable query multimap.

</div>
</article>

<article class="doc-entry" id="v-values-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-values-encode" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L217" title="View source at line 217">Source</a></span></div>
<div class="doc-body">

Render sorted keys and insertion-ordered values as ASCII query bytes, omitting empty lists.

</div>
</article>

<article class="doc-entry" id="v-values-from-pairs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-from-pairs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code><span class="doc-sig-links"><a href="#v-values-from-pairs" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L191" title="View source at line 191">Source</a></span></div>
<div class="doc-body">

Snapshot pairs in order, replacing earlier lists when a key is repeated.

</div>
</article>

<article class="doc-entry" id="v-values-get">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-values-get" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L165" title="View source at line 165">Source</a></span></div>
<div class="doc-body">

Return a fresh first value, or fresh empty bytes for absent or empty-list keys.

</div>
</article>

<article class="doc-entry" id="v-values-get-all">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-get-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-values-get-all" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L172" title="View source at line 172">Source</a></span></div>
<div class="doc-body">

Return fresh value buffers in insertion order; absent and empty-list keys return an empty list.

</div>
</article>

<article class="doc-entry" id="v-values-has">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-has</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-values-has" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L161" title="View source at line 161">Source</a></span></div>
<div class="doc-body">

Test key presence independently of whether its value list is empty.

</div>
</article>

<article class="doc-entry" id="v-values-pairs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-pairs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-values-pairs" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L187" title="View source at line 187">Source</a></span></div>
<div class="doc-body">

Return keys in raw-byte order and copied value lists in insertion order.

</div>
</article>

<article class="doc-entry" id="v-values-set">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code><span class="doc-sig-links"><a href="#v-values-set" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L147" title="View source at line 147">Source</a></span></div>
<div class="doc-body">

Replace a key's values with one copied value.

</div>
</article>

<article class="doc-entry" id="v-values-set-all">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-set-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code><span class="doc-sig-links"><a href="#v-values-set-all" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L153" title="View source at line 153">Source</a></span></div>
<div class="doc-body">

Replace a key with a copied list; an empty list keeps the key present but emits no encoded pair.

</div>
</article>

<article class="doc-entry" id="v-values-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-values-size" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L133" title="View source at line 133">Source</a></span></div>
<div class="doc-body">

Count distinct keys, including keys with an empty value list.

</div>
</article>

<article class="doc-entry" id="v-with-fragment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-fragment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-with-fragment" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L133" title="View source at line 133">Source</a></span></div>
<div class="doc-body">

Set an escaped fragment, preserving a noncanonical raw hint and decoded bytes.

</div>
</article>

<article class="doc-entry" id="v-with-path">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-with-path" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L125" title="View source at line 125">Source</a></span></div>
<div class="doc-body">

Set an escaped path on a copied field snapshot, preserving a noncanonical raw hint.

</div>
</article>
