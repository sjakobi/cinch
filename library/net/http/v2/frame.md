# net/http/v2/frame

RFC 9113 HTTP/2 Binary Framing Layer (`#[no-alloc]`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/http/v2/frame</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/http/v2/frame/source/">View source</a><a href="/packages/search/?q=%2Bnet/http/v2/frame">Search module</a><a href="/reference-sources/net/http/v2/frame.cinch" download="frame.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../../data/bool.md), [data/core](../../../data/core.md), [data/machine](../../../data/machine.md), [data/wide](../../../data/wide.md), [engine/mem/dma-pool](../../../engine/mem/dma-pool.md), [engine/types](../../../engine/types.md), [prim/atomic](../../../prim/atomic.md).

<details class="doc-notes"><summary>Module notes</summary>

RFC 9113 HTTP/2 Binary Framing Layer (`#[no-alloc]`).

Provides:
  * Zero-allocation 9-byte RFC 9113 frame header encoder/decoder
    (`H2FrameHeader`: 24-bit `length`, 8-bit `frame_type`, 8-bit `flags`,
    31-bit `stream_id` with reserved bit masked on read and cleared on write).
  * Zero-copy 9-byte headroom DMA framing (`h2-frame-write-headroom`) writing
    the 9-byte HTTP/2 frame header directly ahead of payload in a `DmaSlice`.
  * Complete RFC 9113 & RFC 9218 frame type, flag, SETTINGS identifier, and
    error code vocabularies (`NO_ERROR = 0x0` .. `HTTP_1_1_REQUIRED = 0xd`).
  * 24-byte HTTP/2 client connection preface (`PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n`)
    word-parallel DMA validator and writer.
  * Strict RFC 9113 frame-size, stream-id=0, and PADDED payload validation,
    plus zero-alloc control frame writers (`SETTINGS`, `PING`, `GOAWAY`,
    `RST_STREAM`, `WINDOW_UPDATE`).

</details>

<details class="doc-synopsis"><summary>Synopsis (77 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-FrameHeader">FrameHeader</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FrameHeader</strong></code></li><li><a class="syn-name" href="#t-PayloadBounds">PayloadBounds</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PayloadBounds</strong></code></li><li><a class="syn-name" href="#v-client-preface-len">client-preface-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">client-preface-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-default-header-table-size">default-header-table-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">default-header-table-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-default-initial-window-size">default-initial-window-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">default-initial-window-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-default-max-frame-size">default-max-frame-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">default-max-frame-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-err-cancel">err-cancel</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-cancel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-err-compression-error">err-compression-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-compression-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-err-connect-error">err-connect-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-connect-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-err-enhance-your-calm">err-enhance-your-calm</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-enhance-your-calm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-err-flow-control-error">err-flow-control-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-flow-control-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-err-frame-size-error">err-frame-size-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-frame-size-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-err-http11-required">err-http11-required</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-http11-required</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-err-inadequate-security">err-inadequate-security</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-inadequate-security</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-err-internal-error">err-internal-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-internal-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-err-no-error">err-no-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-no-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-err-protocol-error">err-protocol-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-protocol-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-err-refused-stream">err-refused-stream</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-refused-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-err-settings-timeout">err-settings-timeout</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-settings-timeout</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-err-stream-closed">err-stream-closed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-stream-closed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-flag-ack">flag-ack</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flag-ack</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-flag-end-headers">flag-end-headers</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flag-end-headers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-flag-end-stream">flag-end-stream</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flag-end-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-flag-none">flag-none</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flag-none</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-flag-padded">flag-padded</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flag-padded</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-flag-priority">flag-priority</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flag-priority</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-frame-continuation">frame-continuation</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-continuation</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-frame-data">frame-data</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-frame-goaway">frame-goaway</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-goaway</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-frame-headers">frame-headers</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-headers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-frame-ping">frame-ping</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-ping</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-frame-priority">frame-priority</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-priority</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-frame-priority-update">frame-priority-update</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-priority-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-frame-push-promise">frame-push-promise</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-push-promise</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-frame-read-header-dma">frame-read-header-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-read-header-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-FrameHeader" title="net/http/v2/frame.FrameHeader">FrameHeader</a></code></li><li><a class="syn-name" href="#v-frame-rst-stream">frame-rst-stream</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-rst-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-frame-settings">frame-settings</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-settings</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-frame-strip-padding-dma">frame-strip-padding-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-strip-padding-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-PayloadBounds" title="net/http/v2/frame.PayloadBounds">PayloadBounds</a></code></li><li><a class="syn-name" href="#v-frame-validate-header">frame-validate-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-validate-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-FrameHeader" title="net/http/v2/frame.FrameHeader">FrameHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-frame-window-update">frame-window-update</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-window-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-frame-write-header-dma">frame-write-header-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-write-header-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-FrameHeader" title="net/http/v2/frame.FrameHeader">FrameHeader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-frame-write-headroom">frame-write-headroom</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-write-headroom</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a></code></li><li><a class="syn-name" href="#v-frame-write-headroom-raw">frame-write-headroom-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-write-headroom-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-h2-header-empty">h2-header-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">h2-header-empty</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-FrameHeader" title="net/http/v2/frame.FrameHeader">FrameHeader</a></code></li><li><a class="syn-name" href="#v-h2-payload-bounds-empty">h2-payload-bounds-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">h2-payload-bounds-empty</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-PayloadBounds" title="net/http/v2/frame.PayloadBounds">PayloadBounds</a></code></li><li><a class="syn-name" href="#v-header-eq">header-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-FrameHeader" title="net/http/v2/frame.FrameHeader">FrameHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-FrameHeader" title="net/http/v2/frame.FrameHeader">FrameHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-header-len">header-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-header-make">header-make</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-make</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-FrameHeader" title="net/http/v2/frame.FrameHeader">FrameHeader</a></code></li><li><a class="syn-name" href="#v-header-pack-u128">header-pack-u128</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-pack-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-FrameHeader" title="net/http/v2/frame.FrameHeader">FrameHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-header-unpack-u128">header-unpack-u128</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-unpack-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-FrameHeader" title="net/http/v2/frame.FrameHeader">FrameHeader</a></code></li><li><a class="syn-name" href="#v-max-allowed-frame-size">max-allowed-frame-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-allowed-frame-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-max-window-size">max-window-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-window-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-preface-match-dma">preface-match-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">preface-match-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-preface-mismatch">preface-mismatch</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">preface-mismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-preface-need-more">preface-need-more</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">preface-need-more</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-preface-ok">preface-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">preface-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-preface-write-dma">preface-write-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">preface-write-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-read-be16">read-be16</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-be16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-read-be24">read-be24</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-be24</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-read-be32">read-be32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-be32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-setting-enable-connect-protocol">setting-enable-connect-protocol</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">setting-enable-connect-protocol</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-setting-enable-push">setting-enable-push</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">setting-enable-push</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-setting-header-table-size">setting-header-table-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">setting-header-table-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-setting-initial-window-size">setting-initial-window-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">setting-initial-window-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-setting-max-concurrent-streams">setting-max-concurrent-streams</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">setting-max-concurrent-streams</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-setting-max-frame-size">setting-max-frame-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">setting-max-frame-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-setting-max-header-list-size">setting-max-header-list-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">setting-max-header-list-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-stream-id-mask">stream-id-mask</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-id-mask</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-write-be16">write-be16</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-be16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-write-be24">write-be24</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-be24</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-write-be32">write-be32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-be32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-write-goaway-dma">write-goaway-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-goaway-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-write-ping-dma">write-ping-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-ping-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-write-rst-stream-dma">write-rst-stream-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-rst-stream-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-write-settings-ack-dma">write-settings-ack-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-settings-ack-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-write-settings-entry-dma">write-settings-entry-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-settings-entry-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-write-window-update-dma">write-window-update-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-window-update-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-FrameHeader">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FrameHeader</strong></code><span class="doc-sig-links"><a href="#t-FrameHeader" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L378" title="View source at line 378">Source</a></span></div>
<div class="doc-body">

Decoded 9-byte RFC 9113 frame header (12-byte POD).
`fh-length` is 24-bit (`0..16777215`); `fh-stream-id` is 31-bit with R=0.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-FrameHeader"><code><strong class="tok-constructor">FrameHeader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-FrameHeader" title="net/http/v2/frame.FrameHeader">FrameHeader</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">fh-length</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">fh-type</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">fh-flags</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">fh-pad</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><code><span class="tok-variable">fh-stream-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-PayloadBounds">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PayloadBounds</strong></code><span class="doc-sig-links"><a href="#t-PayloadBounds" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L427" title="View source at line 427">Source</a></span></div>
<div class="doc-body">

Result of stripping optional `PADDED` framing from a DATA/HEADERS payload.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-PayloadBounds"><code><strong class="tok-constructor">PayloadBounds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-PayloadBounds" title="net/http/v2/frame.PayloadBounds">PayloadBounds</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">pb-err</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">pb-data-off</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">pb-data-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">pb-pad-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-client-preface-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">client-preface-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-client-preface-len" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L127" title="View source at line 127">Source</a></span></div>
</article>

<article class="doc-entry" id="v-default-header-table-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">default-header-table-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-default-header-table-size" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L152" title="View source at line 152">Source</a></span></div>
</article>

<article class="doc-entry" id="v-default-initial-window-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">default-initial-window-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-default-initial-window-size" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L142" title="View source at line 142">Source</a></span></div>
</article>

<article class="doc-entry" id="v-default-max-frame-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">default-max-frame-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-default-max-frame-size" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L132" title="View source at line 132">Source</a></span></div>
</article>

<article class="doc-entry" id="v-err-cancel">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-cancel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-err-cancel" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L291" title="View source at line 291">Source</a></span></div>
</article>

<article class="doc-entry" id="v-err-compression-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-compression-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-err-compression-error" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L296" title="View source at line 296">Source</a></span></div>
</article>

<article class="doc-entry" id="v-err-connect-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-connect-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-err-connect-error" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L301" title="View source at line 301">Source</a></span></div>
</article>

<article class="doc-entry" id="v-err-enhance-your-calm">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-enhance-your-calm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-err-enhance-your-calm" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L306" title="View source at line 306">Source</a></span></div>
</article>

<article class="doc-entry" id="v-err-flow-control-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-flow-control-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-err-flow-control-error" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L266" title="View source at line 266">Source</a></span></div>
</article>

<article class="doc-entry" id="v-err-frame-size-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-frame-size-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-err-frame-size-error" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L281" title="View source at line 281">Source</a></span></div>
</article>

<article class="doc-entry" id="v-err-http11-required">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-http11-required</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-err-http11-required" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L316" title="View source at line 316">Source</a></span></div>
</article>

<article class="doc-entry" id="v-err-inadequate-security">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-inadequate-security</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-err-inadequate-security" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L311" title="View source at line 311">Source</a></span></div>
</article>

<article class="doc-entry" id="v-err-internal-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-internal-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-err-internal-error" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L261" title="View source at line 261">Source</a></span></div>
</article>

<article class="doc-entry" id="v-err-no-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-no-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-err-no-error" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L251" title="View source at line 251">Source</a></span></div>
<div class="doc-body">

RFC 9113 §7 Error Codes (`0x0` .. `0xd`)

</div>
</article>

<article class="doc-entry" id="v-err-protocol-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-protocol-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-err-protocol-error" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L256" title="View source at line 256">Source</a></span></div>
</article>

<article class="doc-entry" id="v-err-refused-stream">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-refused-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-err-refused-stream" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L286" title="View source at line 286">Source</a></span></div>
</article>

<article class="doc-entry" id="v-err-settings-timeout">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-settings-timeout</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-err-settings-timeout" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L271" title="View source at line 271">Source</a></span></div>
</article>

<article class="doc-entry" id="v-err-stream-closed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-stream-closed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-err-stream-closed" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L276" title="View source at line 276">Source</a></span></div>
</article>

<article class="doc-entry" id="v-flag-ack">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flag-ack</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-flag-ack" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L230" title="View source at line 230">Source</a></span></div>
</article>

<article class="doc-entry" id="v-flag-end-headers">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flag-end-headers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-flag-end-headers" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L235" title="View source at line 235">Source</a></span></div>
</article>

<article class="doc-entry" id="v-flag-end-stream">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flag-end-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-flag-end-stream" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L225" title="View source at line 225">Source</a></span></div>
</article>

<article class="doc-entry" id="v-flag-none">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flag-none</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-flag-none" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L220" title="View source at line 220">Source</a></span></div>
<div class="doc-body">

Frame flags

</div>
</article>

<article class="doc-entry" id="v-flag-padded">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flag-padded</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-flag-padded" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L240" title="View source at line 240">Source</a></span></div>
</article>

<article class="doc-entry" id="v-flag-priority">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flag-priority</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-flag-priority" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L245" title="View source at line 245">Source</a></span></div>
</article>

<article class="doc-entry" id="v-frame-continuation">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-continuation</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-frame-continuation" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L208" title="View source at line 208">Source</a></span></div>
</article>

<article class="doc-entry" id="v-frame-data">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-frame-data" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L163" title="View source at line 163">Source</a></span></div>
<div class="doc-body">

Frame types

</div>
</article>

<article class="doc-entry" id="v-frame-goaway">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-goaway</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-frame-goaway" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L198" title="View source at line 198">Source</a></span></div>
</article>

<article class="doc-entry" id="v-frame-headers">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-headers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-frame-headers" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L168" title="View source at line 168">Source</a></span></div>
</article>

<article class="doc-entry" id="v-frame-ping">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-ping</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-frame-ping" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L193" title="View source at line 193">Source</a></span></div>
</article>

<article class="doc-entry" id="v-frame-priority">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-priority</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-frame-priority" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L173" title="View source at line 173">Source</a></span></div>
</article>

<article class="doc-entry" id="v-frame-priority-update">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-priority-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-frame-priority-update" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L214" title="View source at line 214">Source</a></span></div>
<div class="doc-body">

RFC 9218 §7.1 PRIORITY_UPDATE frame (`0x10`)

</div>
</article>

<article class="doc-entry" id="v-frame-push-promise">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-push-promise</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-frame-push-promise" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L188" title="View source at line 188">Source</a></span></div>
</article>

<article class="doc-entry" id="v-frame-read-header-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-read-header-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-FrameHeader" title="net/http/v2/frame.FrameHeader">FrameHeader</a></code><span class="doc-sig-links"><a href="#v-frame-read-header-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L643" title="View source at line 643">Source</a></span></div>
<div class="doc-body">

Decode a 9-byte RFC 9113 frame header at `src + off`.
Masks the reserved high bit (R) of `stream_id` to `0` per RFC 9113 §4.1.
Caller must ensure at least 9 bytes are readable at `src + off`.

</div>
</article>

<article class="doc-entry" id="v-frame-rst-stream">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-rst-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-frame-rst-stream" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L178" title="View source at line 178">Source</a></span></div>
</article>

<article class="doc-entry" id="v-frame-settings">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-settings</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-frame-settings" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L183" title="View source at line 183">Source</a></span></div>
</article>

<article class="doc-entry" id="v-frame-strip-padding-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-strip-padding-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-PayloadBounds" title="net/http/v2/frame.PayloadBounds">PayloadBounds</a></code><span class="doc-sig-links"><a href="#v-frame-strip-padding-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L769" title="View source at line 769">Source</a></span></div>
<div class="doc-body">

Strip optional RFC 9113 `PADDED` framing from a payload at `[base + off, base + off + len)`.
Per RFC 9113 §6.1 / §6.2, if `PADDED` is set and `1 + pad_length > len`,
returns `pb-err = h2-err-protocol-error`.

</div>
</article>

<article class="doc-entry" id="v-frame-validate-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-validate-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-FrameHeader" title="net/http/v2/frame.FrameHeader">FrameHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-frame-validate-header" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L718" title="View source at line 718">Source</a></span></div>
<div class="doc-body">

Validate an `H2FrameHeader` against `max-frame-size` and RFC 9113 §6
frame-size and stream-identifier rules. Returns `h2-err-no-error` (0) if
valid, or the exact RFC 9113 error code (`FRAME_SIZE_ERROR` / `PROTOCOL_ERROR`).

</div>
</article>

<article class="doc-entry" id="v-frame-window-update">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-window-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-frame-window-update" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L203" title="View source at line 203">Source</a></span></div>
</article>

<article class="doc-entry" id="v-frame-write-header-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-write-header-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-FrameHeader" title="net/http/v2/frame.FrameHeader">FrameHeader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-frame-write-header-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L657" title="View source at line 657">Source</a></span></div>
<div class="doc-body">

Encode a 9-byte RFC 9113 frame header into `[dst + pos, dst + cap)`,
clearing the reserved bit (R=0) and masking length to 24 bits.
Returns `pos + 9` on success, or `0` if insufficient buffer capacity.

</div>
</article>

<article class="doc-entry" id="v-frame-write-headroom">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-write-headroom</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a></code><span class="doc-sig-links"><a href="#v-frame-write-headroom" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L690" title="View source at line 690">Source</a></span></div>
<div class="doc-body">

Zero-copy 9-byte headroom DMA framing on a `DmaSlice` (from
`dma-slice-reserve-headroom`). Writes the 9-byte RFC 9113 frame header
directly at `payload-slice.slice-addr - 9` without copying payload bytes,
returning the combined `DmaSlice` spanning `[hdr-off, hdr-off + 9 + payload-len)`.
Returns `dma-slice-empty ()` if `payload-slice.slice-off < 9`,
`payload-len > payload-slice.slice-cap`, or `payload-len > 0xFFFFFF`.

</div>
</article>

<article class="doc-entry" id="v-frame-write-headroom-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-write-headroom-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-frame-write-headroom-raw" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L672" title="View source at line 672">Source</a></span></div>
<div class="doc-body">

Zero-copy 9-byte headroom DMA framing directly ahead of payload in a
raw buffer where `payload-addr` has at least 9 leading headroom bytes.

</div>
</article>

<article class="doc-entry" id="v-h2-header-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">h2-header-empty</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-FrameHeader" title="net/http/v2/frame.FrameHeader">FrameHeader</a></code><span class="doc-sig-links"><a href="#v-h2-header-empty" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L403" title="View source at line 403">Source</a></span></div>
</article>

<article class="doc-entry" id="v-h2-payload-bounds-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">h2-payload-bounds-empty</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-PayloadBounds" title="net/http/v2/frame.PayloadBounds">PayloadBounds</a></code><span class="doc-sig-links"><a href="#v-h2-payload-bounds-empty" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L441" title="View source at line 441">Source</a></span></div>
</article>

<article class="doc-entry" id="v-header-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-FrameHeader" title="net/http/v2/frame.FrameHeader">FrameHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-FrameHeader" title="net/http/v2/frame.FrameHeader">FrameHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-header-eq" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L419" title="View source at line 419">Source</a></span></div>
</article>

<article class="doc-entry" id="v-header-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-header-len" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L122" title="View source at line 122">Source</a></span></div>
</article>

<article class="doc-entry" id="v-header-make">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-make</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-FrameHeader" title="net/http/v2/frame.FrameHeader">FrameHeader</a></code><span class="doc-sig-links"><a href="#v-header-make" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L408" title="View source at line 408">Source</a></span></div>
</article>

<article class="doc-entry" id="v-header-pack-u128">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-pack-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-FrameHeader" title="net/http/v2/frame.FrameHeader">FrameHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-header-pack-u128" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L574" title="View source at line 574">Source</a></span></div>
<div class="doc-body">

Pack an `H2FrameHeader` into the low 72 bits of a little-endian `U128`
matching the exact 9-byte RFC 9113 §4.1 big-endian wire representation
(24-bit length, 8-bit type, 8-bit flags, 31-bit stream ID with R=0).

</div>
</article>

<article class="doc-entry" id="v-header-unpack-u128">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-unpack-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/frame/#t-FrameHeader" title="net/http/v2/frame.FrameHeader">FrameHeader</a></code><span class="doc-sig-links"><a href="#v-header-unpack-u128" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L595" title="View source at line 595">Source</a></span></div>
<div class="doc-body">

Unpack the low 72 bits of a little-endian `U128` holding a 9-byte
RFC 9113 §4.1 wire frame header into `H2FrameHeader` (clearing reserved bit R).

</div>
</article>

<article class="doc-entry" id="v-max-allowed-frame-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-allowed-frame-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-max-allowed-frame-size" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L137" title="View source at line 137">Source</a></span></div>
</article>

<article class="doc-entry" id="v-max-window-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-window-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-max-window-size" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L147" title="View source at line 147">Source</a></span></div>
</article>

<article class="doc-entry" id="v-preface-match-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">preface-match-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-preface-match-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L547" title="View source at line 547">Source</a></span></div>
<div class="doc-body">

Validate the 24-byte HTTP/2 client connection preface at `[src + off, src + end)`.
Returns `h2-preface-need-more` if `< 24` bytes available, `h2-preface-ok`
on exact match, or `h2-preface-mismatch` on invalid bytes.

</div>
</article>

<article class="doc-entry" id="v-preface-mismatch">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">preface-mismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-preface-mismatch" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L368" title="View source at line 368">Source</a></span></div>
</article>

<article class="doc-entry" id="v-preface-need-more">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">preface-need-more</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-preface-need-more" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L358" title="View source at line 358">Source</a></span></div>
<div class="doc-body">

Preface match status codes

</div>
</article>

<article class="doc-entry" id="v-preface-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">preface-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-preface-ok" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L363" title="View source at line 363">Source</a></span></div>
</article>

<article class="doc-entry" id="v-preface-write-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">preface-write-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-preface-write-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L532" title="View source at line 532">Source</a></span></div>
<div class="doc-body">

Write the 24-byte RFC 9113 §3.4 client connection preface into
`[dst + pos, dst + cap)`. Returns `pos + 24`, or `0` on insufficient space.

</div>
</article>

<article class="doc-entry" id="v-read-be16">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-be16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-read-be16" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L450" title="View source at line 450">Source</a></span></div>
</article>

<article class="doc-entry" id="v-read-be24">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-be24</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-read-be24" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L460" title="View source at line 460">Source</a></span></div>
</article>

<article class="doc-entry" id="v-read-be32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-be32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-read-be32" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L472" title="View source at line 472">Source</a></span></div>
</article>

<article class="doc-entry" id="v-setting-enable-connect-protocol">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">setting-enable-connect-protocol</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-setting-enable-connect-protocol" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L352" title="View source at line 352">Source</a></span></div>
</article>

<article class="doc-entry" id="v-setting-enable-push">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">setting-enable-push</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-setting-enable-push" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L327" title="View source at line 327">Source</a></span></div>
</article>

<article class="doc-entry" id="v-setting-header-table-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">setting-header-table-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-setting-header-table-size" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L322" title="View source at line 322">Source</a></span></div>
<div class="doc-body">

SETTINGS parameter identifiers (RFC 9113 §6.5.2 & RFC 8441)

</div>
</article>

<article class="doc-entry" id="v-setting-initial-window-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">setting-initial-window-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-setting-initial-window-size" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L337" title="View source at line 337">Source</a></span></div>
</article>

<article class="doc-entry" id="v-setting-max-concurrent-streams">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">setting-max-concurrent-streams</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-setting-max-concurrent-streams" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L332" title="View source at line 332">Source</a></span></div>
</article>

<article class="doc-entry" id="v-setting-max-frame-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">setting-max-frame-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-setting-max-frame-size" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L342" title="View source at line 342">Source</a></span></div>
</article>

<article class="doc-entry" id="v-setting-max-header-list-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">setting-max-header-list-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-setting-max-header-list-size" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L347" title="View source at line 347">Source</a></span></div>
</article>

<article class="doc-entry" id="v-stream-id-mask">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-id-mask</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-stream-id-mask" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L157" title="View source at line 157">Source</a></span></div>
</article>

<article class="doc-entry" id="v-write-be16">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-be16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-write-be16" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L488" title="View source at line 488">Source</a></span></div>
</article>

<article class="doc-entry" id="v-write-be24">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-be24</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-write-be24" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L495" title="View source at line 495">Source</a></span></div>
</article>

<article class="doc-entry" id="v-write-be32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-be32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-write-be32" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L503" title="View source at line 503">Source</a></span></div>
</article>

<article class="doc-entry" id="v-write-goaway-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-goaway-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-write-goaway-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L831" title="View source at line 831">Source</a></span></div>
<div class="doc-body">

Write a 17-byte `GOAWAY` frame (stream 0, 31-bit `last-stream-id`, 32-bit `error-code`).
Returns `pos + 17`, or `0` on insufficient capacity.

</div>
</article>

<article class="doc-entry" id="v-write-ping-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-ping-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-write-ping-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L816" title="View source at line 816">Source</a></span></div>
<div class="doc-body">

Write a 17-byte `PING` frame (stream 0, 8-byte opaque payload copied from `opaque-addr`).
Returns `pos + 17`, or `0` on insufficient capacity.

</div>
</article>

<article class="doc-entry" id="v-write-rst-stream-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-rst-stream-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-write-rst-stream-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L847" title="View source at line 847">Source</a></span></div>
<div class="doc-body">

Write a 13-byte `RST_STREAM` frame (`sid`, 32-bit `error-code`).
Returns `pos + 13`, or `0` on insufficient capacity.

</div>
</article>

<article class="doc-entry" id="v-write-settings-ack-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-settings-ack-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-write-settings-ack-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L796" title="View source at line 796">Source</a></span></div>
<div class="doc-body">

Write a 9-byte `SETTINGS` ACK frame (stream 0, flags=ACK, length=0).
Returns `pos + 9`, or `0` on insufficient capacity.

</div>
</article>

<article class="doc-entry" id="v-write-settings-entry-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-settings-entry-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-write-settings-entry-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L804" title="View source at line 804">Source</a></span></div>
<div class="doc-body">

Write one 6-byte `(setting-id :: U16, value :: U32)` SETTINGS payload entry.
Returns `pos + 6`, or `0` on insufficient capacity.

</div>
</article>

<article class="doc-entry" id="v-write-window-update-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-window-update-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-write-window-update-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/frame/source/#L861" title="View source at line 861">Source</a></span></div>
<div class="doc-body">

Write a 13-byte `WINDOW_UPDATE` frame (`sid`, 31-bit `increment`).
Returns `pos + 13`, or `0` on insufficient capacity or zero increment.

</div>
</article>
