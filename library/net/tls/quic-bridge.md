# net/tls/quic-bridge

RFC 9001 QUIC-TLS cryptographic bridge, RFC 9000/9221 transport parameter codec, and zero-allocation 0-RTT anti-replay rotating Bloom filter (`net/tls/quic-bridge`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/tls/quic-bridge</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/tls/quic-bridge/source/">View source</a><a href="/packages/search/?q=%2Bnet/tls/quic-bridge">Search module</a><a href="/reference-sources/net/tls/quic-bridge.cinch" download="quic-bridge.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [crypto/aes](../../crypto/aes.md), [crypto/chacha20-poly1305](../../crypto/chacha20-poly1305.md), [crypto/kdf](../../crypto/kdf.md), [crypto/tls](../../crypto/tls.md), [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/bytes/build](../../data/bytes/build.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [engine/types](../../engine/types.md), [prim/atomic](../../prim/atomic.md).

<details class="doc-notes"><summary>Module notes</summary>

RFC 9001 QUIC-TLS cryptographic bridge, RFC 9000/9221 transport parameter
codec, and zero-allocation 0-RTT anti-replay rotating Bloom filter
(`Net.Tls.QuicBridge`).

Provides:
  * RFC 9001 §5.2 QUIC v1 Initial Secret derivation (`quic-derive-initial-secrets`)
  * RFC 9001 §5.1 packet protection key derivation (`quic-derive-packet-keys`:
    `"quic key"`, `"quic iv"`, `"quic hp"`) and key update (`quic-update-secret`)
  * RFC 9001 §5.4.3 AES-128-ECB header protection mask (`quic-header-protect-mask-aes128`)
    and §5.4.4 ChaCha20 header protection mask (`quic-header-protect-mask-chacha20`)
  * RFC 9000 §18 + RFC 9221 QUIC transport parameter encoder & decoder
  * Rotating 2-generation DMA Bloom filter (`AntiReplayFilter`) rejecting
    duplicate 0-RTT ticket nonces in O(1) with zero heap allocations (`#[no-alloc]`).

</details>

<details class="doc-synopsis"><summary>Synopsis (22 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-AntiReplayFilter">AntiReplayFilter</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AntiReplayFilter</strong></code></li><li><a class="syn-name" href="#t-PacketKeys">PacketKeys</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PacketKeys</strong></code></li><li><a class="syn-name" href="#t-TransportParams">TransportParams</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TransportParams</strong></code></li><li><a class="syn-name" href="#v-anti-replay-check-and-insert">anti-replay-check-and-insert</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">anti-replay-check-and-insert</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-AntiReplayFilter" title="net/tls/quic-bridge.AntiReplayFilter">AntiReplayFilter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-anti-replay-destroy">anti-replay-destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">anti-replay-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-AntiReplayFilter" title="net/tls/quic-bridge.AntiReplayFilter">AntiReplayFilter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code></li><li><a class="syn-name" href="#v-anti-replay-inserts">anti-replay-inserts</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">anti-replay-inserts</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-AntiReplayFilter" title="net/tls/quic-bridge.AntiReplayFilter">AntiReplayFilter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-anti-replay-is-valid">anti-replay-is-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">anti-replay-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-AntiReplayFilter" title="net/tls/quic-bridge.AntiReplayFilter">AntiReplayFilter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-anti-replay-new">anti-replay-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">anti-replay-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-AntiReplayFilter" title="net/tls/quic-bridge.AntiReplayFilter">AntiReplayFilter</a></code></li><li><a class="syn-name" href="#v-anti-replay-rejects">anti-replay-rejects</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">anti-replay-rejects</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-AntiReplayFilter" title="net/tls/quic-bridge.AntiReplayFilter">AntiReplayFilter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-anti-replay-rotate">anti-replay-rotate</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">anti-replay-rotate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-AntiReplayFilter" title="net/tls/quic-bridge.AntiReplayFilter">AntiReplayFilter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-derive-initial-secrets">derive-initial-secrets</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">derive-initial-secrets</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-derive-packet-keys">derive-packet-keys</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">derive-packet-keys</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-PacketKeys" title="net/tls/quic-bridge.PacketKeys">PacketKeys</a></code></li><li><a class="syn-name" href="#v-derive-packet-keys-for-suite">derive-packet-keys-for-suite</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">derive-packet-keys-for-suite</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-PacketKeys" title="net/tls/quic-bridge.PacketKeys">PacketKeys</a></code></li><li><a class="syn-name" href="#v-header-protect-mask-aes128">header-protect-mask-aes128</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-protect-mask-aes128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-header-protect-mask-chacha20">header-protect-mask-chacha20</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-protect-mask-chacha20</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-transport-params-decode">transport-params-decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">transport-params-decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-TransportParams" title="net/tls/quic-bridge.TransportParams">TransportParams</a></code></li><li><a class="syn-name" href="#v-transport-params-default">transport-params-default</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">transport-params-default</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-TransportParams" title="net/tls/quic-bridge.TransportParams">TransportParams</a></code></li><li><a class="syn-name" href="#v-transport-params-encode">transport-params-encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">transport-params-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-TransportParams" title="net/tls/quic-bridge.TransportParams">TransportParams</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-update-secret">update-secret</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">update-secret</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-v1-initial-salt">v1-initial-salt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">v1-initial-salt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-varint-decode">varint-decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">varint-decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code></li><li><a class="syn-name" href="#v-varint-encode">varint-encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">varint-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-AntiReplayFilter">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AntiReplayFilter</strong></code><span class="doc-sig-links"><a href="#t-AntiReplayFilter" title="Permalink">#</a><a href="/packages/stdlib/net/tls/quic-bridge/source/#L548" title="View source at line 548">Source</a></span></div>
<div class="doc-body">

DMA layout (64B header + gen0 bitset + gen1 bitset):
  offset  0 : U64 cur-gen (0 or 1)
  offset  8 : U64 last-rotate-ns
  offset 16 : U64 accepted-inserts
  offset 24 : U64 rejected-replays
  offset 64 : gen0[words-per-gen] (`U64` words)
  offset 64 + words-per-gen * 8 : gen1[words-per-gen] (`U64` words)

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AntiReplayFilter"><code><strong class="tok-constructor">AntiReplayFilter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-AntiReplayFilter" title="net/tls/quic-bridge.AntiReplayFilter">AntiReplayFilter</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">ar-dma-base</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">ar-total-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">ar-window-ns</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">ar-words-per-gen</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">ar-word-mask</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-PacketKeys">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PacketKeys</strong></code><span class="doc-sig-links"><a href="#t-PacketKeys" title="Permalink">#</a><a href="/packages/stdlib/net/tls/quic-bridge/source/#L67" title="View source at line 67">Source</a></span></div>
<div class="doc-body">

Packet protection keys derived from a QUIC traffic secret.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-PacketKeys"><code><strong class="tok-constructor">PacketKeys</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-PacketKeys" title="net/tls/quic-bridge.PacketKeys">PacketKeys</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">key</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><code><span class="tok-variable">iv</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><code><span class="tok-variable">hp</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-TransportParams">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TransportParams</strong></code><span class="doc-sig-links"><a href="#t-TransportParams" title="Permalink">#</a><a href="/packages/stdlib/net/tls/quic-bridge/source/#L220" title="View source at line 220">Source</a></span></div>
<div class="doc-body">

RFC 9000 §18.2 + RFC 9221 QUIC transport parameters.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-TransportParams"><code><strong class="tok-constructor">TransportParams</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-TransportParams" title="net/tls/quic-bridge.TransportParams">TransportParams</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">tp-max-idle-timeout</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">tp-max-udp-payload-size</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">tp-initial-max-data</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">tp-initial-max-stream-data-bidi-local</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">tp-initial-max-stream-data-bidi-remote</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">tp-initial-max-stream-data-uni</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">tp-initial-max-streams-bidi</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">tp-initial-max-streams-uni</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">tp-ack-delay-exponent</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">tp-max-ack-delay</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">tp-active-connection-id-limit</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">tp-max-datagram-frame-size</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-anti-replay-check-and-insert">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">anti-replay-check-and-insert</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-AntiReplayFilter" title="net/tls/quic-bridge.AntiReplayFilter">AntiReplayFilter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-anti-replay-check-and-insert" title="Permalink">#</a><a href="/packages/stdlib/net/tls/quic-bridge/source/#L723" title="View source at line 723">Source</a></span></div>
<div class="doc-body">

Check whether 0-RTT `nonce` was seen in the current or previous window;
if fresh, insert it into the current generation and return `True`; if a
duplicate/replay is detected, return `False`. O(1) with zero heap allocs.

</div>
</article>

<article class="doc-entry" id="v-anti-replay-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">anti-replay-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-AntiReplayFilter" title="net/tls/quic-bridge.AntiReplayFilter">AntiReplayFilter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code><span class="doc-sig-links"><a href="#v-anti-replay-destroy" title="Permalink">#</a><a href="/packages/stdlib/net/tls/quic-bridge/source/#L617" title="View source at line 617">Source</a></span></div>
<div class="doc-body">

Unmap the DMA region backing `filter`.

</div>
</article>

<article class="doc-entry" id="v-anti-replay-inserts">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">anti-replay-inserts</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-AntiReplayFilter" title="net/tls/quic-bridge.AntiReplayFilter">AntiReplayFilter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-anti-replay-inserts" title="Permalink">#</a><a href="/packages/stdlib/net/tls/quic-bridge/source/#L624" title="View source at line 624">Source</a></span></div>
</article>

<article class="doc-entry" id="v-anti-replay-is-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">anti-replay-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-AntiReplayFilter" title="net/tls/quic-bridge.AntiReplayFilter">AntiReplayFilter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-anti-replay-is-valid" title="Permalink">#</a><a href="/packages/stdlib/net/tls/quic-bridge/source/#L582" title="View source at line 582">Source</a></span></div>
</article>

<article class="doc-entry" id="v-anti-replay-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">anti-replay-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-AntiReplayFilter" title="net/tls/quic-bridge.AntiReplayFilter">AntiReplayFilter</a></code><span class="doc-sig-links"><a href="#v-anti-replay-new" title="Permalink">#</a><a href="/packages/stdlib/net/tls/quic-bridge/source/#L599" title="View source at line 599">Source</a></span></div>
<div class="doc-body">

Allocate a 2-generation rotating DMA Bloom filter for 0-RTT anti-replay.
`words-per-gen` is rounded up to a power of two (minimum 16 words = 1024 bits/gen).
`window-ns` is the rotation period in nanoseconds (`0` disables time-based rotation).

</div>
</article>

<article class="doc-entry" id="v-anti-replay-rejects">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">anti-replay-rejects</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-AntiReplayFilter" title="net/tls/quic-bridge.AntiReplayFilter">AntiReplayFilter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-anti-replay-rejects" title="Permalink">#</a><a href="/packages/stdlib/net/tls/quic-bridge/source/#L631" title="View source at line 631">Source</a></span></div>
</article>

<article class="doc-entry" id="v-anti-replay-rotate">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">anti-replay-rotate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-AntiReplayFilter" title="net/tls/quic-bridge.AntiReplayFilter">AntiReplayFilter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-anti-replay-rotate" title="Permalink">#</a><a href="/packages/stdlib/net/tls/quic-bridge/source/#L654" title="View source at line 654">Source</a></span></div>
<div class="doc-body">

Rotate generations when `now-ns` advances past `ar-window-ns` (zero allocs).

</div>
</article>

<article class="doc-entry" id="v-derive-initial-secrets">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">derive-initial-secrets</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-derive-initial-secrets" title="Permalink">#</a><a href="/packages/stdlib/net/tls/quic-bridge/source/#L80" title="View source at line 80">Source</a></span></div>
<div class="doc-body">

Derive `(client_initial_secret, server_initial_secret)` from a client
Destination Connection ID (`DCID`) per RFC 9001 §5.2.

</div>
</article>

<article class="doc-entry" id="v-derive-packet-keys">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">derive-packet-keys</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-PacketKeys" title="net/tls/quic-bridge.PacketKeys">PacketKeys</a></code><span class="doc-sig-links"><a href="#v-derive-packet-keys" title="Permalink">#</a><a href="/packages/stdlib/net/tls/quic-bridge/source/#L89" title="View source at line 89">Source</a></span></div>
<div class="doc-body">

Derive AES-128-GCM QUIC packet protection keys (`"quic key"` 16B,
`"quic iv"` 12B, `"quic hp"` 16B) from a 32-byte traffic secret (RFC 9001 §5.1).

</div>
</article>

<article class="doc-entry" id="v-derive-packet-keys-for-suite">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">derive-packet-keys-for-suite</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-PacketKeys" title="net/tls/quic-bridge.PacketKeys">PacketKeys</a></code><span class="doc-sig-links"><a href="#v-derive-packet-keys-for-suite" title="Permalink">#</a><a href="/packages/stdlib/net/tls/quic-bridge/source/#L97" title="View source at line 97">Source</a></span></div>
<div class="doc-body">

Derive QUIC packet protection keys for any RFC 8446 TLS 1.3 cipher suite.

</div>
</article>

<article class="doc-entry" id="v-header-protect-mask-aes128">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-protect-mask-aes128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-header-protect-mask-aes128" title="Permalink">#</a><a href="/packages/stdlib/net/tls/quic-bridge/source/#L129" title="View source at line 129">Source</a></span></div>
<div class="doc-body">

Compute the 5-byte AES-128-ECB header protection mask over a 16-byte sample
(`AES-ECB(hp_key, sample)[0..5]`, per RFC 9001 §5.4.3).

</div>
</article>

<article class="doc-entry" id="v-header-protect-mask-chacha20">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-protect-mask-chacha20</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-header-protect-mask-chacha20" title="Permalink">#</a><a href="/packages/stdlib/net/tls/quic-bridge/source/#L140" title="View source at line 140">Source</a></span></div>
<div class="doc-body">

Compute the 5-byte ChaCha20 header protection mask over a 16-byte sample
(RFC 9001 §5.4.4: `counter = le32(sample[0..4])`, `nonce = sample[4..16]`).

</div>
</article>

<article class="doc-entry" id="v-transport-params-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">transport-params-decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-TransportParams" title="net/tls/quic-bridge.TransportParams">TransportParams</a></code><span class="doc-sig-links"><a href="#v-transport-params-decode" title="Permalink">#</a><a href="/packages/stdlib/net/tls/quic-bridge/source/#L518" title="View source at line 518">Source</a></span></div>
<div class="doc-body">

Decode a wire `quic_transport_parameters` buffer (RFC 9000 §18 + RFC 9221 §3).
Rejects duplicate parameters and out-of-range values; ignores unknown extension IDs.

</div>
</article>

<article class="doc-entry" id="v-transport-params-default">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">transport-params-default</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-TransportParams" title="net/tls/quic-bridge.TransportParams">TransportParams</a></code><span class="doc-sig-links"><a href="#v-transport-params-default" title="Permalink">#</a><a href="/packages/stdlib/net/tls/quic-bridge/source/#L235" title="View source at line 235">Source</a></span></div>
<div class="doc-body">

RFC 9000 §18.2 default transport parameters (with RFC 9221 datagrams disabled = 0).

</div>
</article>

<article class="doc-entry" id="v-transport-params-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">transport-params-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/tls/quic-bridge/#t-TransportParams" title="net/tls/quic-bridge.TransportParams">TransportParams</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-transport-params-encode" title="Permalink">#</a><a href="/packages/stdlib/net/tls/quic-bridge/source/#L265" title="View source at line 265">Source</a></span></div>
<div class="doc-body">

Encode `QuicTransportParams` into the wire TLS `quic_transport_parameters`
extension body (RFC 9000 §18 + RFC 9221 §3).

</div>
</article>

<article class="doc-entry" id="v-update-secret">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">update-secret</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-update-secret" title="Permalink">#</a><a href="/packages/stdlib/net/tls/quic-bridge/source/#L110" title="View source at line 110">Source</a></span></div>
<div class="doc-body">

Advance a QUIC 1-RTT traffic secret via `"quic ku"` (RFC 9001 §6.1).

</div>
</article>

<article class="doc-entry" id="v-v1-initial-salt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">v1-initial-salt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-v1-initial-salt" title="Permalink">#</a><a href="/packages/stdlib/net/tls/quic-bridge/source/#L58" title="View source at line 58">Source</a></span></div>
<div class="doc-body">

RFC 9001 §5.2 QUIC v1 Initial Salt (`0x38762cf7f55934b34d179ae6a4c80cadccbb7f0a`).

</div>
</article>

<article class="doc-entry" id="v-varint-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">varint-decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code><span class="doc-sig-links"><a href="#v-varint-decode" title="Permalink">#</a><a href="/packages/stdlib/net/tls/quic-bridge/source/#L183" title="View source at line 183">Source</a></span></div>
<div class="doc-body">

Decode a QUIC variable-length integer at `pos`, returning `(value, next-pos)`.

</div>
</article>

<article class="doc-entry" id="v-varint-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">varint-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-varint-encode" title="Permalink">#</a><a href="/packages/stdlib/net/tls/quic-bridge/source/#L156" title="View source at line 156">Source</a></span></div>
<div class="doc-body">

Encode a QUIC variable-length integer (`0 <= v < 2^62`, RFC 9000 §16).

</div>
</article>
