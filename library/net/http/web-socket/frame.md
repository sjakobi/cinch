# net/http/web-socket/frame

Zero-allocation (`#[no-alloc]`) RFC 6455 / RFC 8441 WebSocket handshake, incremental frame parser, in-place 128-bit SIMD unmasking, strict streaming UTF-8 validator, and zero-copy headroom frame encoder.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/http/web-socket/frame</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/http/web-socket/frame/source/">View source</a><a href="/packages/search/?q=%2Bnet/http/web-socket/frame">Search module</a><a href="/reference-sources/net/http/web-socket/frame.cinch" download="frame.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../../data/bool.md), [data/bytes](../../../data/bytes.md), [data/core](../../../data/core.md), [data/machine](../../../data/machine.md), [data/nat](../../../data/nat.md), [data/string](../../../data/string.md), [data/wide](../../../data/wide.md), [engine/simd/mask](../../../engine/simd/mask.md), [engine/types](../../../engine/types.md), [net/http/types](../types.md), [prim/atomic](../../../prim/atomic.md), [prim/simd-ext](../../../prim/simd-ext.md), [text/base64](../../../text/base64.md), [text/sha1](../../../text/sha1.md).

<details class="doc-notes"><summary>Module notes</summary>

Zero-allocation (`#[no-alloc]`) RFC 6455 / RFC 8441 WebSocket handshake,
incremental frame parser, in-place 128-bit SIMD unmasking, strict streaming
UTF-8 validator, and zero-copy headroom frame encoder.

Built directly over `Engine.Simd.Mask` (`ws-mask-dma-in-place`),
`Engine.Types`, `Net.Http.Types`, `Prim.Atomic`, `Prim.SimdExt`, and
`Data.Wide`.

Strict RFC 6455 / Autobahn conformance enforced in `#[no-alloc]` hot paths:
  * RFC 6455 §1.3 / §4.2.2 HTTP/1.1 `101 Switching Protocols` handshake with
    zero-alloc register SHA-1 + Base64 `Sec-WebSocket-Accept` computation
    directly into caller DMA buffers.
  * RFC 8441 Extended `CONNECT` (`:protocol = websocket`) validation and
    HPACK (`:status: 200`) / QPACK (`:status: 200`) response helpers for
    HTTP/2 and HTTP/3 WebSockets.
  * Full 7-bit, 16-bit (`126`), and 64-bit (`127`, MSB=0) payload lengths
    with configurable `max-frame-size` guard (`1009 Message Too Big`).
  * Rejects RSV1/RSV2/RSV3 when no extension is negotiated (`1002`).
  * Rejects unmasked client-to-server frames and masked server-to-client
    frames (`1002`).
  * Rejects fragmented control frames (`FIN=0` on Close/Ping/Pong) and
    control frame payloads `> 125` bytes (`1002`).
  * Rejects reserved opcodes `3..7` and `0xB..0xF` (`1002`).
  * Rejects invalid Close status codes (`< 1000`, `1004`, `1005`, `1006`,
    `1015`, `1016..2999`, `>= 5000`, or 1-byte Close payload) (`1002`) and
    invalid UTF-8 Close reason text (`1007`).
  * Rejects interleaved data fragments (`Cont` without active fragmented
    message, or new `Text`/`Binary` while fragmented message in progress)
    (`1002`), while allowing interleaved control frames (`Ping`/`Pong`/`Close`).
  * Strict streaming RFC 3629 UTF-8 DFA with 16-byte SIMD ASCII fast path
    rejecting overlong encodings, UTF-16 surrogates (`U+D800..U+DFFF`),
    codepoints `> U+10FFFF`, and truncated multi-byte sequences on `FIN=1`
    (`1007 Invalid frame payload data`).

</details>

<details class="doc-synopsis"><summary>Synopsis (64 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Header">Header</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Header</strong></code></li><li><a class="syn-name" href="#t-Opcode">Opcode</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Opcode</strong></code></li><li><a class="syn-name" href="#t-ParserState">ParserState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ParserState</strong></code></li><li><a class="syn-name" href="#t-WsFrameResult">WsFrameResult</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">WsFrameResult</strong></code></li><li><a class="syn-name" href="#v-close-abnormal">close-abnormal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">close-abnormal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-close-code-is-valid">close-code-is-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">close-code-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-close-going-away">close-going-away</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">close-going-away</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-close-internal-error">close-internal-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">close-internal-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-close-invalid-payload">close-invalid-payload</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">close-invalid-payload</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-close-mandatory-ext">close-mandatory-ext</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">close-mandatory-ext</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-close-message-too-big">close-message-too-big</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">close-message-too-big</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-close-no-status">close-no-status</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">close-no-status</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-close-normal">close-normal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">close-normal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-close-policy-violation">close-policy-violation</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">close-policy-violation</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-close-protocol-error">close-protocol-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">close-protocol-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-close-tls-handshake">close-tls-handshake</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">close-tls-handshake</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-close-unsupported-data">close-unsupported-data</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">close-unsupported-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-compute-accept">compute-accept</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compute-accept</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-compute-accept-dma">compute-accept-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compute-accept-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-default-max-frame-size">default-max-frame-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">default-max-frame-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-encode-close-dma">encode-close-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-close-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-encode-ping-dma">encode-ping-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-ping-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-encode-pong-dma">encode-pong-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-pong-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-frame-encode-header-dma">frame-encode-header-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-encode-header-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-frame-encode-headroom-raw">frame-encode-headroom-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-encode-headroom-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-frame-encode-masked-raw">frame-encode-masked-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-encode-masked-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-frame-encode-raw">frame-encode-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-encode-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-guid-byte">guid-byte</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">guid-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-handshake-validate-h1-key-dma">handshake-validate-h1-key-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">handshake-validate-h1-key-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-handshake-write-upgrade-dma">handshake-write-upgrade-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">handshake-write-upgrade-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-header-len">header-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-op-binary">op-binary</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">op-binary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-op-close">op-close</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">op-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-op-cont">op-cont</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">op-cont</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-op-ping">op-ping</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">op-ping</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-op-pong">op-pong</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">op-pong</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-op-text">op-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">op-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-opcode-from-u8">opcode-from-u8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opcode-from-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-Opcode" title="net/http/web-socket/frame.Opcode">Opcode</a></code></li><li><a class="syn-name" href="#v-opcode-is-control">opcode-is-control</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opcode-is-control</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-opcode-is-data">opcode-is-data</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opcode-is-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-opcode-is-valid">opcode-is-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opcode-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-opcode-to-u8">opcode-to-u8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opcode-to-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-Opcode" title="net/http/web-socket/frame.Opcode">Opcode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-parse-err-invalid-utf8">parse-err-invalid-utf8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-err-invalid-utf8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-parse-err-protocol">parse-err-protocol</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-err-protocol</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-parse-err-too-big">parse-err-too-big</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-err-too-big</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-parse-frame-dma">parse-frame-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-frame-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-ParserState" title="net/http/web-socket/frame.ParserState">ParserState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-WsFrameResult" title="net/http/web-socket/frame.WsFrameResult">WsFrameResult</a></code></li><li><a class="syn-name" href="#v-parse-header-dma">parse-header-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-header-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-ParserState" title="net/http/web-socket/frame.ParserState">ParserState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-Header" title="net/http/web-socket/frame.Header">Header</a></code></li><li><a class="syn-name" href="#v-parse-need-more">parse-need-more</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-need-more</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-parse-ok">parse-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-parser-apply">parser-apply</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parser-apply</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-ParserState" title="net/http/web-socket/frame.ParserState">ParserState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-WsFrameResult" title="net/http/web-socket/frame.WsFrameResult">WsFrameResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-ParserState" title="net/http/web-socket/frame.ParserState">ParserState</a></code></li><li><a class="syn-name" href="#v-parser-init">parser-init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parser-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-ParserState" title="net/http/web-socket/frame.ParserState">ParserState</a></code></li><li><a class="syn-name" href="#v-parser-init-client">parser-init-client</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parser-init-client</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-ParserState" title="net/http/web-socket/frame.ParserState">ParserState</a></code></li><li><a class="syn-name" href="#v-parser-init-server">parser-init-server</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parser-init-server</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-ParserState" title="net/http/web-socket/frame.ParserState">ParserState</a></code></li><li><a class="syn-name" href="#v-rfc8441-is-protocol-websocket-dma">rfc8441-is-protocol-websocket-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rfc8441-is-protocol-websocket-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-rfc8441-ok-status">rfc8441-ok-status</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rfc8441-ok-status</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code></li><li><a class="syn-name" href="#v-rfc8441-validate-connect-dma">rfc8441-validate-connect-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rfc8441-validate-connect-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-rfc8441-write-ok-h2-dma">rfc8441-write-ok-h2-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rfc8441-write-ok-h2-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-rfc8441-write-ok-h3-dma">rfc8441-write-ok-h3-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rfc8441-write-ok-h3-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-utf8-accept">utf8-accept</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">utf8-accept</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-utf8-is-rejected">utf8-is-rejected</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">utf8-is-rejected</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-utf8-is-valid-final">utf8-is-valid-final</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">utf8-is-valid-final</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-utf8-reject">utf8-reject</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">utf8-reject</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-utf8-validate-raw">utf8-validate-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">utf8-validate-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-utf8-validate-step">utf8-validate-step</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">utf8-validate-step</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Header">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Header</strong></code><span class="doc-sig-links"><a href="#t-Header" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L942" title="View source at line 942">Source</a></span></div>
<div class="doc-body">

Parsed RFC 6455 frame header (24-byte POD).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Header"><code><strong class="tok-constructor">Header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-Header" title="net/http/web-socket/frame.Header">Header</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">status</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">fin</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">rsv</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">opcode</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">masked</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">header-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">close-code</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><code><span class="tok-variable">mask-key</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">pad</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">payload-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Opcode">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Opcode</strong></code><span class="doc-sig-links"><a href="#t-Opcode" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L205" title="View source at line 205">Source</a></span></div>
<div class="doc-body">

Canonical RFC 6455 WebSocket frame opcode (auto-niched single-word enum).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-OpCont"><code><strong class="tok-constructor">OpCont</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-Opcode" title="net/http/web-socket/frame.Opcode">Opcode</a></code></li><li id="k-OpText"><code><strong class="tok-constructor">OpText</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-Opcode" title="net/http/web-socket/frame.Opcode">Opcode</a></code></li><li id="k-OpBinary"><code><strong class="tok-constructor">OpBinary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-Opcode" title="net/http/web-socket/frame.Opcode">Opcode</a></code></li><li id="k-OpClose"><code><strong class="tok-constructor">OpClose</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-Opcode" title="net/http/web-socket/frame.Opcode">Opcode</a></code></li><li id="k-OpPing"><code><strong class="tok-constructor">OpPing</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-Opcode" title="net/http/web-socket/frame.Opcode">Opcode</a></code></li><li id="k-OpPong"><code><strong class="tok-constructor">OpPong</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-Opcode" title="net/http/web-socket/frame.Opcode">Opcode</a></code></li><li id="k-OpReserved"><code><strong class="tok-constructor">OpReserved</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-Opcode" title="net/http/web-socket/frame.Opcode">Opcode</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ParserState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ParserState</strong></code><span class="doc-sig-links"><a href="#t-ParserState" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L905" title="View source at line 905">Source</a></span></div>
<div class="doc-body">

16-byte POD incremental WebSocket parser state tracking active
fragmentation, streaming UTF-8 DFA state, masking direction, allowed RSV
bits, close status, and max frame size guard.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ParserState"><code><strong class="tok-constructor">ParserState</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-ParserState" title="net/http/web-socket/frame.ParserState">ParserState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">ws-ps-frag-opcode</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">ws-ps-utf8-state</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">ws-ps-expect-masked</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">ws-ps-rsv-mask</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">ws-ps-closed</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">ws-ps-pad0</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">ws-ps-pad1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><code><span class="tok-variable">ws-ps-max-frame-size</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-WsFrameResult">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">WsFrameResult</strong></code><span class="doc-sig-links"><a href="#t-WsFrameResult" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L1128" title="View source at line 1128">Source</a></span></div>
<div class="doc-body">

Result of parsing, SIMD-unmasking, and validating one complete RFC 6455
frame in place inside a DMA buffer (24-byte POD).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-WsFrameResult"><code><strong class="tok-constructor">WsFrameResult</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-WsFrameResult" title="net/http/web-socket/frame.WsFrameResult">WsFrameResult</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">status</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">fin</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">opcode</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">msg-opcode</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">close-code</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><code><span class="tok-variable">header-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><code><span class="tok-variable">payload-off</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">payload-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">consumed</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">next-frag-opcode</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">next-utf8-state</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">next-closed</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">pad</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-close-abnormal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">close-abnormal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-close-abnormal" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L295" title="View source at line 295">Source</a></span></div>
</article>

<article class="doc-entry" id="v-close-code-is-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">close-code-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-close-code-is-valid" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L332" title="View source at line 332">Source</a></span></div>
<div class="doc-body">

RFC 6455 §7.4.2 / Autobahn Close status code validation.
Accepts `1000..1003`, `1007..1014`, and `3000..4999`; rejects `< 1000`,
`1004`, `1005`, `1006`, `1015`, `1016..2999`, and `>= 5000`.

</div>
</article>

<article class="doc-entry" id="v-close-going-away">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">close-going-away</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-close-going-away" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L279" title="View source at line 279">Source</a></span></div>
</article>

<article class="doc-entry" id="v-close-internal-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">close-internal-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-close-internal-error" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L315" title="View source at line 315">Source</a></span></div>
</article>

<article class="doc-entry" id="v-close-invalid-payload">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">close-invalid-payload</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-close-invalid-payload" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L299" title="View source at line 299">Source</a></span></div>
</article>

<article class="doc-entry" id="v-close-mandatory-ext">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">close-mandatory-ext</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-close-mandatory-ext" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L311" title="View source at line 311">Source</a></span></div>
</article>

<article class="doc-entry" id="v-close-message-too-big">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">close-message-too-big</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-close-message-too-big" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L307" title="View source at line 307">Source</a></span></div>
</article>

<article class="doc-entry" id="v-close-no-status">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">close-no-status</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-close-no-status" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L291" title="View source at line 291">Source</a></span></div>
</article>

<article class="doc-entry" id="v-close-normal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">close-normal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-close-normal" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L275" title="View source at line 275">Source</a></span></div>
<div class="doc-body">

RFC 6455 §7.4.1 Close status codes

</div>
</article>

<article class="doc-entry" id="v-close-policy-violation">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">close-policy-violation</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-close-policy-violation" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L303" title="View source at line 303">Source</a></span></div>
</article>

<article class="doc-entry" id="v-close-protocol-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">close-protocol-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-close-protocol-error" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L283" title="View source at line 283">Source</a></span></div>
</article>

<article class="doc-entry" id="v-close-tls-handshake">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">close-tls-handshake</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-close-tls-handshake" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L319" title="View source at line 319">Source</a></span></div>
</article>

<article class="doc-entry" id="v-close-unsupported-data">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">close-unsupported-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-close-unsupported-data" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L287" title="View source at line 287">Source</a></span></div>
</article>

<article class="doc-entry" id="v-compute-accept">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compute-accept</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-compute-accept" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L649" title="View source at line 649">Source</a></span></div>
<div class="doc-body">

Pure string convenience helper computing RFC 6455 `Sec-WebSocket-Accept`
via `Text.Sha1` + `Text.Base64`.

</div>
</article>

<article class="doc-entry" id="v-compute-accept-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compute-accept-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-compute-accept-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L614" title="View source at line 614">Source</a></span></div>
<div class="doc-body">

Zero-allocation RFC 6455 `Sec-WebSocket-Accept` computation directly in
DMA memory: writes the exact 28-byte Base64(SHA-1(key || GUID)) string to
`dst[0..28)` and returns `28` (or `0` if `key-len == 0` or `key-len > 1024`).

</div>
</article>

<article class="doc-entry" id="v-default-max-frame-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">default-max-frame-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-default-max-frame-size" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L324" title="View source at line 324">Source</a></span></div>
<div class="doc-body">

Default maximum accepted WebSocket frame payload size (16 MiB).

</div>
</article>

<article class="doc-entry" id="v-encode-close-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-close-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-encode-close-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L1357" title="View source at line 1357">Source</a></span></div>
<div class="doc-body">

Encode an unmasked server `Close` control frame with 16-bit big-endian
`status-code` and optional UTF-8 `reason[0..reason-len)` (`reason-len <= 123`).

</div>
</article>

<article class="doc-entry" id="v-encode-ping-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-ping-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-encode-ping-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L1349" title="View source at line 1349">Source</a></span></div>
<div class="doc-body">

Encode an unmasked server `Ping` control frame with `payload[0..len)` (`len <= 125`).

</div>
</article>

<article class="doc-entry" id="v-encode-pong-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-pong-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-encode-pong-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L1342" title="View source at line 1342">Source</a></span></div>
<div class="doc-body">

Encode an unmasked server `Pong` control frame echoing `payload[0..len)` (`len <= 125`).

</div>
</article>

<article class="doc-entry" id="v-frame-encode-header-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-encode-header-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-frame-encode-header-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L1259" title="View source at line 1259">Source</a></span></div>
<div class="doc-body">

Write an RFC 6455 frame header directly into `dst[0..cap)`.
Returns header bytes written (`2..14`), or `0` on insufficient capacity.

</div>
</article>

<article class="doc-entry" id="v-frame-encode-headroom-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-encode-headroom-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-frame-encode-headroom-raw" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L1313" title="View source at line 1313">Source</a></span></div>
<div class="doc-body">

Zero-copy headroom server frame encoder: writes the 2/4/10-byte RFC 6455
header immediately before `payload-addr` at `payload-addr - hdr-len`
(caller MUST ensure at least 10 bytes of headroom before `payload-addr`).
Returns `hdr-len` so the caller transmits `[payload-addr - hdr-len, hdr-len + payload-len)`
with zero payload copying.

</div>
</article>

<article class="doc-entry" id="v-frame-encode-masked-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-encode-masked-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-frame-encode-masked-raw" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L1322" title="View source at line 1322">Source</a></span></div>
<div class="doc-body">

Zero-alloc client (masked) frame encoder: writes masked RFC 6455 header
+ copies payload + masks payload in place with `ws-mask-dma-in-place`.

</div>
</article>

<article class="doc-entry" id="v-frame-encode-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-encode-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-frame-encode-raw" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L1292" title="View source at line 1292">Source</a></span></div>
<div class="doc-body">

Zero-alloc server frame encoder: writes the 2/4/10-byte unmasked RFC 6455
header + payload directly into `dst[0..cap)`. Returns total bytes written,
or `0` on insufficient capacity.

</div>
</article>

<article class="doc-entry" id="v-guid-byte">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">guid-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-guid-byte" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L367" title="View source at line 367">Source</a></span></div>
<div class="doc-body">

Byte `idx` (`0..35`) of the RFC 6455 GUID `"258EAFA5-E914-47DA-95CA-C5AB0DC85B11"`.

</div>
</article>

<article class="doc-entry" id="v-handshake-validate-h1-key-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">handshake-validate-h1-key-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-handshake-validate-h1-key-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L672" title="View source at line 672">Source</a></span></div>
<div class="doc-body">

Validate an RFC 6455 §4.1 `Sec-WebSocket-Key` (exact 24-byte Base64 of
16 random bytes: 22 standard Base64 chars followed by `"=="`).

</div>
</article>

<article class="doc-entry" id="v-handshake-write-upgrade-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">handshake-write-upgrade-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-handshake-write-upgrade-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L692" title="View source at line 692">Source</a></span></div>
<div class="doc-body">

Format a complete RFC 6455 HTTP/1.1 `101 Switching Protocols` response
directly into `dst[pos..cap)` (129 bytes):

  HTTP/1.1 101 Switching Protocols\r\n
  Upgrade: websocket\r\n
  Connection: Upgrade\r\n
  Sec-WebSocket-Accept: <28 bytes>\r\n
  \r\n

Returns the updated write position (`pos + 129`), or `0` if `key-len == 0`
or insufficient buffer capacity.

</div>
</article>

<article class="doc-entry" id="v-header-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-header-len" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L1248" title="View source at line 1248">Source</a></span></div>
<div class="doc-body">

Compute the exact RFC 6455 wire header length (`2`, `4`, or `10` bytes
for unmasked server frames; `+4` bytes when masked).

</div>
</article>

<article class="doc-entry" id="v-op-binary">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">op-binary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-op-binary" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L189" title="View source at line 189">Source</a></span></div>
</article>

<article class="doc-entry" id="v-op-close">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">op-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-op-close" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L193" title="View source at line 193">Source</a></span></div>
</article>

<article class="doc-entry" id="v-op-cont">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">op-cont</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-op-cont" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L181" title="View source at line 181">Source</a></span></div>
</article>

<article class="doc-entry" id="v-op-ping">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">op-ping</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-op-ping" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L197" title="View source at line 197">Source</a></span></div>
</article>

<article class="doc-entry" id="v-op-pong">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">op-pong</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-op-pong" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L201" title="View source at line 201">Source</a></span></div>
</article>

<article class="doc-entry" id="v-op-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">op-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-op-text" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L185" title="View source at line 185">Source</a></span></div>
</article>

<article class="doc-entry" id="v-opcode-from-u8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opcode-from-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-Opcode" title="net/http/web-socket/frame.Opcode">Opcode</a></code><span class="doc-sig-links"><a href="#v-opcode-from-u8" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L226" title="View source at line 226">Source</a></span></div>
<div class="doc-body">

Auto-niched single-word enum: zero runtime heap allocation.

</div>
</article>

<article class="doc-entry" id="v-opcode-is-control">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opcode-is-control</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-opcode-is-control" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L238" title="View source at line 238">Source</a></span></div>
</article>

<article class="doc-entry" id="v-opcode-is-data">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opcode-is-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-opcode-is-data" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L243" title="View source at line 243">Source</a></span></div>
</article>

<article class="doc-entry" id="v-opcode-is-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opcode-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-opcode-is-valid" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L248" title="View source at line 248">Source</a></span></div>
</article>

<article class="doc-entry" id="v-opcode-to-u8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opcode-to-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-Opcode" title="net/http/web-socket/frame.Opcode">Opcode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-opcode-to-u8" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L215" title="View source at line 215">Source</a></span></div>
</article>

<article class="doc-entry" id="v-parse-err-invalid-utf8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-err-invalid-utf8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-parse-err-invalid-utf8" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L266" title="View source at line 266">Source</a></span></div>
</article>

<article class="doc-entry" id="v-parse-err-protocol">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-err-protocol</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-parse-err-protocol" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L262" title="View source at line 262">Source</a></span></div>
</article>

<article class="doc-entry" id="v-parse-err-too-big">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-err-too-big</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-parse-err-too-big" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L270" title="View source at line 270">Source</a></span></div>
</article>

<article class="doc-entry" id="v-parse-frame-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-frame-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-ParserState" title="net/http/web-socket/frame.ParserState">ParserState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-WsFrameResult" title="net/http/web-socket/frame.WsFrameResult">WsFrameResult</a></code><span class="doc-sig-links"><a href="#v-parse-frame-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L1170" title="View source at line 1170">Source</a></span></div>
<div class="doc-body">

Incrementally parse one RFC 6455 frame from `base[off..end)`, unmask its
payload in place via `Engine.Simd.Mask.ws-mask-dma-in-place`, validate
Close status codes and streaming UTF-8 (including across fragmented Text
frames and Close reason text), and return updated parser state fields.
Zero heap allocations (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-parse-header-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-header-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-ParserState" title="net/http/web-socket/frame.ParserState">ParserState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-Header" title="net/http/web-socket/frame.Header">Header</a></code><span class="doc-sig-links"><a href="#v-parse-header-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L1037" title="View source at line 1037">Source</a></span></div>
<div class="doc-body">

Validates RSV bits, opcode validity, masking direction, control-frame rules,
fragmentation sequencing, 64-bit length MSB=0, and `max-frame-size`.

</div>
</article>

<article class="doc-entry" id="v-parse-need-more">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-need-more</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-parse-need-more" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L258" title="View source at line 258">Source</a></span></div>
</article>

<article class="doc-entry" id="v-parse-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-parse-ok" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L254" title="View source at line 254">Source</a></span></div>
<div class="doc-body">

Parse outcome codes

</div>
</article>

<article class="doc-entry" id="v-parser-apply">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parser-apply</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-ParserState" title="net/http/web-socket/frame.ParserState">ParserState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-WsFrameResult" title="net/http/web-socket/frame.WsFrameResult">WsFrameResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-ParserState" title="net/http/web-socket/frame.ParserState">ParserState</a></code><span class="doc-sig-links"><a href="#v-parser-apply" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L1152" title="View source at line 1152">Source</a></span></div>
<div class="doc-body">

Advance `WsParserState` using the state transition recorded in `WsFrameResult`.

</div>
</article>

<article class="doc-entry" id="v-parser-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parser-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-ParserState" title="net/http/web-socket/frame.ParserState">ParserState</a></code><span class="doc-sig-links"><a href="#v-parser-init" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L935" title="View source at line 935">Source</a></span></div>
<div class="doc-body">

Initialize parser state with explicit masking expectation, allowed RSV
bitmask (`0..7`), and maximum frame payload size.

</div>
</article>

<article class="doc-entry" id="v-parser-init-client">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parser-init-client</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-ParserState" title="net/http/web-socket/frame.ParserState">ParserState</a></code><span class="doc-sig-links"><a href="#v-parser-init-client" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L927" title="View source at line 927">Source</a></span></div>
<div class="doc-body">

Initialize client-side parser state (requires server frames to be unmasked,
rejects RSV1/2/3).

</div>
</article>

<article class="doc-entry" id="v-parser-init-server">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parser-init-server</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/web-socket/frame/#t-ParserState" title="net/http/web-socket/frame.ParserState">ParserState</a></code><span class="doc-sig-links"><a href="#v-parser-init-server" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L919" title="View source at line 919">Source</a></span></div>
<div class="doc-body">

Initialize server-side parser state (requires client frames to be masked,
rejects RSV1/2/3).

</div>
</article>

<article class="doc-entry" id="v-rfc8441-is-protocol-websocket-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rfc8441-is-protocol-websocket-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-rfc8441-is-protocol-websocket-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L731" title="View source at line 731">Source</a></span></div>
<div class="doc-body">

Exact RFC 8441 `:protocol = websocket` matcher in DMA memory (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-rfc8441-ok-status">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rfc8441-ok-status</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/types/#t-Status" title="net/http/types.Status">Status</a></code><span class="doc-sig-links"><a href="#v-rfc8441-ok-status" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L802" title="View source at line 802">Source</a></span></div>
<div class="doc-body">

Canonical HTTP `200` status for RFC 8441 Extended `CONNECT` responses.

</div>
</article>

<article class="doc-entry" id="v-rfc8441-validate-connect-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rfc8441-validate-connect-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-rfc8441-validate-connect-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L763" title="View source at line 763">Source</a></span></div>
<div class="doc-body">

Validate an RFC 8441 Extended `CONNECT` request for HTTP/2 & HTTP/3 WebSockets:
requires `:method == CONNECT`, `:protocol == "websocket"`, `:scheme` in
`{"http", "https"}`, non-empty `:authority`, non-empty `:path`, and
`sec-websocket-version == "13"`.

</div>
</article>

<article class="doc-entry" id="v-rfc8441-write-ok-h2-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rfc8441-write-ok-h2-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-rfc8441-write-ok-h2-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L781" title="View source at line 781">Source</a></span></div>
<div class="doc-body">

Write an RFC 8441 HTTP/2 `200` Extended `CONNECT` response header block
(HPACK static indexed `:status: 200`, index 8 -> single byte `0x88`) directly
into `dst[pos..cap)`. Returns `pos + 1` or `0` on short capacity.

</div>
</article>

<article class="doc-entry" id="v-rfc8441-write-ok-h3-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rfc8441-write-ok-h3-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-rfc8441-write-ok-h3-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L790" title="View source at line 790">Source</a></span></div>
<div class="doc-body">

Write an RFC 8441 / RFC 9220 HTTP/3 `200` Extended `CONNECT` response
header block (QPACK prefix `0x00 0x00` + static indexed `:status: 200`,
index 25 -> `0xD9`) directly into `dst[pos..cap)`. Returns `pos + 3` or `0`.

</div>
</article>

<article class="doc-entry" id="v-utf8-accept">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">utf8-accept</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-utf8-accept" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L811" title="View source at line 811">Source</a></span></div>
<div class="doc-body">

UTF-8 DFA accepting / initial state (valid at message boundaries `FIN=1`).

</div>
</article>

<article class="doc-entry" id="v-utf8-is-rejected">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">utf8-is-rejected</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-utf8-is-rejected" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L835" title="View source at line 835">Source</a></span></div>
</article>

<article class="doc-entry" id="v-utf8-is-valid-final">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">utf8-is-valid-final</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-utf8-is-valid-final" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L830" title="View source at line 830">Source</a></span></div>
</article>

<article class="doc-entry" id="v-utf8-reject">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">utf8-reject</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-utf8-reject" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L816" title="View source at line 816">Source</a></span></div>
<div class="doc-body">

UTF-8 DFA sticky rejection state (triggers WebSocket close `1007`).

</div>
</article>

<article class="doc-entry" id="v-utf8-validate-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">utf8-validate-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-utf8-validate-raw" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L879" title="View source at line 879">Source</a></span></div>
<div class="doc-body">

Validate `len` DMA bytes starting at `addr` from streaming DFA state `st`
(`#[no-alloc]`). Uses a 16-byte SIMD ASCII fast path whenever `st == 0`
and falls back to exact byte-by-byte DFA transitions on multi-byte sequences.

</div>
</article>

<article class="doc-entry" id="v-utf8-validate-step">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">utf8-validate-step</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-utf8-validate-step" title="Permalink">#</a><a href="/packages/stdlib/net/http/web-socket/frame/source/#L844" title="View source at line 844">Source</a></span></div>
<div class="doc-body">

Single-byte strict RFC 3629 UTF-8 DFA transition (`#[no-alloc]`).
Rejects overlong sequences (`0xC0..0xC1`, `0xE0 0x80..0x9F`, `0xF0 0x80..0x8F`),
UTF-16 surrogates (`0xED 0xA0..0xBF`), codepoints `> U+10FFFF`
(`0xF4 0x90..0xBF`, `0xF5..0xFF`), and unexpected continuation/lead bytes.

</div>
</article>
