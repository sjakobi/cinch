# store/lsm/mem-table

Zero-allocation (`#[no-alloc]` hot-path) 4 KiB-aligned DMA-backed ordered MemTable (`store/lsm/mem-table`) for the Cinch NVMe-native LSM storage engine.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import store/lsm/mem-table</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/store/lsm/mem-table/source/">View source</a><a href="/packages/search/?q=%2Bstore/lsm/mem-table">Search module</a><a href="/reference-sources/store/lsm/mem-table.cinch" download="mem-table.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [engine/types](../../engine/types.md), [prim/atomic](../../prim/atomic.md).

<details class="doc-notes"><summary>Module notes</summary>

Zero-allocation (`#[no-alloc]` hot-path) 4 KiB-aligned DMA-backed ordered
MemTable (`Store.Lsm.MemTable`) for the Cinch NVMe-native LSM storage engine.

Architecture:
  * Backed by a single contiguous 4 KiB-aligned `engine-dma-alloc` slab
    holding the header, sentinel forward pointers, scratch predecessor array,
    and an 8-byte-aligned bump-allocated node arena.
  * Stores `(key, value, seq-no :: U64, is-tombstone :: U8)` entries ordered
    strictly by `(key ASC, seq-no DESC)` in a fixed-height (`12`-level)
    deterministic PRNG skiplist (branching factor 1/4).
  * Zero heap allocations and zero atomic RC ops on `memtable-put-raw`,
    `memtable-delete-raw`, `memtable-get-raw` (at snapshot `read-seq`),
    `memtable-iter-first`/`memtable-iter-next`/`memtable-iter-seek-raw`,
    `memtable-approx-bytes`, and O(1) `memtable-freeze`.

</details>

<details class="doc-synopsis"><summary>Synopsis (43 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Iter">Iter</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Iter</strong></code></li><li><a class="syn-name" href="#t-Lookup">Lookup</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Lookup</strong></code></li><li><a class="syn-name" href="#t-Table">Table</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Table</strong></code></li><li><a class="syn-name" href="#v-memtable-approx-bytes">memtable-approx-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-approx-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-memtable-arena-used">memtable-arena-used</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-arena-used</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-memtable-capacity">memtable-capacity</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-memtable-count">memtable-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-memtable-delete-raw">memtable-delete-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-delete-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-memtable-destroy">memtable-destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-memtable-freeze">memtable-freeze</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-freeze</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-memtable-get-raw">memtable-get-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-get-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Lookup" title="store/lsm/mem-table.Lookup">Lookup</a></code></li><li><a class="syn-name" href="#v-memtable-insert-raw">memtable-insert-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-insert-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-memtable-invalid">memtable-invalid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-invalid</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a></code></li><li><a class="syn-name" href="#v-memtable-is-frozen">memtable-is-frozen</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-is-frozen</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-memtable-is-valid">memtable-is-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-memtable-iter-first">memtable-iter-first</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-iter-first</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a></code></li><li><a class="syn-name" href="#v-memtable-iter-invalid">memtable-iter-invalid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-iter-invalid</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a></code></li><li><a class="syn-name" href="#v-memtable-iter-is-tombstone">memtable-iter-is-tombstone</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-iter-is-tombstone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-memtable-iter-key-addr">memtable-iter-key-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-iter-key-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-memtable-iter-key-len">memtable-iter-key-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-iter-key-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-memtable-iter-next">memtable-iter-next</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-iter-next</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a></code></li><li><a class="syn-name" href="#v-memtable-iter-seek-raw">memtable-iter-seek-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-iter-seek-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a></code></li><li><a class="syn-name" href="#v-memtable-iter-seq">memtable-iter-seq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-iter-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-memtable-iter-val-addr">memtable-iter-val-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-iter-val-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-memtable-iter-val-len">memtable-iter-val-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-iter-val-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-memtable-iter-valid">memtable-iter-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-iter-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-memtable-max-seq">memtable-max-seq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-max-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-memtable-min-seq">memtable-min-seq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-min-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-memtable-new">memtable-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a></code></li><li><a class="syn-name" href="#v-memtable-new-seeded">memtable-new-seeded</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-new-seeded</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a></code></li><li><a class="syn-name" href="#v-memtable-put-raw">memtable-put-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-put-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-memtable-reset">memtable-reset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">memtable-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-mt-err-frozen">mt-err-frozen</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mt-err-frozen</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-mt-err-full">mt-err-full</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mt-err-full</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-mt-err-invalid">mt-err-invalid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mt-err-invalid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-mt-invalid-off">mt-invalid-off</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mt-invalid-off</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-mt-max-height">mt-max-height</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mt-max-height</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-mt-min-slab-bytes">mt-min-slab-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mt-min-slab-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-mt-ok">mt-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mt-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-mt-status-found">mt-status-found</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mt-status-found</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-mt-status-invalid">mt-status-invalid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mt-status-invalid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-mt-status-not-found">mt-status-not-found</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mt-status-not-found</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-mt-status-tombstone">mt-status-tombstone</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mt-status-tombstone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Iter">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Iter</strong></code><span class="doc-sig-links"><a href="#t-Iter" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L221" title="View source at line 221">Source</a></span></div>
<div class="doc-body">

16-byte POD ordered range-scan cursor over an `LsmMemTable`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Iter"><code><strong class="tok-constructor">Iter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">mi-slab-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the owning MemTable DMA slab (0 = invalid).</div></li><li><code><span class="tok-variable">mi-node-off</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Byte offset of the current skiplist node inside the DMA slab (mt-invalid-off when exhausted).</div></li><li><code><span class="tok-variable">mi-valid</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Validity flag (1 = positioned on a valid entry, 0 = exhausted / invalid).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Lookup">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Lookup</strong></code><span class="doc-sig-links"><a href="#t-Lookup" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L205" title="View source at line 205">Source</a></span></div>
<div class="doc-body">

32-byte POD result of a zero-allocation snapshot MemTable point lookup.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Lookup"><code><strong class="tok-constructor">Lookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Lookup" title="store/lsm/mem-table.Lookup">Lookup</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">ml-status</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Lookup status (mt-status-found, mt-status-not-found, mt-status-tombstone, mt-status-invalid).</div></li><li><code><span class="tok-variable">ml-val-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Byte length of the matched value (0 for tombstones or misses).</div></li><li><code><span class="tok-variable">ml-val-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Direct zero-copy DMA pointer to the value bytes inside the MemTable slab (0 if absent).</div></li><li><code><span class="tok-variable">ml-seq-no</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">64-bit MVCC sequence number of the matched entry (0 if absent).</div></li><li><code><span class="tok-variable">ml-is-tombstone</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Tombstone flag (1 = tombstone, 0 = live value).</div></li><li><code><span class="tok-variable">ml-pad</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Alignment padding word.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Table">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Table</strong></code><span class="doc-sig-links"><a href="#t-Table" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L199" title="View source at line 199">Source</a></span></div>
<div class="doc-body">

8-byte POD handle to a 4 KiB-aligned DMA-backed ordered MemTable.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Table"><code><strong class="tok-constructor">Table</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">mt-slab-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the 4 KiB-aligned DMA slab (0 = invalid).</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-memtable-approx-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-approx-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-memtable-approx-bytes" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L485" title="View source at line 485">Source</a></span></div>
<div class="doc-body">

Return the approximate byte size of entries stored in `mt` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-memtable-arena-used">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-arena-used</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-memtable-arena-used" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L492" title="View source at line 492">Source</a></span></div>
<div class="doc-body">

Return the current DMA arena bump cursor offset in bytes (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-memtable-capacity">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-memtable-capacity" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L499" title="View source at line 499">Source</a></span></div>
<div class="doc-body">

Return total byte capacity of `mt`'s DMA slab (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-memtable-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-memtable-count" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L506" title="View source at line 506">Source</a></span></div>
<div class="doc-body">

Return total number of versioned entries stored in `mt` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-memtable-delete-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-delete-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-memtable-delete-raw" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L671" title="View source at line 671">Source</a></span></div>
<div class="doc-body">

Insert a deletion tombstone `(key, seq-no)` into `mt` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-memtable-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-memtable-destroy" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L434" title="View source at line 434">Source</a></span></div>
<div class="doc-body">

Unmap the DMA slab backing `mt`. Idempotent and safe on invalid handles.

</div>
</article>

<article class="doc-entry" id="v-memtable-freeze">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-freeze</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-memtable-freeze" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L468" title="View source at line 468">Source</a></span></div>
<div class="doc-body">

O(1) freeze `mt` into an immutable MemTable ready for SSTable flush (`#[no-alloc]`).
Subsequent writes to a frozen MemTable return `mt-err-frozen`.

</div>
</article>

<article class="doc-entry" id="v-memtable-get-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-get-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Lookup" title="store/lsm/mem-table.Lookup">Lookup</a></code><span class="doc-sig-links"><a href="#v-memtable-get-raw" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L690" title="View source at line 690">Source</a></span></div>
<div class="doc-body">

Point lookup for `(key-addr, key-len)` visible at snapshot `read-seq`
(`seq-no <= read-seq`, highest sequence number wins) with zero heap
allocations (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-memtable-insert-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-insert-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-memtable-insert-raw" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L603" title="View source at line 603">Source</a></span></div>
<div class="doc-body">

Insert a raw `(key, value, seq-no, is-tombstone)` entry into `mt` in
`(key ASC, seq-no DESC)` order with zero heap allocation (`#[no-alloc]`).
Returns `mt-ok` (`0`), `mt-err-full` (`1`), `mt-err-frozen` (`2`), or `mt-err-invalid` (`3`).

</div>
</article>

<article class="doc-entry" id="v-memtable-invalid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-invalid</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a></code><span class="doc-sig-links"><a href="#v-memtable-invalid" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L377" title="View source at line 377">Source</a></span></div>
<div class="doc-body">

Construct an invalid sentinel `LsmMemTable`.

</div>
</article>

<article class="doc-entry" id="v-memtable-is-frozen">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-is-frozen</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-memtable-is-frozen" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L477" title="View source at line 477">Source</a></span></div>
<div class="doc-body">

Return `True` iff `mt` has been frozen into immutable state (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-memtable-is-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-memtable-is-valid" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L383" title="View source at line 383">Source</a></span></div>
<div class="doc-body">

Return `True` iff `mt` points to a live DMA slab.

</div>
</article>

<article class="doc-entry" id="v-memtable-iter-first">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-iter-first</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a></code><span class="doc-sig-links"><a href="#v-memtable-iter-first" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L738" title="View source at line 738">Source</a></span></div>
<div class="doc-body">

Position a range-scan iterator on the smallest `(key ASC, seq DESC)` entry
in `mt` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-memtable-iter-invalid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-iter-invalid</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a></code><span class="doc-sig-links"><a href="#v-memtable-iter-invalid" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L724" title="View source at line 724">Source</a></span></div>
<div class="doc-body">

Construct an invalid/exhausted `LsmMemIter`.

</div>
</article>

<article class="doc-entry" id="v-memtable-iter-is-tombstone">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-iter-is-tombstone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-memtable-iter-is-tombstone" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L813" title="View source at line 813">Source</a></span></div>
<div class="doc-body">

Return the tombstone flag (`0` = live, `1` = tombstone) of the current entry (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-memtable-iter-key-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-iter-key-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-memtable-iter-key-addr" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L778" title="View source at line 778">Source</a></span></div>
<div class="doc-body">

Return the raw DMA pointer to the current entry's key bytes (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-memtable-iter-key-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-iter-key-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-memtable-iter-key-len" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L785" title="View source at line 785">Source</a></span></div>
<div class="doc-body">

Return the byte length of the current entry's key (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-memtable-iter-next">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-iter-next</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a></code><span class="doc-sig-links"><a href="#v-memtable-iter-next" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L766" title="View source at line 766">Source</a></span></div>
<div class="doc-body">

Advance `it` to the next entry in sorted `(key ASC, seq DESC)` order (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-memtable-iter-seek-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-iter-seek-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a></code><span class="doc-sig-links"><a href="#v-memtable-iter-seek-raw" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L751" title="View source at line 751">Source</a></span></div>
<div class="doc-body">

Position a range-scan iterator at the first entry `>= (key, read-seq)`
in `(key ASC, seq DESC)` order in O(log N) time (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-memtable-iter-seq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-iter-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-memtable-iter-seq" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L806" title="View source at line 806">Source</a></span></div>
<div class="doc-body">

Return the 64-bit MVCC sequence number of the current entry (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-memtable-iter-val-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-iter-val-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-memtable-iter-val-addr" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L792" title="View source at line 792">Source</a></span></div>
<div class="doc-body">

Return the raw DMA pointer to the current entry's value bytes (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-memtable-iter-val-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-iter-val-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-memtable-iter-val-len" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L799" title="View source at line 799">Source</a></span></div>
<div class="doc-body">

Return the byte length of the current entry's value (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-memtable-iter-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-iter-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Iter" title="store/lsm/mem-table.Iter">Iter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-memtable-iter-valid" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L730" title="View source at line 730">Source</a></span></div>
<div class="doc-body">

Return `True` iff `it` points to a valid MemTable entry (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-memtable-max-seq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-max-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-memtable-max-seq" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L520" title="View source at line 520">Source</a></span></div>
<div class="doc-body">

Return the highest MVCC `seq-no` inserted into `mt` (`0` if empty, `#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-memtable-min-seq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-min-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-memtable-min-seq" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L513" title="View source at line 513">Source</a></span></div>
<div class="doc-body">

Return the smallest MVCC `seq-no` inserted into `mt` (`0` if empty, `#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-memtable-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a></code><span class="doc-sig-links"><a href="#v-memtable-new" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L430" title="View source at line 430">Source</a></span></div>
<div class="doc-body">

Allocate a 4 KiB-aligned DMA-backed ordered `LsmMemTable` with byte
capacity `cap-bytes` and default deterministic PRNG seed.

</div>
</article>

<article class="doc-entry" id="v-memtable-new-seeded">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-new-seeded</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a></code><span class="doc-sig-links"><a href="#v-memtable-new-seeded" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L402" title="View source at line 402">Source</a></span></div>
<div class="doc-body">

Allocate a 4 KiB-aligned DMA-backed ordered `LsmMemTable` with byte
capacity `cap-bytes` (rounded up to 4 KiB, minimum `16384` bytes) and
deterministic skiplist PRNG `seed`.

</div>
</article>

<article class="doc-entry" id="v-memtable-put-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-put-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-memtable-put-raw" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L664" title="View source at line 664">Source</a></span></div>
<div class="doc-body">

Insert a live `(key, value, seq-no)` entry into `mt` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-memtable-reset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">memtable-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/mem-table/#t-Table" title="store/lsm/mem-table.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-memtable-reset" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L448" title="View source at line 448">Source</a></span></div>
<div class="doc-body">

Reset `mt` to an empty mutable MemTable in O(1) without releasing its
DMA slab (`#[no-alloc]`). Ideal for recycling flushed immutable MemTables.

</div>
</article>

<article class="doc-entry" id="v-mt-err-frozen">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mt-err-frozen</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-mt-err-frozen" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L164" title="View source at line 164">Source</a></span></div>
<div class="doc-body">

Mutation status: MemTable has been frozen into immutable state (`2`).

</div>
</article>

<article class="doc-entry" id="v-mt-err-full">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mt-err-full</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-mt-err-full" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L158" title="View source at line 158">Source</a></span></div>
<div class="doc-body">

Mutation status: DMA arena slab does not have enough remaining space (`1`).

</div>
</article>

<article class="doc-entry" id="v-mt-err-invalid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mt-err-invalid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-mt-err-invalid" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L170" title="View source at line 170">Source</a></span></div>
<div class="doc-body">

Mutation status: invalid MemTable handle or oversized key/value (`3`).

</div>
</article>

<article class="doc-entry" id="v-mt-invalid-off">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mt-invalid-off</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-mt-invalid-off" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L140" title="View source at line 140">Source</a></span></div>
<div class="doc-body">

Sentinel arena offset denoting null / end of skiplist chain (`0xFFFFFFFF`).

</div>
</article>

<article class="doc-entry" id="v-mt-max-height">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mt-max-height</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-mt-max-height" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L134" title="View source at line 134">Source</a></span></div>
<div class="doc-body">

Fixed skiplist maximum tower height (`12` levels, 1/4 branching factor).

</div>
</article>

<article class="doc-entry" id="v-mt-min-slab-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mt-min-slab-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-mt-min-slab-bytes" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L146" title="View source at line 146">Source</a></span></div>
<div class="doc-body">

Minimum 4 KiB-aligned DMA slab size for an `LsmMemTable` (`16384` bytes).

</div>
</article>

<article class="doc-entry" id="v-mt-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mt-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-mt-ok" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L152" title="View source at line 152">Source</a></span></div>
<div class="doc-body">

Mutation status: entry inserted cleanly (`0`).

</div>
</article>

<article class="doc-entry" id="v-mt-status-found">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mt-status-found</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-mt-status-found" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L176" title="View source at line 176">Source</a></span></div>
<div class="doc-body">

Point-lookup status: live value found at `<= read-seq` (`0`).

</div>
</article>

<article class="doc-entry" id="v-mt-status-invalid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mt-status-invalid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-mt-status-invalid" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L194" title="View source at line 194">Source</a></span></div>
<div class="doc-body">

Point-lookup status: invalid MemTable handle (`3`).

</div>
</article>

<article class="doc-entry" id="v-mt-status-not-found">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mt-status-not-found</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-mt-status-not-found" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L182" title="View source at line 182">Source</a></span></div>
<div class="doc-body">

Point-lookup status: key not present at `<= read-seq` (`1`).

</div>
</article>

<article class="doc-entry" id="v-mt-status-tombstone">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mt-status-tombstone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-mt-status-tombstone" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/mem-table/source/#L188" title="View source at line 188">Source</a></span></div>
<div class="doc-body">

Point-lookup status: deletion tombstone found at `<= read-seq` (`2`).

</div>
</article>
