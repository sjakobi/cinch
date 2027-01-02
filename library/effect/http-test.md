# effect/http-test

In-memory HTTP ResponseRecorder, request builder and loopback wire/socket testing helpers.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/http-test</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/http-test/source/">View source</a><a href="/packages/search/?q=%2Beffect/http-test">Search module</a><a href="/reference-sources/effect/http-test.cinch" download="http-test.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [effect/http/server](http/server.md), [effect/net](net.md), [text/http](../text/http.md).

<details class="doc-notes"><summary>Module notes</summary>

HTTP testing utilities: in-memory ResponseRecorder, synthetic request construction,
pure and effectful handler recording, in-memory wire roundtrips, and loopback Effect.Net helpers.

ResponseRecorder captures status code, canonical header snapshots (taken at the first header write
so later header mutations do not alter the finalized result), body chunks, and flush state without
opening sockets. Loopback helpers pair directly with Effect.Http.Server and Effect.Net for live
TCP integration tests.

</details>

<details class="doc-synopsis"><summary>Synopsis (23 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-ResponseRecorder">ResponseRecorder</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ResponseRecorder</strong></code></li><li><a class="syn-name" href="#v-httptest-exchange-loopback">httptest-exchange-loopback</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">httptest-exchange-loopback</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/server/#t-Error" title="effect/http/server.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-httptest-new-recorder">httptest-new-recorder</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">httptest-new-recorder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a></code></li><li><a class="syn-name" href="#v-httptest-new-request">httptest-new-request</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">httptest-new-request</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a></code></li><li><a class="syn-name" href="#v-httptest-record">httptest-record</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">httptest-record</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/server/#t-Handler" title="effect/http/server.Handler">Handler</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a></code></li><li><a class="syn-name" href="#v-httptest-record-mux">httptest-record-mux</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">httptest-record-mux</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-ServeMux" title="text/http.ServeMux">ServeMux</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/server/#t-Handler" title="effect/http/server.Handler">Handler</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a></code></li><li><a class="syn-name" href="#v-httptest-record-writer">httptest-record-writer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">httptest-record-writer</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a></code></li><li><a class="syn-name" href="#v-httptest-serve-loopback">httptest-serve-loopback</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">httptest-serve-loopback</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/server/#t-Handler" title="effect/http/server.Handler">Handler</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/server/#t-Error" title="effect/http/server.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-httptest-serve-loopback-with">httptest-serve-loopback-with</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">httptest-serve-loopback-with</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/server/#t-Config" title="effect/http/server.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/server/#t-Handler" title="effect/http/server.Handler">Handler</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/server/#t-Error" title="effect/http/server.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-httptest-serve-wire">httptest-serve-wire</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">httptest-serve-wire</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/server/#t-Handler" title="effect/http/server.Handler">Handler</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/server/#t-Error" title="effect/http/server.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireResponse" title="text/http.WireResponse">WireResponse</a></code></li><li><a class="syn-name" href="#v-recorder-add-header">recorder-add-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">recorder-add-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a></code></li><li><a class="syn-name" href="#v-recorder-body">recorder-body</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">recorder-body</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-recorder-body-string">recorder-body-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">recorder-body-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-recorder-code">recorder-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">recorder-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-recorder-del-header">recorder-del-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">recorder-del-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a></code></li><li><a class="syn-name" href="#v-recorder-flush">recorder-flush</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">recorder-flush</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a></code></li><li><a class="syn-name" href="#v-recorder-flushed">recorder-flushed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">recorder-flushed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-recorder-header">recorder-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">recorder-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-Header" title="text/http.Header">Header</a></code></li><li><a class="syn-name" href="#v-recorder-result">recorder-result</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">recorder-result</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireResponse" title="text/http.WireResponse">WireResponse</a></code></li><li><a class="syn-name" href="#v-recorder-set-header">recorder-set-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">recorder-set-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a></code></li><li><a class="syn-name" href="#v-recorder-write">recorder-write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">recorder-write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a></code></li><li><a class="syn-name" href="#v-recorder-write-header">recorder-write-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">recorder-write-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a></code></li><li><a class="syn-name" href="#v-recorder-write-string">recorder-write-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">recorder-write-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-ResponseRecorder">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ResponseRecorder</strong></code><span class="doc-sig-links"><a href="#t-ResponseRecorder" title="Permalink">#</a><a href="/packages/stdlib/effect/http-test/source/#L44" title="View source at line 44">Source</a></span></div>
<div class="doc-body">

An immutable in-memory HTTP response recorder capturing status code, live header map,
header snapshot taken when WriteHeader fires, reversed body chunks, wrote-header flag, and flushed flag.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ResponseRecorder"><code><strong class="tok-constructor">ResponseRecorder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-Header" title="text/http.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-Header" title="text/http.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a></code><div class="doc-child-prose">Recorder fields in the order listed above.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-httptest-exchange-loopback">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">httptest-exchange-loopback</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/server/#t-Error" title="effect/http/server.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-httptest-exchange-loopback" title="Permalink">#</a><a href="/packages/stdlib/effect/http-test/source/#L233" title="View source at line 233">Source</a></span></div>
<div class="doc-body">

Send raw HTTP/1.1 wire bytes to host:port over Effect.Net and read all response bytes until EOF.

</div>
</article>

<article class="doc-entry" id="v-httptest-new-recorder">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">httptest-new-recorder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a></code><span class="doc-sig-links"><a href="#v-httptest-new-recorder" title="Permalink">#</a><a href="/packages/stdlib/effect/http-test/source/#L49" title="View source at line 49">Source</a></span></div>
<div class="doc-body">

Create a fresh ResponseRecorder initialized with status 200 and empty headers and body.

</div>
</article>

<article class="doc-entry" id="v-httptest-new-request">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">httptest-new-request</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a></code><span class="doc-sig-links"><a href="#v-httptest-new-request" title="Permalink">#</a><a href="/packages/stdlib/effect/http-test/source/#L161" title="View source at line 161">Source</a></span></div>
<div class="doc-body">

Construct a synthetic incoming HTTP/1.1 request suitable for passing directly to handlers.
Defaults empty method to "GET", missing host to "example.com", and remote address to "192.0.2.1:1234".

</div>
</article>

<article class="doc-entry" id="v-httptest-record">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">httptest-record</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/server/#t-Handler" title="effect/http/server.Handler">Handler</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a></code><span class="doc-sig-links"><a href="#v-httptest-record" title="Permalink">#</a><a href="/packages/stdlib/effect/http-test/source/#L168" title="View source at line 168">Source</a></span></div>
<div class="doc-body">

Execute an effectful HttpHandler in memory against a request and capture its response in a ResponseRecorder.

</div>
</article>

<article class="doc-entry" id="v-httptest-record-mux">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">httptest-record-mux</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-ServeMux" title="text/http.ServeMux">ServeMux</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/server/#t-Handler" title="effect/http/server.Handler">Handler</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a></code><span class="doc-sig-links"><a href="#v-httptest-record-mux" title="Permalink">#</a><a href="/packages/stdlib/effect/http-test/source/#L174" title="View source at line 174">Source</a></span></div>
<div class="doc-body">

Execute a ServeMux of HttpHandlers in memory against a request and capture the result in a ResponseRecorder.

</div>
</article>

<article class="doc-entry" id="v-httptest-record-writer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">httptest-record-writer</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a></code><span class="doc-sig-links"><a href="#v-httptest-record-writer" title="Permalink">#</a><a href="/packages/stdlib/effect/http-test/source/#L194" title="View source at line 194">Source</a></span></div>
<div class="doc-body">

Execute a pure ResponseRecorder-transforming handler against a request without IO effects.

</div>
</article>

<article class="doc-entry" id="v-httptest-serve-loopback">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">httptest-serve-loopback</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/server/#t-Handler" title="effect/http/server.Handler">Handler</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/server/#t-Error" title="effect/http/server.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-httptest-serve-loopback" title="Permalink">#</a><a href="/packages/stdlib/effect/http-test/source/#L213" title="View source at line 213">Source</a></span></div>
<div class="doc-body">

Connect to a loopback TCP test peer at host:port, serve HTTP/1.1 with default config, and close the socket.

</div>
</article>

<article class="doc-entry" id="v-httptest-serve-loopback-with">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">httptest-serve-loopback-with</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/server/#t-Config" title="effect/http/server.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/server/#t-Handler" title="effect/http/server.Handler">Handler</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/server/#t-Error" title="effect/http/server.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-httptest-serve-loopback-with" title="Permalink">#</a><a href="/packages/stdlib/effect/http-test/source/#L224" title="View source at line 224">Source</a></span></div>
<div class="doc-body">

Connect to a loopback TCP test peer at host:port, serve HTTP/1.1 with explicit config, and close the socket.

</div>
</article>

<article class="doc-entry" id="v-httptest-serve-wire">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">httptest-serve-wire</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/server/#t-Handler" title="effect/http/server.Handler">Handler</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/server/#t-Error" title="effect/http/server.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireResponse" title="text/http.WireResponse">WireResponse</a></code><span class="doc-sig-links"><a href="#v-httptest-serve-wire" title="Permalink">#</a><a href="/packages/stdlib/effect/http-test/source/#L198" title="View source at line 198">Source</a></span></div>
<div class="doc-body">

Perform a full HTTP/1.1 wire serialization, server parsing/dispatch, and response parsing roundtrip in memory.

</div>
</article>

<article class="doc-entry" id="v-recorder-add-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">recorder-add-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a></code><span class="doc-sig-links"><a href="#v-recorder-add-header" title="Permalink">#</a><a href="/packages/stdlib/effect/http-test/source/#L63" title="View source at line 63">Source</a></span></div>
<div class="doc-body">

Append a header value on the recorder's staging header map.

</div>
</article>

<article class="doc-entry" id="v-recorder-body">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">recorder-body</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-recorder-body" title="Permalink">#</a><a href="/packages/stdlib/effect/http-test/source/#L108" title="View source at line 108">Source</a></span></div>
<div class="doc-body">

The concatenated body bytes written to the recorder.

</div>
</article>

<article class="doc-entry" id="v-recorder-body-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">recorder-body-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-recorder-body-string" title="Permalink">#</a><a href="/packages/stdlib/effect/http-test/source/#L112" title="View source at line 112">Source</a></span></div>
<div class="doc-body">

The recorded body decoded as UTF-8 text (empty string on invalid UTF-8).

</div>
</article>

<article class="doc-entry" id="v-recorder-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">recorder-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-recorder-code" title="Permalink">#</a><a href="/packages/stdlib/effect/http-test/source/#L104" title="View source at line 104">Source</a></span></div>
<div class="doc-body">

The recorded HTTP status code (200 by default).

</div>
</article>

<article class="doc-entry" id="v-recorder-del-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">recorder-del-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a></code><span class="doc-sig-links"><a href="#v-recorder-del-header" title="Permalink">#</a><a href="/packages/stdlib/effect/http-test/source/#L69" title="View source at line 69">Source</a></span></div>
<div class="doc-body">

Delete a header from the recorder's staging header map.

</div>
</article>

<article class="doc-entry" id="v-recorder-flush">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">recorder-flush</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a></code><span class="doc-sig-links"><a href="#v-recorder-flush" title="Permalink">#</a><a href="/packages/stdlib/effect/http-test/source/#L97" title="View source at line 97">Source</a></span></div>
<div class="doc-body">

Mark the recorder as flushed, implicitly writing status 200 if headers have not been written yet.

</div>
</article>

<article class="doc-entry" id="v-recorder-flushed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">recorder-flushed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-recorder-flushed" title="Permalink">#</a><a href="/packages/stdlib/effect/http-test/source/#L118" title="View source at line 118">Source</a></span></div>
<div class="doc-body">

Whether recorder-flush was called.

</div>
</article>

<article class="doc-entry" id="v-recorder-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">recorder-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-Header" title="text/http.Header">Header</a></code><span class="doc-sig-links"><a href="#v-recorder-header" title="Permalink">#</a><a href="/packages/stdlib/effect/http-test/source/#L53" title="View source at line 53">Source</a></span></div>
<div class="doc-body">

Read the recorder's current staging header map.

</div>
</article>

<article class="doc-entry" id="v-recorder-result">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">recorder-result</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireResponse" title="text/http.WireResponse">WireResponse</a></code><span class="doc-sig-links"><a href="#v-recorder-result" title="Permalink">#</a><a href="/packages/stdlib/effect/http-test/source/#L122" title="View source at line 122">Source</a></span></div>
<div class="doc-body">

Finalize the recorder into an immutable HttpWireResponse using the snapshotted headers.

</div>
</article>

<article class="doc-entry" id="v-recorder-set-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">recorder-set-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a></code><span class="doc-sig-links"><a href="#v-recorder-set-header" title="Permalink">#</a><a href="/packages/stdlib/effect/http-test/source/#L57" title="View source at line 57">Source</a></span></div>
<div class="doc-body">

Set a header on the recorder's staging header map.

</div>
</article>

<article class="doc-entry" id="v-recorder-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">recorder-write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a></code><span class="doc-sig-links"><a href="#v-recorder-write" title="Permalink">#</a><a href="/packages/stdlib/effect/http-test/source/#L82" title="View source at line 82">Source</a></span></div>
<div class="doc-body">

Append body bytes to the recorder, implicitly writing status 200 and detecting Content-Type on the first write.

</div>
</article>

<article class="doc-entry" id="v-recorder-write-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">recorder-write-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a></code><span class="doc-sig-links"><a href="#v-recorder-write-header" title="Permalink">#</a><a href="/packages/stdlib/effect/http-test/source/#L75" title="View source at line 75">Source</a></span></div>
<div class="doc-body">

Record the HTTP status code and snapshot the current headers on the first call; subsequent calls are ignored.

</div>
</article>

<article class="doc-entry" id="v-recorder-write-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">recorder-write-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http-test/#t-ResponseRecorder" title="effect/http-test.ResponseRecorder">ResponseRecorder</a></code><span class="doc-sig-links"><a href="#v-recorder-write-string" title="Permalink">#</a><a href="/packages/stdlib/effect/http-test/source/#L93" title="View source at line 93">Source</a></span></div>
<div class="doc-body">

Append UTF-8 string bytes to the recorder.

</div>
</article>
