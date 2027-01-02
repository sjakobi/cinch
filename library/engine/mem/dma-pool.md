# engine/mem/dma-pool

4 KiB page-aligned DMA buffer pool with `%1` linear buffer ownership, zero-copy headroom/body/tailroom slice splitting, and `io_uring` `IORING_REGISTER_PBUF_RING` descriptor table export.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import engine/mem/dma-pool</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/engine/mem/dma-pool/source/">View source</a><a href="/packages/search/?q=%2Bengine/mem/dma-pool">Search module</a><a href="/reference-sources/engine/mem/dma-pool.cinch" download="dma-pool.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [engine/types](../types.md), [prim/atomic](../../prim/atomic.md).

<details class="doc-notes"><summary>Module notes</summary>

4 KiB page-aligned DMA buffer pool with `%1` linear buffer ownership,
zero-copy headroom/body/tailroom slice splitting, and `io_uring`
`IORING_REGISTER_PBUF_RING` descriptor table export.

A `DmaPool` is backed by two anonymous `mmap` slabs obtained via
`engine-dma-alloc`:
  1. A contiguous 4096-byte-aligned data slab partitioned into `count`
     fixed-size buffers (`buf-size` power of two, `>= 4096`, e.g. 4 KiB,
     16 KiB, or 64 KiB). Every buffer address is strictly 4096-byte aligned.
  2. A separate 4096-byte-aligned header slab holding pool metadata and an
     O(1) LIFO free stack of `U32` buffer IDs starting at cache line 1
     (byte offset 64).

Buffers are handed out as opaque `DmaBufHandle` values and consumed linearly
(`%1`) by `dma-pool-release` and `dma-buf-as-slice`, turning dropped or
double-released linear handles into compile-time errors while keeping
steady-state acquire/write/read/release loops at zero heap allocation and
zero atomic reference-counting traffic.

</details>

<details class="doc-synopsis"><summary>Synopsis (22 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-BufHandle">BufHandle</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BufHandle</strong></code></li><li><a class="syn-name" href="#t-DmaPool">DmaPool</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DmaPool</strong></code></li><li><a class="syn-name" href="#t-Slice">Slice</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Slice</strong></code></li><li><a class="syn-name" href="#v-acquire">acquire</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">acquire</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-BufHandle" title="engine/mem/dma-pool.BufHandle">BufHandle</a></code></li><li><a class="syn-name" href="#v-base-addr">base-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">base-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-buf-addr">buf-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">buf-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-buf-as-slice">buf-as-slice</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">buf-as-slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-BufHandle" title="engine/mem/dma-pool.BufHandle">BufHandle</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-BufHandle" title="engine/mem/dma-pool.BufHandle">BufHandle</a>)</code></li><li><a class="syn-name" href="#v-buf-size">buf-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">buf-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-capacity">capacity</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-destroy">destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-fill-pbuf-ring">fill-pbuf-ring</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fill-pbuf-ring</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-free-count">free-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">free-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a></code></li><li><a class="syn-name" href="#v-release">release</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">release</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-BufHandle" title="engine/mem/dma-pool.BufHandle">BufHandle</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-slice-empty">slice-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">slice-empty</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a></code></li><li><a class="syn-name" href="#v-slice-reserve-headroom">slice-reserve-headroom</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">slice-reserve-headroom</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a>)</code></li><li><a class="syn-name" href="#v-slice-reserve-tailroom">slice-reserve-tailroom</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">slice-reserve-tailroom</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a>)</code></li><li><a class="syn-name" href="#v-slice-split">slice-split</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">slice-split</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a>)</code></li><li><a class="syn-name" href="#v-slice-tailroom">slice-tailroom</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">slice-tailroom</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-slice-to-byte-span">slice-to-byte-span</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">slice-to-byte-span</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-ByteSpan" title="engine/types.ByteSpan">ByteSpan</a></code></li><li><a class="syn-name" href="#v-slice-truncate">slice-truncate</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">slice-truncate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a></code></li><li><a class="syn-name" href="#v-with-buf">with-buf</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-buf</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-BufHandle" title="engine/mem/dma-pool.BufHandle">BufHandle</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <span class="tok-variable">a</span></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-BufHandle">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BufHandle</strong></code><span class="doc-sig-links"><a href="#t-BufHandle" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/dma-pool/source/#L140" title="View source at line 140">Source</a></span></div>
<div class="doc-body">

Opaque owned handle to one acquired DMA buffer (`buf-id`, `base-addr`, `cap`).
Its constructor is private to `Engine.Mem.DmaPool`; callers must consume
linear (`%1`) handles through `dma-buf-as-slice` and `dma-pool-release`.

</div>
</article>

<article class="doc-entry" id="t-DmaPool">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DmaPool</strong></code><span class="doc-sig-links"><a href="#t-DmaPool" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/dma-pool/source/#L122" title="View source at line 122">Source</a></span></div>
<div class="doc-body">

Opaque handle to a pre-allocated, 4 KiB-aligned DMA buffer pool.
Holds raw addresses of the DMA header slab and contiguous DMA data slab;
its constructor is private to `Engine.Mem.DmaPool`.

</div>
</article>

<article class="doc-entry" id="t-Slice">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Slice</strong></code><span class="doc-sig-links"><a href="#t-Slice" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/dma-pool/source/#L146" title="View source at line 146">Source</a></span></div>
<div class="doc-body">

24-byte POD descriptor for a zero-copy byte range inside a DMA buffer.
Supports disjoint headroom, body, and tailroom slicing with `#[no-alloc]`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Slice"><code><strong class="tok-constructor">Slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">slice-buf-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">slice-off</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">slice-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">slice-cap</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">slice-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-acquire">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">acquire</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-BufHandle" title="engine/mem/dma-pool.BufHandle">BufHandle</a></code><span class="doc-sig-links"><a href="#v-acquire" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/dma-pool/source/#L227" title="View source at line 227">Source</a></span></div>
<div class="doc-body">

Acquire one 4 KiB-aligned DMA buffer from the pool in O(1) time.
Returns `None` when the pool is exhausted or invalid.

</div>
</article>

<article class="doc-entry" id="v-base-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">base-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-base-addr" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/dma-pool/source/#L440" title="View source at line 440">Source</a></span></div>
<div class="doc-body">

Return the 4 KiB-aligned base address of the contiguous DMA buffer slab.

</div>
</article>

<article class="doc-entry" id="v-buf-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">buf-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-buf-addr" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/dma-pool/source/#L445" title="View source at line 445">Source</a></span></div>
<div class="doc-body">

Return the 4 KiB-aligned address of buffer `buf-id`, or `0` if out of range.

</div>
</article>

<article class="doc-entry" id="v-buf-as-slice">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">buf-as-slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-BufHandle" title="engine/mem/dma-pool.BufHandle">BufHandle</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-BufHandle" title="engine/mem/dma-pool.BufHandle">BufHandle</a>)</code><span class="doc-sig-links"><a href="#v-buf-as-slice" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/dma-pool/source/#L291" title="View source at line 291">Source</a></span></div>
<div class="doc-body">

Linearly inspect a `DmaBufHandle` as a full-capacity 24-byte POD
`DmaSlice`, returning both the slice and the linear handle intact so the
caller must still release it via `dma-pool-release`.

</div>
</article>

<article class="doc-entry" id="v-buf-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">buf-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-buf-size" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/dma-pool/source/#L423" title="View source at line 423">Source</a></span></div>
<div class="doc-body">

Return the fixed size in bytes of each buffer in `pool`.

</div>
</article>

<article class="doc-entry" id="v-capacity">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-capacity" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/dma-pool/source/#L415" title="View source at line 415">Source</a></span></div>
<div class="doc-body">

Return the total number of buffers in `pool`.

</div>
</article>

<article class="doc-entry" id="v-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-destroy" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/dma-pool/source/#L203" title="View source at line 203">Source</a></span></div>
<div class="doc-body">

Unmap both the DMA buffer data slab and header/free-stack slab.

</div>
</article>

<article class="doc-entry" id="v-fill-pbuf-ring">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fill-pbuf-ring</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-fill-pbuf-ring" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/dma-pool/source/#L392" title="View source at line 392">Source</a></span></div>
<div class="doc-body">

Populate an `io_uring_buf` ring at `ring-addr` (capacity `ring-entries`
16-byte descriptors) with all pool buffers (`min(count, ring-entries, 65536)`).
Returns the number of populated descriptors so the Linux reactor can publish
`ring->tail` and register the ring via `IORING_REGISTER_PBUF_RING`.

</div>
</article>

<article class="doc-entry" id="v-free-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">free-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-free-count" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/dma-pool/source/#L431" title="View source at line 431">Source</a></span></div>
<div class="doc-body">

Return the number of currently available (unacquired) buffers in `pool`.

</div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/dma-pool/source/#L169" title="View source at line 169">Source</a></span></div>
<div class="doc-body">

Allocate a contiguous 4096-byte-aligned DMA buffer pool of `count` buffers,
each `buf-size` bytes (`buf-size` must be a power of two `>= 4096`, `count > 0`).
Returns `None` on invalid geometry or OS mapping failure.

</div>
</article>

<article class="doc-entry" id="v-release">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">release</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-BufHandle" title="engine/mem/dma-pool.BufHandle">BufHandle</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-release" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/dma-pool/source/#L245" title="View source at line 245">Source</a></span></div>
<div class="doc-body">

Release an owned linear (`%1`) `DmaBufHandle` back to `pool` in O(1) time.

</div>
</article>

<article class="doc-entry" id="v-slice-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">slice-empty</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a></code><span class="doc-sig-links"><a href="#v-slice-empty" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/dma-pool/source/#L304" title="View source at line 304">Source</a></span></div>
<div class="doc-body">

Construct an empty zero-length `DmaSlice`.

</div>
</article>

<article class="doc-entry" id="v-slice-reserve-headroom">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">slice-reserve-headroom</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a>)</code><span class="doc-sig-links"><a href="#v-slice-reserve-headroom" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/dma-pool/source/#L343" title="View source at line 343">Source</a></span></div>
<div class="doc-body">

Reserve `headroom` leading bytes from `s` (e.g. 9B HTTP/2 frame header
or 64B TLS/QUIC record header), returning `Some (headroom-slice, body-slice)`.
Returns `None` if `headroom > s.slice-len`.

</div>
</article>

<article class="doc-entry" id="v-slice-reserve-tailroom">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">slice-reserve-tailroom</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a>)</code><span class="doc-sig-links"><a href="#v-slice-reserve-tailroom" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/dma-pool/source/#L356" title="View source at line 356">Source</a></span></div>
<div class="doc-body">

Reserve `tailroom` trailing bytes from `s` (e.g. 16B AEAD auth tag),
returning `Some (body-slice, tailroom-slice)`.
Returns `None` if `tailroom > s.slice-len`.

</div>
</article>

<article class="doc-entry" id="v-slice-split">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">slice-split</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a>)</code><span class="doc-sig-links"><a href="#v-slice-split" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/dma-pool/source/#L336" title="View source at line 336">Source</a></span></div>
<div class="doc-body">

Split `s` into two disjoint, contiguous slices `[0, mid)` and `[mid, len)`.
Returns `None` if `mid > s.slice-len` or `mid > s.slice-cap`.

</div>
</article>

<article class="doc-entry" id="v-slice-tailroom">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">slice-tailroom</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-slice-tailroom" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/dma-pool/source/#L310" title="View source at line 310">Source</a></span></div>
<div class="doc-body">

Return the available tailroom (`slice-cap - slice-len`) in bytes.

</div>
</article>

<article class="doc-entry" id="v-slice-to-byte-span">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">slice-to-byte-span</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-ByteSpan" title="engine/types.ByteSpan">ByteSpan</a></code><span class="doc-sig-links"><a href="#v-slice-to-byte-span" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/dma-pool/source/#L364" title="View source at line 364">Source</a></span></div>
<div class="doc-body">

Convert a `DmaSlice` into a register-fit 16-byte `ByteSpan` referencing
the same registered buffer ID, offset, and length.

</div>
</article>

<article class="doc-entry" id="v-slice-truncate">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">slice-truncate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a></code><span class="doc-sig-links"><a href="#v-slice-truncate" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/dma-pool/source/#L317" title="View source at line 317">Source</a></span></div>
<div class="doc-body">

Truncate `slice-len` to `min(new-len, slice-cap)` while preserving
`slice-cap`, exposing the remainder as tailroom (e.g. for AEAD tags).

</div>
</article>

<article class="doc-entry" id="v-with-buf">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-buf</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-BufHandle" title="engine/mem/dma-pool.BufHandle">BufHandle</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-with-buf" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/dma-pool/source/#L268" title="View source at line 268">Source</a></span></div>
<div class="doc-body">

Acquire one 4 KiB-aligned DMA buffer and invoke `k pool state slice handle`
with both its 24-byte POD `DmaSlice` and its `%1` linear `DmaBufHandle`,
returning `on-empty` if the pool is exhausted.
Because `k` is invoked in non-tail position and `DmaSlice` is an unboxed
`#[repr(C, value)]` POD, the compiler stack-allocates `DmaBufHandle` on the
activation frame (`RC_FRAME`), giving 0 heap allocations and 0 atomic RC ops
in steady-state loops while preserving compile-time `%1` linearity.

</div>
</article>
