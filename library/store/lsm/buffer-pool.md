# store/lsm/buffer-pool

Zero-allocation (`#[no-alloc]`) S3-FIFO `O_DIRECT` 4 KiB Page Buffer Pool and Prefix-Compressed SSTable 4 KiB Block Codec (`store/lsm/buffer-pool`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import store/lsm/buffer-pool</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/store/lsm/buffer-pool/source/">View source</a><a href="/packages/search/?q=%2Bstore/lsm/buffer-pool">Search module</a><a href="/reference-sources/store/lsm/buffer-pool.cinch" download="buffer-pool.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [engine/simd/crc32c](../../engine/simd/crc32c.md), [engine/types](../../engine/types.md), [prim/atomic](../../prim/atomic.md).

<details class="doc-notes"><summary>Module notes</summary>

Zero-allocation (`#[no-alloc]`) S3-FIFO `O_DIRECT` 4 KiB Page Buffer Pool
and Prefix-Compressed SSTable 4 KiB Block Codec (`Store.Lsm.BufferPool`).

Part 1 — **S3-FIFO (SOSP '23) Page Buffer Pool (`S3FifoPool`)**:
  * Backed by contiguous 4 KiB-aligned `engine-dma-alloc` page frames
    (`s3fifo-page-size = 4096`) and a companion DMA metadata slab holding:
      - A flat open-addressed `(file-id :: U32, page-no :: U32) -> frame-idx`
        hash table with backward-shift deletion (no tombstone degradation).
      - Per-frame pin counts (`pin-count > 0` frames are NEVER evicted),
        2-bit saturating access frequency counters (`freq :: 0..3`), and
        intrusive doubly-linked queue pointers.
      - **Small FIFO queue `S`** (~10% of capacity): new pages enter `S`;
        on eviction from `S`, frames with `freq > 0` are promoted to `M`
        (resetting `freq = 0`), while one-hit pages (`freq == 0`) are evicted
        and recorded in the Ghost queue `G`.
      - **Main FIFO queue `M`** (~90% of capacity): on eviction from `M`,
        frames with `freq > 0` decrement `freq` and reinsert at tail of `M`;
        frames with `freq == 0` are evicted.
      - **Ghost FIFO queue `G`** (metadata-only ring + O(1) lookup hash table,
        capacity = `M`): pages re-referenced while in `G` bypass `S` and
        insert directly into `M`, delivering strong scan resistance.
  * Steady-state buffer-pool hits (`pool-pin-hit` / `pool-pin`) execute with
    **0 heap allocations** and **0 atomic reference-counting traffic**.

Part 2 — **Prefix-Compressed SSTable 4 KiB Block Codec (`SstBlockBuilder` & `SstBlockReader`)**:
  * Encodes sorted `(key, value, seq-no, is-tombstone)` entries into a 4 KiB
    DMA page using shared-prefix delta compression (`shared-len`,
    `unshared-len`, `value-len`, `is-tombstone`, `seq-no`) with restart
    points every 16 keys (`sst-restart-interval = 16`) for O(log R) binary
    search and a 4-byte LRAT-verified Castagnoli `Engine.Simd.Crc32c` trailer.
  * `#[no-alloc]` `sst-block-get-raw` verifies CRC32C on block load,
    binary-searches restart points in-place, and scans at most 16 entries
    using zero-scratch LCP tracking with zero heap allocations.

</details>

<details class="doc-synopsis"><summary>Synopsis (66 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-PoolPinResult">PoolPinResult</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PoolPinResult</strong></code></li><li><a class="syn-name" href="#t-S3FifoPool">S3FifoPool</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">S3FifoPool</strong></code></li><li><a class="syn-name" href="#t-SstBlockBuilder">SstBlockBuilder</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SstBlockBuilder</strong></code></li><li><a class="syn-name" href="#t-SstBlockReader">SstBlockReader</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SstBlockReader</strong></code></li><li><a class="syn-name" href="#t-SstLookupResult">SstLookupResult</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SstLookupResult</strong></code></li><li><a class="syn-name" href="#v-capacity">capacity</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-contains">contains</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">contains</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-evict-one">evict-one</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">evict-one</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-evictions">evictions</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">evictions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-frame-addr">frame-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-frame-freq">frame-freq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-freq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-frame-pin-count">frame-pin-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-pin-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-frame-queue">frame-queue</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-queue</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-free-count">free-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">free-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-ghost-cap">ghost-cap</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ghost-cap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-ghost-contains">ghost-contains</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ghost-contains</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ghost-hits">ghost-hits</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ghost-hits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-ghost-len">ghost-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ghost-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-hits">hits</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-main-cap">main-cap</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">main-cap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-main-len">main-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">main-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-misses">misses</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">misses</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-pin">pin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-PoolPinResult" title="store/lsm/buffer-pool.PoolPinResult">PoolPinResult</a></code></li><li><a class="syn-name" href="#v-pin-hit">pin-hit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pin-hit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-PoolPinResult" title="store/lsm/buffer-pool.PoolPinResult">PoolPinResult</a></code></li><li><a class="syn-name" href="#v-promotions">promotions</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">promotions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-queue-free">queue-free</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">queue-free</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-queue-main">queue-main</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">queue-main</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-queue-small">queue-small</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">queue-small</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-reset-stats">reset-stats</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reset-stats</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-s3fifo-invalid-idx">s3fifo-invalid-idx</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">s3fifo-invalid-idx</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-s3fifo-pack-page-key">s3fifo-pack-page-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">s3fifo-pack-page-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-s3fifo-page-size">s3fifo-page-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">s3fifo-page-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-s3fifo-pool-destroy">s3fifo-pool-destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">s3fifo-pool-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-s3fifo-pool-invalid">s3fifo-pool-invalid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">s3fifo-pool-invalid</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a></code></li><li><a class="syn-name" href="#v-s3fifo-pool-is-valid">s3fifo-pool-is-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">s3fifo-pool-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-s3fifo-pool-new">s3fifo-pool-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">s3fifo-pool-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a></code></li><li><a class="syn-name" href="#v-small-cap">small-cap</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">small-cap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-small-len">small-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">small-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-block-builder-add-raw">sst-block-builder-add-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-builder-add-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockBuilder" title="store/lsm/buffer-pool.SstBlockBuilder">SstBlockBuilder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-sst-block-builder-count">sst-block-builder-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-builder-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockBuilder" title="store/lsm/buffer-pool.SstBlockBuilder">SstBlockBuilder</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-block-builder-destroy">sst-block-builder-destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-builder-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockBuilder" title="store/lsm/buffer-pool.SstBlockBuilder">SstBlockBuilder</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-sst-block-builder-finish">sst-block-builder-finish</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-builder-finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockBuilder" title="store/lsm/buffer-pool.SstBlockBuilder">SstBlockBuilder</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-block-builder-invalid">sst-block-builder-invalid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-builder-invalid</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockBuilder" title="store/lsm/buffer-pool.SstBlockBuilder">SstBlockBuilder</a></code></li><li><a class="syn-name" href="#v-sst-block-builder-is-valid">sst-block-builder-is-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-builder-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockBuilder" title="store/lsm/buffer-pool.SstBlockBuilder">SstBlockBuilder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-sst-block-builder-new">sst-block-builder-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-builder-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockBuilder" title="store/lsm/buffer-pool.SstBlockBuilder">SstBlockBuilder</a></code></li><li><a class="syn-name" href="#v-sst-block-builder-reset">sst-block-builder-reset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-builder-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockBuilder" title="store/lsm/buffer-pool.SstBlockBuilder">SstBlockBuilder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-sst-block-builder-restart-count">sst-block-builder-restart-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-builder-restart-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockBuilder" title="store/lsm/buffer-pool.SstBlockBuilder">SstBlockBuilder</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-block-builder-used-bytes">sst-block-builder-used-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-builder-used-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockBuilder" title="store/lsm/buffer-pool.SstBlockBuilder">SstBlockBuilder</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-block-get-raw">sst-block-get-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-get-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstLookupResult" title="store/lsm/buffer-pool.SstLookupResult">SstLookupResult</a></code></li><li><a class="syn-name" href="#v-sst-block-open-raw">sst-block-open-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-open-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockReader" title="store/lsm/buffer-pool.SstBlockReader">SstBlockReader</a></code></li><li><a class="syn-name" href="#v-sst-block-reader-get-raw">sst-block-reader-get-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-reader-get-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockReader" title="store/lsm/buffer-pool.SstBlockReader">SstBlockReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstLookupResult" title="store/lsm/buffer-pool.SstLookupResult">SstLookupResult</a></code></li><li><a class="syn-name" href="#v-sst-block-reader-is-valid">sst-block-reader-is-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-reader-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockReader" title="store/lsm/buffer-pool.SstBlockReader">SstBlockReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-sst-block-size">sst-block-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-block-verify-crc">sst-block-verify-crc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-block-verify-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-sst-footer-size">sst-footer-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-footer-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-restart-interval">sst-restart-interval</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-restart-interval</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-status-bad-crc">sst-status-bad-crc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-status-bad-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-status-corrupt">sst-status-corrupt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-status-corrupt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-status-found">sst-status-found</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-status-found</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-status-not-found">sst-status-not-found</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-status-not-found</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sst-status-tombstone">sst-status-tombstone</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sst-status-tombstone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-status-full">status-full</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-full</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-status-hit">status-hit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-hit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-status-invalid">status-invalid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-invalid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-status-miss">status-miss</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-miss</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-unpin">unpin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unpin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-PoolPinResult">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PoolPinResult</strong></code><span class="doc-sig-links"><a href="#t-PoolPinResult" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L210" title="View source at line 210">Source</a></span></div>
<div class="doc-body">

32-byte POD result returned by `pool-pin-hit` and `pool-pin`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-PoolPinResult"><code><strong class="tok-constructor">PoolPinResult</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-PoolPinResult" title="store/lsm/buffer-pool.PoolPinResult">PoolPinResult</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">pin-status</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Status code (pool-status-hit, pool-status-miss, pool-status-full, pool-status-invalid).</div></li><li><code><span class="tok-variable">pin-frame-idx</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Assigned frame index (0..capacity-1) or s3fifo-invalid-idx.</div></li><li><code><span class="tok-variable">pin-page-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">4 KiB-aligned DMA address of the pinned page frame (0 on failure).</div></li><li><code><span class="tok-variable">pin-evicted-valid</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">1 if an existing resident frame was evicted to serve this miss, 0 otherwise.</div></li><li><code><span class="tok-variable">pin-evicted-dirty</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">1 if the evicted frame was dirty and needs writeback, 0 otherwise.</div></li><li><code><span class="tok-variable">pin-evicted-file-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">file-id of the evicted page (valid iff pin-evicted-valid == 1).</div></li><li><code><span class="tok-variable">pin-evicted-page-no</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">page-no of the evicted page (valid iff pin-evicted-valid == 1).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-S3FifoPool">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">S3FifoPool</strong></code><span class="doc-sig-links"><a href="#t-S3FifoPool" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L202" title="View source at line 202">Source</a></span></div>
<div class="doc-body">

16-byte POD handle to an S3-FIFO 4 KiB DMA page buffer pool.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-S3FifoPool"><code><strong class="tok-constructor">S3FifoPool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">pool-meta-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the 4 KiB-aligned DMA metadata slab (0 = invalid).</div></li><li><code><span class="tok-variable">pool-data-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the contiguous 4 KiB-aligned page-frame DMA data slab.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SstBlockBuilder">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SstBlockBuilder</strong></code><span class="doc-sig-links"><a href="#t-SstBlockBuilder" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1206" title="View source at line 1206">Source</a></span></div>
<div class="doc-body">

8-byte POD handle to a reusable 4 KiB SSTable block builder.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SstBlockBuilder"><code><strong class="tok-constructor">SstBlockBuilder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockBuilder" title="store/lsm/buffer-pool.SstBlockBuilder">SstBlockBuilder</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">builder-slab-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the builder's 4 KiB DMA workspace slab (0 = invalid).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SstBlockReader">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SstBlockReader</strong></code><span class="doc-sig-links"><a href="#t-SstBlockReader" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1212" title="View source at line 1212">Source</a></span></div>
<div class="doc-body">

24-byte POD handle to an opened, CRC32C-verified 4 KiB SSTable block.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SstBlockReader"><code><strong class="tok-constructor">SstBlockReader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockReader" title="store/lsm/buffer-pool.SstBlockReader">SstBlockReader</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">reader-block-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the 4 KiB DMA SSTable block (0 = invalid / bad CRC).</div></li><li><code><span class="tok-variable">reader-data-end</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Byte length of the packed prefix-compressed entry stream (&lt;= reader-restarts-off).</div></li><li><code><span class="tok-variable">reader-entry-count</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Total number of key-value entries stored in the block.</div></li><li><code><span class="tok-variable">reader-num-restarts</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Number of restart point anchors (&gt;= 1 when reader-entry-count &gt; 0).</div></li><li><code><span class="tok-variable">reader-restarts-off</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Byte offset of the U32 restart-offset array inside the 4 KiB block.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SstLookupResult">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SstLookupResult</strong></code><span class="doc-sig-links"><a href="#t-SstLookupResult" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1226" title="View source at line 1226">Source</a></span></div>
<div class="doc-body">

32-byte POD result of a zero-allocation SSTable block point lookup.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SstLookupResult"><code><strong class="tok-constructor">SstLookupResult</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstLookupResult" title="store/lsm/buffer-pool.SstLookupResult">SstLookupResult</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">sst-status</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Lookup status (sst-status-found, sst-status-not-found, sst-status-tombstone, sst-status-bad-crc, sst-status-corrupt).</div></li><li><code><span class="tok-variable">sst-val-off</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Byte offset of the matched value inside the 4 KiB block.</div></li><li><code><span class="tok-variable">sst-val-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Byte length of the matched value.</div></li><li><code><span class="tok-variable">sst-is-tombstone</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">1 if the matched entry is a tombstone, 0 otherwise.</div></li><li><code><span class="tok-variable">sst-seq-no</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">64-bit MVCC sequence number of the matched entry.</div></li><li><code><span class="tok-variable">sst-val-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Direct zero-copy DMA pointer (block-addr + sst-val-off) to the matched value.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-capacity">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-capacity" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1064" title="View source at line 1064">Source</a></span></div>
<div class="doc-body">

Total page-frame capacity of `pool`.

</div>
</article>

<article class="doc-entry" id="v-contains">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">contains</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-contains" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1042" title="View source at line 1042">Source</a></span></div>
<div class="doc-body">

Return `True` iff `(file-id, page-no)` is currently resident in `pool`.

</div>
</article>

<article class="doc-entry" id="v-evict-one">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">evict-one</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-evict-one" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L982" title="View source at line 982">Source</a></span></div>
<div class="doc-body">

Explicitly evict one unpinned resident frame via S3-FIFO and return it to
the free stack (`#[no-alloc]`). Returns the freed frame index, or
`s3fifo-invalid-idx` if no unpinned resident frame exists.

</div>
</article>

<article class="doc-entry" id="v-evictions">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">evictions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-evictions" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1124" title="View source at line 1124">Source</a></span></div>
<div class="doc-body">

Cumulative eviction counter.

</div>
</article>

<article class="doc-entry" id="v-frame-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-frame-addr" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1006" title="View source at line 1006">Source</a></span></div>
<div class="doc-body">

Return the 4 KiB-aligned DMA address of frame `frame-idx` (or `0` if out of bounds).

</div>
</article>

<article class="doc-entry" id="v-frame-freq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-freq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-frame-freq" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1024" title="View source at line 1024">Source</a></span></div>
<div class="doc-body">

Return the 2-bit access frequency (`0..3`) of frame `frame-idx`.

</div>
</article>

<article class="doc-entry" id="v-frame-pin-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-pin-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-frame-pin-count" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1015" title="View source at line 1015">Source</a></span></div>
<div class="doc-body">

Return the current `pin-count` of frame `frame-idx`.

</div>
</article>

<article class="doc-entry" id="v-frame-queue">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-queue</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-frame-queue" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1033" title="View source at line 1033">Source</a></span></div>
<div class="doc-body">

Return the queue membership (`pool-queue-free`, `pool-queue-small`, `pool-queue-main`) of frame `frame-idx`.

</div>
</article>

<article class="doc-entry" id="v-free-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">free-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-free-count" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1106" title="View source at line 1106">Source</a></span></div>
<div class="doc-body">

Number of unallocated free frames remaining in `pool`.

</div>
</article>

<article class="doc-entry" id="v-ghost-cap">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ghost-cap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-ghost-cap" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1082" title="View source at line 1082">Source</a></span></div>
<div class="doc-body">

Capacity of Ghost FIFO queue `G` (`= main-cap`).

</div>
</article>

<article class="doc-entry" id="v-ghost-contains">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ghost-contains</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-ghost-contains" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1053" title="View source at line 1053">Source</a></span></div>
<div class="doc-body">

Return `True` iff `(file-id, page-no)` is currently tracked in Ghost queue `G`.

</div>
</article>

<article class="doc-entry" id="v-ghost-hits">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ghost-hits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-ghost-hits" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1136" title="View source at line 1136">Source</a></span></div>
<div class="doc-body">

Cumulative Ghost queue `G` hit promotions directly into `M`.

</div>
</article>

<article class="doc-entry" id="v-ghost-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ghost-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-ghost-len" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1100" title="View source at line 1100">Source</a></span></div>
<div class="doc-body">

Number of entries currently in Ghost FIFO ring `G`.

</div>
</article>

<article class="doc-entry" id="v-hits">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-hits" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1112" title="View source at line 1112">Source</a></span></div>
<div class="doc-body">

Cumulative cache hit counter.

</div>
</article>

<article class="doc-entry" id="v-main-cap">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">main-cap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-main-cap" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1076" title="View source at line 1076">Source</a></span></div>
<div class="doc-body">

Target capacity of Main FIFO queue `M` (~90%).

</div>
</article>

<article class="doc-entry" id="v-main-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">main-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-main-len" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1094" title="View source at line 1094">Source</a></span></div>
<div class="doc-body">

Number of resident frames currently in Main FIFO queue `M`.

</div>
</article>

<article class="doc-entry" id="v-misses">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">misses</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-misses" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1118" title="View source at line 1118">Source</a></span></div>
<div class="doc-body">

Cumulative cache miss counter.

</div>
</article>

<article class="doc-entry" id="v-pin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-PoolPinResult" title="store/lsm/buffer-pool.PoolPinResult">PoolPinResult</a></code><span class="doc-sig-links"><a href="#v-pin" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L885" title="View source at line 885">Source</a></span></div>
<div class="doc-body">

Complete `#[no-alloc]` S3-FIFO pin operation for `(file-id, page-no)`:
  * **Hit**: pins frame, saturating-increments `freq` (`0..3`), returns `pool-status-hit`.
  * **Miss**: allocates a free frame or runs S3-FIFO eviction (never evicting
    frames with `pin-count > 0`). If the page was recorded in Ghost queue `G`,
    inserts directly into Main queue `M` (scan-resistant promotion); otherwise
    inserts into Small queue `S`. Returns `pool-status-miss` along with any
    evicted page metadata so `O_DIRECT` callers can flush dirty victims.
  * **Full**: returns `pool-status-full` if all resident frames are pinned.

</div>
</article>

<article class="doc-entry" id="v-pin-hit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pin-hit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-PoolPinResult" title="store/lsm/buffer-pool.PoolPinResult">PoolPinResult</a></code><span class="doc-sig-links"><a href="#v-pin-hit" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L856" title="View source at line 856">Source</a></span></div>
<div class="doc-body">

Fast-path `#[no-alloc]` buffer-pool cache-hit pin for `(file-id, page-no)`.
On hit: increments `pin-count`, saturating-increments 2-bit `freq` (`0..3`),
increments hit counter, and returns `PoolPinResult` with `pool-status-hit`
and the 4 KiB-aligned frame address.
On miss: returns `pool-status-miss` without evicting or mutating queues.

</div>
</article>

<article class="doc-entry" id="v-promotions">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">promotions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-promotions" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1130" title="View source at line 1130">Source</a></span></div>
<div class="doc-body">

Cumulative promotion counter (`S -> M` and `G -> M`).

</div>
</article>

<article class="doc-entry" id="v-queue-free">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">queue-free</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-queue-free" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L161" title="View source at line 161">Source</a></span></div>
<div class="doc-body">

Frame queue state: unused / on free stack (`0`).

</div>
</article>

<article class="doc-entry" id="v-queue-main">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">queue-main</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-queue-main" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L173" title="View source at line 173">Source</a></span></div>
<div class="doc-body">

Frame queue state: resident in S3-FIFO Main queue `M` (`2`).

</div>
</article>

<article class="doc-entry" id="v-queue-small">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">queue-small</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-queue-small" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L167" title="View source at line 167">Source</a></span></div>
<div class="doc-body">

Frame queue state: resident in S3-FIFO Small queue `S` (`1`).

</div>
</article>

<article class="doc-entry" id="v-reset-stats">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reset-stats</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-reset-stats" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1141" title="View source at line 1141">Source</a></span></div>
<div class="doc-body">

Reset hit/miss/eviction/promotion/ghost-hit telemetry counters to zero (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-s3fifo-invalid-idx">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">s3fifo-invalid-idx</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-s3fifo-invalid-idx" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L155" title="View source at line 155">Source</a></span></div>
<div class="doc-body">

Sentinel index denoting absent frame, empty queue link, or empty hash slot.

</div>
</article>

<article class="doc-entry" id="v-s3fifo-pack-page-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">s3fifo-pack-page-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-s3fifo-pack-page-key" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L242" title="View source at line 242">Source</a></span></div>
<div class="doc-body">

Pack `(file-id, page-no)` into a single 64-bit page key `(file-id << 32) | page-no`.

</div>
</article>

<article class="doc-entry" id="v-s3fifo-page-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">s3fifo-page-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-s3fifo-page-size" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L149" title="View source at line 149">Source</a></span></div>
<div class="doc-body">

Fixed `O_DIRECT` page frame size (`4096` bytes).

</div>
</article>

<article class="doc-entry" id="v-s3fifo-pool-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">s3fifo-pool-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-s3fifo-pool-destroy" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L829" title="View source at line 829">Source</a></span></div>
<div class="doc-body">

Unmap both the contiguous 4 KiB page-frame DMA slab and the metadata slab.

</div>
</article>

<article class="doc-entry" id="v-s3fifo-pool-invalid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">s3fifo-pool-invalid</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a></code><span class="doc-sig-links"><a href="#v-s3fifo-pool-invalid" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L229" title="View source at line 229">Source</a></span></div>
<div class="doc-body">

Construct an invalid sentinel `S3FifoPool`.

</div>
</article>

<article class="doc-entry" id="v-s3fifo-pool-is-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">s3fifo-pool-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-s3fifo-pool-is-valid" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L235" title="View source at line 235">Source</a></span></div>
<div class="doc-body">

Return `True` iff `pool` has non-null DMA slabs.

</div>
</article>

<article class="doc-entry" id="v-s3fifo-pool-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">s3fifo-pool-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a></code><span class="doc-sig-links"><a href="#v-s3fifo-pool-new" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L765" title="View source at line 765">Source</a></span></div>
<div class="doc-body">

Allocate a new 4 KiB-aligned S3-FIFO `O_DIRECT` page buffer pool with
`capacity` page frames (`capacity >= 2`).
Partitioning follows S3-FIFO: `small-cap = max(1, capacity / 10)`,
`main-cap = capacity - small-cap`, `ghost-cap = main-cap`.

</div>
</article>

<article class="doc-entry" id="v-small-cap">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">small-cap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-small-cap" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1070" title="View source at line 1070">Source</a></span></div>
<div class="doc-body">

Target capacity of Small FIFO queue `S` (~10%).

</div>
</article>

<article class="doc-entry" id="v-small-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">small-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-small-len" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1088" title="View source at line 1088">Source</a></span></div>
<div class="doc-body">

Number of resident frames currently in Small FIFO queue `S`.

</div>
</article>

<article class="doc-entry" id="v-sst-block-builder-add-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-builder-add-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockBuilder" title="store/lsm/buffer-pool.SstBlockBuilder">SstBlockBuilder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-sst-block-builder-add-raw" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1490" title="View source at line 1490">Source</a></span></div>
<div class="doc-body">

Append one sorted `(key, value, seq-no, is-tombstone)` entry into the
4 KiB block using prefix compression and restart anchors every 16 keys (`#[no-alloc]`).
Returns `True` if the entry fit and was written, `False` if the 4 KiB block
is full (caller should finalize and start a fresh block) or invalid.

</div>
</article>

<article class="doc-entry" id="v-sst-block-builder-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-builder-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockBuilder" title="store/lsm/buffer-pool.SstBlockBuilder">SstBlockBuilder</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-block-builder-count" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1592" title="View source at line 1592">Source</a></span></div>
<div class="doc-body">

Return number of entries encoded so far in `b`.

</div>
</article>

<article class="doc-entry" id="v-sst-block-builder-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-builder-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockBuilder" title="store/lsm/buffer-pool.SstBlockBuilder">SstBlockBuilder</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-sst-block-builder-destroy" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1464" title="View source at line 1464">Source</a></span></div>
<div class="doc-body">

Free the 4 KiB workspace slab of an `SstBlockBuilder`.

</div>
</article>

<article class="doc-entry" id="v-sst-block-builder-finish">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-builder-finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockBuilder" title="store/lsm/buffer-pool.SstBlockBuilder">SstBlockBuilder</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-block-builder-finish" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1559" title="View source at line 1559">Source</a></span></div>
<div class="doc-body">

Finalize the 4 KiB SSTable block: zero-pad unused middle space, write the
restart-offset table and 8-byte block metadata, and append the 4-byte
LRAT-verified Castagnoli `Engine.Simd.Crc32c` trailer (`#[no-alloc]`).
Returns `4096` on success or `0` on invalid builder.

</div>
</article>

<article class="doc-entry" id="v-sst-block-builder-invalid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-builder-invalid</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockBuilder" title="store/lsm/buffer-pool.SstBlockBuilder">SstBlockBuilder</a></code><span class="doc-sig-links"><a href="#v-sst-block-builder-invalid" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1438" title="View source at line 1438">Source</a></span></div>
<div class="doc-body">

Construct an invalid sentinel `SstBlockBuilder`.

</div>
</article>

<article class="doc-entry" id="v-sst-block-builder-is-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-builder-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockBuilder" title="store/lsm/buffer-pool.SstBlockBuilder">SstBlockBuilder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-sst-block-builder-is-valid" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1444" title="View source at line 1444">Source</a></span></div>
<div class="doc-body">

Return `True` iff `b` owns a valid workspace slab.

</div>
</article>

<article class="doc-entry" id="v-sst-block-builder-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-builder-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockBuilder" title="store/lsm/buffer-pool.SstBlockBuilder">SstBlockBuilder</a></code><span class="doc-sig-links"><a href="#v-sst-block-builder-new" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1448" title="View source at line 1448">Source</a></span></div>
<div class="doc-body">

Allocate a reusable `SstBlockBuilder` targeting a 4 KiB DMA block at `block-addr`.

</div>
</article>

<article class="doc-entry" id="v-sst-block-builder-reset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-builder-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockBuilder" title="store/lsm/buffer-pool.SstBlockBuilder">SstBlockBuilder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-sst-block-builder-reset" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1473" title="View source at line 1473">Source</a></span></div>
<div class="doc-body">

Reset `b` to encode a fresh 4 KiB SSTable block at `new-block-addr` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-block-builder-restart-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-builder-restart-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockBuilder" title="store/lsm/buffer-pool.SstBlockBuilder">SstBlockBuilder</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-block-builder-restart-count" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1608" title="View source at line 1608">Source</a></span></div>
<div class="doc-body">

Return number of restart anchors recorded in `b`.

</div>
</article>

<article class="doc-entry" id="v-sst-block-builder-used-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-builder-used-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockBuilder" title="store/lsm/buffer-pool.SstBlockBuilder">SstBlockBuilder</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-block-builder-used-bytes" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1600" title="View source at line 1600">Source</a></span></div>
<div class="doc-body">

Return current payload bytes written in `b` (excluding restart table & footer).

</div>
</article>

<article class="doc-entry" id="v-sst-block-get-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-get-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstLookupResult" title="store/lsm/buffer-pool.SstLookupResult">SstLookupResult</a></code><span class="doc-sig-links"><a href="#v-sst-block-get-raw" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1801" title="View source at line 1801">Source</a></span></div>
<div class="doc-body">

Verify CRC32C on block load and perform an O(log R) binary-search +
<= 16-entry scan lookup for `(key-addr, key-len)` inside a 4 KiB DMA
SSTable block (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-block-open-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-open-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockReader" title="store/lsm/buffer-pool.SstBlockReader">SstBlockReader</a></code><span class="doc-sig-links"><a href="#v-sst-block-open-raw" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1645" title="View source at line 1645">Source</a></span></div>
<div class="doc-body">

Validate CRC32C and footer metadata of a 4 KiB SSTable block at `block-addr`,
returning an `SstBlockReader` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-block-reader-get-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-reader-get-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockReader" title="store/lsm/buffer-pool.SstBlockReader">SstBlockReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstLookupResult" title="store/lsm/buffer-pool.SstLookupResult">SstLookupResult</a></code><span class="doc-sig-links"><a href="#v-sst-block-reader-get-raw" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1771" title="View source at line 1771">Source</a></span></div>
<div class="doc-body">

Point lookup on an already-opened, CRC32C-verified `SstBlockReader`:
O(log R) binary search over restart anchors + scan of at most 16 entries,
100% `#[no-alloc]` with zero scratch memory.

</div>
</article>

<article class="doc-entry" id="v-sst-block-reader-is-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-reader-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-SstBlockReader" title="store/lsm/buffer-pool.SstBlockReader">SstBlockReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-sst-block-reader-is-valid" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1665" title="View source at line 1665">Source</a></span></div>
<div class="doc-body">

Return `True` iff `r` refers to a valid CRC32C-verified SSTable block.

</div>
</article>

<article class="doc-entry" id="v-sst-block-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-block-size" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1159" title="View source at line 1159">Source</a></span></div>
<div class="doc-body">

Fixed SSTable data block size (`4096` bytes, 1 `O_DIRECT` page).

</div>
</article>

<article class="doc-entry" id="v-sst-block-verify-crc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-block-verify-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-sst-block-verify-crc" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1633" title="View source at line 1633">Source</a></span></div>
<div class="doc-body">

Verify the 4-byte LRAT-verified Castagnoli CRC32C trailer at bytes
`4092..4096` of a 4 KiB SSTable block (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-sst-footer-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-footer-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-footer-size" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1171" title="View source at line 1171">Source</a></span></div>
<div class="doc-body">

Fixed block footer size (`12` bytes: `num-restarts`, `entry-count|data-end`, `crc32c`).

</div>
</article>

<article class="doc-entry" id="v-sst-restart-interval">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-restart-interval</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-restart-interval" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1165" title="View source at line 1165">Source</a></span></div>
<div class="doc-body">

Restart point spacing (`16` keys between full-key restart anchors).

</div>
</article>

<article class="doc-entry" id="v-sst-status-bad-crc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-status-bad-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-status-bad-crc" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1195" title="View source at line 1195">Source</a></span></div>
<div class="doc-body">

Lookup status: 4-byte Castagnoli CRC32C block integrity check failed (`3`).

</div>
</article>

<article class="doc-entry" id="v-sst-status-corrupt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-status-corrupt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-status-corrupt" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1201" title="View source at line 1201">Source</a></span></div>
<div class="doc-body">

Lookup status: malformed block header, footer, or entry encoding (`4`).

</div>
</article>

<article class="doc-entry" id="v-sst-status-found">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-status-found</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-status-found" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1177" title="View source at line 1177">Source</a></span></div>
<div class="doc-body">

Lookup status: exact live key match found (`0`).

</div>
</article>

<article class="doc-entry" id="v-sst-status-not-found">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-status-not-found</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-status-not-found" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1183" title="View source at line 1183">Source</a></span></div>
<div class="doc-body">

Lookup status: key not present in block (`1`).

</div>
</article>

<article class="doc-entry" id="v-sst-status-tombstone">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sst-status-tombstone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sst-status-tombstone" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L1189" title="View source at line 1189">Source</a></span></div>
<div class="doc-body">

Lookup status: exact key match found, marked as deletion tombstone (`2`).

</div>
</article>

<article class="doc-entry" id="v-status-full">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-full</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-status-full" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L191" title="View source at line 191">Source</a></span></div>
<div class="doc-body">

Pin status: all frames are currently pinned (`pin-count > 0`); cannot evict (`2`).

</div>
</article>

<article class="doc-entry" id="v-status-hit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-hit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-status-hit" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L179" title="View source at line 179">Source</a></span></div>
<div class="doc-body">

Pin status: page found resident in buffer pool (`0`).

</div>
</article>

<article class="doc-entry" id="v-status-invalid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-invalid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-status-invalid" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L197" title="View source at line 197">Source</a></span></div>
<div class="doc-body">

Pin status: invalid or destroyed buffer pool handle (`3`).

</div>
</article>

<article class="doc-entry" id="v-status-miss">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-miss</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-status-miss" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L185" title="View source at line 185">Source</a></span></div>
<div class="doc-body">

Pin status: page missed and was assigned a frame (`1`).

</div>
</article>

<article class="doc-entry" id="v-unpin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unpin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/buffer-pool/#t-S3FifoPool" title="store/lsm/buffer-pool.S3FifoPool">S3FifoPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-unpin" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/buffer-pool/source/#L958" title="View source at line 958">Source</a></span></div>
<div class="doc-body">

Unpin frame `frame-idx`, optionally marking it dirty (`#[no-alloc]`).
Returns `True` on success, `False` if invalid or already unpinned (`pin-count == 0`).

</div>
</article>
