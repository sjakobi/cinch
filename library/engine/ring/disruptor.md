# engine/ring/disruptor

Lock-free LMAX Disruptor ring buffer supporting both Single-Producer and Multi-Producer modes, linear `%1` `ClaimToken` publish obligations, `SequenceBarrier` gating cursors, and pluggable `WaitStrategy` (including SeqCst Dekker `AdaptivePark`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import engine/ring/disruptor</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/engine/ring/disruptor/source/">View source</a><a href="/packages/search/?q=%2Bengine/ring/disruptor">Search module</a><a href="/reference-sources/engine/ring/disruptor.cinch" download="disruptor.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [data/option](../../data/option.md), [engine/ring/spsc](spsc.md), [engine/types](../types.md), [prim/atomic](../../prim/atomic.md).

<details class="doc-notes"><summary>Module notes</summary>

Lock-free LMAX Disruptor ring buffer supporting both Single-Producer and
Multi-Producer modes, linear `%1` `ClaimToken` publish obligations,
`SequenceBarrier` gating cursors, and pluggable `WaitStrategy` (including
SeqCst Dekker `WaitAdaptivePark`).

Memory layout in DMA page (strict 128-byte cache-line isolation):
  * Offset   0: producer claim cursor (`I64` atomic, starts at 0)
  * Offset 128: single-producer published cursor (`I64`, starts at -1) + mode
  * Offset 256: consumer gating cursor (`I64` atomic, starts at -1)
  * Offset 384: `AdaptivePark` consumer-parked flag (`I64` SeqCst, 0/1)
  * Offset 512: `AdaptivePark` wake-signal flag (`I64` SeqCst, 0/1)
  * Offset 640: read-only metadata (`mask`, `cap`, `avail-off`, `slots-off`)
  * Offset 768: per-slot `available` sequence array (`cap * 8` bytes, init -1)
  * Offset `slots-off` (64B-aligned): contiguous array of `cap` 64-byte `MsgEnvelope`s

</details>

<details class="doc-synopsis"><summary>Synopsis (32 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-ClaimToken">ClaimToken</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ClaimToken</strong></code></li><li><a class="syn-name" href="#t-Disruptor">Disruptor</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Disruptor</strong></code></li><li><a class="syn-name" href="#t-ProducerMode">ProducerMode</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ProducerMode</strong></code></li><li><a class="syn-name" href="#t-SequenceBarrier">SequenceBarrier</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SequenceBarrier</strong></code></li><li><a class="syn-name" href="#t-WaitStrategy">WaitStrategy</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">WaitStrategy</strong></code></li><li><a class="syn-name" href="#v-barrier-min-gating">barrier-min-gating</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">barrier-min-gating</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-SequenceBarrier" title="engine/ring/disruptor.SequenceBarrier">SequenceBarrier</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-barrier-new">barrier-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">barrier-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-SequenceBarrier" title="engine/ring/disruptor.SequenceBarrier">SequenceBarrier</a></code></li><li><a class="syn-name" href="#v-barrier-wait-for">barrier-wait-for</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">barrier-wait-for</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-SequenceBarrier" title="engine/ring/disruptor.SequenceBarrier">SequenceBarrier</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-WaitStrategy" title="engine/ring/disruptor.WaitStrategy">WaitStrategy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-capacity">capacity</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-claim-blocking">claim-blocking</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">claim-blocking</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-WaitStrategy" title="engine/ring/disruptor.WaitStrategy">WaitStrategy</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ClaimToken" title="engine/ring/disruptor.ClaimToken">ClaimToken</a></code></li><li><a class="syn-name" href="#v-claim-seq-blocking">claim-seq-blocking</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">claim-seq-blocking</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-WaitStrategy" title="engine/ring/disruptor.WaitStrategy">WaitStrategy</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-claim-token-addr">claim-token-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">claim-token-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ClaimToken" title="engine/ring/disruptor.ClaimToken">ClaimToken</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ClaimToken" title="engine/ring/disruptor.ClaimToken">ClaimToken</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code></li><li><a class="syn-name" href="#v-claim-token-seq">claim-token-seq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">claim-token-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ClaimToken" title="engine/ring/disruptor.ClaimToken">ClaimToken</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ClaimToken" title="engine/ring/disruptor.ClaimToken">ClaimToken</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code></li><li><a class="syn-name" href="#v-claim-write-msg">claim-write-msg</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">claim-write-msg</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-MsgEnvelope" title="engine/types.MsgEnvelope">MsgEnvelope</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ClaimToken" title="engine/ring/disruptor.ClaimToken">ClaimToken</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ClaimToken" title="engine/ring/disruptor.ClaimToken">ClaimToken</a></code></li><li><a class="syn-name" href="#v-commit-consumer">commit-consumer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">commit-consumer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-consumer-cursor-addr">consumer-cursor-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">consumer-cursor-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-destroy">destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code></li><li><a class="syn-name" href="#v-from-raw">from-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a></code></li><li><a class="syn-name" href="#v-highest-published">highest-published</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">highest-published</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-is-available">is-available</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-available</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ProducerMode" title="engine/ring/disruptor.ProducerMode">ProducerMode</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a></code></li><li><a class="syn-name" href="#v-publish">publish</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">publish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ClaimToken" title="engine/ring/disruptor.ClaimToken">ClaimToken</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-publish-seq">publish-seq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">publish-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-published-cursor-addr">published-cursor-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">published-cursor-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-read-slot">read-slot</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-slot</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-MsgEnvelope" title="engine/types.MsgEnvelope">MsgEnvelope</a></code></li><li><a class="syn-name" href="#v-read-slot-into">read-slot-into</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-slot-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-slot-addr">slot-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">slot-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-try-claim">try-claim</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">try-claim</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ClaimToken" title="engine/ring/disruptor.ClaimToken">ClaimToken</a></code></li><li><a class="syn-name" href="#v-try-claim-seq">try-claim-seq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">try-claim-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-wait-strategy-pause">wait-strategy-pause</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wait-strategy-pause</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-WaitStrategy" title="engine/ring/disruptor.WaitStrategy">WaitStrategy</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-with-claim">with-claim</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-claim</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ClaimToken" title="engine/ring/disruptor.ClaimToken">ClaimToken</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-write-and-publish">write-and-publish</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-and-publish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-MsgEnvelope" title="engine/types.MsgEnvelope">MsgEnvelope</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ClaimToken" title="engine/ring/disruptor.ClaimToken">ClaimToken</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-ClaimToken">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ClaimToken</strong></code><span class="doc-sig-links"><a href="#t-ClaimToken" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L73" title="View source at line 73">Source</a></span></div>
<div class="doc-body">

Linear `%1` claim obligation returned by claiming a slot.
Must be consumed exactly once by `disruptor-publish` or
`disruptor-write-and-publish` (optionally threaded through
`claim-write-msg`).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ClaimToken"><code><strong class="tok-constructor">ClaimToken</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ClaimToken" title="engine/ring/disruptor.ClaimToken">ClaimToken</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">claim-seq</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><code><span class="tok-variable">claim-slot-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><code><span class="tok-variable">claim-ring-base</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><code><span class="tok-variable">claim-ring-mask</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><code><span class="tok-variable">claim-mode</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Disruptor">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Disruptor</strong></code><span class="doc-sig-links"><a href="#t-Disruptor" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L61" title="View source at line 61">Source</a></span></div>
<div class="doc-body">

Handle to a DMA-backed LMAX Disruptor.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Disruptor"><code><strong class="tok-constructor">Disruptor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">base</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><code><span class="tok-variable">mask</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><code><span class="tok-variable">cap</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><code><span class="tok-variable">slots-off</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><code><span class="tok-variable">mode</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><code><span class="tok-variable">bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ProducerMode">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ProducerMode</strong></code><span class="doc-sig-links"><a href="#t-ProducerMode" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L56" title="View source at line 56">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Single"><code><strong class="tok-constructor">Single</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ProducerMode" title="engine/ring/disruptor.ProducerMode">ProducerMode</a></code></li><li id="k-Multi"><code><strong class="tok-constructor">Multi</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ProducerMode" title="engine/ring/disruptor.ProducerMode">ProducerMode</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SequenceBarrier">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SequenceBarrier</strong></code><span class="doc-sig-links"><a href="#t-SequenceBarrier" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L88" title="View source at line 88">Source</a></span></div>
<div class="doc-body">

Upstream gating barrier tracking the minimum sequence across one or more
upstream atomic `I64` cursor addresses in addition to slot availability.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SequenceBarrier"><code><strong class="tok-constructor">SequenceBarrier</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-SequenceBarrier" title="engine/ring/disruptor.SequenceBarrier">SequenceBarrier</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">barrier-disruptor</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a></code></li><li><code><span class="tok-variable">barrier-gating-addrs</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-WaitStrategy">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">WaitStrategy</strong></code><span class="doc-sig-links"><a href="#t-WaitStrategy" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L81" title="View source at line 81">Source</a></span></div>
<div class="doc-body">

Consumer wait strategy for `barrier-wait-for` and blocking claims.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-BusySpin"><code><strong class="tok-constructor">BusySpin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-WaitStrategy" title="engine/ring/disruptor.WaitStrategy">WaitStrategy</a></code></li><li id="k-YieldSpin"><code><strong class="tok-constructor">YieldSpin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-WaitStrategy" title="engine/ring/disruptor.WaitStrategy">WaitStrategy</a></code></li><li id="k-AdaptivePark"><code><strong class="tok-constructor">AdaptivePark</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-WaitStrategy" title="engine/ring/disruptor.WaitStrategy">WaitStrategy</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-barrier-min-gating">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">barrier-min-gating</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-SequenceBarrier" title="engine/ring/disruptor.SequenceBarrier">SequenceBarrier</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-barrier-min-gating" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L434" title="View source at line 434">Source</a></span></div>
<div class="doc-body">

Compute the minimum sequence across all upstream gating cursors, bounded
above by `ceiling`.

</div>
</article>

<article class="doc-entry" id="v-barrier-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">barrier-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-SequenceBarrier" title="engine/ring/disruptor.SequenceBarrier">SequenceBarrier</a></code><span class="doc-sig-links"><a href="#v-barrier-new" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L421" title="View source at line 421">Source</a></span></div>
<div class="doc-body">

Create a `SequenceBarrier` tracking `gating-addrs` (upstream atomic
`I64` cursor addresses) on `d`. Pass `Nil` for a top-level consumer that
gates directly on producer slot publication.

</div>
</article>

<article class="doc-entry" id="v-barrier-wait-for">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">barrier-wait-for</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-SequenceBarrier" title="engine/ring/disruptor.SequenceBarrier">SequenceBarrier</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-WaitStrategy" title="engine/ring/disruptor.WaitStrategy">WaitStrategy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-barrier-wait-for" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L514" title="View source at line 514">Source</a></span></div>
<div class="doc-body">

Wait according to `strat` until `target-seq` is both published in the
Disruptor and cleared by all upstream gating cursors in `b`. Returns the
highest contiguous available sequence `>= target-seq`.

</div>
</article>

<article class="doc-entry" id="v-capacity">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-capacity" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L158" title="View source at line 158">Source</a></span></div>
<div class="doc-body">

Capacity in `MsgEnvelope` slots.

</div>
</article>

<article class="doc-entry" id="v-claim-blocking">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">claim-blocking</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-WaitStrategy" title="engine/ring/disruptor.WaitStrategy">WaitStrategy</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ClaimToken" title="engine/ring/disruptor.ClaimToken">ClaimToken</a></code><span class="doc-sig-links"><a href="#v-claim-blocking" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L317" title="View source at line 317">Source</a></span></div>
<div class="doc-body">

Blocking claim returning a `ClaimToken` via `atomic-fetch-add-acqrel-i64`.

</div>
</article>

<article class="doc-entry" id="v-claim-seq-blocking">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">claim-seq-blocking</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-WaitStrategy" title="engine/ring/disruptor.WaitStrategy">WaitStrategy</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-claim-seq-blocking" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L296" title="View source at line 296">Source</a></span></div>
<div class="doc-body">

Blocking LMAX Disruptor claim: atomically reserves the next sequence with
`atomic-fetch-add-acqrel-i64` (multi-producer) or relaxed increment
(single-producer), then waits with `strat` until the gating consumer frees
the slot (`seq - cons <= cap`). Zero heap allocation.

</div>
</article>

<article class="doc-entry" id="v-claim-token-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">claim-token-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ClaimToken" title="engine/ring/disruptor.ClaimToken">ClaimToken</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ClaimToken" title="engine/ring/disruptor.ClaimToken">ClaimToken</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code><span class="doc-sig-links"><a href="#v-claim-token-addr" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L336" title="View source at line 336">Source</a></span></div>
<div class="doc-body">

Inspect the claimed slot raw address, returning the linear token untouched.

</div>
</article>

<article class="doc-entry" id="v-claim-token-seq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">claim-token-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ClaimToken" title="engine/ring/disruptor.ClaimToken">ClaimToken</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ClaimToken" title="engine/ring/disruptor.ClaimToken">ClaimToken</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code><span class="doc-sig-links"><a href="#v-claim-token-seq" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L331" title="View source at line 331">Source</a></span></div>
<div class="doc-body">

Inspect the claimed sequence number, returning the linear token untouched.

</div>
</article>

<article class="doc-entry" id="v-claim-write-msg">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">claim-write-msg</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-MsgEnvelope" title="engine/types.MsgEnvelope">MsgEnvelope</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ClaimToken" title="engine/ring/disruptor.ClaimToken">ClaimToken</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ClaimToken" title="engine/ring/disruptor.ClaimToken">ClaimToken</a></code><span class="doc-sig-links"><a href="#v-claim-write-msg" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L342" title="View source at line 342">Source</a></span></div>
<div class="doc-body">

Write a 64-byte `MsgEnvelope` into the claimed slot, threading the linear
`ClaimToken %1` forward to `disruptor-publish`.

</div>
</article>

<article class="doc-entry" id="v-commit-consumer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">commit-consumer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-commit-consumer" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L414" title="View source at line 414">Source</a></span></div>
<div class="doc-body">

Advance the consumer gating cursor to `seq` with `release` ordering,
freeing slots up through `seq` for producer reuse.

</div>
</article>

<article class="doc-entry" id="v-consumer-cursor-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">consumer-cursor-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-consumer-cursor-addr" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L146" title="View source at line 146">Source</a></span></div>
<div class="doc-body">

Address of the Disruptor's atomic consumer gating cursor (`I64`).

</div>
</article>

<article class="doc-entry" id="v-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code><span class="doc-sig-links"><a href="#v-destroy" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L221" title="View source at line 221">Source</a></span></div>
<div class="doc-body">

Unmap the DMA slab owned by `d`.

</div>
</article>

<article class="doc-entry" id="v-from-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a></code><span class="doc-sig-links"><a href="#v-from-raw" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L211" title="View source at line 211">Source</a></span></div>
<div class="doc-body">

Reconstruct an unboxed `Disruptor` handle from an initialized DMA slab
address on a pinned worker thread. Zero heap allocation.

</div>
</article>

<article class="doc-entry" id="v-highest-published">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">highest-published</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-highest-published" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L390" title="View source at line 390">Source</a></span></div>
<div class="doc-body">

Scan forward from `next-seq` up to `up-to` (inclusive) and return the
highest contiguous published sequence (or `next-seq - 1` if `next-seq` is
not yet published).

</div>
</article>

<article class="doc-entry" id="v-is-available">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-available</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-available" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L382" title="View source at line 382">Source</a></span></div>
<div class="doc-body">

True iff `seq` has been published (release-acquire on per-slot
`available` sequence buffer). Consumers never observe unpublished slots
even under out-of-order multi-producer publishing.

</div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ProducerMode" title="engine/ring/disruptor.ProducerMode">ProducerMode</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L179" title="View source at line 179">Source</a></span></div>
<div class="doc-body">

Allocate a new DMA-backed Disruptor with power-of-two capacity `cap >= 2`.

</div>
</article>

<article class="doc-entry" id="v-publish">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">publish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ClaimToken" title="engine/ring/disruptor.ClaimToken">ClaimToken</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-publish" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L363" title="View source at line 363">Source</a></span></div>
<div class="doc-body">

Linearly consume a `ClaimToken %1` and publish its slot to consumers.
Dropping a `ClaimToken %1` without calling `disruptor-publish` is rejected
at compile time.

</div>
</article>

<article class="doc-entry" id="v-publish-seq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">publish-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-publish-seq" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L350" title="View source at line 350">Source</a></span></div>
<div class="doc-body">

Publish a sequence number (release store into per-slot `available` buffer
+ SeqCst Dekker wakeup check for `WaitAdaptivePark` consumers). Zero alloc.

</div>
</article>

<article class="doc-entry" id="v-published-cursor-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">published-cursor-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-published-cursor-addr" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L152" title="View source at line 152">Source</a></span></div>
<div class="doc-body">

Address of the Disruptor's single-producer published cursor (`I64`).

</div>
</article>

<article class="doc-entry" id="v-read-slot">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-slot</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-MsgEnvelope" title="engine/types.MsgEnvelope">MsgEnvelope</a></code><span class="doc-sig-links"><a href="#v-read-slot" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L403" title="View source at line 403">Source</a></span></div>
<div class="doc-body">

Read the 64-byte `MsgEnvelope` from a published slot `seq`.

</div>
</article>

<article class="doc-entry" id="v-read-slot-into">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-slot-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-read-slot-into" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L408" title="View source at line 408">Source</a></span></div>
<div class="doc-body">

Copy the 64-byte `MsgEnvelope` from a published slot `seq` into raw
address `dst-addr`. Zero heap allocation.

</div>
</article>

<article class="doc-entry" id="v-slot-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">slot-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-slot-addr" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L138" title="View source at line 138">Source</a></span></div>
<div class="doc-body">

Compute the raw 64-byte slot address for `seq`.

</div>
</article>

<article class="doc-entry" id="v-try-claim">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">try-claim</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ClaimToken" title="engine/ring/disruptor.ClaimToken">ClaimToken</a></code><span class="doc-sig-links"><a href="#v-try-claim" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L310" title="View source at line 310">Source</a></span></div>
<div class="doc-body">

Non-blocking claim returning `Option ClaimToken`.

</div>
</article>

<article class="doc-entry" id="v-try-claim-seq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">try-claim-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-try-claim-seq" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L251" title="View source at line 251">Source</a></span></div>
<div class="doc-body">

Zero-allocation non-blocking claim returning the claimed sequence `>= 0`,
or `-1` if the ring is full (`seq - cons-cursor >= cap`).
Single-producer uses relaxed cursor update; Multi-producer uses a lock-free
`acq_rel` CAS loop so producers never overshoot the gating consumer.

</div>
</article>

<article class="doc-entry" id="v-wait-strategy-pause">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wait-strategy-pause</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-WaitStrategy" title="engine/ring/disruptor.WaitStrategy">WaitStrategy</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-wait-strategy-pause" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L237" title="View source at line 237">Source</a></span></div>
<div class="doc-body">

Execute one backoff step for `strat` (used by spin loops).

</div>
</article>

<article class="doc-entry" id="v-with-claim">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-claim</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ClaimToken" title="engine/ring/disruptor.ClaimToken">ClaimToken</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-with-claim" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L325" title="View source at line 325">Source</a></span></div>
<div class="doc-body">

Scoped linear claim combinator: passes the claimed `ClaimToken %1` into
`body`, so forgetting to publish (or double-publishing) inside `body` is a
compile-time `%1` linearity error.

</div>
</article>

<article class="doc-entry" id="v-write-and-publish">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-and-publish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-Disruptor" title="engine/ring/disruptor.Disruptor">Disruptor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-MsgEnvelope" title="engine/types.MsgEnvelope">MsgEnvelope</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/disruptor/#t-ClaimToken" title="engine/ring/disruptor.ClaimToken">ClaimToken</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-write-and-publish" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/disruptor/source/#L368" title="View source at line 368">Source</a></span></div>
<div class="doc-body">

Write `msg` into the claimed slot and linearly publish `ClaimToken %1`.

</div>
</article>
