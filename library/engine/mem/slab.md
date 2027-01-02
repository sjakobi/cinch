# engine/mem/slab

Zero-allocation generational slab allocators for the Cinch engine.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import engine/mem/slab</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/engine/mem/slab/source/">View source</a><a href="/packages/search/?q=%2Bengine/mem/slab">Search module</a><a href="/reference-sources/engine/mem/slab.cinch" download="slab.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [data/mutable/array](../../data/mutable/array.md), [data/mutable/var](../../data/mutable/var.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [engine/types](../types.md), [prim/atomic](../../prim/atomic.md).

<details class="doc-notes"><summary>Module notes</summary>

Zero-allocation generational slab allocators for the Cinch engine.

Provides two generational slab implementations sharing `Engine.Types.GenHandle`
(`(gen << 32) | idx`, where valid generations start at `1` and wrap skipping
`0` so `gen-handle-null ()` is never live):

  1. `RawSlab` — a DMA-backed (`engine-dma-alloc` / `engine-dma-free`),
     fixed-stride POD slab whose header, intrusive `U32` freelist, `U32`
     generation table, and 64-byte-aligned slot payload array all live inside
     one contiguous page-aligned DMA region. Hot operations (`raw-slab-alloc`,
     `raw-slab-free`, `raw-slab-is-live`, `raw-slab-slot-addr`,
     `raw-slab-live-count`) execute in O(1) with zero heap allocation and
     zero reference-counting traffic via `Prim.Atomic.raw-*`.

  2. `Slab r a` — a region-indexed typed mutable generational slab backed by
     `Data.Mutable.Array` and `Data.Mutable.Var` for arbitrary Cinch values.
     Freeing a slot overwrites its payload with `None` immediately so values
     are released without leaking.

Formal safety, deadlock-freedom, liveness, and abstract-map refinement proofs
live in `Engine.Mem.Slab.Spec` (M1 `SlabMachine`).

</details>

<details class="doc-synopsis"><summary>Synopsis (25 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-RawSlab">RawSlab</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RawSlab</strong></code></li><li><a class="syn-name" href="#t-Slab">Slab</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Slab</strong> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-alloc">alloc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">alloc</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-Slab" title="engine/mem/slab.Slab">Slab</a> <span class="tok-variable">r</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a></code></li><li><a class="syn-name" href="#v-capacity">capacity</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">capacity</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-Slab" title="engine/mem/slab.Slab">Slab</a> <span class="tok-variable">r</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-free">free</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">free</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-Slab" title="engine/mem/slab.Slab">Slab</a> <span class="tok-variable">r</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-get">get</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">get</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-Slab" title="engine/mem/slab.Slab">Slab</a> <span class="tok-variable">r</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-is-live">is-live</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-live</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-Slab" title="engine/mem/slab.Slab">Slab</a> <span class="tok-variable">r</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-live-count">live-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">live-count</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-Slab" title="engine/mem/slab.Slab">Slab</a> <span class="tok-variable">r</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-Slab" title="engine/mem/slab.Slab">Slab</a> <span class="tok-variable">r</span> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-next-gen">next-gen</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">next-gen</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-raw-alloc">raw-alloc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-alloc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a></code></li><li><a class="syn-name" href="#v-raw-capacity">raw-capacity</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-raw-free">raw-free</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-free</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-raw-is-live">raw-is-live</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-is-live</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-raw-live-count">raw-live-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-live-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-raw-new">raw-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a></code></li><li><a class="syn-name" href="#v-raw-slab-destroy">raw-slab-destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-slab-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code></li><li><a class="syn-name" href="#v-raw-slab-is-valid">raw-slab-is-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-slab-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-raw-slab-read-u32">raw-slab-read-u32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-slab-read-u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-raw-slab-read-u64">raw-slab-read-u64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-slab-read-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-raw-slab-slot-addr">raw-slab-slot-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-slab-slot-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-raw-slab-stride">raw-slab-stride</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-slab-stride</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-raw-slab-write-u32">raw-slab-write-u32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-slab-write-u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-raw-slab-write-u64">raw-slab-write-u64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-slab-write-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-set">set</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">set</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-Slab" title="engine/mem/slab.Slab">Slab</a> <span class="tok-variable">r</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-RawSlab">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RawSlab</strong></code><span class="doc-sig-links"><a href="#t-RawSlab" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L139" title="View source at line 139">Source</a></span></div>
<div class="doc-body">

Handle to a contiguous DMA-backed generational slab.
32-byte `#[repr(C, value)]` POD record: passing by value incurs zero heap
allocation and zero reference-counting traffic.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-RawSlab"><code><strong class="tok-constructor">RawSlab</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">raw-slab-base</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">raw-slab-total-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">raw-slab-data-off</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">raw-slab-cap</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">raw-slab-stride</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Slab">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Slab</strong> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#t-Slab" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L367" title="View source at line 367">Source</a></span></div>
<div class="doc-body">

Region-indexed fixed-capacity generational slab for arbitrary Cinch values.

</div>
</article>

# Values

<article class="doc-entry" id="v-alloc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">alloc</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-Slab" title="engine/mem/slab.Slab">Slab</a> <span class="tok-variable">r</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a></code><span class="doc-sig-links"><a href="#v-alloc" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L421" title="View source at line 421">Source</a></span></div>
<div class="doc-body">

Allocate a slot holding `val` in O(1).
Returns `gen-handle-null ()` when `slab` is full.

</div>
</article>

<article class="doc-entry" id="v-capacity">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">capacity</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-Slab" title="engine/mem/slab.Slab">Slab</a> <span class="tok-variable">r</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-capacity" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L400" title="View source at line 400">Source</a></span></div>
<div class="doc-body">

Fixed capacity of `slab`.

</div>
</article>

<article class="doc-entry" id="v-free">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">free</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-Slab" title="engine/mem/slab.Slab">Slab</a> <span class="tok-variable">r</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-free" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L472" title="View source at line 472">Source</a></span></div>
<div class="doc-body">

Free the slot identified by `h`, releasing its stored value (`Some val`),
advancing its generation (skipping `0`), and pushing the slot onto the freelist.
Returns `None` on double-free, stale generation, null handle, or out-of-bounds index.

</div>
</article>

<article class="doc-entry" id="v-get">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">get</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-Slab" title="engine/mem/slab.Slab">Slab</a> <span class="tok-variable">r</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-get" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L454" title="View source at line 454">Source</a></span></div>
<div class="doc-body">

Look up the value stored at live handle `h`, or `None` if stale/dead/null/oob.

</div>
</article>

<article class="doc-entry" id="v-is-live">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-live</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-Slab" title="engine/mem/slab.Slab">Slab</a> <span class="tok-variable">r</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-live" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L439" title="View source at line 439">Source</a></span></div>
<div class="doc-body">

Return `True` iff `h` references a live slot in `slab` with matching generation.

</div>
</article>

<article class="doc-entry" id="v-live-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">live-count</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-Slab" title="engine/mem/slab.Slab">Slab</a> <span class="tok-variable">r</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-live-count" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L405" title="View source at line 405">Source</a></span></div>
<div class="doc-body">

Number of currently live slots in `slab`.

</div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-Slab" title="engine/mem/slab.Slab">Slab</a> <span class="tok-variable">r</span> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L386" title="View source at line 386">Source</a></span></div>
<div class="doc-body">

Create a new region-indexed typed generational slab with fixed capacity `cap`.

</div>
</article>

<article class="doc-entry" id="v-next-gen">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">next-gen</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-next-gen" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L104" title="View source at line 104">Source</a></span></div>
<div class="doc-body">

Advance a non-zero generation counter, wrapping `0xFFFFFFFF -> 1` so `0`
is never issued and `gen-handle-null ()` is never live.

</div>
</article>

<article class="doc-entry" id="v-raw-alloc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-alloc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a></code><span class="doc-sig-links"><a href="#v-raw-alloc" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L226" title="View source at line 226">Source</a></span></div>
<div class="doc-body">

Allocate one slot in O(1) with zero heap allocation.
Returns `gen-handle-null ()` when `slab` is full or invalid.

</div>
</article>

<article class="doc-entry" id="v-raw-capacity">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-raw-capacity" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L160" title="View source at line 160">Source</a></span></div>
<div class="doc-body">

Fixed slot capacity of `slab`.

</div>
</article>

<article class="doc-entry" id="v-raw-free">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-free</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-raw-free" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L269" title="View source at line 269">Source</a></span></div>
<div class="doc-body">

Free the slot identified by `h` in O(1), advancing its generation
(skipping `0`) and pushing it back onto the intrusive freelist.
Returns `False` on double-free, stale generation, null handle, or
out-of-bounds index.

</div>
</article>

<article class="doc-entry" id="v-raw-is-live">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-is-live</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-raw-is-live" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L249" title="View source at line 249">Source</a></span></div>
<div class="doc-body">

Return `True` iff `h` points to a currently live slot with a matching
non-zero generation. Rejects null handles, out-of-bounds indices, freed
slots, and stale ABA handles.

</div>
</article>

<article class="doc-entry" id="v-raw-live-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-live-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-raw-live-count" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L309" title="View source at line 309">Source</a></span></div>
<div class="doc-body">

Return the current number of live slots in `slab`.

</div>
</article>

<article class="doc-entry" id="v-raw-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a></code><span class="doc-sig-links"><a href="#v-raw-new" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L185" title="View source at line 185">Source</a></span></div>
<div class="doc-body">

Allocate a new DMA-backed generational slab of `cap` slots with byte
stride `stride-bytes` (rounded up to an 8-byte boundary).
Returns an invalid slab (`raw-slab-is-valid s == False`) if `cap == 0`,
`stride-bytes == 0`, arithmetic overflows, or DMA mapping fails.

</div>
</article>

<article class="doc-entry" id="v-raw-slab-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-slab-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code><span class="doc-sig-links"><a href="#v-raw-slab-destroy" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L218" title="View source at line 218">Source</a></span></div>
<div class="doc-body">

Release the DMA region backing `slab`.

</div>
</article>

<article class="doc-entry" id="v-raw-slab-is-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-slab-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-raw-slab-is-valid" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L154" title="View source at line 154">Source</a></span></div>
<div class="doc-body">

Return `True` if `slab` holds a valid mapped DMA region.

</div>
</article>

<article class="doc-entry" id="v-raw-slab-read-u32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-slab-read-u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-raw-slab-read-u32" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L341" title="View source at line 341">Source</a></span></div>
<div class="doc-body">

Read a `U32` word at byte offset `field-off` inside live slot `h`
(returns `0` if `h` is stale/dead or `field-off + 4 > stride`).

</div>
</article>

<article class="doc-entry" id="v-raw-slab-read-u64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-slab-read-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-raw-slab-read-u64" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L317" title="View source at line 317">Source</a></span></div>
<div class="doc-body">

Read a `U64` word at byte offset `field-off` inside live slot `h`
(returns `0` if `h` is stale/dead or `field-off + 8 > stride`).

</div>
</article>

<article class="doc-entry" id="v-raw-slab-slot-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-slab-slot-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-raw-slab-slot-addr" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L299" title="View source at line 299">Source</a></span></div>
<div class="doc-body">

Return the raw 64-bit byte address of the slot payload for `h`, or `0`
if `h` is null, out of bounds, dead, or has a stale generation.

</div>
</article>

<article class="doc-entry" id="v-raw-slab-stride">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-slab-stride</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-raw-slab-stride" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L166" title="View source at line 166">Source</a></span></div>
<div class="doc-body">

Byte stride per slot (aligned up to a multiple of 8 bytes).

</div>
</article>

<article class="doc-entry" id="v-raw-slab-write-u32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-slab-write-u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-raw-slab-write-u32" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L352" title="View source at line 352">Source</a></span></div>
<div class="doc-body">

Write a `U32` word at byte offset `field-off` inside live slot `h`.
Returns `False` if `h` is stale/dead or `field-off + 4 > stride`.

</div>
</article>

<article class="doc-entry" id="v-raw-slab-write-u64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-slab-write-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-RawSlab" title="engine/mem/slab.RawSlab">RawSlab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-raw-slab-write-u64" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L328" title="View source at line 328">Source</a></span></div>
<div class="doc-body">

Write a `U64` word at byte offset `field-off` inside live slot `h`.
Returns `False` if `h` is stale/dead or `field-off + 8 > stride`.

</div>
</article>

<article class="doc-entry" id="v-set">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">set</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/#t-Slab" title="engine/mem/slab.Slab">Slab</a> <span class="tok-variable">r</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-set" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/source/#L462" title="View source at line 462">Source</a></span></div>
<div class="doc-body">

Replace the value stored at live handle `h`. Returns `False` if stale/dead/null/oob.

</div>
</article>
