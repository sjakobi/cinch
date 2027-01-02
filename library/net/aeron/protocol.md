# net/aeron/protocol

Zero-allocation (`#[no-alloc]`) Aeron-inspired binary wire framing over raw DMA buffers (`net/aeron/protocol`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/aeron/protocol</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/aeron/protocol/source/">View source</a><a href="/packages/search/?q=%2Bnet/aeron/protocol">Search module</a><a href="/reference-sources/net/aeron/protocol.cinch" download="protocol.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [engine/simd/crc32c](../../engine/simd/crc32c.md), [prim/atomic](../../prim/atomic.md), [prim/simd-ext](../../prim/simd-ext.md).

<details class="doc-notes"><summary>Module notes</summary>

Zero-allocation (`#[no-alloc]`) Aeron-inspired binary wire framing over
raw DMA buffers (`Net.Aeron.Protocol`).

Every wire header uses exact `#[repr(C, value)]` POD layout with natural
4-byte alignment (zero implicit compiler padding) so encoding, decoding,
validation, and LRAT-verified Castagnoli CRC32C checks run with zero heap
allocation and zero reference-counting traffic:
  * `AeronDataHeader`   (32 bytes): `DATA` (`0x01`) & `PAD` (`0x00`) frames
    with `BEGIN` (`0x80`), `END` (`0x40`), `EOS` (`0x20`), and `CRC` (`0x10`)
    flags plus `reserved-crc32c`.
  * `AeronStatusHeader` (36 bytes): `SM` (`0x03`) receiver flow-control
    Status Messages carrying `consumption-term-id`, `consumption-term-offset`,
    `receiver-window-length`, `receiver-id`, `session-id`, and `stream-id`.
  * `AeronNakHeader`    (28 bytes): `NAK` (`0x02`) Negative Acknowledgments
    requesting retransmission of an exact `(term-id, term-offset, length)`
    byte range from the publisher's 3-partition term buffer.
  * `AeronSetupHeader`  (32 bytes): `SETUP` (`0x05`) session announcement
    carrying `initial-term-id`, `active-term-id`, `term-length`, and `mtu`.

</details>

<details class="doc-synopsis"><summary>Synopsis (63 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-DataHeader">DataHeader</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DataHeader</strong></code></li><li><a class="syn-name" href="#t-NakHeader">NakHeader</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">NakHeader</strong></code></li><li><a class="syn-name" href="#t-SetupHeader">SetupHeader</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SetupHeader</strong></code></li><li><a class="syn-name" href="#t-StatusHeader">StatusHeader</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StatusHeader</strong></code></li><li><a class="syn-name" href="#v-align32">align32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">align32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-align32-i32">align32-i32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">align32-i32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-compute-position">compute-position</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compute-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-copy-dma">copy-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">copy-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-data-compute-crc">data-compute-crc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">data-compute-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-DataHeader" title="net/aeron/protocol.DataHeader">DataHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-data-header-len">data-header-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">data-header-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-data-header-make">data-header-make</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">data-header-make</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-DataHeader" title="net/aeron/protocol.DataHeader">DataHeader</a></code></li><li><a class="syn-name" href="#v-data-verify-crc">data-verify-crc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">data-verify-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-data-verify-crc-strict">data-verify-crc-strict</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">data-verify-crc-strict</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-decode-data-header">decode-data-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-data-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-DataHeader" title="net/aeron/protocol.DataHeader">DataHeader</a></code></li><li><a class="syn-name" href="#v-decode-nak">decode-nak</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-nak</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-NakHeader" title="net/aeron/protocol.NakHeader">NakHeader</a></code></li><li><a class="syn-name" href="#v-decode-setup">decode-setup</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-setup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-SetupHeader" title="net/aeron/protocol.SetupHeader">SetupHeader</a></code></li><li><a class="syn-name" href="#v-decode-sm">decode-sm</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-sm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-StatusHeader" title="net/aeron/protocol.StatusHeader">StatusHeader</a></code></li><li><a class="syn-name" href="#v-encode-data-frame">encode-data-frame</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-data-frame</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-DataHeader" title="net/aeron/protocol.DataHeader">DataHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-encode-data-header">encode-data-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-data-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-DataHeader" title="net/aeron/protocol.DataHeader">DataHeader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-encode-nak">encode-nak</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-nak</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-NakHeader" title="net/aeron/protocol.NakHeader">NakHeader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-encode-setup">encode-setup</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-setup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-SetupHeader" title="net/aeron/protocol.SetupHeader">SetupHeader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-encode-sm">encode-sm</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-sm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-StatusHeader" title="net/aeron/protocol.StatusHeader">StatusHeader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-flag-begin">flag-begin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flag-begin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-flag-crc">flag-crc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flag-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-flag-end">flag-end</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flag-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-flag-eos">flag-eos</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flag-eos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-flag-unfragmented">flag-unfragmented</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flag-unfragmented</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-frame-alignment">frame-alignment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-alignment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-frame-type-data">frame-type-data</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-type-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-frame-type-err">frame-type-err</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-type-err</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-frame-type-invalid">frame-type-invalid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-type-invalid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-frame-type-nak">frame-type-nak</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-type-nak</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-frame-type-pad">frame-type-pad</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-type-pad</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-frame-type-setup">frame-type-setup</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-type-setup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-frame-type-sm">frame-type-sm</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-type-sm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-is-power-of-two-u32">is-power-of-two-u32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-power-of-two-u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-nak-header-len">nak-header-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">nak-header-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-nak-header-make">nak-header-make</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">nak-header-make</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-NakHeader" title="net/aeron/protocol.NakHeader">NakHeader</a></code></li><li><a class="syn-name" href="#v-pad-header-make">pad-header-make</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pad-header-make</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-DataHeader" title="net/aeron/protocol.DataHeader">DataHeader</a></code></li><li><a class="syn-name" href="#v-partition-index">partition-index</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">partition-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-peek-frame-length">peek-frame-length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">peek-frame-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-peek-frame-type">peek-frame-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">peek-frame-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-position-bits-to-shift">position-bits-to-shift</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">position-bits-to-shift</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-setup-header-len">setup-header-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">setup-header-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-setup-header-make">setup-header-make</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">setup-header-make</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-SetupHeader" title="net/aeron/protocol.SetupHeader">SetupHeader</a></code></li><li><a class="syn-name" href="#v-sm-header-len">sm-header-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sm-header-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sm-header-make">sm-header-make</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sm-header-make</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-StatusHeader" title="net/aeron/protocol.StatusHeader">StatusHeader</a></code></li><li><a class="syn-name" href="#v-sm-receiver-id">sm-receiver-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sm-receiver-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-StatusHeader" title="net/aeron/protocol.StatusHeader">StatusHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-status-bad-align">status-bad-align</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-bad-align</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-status-bad-crc">status-bad-crc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-bad-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-status-bad-length">status-bad-length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-bad-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-status-bad-type">status-bad-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-bad-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-status-bad-version">status-bad-version</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-bad-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-status-ok">status-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-status-truncated">status-truncated</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-truncated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-term-id-from-position">term-id-from-position</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">term-id-from-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-term-offset-from-position">term-offset-from-position</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">term-offset-from-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-validate-data-frame">validate-data-frame</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">validate-data-frame</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-validate-nak">validate-nak</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">validate-nak</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-validate-setup">validate-setup</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">validate-setup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-validate-sm">validate-sm</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">validate-sm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-version">version</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-zero-dma">zero-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">zero-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-DataHeader">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DataHeader</strong></code><span class="doc-sig-links"><a href="#t-DataHeader" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L275" title="View source at line 275">Source</a></span></div>
<div class="doc-body">

Exact 32-byte `#[repr(C, value)]` Aeron `DATA` / `PAD` frame header.

Wire layout (little-endian, 32 bytes, natural 4-byte alignment):
  * `+0 ` : `data-frame-length`    (`I32`: `32 + payload_len`, or `0` for heartbeat)
  * `+4 ` : `data-version`         (`U8`: `0`)
  * `+5 ` : `data-flags`           (`U8`: `BEGIN=0x80`, `END=0x40`, `EOS=0x20`, `CRC=0x10`)
  * `+6 ` : `data-frame-type`      (`U16`: `0x01` DATA, `0x00` PAD)
  * `+8 ` : `data-term-offset`     (`U32`: 32-byte aligned offset inside term)
  * `+12` : `data-session-id`      (`I32`)
  * `+16` : `data-stream-id`       (`I32`)
  * `+20` : `data-term-id`         (`I32`)
  * `+24` : `data-reserved-crc32c` (`U32`: optional Castagnoli CRC32C)
  * `+28` : `data-padding`         (`U32`: reserved zero padding)

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-DataHeader"><code><strong class="tok-constructor">DataHeader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-DataHeader" title="net/aeron/protocol.DataHeader">DataHeader</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">data-frame-length</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Unaligned frame length in bytes (32 + payloadlen, or 0 for heartbeat).</div></li><li><code><span class="tok-variable">data-version</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">Wire protocol version (0).</div></li><li><code><span class="tok-variable">data-flags</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">Frame flags (BEGIN=0x80, END=0x40, EOS=0x20, CRC=0x10).</div></li><li><code><span class="tok-variable">data-frame-type</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><div class="doc-child-prose">Frame type (0x01 = DATA, 0x00 = PAD).</div></li><li><code><span class="tok-variable">data-term-offset</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">32-byte aligned byte offset inside the term buffer.</div></li><li><code><span class="tok-variable">data-session-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Logical Aeron session identifier.</div></li><li><code><span class="tok-variable">data-stream-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Logical Aeron stream identifier.</div></li><li><code><span class="tok-variable">data-term-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Active term identifier containing this frame.</div></li><li><code><span class="tok-variable">data-reserved-crc32c</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Optional Castagnoli CRC32C over header metadata and payload bytes.</div></li><li><code><span class="tok-variable">data-padding</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Reserved 32-bit padding word completing the 32-byte header.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-NakHeader">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">NakHeader</strong></code><span class="doc-sig-links"><a href="#t-NakHeader" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L349" title="View source at line 349">Source</a></span></div>
<div class="doc-body">

Exact 28-byte `#[repr(C, value)]` Aeron `NAK` (Negative Acknowledgment) header.

Wire layout (little-endian, 28 bytes, natural 4-byte alignment):
  * `+0 ` : `nak-frame-length` (`I32`: `28`)
  * `+4 ` : `nak-version`      (`U8`: `0`)
  * `+5 ` : `nak-flags`        (`U8`)
  * `+6 ` : `nak-frame-type`   (`U16`: `0x02`)
  * `+8 ` : `nak-session-id`   (`I32`)
  * `+12` : `nak-stream-id`    (`I32`)
  * `+16` : `nak-term-id`      (`I32`)
  * `+20` : `nak-term-offset`  (`U32`)
  * `+24` : `nak-length`       (`U32`)

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-NakHeader"><code><strong class="tok-constructor">NakHeader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-NakHeader" title="net/aeron/protocol.NakHeader">NakHeader</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">nak-frame-length</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Wire frame length (28 bytes).</div></li><li><code><span class="tok-variable">nak-version</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">Wire protocol version (0).</div></li><li><code><span class="tok-variable">nak-flags</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">NAK frame flags.</div></li><li><code><span class="tok-variable">nak-frame-type</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><div class="doc-child-prose">Frame type (0x02 = NAK).</div></li><li><code><span class="tok-variable">nak-session-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Logical Aeron session identifier.</div></li><li><code><span class="tok-variable">nak-stream-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Logical Aeron stream identifier.</div></li><li><code><span class="tok-variable">nak-term-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Term identifier containing the missing gap.</div></li><li><code><span class="tok-variable">nak-term-offset</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">32-byte aligned start offset of the missing gap within nak-term-id.</div></li><li><code><span class="tok-variable">nak-length</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Missing byte range length requested for retransmission.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SetupHeader">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SetupHeader</strong></code><span class="doc-sig-links"><a href="#t-SetupHeader" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L383" title="View source at line 383">Source</a></span></div>
<div class="doc-body">

Exact 32-byte `#[repr(C, value)]` Aeron `SETUP` session announcement header.

Wire layout (little-endian, 32 bytes, natural 4-byte alignment):
  * `+0 ` : `setup-frame-length`    (`I32`: `32`)
  * `+4 ` : `setup-version`         (`U8`: `0`)
  * `+5 ` : `setup-flags`           (`U8`)
  * `+6 ` : `setup-frame-type`      (`U16`: `0x05`)
  * `+8 ` : `setup-session-id`      (`I32`)
  * `+12` : `setup-stream-id`       (`I32`)
  * `+16` : `setup-initial-term-id` (`I32`)
  * `+20` : `setup-active-term-id`  (`I32`)
  * `+24` : `setup-term-length`     (`U32`)
  * `+28` : `setup-mtu`             (`U32`)

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SetupHeader"><code><strong class="tok-constructor">SetupHeader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-SetupHeader" title="net/aeron/protocol.SetupHeader">SetupHeader</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">setup-frame-length</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Wire frame length (32 bytes).</div></li><li><code><span class="tok-variable">setup-version</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">Wire protocol version (0).</div></li><li><code><span class="tok-variable">setup-flags</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">Setup frame flags.</div></li><li><code><span class="tok-variable">setup-frame-type</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><div class="doc-child-prose">Frame type (0x05 = SETUP).</div></li><li><code><span class="tok-variable">setup-session-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Logical Aeron session identifier.</div></li><li><code><span class="tok-variable">setup-stream-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Logical Aeron stream identifier.</div></li><li><code><span class="tok-variable">setup-initial-term-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Initial term identifier of the publication.</div></li><li><code><span class="tok-variable">setup-active-term-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Currently active term identifier of the publication.</div></li><li><code><span class="tok-variable">setup-term-length</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Power-of-two term buffer length in bytes.</div></li><li><code><span class="tok-variable">setup-mtu</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Maximum transmission unit (including 32B DATA header) in bytes.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-StatusHeader">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StatusHeader</strong></code><span class="doc-sig-links"><a href="#t-StatusHeader" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L312" title="View source at line 312">Source</a></span></div>
<div class="doc-body">

Exact 36-byte `#[repr(C, value)]` Aeron `SM` (Status Message) header.

Wire layout (little-endian, 36 bytes, natural 4-byte alignment):
  * `+0 ` : `sm-frame-length`            (`I32`: `36`)
  * `+4 ` : `sm-version`                 (`U8`: `0`)
  * `+5 ` : `sm-flags`                   (`U8`)
  * `+6 ` : `sm-frame-type`              (`U16`: `0x03`)
  * `+8 ` : `sm-session-id`              (`I32`)
  * `+12` : `sm-stream-id`               (`I32`)
  * `+16` : `sm-consumption-term-id`     (`I32`)
  * `+20` : `sm-consumption-term-offset` (`U32`)
  * `+24` : `sm-receiver-window-length`  (`U32`)
  * `+28` : `sm-receiver-id-lo`          (`U32`: low 32 bits of 64-bit `receiver_id`)
  * `+32` : `sm-receiver-id-hi`          (`U32`: high 32 bits of 64-bit `receiver_id`)

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-StatusHeader"><code><strong class="tok-constructor">StatusHeader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-StatusHeader" title="net/aeron/protocol.StatusHeader">StatusHeader</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">sm-frame-length</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Wire frame length (36 bytes).</div></li><li><code><span class="tok-variable">sm-version</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">Wire protocol version (0).</div></li><li><code><span class="tok-variable">sm-flags</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">Status message flags.</div></li><li><code><span class="tok-variable">sm-frame-type</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><div class="doc-child-prose">Frame type (0x03 = SM).</div></li><li><code><span class="tok-variable">sm-session-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Logical Aeron session identifier.</div></li><li><code><span class="tok-variable">sm-stream-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Logical Aeron stream identifier.</div></li><li><code><span class="tok-variable">sm-consumption-term-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Highest term ID contiguously consumed by the receiver.</div></li><li><code><span class="tok-variable">sm-consumption-term-offset</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Byte offset within sm-consumption-term-id consumed by the receiver.</div></li><li><code><span class="tok-variable">sm-receiver-window-length</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Advertised flow-control receiver window length in bytes.</div></li><li><code><span class="tok-variable">sm-receiver-id-lo</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Low 32 bits of the 64-bit receiver identifier.</div></li><li><code><span class="tok-variable">sm-receiver-id-hi</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">High 32 bits of the 64-bit receiver identifier.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-align32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">align32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-align32" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L486" title="View source at line 486">Source</a></span></div>
<div class="doc-body">

Round an unsigned 32-bit byte length up to a 32-byte Aeron frame boundary.

</div>
</article>

<article class="doc-entry" id="v-align32-i32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">align32-i32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-align32-i32" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L502" title="View source at line 502">Source</a></span></div>
<div class="doc-body">

Round a signed 32-bit frame length up to a 32-byte Aeron frame boundary (`<= 0 -> 0`).

</div>
</article>

<article class="doc-entry" id="v-compute-position">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compute-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-compute-position" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L541" title="View source at line 541">Source</a></span></div>
<div class="doc-body">

Compute the monotonic 64-bit stream position for `(term-id, term-offset)`.

</div>
</article>

<article class="doc-entry" id="v-copy-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">copy-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-copy-dma" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L612" title="View source at line 612">Source</a></span></div>
<div class="doc-body">

Copy `len` raw DMA bytes from `src` to `dst` using 8-byte + 1-byte transfers (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-data-compute-crc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">data-compute-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-DataHeader" title="net/aeron/protocol.DataHeader">DataHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-data-compute-crc" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L648" title="View source at line 648">Source</a></span></div>
<div class="doc-body">

Compute the finalized Castagnoli CRC32C over `hdr`'s authenticated wire
metadata (`frame-length`, `version`, `flags`, `frame-type`, `term-offset`,
`session-id`, `stream-id`, `term-id`, `padding`) and `payload-len` raw DMA
payload bytes at `payload-addr` using LRAT-verified `Engine.Simd.Crc32c`.

</div>
</article>

<article class="doc-entry" id="v-data-header-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">data-header-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-data-header-len" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L122" title="View source at line 122">Source</a></span></div>
<div class="doc-body">

Fixed wire length of `AeronDataHeader` (`32` bytes).

</div>
</article>

<article class="doc-entry" id="v-data-header-make">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">data-header-make</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-DataHeader" title="net/aeron/protocol.DataHeader">DataHeader</a></code><span class="doc-sig-links"><a href="#v-data-header-make" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L427" title="View source at line 427">Source</a></span></div>
<div class="doc-body">

Construct a `DATA` frame header for `payload-len` bytes.

</div>
</article>

<article class="doc-entry" id="v-data-verify-crc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">data-verify-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-data-verify-crc" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L665" title="View source at line 665">Source</a></span></div>
<div class="doc-body">

Verify the Castagnoli CRC32C of an encoded `DATA` frame at `frame-addr`
(`frame-buf-len` available bytes) whenever `aeron-flag-crc` (`0x10`) is set.
Returns `True` if the checksum matches (or if `aeron-flag-crc` is clear and
bounds are valid), and `False` on truncation or tamper.

</div>
</article>

<article class="doc-entry" id="v-data-verify-crc-strict">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">data-verify-crc-strict</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-data-verify-crc-strict" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L683" title="View source at line 683">Source</a></span></div>
<div class="doc-body">

Strictly verify the Castagnoli CRC32C of an encoded `DATA` frame at
`frame-addr`, requiring `aeron-flag-crc` to be set and the checksum to match.

</div>
</article>

<article class="doc-entry" id="v-decode-data-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-data-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-DataHeader" title="net/aeron/protocol.DataHeader">DataHeader</a></code><span class="doc-sig-links"><a href="#v-decode-data-header" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L739" title="View source at line 739">Source</a></span></div>
<div class="doc-body">

Decode a 32-byte `AeronDataHeader` directly from DMA address `src`.

</div>
</article>

<article class="doc-entry" id="v-decode-nak">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-nak</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-NakHeader" title="net/aeron/protocol.NakHeader">NakHeader</a></code><span class="doc-sig-links"><a href="#v-decode-nak" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L876" title="View source at line 876">Source</a></span></div>
<div class="doc-body">

Decode a 28-byte `NAK` header from DMA address `src`.

</div>
</article>

<article class="doc-entry" id="v-decode-setup">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-setup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-SetupHeader" title="net/aeron/protocol.SetupHeader">SetupHeader</a></code><span class="doc-sig-links"><a href="#v-decode-setup" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L924" title="View source at line 924">Source</a></span></div>
<div class="doc-body">

Decode a 32-byte `SETUP` header from DMA address `src`.

</div>
</article>

<article class="doc-entry" id="v-decode-sm">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-sm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-StatusHeader" title="net/aeron/protocol.StatusHeader">StatusHeader</a></code><span class="doc-sig-links"><a href="#v-decode-sm" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L828" title="View source at line 828">Source</a></span></div>
<div class="doc-body">

Decode a 36-byte `SM` Status Message header from DMA address `src`.

</div>
</article>

<article class="doc-entry" id="v-encode-data-frame">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-data-frame</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-DataHeader" title="net/aeron/protocol.DataHeader">DataHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-encode-data-frame" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L760" title="View source at line 760">Source</a></span></div>
<div class="doc-body">

Encode a complete `DATA` frame (32B header + `payload-len` bytes from
`payload-addr`) into `dst` (capacity `dst-cap`). When `with-crc` is `True`,
sets `aeron-flag-crc` and computes LRAT-verified Castagnoli CRC32C into
`data-reserved-crc32c`. Returns wire length (`32 + payload-len`) or `0`
if `dst-cap` is insufficient.

</div>
</article>

<article class="doc-entry" id="v-encode-data-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-data-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-DataHeader" title="net/aeron/protocol.DataHeader">DataHeader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-encode-data-header" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L725" title="View source at line 725">Source</a></span></div>
<div class="doc-body">

Encode a 32-byte `AeronDataHeader` directly into DMA address `dst`.

</div>
</article>

<article class="doc-entry" id="v-encode-nak">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-nak</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-NakHeader" title="net/aeron/protocol.NakHeader">NakHeader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-encode-nak" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L860" title="View source at line 860">Source</a></span></div>
<div class="doc-body">

Encode a 28-byte `NAK` frame into `dst` (`dst-cap` bytes).
Returns `28` on success or `0` if `dst-cap < 28`.

</div>
</article>

<article class="doc-entry" id="v-encode-setup">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-setup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-SetupHeader" title="net/aeron/protocol.SetupHeader">SetupHeader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-encode-setup" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L907" title="View source at line 907">Source</a></span></div>
<div class="doc-body">

Encode a 32-byte `SETUP` frame into `dst` (`dst-cap` bytes).
Returns `32` on success or `0` if `dst-cap < 32`.

</div>
</article>

<article class="doc-entry" id="v-encode-sm">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-sm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-StatusHeader" title="net/aeron/protocol.StatusHeader">StatusHeader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-encode-sm" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L810" title="View source at line 810">Source</a></span></div>
<div class="doc-body">

Encode a 36-byte `SM` Status Message frame into `dst` (`dst-cap` bytes).
Returns `36` on success or `0` if `dst-cap < 36`.

</div>
</article>

<article class="doc-entry" id="v-flag-begin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flag-begin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-flag-begin" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L188" title="View source at line 188">Source</a></span></div>
<div class="doc-body">

Fragment flag marking the beginning fragment of a message (`0x80`).

</div>
</article>

<article class="doc-entry" id="v-flag-crc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flag-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-flag-crc" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L212" title="View source at line 212">Source</a></span></div>
<div class="doc-body">

Integrity flag indicating `data-reserved-crc32c` carries a valid Castagnoli CRC32C (`0x10`).

</div>
</article>

<article class="doc-entry" id="v-flag-end">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flag-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-flag-end" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L194" title="View source at line 194">Source</a></span></div>
<div class="doc-body">

Fragment flag marking the final fragment of a message (`0x40`).

</div>
</article>

<article class="doc-entry" id="v-flag-eos">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flag-eos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-flag-eos" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L206" title="View source at line 206">Source</a></span></div>
<div class="doc-body">

End-of-stream flag (`0x20`).

</div>
</article>

<article class="doc-entry" id="v-flag-unfragmented">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flag-unfragmented</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-flag-unfragmented" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L200" title="View source at line 200">Source</a></span></div>
<div class="doc-body">

Combined `BEGIN | END` flag for a complete unfragmented message (`0xC0`).

</div>
</article>

<article class="doc-entry" id="v-frame-alignment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-alignment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-frame-alignment" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L116" title="View source at line 116">Source</a></span></div>
<div class="doc-body">

Mandatory term-buffer frame alignment in bytes (`32`).

</div>
</article>

<article class="doc-entry" id="v-frame-type-data">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-type-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-frame-type-data" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L152" title="View source at line 152">Source</a></span></div>
<div class="doc-body">

Wire frame type for `DATA` frames (`0x01`).

</div>
</article>

<article class="doc-entry" id="v-frame-type-err">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-type-err</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-frame-type-err" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L170" title="View source at line 170">Source</a></span></div>
<div class="doc-body">

Wire frame type for `ERR` frames (`0x04`).

</div>
</article>

<article class="doc-entry" id="v-frame-type-invalid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-type-invalid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-frame-type-invalid" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L182" title="View source at line 182">Source</a></span></div>
<div class="doc-body">

Sentinel frame type returned when peeking a truncated buffer (`0xFFFF`).

</div>
</article>

<article class="doc-entry" id="v-frame-type-nak">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-type-nak</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-frame-type-nak" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L158" title="View source at line 158">Source</a></span></div>
<div class="doc-body">

Wire frame type for `NAK` retransmission requests (`0x02`).

</div>
</article>

<article class="doc-entry" id="v-frame-type-pad">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-type-pad</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-frame-type-pad" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L146" title="View source at line 146">Source</a></span></div>
<div class="doc-body">

Wire frame type for term-end padding (`0x00`).

</div>
</article>

<article class="doc-entry" id="v-frame-type-setup">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-type-setup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-frame-type-setup" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L176" title="View source at line 176">Source</a></span></div>
<div class="doc-body">

Wire frame type for `SETUP` session announcements (`0x05`).

</div>
</article>

<article class="doc-entry" id="v-frame-type-sm">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-type-sm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-frame-type-sm" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L164" title="View source at line 164">Source</a></span></div>
<div class="doc-body">

Wire frame type for `SM` flow-control status messages (`0x03`).

</div>
</article>

<article class="doc-entry" id="v-is-power-of-two-u32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-power-of-two-u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-power-of-two-u32" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L510" title="View source at line 510">Source</a></span></div>
<div class="doc-body">

Return `True` iff `n` is a non-zero power of two.

</div>
</article>

<article class="doc-entry" id="v-nak-header-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">nak-header-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-nak-header-len" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L134" title="View source at line 134">Source</a></span></div>
<div class="doc-body">

Fixed wire length of `AeronNakHeader` (`28` bytes).

</div>
</article>

<article class="doc-entry" id="v-nak-header-make">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">nak-header-make</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-NakHeader" title="net/aeron/protocol.NakHeader">NakHeader</a></code><span class="doc-sig-links"><a href="#v-nak-header-make" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L468" title="View source at line 468">Source</a></span></div>
<div class="doc-body">

Construct a 28-byte `NAK` header requesting retransmission of `[term-off .. term-off + len)`.

</div>
</article>

<article class="doc-entry" id="v-pad-header-make">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pad-header-make</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-DataHeader" title="net/aeron/protocol.DataHeader">DataHeader</a></code><span class="doc-sig-links"><a href="#v-pad-header-make" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L435" title="View source at line 435">Source</a></span></div>
<div class="doc-body">

Construct a term-end `PAD` frame header spanning `pad-len` bytes (`>= 32`).

</div>
</article>

<article class="doc-entry" id="v-partition-index">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">partition-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-partition-index" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L533" title="View source at line 533">Source</a></span></div>
<div class="doc-body">

Map `term-id` relative to `initial-term-id` into one of the 3 ring partitions (`0`, `1`, `2`).

</div>
</article>

<article class="doc-entry" id="v-peek-frame-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">peek-frame-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-peek-frame-length" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L717" title="View source at line 717">Source</a></span></div>
<div class="doc-body">

Peek the signed 32-bit `frame-length` field from an incoming datagram at
`addr` (`len` bytes). Returns `-1` if `len < 4`.

</div>
</article>

<article class="doc-entry" id="v-peek-frame-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">peek-frame-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-peek-frame-type" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L706" title="View source at line 706">Source</a></span></div>
<div class="doc-body">

Peek the 16-bit Aeron frame type from an incoming datagram at `addr`
(`len` bytes). Returns `aeron-frame-type-invalid` (`0xFFFF`) if `len < 8`.

</div>
</article>

<article class="doc-entry" id="v-position-bits-to-shift">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">position-bits-to-shift</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-position-bits-to-shift" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L525" title="View source at line 525">Source</a></span></div>
<div class="doc-body">

Return `log2(term-length)` for a power-of-two `term-length` (e.g. `65536 -> 16`).

</div>
</article>

<article class="doc-entry" id="v-setup-header-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">setup-header-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-setup-header-len" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L140" title="View source at line 140">Source</a></span></div>
<div class="doc-body">

Fixed wire length of `AeronSetupHeader` (`32` bytes).

</div>
</article>

<article class="doc-entry" id="v-setup-header-make">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">setup-header-make</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-SetupHeader" title="net/aeron/protocol.SetupHeader">SetupHeader</a></code><span class="doc-sig-links"><a href="#v-setup-header-make" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L475" title="View source at line 475">Source</a></span></div>
<div class="doc-body">

Construct a 32-byte `SETUP` session announcement header.

</div>
</article>

<article class="doc-entry" id="v-sm-header-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sm-header-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sm-header-len" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L128" title="View source at line 128">Source</a></span></div>
<div class="doc-body">

Fixed wire length of `AeronStatusHeader` (`36` bytes).

</div>
</article>

<article class="doc-entry" id="v-sm-header-make">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sm-header-make</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-StatusHeader" title="net/aeron/protocol.StatusHeader">StatusHeader</a></code><span class="doc-sig-links"><a href="#v-sm-header-make" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L442" title="View source at line 442">Source</a></span></div>
<div class="doc-body">

Construct a 36-byte `SM` flow-control status header from a 64-bit `receiver-id`.

</div>
</article>

<article class="doc-entry" id="v-sm-receiver-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sm-receiver-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/protocol/#t-StatusHeader" title="net/aeron/protocol.StatusHeader">StatusHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-sm-receiver-id" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L452" title="View source at line 452">Source</a></span></div>
<div class="doc-body">

Reconstruct the 64-bit `receiver-id` from an `AeronStatusHeader`.

</div>
</article>

<article class="doc-entry" id="v-status-bad-align">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-bad-align</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-status-bad-align" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L254" title="View source at line 254">Source</a></span></div>
<div class="doc-body">

Validation status: `term-offset` is not 32-byte aligned (`6`).

</div>
</article>

<article class="doc-entry" id="v-status-bad-crc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-bad-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-status-bad-crc" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L248" title="View source at line 248">Source</a></span></div>
<div class="doc-body">

Validation status: Castagnoli CRC32C checksum mismatch (`5`).

</div>
</article>

<article class="doc-entry" id="v-status-bad-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-bad-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-status-bad-length" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L242" title="View source at line 242">Source</a></span></div>
<div class="doc-body">

Validation status: `frame-length` field is negative or out of bounds (`4`).

</div>
</article>

<article class="doc-entry" id="v-status-bad-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-bad-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-status-bad-type" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L236" title="View source at line 236">Source</a></span></div>
<div class="doc-body">

Validation status: frame type field does not match expected frame kind (`3`).

</div>
</article>

<article class="doc-entry" id="v-status-bad-version">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-bad-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-status-bad-version" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L230" title="View source at line 230">Source</a></span></div>
<div class="doc-body">

Validation status: protocol version field does not equal `aeron-version` (`2`).

</div>
</article>

<article class="doc-entry" id="v-status-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-status-ok" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L218" title="View source at line 218">Source</a></span></div>
<div class="doc-body">

Validation status: frame is well-formed and integrity-verified (`0`).

</div>
</article>

<article class="doc-entry" id="v-status-truncated">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-truncated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-status-truncated" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L224" title="View source at line 224">Source</a></span></div>
<div class="doc-body">

Validation status: buffer length is shorter than required header or payload (`1`).

</div>
</article>

<article class="doc-entry" id="v-term-id-from-position">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">term-id-from-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-term-id-from-position" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L549" title="View source at line 549">Source</a></span></div>
<div class="doc-body">

Extract the `term-id` owning 64-bit stream `position`.

</div>
</article>

<article class="doc-entry" id="v-term-offset-from-position">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">term-offset-from-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-term-offset-from-position" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L557" title="View source at line 557">Source</a></span></div>
<div class="doc-body">

Extract the byte `term-offset` within a term of `term-length` (power-of-two) from `position`.

</div>
</article>

<article class="doc-entry" id="v-validate-data-frame">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">validate-data-frame</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-validate-data-frame" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L779" title="View source at line 779">Source</a></span></div>
<div class="doc-body">

Validate a `DATA` (or `PAD`) frame at `addr` (`buf-len` bytes).
When `require-crc` is `True`, rejects frames missing `aeron-flag-crc` or
failing CRC32C; when `False`, still verifies CRC32C whenever `aeron-flag-crc`
is set on a `DATA` frame. Returns `aeron-status-ok` (`0`) or an error code.

</div>
</article>

<article class="doc-entry" id="v-validate-nak">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">validate-nak</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-validate-nak" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L892" title="View source at line 892">Source</a></span></div>
<div class="doc-body">

Validate a 28-byte `NAK` frame at `src` (`buf-len` bytes).

</div>
</article>

<article class="doc-entry" id="v-validate-setup">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">validate-setup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-validate-setup" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L941" title="View source at line 941">Source</a></span></div>
<div class="doc-body">

Validate a 32-byte `SETUP` frame at `src` (`buf-len` bytes).

</div>
</article>

<article class="doc-entry" id="v-validate-sm">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">validate-sm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-validate-sm" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L846" title="View source at line 846">Source</a></span></div>
<div class="doc-body">

Validate a 36-byte `SM` Status Message frame at `src` (`buf-len` bytes).

</div>
</article>

<article class="doc-entry" id="v-version">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-version" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L110" title="View source at line 110">Source</a></span></div>
<div class="doc-body">

Aeron wire protocol version (`0`).

</div>
</article>

<article class="doc-entry" id="v-zero-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">zero-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-zero-dma" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/protocol/source/#L631" title="View source at line 631">Source</a></span></div>
<div class="doc-body">

Zero-fill `len` raw DMA bytes at `dst` using 8-byte + 1-byte stores (`#[no-alloc]`).

</div>
</article>
