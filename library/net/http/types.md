# net/http/types

Unified H2O-style canonical HTTP/1.1 + HTTP/2 + HTTP/3 types, O(1) 61-header lookup tables with exact RFC 7541 (HPACK) & RFC 9204 (QPACK) static table indices, zero-copy `#[repr(C, value)]` POD request/header views, and a compile-time `%1` linear `ResponseWriter` state machine.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/http/types</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/http/types/source/">View source</a><a href="/packages/search/?q=%2Bnet/http/types">Search module</a><a href="/reference-sources/net/http/types.cinch" download="types.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/string](../../data/string.md), [prim/atomic](../../prim/atomic.md).

<details class="doc-notes"><summary>Module notes</summary>

Unified H2O-style canonical HTTP/1.1 + HTTP/2 + HTTP/3 types,
O(1) 61-header lookup tables with exact RFC 7541 (HPACK) & RFC 9204 (QPACK)
static table indices, zero-copy `#[repr(C, value)]` POD request/header views,
and a compile-time `%1` linear `ResponseWriter` state machine.

Every hot-path helper is `#[no-alloc]` (or auto-niched single-word `Raw`
enum with zero runtime heap allocation) and returns immortal (`rc == 0`)
data-section strings where text literals are exposed.

</details>

<details class="doc-synopsis"><summary>Synopsis (137 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-HeaderPair">HeaderPair</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">HeaderPair</strong></code></li><li><a class="syn-name" href="#t-Method">Method</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Method</strong></code></li><li><a class="syn-name" href="#t-RequestHead">RequestHead</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RequestHead</strong></code></li><li><a class="syn-name" href="#t-ResponseBodyOpen">ResponseBodyOpen</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ResponseBodyOpen</strong></code></li><li><a class="syn-name" href="#t-ResponseClosed">ResponseClosed</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ResponseClosed</strong></code></li><li><a class="syn-name" href="#t-ResponseHeadPending">ResponseHeadPending</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ResponseHeadPending</strong></code></li><li><a class="syn-name" href="#t-Status">Status</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Status</strong></code></li><li><a class="syn-name" href="#t-Version">Version</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Version</strong></code></li><li><a class="syn-name" href="#v-hdr-accept">hdr-accept</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-accept</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-accept-charset">hdr-accept-charset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-accept-charset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-accept-encoding">hdr-accept-encoding</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-accept-encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-accept-language">hdr-accept-language</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-accept-language</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-accept-ranges">hdr-accept-ranges</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-accept-ranges</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-access-control-allow-origin">hdr-access-control-allow-origin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-access-control-allow-origin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-age">hdr-age</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-age</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-allow">hdr-allow</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-allow</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-alt-svc">hdr-alt-svc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-alt-svc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-authority">hdr-authority</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-authority</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-authorization">hdr-authorization</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-authorization</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-cache-control">hdr-cache-control</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-cache-control</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-connection">hdr-connection</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-connection</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-content-disposition">hdr-content-disposition</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-content-disposition</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-content-encoding">hdr-content-encoding</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-content-encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-content-language">hdr-content-language</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-content-language</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-content-length">hdr-content-length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-content-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-content-location">hdr-content-location</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-content-location</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-content-range">hdr-content-range</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-content-range</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-content-type">hdr-content-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-content-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-cookie">hdr-cookie</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-cookie</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-date">hdr-date</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-date</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-etag">hdr-etag</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-etag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-expect">hdr-expect</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-expect</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-expires">hdr-expires</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-expires</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-from">hdr-from</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-from</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-host">hdr-host</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-host</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-if-match">hdr-if-match</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-if-match</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-if-modified-since">hdr-if-modified-since</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-if-modified-since</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-if-none-match">hdr-if-none-match</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-if-none-match</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-if-range">hdr-if-range</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-if-range</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-if-unmodified-since">hdr-if-unmodified-since</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-if-unmodified-since</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-last-modified">hdr-last-modified</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-last-modified</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-link">hdr-link</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-link</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-location">hdr-location</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-location</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-max-forwards">hdr-max-forwards</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-max-forwards</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-method">hdr-method</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-method</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-origin">hdr-origin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-origin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-path">hdr-path</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-priority">hdr-priority</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-priority</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-proxy-authenticate">hdr-proxy-authenticate</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-proxy-authenticate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-proxy-authorization">hdr-proxy-authorization</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-proxy-authorization</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-range">hdr-range</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-range</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-referer">hdr-referer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-referer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-refresh">hdr-refresh</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-refresh</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-retry-after">hdr-retry-after</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-retry-after</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-scheme">hdr-scheme</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-scheme</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-sec-websocket-accept">hdr-sec-websocket-accept</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-sec-websocket-accept</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-sec-websocket-key">hdr-sec-websocket-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-sec-websocket-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-sec-websocket-version">hdr-sec-websocket-version</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-sec-websocket-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-server">hdr-server</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-server</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-set-cookie">hdr-set-cookie</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-set-cookie</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-status">hdr-status</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-status</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-strict-transport-security">hdr-strict-transport-security</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-strict-transport-security</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-te">hdr-te</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-te</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-transfer-encoding">hdr-transfer-encoding</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-transfer-encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-unknown">hdr-unknown</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-unknown</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-upgrade">hdr-upgrade</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-upgrade</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-user-agent">hdr-user-agent</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-user-agent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-vary">hdr-vary</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-vary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-via">hdr-via</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-via</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-hdr-www-authenticate">hdr-www-authenticate</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hdr-www-authenticate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-header-pair-empty">header-pair-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-pair-empty</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-HeaderPair" title="net/http/types.HeaderPair">HeaderPair</a></code></li><li><a class="syn-name" href="#v-header-pair-make">header-pair-make</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-pair-make</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-HeaderPair" title="net/http/types.HeaderPair">HeaderPair</a></code></li><li><a class="syn-name" href="#v-known-header-bit">known-header-bit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">known-header-bit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-known-header-count">known-header-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">known-header-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-known-header-hpack-index">known-header-hpack-index</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">known-header-hpack-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-known-header-match-bytes">known-header-match-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">known-header-match-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-known-header-match-dma">known-header-match-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">known-header-match-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-known-header-qpack-index">known-header-qpack-index</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">known-header-qpack-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-known-header-wire-name">known-header-wire-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">known-header-wire-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-method-code-connect">method-code-connect</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">method-code-connect</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-method-code-custom">method-code-custom</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">method-code-custom</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-method-code-delete">method-code-delete</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">method-code-delete</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-method-code-get">method-code-get</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">method-code-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-method-code-head">method-code-head</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">method-code-head</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-method-code-options">method-code-options</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">method-code-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-method-code-patch">method-code-patch</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">method-code-patch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-method-code-post">method-code-post</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">method-code-post</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-method-code-put">method-code-put</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">method-code-put</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-method-code-trace">method-code-trace</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">method-code-trace</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-method-eq">method-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">method-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Method" title="net/http/types.Method">Method</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Method" title="net/http/types.Method">Method</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-method-from-u8">method-from-u8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">method-from-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Method" title="net/http/types.Method">Method</a></code></li><li><a class="syn-name" href="#v-method-name">method-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">method-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Method" title="net/http/types.Method">Method</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-method-to-u8">method-to-u8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">method-to-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Method" title="net/http/types.Method">Method</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-req-flag-chunked">req-flag-chunked</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">req-flag-chunked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-req-flag-expect-continue">req-flag-expect-continue</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">req-flag-expect-continue</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-req-flag-has-cl">req-flag-has-cl</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">req-flag-has-cl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-req-flag-keep-alive">req-flag-keep-alive</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">req-flag-keep-alive</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-req-flag-upgrade">req-flag-upgrade</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">req-flag-upgrade</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-req-has-flag">req-has-flag</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">req-has-flag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-RequestHead" title="net/http/types.RequestHead">RequestHead</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-req-has-header">req-has-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">req-has-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-RequestHead" title="net/http/types.RequestHead">RequestHead</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-req-head-empty">req-head-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">req-head-empty</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-RequestHead" title="net/http/types.RequestHead">RequestHead</a></code></li><li><a class="syn-name" href="#v-response-begin">response-begin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">response-begin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseHeadPending" title="net/http/types.ResponseHeadPending">ResponseHeadPending</a></code></li><li><a class="syn-name" href="#v-response-end">response-end</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">response-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseBodyOpen" title="net/http/types.ResponseBodyOpen">ResponseBodyOpen</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseClosed" title="net/http/types.ResponseClosed">ResponseClosed</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a>)</code></li><li><a class="syn-name" href="#v-response-finish-closed">response-finish-closed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">response-finish-closed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseClosed" title="net/http/types.ResponseClosed">ResponseClosed</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-response-finish-head">response-finish-head</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">response-finish-head</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseHeadPending" title="net/http/types.ResponseHeadPending">ResponseHeadPending</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseBodyOpen" title="net/http/types.ResponseBodyOpen">ResponseBodyOpen</a></code></li><li><a class="syn-name" href="#v-response-with-writer">response-with-writer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">response-with-writer</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseHeadPending" title="net/http/types.ResponseHeadPending">ResponseHeadPending</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-response-write-body">response-write-body</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">response-write-body</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseBodyOpen" title="net/http/types.ResponseBodyOpen">ResponseBodyOpen</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseBodyOpen" title="net/http/types.ResponseBodyOpen">ResponseBodyOpen</a></code></li><li><a class="syn-name" href="#v-response-write-header-known">response-write-header-known</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">response-write-header-known</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseHeadPending" title="net/http/types.ResponseHeadPending">ResponseHeadPending</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseHeadPending" title="net/http/types.ResponseHeadPending">ResponseHeadPending</a></code></li><li><a class="syn-name" href="#v-response-write-status">response-write-status</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">response-write-status</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseHeadPending" title="net/http/types.ResponseHeadPending">ResponseHeadPending</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseHeadPending" title="net/http/types.ResponseHeadPending">ResponseHeadPending</a></code></li><li><a class="syn-name" href="#v-status-bad-gateway">status-bad-gateway</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-bad-gateway</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code></li><li><a class="syn-name" href="#v-status-bad-request">status-bad-request</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-bad-request</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code></li><li><a class="syn-name" href="#v-status-created">status-created</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-created</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code></li><li><a class="syn-name" href="#v-status-eq">status-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-status-forbidden">status-forbidden</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-forbidden</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code></li><li><a class="syn-name" href="#v-status-internal-error">status-internal-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-internal-error</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code></li><li><a class="syn-name" href="#v-status-line">status-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-status-method-not-allowed">status-method-not-allowed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-method-not-allowed</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code></li><li><a class="syn-name" href="#v-status-moved-permanently">status-moved-permanently</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-moved-permanently</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code></li><li><a class="syn-name" href="#v-status-no-content">status-no-content</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-no-content</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code></li><li><a class="syn-name" href="#v-status-not-found">status-not-found</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-not-found</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code></li><li><a class="syn-name" href="#v-status-not-modified">status-not-modified</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-not-modified</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code></li><li><a class="syn-name" href="#v-status-of">status-of</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-of</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code></li><li><a class="syn-name" href="#v-status-ok">status-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-ok</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code></li><li><a class="syn-name" href="#v-status-partial-content">status-partial-content</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-partial-content</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code></li><li><a class="syn-name" href="#v-status-payload-too-large">status-payload-too-large</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-payload-too-large</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code></li><li><a class="syn-name" href="#v-status-service-unavailable">status-service-unavailable</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-service-unavailable</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code></li><li><a class="syn-name" href="#v-status-switching-protocols">status-switching-protocols</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-switching-protocols</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code></li><li><a class="syn-name" href="#v-status-too-many-requests">status-too-many-requests</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-too-many-requests</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code></li><li><a class="syn-name" href="#v-status-unauthorized">status-unauthorized</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-unauthorized</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code></li><li><a class="syn-name" href="#v-version-code-http10">version-code-http10</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-code-http10</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-version-code-http11">version-code-http11</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-code-http11</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-version-code-http2">version-code-http2</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-code-http2</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-version-code-http3">version-code-http3</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-code-http3</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-version-eq">version-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Version" title="net/http/types.Version">Version</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Version" title="net/http/types.Version">Version</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-version-from-u8">version-from-u8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-from-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Version" title="net/http/types.Version">Version</a></code></li><li><a class="syn-name" href="#v-version-name">version-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Version" title="net/http/types.Version">Version</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-version-to-u8">version-to-u8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-to-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Version" title="net/http/types.Version">Version</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-HeaderPair">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">HeaderPair</strong></code><span class="doc-sig-links"><a href="#t-HeaderPair" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1301" title="View source at line 1301">Source</a></span></div>
<div class="doc-body">

20-byte `#[repr(C, value)]` POD referencing one header name/value pair
inside a DMA buffer without copying or heap allocation.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-HeaderPair"><code><strong class="tok-constructor">HeaderPair</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-HeaderPair" title="net/http/types.HeaderPair">HeaderPair</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">known</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">pad0</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">pad1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><code><span class="tok-variable">name-off</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">name-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">val-off</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">val-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Method">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Method</strong></code><span class="doc-sig-links"><a href="#t-Method" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L152" title="View source at line 152">Source</a></span></div>
<div class="doc-body">

Canonical HTTP request method shared across HTTP/1.1, HTTP/2, and HTTP/3.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Get"><code><strong class="tok-constructor">Get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Method" title="net/http/types.Method">Method</a></code></li><li id="k-Head"><code><strong class="tok-constructor">Head</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Method" title="net/http/types.Method">Method</a></code></li><li id="k-Post"><code><strong class="tok-constructor">Post</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Method" title="net/http/types.Method">Method</a></code></li><li id="k-Put"><code><strong class="tok-constructor">Put</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Method" title="net/http/types.Method">Method</a></code></li><li id="k-Delete"><code><strong class="tok-constructor">Delete</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Method" title="net/http/types.Method">Method</a></code></li><li id="k-Connect"><code><strong class="tok-constructor">Connect</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Method" title="net/http/types.Method">Method</a></code></li><li id="k-Options"><code><strong class="tok-constructor">Options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Method" title="net/http/types.Method">Method</a></code></li><li id="k-Trace"><code><strong class="tok-constructor">Trace</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Method" title="net/http/types.Method">Method</a></code></li><li id="k-Patch"><code><strong class="tok-constructor">Patch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Method" title="net/http/types.Method">Method</a></code></li><li id="k-Custom"><code><strong class="tok-constructor">Custom</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Method" title="net/http/types.Method">Method</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-RequestHead">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RequestHead</strong></code><span class="doc-sig-links"><a href="#t-RequestHead" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1325" title="View source at line 1325">Source</a></span></div>
<div class="doc-body">

48-byte `#[repr(C, value)]` POD canonical HTTP request head shared across
HTTP/1.1, HTTP/2, and HTTP/3 parsers. Carries `req-known-mask` for
1-instruction `req-has-header` presence checks.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-RequestHead"><code><strong class="tok-constructor">RequestHead</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-RequestHead" title="net/http/types.RequestHead">RequestHead</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">method</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">version</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">header-count</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><code><span class="tok-variable">flags</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">path-off</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">path-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">query-off</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">query-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">body-off</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">body-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">known-mask</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ResponseBodyOpen">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ResponseBodyOpen</strong></code><span class="doc-sig-links"><a href="#t-ResponseBodyOpen" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1835" title="View source at line 1835">Source</a></span></div>
<div class="doc-body">

Linear typestate token: response head is finalized (accepting body chunks).
Constructor is private to `Net.Http.Types`.
Fields: `(buf-addr, buf-cap, written, overflow)`.

</div>
</article>

<article class="doc-entry" id="t-ResponseClosed">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ResponseClosed</strong></code><span class="doc-sig-links"><a href="#t-ResponseClosed" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1840" title="View source at line 1840">Source</a></span></div>
<div class="doc-body">

Linear typestate token: response is closed and must be linearly acknowledged
with `response-finish-closed`. Constructor is private to `Net.Http.Types`.

</div>
</article>

<article class="doc-entry" id="t-ResponseHeadPending">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ResponseHeadPending</strong></code><span class="doc-sig-links"><a href="#t-ResponseHeadPending" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1829" title="View source at line 1829">Source</a></span></div>
<div class="doc-body">

Linear typestate token: response head is open (accepting status & headers).
Constructor is private to `Net.Http.Types` so callers cannot forge states.
Fields: `(buf-addr, buf-cap, written, status-code, status-emitted, overflow)`.

</div>
</article>

<article class="doc-entry" id="t-Status">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Status</strong></code><span class="doc-sig-links"><a href="#t-Status" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L314" title="View source at line 314">Source</a></span></div>
<div class="doc-body">

Unboxed 2-byte HTTP status code.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Status"><code><strong class="tok-constructor">Status</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">status-code</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Version">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Version</strong></code><span class="doc-sig-links"><a href="#t-Version" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L258" title="View source at line 258">Source</a></span></div>
<div class="doc-body">

Canonical HTTP protocol version.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Http10"><code><strong class="tok-constructor">Http10</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Version" title="net/http/types.Version">Version</a></code></li><li id="k-Http11"><code><strong class="tok-constructor">Http11</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Version" title="net/http/types.Version">Version</a></code></li><li id="k-Http2"><code><strong class="tok-constructor">Http2</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Version" title="net/http/types.Version">Version</a></code></li><li id="k-Http3"><code><strong class="tok-constructor">Http3</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Version" title="net/http/types.Version">Version</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-hdr-accept">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-accept</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-accept" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L466" title="View source at line 466">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-accept-charset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-accept-charset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-accept-charset" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L470" title="View source at line 470">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-accept-encoding">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-accept-encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-accept-encoding" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L474" title="View source at line 474">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-accept-language">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-accept-language</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-accept-language" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L478" title="View source at line 478">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-accept-ranges">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-accept-ranges</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-accept-ranges" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L482" title="View source at line 482">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-access-control-allow-origin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-access-control-allow-origin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-access-control-allow-origin" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L486" title="View source at line 486">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-age">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-age</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-age" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L490" title="View source at line 490">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-allow">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-allow</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-allow" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L494" title="View source at line 494">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-alt-svc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-alt-svc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-alt-svc" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L686" title="View source at line 686">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-authority">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-authority</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-authority" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L446" title="View source at line 446">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-authorization">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-authorization</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-authorization" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L498" title="View source at line 498">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-cache-control">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-cache-control</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-cache-control" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L502" title="View source at line 502">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-connection">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-connection</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-connection" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L506" title="View source at line 506">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-content-disposition">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-content-disposition</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-content-disposition" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L510" title="View source at line 510">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-content-encoding">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-content-encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-content-encoding" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L514" title="View source at line 514">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-content-language">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-content-language</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-content-language" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L518" title="View source at line 518">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-content-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-content-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-content-length" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L522" title="View source at line 522">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-content-location">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-content-location</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-content-location" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L526" title="View source at line 526">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-content-range">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-content-range</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-content-range" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L530" title="View source at line 530">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-content-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-content-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-content-type" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L534" title="View source at line 534">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-cookie">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-cookie</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-cookie" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L538" title="View source at line 538">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-date">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-date</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-date" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L542" title="View source at line 542">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-etag">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-etag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-etag" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L546" title="View source at line 546">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-expect">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-expect</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-expect" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L550" title="View source at line 550">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-expires">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-expires</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-expires" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L554" title="View source at line 554">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-from">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-from</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-from" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L558" title="View source at line 558">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-host">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-host</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-host" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L562" title="View source at line 562">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-if-match">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-if-match</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-if-match" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L566" title="View source at line 566">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-if-modified-since">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-if-modified-since</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-if-modified-since" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L570" title="View source at line 570">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-if-none-match">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-if-none-match</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-if-none-match" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L574" title="View source at line 574">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-if-range">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-if-range</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-if-range" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L578" title="View source at line 578">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-if-unmodified-since">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-if-unmodified-since</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-if-unmodified-since" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L582" title="View source at line 582">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-last-modified">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-last-modified</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-last-modified" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L586" title="View source at line 586">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-link">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-link</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-link" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L590" title="View source at line 590">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-location">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-location</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-location" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L594" title="View source at line 594">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-max-forwards">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-max-forwards</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-max-forwards" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L598" title="View source at line 598">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-method">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-method</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-method" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L450" title="View source at line 450">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-origin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-origin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-origin" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L602" title="View source at line 602">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-path">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-path" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L454" title="View source at line 454">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-priority">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-priority</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-priority" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L606" title="View source at line 606">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-proxy-authenticate">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-proxy-authenticate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-proxy-authenticate" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L610" title="View source at line 610">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-proxy-authorization">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-proxy-authorization</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-proxy-authorization" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L614" title="View source at line 614">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-range">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-range</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-range" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L618" title="View source at line 618">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-referer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-referer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-referer" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L622" title="View source at line 622">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-refresh">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-refresh</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-refresh" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L626" title="View source at line 626">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-retry-after">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-retry-after</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-retry-after" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L630" title="View source at line 630">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-scheme">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-scheme</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-scheme" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L458" title="View source at line 458">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-sec-websocket-accept">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-sec-websocket-accept</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-sec-websocket-accept" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L634" title="View source at line 634">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-sec-websocket-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-sec-websocket-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-sec-websocket-key" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L638" title="View source at line 638">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-sec-websocket-version">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-sec-websocket-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-sec-websocket-version" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L642" title="View source at line 642">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-server">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-server</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-server" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L646" title="View source at line 646">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-set-cookie">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-set-cookie</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-set-cookie" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L650" title="View source at line 650">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-status">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-status</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-status" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L462" title="View source at line 462">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-strict-transport-security">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-strict-transport-security</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-strict-transport-security" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L654" title="View source at line 654">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-te">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-te</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-te" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L658" title="View source at line 658">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-transfer-encoding">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-transfer-encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-transfer-encoding" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L662" title="View source at line 662">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-unknown">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-unknown</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-unknown" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L690" title="View source at line 690">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-upgrade">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-upgrade</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-upgrade" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L666" title="View source at line 666">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-user-agent">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-user-agent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-user-agent" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L670" title="View source at line 670">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-vary">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-vary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-vary" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L674" title="View source at line 674">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-via">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-via</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-via" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L678" title="View source at line 678">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hdr-www-authenticate">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hdr-www-authenticate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-hdr-www-authenticate" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L682" title="View source at line 682">Source</a></span></div>
</article>

<article class="doc-entry" id="v-header-pair-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-pair-empty</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-HeaderPair" title="net/http/types.HeaderPair">HeaderPair</a></code><span class="doc-sig-links"><a href="#v-header-pair-empty" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1318" title="View source at line 1318">Source</a></span></div>
</article>

<article class="doc-entry" id="v-header-pair-make">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-pair-make</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-HeaderPair" title="net/http/types.HeaderPair">HeaderPair</a></code><span class="doc-sig-links"><a href="#v-header-pair-make" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1312" title="View source at line 1312">Source</a></span></div>
</article>

<article class="doc-entry" id="v-known-header-bit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">known-header-bit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-known-header-bit" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L696" title="View source at line 696">Source</a></span></div>
<div class="doc-body">

Return the unique 64-bit presence bit `1 << id` for `id < 64`, or `0` otherwise.

</div>
</article>

<article class="doc-entry" id="v-known-header-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">known-header-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-known-header-count" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L442" title="View source at line 442">Source</a></span></div>
</article>

<article class="doc-entry" id="v-known-header-hpack-index">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">known-header-hpack-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-known-header-hpack-index" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L703" title="View source at line 703">Source</a></span></div>
<div class="doc-body">

Exact RFC 7541 Appendix A HPACK static table index (`1..61`), or `0` if
the header name is not in the HPACK static table.

</div>
</article>

<article class="doc-entry" id="v-known-header-match-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">known-header-match-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-known-header-match-bytes" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1144" title="View source at line 1144">Source</a></span></div>
<div class="doc-body">

Match an ASCII header name in `b[off..off+len)` case-insensitively (`#[no-alloc]`).
Returns the `KnownHeader` ID (`0..60`) or `hdr-unknown` (`255`).

</div>
</article>

<article class="doc-entry" id="v-known-header-match-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">known-header-match-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-known-header-match-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L945" title="View source at line 945">Source</a></span></div>
<div class="doc-body">

Match an ASCII header name at raw DMA `[addr, addr + len)` case-insensitively
using length + first-byte + word-wide comparisons (`#[no-alloc]`).
Returns the `KnownHeader` ID (`0..60`) or `hdr-unknown` (`255`).

</div>
</article>

<article class="doc-entry" id="v-known-header-qpack-index">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">known-header-qpack-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-known-header-qpack-index" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L771" title="View source at line 771">Source</a></span></div>
<div class="doc-body">

Exact RFC 9204 Appendix A QPACK static table index (`0..98`), or `255` if
the header name is not in the QPACK static table.

</div>
</article>

<article class="doc-entry" id="v-known-header-wire-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">known-header-wire-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-known-header-wire-name" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L839" title="View source at line 839">Source</a></span></div>
<div class="doc-body">

Return the canonical lowercase wire name for a `KnownHeader` ID as an
immortal (`rc == 0`) string literal.

</div>
</article>

<article class="doc-entry" id="v-method-code-connect">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">method-code-connect</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-method-code-connect" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L185" title="View source at line 185">Source</a></span></div>
</article>

<article class="doc-entry" id="v-method-code-custom">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">method-code-custom</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-method-code-custom" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L201" title="View source at line 201">Source</a></span></div>
</article>

<article class="doc-entry" id="v-method-code-delete">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">method-code-delete</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-method-code-delete" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L181" title="View source at line 181">Source</a></span></div>
</article>

<article class="doc-entry" id="v-method-code-get">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">method-code-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-method-code-get" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L165" title="View source at line 165">Source</a></span></div>
</article>

<article class="doc-entry" id="v-method-code-head">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">method-code-head</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-method-code-head" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L169" title="View source at line 169">Source</a></span></div>
</article>

<article class="doc-entry" id="v-method-code-options">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">method-code-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-method-code-options" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L189" title="View source at line 189">Source</a></span></div>
</article>

<article class="doc-entry" id="v-method-code-patch">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">method-code-patch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-method-code-patch" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L197" title="View source at line 197">Source</a></span></div>
</article>

<article class="doc-entry" id="v-method-code-post">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">method-code-post</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-method-code-post" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L173" title="View source at line 173">Source</a></span></div>
</article>

<article class="doc-entry" id="v-method-code-put">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">method-code-put</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-method-code-put" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L177" title="View source at line 177">Source</a></span></div>
</article>

<article class="doc-entry" id="v-method-code-trace">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">method-code-trace</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-method-code-trace" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L193" title="View source at line 193">Source</a></span></div>
</article>

<article class="doc-entry" id="v-method-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">method-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Method" title="net/http/types.Method">Method</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Method" title="net/http/types.Method">Method</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-method-eq" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L250" title="View source at line 250">Source</a></span></div>
</article>

<article class="doc-entry" id="v-method-from-u8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">method-from-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Method" title="net/http/types.Method">Method</a></code><span class="doc-sig-links"><a href="#v-method-from-u8" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L221" title="View source at line 221">Source</a></span></div>
<div class="doc-body">

Decode a `U8` code into `HttpMethod` (auto-niched single-word Raw enum:
zero runtime heap allocation).

</div>
</article>

<article class="doc-entry" id="v-method-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">method-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Method" title="net/http/types.Method">Method</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-method-name" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L236" title="View source at line 236">Source</a></span></div>
<div class="doc-body">

Return the canonical uppercase HTTP method name as an immortal (`rc == 0`) string.

</div>
</article>

<article class="doc-entry" id="v-method-to-u8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">method-to-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Method" title="net/http/types.Method">Method</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-method-to-u8" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L206" title="View source at line 206">Source</a></span></div>
<div class="doc-body">

Convert an `HttpMethod` to its canonical `U8` code.

</div>
</article>

<article class="doc-entry" id="v-req-flag-chunked">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">req-flag-chunked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-req-flag-chunked" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1343" title="View source at line 1343">Source</a></span></div>
</article>

<article class="doc-entry" id="v-req-flag-expect-continue">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">req-flag-expect-continue</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-req-flag-expect-continue" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1351" title="View source at line 1351">Source</a></span></div>
</article>

<article class="doc-entry" id="v-req-flag-has-cl">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">req-flag-has-cl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-req-flag-has-cl" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1347" title="View source at line 1347">Source</a></span></div>
</article>

<article class="doc-entry" id="v-req-flag-keep-alive">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">req-flag-keep-alive</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-req-flag-keep-alive" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1339" title="View source at line 1339">Source</a></span></div>
</article>

<article class="doc-entry" id="v-req-flag-upgrade">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">req-flag-upgrade</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-req-flag-upgrade" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1355" title="View source at line 1355">Source</a></span></div>
</article>

<article class="doc-entry" id="v-req-has-flag">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">req-has-flag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-RequestHead" title="net/http/types.RequestHead">RequestHead</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-req-has-flag" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1373" title="View source at line 1373">Source</a></span></div>
<div class="doc-body">

O(1) 1-instruction request flag check (`req-flag-*`).

</div>
</article>

<article class="doc-entry" id="v-req-has-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">req-has-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-RequestHead" title="net/http/types.RequestHead">RequestHead</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-req-has-header" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1366" title="View source at line 1366">Source</a></span></div>
<div class="doc-body">

O(1) 1-instruction presence check for a `KnownHeader` ID (`0..60`) on `req`.

</div>
</article>

<article class="doc-entry" id="v-req-head-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">req-head-empty</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-RequestHead" title="net/http/types.RequestHead">RequestHead</a></code><span class="doc-sig-links"><a href="#v-req-head-empty" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1360" title="View source at line 1360">Source</a></span></div>
</article>

<article class="doc-entry" id="v-response-begin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">response-begin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseHeadPending" title="net/http/types.ResponseHeadPending">ResponseHeadPending</a></code><span class="doc-sig-links"><a href="#v-response-begin" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1845" title="View source at line 1845">Source</a></span></div>
<div class="doc-body">

Begin writing an HTTP/1.1 response into DMA buffer `[addr, addr + cap)`.
Defaults to `200 OK` unless overridden by `response-write-status`.

</div>
</article>

<article class="doc-entry" id="v-response-end">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">response-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseBodyOpen" title="net/http/types.ResponseBodyOpen">ResponseBodyOpen</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseClosed" title="net/http/types.ResponseClosed">ResponseClosed</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a>)</code><span class="doc-sig-links"><a href="#v-response-end" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1923" title="View source at line 1923">Source</a></span></div>
<div class="doc-body">

Close an open response body, returning `(ResponseClosed, total-bytes-written)`.

</div>
</article>

<article class="doc-entry" id="v-response-finish-closed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">response-finish-closed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseClosed" title="net/http/types.ResponseClosed">ResponseClosed</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-response-finish-closed" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1929" title="View source at line 1929">Source</a></span></div>
<div class="doc-body">

Linearly discharge a `ResponseClosed` token.

</div>
</article>

<article class="doc-entry" id="v-response-finish-head">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">response-finish-head</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseHeadPending" title="net/http/types.ResponseHeadPending">ResponseHeadPending</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseBodyOpen" title="net/http/types.ResponseBodyOpen">ResponseBodyOpen</a></code><span class="doc-sig-links"><a href="#v-response-finish-head" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1894" title="View source at line 1894">Source</a></span></div>
<div class="doc-body">

Finalize the response head (flushing the status line if no headers were
written and appending the terminating `"\r\n"`), transitioning linearly to
`ResponseBodyOpen`.

</div>
</article>

<article class="doc-entry" id="v-response-with-writer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">response-with-writer</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseHeadPending" title="net/http/types.ResponseHeadPending">ResponseHeadPending</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-response-with-writer" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1851" title="View source at line 1851">Source</a></span></div>
<div class="doc-body">

Scoped linear writer combinator: passes a `%1` `ResponseHeadPending` into
`k` so forgetting to finish or double-closing inside `k` is a compile-time
`%1` linearity error.

</div>
</article>

<article class="doc-entry" id="v-response-write-body">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">response-write-body</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseBodyOpen" title="net/http/types.ResponseBodyOpen">ResponseBodyOpen</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseBodyOpen" title="net/http/types.ResponseBodyOpen">ResponseBodyOpen</a></code><span class="doc-sig-links"><a href="#v-response-write-body" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1911" title="View source at line 1911">Source</a></span></div>
<div class="doc-body">

Append a zero-copy body chunk `[body-addr, body-addr + body-len)` to an
open response body, threading `ResponseBodyOpen %1` linearly.

</div>
</article>

<article class="doc-entry" id="v-response-write-header-known">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">response-write-header-known</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseHeadPending" title="net/http/types.ResponseHeadPending">ResponseHeadPending</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseHeadPending" title="net/http/types.ResponseHeadPending">ResponseHeadPending</a></code><span class="doc-sig-links"><a href="#v-response-write-header-known" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1862" title="View source at line 1862">Source</a></span></div>
<div class="doc-body">

Emit one `KnownHeader` line (`"<wire-name>: <val>\r\n"`) into the DMA buffer,
flushing the HTTP/1.1 status line first on the initial header write.

</div>
</article>

<article class="doc-entry" id="v-response-write-status">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">response-write-status</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseHeadPending" title="net/http/types.ResponseHeadPending">ResponseHeadPending</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-ResponseHeadPending" title="net/http/types.ResponseHeadPending">ResponseHeadPending</a></code><span class="doc-sig-links"><a href="#v-response-write-status" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L1855" title="View source at line 1855">Source</a></span></div>
<div class="doc-body">

Set the HTTP status on a pending response head (pure, linear `%1` transition).

</div>
</article>

<article class="doc-entry" id="v-status-bad-gateway">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-bad-gateway</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code><span class="doc-sig-links"><a href="#v-status-bad-gateway" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L399" title="View source at line 399">Source</a></span></div>
</article>

<article class="doc-entry" id="v-status-bad-request">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-bad-request</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code><span class="doc-sig-links"><a href="#v-status-bad-request" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L359" title="View source at line 359">Source</a></span></div>
</article>

<article class="doc-entry" id="v-status-created">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-created</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code><span class="doc-sig-links"><a href="#v-status-created" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L334" title="View source at line 334">Source</a></span></div>
</article>

<article class="doc-entry" id="v-status-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-status-eq" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L324" title="View source at line 324">Source</a></span></div>
</article>

<article class="doc-entry" id="v-status-forbidden">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-forbidden</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code><span class="doc-sig-links"><a href="#v-status-forbidden" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L369" title="View source at line 369">Source</a></span></div>
</article>

<article class="doc-entry" id="v-status-internal-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-internal-error</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code><span class="doc-sig-links"><a href="#v-status-internal-error" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L394" title="View source at line 394">Source</a></span></div>
</article>

<article class="doc-entry" id="v-status-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-status-line" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L415" title="View source at line 415">Source</a></span></div>
<div class="doc-body">

Pre-rendered immortal (`rc == 0`) HTTP/1.1 status-line literal for standard
status codes (empty string for custom/non-standard codes).

</div>
</article>

<article class="doc-entry" id="v-status-method-not-allowed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-method-not-allowed</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code><span class="doc-sig-links"><a href="#v-status-method-not-allowed" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L379" title="View source at line 379">Source</a></span></div>
</article>

<article class="doc-entry" id="v-status-moved-permanently">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-moved-permanently</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code><span class="doc-sig-links"><a href="#v-status-moved-permanently" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L349" title="View source at line 349">Source</a></span></div>
</article>

<article class="doc-entry" id="v-status-no-content">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-no-content</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code><span class="doc-sig-links"><a href="#v-status-no-content" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L339" title="View source at line 339">Source</a></span></div>
</article>

<article class="doc-entry" id="v-status-not-found">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-not-found</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code><span class="doc-sig-links"><a href="#v-status-not-found" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L374" title="View source at line 374">Source</a></span></div>
</article>

<article class="doc-entry" id="v-status-not-modified">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-not-modified</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code><span class="doc-sig-links"><a href="#v-status-not-modified" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L354" title="View source at line 354">Source</a></span></div>
</article>

<article class="doc-entry" id="v-status-of">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-of</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code><span class="doc-sig-links"><a href="#v-status-of" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L319" title="View source at line 319">Source</a></span></div>
</article>

<article class="doc-entry" id="v-status-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-ok</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code><span class="doc-sig-links"><a href="#v-status-ok" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L329" title="View source at line 329">Source</a></span></div>
</article>

<article class="doc-entry" id="v-status-partial-content">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-partial-content</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code><span class="doc-sig-links"><a href="#v-status-partial-content" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L344" title="View source at line 344">Source</a></span></div>
</article>

<article class="doc-entry" id="v-status-payload-too-large">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-payload-too-large</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code><span class="doc-sig-links"><a href="#v-status-payload-too-large" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L384" title="View source at line 384">Source</a></span></div>
</article>

<article class="doc-entry" id="v-status-service-unavailable">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-service-unavailable</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code><span class="doc-sig-links"><a href="#v-status-service-unavailable" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L404" title="View source at line 404">Source</a></span></div>
</article>

<article class="doc-entry" id="v-status-switching-protocols">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-switching-protocols</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code><span class="doc-sig-links"><a href="#v-status-switching-protocols" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L409" title="View source at line 409">Source</a></span></div>
</article>

<article class="doc-entry" id="v-status-too-many-requests">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-too-many-requests</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code><span class="doc-sig-links"><a href="#v-status-too-many-requests" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L389" title="View source at line 389">Source</a></span></div>
</article>

<article class="doc-entry" id="v-status-unauthorized">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-unauthorized</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code><span class="doc-sig-links"><a href="#v-status-unauthorized" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L364" title="View source at line 364">Source</a></span></div>
</article>

<article class="doc-entry" id="v-version-code-http10">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-code-http10</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-version-code-http10" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L265" title="View source at line 265">Source</a></span></div>
</article>

<article class="doc-entry" id="v-version-code-http11">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-code-http11</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-version-code-http11" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L269" title="View source at line 269">Source</a></span></div>
</article>

<article class="doc-entry" id="v-version-code-http2">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-code-http2</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-version-code-http2" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L273" title="View source at line 273">Source</a></span></div>
</article>

<article class="doc-entry" id="v-version-code-http3">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-code-http3</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-version-code-http3" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L277" title="View source at line 277">Source</a></span></div>
</article>

<article class="doc-entry" id="v-version-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Version" title="net/http/types.Version">Version</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Version" title="net/http/types.Version">Version</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-version-eq" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L305" title="View source at line 305">Source</a></span></div>
</article>

<article class="doc-entry" id="v-version-from-u8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-from-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Version" title="net/http/types.Version">Version</a></code><span class="doc-sig-links"><a href="#v-version-from-u8" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L289" title="View source at line 289">Source</a></span></div>
<div class="doc-body">

Auto-niched single-word Raw enum: zero runtime heap allocation.

</div>
</article>

<article class="doc-entry" id="v-version-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Version" title="net/http/types.Version">Version</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-version-name" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L297" title="View source at line 297">Source</a></span></div>
</article>

<article class="doc-entry" id="v-version-to-u8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-to-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Version" title="net/http/types.Version">Version</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-version-to-u8" title="Permalink">#</a><a href="/packages/stdlib/net/http/types/source/#L281" title="View source at line 281">Source</a></span></div>
</article>
