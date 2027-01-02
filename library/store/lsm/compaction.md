# store/lsm/compaction

SSTable 4 KiB-aligned on-disk format, durable double-buffered `VersionManifest`, MemTable-to-L0 flush (`from-lsm-flush-memtable`), and leveled K-way merge compaction (`Planner`, `Runner`, `compact-tables`) for the Cinch NVMe-native LSM storage engine (`store/lsm/compaction`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import store/lsm/compaction</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/store/lsm/compaction/source/">View source</a><a href="/packages/search/?q=%2Bstore/lsm/compaction">Search module</a><a href="/reference-sources/store/lsm/compaction.cinch" download="compaction.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [engine/simd/crc32c](../../engine/simd/crc32c.md), [engine/types](../../engine/types.md), [prim/atomic](../../prim/atomic.md), [store/lsm/bloom](bloom.md), [store/lsm/buffer-pool](buffer-pool.md), [store/lsm/mem-table](mem-table.md), [store/wal/engine](../wal/engine.md), [store/wal/format](../wal/format.md).

<details class="doc-notes"><summary>Module notes</summary>

SSTable 4 KiB-aligned on-disk format, durable double-buffered
`VersionManifest`, MemTable-to-L0 flush (`lsm-flush-memtable-to-sst`), and
leveled K-way merge compaction (`CompactionPlanner`, `CompactionRunner`,
`lsm-compact-tables`) for the Cinch NVMe-native LSM storage engine
(`Store.Lsm.Compaction`).

On-disk SSTable layout (every section is strictly 4 KiB-aligned for
`O_DIRECT` / macOS `F_NOCACHE` and `Engine.Sim` virtual disks):
  * **Data pages `[0 .. num-data-blocks - 1]`**: 4 KiB prefix-compressed
    blocks built by `Store.Lsm.BufferPool.SstBlockBuilder` (16-key restart
    anchors + LRAT-verified Castagnoli CRC32C trailer).
  * **Filter pages `[filter-page .. filter-page + filter-pages - 1]`**:
    64B cache-line-aligned 512-bit `Store.Lsm.Bloom.BlockedBloom` serialized
    with header `"CBLM"` and Castagnoli CRC32C footer `"CBLF"`.
  * **Index pages `[index-page .. index-page + index-pages - 1]`**:
    O(log B) binary-searchable table mapping each data block's `last-key`
    to `page-no`, authenticated by magic `"SIDX"` and Castagnoli CRC32C.
  * **Footer page `footer-page = index-page + index-pages`** (4096 bytes):
    magic `"CNCHSST1"`, `min-key`, `max-key`, `num-data-blocks`,
    `filter-page`, `index-page`, sequence bounds, and `footer-crc32c`.

Durable `VersionManifest` (atomic double-buffered 4 KiB superblock at
manifest pages `0` and `1`):
  * Alternates writes between page `0` and page `1` by monotonic
    `generation`, validating magic `"CNCHMAN1"` and Castagnoli CRC32C on
    recovery so a torn write to the newer slot never corrupts the prior
    committed generation.

</details>

<details class="doc-synopsis"><summary>Synopsis (99 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-CompactionResult">CompactionResult</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CompactionResult</strong></code></li><li><a class="syn-name" href="#t-Plan">Plan</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Plan</strong></code></li><li><a class="syn-name" href="#t-Planner">Planner</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Planner</strong></code></li><li><a class="syn-name" href="#t-Runner">Runner</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Runner</strong></code></li><li><a class="syn-name" href="#t-SstBlockIter">SstBlockIter</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SstBlockIter</strong></code></li><li><a class="syn-name" href="#t-SstFile">SstFile</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SstFile</strong></code></li><li><a class="syn-name" href="#t-SstTableIter">SstTableIter</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SstTableIter</strong></code></li><li><a class="syn-name" href="#t-VersionManifest">VersionManifest</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">VersionManifest</strong></code></li><li><a class="syn-name" href="#v-compact-err-corrupt">compact-err-corrupt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compact-err-corrupt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-compact-err-empty">compact-err-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compact-err-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-compact-err-invalid">compact-err-invalid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compact-err-invalid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-compact-err-io">compact-err-io</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compact-err-io</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-compact-level">compact-level</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compact-level</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-Planner" title="store/lsm/compaction.Planner">Planner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-Runner" title="store/lsm/compaction.Runner">Runner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-CompactionResult" title="store/lsm/compaction.CompactionResult">CompactionResult</a></code></li><li><a class="syn-name" href="#v-compact-ok">compact-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compact-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-compact-tables">compact-tables</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compact-tables</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a>) <span class="tok-operator">-&gt;</span> ([<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a>) <span class="tok-keyword">%many</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-Runner" title="store/lsm/compaction.Runner">Runner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-CompactionResult" title="store/lsm/compaction.CompactionResult">CompactionResult</a></code></li><li><a class="syn-name" href="#v-from-lsm-flush-memtable">from-lsm-flush-memtable</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-lsm-flush-memtable</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a></code></li><li><a class="syn-name" href="#v-manifest-magic-hi">manifest-magic-hi</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">manifest-magic-hi</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-manifest-magic-lo">manifest-magic-lo</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">manifest-magic-lo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-manifest-max-tables">manifest-max-tables</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">manifest-max-tables</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-plan-pick">plan-pick</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">plan-pick</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-Planner" title="store/lsm/compaction.Planner">Planner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-Plan" title="store/lsm/compaction.Plan">Plan</a></code></li><li><a class="syn-name" href="#v-planner-default">planner-default</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">planner-default</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-Planner" title="store/lsm/compaction.Planner">Planner</a></code></li><li><a class="syn-name" href="#v-runner-default">runner-default</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">runner-default</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-Runner" title="store/lsm/compaction.Runner">Runner</a></code></li><li><a class="syn-name" href="#v-sst-block-iter-corrupt">sst-block-iter-corrupt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-corrupt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-sst-block-iter-destroy">sst-block-iter-destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-sst-block-iter-first">sst-block-iter-first</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-first</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-sst-block-iter-invalid">sst-block-iter-invalid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-invalid</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a></code></li><li><a class="syn-name" href="#v-sst-block-iter-is-tombstone">sst-block-iter-is-tombstone</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-is-tombstone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-sst-block-iter-key-addr">sst-block-iter-key-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-key-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-sst-block-iter-key-len">sst-block-iter-key-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-key-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-block-iter-new">sst-block-iter-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-new</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a></code></li><li><a class="syn-name" href="#v-sst-block-iter-next">sst-block-iter-next</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-next</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-sst-block-iter-seq">sst-block-iter-seq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sst-block-iter-val-addr">sst-block-iter-val-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-val-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-sst-block-iter-val-len">sst-block-iter-val-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-val-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-block-iter-valid">sst-block-iter-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-sst-file-bloom">sst-file-bloom</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-bloom</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a></code></li><li><a class="syn-name" href="#v-sst-file-destroy">sst-file-destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-sst-file-entry-count">sst-file-entry-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-entry-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-file-fd">sst-file-fd</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-fd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a></code></li><li><a class="syn-name" href="#v-sst-file-filter-page">sst-file-filter-page</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-filter-page</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-file-find-block">sst-file-find-block</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-find-block</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-file-get-cached-raw">sst-file-get-cached-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-get-cached-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstLookupResult" title="store/lsm/buffer-pool.SstLookupResult">SstLookupResult</a></code></li><li><a class="syn-name" href="#v-sst-file-get-raw">sst-file-get-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-get-raw</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstLookupResult" title="store/lsm/buffer-pool.SstLookupResult">SstLookupResult</a></code></li><li><a class="syn-name" href="#v-sst-file-id">sst-file-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-file-in-range">sst-file-in-range</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-in-range</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-sst-file-index-page">sst-file-index-page</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-index-page</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-file-invalid">sst-file-invalid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-invalid</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a></code></li><li><a class="syn-name" href="#v-sst-file-is-valid">sst-file-is-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-sst-file-level">sst-file-level</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-level</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-file-max-key-addr">sst-file-max-key-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-max-key-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-sst-file-max-key-len">sst-file-max-key-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-max-key-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-file-max-seq">sst-file-max-seq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-max-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sst-file-may-contain-key">sst-file-may-contain-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-may-contain-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-sst-file-min-key-addr">sst-file-min-key-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-min-key-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-sst-file-min-key-len">sst-file-min-key-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-min-key-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-file-min-seq">sst-file-min-seq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-min-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sst-file-num-data-blocks">sst-file-num-data-blocks</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-num-data-blocks</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-file-open">sst-file-open</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-open</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a></code></li><li><a class="syn-name" href="#v-sst-file-overlaps-range">sst-file-overlaps-range</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-overlaps-range</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-sst-file-pages">sst-file-pages</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-file-pages</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-files-overlap">sst-files-overlap</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-files-overlap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-sst-format-version">sst-format-version</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-format-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-index-magic">sst-index-magic</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-index-magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-magic-hi">sst-magic-hi</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-magic-hi</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-magic-lo">sst-magic-lo</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-magic-lo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-max-key-len">sst-max-key-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-max-key-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-max-merge-inputs">sst-max-merge-inputs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-max-merge-inputs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-status-cache-miss">sst-status-cache-miss</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-status-cache-miss</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-table-iter-corrupt">sst-table-iter-corrupt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-corrupt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-sst-table-iter-destroy">sst-table-iter-destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-sst-table-iter-first">sst-table-iter-first</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-first</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-sst-table-iter-invalid">sst-table-iter-invalid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-invalid</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a></code></li><li><a class="syn-name" href="#v-sst-table-iter-is-tombstone">sst-table-iter-is-tombstone</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-is-tombstone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-sst-table-iter-key-addr">sst-table-iter-key-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-key-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-sst-table-iter-key-len">sst-table-iter-key-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-key-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-table-iter-new">sst-table-iter-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a></code></li><li><a class="syn-name" href="#v-sst-table-iter-next">sst-table-iter-next</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-next</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-sst-table-iter-seek-raw">sst-table-iter-seek-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-seek-raw</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-sst-table-iter-seq">sst-table-iter-seq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sst-table-iter-val-addr">sst-table-iter-val-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-val-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-sst-table-iter-val-len">sst-table-iter-val-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-val-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-table-iter-valid">sst-table-iter-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-version-manifest-add-table">version-manifest-add-table</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-manifest-add-table</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-version-manifest-alloc-file-id">version-manifest-alloc-file-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-manifest-alloc-file-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-version-manifest-clear-tables">version-manifest-clear-tables</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-manifest-clear-tables</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-version-manifest-destroy">version-manifest-destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-manifest-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-version-manifest-flushed-seq">version-manifest-flushed-seq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-manifest-flushed-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-version-manifest-generation">version-manifest-generation</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-manifest-generation</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-version-manifest-get-table">version-manifest-get-table</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-manifest-get-table</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a></code></li><li><a class="syn-name" href="#v-version-manifest-invalid">version-manifest-invalid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-manifest-invalid</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a></code></li><li><a class="syn-name" href="#v-version-manifest-is-valid">version-manifest-is-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-manifest-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-version-manifest-level-count">version-manifest-level-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-manifest-level-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-version-manifest-load">version-manifest-load</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-manifest-load</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code></li><li><a class="syn-name" href="#v-version-manifest-new">version-manifest-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-manifest-new</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a></code></li><li><a class="syn-name" href="#v-version-manifest-next-file-id">version-manifest-next-file-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-manifest-next-file-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-version-manifest-remove-table-id">version-manifest-remove-table-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-manifest-remove-table-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a></code></li><li><a class="syn-name" href="#v-version-manifest-set-flushed-seq">version-manifest-set-flushed-seq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-manifest-set-flushed-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-version-manifest-sync">version-manifest-sync</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-manifest-sync</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code></li><li><a class="syn-name" href="#v-version-manifest-table-count">version-manifest-table-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-manifest-table-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-CompactionResult">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CompactionResult</strong></code><span class="doc-sig-links"><a href="#t-CompactionResult" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1868" title="View source at line 1868">Source</a></span></div>
<div class="doc-body">

Summary returned by `lsm-compact-tables` and `lsm-compact-level`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-CompactionResult"><code><strong class="tok-constructor">CompactionResult</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-CompactionResult" title="store/lsm/compaction.CompactionResult">CompactionResult</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">cres-status</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Status code (compact-ok, compact-err-io, compact-err-corrupt, compact-err-invalid, compact-err-empty).</div></li><li><code><span class="tok-variable">cres-output-count</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Number of output SstFiles written (may be 0 if all entries were dropped bottommost tombstones).</div></li><li><code><span class="tok-variable">cres-entries-read</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Total input entries scanned across all K merge streams.</div></li><li><code><span class="tok-variable">cres-entries-written</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Total clean entries written into output SSTable(s).</div></li><li><code><span class="tok-variable">cres-tombstones-dropped</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Number of deletion tombstones garbage-collected at bottommost level.</div></li><li><code><span class="tok-variable">cres-dups-dropped</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Number of shadowed older duplicate key versions discarded.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Plan">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Plan</strong></code><span class="doc-sig-links"><a href="#t-Plan" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1852" title="View source at line 1852">Source</a></span></div>
<div class="doc-body">

Selected compaction job describing source/target levels and input count.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Plan"><code><strong class="tok-constructor">Plan</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-Plan" title="store/lsm/compaction.Plan">Plan</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">valid</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">1 if a compaction job was selected, 0 if nothing to compact.</div></li><li><code><span class="tok-variable">source-level</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Source level (0 for L0 -&gt; L1, 1 for L1 -&gt; L2).</div></li><li><code><span class="tok-variable">target-level</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Destination level (1 or 2).</div></li><li><code><span class="tok-variable">is-bottommost</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">1 iff destination is the bottommost level (safe to drop tombstones!).</div></li><li><code><span class="tok-variable">input-count</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Number of input SstFile pointers written into caller's input array.</div></li><li><code><span class="tok-variable">pad</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Alignment padding word.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Planner">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Planner</strong></code><span class="doc-sig-links"><a href="#t-Planner" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1832" title="View source at line 1832">Source</a></span></div>
<div class="doc-body">

Policy knobs governing automatic leveled compaction triggers.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Planner"><code><strong class="tok-constructor">Planner</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-Planner" title="store/lsm/compaction.Planner">Planner</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">cpl-l0-trigger</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Number of L0 SSTables that triggers L0 -&gt; L1 compaction (default 4).</div></li><li><code><span class="tok-variable">cpl-l1-trigger</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Number of L1 SSTables that triggers L1 -&gt; L2 compaction (default 4).</div></li><li><code><span class="tok-variable">cpl-max-output-blocks</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Maximum 4 KiB data blocks per output SSTable before splitting (default 64).</div></li><li><code><span class="tok-variable">cpl-pad</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Alignment padding word.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Runner">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Runner</strong></code><span class="doc-sig-links"><a href="#t-Runner" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1844" title="View source at line 1844">Source</a></span></div>
<div class="doc-body">

Execution parameters for `lsm-compact-tables`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Runner"><code><strong class="tok-constructor">Runner</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-Runner" title="store/lsm/compaction.Runner">Runner</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">max-output-blocks</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Maximum 4 KiB data blocks per output SSTable (0 = unlimited).</div></li><li><code><span class="tok-variable">bits-per-key</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">BlockedBloom bits per key for compacted output SSTables (default 10).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SstBlockIter">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SstBlockIter</strong></code><span class="doc-sig-links"><a href="#t-SstBlockIter" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L822" title="View source at line 822">Source</a></span></div>
<div class="doc-body">

8-byte POD handle to a sequential iterator over one 4 KiB SSTable data block.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SstBlockIter"><code><strong class="tok-constructor">SstBlockIter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">slab-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the iterator's 4 KiB DMA workspace slab (0 = invalid).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SstFile">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SstFile</strong></code><span class="doc-sig-links"><a href="#t-SstFile" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L345" title="View source at line 345">Source</a></span></div>
<div class="doc-body">

8-byte POD handle to an opened, CRC32C-validated immutable SSTable.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SstFile"><code><strong class="tok-constructor">SstFile</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">sst-meta-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the SSTable's 4 KiB-aligned DMA metadata/filter/index slab (0 = invalid).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SstTableIter">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SstTableIter</strong></code><span class="doc-sig-links"><a href="#t-SstTableIter" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L995" title="View source at line 995">Source</a></span></div>
<div class="doc-body">

8-byte POD handle to a full-SSTable sequential/seekable iterator.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SstTableIter"><code><strong class="tok-constructor">SstTableIter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">slab-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the iterator's 8 KiB DMA slab (0 = invalid).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-VersionManifest">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">VersionManifest</strong></code><span class="doc-sig-links"><a href="#t-VersionManifest" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1487" title="View source at line 1487">Source</a></span></div>
<div class="doc-body">

8-byte POD handle to the LSM engine's active leveled `VersionManifest`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-VersionManifest"><code><strong class="tok-constructor">VersionManifest</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">slab-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the manifest's 8 KiB DMA slab (0 = invalid).</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-compact-err-corrupt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compact-err-corrupt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-compact-err-corrupt" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L292" title="View source at line 292">Source</a></span></div>
<div class="doc-body">

Compaction status: input SSTable block failed CRC32C or format validation (`2`).

</div>
</article>

<article class="doc-entry" id="v-compact-err-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compact-err-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-compact-err-empty" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L304" title="View source at line 304">Source</a></span></div>
<div class="doc-body">

Compaction status: nothing eligible to compact (`4`).

</div>
</article>

<article class="doc-entry" id="v-compact-err-invalid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compact-err-invalid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-compact-err-invalid" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L298" title="View source at line 298">Source</a></span></div>
<div class="doc-body">

Compaction status: invalid arguments or allocation failure (`3`).

</div>
</article>

<article class="doc-entry" id="v-compact-err-io">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compact-err-io</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-compact-err-io" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L286" title="View source at line 286">Source</a></span></div>
<div class="doc-body">

Compaction status: disk read, write, open, or fsync failed (`1`).

</div>
</article>

<article class="doc-entry" id="v-compact-level">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compact-level</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-Planner" title="store/lsm/compaction.Planner">Planner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-Runner" title="store/lsm/compaction.Runner">Runner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-CompactionResult" title="store/lsm/compaction.CompactionResult">CompactionResult</a></code><span class="doc-sig-links"><a href="#v-compact-level" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L2214" title="View source at line 2214">Source</a></span></div>
<div class="doc-body">

Execute one planned leveled compaction step (L0 -> L1 or L1 -> L2) and
atomically switch + `fsync` the durable `VersionManifest` on `manifest-fd`.
Old input SSTables are retired ONLY AFTER `version-manifest-sync` succeeds.

</div>
</article>

<article class="doc-entry" id="v-compact-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compact-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-compact-ok" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L280" title="View source at line 280">Source</a></span></div>
<div class="doc-body">

Compaction status: completed cleanly (`0`).

</div>
</article>

<article class="doc-entry" id="v-compact-tables">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compact-tables</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a>) <span class="tok-operator">-&gt;</span> ([<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a>) <span class="tok-keyword">%many</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-Runner" title="store/lsm/compaction.Runner">Runner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-CompactionResult" title="store/lsm/compaction.CompactionResult">CompactionResult</a></code><span class="doc-sig-links"><a href="#v-compact-tables" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L2136" title="View source at line 2136">Source</a></span></div>
<div class="doc-body">

Leveled K-Way Merge Compaction (`lsm-compact-tables`):
merges `n-inputs` overlapping SSTables (pointers in `inputs-arr`) in sorted
`(key ASC, seq-no DESC)` order, deduplicating shadowed older versions of
identical keys, dropping tombstones ONLY when `is-bottommost` is `True`
(preserving tombstones at non-bottom levels so lower-level keys never
resurrect!), writing clean output SSTable(s) with fresh `BlockedBloom` +
`"SIDX"` Index + CRC32C blocks + `fsync`, and populating `outputs-arr`
(up to `max-outputs` `SstFile` metadata addresses).

</div>
</article>

<article class="doc-entry" id="v-from-lsm-flush-memtable">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-lsm-flush-memtable</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a></code><span class="doc-sig-links"><a href="#v-from-lsm-flush-memtable" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1430" title="View source at line 1430">Source</a></span></div>
<div class="doc-body">

Stream a frozen `LsmMemTable` in sorted `(key ASC, seq-no DESC)` order
into a durable L0 (or specified `level`) `SstFile` (Data blocks +
`BlockedBloom` + `"SIDX"` Index + 4 KiB `"CNCHSST1"` Footer), writing and
`fsync`ing through `WalDiskOps r`.

Deduplicates multiple in-MemTable versions of the same user key (keeping
only the newest `seq-no`) while preserving deletion tombstones so shadowed
lower-level keys never resurrect.

</div>
</article>

<article class="doc-entry" id="v-manifest-magic-hi">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">manifest-magic-hi</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-manifest-magic-hi" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L268" title="View source at line 268">Source</a></span></div>
<div class="doc-body">

Upper 4 bytes of durable manifest magic `"CNCHMAN1"` (`"MAN1"` LE = `0x314E414D`).

</div>
</article>

<article class="doc-entry" id="v-manifest-magic-lo">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">manifest-magic-lo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-manifest-magic-lo" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L262" title="View source at line 262">Source</a></span></div>
<div class="doc-body">

Lower 4 bytes of durable manifest magic `"CNCHMAN1"` (`"CNCH"` LE = `0x48434E43`).

</div>
</article>

<article class="doc-entry" id="v-manifest-max-tables">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">manifest-max-tables</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-manifest-max-tables" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L274" title="View source at line 274">Source</a></span></div>
<div class="doc-body">

Maximum active SSTables tracked in one 4 KiB atomic manifest superblock (`128`).

</div>
</article>

<article class="doc-entry" id="v-plan-pick">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">plan-pick</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-Planner" title="store/lsm/compaction.Planner">Planner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-Plan" title="store/lsm/compaction.Plan">Plan</a></code><span class="doc-sig-links"><a href="#v-plan-pick" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1940" title="View source at line 1940">Source</a></span></div>
<div class="doc-body">

Pick the next leveled compaction job from `vm`, populating `inputs-arr`
(an array of up to `sst-max-merge-inputs` `I64` `sst-meta-addr` pointers).
When `force` is `True`, compacts even if level counts are below trigger thresholds
(preferring L0 -> L1 first, then L1 -> L2).

Tombstone GC safety: sets `cp-is-bottommost = 1` ONLY when `target-level == 2`
(preserving tombstones at L1 so shadowed keys in L2 NEVER resurrect!).

</div>
</article>

<article class="doc-entry" id="v-planner-default">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">planner-default</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-Planner" title="store/lsm/compaction.Planner">Planner</a></code><span class="doc-sig-links"><a href="#v-planner-default" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1885" title="View source at line 1885">Source</a></span></div>
<div class="doc-body">

Construct default leveled `CompactionPlanner` (L0 trigger 4, L1 trigger 4, 64 blocks/SST).

</div>
</article>

<article class="doc-entry" id="v-runner-default">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">runner-default</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-Runner" title="store/lsm/compaction.Runner">Runner</a></code><span class="doc-sig-links"><a href="#v-runner-default" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1891" title="View source at line 1891">Source</a></span></div>
<div class="doc-body">

Construct default `CompactionRunner` (64 blocks/SST, 10 bits/key Bloom).

</div>
</article>

<article class="doc-entry" id="v-sst-block-iter-corrupt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-corrupt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-sst-block-iter-corrupt" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L944" title="View source at line 944">Source</a></span></div>
<div class="doc-body">

Return `True` iff the underlying block failed CRC32C or format validation (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-block-iter-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-sst-block-iter-destroy" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L840" title="View source at line 840">Source</a></span></div>
<div class="doc-body">

Free an `SstBlockIter`'s 4 KiB DMA workspace.

</div>
</article>

<article class="doc-entry" id="v-sst-block-iter-first">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-first</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-sst-block-iter-first" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L901" title="View source at line 901">Source</a></span></div>
<div class="doc-body">

Validate CRC32C of `blk-addr` via `sst-block-open-raw` and position `it`
on the first entry (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-block-iter-invalid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-invalid</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a></code><span class="doc-sig-links"><a href="#v-sst-block-iter-invalid" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L829" title="View source at line 829">Source</a></span></div>
<div class="doc-body">

Construct an invalid sentinel `SstBlockIter`.

</div>
</article>

<article class="doc-entry" id="v-sst-block-iter-is-tombstone">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-is-tombstone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-sst-block-iter-is-tombstone" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L982" title="View source at line 982">Source</a></span></div>
<div class="doc-body">

Return the tombstone flag (`0` = live, `1` = tombstone) of the current entry (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-block-iter-key-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-key-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-sst-block-iter-key-addr" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L952" title="View source at line 952">Source</a></span></div>
<div class="doc-body">

Return raw DMA pointer to the reconstructed full key of the current entry (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-block-iter-key-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-key-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-block-iter-key-len" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L958" title="View source at line 958">Source</a></span></div>
<div class="doc-body">

Return byte length of the current entry's key (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-block-iter-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-new</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a></code><span class="doc-sig-links"><a href="#v-sst-block-iter-new" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L833" title="View source at line 833">Source</a></span></div>
<div class="doc-body">

Allocate a reusable 4 KiB DMA workspace for `SstBlockIter`.

</div>
</article>

<article class="doc-entry" id="v-sst-block-iter-next">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-next</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-sst-block-iter-next" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L922" title="View source at line 922">Source</a></span></div>
<div class="doc-body">

Advance `it` to the next entry in the current 4 KiB SSTable block (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-block-iter-seq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-sst-block-iter-seq" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L976" title="View source at line 976">Source</a></span></div>
<div class="doc-body">

Return the 64-bit MVCC sequence number of the current entry (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-block-iter-val-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-val-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-sst-block-iter-val-addr" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L964" title="View source at line 964">Source</a></span></div>
<div class="doc-body">

Return raw DMA pointer to the current entry's value bytes (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-block-iter-val-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-val-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-block-iter-val-len" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L970" title="View source at line 970">Source</a></span></div>
<div class="doc-body">

Return byte length of the current entry's value (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-block-iter-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-iter-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstBlockIter" title="store/lsm/compaction.SstBlockIter">SstBlockIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-sst-block-iter-valid" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L936" title="View source at line 936">Source</a></span></div>
<div class="doc-body">

Return `True` iff `it` points to a valid decoded block entry (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-file-bloom">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-bloom</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a></code><span class="doc-sig-links"><a href="#v-sst-file-bloom" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L464" title="View source at line 464">Source</a></span></div>
<div class="doc-body">

Return the zero-copy non-owning `BlockedBloom` attached to `f`'s cached filter slab (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-file-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-sst-file-destroy" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L364" title="View source at line 364">Source</a></span></div>
<div class="doc-body">

Release the DMA slab holding `f`'s footer, cached Bloom filter, and Index. Idempotent.

</div>
</article>

<article class="doc-entry" id="v-sst-file-entry-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-entry-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-file-entry-count" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L422" title="View source at line 422">Source</a></span></div>
<div class="doc-body">

Return the number of distinct entries stored in `f` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-file-fd">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-fd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a></code><span class="doc-sig-links"><a href="#v-sst-file-fd" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L390" title="View source at line 390">Source</a></span></div>
<div class="doc-body">

Return the open file descriptor `Fd` backing `f` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-file-filter-page">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-filter-page</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-file-filter-page" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L410" title="View source at line 410">Source</a></span></div>
<div class="doc-body">

Return the starting 4 KiB page number of the `BlockedBloom` filter block (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-file-find-block">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-find-block</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-file-find-block" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L587" title="View source at line 587">Source</a></span></div>
<div class="doc-body">

Find the data block `page-no` that could contain `(key-addr, key-len)` via
O(log B) binary search on `f`'s in-memory DMA Index block (`#[no-alloc]`).
Returns `0xFFFFFFFF` if `key` exceeds every data block's `last-key`.

</div>
</article>

<article class="doc-entry" id="v-sst-file-get-cached-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-get-cached-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstLookupResult" title="store/lsm/buffer-pool.SstLookupResult">SstLookupResult</a></code><span class="doc-sig-links"><a href="#v-sst-file-get-cached-raw" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L611" title="View source at line 611">Source</a></span></div>
<div class="doc-body">

Zero-allocation (`#[no-alloc]`) cached point lookup in `f` backed by
`S3FifoPool`:
  1. Rejects keys outside `[min-key, max-key]` in O(1).
  2. Probes single-cache-line `BlockedBloom`; returns `sst-status-not-found`
     immediately on definite absence.
  3. Binary-searches `"SIDX"` index to locate `page-no`.
  4. Probes `S3FifoPool` via `pool-pin-hit`. On hit, runs `sst-block-get-raw`
     (verifying Castagnoli CRC32C), copies matched value into `out-val-addr`
     (when non-zero), and unpins the frame before returning!
  5. On buffer-pool miss, returns status `sst-status-cache-miss` (`5`) with
     `sst-val-off = page-no` so `sst-file-get-raw` can load the page from disk.

</div>
</article>

<article class="doc-entry" id="v-sst-file-get-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-get-raw</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstLookupResult" title="store/lsm/buffer-pool.SstLookupResult">SstLookupResult</a></code><span class="doc-sig-links"><a href="#v-sst-file-get-raw" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L637" title="View source at line 637">Source</a></span></div>
<div class="doc-body">

Full SSTable point lookup backed by `S3FifoPool` and `WalDiskOps r`:
uses the `#[no-alloc]` `sst-file-get-cached-raw` fast path on buffer-pool
hits, and transparently pins + loads the 4 KiB data block via
`ops.wal-disk-pread-dma` on cache misses (verifying Castagnoli CRC32C).

</div>
</article>

<article class="doc-entry" id="v-sst-file-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-file-id" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L378" title="View source at line 378">Source</a></span></div>
<div class="doc-body">

Return the unique monotonic `file-id` of `f` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-file-in-range">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-in-range</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-sst-file-in-range" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L479" title="View source at line 479">Source</a></span></div>
<div class="doc-body">

Return `True` iff `(key-addr, key-len)` falls inside `f`'s `[min-key, max-key]` bounds (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-file-index-page">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-index-page</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-file-index-page" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L416" title="View source at line 416">Source</a></span></div>
<div class="doc-body">

Return the starting 4 KiB page number of the `"SIDX"` index block (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-file-invalid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-invalid</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a></code><span class="doc-sig-links"><a href="#v-sst-file-invalid" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L352" title="View source at line 352">Source</a></span></div>
<div class="doc-body">

Construct an invalid sentinel `SstFile`.

</div>
</article>

<article class="doc-entry" id="v-sst-file-is-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-sst-file-is-valid" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L358" title="View source at line 358">Source</a></span></div>
<div class="doc-body">

Return `True` iff `f` refers to a live, opened `SstFile` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-file-level">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-level</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-file-level" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L384" title="View source at line 384">Source</a></span></div>
<div class="doc-body">

Return the LSM level (`0`, `1`, or `2`) of `f` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-file-max-key-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-max-key-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-sst-file-max-key-addr" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L452" title="View source at line 452">Source</a></span></div>
<div class="doc-body">

Return the raw DMA pointer to `f`'s largest key (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-file-max-key-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-max-key-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-file-max-key-len" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L458" title="View source at line 458">Source</a></span></div>
<div class="doc-body">

Return the byte length of `f`'s largest key (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-file-max-seq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-max-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-sst-file-max-seq" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L434" title="View source at line 434">Source</a></span></div>
<div class="doc-body">

Return the maximum MVCC sequence number stored in `f` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-file-may-contain-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-may-contain-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-sst-file-may-contain-key" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L493" title="View source at line 493">Source</a></span></div>
<div class="doc-body">

Return `True` iff `(key-addr, key-len)` is within `[min-key, max-key]` AND
passes `f`'s single-cache-line `BlockedBloom` filter (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-file-min-key-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-min-key-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-sst-file-min-key-addr" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L440" title="View source at line 440">Source</a></span></div>
<div class="doc-body">

Return the raw DMA pointer to `f`'s smallest key (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-file-min-key-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-min-key-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-file-min-key-len" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L446" title="View source at line 446">Source</a></span></div>
<div class="doc-body">

Return the byte length of `f`'s smallest key (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-file-min-seq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-min-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-sst-file-min-seq" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L428" title="View source at line 428">Source</a></span></div>
<div class="doc-body">

Return the minimum MVCC sequence number stored in `f` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-file-num-data-blocks">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-num-data-blocks</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-file-num-data-blocks" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L404" title="View source at line 404">Source</a></span></div>
<div class="doc-body">

Return the number of 4 KiB prefix-compressed data blocks in `f` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-file-open">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-open</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a></code><span class="doc-sig-links"><a href="#v-sst-file-open" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L675" title="View source at line 675">Source</a></span></div>
<div class="doc-body">

Open and validate an on-disk SSTable from `fd` whose total length is
`file-pages` 4 KiB pages (`>= 4`). Verifies `"CNCHSST1"` footer CRC32C,
loads and CRC32C-attaches the `BlockedBloom` filter, and loads and
CRC32C-verifies the `"SIDX"` index block into one contiguous DMA slab.

</div>
</article>

<article class="doc-entry" id="v-sst-file-overlaps-range">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-overlaps-range</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-sst-file-overlaps-range" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L502" title="View source at line 502">Source</a></span></div>
<div class="doc-body">

Return `True` iff `f`'s `[min-key, max-key]` overlaps `[start-key, end-key]`
(`end-len == 0` denotes an unbounded upper limit, `#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-file-pages">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-file-pages</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-file-pages" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L398" title="View source at line 398">Source</a></span></div>
<div class="doc-body">

Return the total number of 4 KiB pages in `f` including footer (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-files-overlap">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-files-overlap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-sst-files-overlap" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L515" title="View source at line 515">Source</a></span></div>
<div class="doc-body">

Return `True` iff SSTables `a` and `b` have overlapping key ranges (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-format-version">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-format-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-format-version" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L238" title="View source at line 238">Source</a></span></div>
<div class="doc-body">

SSTable on-disk format version (`1`).

</div>
</article>

<article class="doc-entry" id="v-sst-index-magic">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-index-magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-index-magic" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L232" title="View source at line 232">Source</a></span></div>
<div class="doc-body">

Little-endian SSTable index block magic `"SIDX"` (`0x58444953`).

</div>
</article>

<article class="doc-entry" id="v-sst-magic-hi">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-magic-hi</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-magic-hi" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L226" title="View source at line 226">Source</a></span></div>
<div class="doc-body">

Upper 4 bytes of SSTable footer magic `"CNCHSST1"` (`"SST1"` LE = `0x31545353`).

</div>
</article>

<article class="doc-entry" id="v-sst-magic-lo">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-magic-lo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-magic-lo" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L220" title="View source at line 220">Source</a></span></div>
<div class="doc-body">

Lower 4 bytes of SSTable footer magic `"CNCHSST1"` (`"CNCH"` LE = `0x48434E43`).

</div>
</article>

<article class="doc-entry" id="v-sst-max-key-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-max-key-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-max-key-len" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L244" title="View source at line 244">Source</a></span></div>
<div class="doc-body">

Maximum inline key byte length supported by SSTable footer/index (`1024` bytes).

</div>
</article>

<article class="doc-entry" id="v-sst-max-merge-inputs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-max-merge-inputs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-max-merge-inputs" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L250" title="View source at line 250">Source</a></span></div>
<div class="doc-body">

Maximum number of simultaneous input SSTables merged in one compaction pass (`32`).

</div>
</article>

<article class="doc-entry" id="v-sst-status-cache-miss">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-status-cache-miss</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-status-cache-miss" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L256" title="View source at line 256">Source</a></span></div>
<div class="doc-body">

Lookup status returned by `sst-file-get-cached-raw` when target page is not cached (`5`).

</div>
</article>

<article class="doc-entry" id="v-sst-table-iter-corrupt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-corrupt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-sst-table-iter-corrupt" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1113" title="View source at line 1113">Source</a></span></div>
<div class="doc-body">

Return `True` iff any block read by `it` failed CRC32C or format checks (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-table-iter-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-sst-table-iter-destroy" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1021" title="View source at line 1021">Source</a></span></div>
<div class="doc-body">

Free an `SstTableIter`'s 8 KiB DMA slab.

</div>
</article>

<article class="doc-entry" id="v-sst-table-iter-first">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-first</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-sst-table-iter-first" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1055" title="View source at line 1055">Source</a></span></div>
<div class="doc-body">

Position `it` on the first entry of its SSTable.

</div>
</article>

<article class="doc-entry" id="v-sst-table-iter-invalid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-invalid</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a></code><span class="doc-sig-links"><a href="#v-sst-table-iter-invalid" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1002" title="View source at line 1002">Source</a></span></div>
<div class="doc-body">

Construct an invalid sentinel `SstTableIter`.

</div>
</article>

<article class="doc-entry" id="v-sst-table-iter-is-tombstone">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-is-tombstone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-sst-table-iter-is-tombstone" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1151" title="View source at line 1151">Source</a></span></div>
<div class="doc-body">

Return the tombstone flag (`0` or `1`) of the current entry (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-table-iter-key-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-key-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-sst-table-iter-key-addr" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1121" title="View source at line 1121">Source</a></span></div>
<div class="doc-body">

Return raw DMA pointer to the current entry's key (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-table-iter-key-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-key-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-table-iter-key-len" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1127" title="View source at line 1127">Source</a></span></div>
<div class="doc-body">

Return byte length of the current entry's key (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-table-iter-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a></code><span class="doc-sig-links"><a href="#v-sst-table-iter-new" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1006" title="View source at line 1006">Source</a></span></div>
<div class="doc-body">

Allocate a streaming `SstTableIter` bound to `f`.

</div>
</article>

<article class="doc-entry" id="v-sst-table-iter-next">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-next</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-sst-table-iter-next" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1088" title="View source at line 1088">Source</a></span></div>
<div class="doc-body">

Advance `it` to the next entry across data block boundaries.

</div>
</article>

<article class="doc-entry" id="v-sst-table-iter-seek-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-seek-raw</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-sst-table-iter-seek-raw" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1074" title="View source at line 1074">Source</a></span></div>
<div class="doc-body">

Seek `it` to the first entry whose key is `>= (key-addr, key-len)` using
the cached `"SIDX"` index block (`key-len == 0` seeks to the first entry).

</div>
</article>

<article class="doc-entry" id="v-sst-table-iter-seq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-sst-table-iter-seq" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1145" title="View source at line 1145">Source</a></span></div>
<div class="doc-body">

Return the 64-bit MVCC sequence number of the current entry (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-table-iter-val-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-val-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-sst-table-iter-val-addr" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1133" title="View source at line 1133">Source</a></span></div>
<div class="doc-body">

Return raw DMA pointer to the current entry's value (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-table-iter-val-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-val-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-table-iter-val-len" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1139" title="View source at line 1139">Source</a></span></div>
<div class="doc-body">

Return byte length of the current entry's value (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-table-iter-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-table-iter-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstTableIter" title="store/lsm/compaction.SstTableIter">SstTableIter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-sst-table-iter-valid" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1107" title="View source at line 1107">Source</a></span></div>
<div class="doc-body">

Return `True` iff `it` points to a valid entry (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-version-manifest-add-table">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-manifest-add-table</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-version-manifest-add-table" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1631" title="View source at line 1631">Source</a></span></div>
<div class="doc-body">

Append an opened `SstFile` to `vm` (`#[no-alloc]`). Returns `False` if full or invalid.

</div>
</article>

<article class="doc-entry" id="v-version-manifest-alloc-file-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-manifest-alloc-file-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-version-manifest-alloc-file-id" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1582" title="View source at line 1582">Source</a></span></div>
<div class="doc-body">

Allocate and advance the next monotonic SSTable `file-id` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-version-manifest-clear-tables">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-manifest-clear-tables</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-version-manifest-clear-tables" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1530" title="View source at line 1530">Source</a></span></div>
<div class="doc-body">

Destroy every tracked `SstFile` in `vm` and clear the table list.

</div>
</article>

<article class="doc-entry" id="v-version-manifest-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-manifest-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-version-manifest-destroy" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1540" title="View source at line 1540">Source</a></span></div>
<div class="doc-body">

Destroy all tracked `SstFile`s and unmap `vm`'s DMA slab. Idempotent.

</div>
</article>

<article class="doc-entry" id="v-version-manifest-flushed-seq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-manifest-flushed-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-version-manifest-flushed-seq" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1560" title="View source at line 1560">Source</a></span></div>
<div class="doc-body">

Return the highest sequence number durably flushed into SSTables (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-version-manifest-generation">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-manifest-generation</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-version-manifest-generation" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1554" title="View source at line 1554">Source</a></span></div>
<div class="doc-body">

Return the current committed manifest generation (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-version-manifest-get-table">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-manifest-get-table</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a></code><span class="doc-sig-links"><a href="#v-version-manifest-get-table" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1623" title="View source at line 1623">Source</a></span></div>
<div class="doc-body">

Return the `idx`-th active `SstFile` handle (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-version-manifest-invalid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-manifest-invalid</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a></code><span class="doc-sig-links"><a href="#v-version-manifest-invalid" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1494" title="View source at line 1494">Source</a></span></div>
<div class="doc-body">

Construct an invalid sentinel `VersionManifest`.

</div>
</article>

<article class="doc-entry" id="v-version-manifest-is-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-manifest-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-version-manifest-is-valid" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1500" title="View source at line 1500">Source</a></span></div>
<div class="doc-body">

Return `True` iff `vm` refers to a live `VersionManifest` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-version-manifest-level-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-manifest-level-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-version-manifest-level-count" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1615" title="View source at line 1615">Source</a></span></div>
<div class="doc-body">

Return the number of active SSTables at `level` (`0`, `1`, or `2`, `#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-version-manifest-load">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-manifest-load</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code><span class="doc-sig-links"><a href="#v-version-manifest-load" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1783" title="View source at line 1783">Source</a></span></div>
<div class="doc-body">

Load the highest valid generation from double-buffered manifest pages `0`
and `1` of `manifest-fd`, opening and CRC32C-validating all referenced
SSTables via `open-sst`.

If neither slot contains a valid manifest (brand-new database before first
flush), resets `vm` to generation `0` and returns `IoOk`.

</div>
</article>

<article class="doc-entry" id="v-version-manifest-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-manifest-new</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a></code><span class="doc-sig-links"><a href="#v-version-manifest-new" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1506" title="View source at line 1506">Source</a></span></div>
<div class="doc-body">

Allocate an empty `VersionManifest` (generation `0`, `next-file-id = 1`).

</div>
</article>

<article class="doc-entry" id="v-version-manifest-next-file-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-manifest-next-file-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-version-manifest-next-file-id" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1576" title="View source at line 1576">Source</a></span></div>
<div class="doc-body">

Return the next monotonic SSTable `file-id` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-version-manifest-remove-table-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-manifest-remove-table-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-SstFile" title="store/lsm/compaction.SstFile">SstFile</a></code><span class="doc-sig-links"><a href="#v-version-manifest-remove-table-id" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1681" title="View source at line 1681">Source</a></span></div>
<div class="doc-body">

Remove `file-id` from `vm` without destroying its `SstFile` slab,
returning the removed `SstFile` handle (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-version-manifest-set-flushed-seq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-manifest-set-flushed-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-version-manifest-set-flushed-seq" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1566" title="View source at line 1566">Source</a></span></div>
<div class="doc-body">

Update `flushed-seq` monotonically (`max(old, seq)`, `#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-version-manifest-sync">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-manifest-sync</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code><span class="doc-sig-links"><a href="#v-version-manifest-sync" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1714" title="View source at line 1714">Source</a></span></div>
<div class="doc-body">

Atomically commit `vm` to `manifest-fd` by incrementing `generation`,
writing the CRC32C-protected 4 KiB superblock to alternating slot
`(generation & 1)`, and calling `wal-disk-fsync`.

</div>
</article>

<article class="doc-entry" id="v-version-manifest-table-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-manifest-table-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/compaction/#t-VersionManifest" title="store/lsm/compaction.VersionManifest">VersionManifest</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-version-manifest-table-count" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/compaction/source/#L1593" title="View source at line 1593">Source</a></span></div>
<div class="doc-body">

Return the total number of active SSTables across all levels (`#[no-alloc]`).

</div>
</article>
