# net/aeron/transport

Zero-allocation (`#[no-alloc]`) reliable NAK-based UDP term-buffer transport and lock-free local-host Disruptor IPC bridge (`net/aeron/transport`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/aeron/transport</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/aeron/transport/source/">View source</a><a href="/packages/search/?q=%2Bnet/aeron/transport">Search module</a><a href="/reference-sources/net/aeron/transport.cinch" download="transport.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [data/option](../../data/option.md), [engine/ring/disruptor](../../engine/ring/disruptor.md), [engine/types](../../engine/types.md), [net/aeron/protocol](protocol.md), [net/quic/pacer](../quic/pacer.md), [prim/atomic](../../prim/atomic.md).

<details class="doc-notes"><summary>Module notes</summary>

Zero-allocation (`#[no-alloc]`) reliable NAK-based UDP term-buffer
transport and lock-free local-host Disruptor IPC bridge (`Net.Aeron.Transport`).

Architecture:
  * **3-Partition Term Buffer Ring (`active`, `dirty`, `clean`)**: backed by
    4 KiB-aligned DMA slabs allocated via `Engine.Types.engine-dma-alloc` with
    configurable power-of-two `term-length >= 4096` (e.g., 64 KiB or 1 MiB).
    Producers claim or offer directly into the active partition, UDP TX reads
    `DATA` frames straight from the term buffer without extra copies, and
    `NAK` retransmissions serve missing byte ranges directly from the active
    or dirty partition.
  * **Flow Control & Pacing**: `AeronPublication` enforces the subscriber's
    advertised `receiver-window` from `SM` frames (`pub-limit`) and paces
    outbound bursts via `Net.Quic.Pacer` (`SO_TXTIME` release timestamps +
    burst coalescing).
  * **NAK-Driven Loss Recovery & In-Order Reassembly**: `AeronSubscription`
    tracks contiguous `rebuild-position` vs. `hwm-position`, detects gaps on
    out-of-order `DATA` or tail heartbeat arrival, emits targeted
    `NAK(term-id, gap-offset, gap-length)` frames with delay/suppression
    timers, reassembles multi-frame (`BEGIN`/`END`) messages, and delivers
    messages strictly in order.
  * **Disruptor IPC Local Bridge**: lock-free same-machine IPC mode over
    `Engine.Ring.Disruptor` sharing the 3-partition DMA term buffer directly.

</details>

<details class="doc-synopsis"><summary>Synopsis (78 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-BufferClaim">BufferClaim</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BufferClaim</strong></code></li><li><a class="syn-name" href="#t-CtrlResult">CtrlResult</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CtrlResult</strong></code></li><li><a class="syn-name" href="#t-IpcSub">IpcSub</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">IpcSub</strong></code></li><li><a class="syn-name" href="#t-PollResult">PollResult</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PollResult</strong></code></li><li><a class="syn-name" href="#t-Publication">Publication</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Publication</strong></code></li><li><a class="syn-name" href="#t-Subscription">Subscription</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Subscription</strong></code></li><li><a class="syn-name" href="#t-TxBurstResult">TxBurstResult</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TxBurstResult</strong></code></li><li><a class="syn-name" href="#t-TxResult">TxResult</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TxResult</strong></code></li><li><a class="syn-name" href="#v-ctrl-error">ctrl-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ctrl-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-ctrl-ignored">ctrl-ignored</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ctrl-ignored</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-ctrl-nak">ctrl-nak</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ctrl-nak</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-ctrl-sm">ctrl-sm</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ctrl-sm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-ipc-poll">ipc-poll</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ipc-poll</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-IpcSub" title="net/aeron/transport.IpcSub">IpcSub</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-PollResult" title="net/aeron/transport.PollResult">PollResult</a></code></li><li><a class="syn-name" href="#v-ipc-publish">ipc-publish</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ipc-publish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-ipc-sub-destroy">ipc-sub-destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ipc-sub-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-IpcSub" title="net/aeron/transport.IpcSub">IpcSub</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-ipc-sub-new">ipc-sub-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ipc-sub-new</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-IpcSub" title="net/aeron/transport.IpcSub">IpcSub</a></code></li><li><a class="syn-name" href="#v-offer-back-pressured">offer-back-pressured</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">offer-back-pressured</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-offer-bad-length">offer-bad-length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">offer-bad-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-offer-closed">offer-closed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">offer-closed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-offer-not-connected">offer-not-connected</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">offer-not-connected</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-pub-active-term-id">pub-active-term-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-active-term-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-pub-burst-budget">pub-burst-budget</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-burst-budget</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-pub-bytes-offered">pub-bytes-offered</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-bytes-offered</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-pub-commit">pub-commit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-commit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-BufferClaim" title="net/aeron/transport.BufferClaim">BufferClaim</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-pub-connected">pub-connected</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-connected</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-pub-cons-position">pub-cons-position</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-cons-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-pub-destroy">pub-destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-pub-frames-tx">pub-frames-tx</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-frames-tx</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-pub-is-valid">pub-is-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-pub-limit">pub-limit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-pub-msgs-offered">pub-msgs-offered</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-msgs-offered</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-pub-naks-received">pub-naks-received</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-naks-received</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-pub-new">pub-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a></code></li><li><a class="syn-name" href="#v-pub-next-send-time-ns">pub-next-send-time-ns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-next-send-time-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-pub-offer">pub-offer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-offer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-pub-on-control">pub-on-control</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-on-control</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-pub-poll-tx">pub-poll-tx</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-poll-tx</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-TxResult" title="net/aeron/transport.TxResult">TxResult</a></code></li><li><a class="syn-name" href="#v-pub-poll-tx-burst">pub-poll-tx-burst</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-poll-tx-burst</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-TxBurstResult" title="net/aeron/transport.TxBurstResult">TxBurstResult</a></code></li><li><a class="syn-name" href="#v-pub-position">pub-position</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-pub-retransmits">pub-retransmits</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-retransmits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-pub-set-heartbeat-interval">pub-set-heartbeat-interval</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-set-heartbeat-interval</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-pub-set-limit">pub-set-limit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-set-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-pub-set-pacing-rate">pub-set-pacing-rate</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-set-pacing-rate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-pub-sms-received">pub-sms-received</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-sms-received</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-pub-term-rotations">pub-term-rotations</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-term-rotations</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-pub-try-claim">pub-try-claim</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-try-claim</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-BufferClaim" title="net/aeron/transport.BufferClaim">BufferClaim</a></code></li><li><a class="syn-name" href="#v-pub-tx-position">pub-tx-position</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pub-tx-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-rx-bad-crc">rx-bad-crc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rx-bad-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-rx-duplicate">rx-duplicate</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rx-duplicate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-rx-error">rx-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rx-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-rx-heartbeat">rx-heartbeat</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rx-heartbeat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-rx-ignored">rx-ignored</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rx-ignored</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-rx-ok">rx-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rx-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-rx-out-of-window">rx-out-of-window</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rx-out-of-window</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-rx-setup">rx-setup</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rx-setup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-sub-bad-crc">sub-bad-crc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-bad-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sub-bytes-delivered">sub-bytes-delivered</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-bytes-delivered</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sub-connected">sub-connected</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-connected</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-sub-cons-position">sub-cons-position</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-cons-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sub-destroy">sub-destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-sub-dups-dropped">sub-dups-dropped</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-dups-dropped</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sub-frames-rx">sub-frames-rx</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-frames-rx</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sub-gaps-detected">sub-gaps-detected</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-gaps-detected</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sub-has-gap">sub-has-gap</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-has-gap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-sub-hwm-position">sub-hwm-position</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-hwm-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sub-is-valid">sub-is-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-sub-msgs-delivered">sub-msgs-delivered</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-msgs-delivered</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sub-naks-sent">sub-naks-sent</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-naks-sent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sub-new">sub-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a></code></li><li><a class="syn-name" href="#v-sub-on-datagram">sub-on-datagram</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-on-datagram</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-sub-poll">sub-poll</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-poll</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-PollResult" title="net/aeron/transport.PollResult">PollResult</a></code></li><li><a class="syn-name" href="#v-sub-poll-control">sub-poll-control</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-poll-control</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-CtrlResult" title="net/aeron/transport.CtrlResult">CtrlResult</a></code></li><li><a class="syn-name" href="#v-sub-rebuild-position">sub-rebuild-position</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-rebuild-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sub-set-nak-timers">sub-set-nak-timers</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-set-nak-timers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-sub-set-sm-interval">sub-set-sm-interval</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-set-sm-interval</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-sub-set-window">sub-set-window</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-set-window</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-sub-sms-sent">sub-sms-sent</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-sms-sent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sub-term-rotations">sub-term-rotations</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-term-rotations</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-BufferClaim">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BufferClaim</strong></code><span class="doc-sig-links"><a href="#t-BufferClaim" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L243" title="View source at line 243">Source</a></span></div>
<div class="doc-body">

Zero-copy producer claim inside the publisher's active term buffer.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-BufferClaim"><code><strong class="tok-constructor">BufferClaim</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-BufferClaim" title="net/aeron/transport.BufferClaim">BufferClaim</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">claim-status</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Claimed new stream position (&gt;= 0), or negative offer error code.</div></li><li><code><span class="tok-variable">claim-frame-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Raw DMA address of the 32-byte AeronDataHeader in the term buffer.</div></li><li><code><span class="tok-variable">claim-payload-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Raw DMA address where the producer writes payload bytes (claim-frame-addr + 32).</div></li><li><code><span class="tok-variable">claim-payload-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Claimed payload length in bytes.</div></li><li><code><span class="tok-variable">claim-term-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Term ID containing the claimed frame.</div></li><li><code><span class="tok-variable">claim-term-offset</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">32-byte aligned offset of the claimed frame within claim-term-id.</div></li><li><code><span class="tok-variable">claim-pad</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Reserved alignment padding.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-CtrlResult">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CtrlResult</strong></code><span class="doc-sig-links"><a href="#t-CtrlResult" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L299" title="View source at line 299">Source</a></span></div>
<div class="doc-body">

Result of polling one outbound control frame (`NAK` or `SM`) from `AeronSubscription`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-CtrlResult"><code><strong class="tok-constructor">CtrlResult</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-CtrlResult" title="net/aeron/transport.CtrlResult">CtrlResult</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">ctrl-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Wire length (28 for NAK, 36 for SM, 0 if none due).</div></li><li><code><span class="tok-variable">ctrl-frame-type</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><div class="doc-child-prose">Frame type (aeron-frame-type-nak, aeron-frame-type-sm, or 0xFFFF).</div></li><li><code><span class="tok-variable">ctrl-pad</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><div class="doc-child-prose">Reserved alignment padding.</div></li><li><code><span class="tok-variable">ctrl-term-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Term ID referenced by the control frame.</div></li><li><code><span class="tok-variable">ctrl-term-offset</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Term offset referenced by the control frame.</div></li><li><code><span class="tok-variable">ctrl-aux-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Missing gap length (NAK) or receiver window length (SM).</div></li><li><code><span class="tok-variable">ctrl-pad2</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Reserved alignment padding.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-IpcSub">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">IpcSub</strong></code><span class="doc-sig-links"><a href="#t-IpcSub" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L337" title="View source at line 337">Source</a></span></div>
<div class="doc-body">

Local-host Disruptor IPC consumer cursor backed by an 8-byte DMA slot.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-IpcSub"><code><strong class="tok-constructor">IpcSub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-IpcSub" title="net/aeron/transport.IpcSub">IpcSub</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">ipc-hdr-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">DMA header address storing the next expected Disruptor sequence (I64) and stats.</div></li><li><code><span class="tok-variable">ipc-slab-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Total DMA bytes allocated (4096).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-PollResult">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PollResult</strong></code><span class="doc-sig-links"><a href="#t-PollResult" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L317" title="View source at line 317">Source</a></span></div>
<div class="doc-body">

Result of polling one strictly ordered message from `AeronSubscription` or `AeronIpcSub`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-PollResult"><code><strong class="tok-constructor">PollResult</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-PollResult" title="net/aeron/transport.PollResult">PollResult</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">poll-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Delivered message payload length in bytes.</div></li><li><code><span class="tok-variable">poll-ok</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">1 if a complete message was delivered, 0 if none ready.</div></li><li><code><span class="tok-variable">poll-flags</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">Flags from the message's final frame (BEGIN/END/EOS/CRC).</div></li><li><code><span class="tok-variable">poll-pad</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><div class="doc-child-prose">Reserved alignment padding.</div></li><li><code><span class="tok-variable">poll-term-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Term ID of the message's final frame.</div></li><li><code><span class="tok-variable">poll-term-offset</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Term offset of the message's final frame.</div></li><li><code><span class="tok-variable">poll-position</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Monotonic stream position immediately following this message.</div></li><li><code><span class="tok-variable">poll-payload-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Direct DMA payload pointer (zero-copy for unfragmented frames or reassembly buffer).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Publication">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Publication</strong></code><span class="doc-sig-links"><a href="#t-Publication" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L213" title="View source at line 213">Source</a></span></div>
<div class="doc-body">

Unboxed handle to a DMA-backed 3-partition Aeron publication.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Publication"><code><strong class="tok-constructor">Publication</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">hdr-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the 4 KiB-aligned publication DMA header slab.</div></li><li><code><span class="tok-variable">terms-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the 3 contiguous term-buffer partitions (3 term-length).</div></li><li><code><span class="tok-variable">slab-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Total allocated DMA slab size in bytes (for engine-dma-free).</div></li><li><code><span class="tok-variable">term-length</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Power-of-two term buffer length in bytes (&gt;= 4096).</div></li><li><code><span class="tok-variable">pos-bits</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">log2(pub-term-length) shift for stream position arithmetic.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Subscription">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Subscription</strong></code><span class="doc-sig-links"><a href="#t-Subscription" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L227" title="View source at line 227">Source</a></span></div>
<div class="doc-body">

Unboxed handle to a DMA-backed 3-partition Aeron reassembly subscription.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Subscription"><code><strong class="tok-constructor">Subscription</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">hdr-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the 4 KiB-aligned subscription DMA header slab.</div></li><li><code><span class="tok-variable">terms-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the 3 contiguous receive term-buffer partitions.</div></li><li><code><span class="tok-variable">frag-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the fragmentation reassembly buffer (term-length bytes).</div></li><li><code><span class="tok-variable">slab-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Total allocated DMA slab size in bytes (for engine-dma-free).</div></li><li><code><span class="tok-variable">term-length</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Power-of-two term buffer length in bytes (&gt;= 4096).</div></li><li><code><span class="tok-variable">pos-bits</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">log2(sub-term-length) shift for stream position arithmetic.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-TxBurstResult">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TxBurstResult</strong></code><span class="doc-sig-links"><a href="#t-TxBurstResult" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L281" title="View source at line 281">Source</a></span></div>
<div class="doc-body">

Result of coalescing an outbound paced burst via `Net.Quic.Pacer`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-TxBurstResult"><code><strong class="tok-constructor">TxBurstResult</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-TxBurstResult" title="net/aeron/transport.TxBurstResult">TxBurstResult</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">burst-frames</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Number of frames coalesced into the output buffer.</div></li><li><code><span class="tok-variable">burst-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Total wire bytes written across all coalesced frames.</div></li><li><code><span class="tok-variable">burst-release-ns</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">SOTXTIME pacing release timestamp in nanoseconds.</div></li><li><code><span class="tok-variable">burst-paced</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">1 if further ready frames were deferred by the pacer, else 0.</div></li><li><code><span class="tok-variable">burst-pad0</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">Reserved alignment padding.</div></li><li><code><span class="tok-variable">burst-pad1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><div class="doc-child-prose">Reserved alignment padding.</div></li><li><code><span class="tok-variable">burst-pad2</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Reserved alignment padding.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-TxResult">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TxResult</strong></code><span class="doc-sig-links"><a href="#t-TxResult" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L261" title="View source at line 261">Source</a></span></div>
<div class="doc-body">

Result of polling one outbound UDP datagram from `AeronPublication`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-TxResult"><code><strong class="tok-constructor">TxResult</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-TxResult" title="net/aeron/transport.TxResult">TxResult</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">tx-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Wire datagram length in bytes (0 if idle or deferred by pacer).</div></li><li><code><span class="tok-variable">tx-frame-type</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><div class="doc-child-prose">Emitted wire frame type (DATA, PAD, SETUP, or 0xFFFF).</div></li><li><code><span class="tok-variable">tx-is-retransmit</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">1 if this frame was served from the NAK retransmission queue, else 0.</div></li><li><code><span class="tok-variable">tx-paced</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">1 if ready data was deferred by Net.Quic.Pacer until tx-release-ns.</div></li><li><code><span class="tok-variable">tx-release-ns</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">SOTXTIME pacing release timestamp in nanoseconds.</div></li><li><code><span class="tok-variable">tx-term-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Term ID of the emitted frame (0 for SETUP).</div></li><li><code><span class="tok-variable">tx-term-offset</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Term offset of the emitted frame (0 for SETUP).</div></li><li><code><span class="tok-variable">tx-frame-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Direct zero-copy DMA address of the encoded frame inside the publication slab.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-ctrl-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ctrl-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-ctrl-error" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L156" title="View source at line 156">Source</a></span></div>
<div class="doc-body">

Control ingest outcome: malformed control frame (`255`).

</div>
</article>

<article class="doc-entry" id="v-ctrl-ignored">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ctrl-ignored</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-ctrl-ignored" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L138" title="View source at line 138">Source</a></span></div>
<div class="doc-body">

Control ingest outcome: frame ignored (session/stream mismatch or unknown) (`0`).

</div>
</article>

<article class="doc-entry" id="v-ctrl-nak">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ctrl-nak</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-ctrl-nak" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L150" title="View source at line 150">Source</a></span></div>
<div class="doc-body">

Control ingest outcome: queued `NAK` retransmission request (`2`).

</div>
</article>

<article class="doc-entry" id="v-ctrl-sm">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ctrl-sm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-ctrl-sm" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L144" title="View source at line 144">Source</a></span></div>
<div class="doc-body">

Control ingest outcome: processed `SM` flow-control status update (`1`).

</div>
</article>

<article class="doc-entry" id="v-ipc-poll">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ipc-poll</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-IpcSub" title="net/aeron/transport.IpcSub">IpcSub</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-PollResult" title="net/aeron/transport.PollResult">PollResult</a></code><span class="doc-sig-links"><a href="#v-ipc-poll" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1830" title="View source at line 1830">Source</a></span></div>
<div class="doc-body">

Poll the next zero-copy message published through `aeron-ipc-publish`
over `Engine.Ring.Disruptor`, verifying CRC32C when enabled and advancing
the publication's flow-control window directly in shared memory.

</div>
</article>

<article class="doc-entry" id="v-ipc-publish">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ipc-publish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-ipc-publish" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1780" title="View source at line 1780">Source</a></span></div>
<div class="doc-body">

Publish a single-frame message (`<= mtu - 32`) directly into `pub`'s
3-partition DMA term buffer and notify a co-located consumer lock-free over
`Engine.Ring.Disruptor` with zero UDP overhead.

</div>
</article>

<article class="doc-entry" id="v-ipc-sub-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ipc-sub-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-IpcSub" title="net/aeron/transport.IpcSub">IpcSub</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-ipc-sub-destroy" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1770" title="View source at line 1770">Source</a></span></div>
<div class="doc-body">

Release the DMA cursor page owned by `ipc-sub`.

</div>
</article>

<article class="doc-entry" id="v-ipc-sub-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ipc-sub-new</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-IpcSub" title="net/aeron/transport.IpcSub">IpcSub</a></code><span class="doc-sig-links"><a href="#v-ipc-sub-new" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1760" title="View source at line 1760">Source</a></span></div>
<div class="doc-body">

Allocate a local-host Disruptor IPC consumer cursor handle (`AeronIpcSub`).

</div>
</article>

<article class="doc-entry" id="v-offer-back-pressured">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">offer-back-pressured</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-offer-back-pressured" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L114" title="View source at line 114">Source</a></span></div>
<div class="doc-body">

Offer error: publication hit receiver flow-control `pub-limit` (`-1`).

</div>
</article>

<article class="doc-entry" id="v-offer-bad-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">offer-bad-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-offer-bad-length" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L132" title="View source at line 132">Source</a></span></div>
<div class="doc-body">

Offer error: message payload length exceeds supported limit (`-4`).

</div>
</article>

<article class="doc-entry" id="v-offer-closed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">offer-closed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-offer-closed" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L126" title="View source at line 126">Source</a></span></div>
<div class="doc-body">

Offer error: publication is closed or invalid (`-3`).

</div>
</article>

<article class="doc-entry" id="v-offer-not-connected">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">offer-not-connected</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-offer-not-connected" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L120" title="View source at line 120">Source</a></span></div>
<div class="doc-body">

Offer error: publication has no connected subscriber (`-2`).

</div>
</article>

<article class="doc-entry" id="v-pub-active-term-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-active-term-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-pub-active-term-id" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L634" title="View source at line 634">Source</a></span></div>
<div class="doc-body">

Currently active term ID on the publication.

</div>
</article>

<article class="doc-entry" id="v-pub-burst-budget">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-burst-budget</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-pub-burst-budget" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L680" title="View source at line 680">Source</a></span></div>
<div class="doc-body">

Current byte burst budget immediately available from `Net.Quic.Pacer` at `now-ns`.

</div>
</article>

<article class="doc-entry" id="v-pub-bytes-offered">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-bytes-offered</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-pub-bytes-offered" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L674" title="View source at line 674">Source</a></span></div>
<div class="doc-body">

Total application payload bytes offered.

</div>
</article>

<article class="doc-entry" id="v-pub-commit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-commit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-BufferClaim" title="net/aeron/transport.BufferClaim">BufferClaim</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-pub-commit" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L789" title="View source at line 789">Source</a></span></div>
<div class="doc-body">

Finalize a zero-copy `AeronBufferClaim` in place inside the term buffer,
zeroing 32-byte alignment tail bytes, computing optional Castagnoli CRC32C,
and writing the positive `frame-length` so `aeron-pub-poll-tx` can emit it.

</div>
</article>

<article class="doc-entry" id="v-pub-connected">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-connected</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-pub-connected" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L644" title="View source at line 644">Source</a></span></div>
<div class="doc-body">

Return `True` once at least one subscriber `SM` has been received.

</div>
</article>

<article class="doc-entry" id="v-pub-cons-position">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-cons-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-pub-cons-position" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L629" title="View source at line 629">Source</a></span></div>
<div class="doc-body">

Highest subscriber consumption position acknowledged via `SM`.

</div>
</article>

<article class="doc-entry" id="v-pub-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-pub-destroy" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L576" title="View source at line 576">Source</a></span></div>
<div class="doc-body">

Unmap the DMA slab owned by `pub`. Idempotent.

</div>
</article>

<article class="doc-entry" id="v-pub-frames-tx">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-frames-tx</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-pub-frames-tx" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L649" title="View source at line 649">Source</a></span></div>
<div class="doc-body">

Total fresh `DATA`/`PAD` frames transmitted.

</div>
</article>

<article class="doc-entry" id="v-pub-is-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-pub-is-valid" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L572" title="View source at line 572">Source</a></span></div>
<div class="doc-body">

Return `True` iff `pub` refers to a valid allocated publication slab.

</div>
</article>

<article class="doc-entry" id="v-pub-limit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-pub-limit" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L624" title="View source at line 624">Source</a></span></div>
<div class="doc-body">

Current flow-control publication ceiling (`pub-limit`).

</div>
</article>

<article class="doc-entry" id="v-pub-msgs-offered">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-msgs-offered</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-pub-msgs-offered" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L669" title="View source at line 669">Source</a></span></div>
<div class="doc-body">

Total application messages offered.

</div>
</article>

<article class="doc-entry" id="v-pub-naks-received">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-naks-received</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-pub-naks-received" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L659" title="View source at line 659">Source</a></span></div>
<div class="doc-body">

Total `NAK` control frames received.

</div>
</article>

<article class="doc-entry" id="v-pub-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a></code><span class="doc-sig-links"><a href="#v-pub-new" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L527" title="View source at line 527">Source</a></span></div>
<div class="doc-body">

Allocate and initialize a 3-partition DMA-backed `AeronPublication`.

Parameters:
  * `session-id`, `stream-id`, `initial-term-id`: session identity
  * `term-length`: power of two `>= 4096` (e.g. `65536` or `1048576`)
  * `mtu`: 32-byte aligned max UDP frame size (`64 <= mtu <= term-length`)
  * `initial-window`: initial flow-control budget (`0` defaults to `term-length / 2`)
  * `use-crc`: `1` to compute/attach LRAT-verified Castagnoli CRC32C on every frame
  * `pacing-rate-bps`: initial `Net.Quic.Pacer` rate in bytes/sec (`0` = unpaced)
  * `now-ns`: initial monotonic timestamp in nanoseconds

</div>
</article>

<article class="doc-entry" id="v-pub-next-send-time-ns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-next-send-time-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-pub-next-send-time-ns" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L691" title="View source at line 691">Source</a></span></div>
<div class="doc-body">

Earliest `SO_TXTIME` release timestamp (nanoseconds) from `Net.Quic.Pacer` at `now-ns`.

</div>
</article>

<article class="doc-entry" id="v-pub-offer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-offer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-pub-offer" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L874" title="View source at line 874">Source</a></span></div>
<div class="doc-body">

Atomically offer a variable-size message (`payload-len` bytes at `src-addr`)
into the publication's 3-partition term buffer ring, automatically
fragmenting messages exceeding `mtu - 32` with `BEGIN`/`END` flags and
inserting term-end `PAD` frames upon rotation.

Returns the new monotonic stream position (`>= 0`) on success, or
`aeron-offer-back-pressured` (`-1`) if the message exceeds `pub-limit`.

</div>
</article>

<article class="doc-entry" id="v-pub-on-control">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-on-control</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-pub-on-control" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1068" title="View source at line 1068">Source</a></span></div>
<div class="doc-body">

Process an incoming control datagram (`SM` flow-control window update or
`NAK` retransmission request) at `buf-addr` (`buf-len` bytes).

</div>
</article>

<article class="doc-entry" id="v-pub-poll-tx">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-poll-tx</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-TxResult" title="net/aeron/transport.TxResult">TxResult</a></code><span class="doc-sig-links"><a href="#v-pub-poll-tx" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L957" title="View source at line 957">Source</a></span></div>
<div class="doc-body">

Poll the next outbound UDP datagram (`SETUP`, `NAK` retransmission, fresh
`DATA`/`PAD`, or tail-loss heartbeat) from `pub` at timestamp `now-ns`.

When `out-buf != 0`, copies the wire frame into `out-buf` (up to `out-cap`);
`tx-frame-addr` always points directly to the zero-copy frame in the DMA slab.

</div>
</article>

<article class="doc-entry" id="v-pub-poll-tx-burst">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-poll-tx-burst</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-TxBurstResult" title="net/aeron/transport.TxBurstResult">TxBurstResult</a></code><span class="doc-sig-links"><a href="#v-pub-poll-tx-burst" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1058" title="View source at line 1058">Source</a></span></div>
<div class="doc-body">

Coalesce up to `max-frames` paced outbound frames into `out-buf` (`out-cap`
bytes) using `Net.Quic.Pacer` burst budgeting and `SO_TXTIME` release timestamps.

</div>
</article>

<article class="doc-entry" id="v-pub-position">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-pub-position" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L614" title="View source at line 614">Source</a></span></div>
<div class="doc-body">

Current offered stream position in bytes.

</div>
</article>

<article class="doc-entry" id="v-pub-retransmits">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-retransmits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-pub-retransmits" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L654" title="View source at line 654">Source</a></span></div>
<div class="doc-body">

Total frames retransmitted in response to `NAK`s.

</div>
</article>

<article class="doc-entry" id="v-pub-set-heartbeat-interval">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-set-heartbeat-interval</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-pub-set-heartbeat-interval" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L607" title="View source at line 607">Source</a></span></div>
<div class="doc-body">

Configure the idle tail-loss heartbeat interval in nanoseconds.

</div>
</article>

<article class="doc-entry" id="v-pub-set-limit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-set-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-pub-set-limit" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L599" title="View source at line 599">Source</a></span></div>
<div class="doc-body">

Override the publication's flow-control `pub-limit` position directly.

</div>
</article>

<article class="doc-entry" id="v-pub-set-pacing-rate">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-set-pacing-rate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-pub-set-pacing-rate" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L591" title="View source at line 591">Source</a></span></div>
<div class="doc-body">

Update the publication's `Net.Quic.Pacer` rate in bytes/sec (`0` = unpaced).

</div>
</article>

<article class="doc-entry" id="v-pub-sms-received">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-sms-received</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-pub-sms-received" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L664" title="View source at line 664">Source</a></span></div>
<div class="doc-body">

Total `SM` control frames received.

</div>
</article>

<article class="doc-entry" id="v-pub-term-rotations">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-term-rotations</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-pub-term-rotations" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L639" title="View source at line 639">Source</a></span></div>
<div class="doc-body">

Total number of term rotations completed on the publication.

</div>
</article>

<article class="doc-entry" id="v-pub-try-claim">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-try-claim</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-BufferClaim" title="net/aeron/transport.BufferClaim">BufferClaim</a></code><span class="doc-sig-links"><a href="#v-pub-try-claim" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L745" title="View source at line 745">Source</a></span></div>
<div class="doc-body">

Claim a zero-copy single-frame buffer of `payload-len` bytes (`<= mtu - 32`)
directly inside the publisher's active term partition. Caller writes payload
bytes to `claim.claim-payload-addr` and finishes with `aeron-pub-commit`.

</div>
</article>

<article class="doc-entry" id="v-pub-tx-position">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pub-tx-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Publication" title="net/aeron/transport.Publication">Publication</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-pub-tx-position" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L619" title="View source at line 619">Source</a></span></div>
<div class="doc-body">

Current transmitted stream position in bytes.

</div>
</article>

<article class="doc-entry" id="v-rx-bad-crc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rx-bad-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-rx-bad-crc" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L198" title="View source at line 198">Source</a></span></div>
<div class="doc-body">

Subscriber datagram ingest outcome: rejected due to CRC32C tamper (`254`).

</div>
</article>

<article class="doc-entry" id="v-rx-duplicate">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rx-duplicate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-rx-duplicate" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L180" title="View source at line 180">Source</a></span></div>
<div class="doc-body">

Subscriber datagram ingest outcome: dropped duplicate frame (`4`).

</div>
</article>

<article class="doc-entry" id="v-rx-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rx-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-rx-error" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L204" title="View source at line 204">Source</a></span></div>
<div class="doc-body">

Subscriber datagram ingest outcome: rejected malformed frame (`255`).

</div>
</article>

<article class="doc-entry" id="v-rx-heartbeat">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rx-heartbeat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-rx-heartbeat" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L174" title="View source at line 174">Source</a></span></div>
<div class="doc-body">

Subscriber datagram ingest outcome: processed tail-loss heartbeat (`3`).

</div>
</article>

<article class="doc-entry" id="v-rx-ignored">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rx-ignored</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-rx-ignored" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L192" title="View source at line 192">Source</a></span></div>
<div class="doc-body">

Subscriber datagram ingest outcome: ignored (session/stream mismatch) (`0`).

</div>
</article>

<article class="doc-entry" id="v-rx-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rx-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-rx-ok" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L162" title="View source at line 162">Source</a></span></div>
<div class="doc-body">

Subscriber datagram ingest outcome: accepted `DATA` or `PAD` frame (`1`).

</div>
</article>

<article class="doc-entry" id="v-rx-out-of-window">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rx-out-of-window</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-rx-out-of-window" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L186" title="View source at line 186">Source</a></span></div>
<div class="doc-body">

Subscriber datagram ingest outcome: dropped frame beyond receive window (`5`).

</div>
</article>

<article class="doc-entry" id="v-rx-setup">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rx-setup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-rx-setup" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L168" title="View source at line 168">Source</a></span></div>
<div class="doc-body">

Subscriber datagram ingest outcome: accepted `SETUP` announcement (`2`).

</div>
</article>

<article class="doc-entry" id="v-sub-bad-crc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-bad-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-sub-bad-crc" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1402" title="View source at line 1402">Source</a></span></div>
<div class="doc-body">

Total frames rejected due to Castagnoli CRC32C tamper.

</div>
</article>

<article class="doc-entry" id="v-sub-bytes-delivered">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-bytes-delivered</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-sub-bytes-delivered" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1422" title="View source at line 1422">Source</a></span></div>
<div class="doc-body">

Total payload bytes delivered via `aeron-sub-poll`.

</div>
</article>

<article class="doc-entry" id="v-sub-connected">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-connected</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-sub-connected" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1377" title="View source at line 1377">Source</a></span></div>
<div class="doc-body">

Return `True` once the subscription has received `SETUP` or valid `DATA`.

</div>
</article>

<article class="doc-entry" id="v-sub-cons-position">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-cons-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-sub-cons-position" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1372" title="View source at line 1372">Source</a></span></div>
<div class="doc-body">

Application consumer position (`cons-position <= rebuild-position`).

</div>
</article>

<article class="doc-entry" id="v-sub-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-sub-destroy" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1318" title="View source at line 1318">Source</a></span></div>
<div class="doc-body">

Unmap the DMA slab owned by `sub`. Idempotent.

</div>
</article>

<article class="doc-entry" id="v-sub-dups-dropped">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-dups-dropped</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-sub-dups-dropped" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1397" title="View source at line 1397">Source</a></span></div>
<div class="doc-body">

Total duplicate frames dropped.

</div>
</article>

<article class="doc-entry" id="v-sub-frames-rx">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-frames-rx</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-sub-frames-rx" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1392" title="View source at line 1392">Source</a></span></div>
<div class="doc-body">

Total valid `DATA`/`PAD` frames accepted.

</div>
</article>

<article class="doc-entry" id="v-sub-gaps-detected">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-gaps-detected</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-sub-gaps-detected" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1427" title="View source at line 1427">Source</a></span></div>
<div class="doc-body">

Total distinct loss gaps detected.

</div>
</article>

<article class="doc-entry" id="v-sub-has-gap">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-has-gap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-sub-has-gap" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1382" title="View source at line 1382">Source</a></span></div>
<div class="doc-body">

Return `True` iff a loss gap is currently active (`rebuild-pos < hwm-pos`).

</div>
</article>

<article class="doc-entry" id="v-sub-hwm-position">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-hwm-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-sub-hwm-position" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1367" title="View source at line 1367">Source</a></span></div>
<div class="doc-body">

Highest water mark stream position received (`hwm-position`).

</div>
</article>

<article class="doc-entry" id="v-sub-is-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-sub-is-valid" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1314" title="View source at line 1314">Source</a></span></div>
<div class="doc-body">

Return `True` iff `sub` refers to a valid allocated subscription slab.

</div>
</article>

<article class="doc-entry" id="v-sub-msgs-delivered">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-msgs-delivered</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-sub-msgs-delivered" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1417" title="View source at line 1417">Source</a></span></div>
<div class="doc-body">

Total complete messages delivered strictly in order via `aeron-sub-poll`.

</div>
</article>

<article class="doc-entry" id="v-sub-naks-sent">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-naks-sent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-sub-naks-sent" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1407" title="View source at line 1407">Source</a></span></div>
<div class="doc-body">

Total `NAK` frames emitted.

</div>
</article>

<article class="doc-entry" id="v-sub-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a></code><span class="doc-sig-links"><a href="#v-sub-new" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1279" title="View source at line 1279">Source</a></span></div>
<div class="doc-body">

Allocate and initialize a 3-partition DMA-backed `AeronSubscription`.

</div>
</article>

<article class="doc-entry" id="v-sub-on-datagram">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-on-datagram</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-sub-on-datagram" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1501" title="View source at line 1501">Source</a></span></div>
<div class="doc-body">

Process an incoming UDP datagram (`SETUP`, `DATA`, `PAD`, or heartbeat)
at `buf-addr` (`buf-len` bytes) at monotonic timestamp `now-ns`.

</div>
</article>

<article class="doc-entry" id="v-sub-poll">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-poll</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-PollResult" title="net/aeron/transport.PollResult">PollResult</a></code><span class="doc-sig-links"><a href="#v-sub-poll" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1743" title="View source at line 1743">Source</a></span></div>
<div class="doc-body">

Poll the next strictly ordered, completely reassembled application message
from `sub` into `out-buf` (`out-cap` bytes). Returns `poll-ok == 1` when a
complete message was delivered, or `poll-ok == 0` when no contiguous message
is available yet.

</div>
</article>

<article class="doc-entry" id="v-sub-poll-control">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-poll-control</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-CtrlResult" title="net/aeron/transport.CtrlResult">CtrlResult</a></code><span class="doc-sig-links"><a href="#v-sub-poll-control" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1596" title="View source at line 1596">Source</a></span></div>
<div class="doc-body">

Poll the next outbound control frame (`NAK` for active gap after delay /
suppression timer, or `SM` flow-control window update) into `out-buf`
(`out-cap` bytes) at timestamp `now-ns`.

</div>
</article>

<article class="doc-entry" id="v-sub-rebuild-position">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-rebuild-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-sub-rebuild-position" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1362" title="View source at line 1362">Source</a></span></div>
<div class="doc-body">

Contiguous reassembled stream position (`rebuild-position`).

</div>
</article>

<article class="doc-entry" id="v-sub-set-nak-timers">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-set-nak-timers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-sub-set-nak-timers" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1333" title="View source at line 1333">Source</a></span></div>
<div class="doc-body">

Configure NAK initial delay and retry suppression timer in nanoseconds.

</div>
</article>

<article class="doc-entry" id="v-sub-set-sm-interval">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-set-sm-interval</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-sub-set-sm-interval" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1343" title="View source at line 1343">Source</a></span></div>
<div class="doc-body">

Configure periodic `SM` flow-control keepalive interval in nanoseconds.

</div>
</article>

<article class="doc-entry" id="v-sub-set-window">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-set-window</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-sub-set-window" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1351" title="View source at line 1351">Source</a></span></div>
<div class="doc-body">

Configure advertised receiver window length (clamped to `term-length / 2`).

</div>
</article>

<article class="doc-entry" id="v-sub-sms-sent">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-sms-sent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-sub-sms-sent" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1412" title="View source at line 1412">Source</a></span></div>
<div class="doc-body">

Total `SM` flow-control frames emitted.

</div>
</article>

<article class="doc-entry" id="v-sub-term-rotations">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-term-rotations</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/transport/#t-Subscription" title="net/aeron/transport.Subscription">Subscription</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sub-term-rotations" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/transport/source/#L1387" title="View source at line 1387">Source</a></span></div>
<div class="doc-body">

Total receive term rotations completed.

</div>
</article>
