# net/http/client/compat

Tier-2 Client Compatibility Adapter (`net/http/client/compat`) bridging ergonomic `effect/http` (`Request` / `Response`) and `text/http` (`WireResponse`) values onto the zero-copy `net/http/v1/conn` and `net/http/v1/parser` DMA pipelines.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/http/client/compat</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/http/client/compat/source/">View source</a><a href="/packages/search/?q=%2Bnet/http/client/compat">Search module</a><a href="/reference-sources/net/http/client/compat.cinch" download="compat.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../../data/bool.md), [data/bytes](../../../data/bytes.md), [data/core](../../../data/core.md), [data/list](../../../data/list.md), [data/machine](../../../data/machine.md), [data/nat](../../../data/nat.md), [data/option](../../../data/option.md), [data/string](../../../data/string.md), [effect/http](../../../effect/http.md), [net/http/types](../types.md), [net/http/v1/conn](../v1/conn.md), [net/http/v1/parser](../v1/parser.md), [prim/atomic](../../../prim/atomic.md), [text/http](../../../text/http.md).

<details class="doc-notes"><summary>Module notes</summary>

Tier-2 Client Compatibility Adapter (`Net.Http.Client.Compat`) bridging
ergonomic `Effect.Http` (`HttpRequest` / `HttpResponse`) and `Text.Http`
(`HttpWireResponse`) values onto the zero-copy `Net.Http.V1.Conn` and
`Net.Http.V1.Parser` DMA pipelines.

Mirrors `Net.Http.Compat` for the client side:
  * `compat-client-serialize-request-dma` serializes `Effect.Http.HttpRequest`
    directly into caller-owned DMA TX buffers via injection-safe
    `Net.Http.V1.Conn.h1-serialize-request-dma`.
  * `compat-client-response-from-dma` materializes `Effect.Http.HttpResponse`
    from a SIMD-parsed `ResponseView` + DMA RX buffer + body slice.
  * `compat-client-wire-response-from-dma` materializes `Text.Http.HttpWireResponse`
    from the same zero-copy `ResponseView` + DMA RX buffer + body slice.

</details>

<details class="doc-synopsis" open><summary>Synopsis (4 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#v-client-response-from-dma">client-response-from-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">client-response-from-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/parser/#t-ResponseView" title="net/http/v1/parser.ResponseView">ResponseView</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/#t-Response" title="effect/http.Response">Response</a></code></li><li><a class="syn-name" href="#v-client-serialize-request-dma">client-serialize-request-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">client-serialize-request-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/#t-Request" title="effect/http.Request">Request</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-client-serialize-request-dma-port">client-serialize-request-dma-port</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">client-serialize-request-dma-port</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/#t-Request" title="effect/http.Request">Request</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-client-wire-response-from-dma">client-wire-response-from-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">client-wire-response-from-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/parser/#t-ResponseView" title="net/http/v1/parser.ResponseView">ResponseView</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireResponse" title="text/http.WireResponse">WireResponse</a></code></li></ul>
</details>

# Values

<article class="doc-entry" id="v-client-response-from-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">client-response-from-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/parser/#t-ResponseView" title="net/http/v1/parser.ResponseView">ResponseView</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/#t-Response" title="effect/http.Response">Response</a></code><span class="doc-sig-links"><a href="#v-client-response-from-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/compat/source/#L237" title="View source at line 237">Source</a></span></div>
<div class="doc-body">

Materialize an `Effect.Http.HttpResponse` from a SIMD-parsed `ResponseView`,
its DMA RX buffer base address `rx-base`, and decoded body slice
`[body-addr, body-addr + body-len)`.

</div>
</article>

<article class="doc-entry" id="v-client-serialize-request-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">client-serialize-request-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/#t-Request" title="effect/http.Request">Request</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-client-serialize-request-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/compat/source/#L214" title="View source at line 214">Source</a></span></div>
<div class="doc-body">

Serialize an `Effect.Http.HttpRequest` directly into caller's DMA TX buffer
`[tx-base + pos, tx-base + cap)` using injection-safe `h1-serialize-request-dma`
(HTTP default port `80`). Returns updated cursor, or `cap + 1` on injection/overflow.

</div>
</article>

<article class="doc-entry" id="v-client-serialize-request-dma-port">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">client-serialize-request-dma-port</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/http/#t-Request" title="effect/http.Request">Request</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-client-serialize-request-dma-port" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/compat/source/#L168" title="View source at line 168">Source</a></span></div>
<div class="doc-body">

Serialize an `Effect.Http.HttpRequest` directly into caller's DMA TX buffer
`[tx-base + pos, tx-base + cap)` using injection-safe `h1-serialize-request-dma`
with an explicit scheme `default-port` (`80` for HTTP, `443` for HTTPS).
Returns the updated cursor on success, or `cap + 1` on any injection attempt
or buffer overflow.

</div>
</article>

<article class="doc-entry" id="v-client-wire-response-from-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">client-wire-response-from-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/parser/#t-ResponseView" title="net/http/v1/parser.ResponseView">ResponseView</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/http/#t-WireResponse" title="text/http.WireResponse">WireResponse</a></code><span class="doc-sig-links"><a href="#v-client-wire-response-from-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/compat/source/#L248" title="View source at line 248">Source</a></span></div>
<div class="doc-body">

Materialize a `Text.Http.HttpWireResponse` from a SIMD-parsed `ResponseView`,
its DMA RX buffer base address `rx-base`, and decoded body slice
`[body-addr, body-addr + body-len)`.

</div>
</article>
