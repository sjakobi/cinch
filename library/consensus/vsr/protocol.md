# consensus/vsr/protocol

Zero-allocation (`#[no-alloc]`) fixed-size binary wire framing, quorum arithmetic, and LRAT-verified Castagnoli CRC32C message validation for Viewstamped Replication Revisited (Liskov & Cowling 2012) (`consensus/vsr/protocol`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import consensus/vsr/protocol</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/consensus/vsr/protocol/source/">View source</a><a href="/packages/search/?q=%2Bconsensus/vsr/protocol">Search module</a><a href="/reference-sources/consensus/vsr/protocol.cinch" download="protocol.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [engine/simd/crc32c](../../engine/simd/crc32c.md), [prim/atomic](../../prim/atomic.md), [prim/simd-ext](../../prim/simd-ext.md).

<details class="doc-notes"><summary>Module notes</summary>

Zero-allocation (`#[no-alloc]`) fixed-size binary wire framing, quorum
arithmetic, and LRAT-verified Castagnoli CRC32C message validation for
Viewstamped Replication Revisited (Liskov & Cowling 2012) (`Consensus.Vsr.Protocol`).

Designed for strict JPL / TigerBeetle-style static memory determinism:
  * Exact 64-byte `#[repr(C, value)]` `VsrHeader` with natural 8-byte
    alignment and zero implicit compiler padding.
  * All 10 VSR wire message kinds (`Prepare`, `PrepareOk`, `Commit`,
    `StartViewChange`, `DoViewChange`, `StartView`, `RequestPrepare`,
    `Recovery`, `RecoveryResponse`, `Ping`) and 3 replica statuses
    (`VsrNormal`, `VsrViewChange`, `VsrRecovering`).
  * Constant-time branchless SWAR `vsr-popcount-u32`, quorum helpers
    (`vsr-quorum-size`, `vsr-primary-for-view`), and zero-allocation raw DMA
    codecs (`vsr-encode-msg-raw`, `vsr-validate-msg-raw`, `vsr-decode-msg-raw`)
    rejecting bad magic, version, kind, truncation, or CRC32C tamper.

</details>

<details class="doc-synopsis"><summary>Synopsis (49 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Header">Header</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Header</strong></code></li><li><a class="syn-name" href="#t-MsgKind">MsgKind</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MsgKind</strong></code></li><li><a class="syn-name" href="#t-Status">Status</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Status</strong></code></li><li><a class="syn-name" href="#v-compute-crc-raw">compute-crc-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compute-crc-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Header" title="consensus/vsr/protocol.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-copy-dma">copy-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">copy-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-decode-bad-crc">decode-bad-crc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-bad-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-decode-bad-kind">decode-bad-kind</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-bad-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-decode-bad-length">decode-bad-length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-bad-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-decode-bad-magic">decode-bad-magic</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-bad-magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-decode-bad-version">decode-bad-version</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-bad-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-decode-header-raw">decode-header-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-header-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Header" title="consensus/vsr/protocol.Header">Header</a></code></li><li><a class="syn-name" href="#v-decode-msg-raw">decode-msg-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-msg-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Header" title="consensus/vsr/protocol.Header">Header</a></code></li><li><a class="syn-name" href="#v-decode-ok">decode-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-decode-truncated">decode-truncated</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-truncated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-encode-header-raw">encode-header-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-header-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Header" title="consensus/vsr/protocol.Header">Header</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-encode-msg-raw">encode-msg-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-msg-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Header" title="consensus/vsr/protocol.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-f-size">f-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">f-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-header-invalid">header-invalid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-invalid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Header" title="consensus/vsr/protocol.Header">Header</a></code></li><li><a class="syn-name" href="#v-header-is-valid">header-is-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Header" title="consensus/vsr/protocol.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-header-make">header-make</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-make</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Header" title="consensus/vsr/protocol.Header">Header</a></code></li><li><a class="syn-name" href="#v-header-size">header-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-kind-commit">kind-commit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kind-commit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-kind-do-view-change">kind-do-view-change</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kind-do-view-change</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-kind-is-valid">kind-is-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kind-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-kind-ping">kind-ping</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kind-ping</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-kind-prepare">kind-prepare</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kind-prepare</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-kind-prepare-ok">kind-prepare-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kind-prepare-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-kind-recovery">kind-recovery</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kind-recovery</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-kind-recovery-response">kind-recovery-response</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kind-recovery-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-kind-request-prepare">kind-request-prepare</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kind-request-prepare</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-kind-start-view">kind-start-view</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kind-start-view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-kind-start-view-change">kind-start-view-change</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kind-start-view-change</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-max-payload-bytes">max-payload-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-payload-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-msg-kind-from-u8">msg-kind-from-u8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">msg-kind-from-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-MsgKind" title="consensus/vsr/protocol.MsgKind">MsgKind</a></code></li><li><a class="syn-name" href="#v-msg-kind-to-u8">msg-kind-to-u8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">msg-kind-to-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-MsgKind" title="consensus/vsr/protocol.MsgKind">MsgKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-payload-hash-raw">payload-hash-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">payload-hash-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-popcount-u32">popcount-u32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">popcount-u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-primary-for-view">primary-for-view</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">primary-for-view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-quorum-size">quorum-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">quorum-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-replica-bit">replica-bit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">replica-bit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-status-from-u8">status-from-u8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-from-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Status" title="consensus/vsr/protocol.Status">Status</a></code></li><li><a class="syn-name" href="#v-status-normal">status-normal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-normal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-status-recovering">status-recovering</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-recovering</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-status-to-u8">status-to-u8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-to-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Status" title="consensus/vsr/protocol.Status">Status</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-status-view-change">status-view-change</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-view-change</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-validate-msg-raw">validate-msg-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">validate-msg-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-wire-magic">wire-magic</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wire-magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-wire-version">wire-version</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wire-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-zero-dma">zero-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">zero-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Header">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Header</strong></code><span class="doc-sig-links"><a href="#t-Header" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L343" title="View source at line 343">Source</a></span></div>
<div class="doc-body">

Exact 64-byte `#[repr(C, value)]` VSR wire message header with natural
alignment (zero implicit padding) and Castagnoli CRC32C protection.

Little-endian wire layout (64 bytes):
  * `+0 ` : `vsr-magic`       (`U32`: `0x56535231`, `"VSR1"`)
  * `+4 ` : `vsr-version`     (`U8`:  `1`)
  * `+5 ` : `vsr-kind`        (`U8`:  `1..10`)
  * `+6 ` : `vsr-flags`       (`U16`: flags / decode status on invalid sentinel)
  * `+8 ` : `vsr-cluster-id`  (`U32`: cluster identifier)
  * `+12` : `vsr-replica-id`  (`U32`: sender replica identifier)
  * `+16` : `vsr-view`        (`U64`: view number)
  * `+24` : `vsr-op`          (`U64`: operation index or repair target op)
  * `+32` : `vsr-commit`      (`U64`: commit watermark)
  * `+40` : `vsr-normal-view` (`U64`: highest view in which sender was `Normal`)
  * `+48` : `vsr-payload-len` (`U32`: payload bytes following this 64B header)
  * `+52` : `vsr-crc32c`      (`U32`: Castagnoli CRC32C over header + payload)
  * `+56` : `vsr-aux`         (`U64`: payload hash / recovery nonce / aux word)

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Header"><code><strong class="tok-constructor">Header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Header" title="consensus/vsr/protocol.Header">Header</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">vsr-magic</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Protocol magic (0x56535231, &quot;VSR1&quot;).</div></li><li><code><span class="tok-variable">vsr-version</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">Protocol wire version (1).</div></li><li><code><span class="tok-variable">vsr-kind</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">VSR message kind (1..10).</div></li><li><code><span class="tok-variable">vsr-flags</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><div class="doc-child-prose">Message flags (0 on valid wire frames; error code on invalid sentinel).</div></li><li><code><span class="tok-variable">vsr-cluster-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Logical cluster identifier.</div></li><li><code><span class="tok-variable">vsr-replica-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Sender replica identifier (0..cluster-size-1).</div></li><li><code><span class="tok-variable">vsr-view</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Current view number of the message.</div></li><li><code><span class="tok-variable">vsr-op</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Log operation index (op-num or target repair op).</div></li><li><code><span class="tok-variable">vsr-commit</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Highest known committed log index (commit-num).</div></li><li><code><span class="tok-variable">vsr-normal-view</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Highest view in which sender operated in VsrNormal status.</div></li><li><code><span class="tok-variable">vsr-payload-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Byte length of the variable payload immediately following this header.</div></li><li><code><span class="tok-variable">vsr-crc32c</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Finalized LRAT-verified Castagnoli CRC32C over header fields + payload.</div></li><li><code><span class="tok-variable">vsr-aux</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Auxiliary 64-bit metadata (payload digest, nonce, or target view).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-MsgKind">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MsgKind</strong></code><span class="doc-sig-links"><a href="#t-MsgKind" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L220" title="View source at line 220">Source</a></span></div>
<div class="doc-body">

Algebraic enumeration of VSR wire message kinds (`1..10`).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Prepare"><code><strong class="tok-constructor">Prepare</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-MsgKind" title="consensus/vsr/protocol.MsgKind">MsgKind</a></code><div class="doc-child-prose">Primary-to-backup log entry replication (1).</div></li><li id="k-PrepareOk"><code><strong class="tok-constructor">PrepareOk</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-MsgKind" title="consensus/vsr/protocol.MsgKind">MsgKind</a></code><div class="doc-child-prose">Backup-to-primary prepare acknowledgement (2).</div></li><li id="k-Commit"><code><strong class="tok-constructor">Commit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-MsgKind" title="consensus/vsr/protocol.MsgKind">MsgKind</a></code><div class="doc-child-prose">Primary-to-backup commit watermark broadcast (3).</div></li><li id="k-StartViewChange"><code><strong class="tok-constructor">StartViewChange</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-MsgKind" title="consensus/vsr/protocol.MsgKind">MsgKind</a></code><div class="doc-child-prose">View-change initiation broadcast (4).</div></li><li id="k-DoViewChange"><code><strong class="tok-constructor">DoViewChange</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-MsgKind" title="consensus/vsr/protocol.MsgKind">MsgKind</a></code><div class="doc-child-prose">Quorum log-suffix transfer to new primary (5).</div></li><li id="k-StartView"><code><strong class="tok-constructor">StartView</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-MsgKind" title="consensus/vsr/protocol.MsgKind">MsgKind</a></code><div class="doc-child-prose">New primary authoritative view &amp; log installation (6).</div></li><li id="k-RequestPrepare"><code><strong class="tok-constructor">RequestPrepare</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-MsgKind" title="consensus/vsr/protocol.MsgKind">MsgKind</a></code><div class="doc-child-prose">Backup-to-primary missing-op gap repair request (7).</div></li><li id="k-Recovery"><code><strong class="tok-constructor">Recovery</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-MsgKind" title="consensus/vsr/protocol.MsgKind">MsgKind</a></code><div class="doc-child-prose">Recovering or lagging replica catch-up request (8).</div></li><li id="k-RecoveryResponse"><code><strong class="tok-constructor">RecoveryResponse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-MsgKind" title="consensus/vsr/protocol.MsgKind">MsgKind</a></code><div class="doc-child-prose">Peer response to a Recovery request (9).</div></li><li id="k-Ping"><code><strong class="tok-constructor">Ping</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-MsgKind" title="consensus/vsr/protocol.MsgKind">MsgKind</a></code><div class="doc-child-prose">Lightweight liveness ping (10).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Status">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Status</strong></code><span class="doc-sig-links"><a href="#t-Status" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L297" title="View source at line 297">Source</a></span></div>
<div class="doc-body">

Operational phase of a VSR replica (`Normal`, `ViewChange`, `Recovering`).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Normal"><code><strong class="tok-constructor">Normal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Status" title="consensus/vsr/protocol.Status">Status</a></code><div class="doc-child-prose">Normal log replication (0).</div></li><li id="k-ViewChange"><code><strong class="tok-constructor">ViewChange</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Status" title="consensus/vsr/protocol.Status">Status</a></code><div class="doc-child-prose">View change protocol in progress (1).</div></li><li id="k-Recovering"><code><strong class="tok-constructor">Recovering</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Status" title="consensus/vsr/protocol.Status">Status</a></code><div class="doc-child-prose">Crash recovery catching up from WAL/peers (2).</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-compute-crc-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compute-crc-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Header" title="consensus/vsr/protocol.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-compute-crc-raw" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L504" title="View source at line 504">Source</a></span></div>
<div class="doc-body">

Compute finalized Castagnoli CRC32C over all authenticated fields of `hdr`
(excluding `vsr-crc32c`) plus `payload-len` raw DMA payload bytes at `payload-addr`.

</div>
</article>

<article class="doc-entry" id="v-copy-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">copy-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-copy-dma" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L458" title="View source at line 458">Source</a></span></div>
<div class="doc-body">

Copy `len` raw DMA bytes from `src` to `dst` using 8-byte + 1-byte transfers.

</div>
</article>

<article class="doc-entry" id="v-decode-bad-crc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-bad-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-decode-bad-crc" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L150" title="View source at line 150">Source</a></span></div>
<div class="doc-body">

Decode validation status: Castagnoli CRC32C mismatch (tamper or corruption) (`5`).

</div>
</article>

<article class="doc-entry" id="v-decode-bad-kind">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-bad-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-decode-bad-kind" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L144" title="View source at line 144">Source</a></span></div>
<div class="doc-body">

Decode validation status: message kind is outside `1..10` (`4`).

</div>
</article>

<article class="doc-entry" id="v-decode-bad-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-bad-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-decode-bad-length" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L156" title="View source at line 156">Source</a></span></div>
<div class="doc-body">

Decode validation status: declared `payload-len` exceeds `vsr-max-payload-bytes` (`6`).

</div>
</article>

<article class="doc-entry" id="v-decode-bad-magic">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-bad-magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-decode-bad-magic" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L132" title="View source at line 132">Source</a></span></div>
<div class="doc-body">

Decode validation status: header magic does not match `vsr-wire-magic` (`2`).

</div>
</article>

<article class="doc-entry" id="v-decode-bad-version">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-bad-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-decode-bad-version" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L138" title="View source at line 138">Source</a></span></div>
<div class="doc-body">

Decode validation status: protocol version does not match `vsr-wire-version` (`3`).

</div>
</article>

<article class="doc-entry" id="v-decode-header-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-header-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Header" title="consensus/vsr/protocol.Header">Header</a></code><span class="doc-sig-links"><a href="#v-decode-header-raw" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L539" title="View source at line 539">Source</a></span></div>
<div class="doc-body">

Load a 64-byte `VsrHeader` directly from raw DMA address `src`.

</div>
</article>

<article class="doc-entry" id="v-decode-msg-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-msg-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Header" title="consensus/vsr/protocol.Header">Header</a></code><span class="doc-sig-links"><a href="#v-decode-msg-raw" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L603" title="View source at line 603">Source</a></span></div>
<div class="doc-body">

Validate and decode a VSR wire message at `src` (`buf-len` bytes).
Returns the authenticated `VsrHeader` (`vsr-header-is-valid == True`) on
success, or `vsr-header-invalid err-code` on bad magic, version, kind,
truncation, or CRC32C tamper.

</div>
</article>

<article class="doc-entry" id="v-decode-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-decode-ok" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L120" title="View source at line 120">Source</a></span></div>
<div class="doc-body">

Decode validation status: wire frame is valid and CRC32C-verified (`0`).

</div>
</article>

<article class="doc-entry" id="v-decode-truncated">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-truncated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-decode-truncated" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L126" title="View source at line 126">Source</a></span></div>
<div class="doc-body">

Decode validation status: buffer shorter than 64B header or declared payload (`1`).

</div>
</article>

<article class="doc-entry" id="v-encode-header-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-header-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Header" title="consensus/vsr/protocol.Header">Header</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-encode-header-raw" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L522" title="View source at line 522">Source</a></span></div>
<div class="doc-body">

Store a 64-byte `VsrHeader` directly into raw DMA address `dst`.

</div>
</article>

<article class="doc-entry" id="v-encode-msg-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-msg-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Header" title="consensus/vsr/protocol.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-encode-msg-raw" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L562" title="View source at line 562">Source</a></span></div>
<div class="doc-body">

Encode a complete VSR wire message (`64B` header with LRAT-verified
Castagnoli CRC32C + `payload-len` bytes from `payload-addr`) into `dst`
(`dst-cap` bytes). Returns total wire length (`64 + payload-len`) or `0`
if `payload-len` exceeds `vsr-max-payload-bytes` or `dst-cap`.

</div>
</article>

<article class="doc-entry" id="v-f-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">f-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-f-size" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L410" title="View source at line 410">Source</a></span></div>
<div class="doc-body">

Return the maximum tolerated crash faults `f = (n - 1) / 2` (`3 -> 1`, `5 -> 2`).

</div>
</article>

<article class="doc-entry" id="v-header-invalid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-invalid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Header" title="consensus/vsr/protocol.Header">Header</a></code><span class="doc-sig-links"><a href="#v-header-invalid" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L381" title="View source at line 381">Source</a></span></div>
<div class="doc-body">

Construct an invalid sentinel `VsrHeader` carrying error code `err-code` in `vsr-flags`.

</div>
</article>

<article class="doc-entry" id="v-header-is-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Header" title="consensus/vsr/protocol.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-header-is-valid" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L388" title="View source at line 388">Source</a></span></div>
<div class="doc-body">

Return `True` iff `hdr` has valid VSR magic, version, and message kind.

</div>
</article>

<article class="doc-entry" id="v-header-make">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-make</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Header" title="consensus/vsr/protocol.Header">Header</a></code><span class="doc-sig-links"><a href="#v-header-make" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L374" title="View source at line 374">Source</a></span></div>
<div class="doc-body">

Construct a valid `VsrHeader` ready for encoding via `vsr-encode-msg-raw`.

</div>
</article>

<article class="doc-entry" id="v-header-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-header-size" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L108" title="View source at line 108">Source</a></span></div>
<div class="doc-body">

Fixed byte length of `VsrHeader` (`64` bytes).

</div>
</article>

<article class="doc-entry" id="v-kind-commit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kind-commit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-kind-commit" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L174" title="View source at line 174">Source</a></span></div>
<div class="doc-body">

Wire code for `Commit` message (`3`).

</div>
</article>

<article class="doc-entry" id="v-kind-do-view-change">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kind-do-view-change</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-kind-do-view-change" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L186" title="View source at line 186">Source</a></span></div>
<div class="doc-body">

Wire code for `DoViewChange` message (`5`).

</div>
</article>

<article class="doc-entry" id="v-kind-is-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kind-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-kind-is-valid" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L275" title="View source at line 275">Source</a></span></div>
<div class="doc-body">

Return `True` iff `kind` is a valid VSR wire opcode in `1..10`.

</div>
</article>

<article class="doc-entry" id="v-kind-ping">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kind-ping</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-kind-ping" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L216" title="View source at line 216">Source</a></span></div>
<div class="doc-body">

Wire code for `Ping` liveness heartbeat (`10`).

</div>
</article>

<article class="doc-entry" id="v-kind-prepare">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kind-prepare</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-kind-prepare" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L162" title="View source at line 162">Source</a></span></div>
<div class="doc-body">

Wire code for `Prepare` message (`1`).

</div>
</article>

<article class="doc-entry" id="v-kind-prepare-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kind-prepare-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-kind-prepare-ok" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L168" title="View source at line 168">Source</a></span></div>
<div class="doc-body">

Wire code for `PrepareOk` message (`2`).

</div>
</article>

<article class="doc-entry" id="v-kind-recovery">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kind-recovery</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-kind-recovery" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L204" title="View source at line 204">Source</a></span></div>
<div class="doc-body">

Wire code for `Recovery` message (`8`).

</div>
</article>

<article class="doc-entry" id="v-kind-recovery-response">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kind-recovery-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-kind-recovery-response" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L210" title="View source at line 210">Source</a></span></div>
<div class="doc-body">

Wire code for `RecoveryResponse` message (`9`).

</div>
</article>

<article class="doc-entry" id="v-kind-request-prepare">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kind-request-prepare</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-kind-request-prepare" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L198" title="View source at line 198">Source</a></span></div>
<div class="doc-body">

Wire code for `RequestPrepare` gap-repair message (`7`).

</div>
</article>

<article class="doc-entry" id="v-kind-start-view">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kind-start-view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-kind-start-view" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L192" title="View source at line 192">Source</a></span></div>
<div class="doc-body">

Wire code for `StartView` message (`6`).

</div>
</article>

<article class="doc-entry" id="v-kind-start-view-change">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kind-start-view-change</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-kind-start-view-change" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L180" title="View source at line 180">Source</a></span></div>
<div class="doc-body">

Wire code for `StartViewChange` message (`4`).

</div>
</article>

<article class="doc-entry" id="v-max-payload-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-payload-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-max-payload-bytes" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L114" title="View source at line 114">Source</a></span></div>
<div class="doc-body">

Maximum single-frame payload length in bytes (`65472` bytes = 64 KiB - 64B).

</div>
</article>

<article class="doc-entry" id="v-msg-kind-from-u8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">msg-kind-from-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-MsgKind" title="consensus/vsr/protocol.MsgKind">MsgKind</a></code><span class="doc-sig-links"><a href="#v-msg-kind-from-u8" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L259" title="View source at line 259">Source</a></span></div>
<div class="doc-body">

Decode a `U8` wire opcode (`1..10`) to `VsrMsgKind` (defaults to `VsrPing`).

</div>
</article>

<article class="doc-entry" id="v-msg-kind-to-u8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">msg-kind-to-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-MsgKind" title="consensus/vsr/protocol.MsgKind">MsgKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-msg-kind-to-u8" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L245" title="View source at line 245">Source</a></span></div>
<div class="doc-body">

Encode a `VsrMsgKind` constructor to its frozen `U8` wire opcode (`1..10`).

</div>
</article>

<article class="doc-entry" id="v-payload-hash-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">payload-hash-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-payload-hash-raw" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L488" title="View source at line 488">Source</a></span></div>
<div class="doc-body">

Compute a deterministic 64-bit payload digest over `len` raw DMA bytes at
`addr` using dual-seeded LRAT-verified Castagnoli CRC32C (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-popcount-u32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">popcount-u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-popcount-u32" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L428" title="View source at line 428">Source</a></span></div>
<div class="doc-body">

Branchless O(1) SWAR bitmask population count for 32-bit quorum masks.

</div>
</article>

<article class="doc-entry" id="v-primary-for-view">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">primary-for-view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-primary-for-view" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L418" title="View source at line 418">Source</a></span></div>
<div class="doc-body">

Deterministic round-robin primary replica index `view % n` (`0` when `n == 0`).

</div>
</article>

<article class="doc-entry" id="v-quorum-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">quorum-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-quorum-size" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L402" title="View source at line 402">Source</a></span></div>
<div class="doc-body">

Return the strict majority quorum size `f + 1 = (n / 2) + 1` for a cluster
of `n` replicas (`3 -> 2`, `5 -> 3`, `1 -> 1`, `0 -> 0`).

</div>
</article>

<article class="doc-entry" id="v-replica-bit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">replica-bit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-replica-bit" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L438" title="View source at line 438">Source</a></span></div>
<div class="doc-body">

Single-bit mask `1 << replica-id` for replica IDs `< 32` (`0` otherwise).

</div>
</article>

<article class="doc-entry" id="v-status-from-u8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-from-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Status" title="consensus/vsr/protocol.Status">Status</a></code><span class="doc-sig-links"><a href="#v-status-from-u8" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L315" title="View source at line 315">Source</a></span></div>
<div class="doc-body">

Convert a `U8` status code (`0..2`) to `VsrStatus`.

</div>
</article>

<article class="doc-entry" id="v-status-normal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-normal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-status-normal" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L281" title="View source at line 281">Source</a></span></div>
<div class="doc-body">

Wire/state code for `VsrNormal` replica status (`0`).

</div>
</article>

<article class="doc-entry" id="v-status-recovering">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-recovering</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-status-recovering" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L293" title="View source at line 293">Source</a></span></div>
<div class="doc-body">

Wire/state code for `VsrRecovering` replica status (`2`).

</div>
</article>

<article class="doc-entry" id="v-status-to-u8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-to-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/protocol/#t-Status" title="consensus/vsr/protocol.Status">Status</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-status-to-u8" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L308" title="View source at line 308">Source</a></span></div>
<div class="doc-body">

Convert `VsrStatus` to its `U8` code (`0..2`).

</div>
</article>

<article class="doc-entry" id="v-status-view-change">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-view-change</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-status-view-change" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L287" title="View source at line 287">Source</a></span></div>
<div class="doc-body">

Wire/state code for `VsrViewChange` replica status (`1`).

</div>
</article>

<article class="doc-entry" id="v-validate-msg-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">validate-msg-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-validate-msg-raw" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L582" title="View source at line 582">Source</a></span></div>
<div class="doc-body">

Validate an encoded VSR wire message at `src` (`buf-len` bytes), checking
header bounds, magic `"VSR1"`, version `1`, kind `1..10`, payload bounds,
and Castagnoli CRC32C over header + payload.
Returns `vsr-decode-ok` (`0`) or a specific non-zero rejection code.

</div>
</article>

<article class="doc-entry" id="v-wire-magic">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wire-magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-wire-magic" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L96" title="View source at line 96">Source</a></span></div>
<div class="doc-body">

32-bit VSR wire protocol magic (`0x56535231`, ASCII `"VSR1"`).

</div>
</article>

<article class="doc-entry" id="v-wire-version">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wire-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-wire-version" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L102" title="View source at line 102">Source</a></span></div>
<div class="doc-body">

VSR binary wire format version (`1`).

</div>
</article>

<article class="doc-entry" id="v-zero-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">zero-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-zero-dma" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/protocol/source/#L477" title="View source at line 477">Source</a></span></div>
<div class="doc-body">

Zero-fill `len` raw DMA bytes starting at `dst` using 8-byte + 1-byte stores.

</div>
</article>
