# effect/http/util

HTTP/1.1 wire request/response dumping, strict chunked codecs, hop-by-hop header stripping, and HTTP/HTTPS ReverseProxy forwarding.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/http/util</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/http/util/source/">View source</a><a href="/packages/search/?q=%2Beffect/http/util">Search module</a><a href="/reference-sources/effect/http/util.cinch" download="util.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [crypto/tls](../../crypto/tls.md), [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/bytes/build](../../data/bytes/build.md), [data/list](../../data/list.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [effect/http](../http.md), [effect/http/server](server.md), [effect/tls](../tls.md), [text/http](../../text/http.md), [text/show](../../text/show.md).

<details class="doc-notes"><summary>Module notes</summary>

HTTP/1.1 wire diagnostics, strict chunked transfer-encoding helpers, RFC 7230 hop-by-hop
header filtering, and a configurable HTTP/HTTPS reverse proxy built over Effect.Http,
Effect.Http.Server, and Effect.Tls.

Pure wire helpers (`dump-request`, `dump-response`, `chunked-encode`, `chunked-decode`, and
`strip-hop-by-hop-headers`) operate directly on `Text.Http` values and byte buffers without
I/O. `ReverseProxy` forwards incoming `HttpWireRequest` values to HTTP or TLS 1.3 HTTPS
upstreams, stripping hop-by-hop headers in both directions, joining base paths, populating
`X-Forwarded-*` headers, applying optional request rewrites and response modifiers, and
plugging directly into `Effect.Http.Server` handlers and `ServeMux`.

</details>

<details class="doc-synopsis"><summary>Synopsis (21 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-ProxyTarget">ProxyTarget</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ProxyTarget</strong></code></li><li><a class="syn-name" href="#t-ReverseProxy">ReverseProxy</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ReverseProxy</strong> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>)</code></li><li><a class="syn-name" href="#v-chunked-decode">chunked-decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">chunked-decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-ProtoError" title="text/http.ProtoError">ProtoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-chunked-encode">chunked-encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">chunked-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-dump-request">dump-request</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dump-request</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-dump-response">dump-response</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dump-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireResponse" title="text/http.WireResponse">WireResponse</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-proxy-target-base-path">proxy-target-base-path</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">proxy-target-base-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ProxyTarget" title="effect/http/util.ProxyTarget">ProxyTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-proxy-target-host">proxy-target-host</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">proxy-target-host</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ProxyTarget" title="effect/http/util.ProxyTarget">ProxyTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-proxy-target-port">proxy-target-port</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">proxy-target-port</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ProxyTarget" title="effect/http/util.ProxyTarget">ProxyTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-proxy-target-scheme">proxy-target-scheme</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">proxy-target-scheme</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ProxyTarget" title="effect/http/util.ProxyTarget">ProxyTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-reverse-proxy-forward">reverse-proxy-forward</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reverse-proxy-forward</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireResponse" title="text/http.WireResponse">WireResponse</a></code></li><li><a class="syn-name" href="#v-reverse-proxy-forward-tls">reverse-proxy-forward-tls</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reverse-proxy-forward-tls</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireResponse" title="text/http.WireResponse">WireResponse</a></code></li><li><a class="syn-name" href="#v-reverse-proxy-handler">reverse-proxy-handler</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reverse-proxy-handler</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/server/#t-Handler" title="effect/http/server.Handler">Handler</a></code></li><li><a class="syn-name" href="#v-reverse-proxy-single-host">reverse-proxy-single-host</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reverse-proxy-single-host</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span></code></li><li><a class="syn-name" href="#v-reverse-proxy-target">reverse-proxy-target</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reverse-proxy-target</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ProxyTarget" title="effect/http/util.ProxyTarget">ProxyTarget</a></code></li><li><a class="syn-name" href="#v-reverse-proxy-with-client-ip">reverse-proxy-with-client-ip</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reverse-proxy-with-client-ip</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span></code></li><li><a class="syn-name" href="#v-reverse-proxy-with-error-handler">reverse-proxy-with-error-handler</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reverse-proxy-with-error-handler</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireResponse" title="text/http.WireResponse">WireResponse</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span></code></li><li><a class="syn-name" href="#v-reverse-proxy-with-modify-response">reverse-proxy-with-modify-response</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reverse-proxy-with-modify-response</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireResponse" title="text/http.WireResponse">WireResponse</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireResponse" title="text/http.WireResponse">WireResponse</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span></code></li><li><a class="syn-name" href="#v-reverse-proxy-with-rewrite">reverse-proxy-with-rewrite</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reverse-proxy-with-rewrite</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span></code></li><li><a class="syn-name" href="#v-reverse-proxy-with-tls">reverse-proxy-with-tls</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reverse-proxy-with-tls</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span></code></li><li><a class="syn-name" href="#v-strip-hop-by-hop-headers">strip-hop-by-hop-headers</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">strip-hop-by-hop-headers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-ProxyTarget">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ProxyTarget</strong></code><span class="doc-sig-links"><a href="#t-ProxyTarget" title="Permalink">#</a><a href="/packages/stdlib/effect/http/util/source/#L384" title="View source at line 384">Source</a></span></div>
<div class="doc-body">

Upstream target destination for a reverse proxy: scheme (`"http"` or `"https"`), host, port, and base path.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ProxyTarget"><code><strong class="tok-constructor">ProxyTarget</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ProxyTarget" title="effect/http/util.ProxyTarget">ProxyTarget</a></code><div class="doc-child-prose">Construct a target from scheme, host, port, and base path.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ReverseProxy">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ReverseProxy</strong> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>)</code><span class="doc-sig-links"><a href="#t-ReverseProxy" title="Permalink">#</a><a href="/packages/stdlib/effect/http/util/source/#L405" title="View source at line 405">Source</a></span></div>
<div class="doc-body">

Configurable HTTP/HTTPS reverse proxy scoped to region `r`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ReverseProxy"><code><strong class="tok-constructor">ReverseProxy</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">r</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ProxyTarget" title="effect/http/util.ProxyTarget">ProxyTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireResponse" title="text/http.WireResponse">WireResponse</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireResponse" title="text/http.WireResponse">WireResponse</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireResponse" title="text/http.WireResponse">WireResponse</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span></code><div class="doc-child-prose">Proxy configuration: upstream target, optional request rewriter, optional response modifier, optional error handler, optional TLS 1.3 configuration, and optional client IP override.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-chunked-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">chunked-decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-ProtoError" title="text/http.ProtoError">ProtoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-chunked-decode" title="Permalink">#</a><a href="/packages/stdlib/effect/http/util/source/#L271" title="View source at line 271">Source</a></span></div>
<div class="doc-body">

Decode an HTTP/1.1 chunked transfer-encoded payload with strict hex and CRLF validation.

</div>
</article>

<article class="doc-entry" id="v-chunked-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">chunked-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-chunked-encode" title="Permalink">#</a><a href="/packages/stdlib/effect/http/util/source/#L234" title="View source at line 234">Source</a></span></div>
<div class="doc-body">

Encode `payload` into HTTP/1.1 chunked transfer-encoding using chunks of at most `chunk-size` bytes
(`0` defaults to `4096`).

</div>
</article>

<article class="doc-entry" id="v-dump-request">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dump-request</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-dump-request" title="Permalink">#</a><a href="/packages/stdlib/effect/http/util/source/#L187" title="View source at line 187">Source</a></span></div>
<div class="doc-body">

Render an `HttpWireRequest` in RFC 7230 HTTP/1.1 wire format, including body bytes when `include-body` is `True`.

</div>
</article>

<article class="doc-entry" id="v-dump-response">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dump-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireResponse" title="text/http.WireResponse">WireResponse</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-dump-response" title="Permalink">#</a><a href="/packages/stdlib/effect/http/util/source/#L209" title="View source at line 209">Source</a></span></div>
<div class="doc-body">

Render an `HttpWireResponse` in RFC 7230 HTTP/1.1 wire format, including body bytes when `include-body` is `True`.

</div>
</article>

<article class="doc-entry" id="v-proxy-target-base-path">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">proxy-target-base-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ProxyTarget" title="effect/http/util.ProxyTarget">ProxyTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-proxy-target-base-path" title="Permalink">#</a><a href="/packages/stdlib/effect/http/util/source/#L401" title="View source at line 401">Source</a></span></div>
<div class="doc-body">

Return the upstream target base path prefix.

</div>
</article>

<article class="doc-entry" id="v-proxy-target-host">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">proxy-target-host</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ProxyTarget" title="effect/http/util.ProxyTarget">ProxyTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-proxy-target-host" title="Permalink">#</a><a href="/packages/stdlib/effect/http/util/source/#L393" title="View source at line 393">Source</a></span></div>
<div class="doc-body">

Return the upstream target hostname or IP literal.

</div>
</article>

<article class="doc-entry" id="v-proxy-target-port">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">proxy-target-port</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ProxyTarget" title="effect/http/util.ProxyTarget">ProxyTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-proxy-target-port" title="Permalink">#</a><a href="/packages/stdlib/effect/http/util/source/#L397" title="View source at line 397">Source</a></span></div>
<div class="doc-body">

Return the upstream target TCP port.

</div>
</article>

<article class="doc-entry" id="v-proxy-target-scheme">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">proxy-target-scheme</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ProxyTarget" title="effect/http/util.ProxyTarget">ProxyTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-proxy-target-scheme" title="Permalink">#</a><a href="/packages/stdlib/effect/http/util/source/#L389" title="View source at line 389">Source</a></span></div>
<div class="doc-body">

Return the upstream target scheme (`"http"` or `"https"`).

</div>
</article>

<article class="doc-entry" id="v-reverse-proxy-forward">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reverse-proxy-forward</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireResponse" title="text/http.WireResponse">WireResponse</a></code><span class="doc-sig-links"><a href="#v-reverse-proxy-forward" title="Permalink">#</a><a href="/packages/stdlib/effect/http/util/source/#L584" title="View source at line 584">Source</a></span></div>
<div class="doc-body">

Forward an incoming `HttpWireRequest` to the configured upstream (HTTP or TLS 1.3 HTTPS),
stripping hop-by-hop headers in both directions, applying rewrite and response-modifier hooks,
and returning a 502 Bad Gateway (or custom error-handler) response on upstream failure.

</div>
</article>

<article class="doc-entry" id="v-reverse-proxy-forward-tls">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reverse-proxy-forward-tls</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireResponse" title="text/http.WireResponse">WireResponse</a></code><span class="doc-sig-links"><a href="#v-reverse-proxy-forward-tls" title="Permalink">#</a><a href="/packages/stdlib/effect/http/util/source/#L588" title="View source at line 588">Source</a></span></div>
<div class="doc-body">

Forward an incoming `HttpWireRequest` to an HTTP or TLS 1.3 HTTPS upstream target.

</div>
</article>

<article class="doc-entry" id="v-reverse-proxy-handler">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reverse-proxy-handler</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/server/#t-Handler" title="effect/http/server.Handler">Handler</a></code><span class="doc-sig-links"><a href="#v-reverse-proxy-handler" title="Permalink">#</a><a href="/packages/stdlib/effect/http/util/source/#L612" title="View source at line 612">Source</a></span></div>
<div class="doc-body">

Adapt a `ReverseProxy` into an `HttpHandler` that plugs directly into `Effect.Http.Server` and `ServeMux`.

</div>
</article>

<article class="doc-entry" id="v-reverse-proxy-single-host">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reverse-proxy-single-host</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span></code><span class="doc-sig-links"><a href="#v-reverse-proxy-single-host" title="Permalink">#</a><a href="/packages/stdlib/effect/http/util/source/#L411" title="View source at line 411">Source</a></span></div>
<div class="doc-body">

Create a single-host `ReverseProxy` forwarding to `scheme://host:port<base-path>`.

</div>
</article>

<article class="doc-entry" id="v-reverse-proxy-target">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reverse-proxy-target</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ProxyTarget" title="effect/http/util.ProxyTarget">ProxyTarget</a></code><span class="doc-sig-links"><a href="#v-reverse-proxy-target" title="Permalink">#</a><a href="/packages/stdlib/effect/http/util/source/#L416" title="View source at line 416">Source</a></span></div>
<div class="doc-body">

Return the configured `ProxyTarget` of a reverse proxy.

</div>
</article>

<article class="doc-entry" id="v-reverse-proxy-with-client-ip">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reverse-proxy-with-client-ip</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span></code><span class="doc-sig-links"><a href="#v-reverse-proxy-with-client-ip" title="Permalink">#</a><a href="/packages/stdlib/effect/http/util/source/#L440" title="View source at line 440">Source</a></span></div>
<div class="doc-body">

Configure an explicit client IP address appended to `X-Forwarded-For` on forwarded requests.

</div>
</article>

<article class="doc-entry" id="v-reverse-proxy-with-error-handler">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reverse-proxy-with-error-handler</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireResponse" title="text/http.WireResponse">WireResponse</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span></code><span class="doc-sig-links"><a href="#v-reverse-proxy-with-error-handler" title="Permalink">#</a><a href="/packages/stdlib/effect/http/util/source/#L430" title="View source at line 430">Source</a></span></div>
<div class="doc-body">

Attach a custom error handler mapping an upstream failure diagnostic to an `HttpWireResponse`.

</div>
</article>

<article class="doc-entry" id="v-reverse-proxy-with-modify-response">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reverse-proxy-with-modify-response</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireResponse" title="text/http.WireResponse">WireResponse</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireResponse" title="text/http.WireResponse">WireResponse</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span></code><span class="doc-sig-links"><a href="#v-reverse-proxy-with-modify-response" title="Permalink">#</a><a href="/packages/stdlib/effect/http/util/source/#L425" title="View source at line 425">Source</a></span></div>
<div class="doc-body">

Attach a response modifier invoked on each upstream response after hop-by-hop stripping.

</div>
</article>

<article class="doc-entry" id="v-reverse-proxy-with-rewrite">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reverse-proxy-with-rewrite</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireRequest" title="text/http.WireRequest">WireRequest</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span></code><span class="doc-sig-links"><a href="#v-reverse-proxy-with-rewrite" title="Permalink">#</a><a href="/packages/stdlib/effect/http/util/source/#L420" title="View source at line 420">Source</a></span></div>
<div class="doc-body">

Attach a request rewrite function invoked on each outbound proxy request before forwarding.

</div>
</article>

<article class="doc-entry" id="v-reverse-proxy-with-tls">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reverse-proxy-with-tls</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/util/#t-ReverseProxy" title="effect/http/util.ReverseProxy">ReverseProxy</a> <span class="tok-variable">r</span></code><span class="doc-sig-links"><a href="#v-reverse-proxy-with-tls" title="Permalink">#</a><a href="/packages/stdlib/effect/http/util/source/#L435" title="View source at line 435">Source</a></span></div>
<div class="doc-body">

Attach a TLS 1.3 `TlsConfig` used when forwarding to `https` upstream targets.

</div>
</article>

<article class="doc-entry" id="v-strip-hop-by-hop-headers">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">strip-hop-by-hop-headers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code><span class="doc-sig-links"><a href="#v-strip-hop-by-hop-headers" title="Permalink">#</a><a href="/packages/stdlib/effect/http/util/source/#L363" title="View source at line 363">Source</a></span></div>
<div class="doc-body">

Remove RFC 7230 §6.1 hop-by-hop headers (`Connection`, `Keep-Alive`, `Proxy-Authenticate`,
`Proxy-Authorization`, `Proxy-Connection`, `Te`, `Trailers`, `Transfer-Encoding`, `Upgrade`)
plus any additional header field names listed inside `Connection` header values.

</div>
</article>
