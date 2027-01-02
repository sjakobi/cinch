# store/wal/engine

Zero-allocation (`#[no-alloc]` hot-path) 4 KiB-aligned `O_DIRECT` / `F_NOCACHE` Group-Commit Write-Ahead Log engine (`store/wal/engine`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import store/wal/engine</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/store/wal/engine/source/">View source</a><a href="/packages/search/?q=%2Bstore/wal/engine">Search module</a><a href="/reference-sources/store/wal/engine.cinch" download="engine.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [engine/mem/dma-pool](../../engine/mem/dma-pool.md), [engine/reactor/darwin](../../engine/reactor/darwin.md), [engine/sim](../../engine/sim.md), [engine/types](../../engine/types.md), [prim/atomic](../../prim/atomic.md), [store/wal/format](format.md).

<details class="doc-notes"><summary>Module notes</summary>

Zero-allocation (`#[no-alloc]` hot-path) 4 KiB-aligned `O_DIRECT` /
`F_NOCACHE` Group-Commit Write-Ahead Log engine (`Store.Wal.Engine`).

Built over `Engine.Mem.DmaPool` and `Store.Wal.Format`, with a clean
`WalDiskOps` abstraction so the EXACT SAME group-commit, segment-rotation,
and crash-recovery engine executes unmodified against:
  * **Live macOS direct disk** (`Engine.Reactor.Darwin` `F_NOCACHE`
    `darwin-open-direct`, `darwin-pwrite-dma`, `darwin-pread-dma`,
    `darwin-fsync-fd`) with Linux `O_DIRECT`-compatible 4 KiB alignment;
  * **Deterministic Simulation Disk** (`Engine.Sim` fault-injecting virtual
    disks with volatile write cache, power-loss crash wipe, 512B/4 KiB torn
    sectors, and silent bit-flips);
  * **Generic `Engine.Types.ReactorOps`** (`OpWriteDirect` / `OpReadDirect` /
    `OpFsync`) for zero-drift reactor integration.

Core durability & zero-allocation guarantees:
  * `wal-append-dma` stages records into a 4 KiB-aligned DMA batch buffer
    with 0 heap allocations and 0 atomic RC ops, assigning monotonic LSNs and
    chaining LRAT-verified Castagnoli CRC32C checksums across every record.
  * `wal-group-commit` pads the batch to a strict 4 KiB boundary, rotates
    segments when `segment-size` would be exceeded, issues ONE 4 KiB-aligned
    write + ONE `fsync`, and advances `durable-lsn` ONLY AFTER `fsync`
    returns `IoOk`. Previously committed blocks are immutable forever.
  * `wal-recover` / `wal-recover-with` validates the 4096-byte segment header
    and scans 4 KiB blocks atomically (two-pass verify-then-replay), cleanly
    discarding any torn/corrupted tail block while restoring exact
    `durable-lsn`, `chain-crc`, and 4 KiB `write-offset` for continued writes.

</details>

<details class="doc-synopsis"><summary>Synopsis (31 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-DiskOps">DiskOps</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DiskOps</strong> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>)</code></li><li><a class="syn-name" href="#t-Engine">Engine</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Engine</strong></code></li><li><a class="syn-name" href="#t-RecoveryReport">RecoveryReport</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RecoveryReport</strong></code></li><li><a class="syn-name" href="#v-active-fd">active-fd</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">active-fd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a></code></li><li><a class="syn-name" href="#v-append">append</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-append-dma">append-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-batch-addr">batch-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">batch-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-batch-cap">batch-cap</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">batch-cap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-batch-count">batch-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">batch-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-batch-used">batch-used</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">batch-used</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-commit-count">commit-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">commit-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-darwin-disk-ops">darwin-disk-ops</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">darwin-disk-ops</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span></code></li><li><a class="syn-name" href="#v-destroy">destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-durable-chain-crc">durable-chain-crc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">durable-chain-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-durable-lsn">durable-lsn</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">durable-lsn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-epoch">epoch</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">epoch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-flush-unfsynced">flush-unfsynced</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flush-unfsynced</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-group-commit">group-commit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">group-commit</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-init-segment">init-segment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">init-segment</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a></code></li><li><a class="syn-name" href="#v-reactor-disk-ops">reactor-disk-ops</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reactor-disk-ops</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-ReactorOps" title="engine/types.ReactorOps">ReactorOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span></code></li><li><a class="syn-name" href="#v-recover">recover</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">recover</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-RecoveryReport" title="store/wal/engine.RecoveryReport">RecoveryReport</a></code></li><li><a class="syn-name" href="#v-recover-with">recover-with</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">recover-with</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/format/#t-RecordHeader" title="store/wal/format.RecordHeader">RecordHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-RecoveryReport" title="store/wal/engine.RecoveryReport">RecoveryReport</a></code></li><li><a class="syn-name" href="#v-rotation-count">rotation-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rotation-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-segment-id">segment-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">segment-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-segment-size">segment-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">segment-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sim-disk-ops">sim-disk-ops</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sim-disk-ops</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/#t-World" title="engine/sim.World">World</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span></code></li><li><a class="syn-name" href="#v-stage-chain-crc">stage-chain-crc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stage-chain-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-stage-reset">stage-reset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stage-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-staged-lsn">staged-lsn</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">staged-lsn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-write-offset">write-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-DiskOps">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DiskOps</strong> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>)</code><span class="doc-sig-links"><a href="#t-DiskOps" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L261" title="View source at line 261">Source</a></span></div>
<div class="doc-body">

Direct-disk I/O abstraction shared identically between live OS direct
storage (`F_NOCACHE` / `O_DIRECT`), `Engine.Sim` fault-injecting virtual
disks, and `Engine.Types.ReactorOps`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-DiskOps"><code><strong class="tok-constructor">DiskOps</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">r</span>. (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">wal-disk-pwrite-dma</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Positioned 4 KiB-aligned write from DMA address addr (len bytes) at offset.</div></li><li><code><span class="tok-variable">wal-disk-pread-dma</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Positioned 4 KiB-aligned read into DMA address addr (len bytes) at offset.</div></li><li><code><span class="tok-variable">wal-disk-fsync</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code><div class="doc-child-prose">Flush volatile writes to durable media (fsync / fdatasync).</div></li><li><code><span class="tok-variable">wal-disk-rotate</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Open/allocate a fresh WAL segment descriptor for next-segment-id.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Engine">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Engine</strong></code><span class="doc-sig-links"><a href="#t-Engine" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L361" title="View source at line 361">Source</a></span></div>
<div class="doc-body">

Group-commit WAL engine handle backed by a 4 KiB-aligned DMA metadata
slab and a 2-buffer 4 KiB-aligned `DmaPool` (buffer 0 = staged group-commit
write batch, buffer 1 = recovery/header read buffer).

All hot-path state mutations (`wal-append-dma`, `wal-stage-reset`, telemetry
loads) operate in-place on the DMA header slab with zero heap allocations
and zero atomic reference-counting traffic.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Engine"><code><strong class="tok-constructor">Engine</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">wal-hdr-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the 4 KiB-aligned DMA metadata slab.</div></li><li><code><span class="tok-variable">wal-pool</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a></code><div class="doc-child-prose">Pre-allocated 4 KiB-aligned DmaPool owning write batch and read buffers.</div></li><li><code><span class="tok-variable">wal-batch-ptr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">4 KiB-aligned base address of the group-commit staging batch buffer (buf 0).</div></li><li><code><span class="tok-variable">wal-read-ptr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">4 KiB-aligned base address of the recovery/header scratch buffer (buf 1).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-RecoveryReport">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RecoveryReport</strong></code><span class="doc-sig-links"><a href="#t-RecoveryReport" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L372" title="View source at line 372">Source</a></span></div>
<div class="doc-body">

Summary returned by `wal-recover` / `wal-recover-with`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-RecoveryReport"><code><strong class="tok-constructor">RecoveryReport</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-RecoveryReport" title="store/wal/engine.RecoveryReport">RecoveryReport</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">durable-lsn</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Highest contiguous durable LSN recovered (0 if segment has no valid records).</div></li><li><code><span class="tok-variable">record-count</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Total number of valid records recovered in this segment.</div></li><li><code><span class="tok-variable">valid-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Total validated record bytes recovered across all valid blocks.</div></li><li><code><span class="tok-variable">next-write-offset</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Next 4 KiB-aligned write cursor on disk where new commits safely resume.</div></li><li><code><span class="tok-variable">chain-crc</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Hash-chain CRC32C at rec-durable-lsn (or segment initial chain seed).</div></li><li><code><span class="tok-variable">stop-status</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Terminal scan status (wal-status-eof on clean tail, or error code if torn tail stopped scan).</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-active-fd">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">active-fd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a></code><span class="doc-sig-links"><a href="#v-active-fd" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L526" title="View source at line 526">Source</a></span></div>
<div class="doc-body">

Return the active segment file/disk descriptor (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-append">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-append" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L624" title="View source at line 624">Source</a></span></div>
<div class="doc-body">

Stage a `Bytes` payload as a WAL data record (`wal-flag-data`) into the
4 KiB-aligned group-commit batch buffer, returning its pending LSN (`0` if
batch buffer is full).

</div>
</article>

<article class="doc-entry" id="v-append-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-append-dma" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L591" title="View source at line 591">Source</a></span></div>
<div class="doc-body">

Stage one record into the 4 KiB-aligned DMA group-commit batch buffer
with zero heap allocations and zero atomic RC ops (`#[no-alloc]`).

Assigns the next monotonic LSN (`staged-lsn + 1`), chains `prev-chain-crc`,
computes hardware Castagnoli CRC32C over header + chain + payload, and
keeps records `<= 4096` bytes self-contained within a single 4 KiB page
(zero-padding any page tail too small for the record).

Returns the assigned pending `lsn` (`> 0`), or `0` if the batch buffer does
not have enough space remaining (caller should flush via `wal-group-commit`).

</div>
</article>

<article class="doc-entry" id="v-batch-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">batch-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-batch-addr" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L508" title="View source at line 508">Source</a></span></div>
<div class="doc-body">

Return the 4 KiB-aligned raw address of the DMA batch buffer (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-batch-cap">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">batch-cap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-batch-cap" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L502" title="View source at line 502">Source</a></span></div>
<div class="doc-body">

Return the byte capacity of the DMA group-commit batch buffer (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-batch-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">batch-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-batch-count" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L496" title="View source at line 496">Source</a></span></div>
<div class="doc-body">

Return the number of staged records pending in the active batch (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-batch-used">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">batch-used</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-batch-used" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L490" title="View source at line 490">Source</a></span></div>
<div class="doc-body">

Return the number of staged bytes currently buffered for group commit (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-commit-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">commit-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-commit-count" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L514" title="View source at line 514">Source</a></span></div>
<div class="doc-body">

Return the cumulative number of successful `wal-group-commit` operations (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-darwin-disk-ops">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">darwin-disk-ops</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span></code><span class="doc-sig-links"><a href="#v-darwin-disk-ops" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L277" title="View source at line 277">Source</a></span></div>
<div class="doc-body">

Construct a `WalDiskOps` backed by live macOS `F_NOCACHE` direct disk
syscalls (`Engine.Reactor.Darwin`: `darwin-pwrite-dma`, `darwin-pread-dma`,
`darwin-fsync-fd`) with caller-supplied segment opener `open-seg`.

</div>
</article>

<article class="doc-entry" id="v-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-destroy" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L432" title="View source at line 432">Source</a></span></div>
<div class="doc-body">

Release the engine's DMA header slab and `DmaPool`. Idempotent.

</div>
</article>

<article class="doc-entry" id="v-durable-chain-crc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">durable-chain-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-durable-chain-crc" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L460" title="View source at line 460">Source</a></span></div>
<div class="doc-body">

Return the durable hash-chain CRC32C at `wal-durable-lsn` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-durable-lsn">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">durable-lsn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-durable-lsn" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L448" title="View source at line 448">Source</a></span></div>
<div class="doc-body">

Return the highest `fsync`-confirmed durable LSN (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-epoch">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">epoch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-epoch" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L533" title="View source at line 533">Source</a></span></div>
<div class="doc-body">

Return the active writer epoch (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-flush-unfsynced">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flush-unfsynced</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-flush-unfsynced" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L710" title="View source at line 710">Source</a></span></div>
<div class="doc-body">

Issue the 4 KiB-aligned `pwrite` for the staged batch into the disk's
volatile cache WITHOUT calling `fsync` and WITHOUT advancing `durable-lsn`.

Intended for deterministic power-loss & torn-sector chaos testing: allows
simulating an abrupt crash between `pwrite` and `fsync` so `wal-recover`
can be verified against both clean cache drops and half-written torn tail
sectors. Returns the aligned byte count written (`0` if batch empty or error).

</div>
</article>

<article class="doc-entry" id="v-group-commit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">group-commit</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-group-commit" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L667" title="View source at line 667">Source</a></span></div>
<div class="doc-body">

Group-commit all currently staged records in ONE 4 KiB-aligned direct
write + ONE `fsync`, rotating segments first if `segment-size` would be
exceeded.

Advances `durable-lsn`, `durable-chain-crc`, and `write-offset` ONLY AFTER
both the aligned write AND `fsync` succeed. Returns `Ok durable-lsn`.

</div>
</article>

<article class="doc-entry" id="v-init-segment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">init-segment</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code><span class="doc-sig-links"><a href="#v-init-segment" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L551" title="View source at line 551">Source</a></span></div>
<div class="doc-body">

Format and `fsync` the 4096-byte Segment Header on the engine's initial
segment (`offset 0`), preparing it for 4 KiB-aligned group-commit appends
starting at byte offset `4096`.

</div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L427" title="View source at line 427">Source</a></span></div>
<div class="doc-body">

Allocate and initialize a `WalEngine` bound to active segment descriptor
`fd`, maximum `segment-size` (must be a multiple of `4096` and `>= 8192`),
DMA batch buffer capacity `batch-buf-size` (power of two `>= 4096`, e.g.
`16384` or `65536`), and writer `epoch`.
Returns `None` on invalid geometry or DMA allocation failure.

</div>
</article>

<article class="doc-entry" id="v-reactor-disk-ops">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reactor-disk-ops</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-ReactorOps" title="engine/types.ReactorOps">ReactorOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span></code><span class="doc-sig-links"><a href="#v-reactor-disk-ops" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L330" title="View source at line 330">Source</a></span></div>
<div class="doc-body">

Construct a `WalDiskOps` dispatching `OpWriteDirect`, `OpReadDirect`,
and `OpFsync` through an `Engine.Types.ReactorOps r` capability dictionary
(works uniformly across `sim-reactor-ops`, `darwin-reactor-ops`, and
Linux `io_uring`).

</div>
</article>

<article class="doc-entry" id="v-recover">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">recover</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-RecoveryReport" title="store/wal/engine.RecoveryReport">RecoveryReport</a></code><span class="doc-sig-links"><a href="#v-recover" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L842" title="View source at line 842">Source</a></span></div>
<div class="doc-body">

Recover a WAL segment from `fd` without per-record callback, restoring
`eng`'s exact durable prefix (`durable-lsn`, `chain-crc`, `write-offset`).

</div>
</article>

<article class="doc-entry" id="v-recover-with">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">recover-with</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/format/#t-RecordHeader" title="store/wal/format.RecordHeader">RecordHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-RecoveryReport" title="store/wal/engine.RecoveryReport">RecoveryReport</a></code><span class="doc-sig-links"><a href="#v-recover-with" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L814" title="View source at line 814">Source</a></span></div>
<div class="doc-body">

Recover a WAL segment from `fd` starting at its 4096-byte Segment Header,
validating magic, monotonic contiguous LSNs, `prev-chain-crc` hash chain,
and Castagnoli CRC32C on every record, invoking `on-rec` ONLY for records
inside fully validated blocks, cleanly stopping at the first torn or
corrupted tail block, and restoring `eng`'s `durable-lsn`, `chain-crc`,
`write-offset`, and active `fd` so new appends can resume immediately.

</div>
</article>

<article class="doc-entry" id="v-rotation-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rotation-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-rotation-count" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L520" title="View source at line 520">Source</a></span></div>
<div class="doc-body">

Return the cumulative number of segment rotations performed (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-segment-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">segment-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-segment-id" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L478" title="View source at line 478">Source</a></span></div>
<div class="doc-body">

Return the active monotonic segment identifier (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-segment-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">segment-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-segment-size" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L484" title="View source at line 484">Source</a></span></div>
<div class="doc-body">

Return the configured maximum segment size in bytes (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sim-disk-ops">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sim-disk-ops</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/#t-World" title="engine/sim.World">World</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span></code><span class="doc-sig-links"><a href="#v-sim-disk-ops" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L290" title="View source at line 290">Source</a></span></div>
<div class="doc-body">

Construct a `WalDiskOps` backed by an `Engine.Sim.SimWorld r` virtual
`O_DIRECT` disk (supporting volatile write cache, power-loss crash wipes,
512B/4 KiB torn sectors, and silent bit-flips).
`sec-size` (e.g. `512` or `4096`) and `sec-count` control newly rotated
virtual disk segments.

</div>
</article>

<article class="doc-entry" id="v-stage-chain-crc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stage-chain-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-stage-chain-crc" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L466" title="View source at line 466">Source</a></span></div>
<div class="doc-body">

Return the staged hash-chain CRC32C at `wal-staged-lsn` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-stage-reset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stage-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-stage-reset" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L570" title="View source at line 570">Source</a></span></div>
<div class="doc-body">

Discard any uncommitted staged records in the DMA batch buffer, rewinding
`staged-lsn` and `stage-chain-crc` back to the last durable commit point.
Zero heap allocations (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-staged-lsn">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">staged-lsn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-staged-lsn" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L454" title="View source at line 454">Source</a></span></div>
<div class="doc-body">

Return the highest staged (possibly uncommitted) LSN (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-write-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-write-offset" title="Permalink">#</a><a href="/packages/stdlib/store/wal/engine/source/#L472" title="View source at line 472">Source</a></span></div>
<div class="doc-body">

Return the current 4 KiB-aligned durable write cursor on disk (`#[no-alloc]`).

</div>
</article>
