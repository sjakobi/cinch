# consensus/vsr/replica

Zero-allocation (`#[no-alloc]` hot-path) Deterministic Viewstamped Replication Revisited (Liskov & Cowling 2012) Replica State Machine (`consensus/vsr/replica`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import consensus/vsr/replica</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/consensus/vsr/replica/source/">View source</a><a href="/packages/search/?q=%2Bconsensus/vsr/replica">Search module</a><a href="/reference-sources/consensus/vsr/replica.cinch" download="replica.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [consensus/vsr/protocol](protocol.md), [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [data/mutable/var](../../data/mutable/var.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [engine/types](../../engine/types.md), [prim/atomic](../../prim/atomic.md), [store/wal/engine](../../store/wal/engine.md), [store/wal/format](../../store/wal/format.md).

<details class="doc-notes"><summary>Module notes</summary>

Zero-allocation (`#[no-alloc]` hot-path) Deterministic Viewstamped
Replication Revisited (Liskov & Cowling 2012) Replica State Machine
(`Consensus.Vsr.Replica`).

Designed for strict JPL / TigerBeetle-style static memory determinism:
  * Backed by a single pre-allocated 4 KiB-aligned DMA slab (`engine-dma-alloc`)
    partitioned into a 4 KiB state header, a flat power-of-two DMA log ring,
    a `DoViewChange` candidate log staging ring, a 32-slot DMA outbound wire
    ring, and an 8 KiB serialization scratch buffer.
  * Zero heap allocations and zero atomic reference-counting traffic across
    all hot-path transitions (`vsr-replica-on-client-op`, `vsr-replica-on-msg`,
    `vsr-replica-on-tick`, `vsr-replica-poll-outbox`).
  * Full VSR protocol fidelity:
      - Normal replication (`Prepare` -> `PrepareOk` quorum -> `Commit`)
      - Gap repair (`RequestPrepare` -> targeted `Prepare` retransmission)
      - View Change (`StartViewChange` -> `DoViewChange` selecting highest
        `(normal-view, op-num)` + `max(commit-num)` -> `StartView`)
      - Durable `Store.Wal.Engine` persistence & crash recovery
        (`vsr-replica-persist-op`, `vsr-replica-recover-from-wal`, `Recovery`)
  * Transport-agnostic step API so the exact same `VsrReplica` runs unmodified
    inside `Engine.Sim` deterministic chaos clusters and over live
    `Engine.Reactor` UDP/TCP sockets.

</details>

<details class="doc-synopsis"><summary>Synopsis (45 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-LogEntryMeta">LogEntryMeta</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">LogEntryMeta</strong></code></li><li><a class="syn-name" href="#t-OutMsg">OutMsg</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">OutMsg</strong></code></li><li><a class="syn-name" href="#t-Replica">Replica</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Replica</strong></code></li><li><a class="syn-name" href="#v-bad-crc-count">bad-crc-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bad-crc-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-cluster-id">cluster-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cluster-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-cluster-size">cluster-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cluster-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-commit-num">commit-num</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">commit-num</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-crash-and-reset">crash-and-reset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">crash-and-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-destroy">destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-enter-recovering">enter-recovering</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">enter-recovering</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-id">id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-is-primary">is-primary</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-primary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-valid">is-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-log-entry-hash">log-entry-hash</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">log-entry-hash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-log-entry-len">log-entry-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">log-entry-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-log-entry-meta">log-entry-meta</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">log-entry-meta</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-LogEntryMeta" title="consensus/vsr/replica.LogEntryMeta">LogEntryMeta</a></code></li><li><a class="syn-name" href="#v-log-entry-view">log-entry-view</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">log-entry-view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-log-slot-stride">log-slot-stride</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">log-slot-stride</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-max-op-payload">max-op-payload</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-op-payload</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-msgs-rx">msgs-rx</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">msgs-rx</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-msgs-tx">msgs-tx</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">msgs-tx</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a></code></li><li><a class="syn-name" href="#v-normal-view">normal-view</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">normal-view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-on-client-op">on-client-op</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">on-client-op</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-on-msg">on-msg</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">on-msg</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-on-tick">on-tick</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">on-tick</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-op-num">op-num</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">op-num</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-outbox-count">outbox-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">outbox-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-outbox-slot-bytes">outbox-slot-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">outbox-slot-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-outbox-slots">outbox-slots</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">outbox-slots</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-persist-op">persist-op</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">persist-op</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-poll-outbox">poll-outbox</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">poll-outbox</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-OutMsg" title="consensus/vsr/replica.OutMsg">OutMsg</a></code></li><li><a class="syn-name" href="#v-read-log-payload">read-log-payload</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-log-payload</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-recover-from-wal">recover-from-wal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">recover-from-wal</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-RecoveryReport" title="store/wal/engine.RecoveryReport">RecoveryReport</a></code></li><li><a class="syn-name" href="#v-repair-reqs">repair-reqs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">repair-reqs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-reset">reset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-set-timeouts">set-timeouts</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">set-timeouts</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-status">status</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-step-bad-msg">step-bad-msg</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-bad-msg</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-step-ignored">step-ignored</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-ignored</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-step-not-primary">step-not-primary</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-not-primary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-step-ok">step-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-step-view-changed">step-view-changed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-view-changed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-vc-count">vc-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">vc-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-view">view</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-LogEntryMeta">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">LogEntryMeta</strong></code><span class="doc-sig-links"><a href="#t-LogEntryMeta" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L460" title="View source at line 460">Source</a></span></div>
<div class="doc-body">

Unboxed metadata for one log entry slot in `VsrReplica`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-LogEntryMeta"><code><strong class="tok-constructor">LogEntryMeta</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-LogEntryMeta" title="consensus/vsr/replica.LogEntryMeta">LogEntryMeta</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">op</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Operation index (0 if slot empty or mismatched).</div></li><li><code><span class="tok-variable">view</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">View in which this log entry was prepared.</div></li><li><code><span class="tok-variable">hash</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Deterministic 64-bit payload digest (vsr-payload-hash-raw).</div></li><li><code><span class="tok-variable">payload-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Payload length in bytes (&lt;= 96).</div></li><li><code><span class="tok-variable">ok-mask</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Bitmask of replicas that have acknowledged PrepareOk for this op.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-OutMsg">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">OutMsg</strong></code><span class="doc-sig-links"><a href="#t-OutMsg" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L446" title="View source at line 446">Source</a></span></div>
<div class="doc-body">

Unboxed result returned by `vsr-replica-poll-outbox`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-OutMsg"><code><strong class="tok-constructor">OutMsg</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-OutMsg" title="consensus/vsr/replica.OutMsg">OutMsg</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">out-dest</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Destination replica identifier (0..cluster-size-1).</div></li><li><code><span class="tok-variable">out-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Encoded wire message length in bytes (0 if outbox empty).</div></li><li><code><span class="tok-variable">out-kind</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">VSR message kind (1..10, or 0 if empty).</div></li><li><code><span class="tok-variable">out-ok</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">1 if an outbound message was popped, 0 if outbox was empty.</div></li><li><code><span class="tok-variable">out-pad</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><div class="doc-child-prose">Reserved zero padding.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Replica">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Replica</strong></code><span class="doc-sig-links"><a href="#t-Replica" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L426" title="View source at line 426">Source</a></span></div>
<div class="doc-body">

Unboxed handle to a flat DMA-backed deterministic VSR replica.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Replica"><code><strong class="tok-constructor">Replica</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">hdr-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the 4 KiB DMA state header slab.</div></li><li><code><span class="tok-variable">log-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the flat DMA log ring (rep-log-cap 128 bytes).</div></li><li><code><span class="tok-variable">dvc-log-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the DoViewChange candidate log staging ring.</div></li><li><code><span class="tok-variable">outbox-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the 32-slot DMA outbound wire ring (32 8192 bytes).</div></li><li><code><span class="tok-variable">scratch-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the 8 KiB serialization / WAL scratch buffer.</div></li><li><code><span class="tok-variable">slab-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Total allocated contiguous DMA slab size in bytes (for engine-dma-free).</div></li><li><code><span class="tok-variable">log-cap</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Power-of-two capacity of the flat log ring (&gt;= 16).</div></li><li><code><span class="tok-variable">pad</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Reserved zero padding for 8-byte alignment.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-bad-crc-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bad-crc-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-bad-crc-count" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L711" title="View source at line 711">Source</a></span></div>
<div class="doc-body">

Return cumulative malformed or CRC32C-tampered inbound frames rejected.

</div>
</article>

<article class="doc-entry" id="v-cluster-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cluster-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-cluster-id" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L635" title="View source at line 635">Source</a></span></div>
<div class="doc-body">

Return the logical cluster identifier.

</div>
</article>

<article class="doc-entry" id="v-cluster-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cluster-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-cluster-size" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L629" title="View source at line 629">Source</a></span></div>
<div class="doc-body">

Return the configured cluster size (`3`, `5`, etc.).

</div>
</article>

<article class="doc-entry" id="v-commit-num">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">commit-num</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-commit-num" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L665" title="View source at line 665">Source</a></span></div>
<div class="doc-body">

Return highest committed log operation index (`<= op-num`).

</div>
</article>

<article class="doc-entry" id="v-crash-and-reset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">crash-and-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-crash-and-reset" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L602" title="View source at line 602">Source</a></span></div>
<div class="doc-body">

Wipe volatile replica state to simulate an abrupt process crash before
WAL recovery (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-destroy" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L572" title="View source at line 572">Source</a></span></div>
<div class="doc-body">

Unmap the replica's contiguous DMA slab. Idempotent.

</div>
</article>

<article class="doc-entry" id="v-enter-recovering">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">enter-recovering</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-enter-recovering" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L1196" title="View source at line 1196">Source</a></span></div>
<div class="doc-body">

Put replica into `VsrRecovering` status and broadcast `Recovery` to all peers (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-id" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L623" title="View source at line 623">Source</a></span></div>
<div class="doc-body">

Return this replica's identifier (`0..cluster-size-1`).

</div>
</article>

<article class="doc-entry" id="v-is-primary">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-primary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-primary" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L671" title="View source at line 671">Source</a></span></div>
<div class="doc-body">

Return `True` iff this replica is the designated primary for its current view.

</div>
</article>

<article class="doc-entry" id="v-is-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-valid" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L485" title="View source at line 485">Source</a></span></div>
<div class="doc-body">

Return `True` iff `rep` points to a live, non-destroyed DMA replica slab.

</div>
</article>

<article class="doc-entry" id="v-log-entry-hash">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">log-entry-hash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-log-entry-hash" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L756" title="View source at line 756">Source</a></span></div>
<div class="doc-body">

Return 64-bit payload digest stored at log index `op` (`0` if absent).

</div>
</article>

<article class="doc-entry" id="v-log-entry-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">log-entry-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-log-entry-len" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L772" title="View source at line 772">Source</a></span></div>
<div class="doc-body">

Return payload byte length stored at log index `op` (`0` if absent).

</div>
</article>

<article class="doc-entry" id="v-log-entry-meta">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">log-entry-meta</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-LogEntryMeta" title="consensus/vsr/replica.LogEntryMeta">LogEntryMeta</a></code><span class="doc-sig-links"><a href="#v-log-entry-meta" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L739" title="View source at line 739">Source</a></span></div>
<div class="doc-body">

Return metadata for log entry `op` (with `ent-op == 0` if missing or overwritten).

</div>
</article>

<article class="doc-entry" id="v-log-entry-view">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">log-entry-view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-log-entry-view" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L764" title="View source at line 764">Source</a></span></div>
<div class="doc-body">

Return prepare view stored at log index `op` (`0` if absent).

</div>
</article>

<article class="doc-entry" id="v-log-slot-stride">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">log-slot-stride</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-log-slot-stride" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L112" title="View source at line 112">Source</a></span></div>
<div class="doc-body">

Fixed DMA byte stride per log ring entry (`128` bytes = 32B meta + 96B payload).

</div>
</article>

<article class="doc-entry" id="v-max-op-payload">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-op-payload</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-max-op-payload" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L106" title="View source at line 106">Source</a></span></div>
<div class="doc-body">

Maximum client command payload size per VSR log entry (`96` bytes).

</div>
</article>

<article class="doc-entry" id="v-msgs-rx">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">msgs-rx</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-msgs-rx" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L687" title="View source at line 687">Source</a></span></div>
<div class="doc-body">

Return cumulative valid inbound wire messages processed.

</div>
</article>

<article class="doc-entry" id="v-msgs-tx">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">msgs-tx</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-msgs-tx" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L693" title="View source at line 693">Source</a></span></div>
<div class="doc-body">

Return cumulative outbound wire messages enqueued.

</div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L542" title="View source at line 542">Source</a></span></div>
<div class="doc-body">

Allocate and initialize a deterministic flat-DMA `VsrReplica` for
`replica-id` in a cluster of `cluster-size` (`1..32`, typically `3` or `5`),
`cluster-id`, and power-of-two `log-cap` (`>= 16`, e.g. `256` or `512`).
Returns an invalid sentinel (`vsr-replica-is-valid == False`) on bad arguments
or DMA allocation failure.

</div>
</article>

<article class="doc-entry" id="v-normal-view">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">normal-view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-normal-view" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L653" title="View source at line 653">Source</a></span></div>
<div class="doc-body">

Return highest view in which this replica operated in `VsrNormal` status.

</div>
</article>

<article class="doc-entry" id="v-on-client-op">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">on-client-op</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-on-client-op" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L1141" title="View source at line 1141">Source</a></span></div>
<div class="doc-body">

Submit a client command (`payload-len <= 96` bytes at `payload-addr`) to
this replica (`#[no-alloc]`).
If this replica is `Normal` primary, assigns `op-num + 1`, writes the entry
into the DMA log ring, broadcasts `Prepare` to all peers, and returns the
assigned `op` (`> 0`). Otherwise returns `0`.

</div>
</article>

<article class="doc-entry" id="v-on-msg">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">on-msg</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-on-msg" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L1473" title="View source at line 1473">Source</a></span></div>
<div class="doc-body">

Process one inbound CRC32C-authenticated VSR wire frame at `msg-addr`
(`msg-len` bytes) at logical clock `now-tick` (`#[no-alloc]`).
Rejects truncated, bad-magic, bad-version, bad-kind, or CRC32C-tampered
packets with `vsr-step-bad-msg`.

</div>
</article>

<article class="doc-entry" id="v-on-tick">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">on-tick</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-on-tick" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L1530" title="View source at line 1530">Source</a></span></div>
<div class="doc-body">

Advance replica timers at logical clock `now-tick` (`#[no-alloc]`):
  * `Normal` primary: emits periodic `Commit` heartbeats or retransmits
    uncommitted `Prepare` entries.
  * `Normal` backup: initiates `StartViewChange(view + 1)` if primary
    silence reaches `election-timeout`.
  * `ViewChange`: escalates to `view + 1` after `vc-timeout`, or rebroadcasts
    `StartViewChange` / `DoViewChange` every `heartbeat-interval`.
  * `Recovering`: rebroadcasts `Recovery` every `heartbeat-interval`.

</div>
</article>

<article class="doc-entry" id="v-op-num">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">op-num</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-op-num" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L659" title="View source at line 659">Source</a></span></div>
<div class="doc-body">

Return highest log operation index currently stored on this replica.

</div>
</article>

<article class="doc-entry" id="v-outbox-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">outbox-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-outbox-count" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L681" title="View source at line 681">Source</a></span></div>
<div class="doc-body">

Return number of queued outbound wire messages awaiting poll.

</div>
</article>

<article class="doc-entry" id="v-outbox-slot-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">outbox-slot-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-outbox-slot-bytes" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L124" title="View source at line 124">Source</a></span></div>
<div class="doc-body">

Fixed byte stride per outbox ring slot (`8192` bytes = 16B meta + 8176B wire frame).

</div>
</article>

<article class="doc-entry" id="v-outbox-slots">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">outbox-slots</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-outbox-slots" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L118" title="View source at line 118">Source</a></span></div>
<div class="doc-body">

Number of slots in each replica's flat DMA outbox ring (`32`, power of two).

</div>
</article>

<article class="doc-entry" id="v-persist-op">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">persist-op</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-persist-op" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L1582" title="View source at line 1582">Source</a></span></div>
<div class="doc-body">

Persist log entry `op` from `rep` into a 4 KiB-aligned `Store.Wal.Engine`
(`wal-append-dma` + `wal-group-commit`) so it survives power-loss crashes.
Returns `Ok durable-lsn` on success.

</div>
</article>

<article class="doc-entry" id="v-poll-outbox">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">poll-outbox</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-OutMsg" title="consensus/vsr/replica.OutMsg">OutMsg</a></code><span class="doc-sig-links"><a href="#v-poll-outbox" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L853" title="View source at line 853">Source</a></span></div>
<div class="doc-body">

Pop the next queued outbound VSR wire frame from `rep` into `dst` (`dst-cap`
bytes), returning `VsrOutMsg` with `out-ok == 1` on success or `0` if empty.

</div>
</article>

<article class="doc-entry" id="v-read-log-payload">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-log-payload</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-read-log-payload" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L780" title="View source at line 780">Source</a></span></div>
<div class="doc-body">

Copy stored payload bytes of log entry `op` into `dst` (up to `dst-cap`),
returning copied byte count (`0` if absent).

</div>
</article>

<article class="doc-entry" id="v-recover-from-wal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">recover-from-wal</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-RecoveryReport" title="store/wal/engine.RecoveryReport">RecoveryReport</a></code><span class="doc-sig-links"><a href="#v-recover-from-wal" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L1606" title="View source at line 1606">Source</a></span></div>
<div class="doc-body">

Recover a crashed `VsrReplica`'s durable log entries, view, `normal-view`,
`op-num`, and `commit-num` from `Store.Wal.Engine` segment `fd`, discarding
any torn tail blocks via CRC32C hash-chain validation.

</div>
</article>

<article class="doc-entry" id="v-repair-reqs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">repair-reqs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-repair-reqs" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L705" title="View source at line 705">Source</a></span></div>
<div class="doc-body">

Return cumulative `RequestPrepare` gap-repair requests emitted.

</div>
</article>

<article class="doc-entry" id="v-reset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-reset" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L587" title="View source at line 587">Source</a></span></div>
<div class="doc-body">

Reset a live replica to initial `Normal` view-0 empty-log state in-place
with zero heap allocations (`#[no-alloc]`), ideal for multi-seed DST reuse.

</div>
</article>

<article class="doc-entry" id="v-set-timeouts">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">set-timeouts</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-set-timeouts" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L609" title="View source at line 609">Source</a></span></div>
<div class="doc-body">

Configure heartbeat interval, primary election timeout, and view-change
escalation timeout in simulation/clock ticks (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-status">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-status" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L641" title="View source at line 641">Source</a></span></div>
<div class="doc-body">

Return replica status code (`0=Normal`, `1=ViewChange`, `2=Recovering`).

</div>
</article>

<article class="doc-entry" id="v-step-bad-msg">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-bad-msg</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-step-bad-msg" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L154" title="View source at line 154">Source</a></span></div>
<div class="doc-body">

Step status: incoming frame failed magic/version/kind/CRC32C validation (`2`).

</div>
</article>

<article class="doc-entry" id="v-step-ignored">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-ignored</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-step-ignored" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L148" title="View source at line 148">Source</a></span></div>
<div class="doc-body">

Step status: stale or non-applicable message ignored (`1`).

</div>
</article>

<article class="doc-entry" id="v-step-not-primary">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-not-primary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-step-not-primary" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L160" title="View source at line 160">Source</a></span></div>
<div class="doc-body">

Step status: rejected client op because replica is not `Normal` primary (`3`).

</div>
</article>

<article class="doc-entry" id="v-step-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-step-ok" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L142" title="View source at line 142">Source</a></span></div>
<div class="doc-body">

Step status: event processed normally (`0`).

</div>
</article>

<article class="doc-entry" id="v-step-view-changed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-view-changed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-step-view-changed" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L166" title="View source at line 166">Source</a></span></div>
<div class="doc-body">

Step status: replica transitioned view or view-change status (`4`).

</div>
</article>

<article class="doc-entry" id="v-vc-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">vc-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-vc-count" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L699" title="View source at line 699">Source</a></span></div>
<div class="doc-body">

Return cumulative view-change transitions initiated or joined.

</div>
</article>

<article class="doc-entry" id="v-view">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/replica/#t-Replica" title="consensus/vsr/replica.Replica">Replica</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-view" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/replica/source/#L647" title="View source at line 647">Source</a></span></div>
<div class="doc-body">

Return current view number (monotonically non-decreasing).

</div>
</article>
