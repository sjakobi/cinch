# stream/log/partition

Zero-allocation (`#[no-alloc]` hot-path) Append-Only Partition Log (`stream/log/partition`) backed by `store/wal/engine` and a flat 4 KiB-aligned DMA `SparseIndex`.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import stream/log/partition</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/stream/log/partition/source/">View source</a><a href="/packages/search/?q=%2Bstream/log/partition">Search module</a><a href="/reference-sources/stream/log/partition.cinch" download="partition.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [engine/reactor/darwin](../../engine/reactor/darwin.md), [engine/types](../../engine/types.md), [prim/atomic](../../prim/atomic.md), [store/wal/engine](../../store/wal/engine.md), [store/wal/format](../../store/wal/format.md).

<details class="doc-notes"><summary>Module notes</summary>

Zero-allocation (`#[no-alloc]` hot-path) Append-Only Partition Log
(`Stream.Log.Partition`) backed by `Store.Wal.Engine` and a flat 4 KiB-aligned
DMA `SparseIndex`.

Architecture:
  * **Record Batch Format**: assigns monotonic 0-based 64-bit offsets
    (`0, 1, 2, ...`), nanosecond timestamps (`TimeNs`), key/payload byte spans,
    and LRAT-verified Castagnoli `Engine.Simd.Crc32c` hash-chain integrity via
    `Store.Wal.Engine` (`wal-lsn = offset + 1`).
  * **Sparse Offset Index (`SparseIndex`)**: flat 4 KiB-aligned DMA array of
    16-byte `#[repr(C, value)]` `SparseIndexEntry` (`base_offset: U64`,
    `byte_pos: U32`, `segment_id: U32`) indexed every `index_interval_bytes`
    (default `4096` bytes), supporting `#[no-alloc]` O(log N) binary search
    (`sparse-index-lookup`) to pinpoint the exact 4 KiB block containing any
    consumer offset.
  * **Group-Commit Produce (`partition-produce-stage`, `partition-group-commit`)**:
    stages producer records into the WAL's 4 KiB-aligned DMA batch buffer with
    zero heap allocations and commits the entire batch in ONE aligned direct
    write + ONE `fsync`, advancing `high_watermark` (`hwm`) and publishing new
    sparse index entries strictly after durability succeeds.
  * **Zero-Copy Consumer Fetch (`partition-fetch-dma`,
    `partition-fetch-sendfile-darwin`, `partition-fetch-splice-plan`)**:
    strictly enforces `offset < hwm` (never exposing uncommitted staged bytes),
    resolves the starting 4 KiB file position via `sparse-index-lookup`, and
    serves records via direct DMA read, macOS zero-copy `sendfile(2)`
    (`darwin-sendfile-dma` / `darwin-sendfile-fd`), or Linux `io_uring`
    `IORING_OP_SPLICE` SQE planning.
  * **Crash Recovery (`partition-recover`)**: validates and replays durable
    `Store.Wal` blocks (cleanly discarding any torn/corrupted tail) and
    rebuilds the exact `SparseIndex` and `high_watermark`.

</details>

<details class="doc-synopsis"><summary>Synopsis (60 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-FetchResult">FetchResult</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FetchResult</strong></code></li><li><a class="syn-name" href="#t-Partition">Partition</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Partition</strong></code></li><li><a class="syn-name" href="#t-RecordHeader">RecordHeader</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RecordHeader</strong></code></li><li><a class="syn-name" href="#t-RecordView">RecordView</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RecordView</strong></code></li><li><a class="syn-name" href="#t-RecoveryReport">RecoveryReport</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RecoveryReport</strong></code></li><li><a class="syn-name" href="#t-SendfileFetchResult">SendfileFetchResult</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SendfileFetchResult</strong></code></li><li><a class="syn-name" href="#t-SparseIndex">SparseIndex</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SparseIndex</strong></code></li><li><a class="syn-name" href="#t-SparseIndexEntry">SparseIndexEntry</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SparseIndexEntry</strong></code></li><li><a class="syn-name" href="#t-SparseLookupResult">SparseLookupResult</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SparseLookupResult</strong></code></li><li><a class="syn-name" href="#t-SpliceFetchPlan">SpliceFetchPlan</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SpliceFetchPlan</strong></code></li><li><a class="syn-name" href="#v-active-fd">active-fd</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">active-fd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a></code></li><li><a class="syn-name" href="#v-batch-count">batch-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">batch-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-batch-used">batch-used</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">batch-used</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-default-index-interval">default-index-interval</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">default-index-interval</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-destroy">destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-durable-end-pos">durable-end-pos</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">durable-end-pos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-fetch-dma">fetch-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fetch-dma</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-FetchResult" title="stream/log/partition.FetchResult">FetchResult</a></code></li><li><a class="syn-name" href="#v-fetch-dma-darwin">fetch-dma-darwin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fetch-dma-darwin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-FetchResult" title="stream/log/partition.FetchResult">FetchResult</a></code></li><li><a class="syn-name" href="#v-fetch-sendfile-darwin">fetch-sendfile-darwin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fetch-sendfile-darwin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SendfileFetchResult" title="stream/log/partition.SendfileFetchResult">SendfileFetchResult</a></code></li><li><a class="syn-name" href="#v-fetch-sendfile-fd-darwin">fetch-sendfile-fd-darwin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fetch-sendfile-fd-darwin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SendfileFetchResult" title="stream/log/partition.SendfileFetchResult">SendfileFetchResult</a></code></li><li><a class="syn-name" href="#v-fetch-splice-plan">fetch-splice-plan</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fetch-splice-plan</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SpliceFetchPlan" title="stream/log/partition.SpliceFetchPlan">SpliceFetchPlan</a></code></li><li><a class="syn-name" href="#v-group-commit">group-commit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">group-commit</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-group-commit-darwin">group-commit-darwin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">group-commit-darwin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-hwm">hwm</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hwm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-id">id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-index">index</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a></code></li><li><a class="syn-name" href="#v-init">init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">init</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code></li><li><a class="syn-name" href="#v-init-darwin">init-darwin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">init-darwin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code></li><li><a class="syn-name" href="#v-max-record-bytes">max-record-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-record-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a></code></li><li><a class="syn-name" href="#v-offset-invalid">offset-invalid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">offset-invalid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-part-status-corrupt">part-status-corrupt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">part-status-corrupt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-part-status-empty">part-status-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">part-status-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-part-status-full">part-status-full</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">part-status-full</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-part-status-io-err">part-status-io-err</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">part-status-io-err</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-part-status-ok">part-status-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">part-status-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-part-status-oob">part-status-oob</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">part-status-oob</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-produce-stage">produce-stage</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">produce-stage</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-TimeNs" title="engine/types.TimeNs">TimeNs</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-record-decode-dma">record-decode-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-decode-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-RecordView" title="stream/log/partition.RecordView">RecordView</a></code></li><li><a class="syn-name" href="#v-record-framed-len">record-framed-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-framed-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-record-header-size">record-header-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-header-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-record-read-header-dma">record-read-header-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-read-header-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-RecordHeader" title="stream/log/partition.RecordHeader">RecordHeader</a></code></li><li><a class="syn-name" href="#v-record-write-dma">record-write-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-write-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-TimeNs" title="engine/types.TimeNs">TimeNs</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-recover">recover</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">recover</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-RecoveryReport" title="stream/log/partition.RecoveryReport">RecoveryReport</a></code></li><li><a class="syn-name" href="#v-segment-id">segment-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">segment-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sparse-index-append">sparse-index-append</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sparse-index-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-sparse-index-capacity">sparse-index-capacity</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sparse-index-capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sparse-index-count">sparse-index-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sparse-index-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sparse-index-destroy">sparse-index-destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sparse-index-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-sparse-index-get">sparse-index-get</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sparse-index-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndexEntry" title="stream/log/partition.SparseIndexEntry">SparseIndexEntry</a></code></li><li><a class="syn-name" href="#v-sparse-index-interval">sparse-index-interval</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sparse-index-interval</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sparse-index-lookup">sparse-index-lookup</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sparse-index-lookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseLookupResult" title="stream/log/partition.SparseLookupResult">SparseLookupResult</a></code></li><li><a class="syn-name" href="#v-sparse-index-maybe-append">sparse-index-maybe-append</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sparse-index-maybe-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-sparse-index-new">sparse-index-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sparse-index-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a></code></li><li><a class="syn-name" href="#v-sparse-index-reset">sparse-index-reset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sparse-index-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-splice-sqe-file-to-pipe">splice-sqe-file-to-pipe</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">splice-sqe-file-to-pipe</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SpliceFetchPlan" title="stream/log/partition.SpliceFetchPlan">SpliceFetchPlan</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoToken" title="engine/types.IoToken">IoToken</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoSqe" title="engine/types.IoSqe">IoSqe</a></code></li><li><a class="syn-name" href="#v-splice-sqe-pipe-to-sock">splice-sqe-pipe-to-sock</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">splice-sqe-pipe-to-sock</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SpliceFetchPlan" title="stream/log/partition.SpliceFetchPlan">SpliceFetchPlan</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoToken" title="engine/types.IoToken">IoToken</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoSqe" title="engine/types.IoSqe">IoSqe</a></code></li><li><a class="syn-name" href="#v-stage-reset">stage-reset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stage-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-staged-end">staged-end</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">staged-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-wal">wal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-FetchResult">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FetchResult</strong></code><span class="doc-sig-links"><a href="#t-FetchResult" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L289" title="View source at line 289">Source</a></span></div>
<div class="doc-body">

32-byte POD summary returned by `partition-fetch-dma`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-FetchResult"><code><strong class="tok-constructor">FetchResult</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-FetchResult" title="stream/log/partition.FetchResult">FetchResult</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">status</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Fetch status (part-status-ok, part-status-empty, or error code).</div></li><li><code><span class="tok-variable">records</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Number of committed records decoded into the caller's DMA buffer.</div></li><li><code><span class="tok-variable">bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Total bytes written into the caller's DMA buffer.</div></li><li><code><span class="tok-variable">file-pos</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Starting 4 KiB-aligned segment file byte offset resolved via SparseIndex.</div></li><li><code><span class="tok-variable">next-offset</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Next 0-based offset the consumer should request on the subsequent fetch.</div></li><li><code><span class="tok-variable">hwm</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Current durable highwatermark (offset &lt; hwm enforced).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Partition">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Partition</strong></code><span class="doc-sig-links"><a href="#t-Partition" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L717" title="View source at line 717">Source</a></span></div>
<div class="doc-body">

Append-only partition log backed by a 4 KiB-aligned `Store.Wal.Engine`
and a flat DMA `SparseIndex`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Partition"><code><strong class="tok-constructor">Partition</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">hdr-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the 24 KiB 4 KiB-aligned partition metadata &amp; scratch DMA slab.</div></li><li><code><span class="tok-variable">slab-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Total mapped byte size of the partition metadata slab.</div></li><li><code><span class="tok-variable">wal</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a></code><div class="doc-child-prose">Underlying 4 KiB-aligned group-commit Store.Wal.Engine.</div></li><li><code><span class="tok-variable">index</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a></code><div class="doc-child-prose">Flat 4 KiB-aligned DMA SparseIndex for O(log N) consumer offset lookup.</div></li><li><code><span class="tok-variable">partition-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Partition identifier within the topic/broker.</div></li><li><code><span class="tok-variable">pad</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Alignment padding.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-RecordHeader">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RecordHeader</strong></code><span class="doc-sig-links"><a href="#t-RecordHeader" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L224" title="View source at line 224">Source</a></span></div>
<div class="doc-body">

Exact 24-byte `#[repr(C, value)]` log record header embedded inside every
`Store.Wal` payload, followed immediately by `lrh-key-len` key bytes and
`lrh-val-len` payload bytes.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-RecordHeader"><code><strong class="tok-constructor">RecordHeader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-RecordHeader" title="stream/log/partition.RecordHeader">RecordHeader</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">offset</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Monotonic 0-based partition offset (0, 1, 2, ..., equal to wal-lsn - 1).</div></li><li><code><span class="tok-variable">timestamp-ns</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Producer timestamp in nanoseconds (TimeNs).</div></li><li><code><span class="tok-variable">key-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Key byte length (0 for keyless records).</div></li><li><code><span class="tok-variable">val-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Value payload byte length.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-RecordView">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RecordView</strong></code><span class="doc-sig-links"><a href="#t-RecordView" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L236" title="View source at line 236">Source</a></span></div>
<div class="doc-body">

48-byte POD zero-copy decoded view of one log record inside a DMA buffer.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-RecordView"><code><strong class="tok-constructor">RecordView</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-RecordView" title="stream/log/partition.RecordView">RecordView</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">valid</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">1 if valid decoded record, 0 if truncated/invalid.</div></li><li><code><span class="tok-variable">pad0</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">Alignment padding byte.</div></li><li><code><span class="tok-variable">pad1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><div class="doc-child-prose">Alignment padding halfword.</div></li><li><code><span class="tok-variable">framed-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Total framed byte length (24 + key-len + val-len) for cursor advancement.</div></li><li><code><span class="tok-variable">offset</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Monotonic 0-based partition offset.</div></li><li><code><span class="tok-variable">timestamp-ns</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Producer timestamp in nanoseconds (TimeNs).</div></li><li><code><span class="tok-variable">key-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Key byte length.</div></li><li><code><span class="tok-variable">val-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Value payload byte length.</div></li><li><code><span class="tok-variable">key-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Direct raw DMA address of the key bytes.</div></li><li><code><span class="tok-variable">val-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Direct raw DMA address of the payload bytes.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-RecoveryReport">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RecoveryReport</strong></code><span class="doc-sig-links"><a href="#t-RecoveryReport" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L344" title="View source at line 344">Source</a></span></div>
<div class="doc-body">

Summary returned by `partition-recover` after WAL replay and sparse index rebuild.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-RecoveryReport"><code><strong class="tok-constructor">RecoveryReport</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-RecoveryReport" title="stream/log/partition.RecoveryReport">RecoveryReport</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">hwm</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Recovered durable highwatermark (number of valid contiguous committed records).</div></li><li><code><span class="tok-variable">record-count</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Total number of durable records recovered (== prr-hwm for segment 0).</div></li><li><code><span class="tok-variable">index-entries</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Number of SparseIndexEntry entries rebuilt in SparseIndex.</div></li><li><code><span class="tok-variable">stop-status</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Terminal Store.Wal.Format scan status (wal-status-eof or error code on torn tail).</div></li><li><code><span class="tok-variable">next-write-offset</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Next 4 KiB-aligned file write cursor where subsequent group commits safely resume.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SendfileFetchResult">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SendfileFetchResult</strong></code><span class="doc-sig-links"><a href="#t-SendfileFetchResult" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L306" title="View source at line 306">Source</a></span></div>
<div class="doc-body">

40-byte POD result returned by `partition-fetch-sendfile-darwin` and
`partition-fetch-sendfile-fd-darwin`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SendfileFetchResult"><code><strong class="tok-constructor">SendfileFetchResult</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SendfileFetchResult" title="stream/log/partition.SendfileFetchResult">SendfileFetchResult</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">status</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Transfer status (part-status-ok, part-status-empty, or part-status-io-err).</div></li><li><code><span class="tok-variable">segment-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Segment identifier served.</div></li><li><code><span class="tok-variable">file-pos</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Starting file byte offset passed to sendfile(2).</div></li><li><code><span class="tok-variable">available-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Total clamped durable byte window available from sfr-file-pos to durable end.</div></li><li><code><span class="tok-variable">sent-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Bytes transferred by sendfile(2) (&gt;= 0) or negated -errno (&lt; 0).</div></li><li><code><span class="tok-variable">hwm</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Current durable highwatermark at fetch time.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SparseIndex">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SparseIndex</strong></code><span class="doc-sig-links"><a href="#t-SparseIndex" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L400" title="View source at line 400">Source</a></span></div>
<div class="doc-body">

Flat 4 KiB-aligned DMA sparse offset index mapping monotonic log offsets
to 4 KiB-aligned segment file byte positions with O(log N) binary search.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SparseIndex"><code><strong class="tok-constructor">SparseIndex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">slab-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the 4 KiB-aligned DMA slab holding header + entry array.</div></li><li><code><span class="tok-variable">slab-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Total mapped byte size of the DMA slab.</div></li><li><code><span class="tok-variable">entries-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the contiguous 16-byte SparseIndexEntry array (si-slab-addr + 64).</div></li><li><code><span class="tok-variable">cap</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Maximum number of 16-byte entries capacity.</div></li><li><code><span class="tok-variable">interval-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Byte interval between sparse index entries (default 4096).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SparseIndexEntry">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SparseIndexEntry</strong></code><span class="doc-sig-links"><a href="#t-SparseIndexEntry" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L261" title="View source at line 261">Source</a></span></div>
<div class="doc-body">

Exact 16-byte `#[repr(C, value)]` entry in the 4 KiB-aligned DMA
`SparseIndex` array (`base_offset: U64`, `byte_pos: U32`, `segment_id: U32`).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SparseIndexEntry"><code><strong class="tok-constructor">SparseIndexEntry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndexEntry" title="stream/log/partition.SparseIndexEntry">SparseIndexEntry</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">base-offset</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">First 0-based offset at or after sie-byte-pos.</div></li><li><code><span class="tok-variable">byte-pos</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">4 KiB-aligned byte position inside the segment file.</div></li><li><code><span class="tok-variable">segment-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Monotonic segment identifier.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SparseLookupResult">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SparseLookupResult</strong></code><span class="doc-sig-links"><a href="#t-SparseLookupResult" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L271" title="View source at line 271">Source</a></span></div>
<div class="doc-body">

24-byte POD result returned by O(log N) binary search `sparse-index-lookup`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SparseLookupResult"><code><strong class="tok-constructor">SparseLookupResult</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseLookupResult" title="stream/log/partition.SparseLookupResult">SparseLookupResult</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">found</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">1 if a matching index entry was located, 0 otherwise.</div></li><li><code><span class="tok-variable">pad0</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">Alignment padding byte.</div></li><li><code><span class="tok-variable">pad1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><div class="doc-child-prose">Alignment padding halfword.</div></li><li><code><span class="tok-variable">entry-idx</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Index slot number [0, count) selected by binary search.</div></li><li><code><span class="tok-variable">base-offset</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Base offset stored in the selected sparse index entry (&lt;= target).</div></li><li><code><span class="tok-variable">byte-pos</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">4 KiB-aligned file byte position of the block containing slr-base-offset.</div></li><li><code><span class="tok-variable">segment-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Segment identifier of the selected sparse index entry.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SpliceFetchPlan">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SpliceFetchPlan</strong></code><span class="doc-sig-links"><a href="#t-SpliceFetchPlan" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L323" title="View source at line 323">Source</a></span></div>
<div class="doc-body">

40-byte POD zero-copy Linux `io_uring` `IORING_OP_SPLICE` plan produced by
`partition-fetch-splice-plan`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SpliceFetchPlan"><code><strong class="tok-constructor">SpliceFetchPlan</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SpliceFetchPlan" title="stream/log/partition.SpliceFetchPlan">SpliceFetchPlan</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">valid</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">1 if valid splice window exists (offset &lt; hwm &amp;&amp; len &gt; 0), 0 otherwise.</div></li><li><code><span class="tok-variable">pad0</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">Alignment padding byte.</div></li><li><code><span class="tok-variable">pad1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><div class="doc-child-prose">Alignment padding halfword.</div></li><li><code><span class="tok-variable">segment-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Segment identifier containing the planned byte range.</div></li><li><code><span class="tok-variable">file-fd</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Raw file descriptor of the active WAL segment.</div></li><li><code><span class="tok-variable">len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Clamped byte length strictly within [spl-file-off, durable-end).</div></li><li><code><span class="tok-variable">file-off</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Starting 4 KiB-aligned byte offset in spl-file-fd.</div></li><li><code><span class="tok-variable">base-offset</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Sparse-index base offset at spl-file-off.</div></li><li><code><span class="tok-variable">hwm</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Durable highwatermark bounding visibility.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-active-fd">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">active-fd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a></code><span class="doc-sig-links"><a href="#v-active-fd" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L832" title="View source at line 832">Source</a></span></div>
<div class="doc-body">

Return the active segment file descriptor (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-batch-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">batch-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-batch-count" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L856" title="View source at line 856">Source</a></span></div>
<div class="doc-body">

Return the number of uncommitted records currently staged in the batch buffer (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-batch-used">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">batch-used</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-batch-used" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L862" title="View source at line 862">Source</a></span></div>
<div class="doc-body">

Return the number of staged bytes currently buffered in the batch buffer (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-default-index-interval">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">default-index-interval</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-default-index-interval" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L100" title="View source at line 100">Source</a></span></div>
<div class="doc-body">

Default sparse offset index interval in bytes (`4096` = 1 direct-I/O block).

</div>
</article>

<article class="doc-entry" id="v-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-destroy" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L790" title="View source at line 790">Source</a></span></div>
<div class="doc-body">

Release the DMA slabs, `SparseIndex`, and `WalEngine` owned by `part`. Idempotent.

</div>
</article>

<article class="doc-entry" id="v-durable-end-pos">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">durable-end-pos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-durable-end-pos" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L826" title="View source at line 826">Source</a></span></div>
<div class="doc-body">

Return the durable 4 KiB-aligned end byte offset in the active WAL segment (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-fetch-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fetch-dma</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-FetchResult" title="stream/log/partition.FetchResult">FetchResult</a></code><span class="doc-sig-links"><a href="#v-fetch-dma" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L1218" title="View source at line 1218">Source</a></span></div>
<div class="doc-body">

Zero-copy DMA consumer fetch starting at `start-offset` (`0, 1, 2, ...`).

Strictly enforces `offset < hwm` (never exposes uncommitted staged records),
uses `sparse-index-lookup` (O(log N) binary search) to seek straight to the
4 KiB block containing `start-offset`, and writes packed `[LogRecordHeader |
key | val]` records into caller's DMA buffer `dst-addr[0..dst-cap)`.

</div>
</article>

<article class="doc-entry" id="v-fetch-dma-darwin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fetch-dma-darwin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-FetchResult" title="stream/log/partition.FetchResult">FetchResult</a></code><span class="doc-sig-links"><a href="#v-fetch-dma-darwin" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L1102" title="View source at line 1102">Source</a></span></div>
<div class="doc-body">

Direct macOS `F_NOCACHE` DMA consumer fetch (`{IO, MVar}`, usable directly
inside pinned OS workers). Enforces `offset < hwm` via `sparse-index-lookup`.

</div>
</article>

<article class="doc-entry" id="v-fetch-sendfile-darwin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fetch-sendfile-darwin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SendfileFetchResult" title="stream/log/partition.SendfileFetchResult">SendfileFetchResult</a></code><span class="doc-sig-links"><a href="#v-fetch-sendfile-darwin" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L1243" title="View source at line 1243">Source</a></span></div>
<div class="doc-body">

Zero-copy macOS `sendfile(2)` consumer fetch using `darwin-sendfile-dma`
(zero heap allocations).

Strictly enforces `start-offset < hwm`, resolves the 4 KiB-aligned starting
byte position via `sparse-index-lookup`, clamps transfer length strictly to
`[file-pos + skip-bytes, durable-end)` so uncommitted tail bytes are never
exposed, and streams directly from the segment file descriptor to `sock-fd`.

</div>
</article>

<article class="doc-entry" id="v-fetch-sendfile-fd-darwin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fetch-sendfile-fd-darwin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SendfileFetchResult" title="stream/log/partition.SendfileFetchResult">SendfileFetchResult</a></code><span class="doc-sig-links"><a href="#v-fetch-sendfile-fd-darwin" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L1274" title="View source at line 1274">Source</a></span></div>
<div class="doc-body">

Zero-copy macOS `sendfile(2)` consumer fetch delegating directly to
`Engine.Reactor.Darwin.darwin-sendfile-fd`.

</div>
</article>

<article class="doc-entry" id="v-fetch-splice-plan">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fetch-splice-plan</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SpliceFetchPlan" title="stream/log/partition.SpliceFetchPlan">SpliceFetchPlan</a></code><span class="doc-sig-links"><a href="#v-fetch-splice-plan" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L1306" title="View source at line 1306">Source</a></span></div>
<div class="doc-body">

Plan a zero-copy Linux `io_uring` `IORING_OP_SPLICE` transfer from the
active segment file starting at `start-offset`, strictly bounded by `hwm`
and `durable-end-pos` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-group-commit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">group-commit</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-group-commit" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L950" title="View source at line 950">Source</a></span></div>
<div class="doc-body">

Group-commit all staged producer records in ONE 4 KiB-aligned direct write
+ ONE `fsync`, publishing new `SparseIndex` entries and advancing
`high_watermark` (`hwm`) strictly AFTER `fsync` returns `IoOk`.
Returns `Ok new-hwm`.

</div>
</article>

<article class="doc-entry" id="v-group-commit-darwin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">group-commit-darwin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-group-commit-darwin" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L1010" title="View source at line 1010">Source</a></span></div>
<div class="doc-body">

Direct macOS `F_NOCACHE` group commit (`{IO, MVar}`, zero region
polymorphism, usable directly inside pinned OS workers).
Pads the staged DMA batch to 4 KiB, writes via `darwin-pwrite-dma` +
`darwin-fsync-fd`, publishes pending `SparseIndex` entries, and advances
`high_watermark` (`hwm`) strictly after durability.

</div>
</article>

<article class="doc-entry" id="v-hwm">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hwm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-hwm" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L814" title="View source at line 814">Source</a></span></div>
<div class="doc-body">

Return the durable `high_watermark` (`hwm`): records with `offset < hwm`
are durable and visible to consumers (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-id" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L807" title="View source at line 807">Source</a></span></div>
<div class="doc-body">

Return the partition identifier (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-index">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a></code><span class="doc-sig-links"><a href="#v-index" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L850" title="View source at line 850">Source</a></span></div>
<div class="doc-body">

Return the partition's `SparseIndex` handle (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">init</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code><span class="doc-sig-links"><a href="#v-init" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L775" title="View source at line 775">Source</a></span></div>
<div class="doc-body">

Format and `fsync` the initial 4096-byte WAL Segment Header for `part`.

</div>
</article>

<article class="doc-entry" id="v-init-darwin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">init-darwin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code><span class="doc-sig-links"><a href="#v-init-darwin" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L978" title="View source at line 978">Source</a></span></div>
<div class="doc-body">

Direct macOS `F_NOCACHE` segment header initializer (`{IO, MVar}`,
usable directly inside `foreign export ccall` pinned OS workers).

</div>
</article>

<article class="doc-entry" id="v-max-record-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-record-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-max-record-bytes" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L112" title="View source at line 112">Source</a></span></div>
<div class="doc-body">

Maximum single staged record payload size (`24 + key + val <= 8192` bytes).

</div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L770" title="View source at line 770">Source</a></span></div>
<div class="doc-body">

Allocate and initialize a new `LogPartition` backed by `Store.Wal.Engine`
and a flat 4 KiB-aligned DMA `SparseIndex`.

Parameters:
  * `part-id`: partition identifier (`0, 1, ...`)
  * `fd`: open direct-I/O segment descriptor
  * `seg-size`: maximum segment byte size (multiple of `4096`, `>= 8192`)
  * `batch-buf-size`: WAL group-commit DMA buffer size (power of two `>= 4096`)
  * `index-cap`: maximum number of 16-byte `SparseIndexEntry` slots
  * `index-interval`: byte interval between sparse index entries (`0` -> `4096`)
  * `epoch`: writer epoch stamped into WAL records

</div>
</article>

<article class="doc-entry" id="v-offset-invalid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">offset-invalid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-offset-invalid" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L106" title="View source at line 106">Source</a></span></div>
<div class="doc-body">

Sentinel 64-bit offset returned when staging fails (e.g. batch full or oversized).

</div>
</article>

<article class="doc-entry" id="v-part-status-corrupt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">part-status-corrupt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-part-status-corrupt" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L148" title="View source at line 148">Source</a></span></div>
<div class="doc-body">

Operation status: WAL checksum or record framing integrity check failed.

</div>
</article>

<article class="doc-entry" id="v-part-status-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">part-status-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-part-status-empty" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L124" title="View source at line 124">Source</a></span></div>
<div class="doc-body">

Operation status: requested offset is at or beyond `high_watermark` (no durable records).

</div>
</article>

<article class="doc-entry" id="v-part-status-full">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">part-status-full</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-part-status-full" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L130" title="View source at line 130">Source</a></span></div>
<div class="doc-body">

Operation status: destination buffer or staging batch is full.

</div>
</article>

<article class="doc-entry" id="v-part-status-io-err">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">part-status-io-err</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-part-status-io-err" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L142" title="View source at line 142">Source</a></span></div>
<div class="doc-body">

Operation status: underlying disk or socket I/O error.

</div>
</article>

<article class="doc-entry" id="v-part-status-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">part-status-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-part-status-ok" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L118" title="View source at line 118">Source</a></span></div>
<div class="doc-body">

Operation status: success.

</div>
</article>

<article class="doc-entry" id="v-part-status-oob">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">part-status-oob</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-part-status-oob" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L136" title="View source at line 136">Source</a></span></div>
<div class="doc-body">

Operation status: record or parameter exceeds allowed bounds.

</div>
</article>

<article class="doc-entry" id="v-produce-stage">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">produce-stage</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-TimeNs" title="engine/types.TimeNs">TimeNs</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-produce-stage" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L892" title="View source at line 892">Source</a></span></div>
<div class="doc-body">

Stage one producer record `(ts, key, val)` into the partition's 4 KiB-aligned
WAL DMA batch buffer with zero heap allocations (`#[no-alloc]`).

Assigns monotonic 0-based `offset = wal-lsn - 1` (`0, 1, 2, ...`), computes
hardware Castagnoli CRC32C via `Store.Wal.Engine`, and records pending
block-start sparse index entries WITHOUT advancing `high_watermark`.

Returns the assigned 0-based `offset`, or `partition-offset-invalid`
(`0xFFFFFFFFFFFFFFFF`) if the batch buffer is full or the record exceeds
`partition-max-record-bytes` (caller should call `partition-group-commit` and retry).

</div>
</article>

<article class="doc-entry" id="v-record-decode-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-decode-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-RecordView" title="stream/log/partition.RecordView">RecordView</a></code><span class="doc-sig-links"><a href="#v-record-decode-dma" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L606" title="View source at line 606">Source</a></span></div>
<div class="doc-body">

Decode one framed log record from a consumer fetch DMA buffer at `src-addr`
with `avail-bytes` remaining, returning zero-copy key/value DMA addresses (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-record-framed-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-framed-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-record-framed-len" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L569" title="View source at line 569">Source</a></span></div>
<div class="doc-body">

Compute the total byte length of one framed log record (`24 + key-len + val-len`).

</div>
</article>

<article class="doc-entry" id="v-record-header-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-header-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-record-header-size" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L94" title="View source at line 94">Source</a></span></div>
<div class="doc-body">

Fixed byte size of the on-disk `LogRecordHeader` prefix inside each WAL record (`24` bytes).

</div>
</article>

<article class="doc-entry" id="v-record-read-header-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-read-header-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-RecordHeader" title="stream/log/partition.RecordHeader">RecordHeader</a></code><span class="doc-sig-links"><a href="#v-record-read-header-dma" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L595" title="View source at line 595">Source</a></span></div>
<div class="doc-body">

Read a 24-byte `LogRecordHeader` from raw DMA address `src-addr` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-record-write-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-write-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-TimeNs" title="engine/types.TimeNs">TimeNs</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-record-write-dma" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L577" title="View source at line 577">Source</a></span></div>
<div class="doc-body">

Write one framed log record (`24B LogRecordHeader | key | val`) directly
into DMA address `dst-addr` (`#[no-alloc]`). Returns total framed bytes
written, or `0` if `dst-cap` is insufficient.

</div>
</article>

<article class="doc-entry" id="v-recover">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">recover</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-RecoveryReport" title="stream/log/partition.RecoveryReport">RecoveryReport</a></code><span class="doc-sig-links"><a href="#v-recover" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L1373" title="View source at line 1373">Source</a></span></div>
<div class="doc-body">

Replay `Store.Wal` segment `seg-fd`, validate every block's hash-chained
LRAT-verified Castagnoli CRC32C (cleanly discarding any torn or corrupted
tail), rebuild the exact `SparseIndex`, and restore `high_watermark` (`hwm`)
and `write-offset` so subsequent group commits and consumer fetches resume
cleanly.

</div>
</article>

<article class="doc-entry" id="v-segment-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">segment-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-segment-id" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L838" title="View source at line 838">Source</a></span></div>
<div class="doc-body">

Return the active WAL segment identifier (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sparse-index-append">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sparse-index-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-sparse-index-append" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L491" title="View source at line 491">Source</a></span></div>
<div class="doc-body">

Append one `(base-offset, byte-pos, segment-id)` entry unconditionally to
`idx`. Returns `True` on success, `False` if the index is full (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sparse-index-capacity">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sparse-index-capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sparse-index-capacity" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L467" title="View source at line 467">Source</a></span></div>
<div class="doc-body">

Return the maximum entry capacity of `idx` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sparse-index-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sparse-index-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sparse-index-count" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L461" title="View source at line 461">Source</a></span></div>
<div class="doc-body">

Return the current number of committed entries in `idx` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sparse-index-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sparse-index-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-sparse-index-destroy" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L435" title="View source at line 435">Source</a></span></div>
<div class="doc-body">

Unmap the DMA slab owned by `idx`. Idempotent.

</div>
</article>

<article class="doc-entry" id="v-sparse-index-get">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sparse-index-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndexEntry" title="stream/log/partition.SparseIndexEntry">SparseIndexEntry</a></code><span class="doc-sig-links"><a href="#v-sparse-index-get" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L479" title="View source at line 479">Source</a></span></div>
<div class="doc-body">

Load the 16-byte `SparseIndexEntry` at slot `i` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sparse-index-interval">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sparse-index-interval</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sparse-index-interval" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L473" title="View source at line 473">Source</a></span></div>
<div class="doc-body">

Return the configured indexing byte interval of `idx` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sparse-index-lookup">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sparse-index-lookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseLookupResult" title="stream/log/partition.SparseLookupResult">SparseLookupResult</a></code><span class="doc-sig-links"><a href="#v-sparse-index-lookup" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L548" title="View source at line 548">Source</a></span></div>
<div class="doc-body">

O(log N) binary search over `idx` locating the largest sparse index entry
whose `base_offset <= target-offset`. Executes with zero heap allocations
(`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sparse-index-maybe-append">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sparse-index-maybe-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-sparse-index-maybe-append" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L509" title="View source at line 509">Source</a></span></div>
<div class="doc-body">

Append a sparse index entry iff the index is empty, the segment changed,
or `byte-pos - last-indexed-pos >= interval-bytes` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sparse-index-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sparse-index-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a></code><span class="doc-sig-links"><a href="#v-sparse-index-new" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L414" title="View source at line 414">Source</a></span></div>
<div class="doc-body">

Allocate a 4 KiB-aligned DMA `SparseIndex` holding up to `capacity`
16-byte entries, indexed every `interval-bytes` (`0` defaults to `4096`).

</div>
</article>

<article class="doc-entry" id="v-sparse-index-reset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sparse-index-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SparseIndex" title="stream/log/partition.SparseIndex">SparseIndex</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-sparse-index-reset" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L451" title="View source at line 451">Source</a></span></div>
<div class="doc-body">

Reset all entries in `idx` in O(1) without unmapping memory (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-splice-sqe-file-to-pipe">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">splice-sqe-file-to-pipe</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SpliceFetchPlan" title="stream/log/partition.SpliceFetchPlan">SpliceFetchPlan</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoToken" title="engine/types.IoToken">IoToken</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoSqe" title="engine/types.IoSqe">IoSqe</a></code><span class="doc-sig-links"><a href="#v-splice-sqe-file-to-pipe" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L1332" title="View source at line 1332">Source</a></span></div>
<div class="doc-body">

Build the Stage-1 `IoSqe` (`OpSplice`: segment file -> kernel pipe write end)
from a `SpliceFetchPlan` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-splice-sqe-pipe-to-sock">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">splice-sqe-pipe-to-sock</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-SpliceFetchPlan" title="stream/log/partition.SpliceFetchPlan">SpliceFetchPlan</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoToken" title="engine/types.IoToken">IoToken</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoSqe" title="engine/types.IoSqe">IoSqe</a></code><span class="doc-sig-links"><a href="#v-splice-sqe-pipe-to-sock" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L1340" title="View source at line 1340">Source</a></span></div>
<div class="doc-body">

Build the Stage-2 `IoSqe` (`OpSplice`: kernel pipe read end -> consumer socket)
from a `SpliceFetchPlan` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-stage-reset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stage-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-stage-reset" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L868" title="View source at line 868">Source</a></span></div>
<div class="doc-body">

Discard any uncommitted staged records, rewinding `staged-end` back to `hwm` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-staged-end">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">staged-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-staged-end" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L820" title="View source at line 820">Source</a></span></div>
<div class="doc-body">

Return the next offset to be assigned (including uncommitted staged records, `#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-wal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/stream/log/partition/#t-Partition" title="stream/log/partition.Partition">Partition</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a></code><span class="doc-sig-links"><a href="#v-wal" title="Permalink">#</a><a href="/packages/stdlib/stream/log/partition/source/#L844" title="View source at line 844">Source</a></span></div>
<div class="doc-body">

Return the underlying `Store.Wal.Engine` handle (`#[no-alloc]`).

</div>
</article>
