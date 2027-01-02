# engine/mem/arena

Pre-allocated DMA-backed per-operation bump arena (`BumpArena`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import engine/mem/arena</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/engine/mem/arena/source/">View source</a><a href="/packages/search/?q=%2Bengine/mem/arena">Search module</a><a href="/reference-sources/engine/mem/arena.cinch" download="arena.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [engine/types](../types.md), [prim/atomic](../../prim/atomic.md).

<details class="doc-notes"><summary>Module notes</summary>

Pre-allocated DMA-backed per-operation bump arena (`BumpArena`).

Designed for request-scoped, tick-scoped, or frame-scoped scratch memory on
pinned engine workers:
  * Backed by a single 4 KiB-aligned anonymous `mmap` DMA region allocated
    once in `bump-arena-new` and unmapped in `bump-arena-destroy`.
  * Stores its 64-bit bump cursor in a 64-byte cache-line header at the start
    of the DMA region, so `BumpArena` itself is a 32-byte `#[repr(C, value)]`
    POD handle with zero heap allocation and zero reference-counting traffic.
  * `bump-arena-alloc` aligns allocations to any power-of-two boundary
    (e.g. `8`, `16`, `64`) with overflow checking and returns `0` on OOM or
    invalid alignment.
  * `bump-arena-mark` / `bump-arena-rewind` support nested LIFO scratch
    scopes, and `bump-arena-reset` reclaims the entire arena with a single
    64-bit zero store to the cursor.

</details>

<details class="doc-synopsis" open><summary>Synopsis (12 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-BumpArena">BumpArena</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BumpArena</strong></code></li><li><a class="syn-name" href="#v-bump-arena-alloc">bump-arena-alloc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bump-arena-alloc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/arena/#t-BumpArena" title="engine/mem/arena.BumpArena">BumpArena</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-bump-arena-base-addr">bump-arena-base-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bump-arena-base-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/arena/#t-BumpArena" title="engine/mem/arena.BumpArena">BumpArena</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-bump-arena-capacity">bump-arena-capacity</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bump-arena-capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/arena/#t-BumpArena" title="engine/mem/arena.BumpArena">BumpArena</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-bump-arena-destroy">bump-arena-destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bump-arena-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/arena/#t-BumpArena" title="engine/mem/arena.BumpArena">BumpArena</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code></li><li><a class="syn-name" href="#v-bump-arena-is-valid">bump-arena-is-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bump-arena-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/arena/#t-BumpArena" title="engine/mem/arena.BumpArena">BumpArena</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-bump-arena-mark">bump-arena-mark</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bump-arena-mark</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/arena/#t-BumpArena" title="engine/mem/arena.BumpArena">BumpArena</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-bump-arena-new">bump-arena-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bump-arena-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/arena/#t-BumpArena" title="engine/mem/arena.BumpArena">BumpArena</a></code></li><li><a class="syn-name" href="#v-bump-arena-remaining">bump-arena-remaining</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bump-arena-remaining</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/arena/#t-BumpArena" title="engine/mem/arena.BumpArena">BumpArena</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-bump-arena-reset">bump-arena-reset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bump-arena-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/arena/#t-BumpArena" title="engine/mem/arena.BumpArena">BumpArena</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-bump-arena-rewind">bump-arena-rewind</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bump-arena-rewind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/arena/#t-BumpArena" title="engine/mem/arena.BumpArena">BumpArena</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-bump-arena-used">bump-arena-used</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bump-arena-used</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/arena/#t-BumpArena" title="engine/mem/arena.BumpArena">BumpArena</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-BumpArena">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BumpArena</strong></code><span class="doc-sig-links"><a href="#t-BumpArena" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/arena/source/#L69" title="View source at line 69">Source</a></span></div>
<div class="doc-body">

Handle to a pre-allocated DMA-backed bump arena.
32-byte `#[repr(C, value)]` POD record: zero heap alloc, zero RC traffic.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-BumpArena"><code><strong class="tok-constructor">BumpArena</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/arena/#t-BumpArena" title="engine/mem/arena.BumpArena">BumpArena</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">arena-dma-base</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">arena-total-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">arena-data-base</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">arena-cap</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-bump-arena-alloc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bump-arena-alloc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/arena/#t-BumpArena" title="engine/mem/arena.BumpArena">BumpArena</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-bump-arena-alloc" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/arena/source/#L129" title="View source at line 129">Source</a></span></div>
<div class="doc-body">

Bump-allocate `size-bytes` aligned to power-of-two `align-bytes`
(e.g. `8`, `16`, `64`). Returns the aligned raw byte address, or `0`
if `arena` is invalid, `align-bytes` is not a power of two, or
insufficient capacity remains. Zero heap allocation.

</div>
</article>

<article class="doc-entry" id="v-bump-arena-base-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bump-arena-base-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/arena/#t-BumpArena" title="engine/mem/arena.BumpArena">BumpArena</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-bump-arena-base-addr" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/arena/source/#L89" title="View source at line 89">Source</a></span></div>
<div class="doc-body">

Return the 64-byte-aligned base byte address of the arena payload region.

</div>
</article>

<article class="doc-entry" id="v-bump-arena-capacity">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bump-arena-capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/arena/#t-BumpArena" title="engine/mem/arena.BumpArena">BumpArena</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-bump-arena-capacity" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/arena/source/#L95" title="View source at line 95">Source</a></span></div>
<div class="doc-body">

Return the total usable byte capacity of `arena`.

</div>
</article>

<article class="doc-entry" id="v-bump-arena-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bump-arena-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/arena/#t-BumpArena" title="engine/mem/arena.BumpArena">BumpArena</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code><span class="doc-sig-links"><a href="#v-bump-arena-destroy" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/arena/source/#L119" title="View source at line 119">Source</a></span></div>
<div class="doc-body">

Unmap the DMA region backing `arena`.

</div>
</article>

<article class="doc-entry" id="v-bump-arena-is-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bump-arena-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/arena/#t-BumpArena" title="engine/mem/arena.BumpArena">BumpArena</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-bump-arena-is-valid" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/arena/source/#L83" title="View source at line 83">Source</a></span></div>
<div class="doc-body">

Return `True` if `arena` holds a valid mapped DMA region.

</div>
</article>

<article class="doc-entry" id="v-bump-arena-mark">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bump-arena-mark</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/arena/#t-BumpArena" title="engine/mem/arena.BumpArena">BumpArena</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-bump-arena-mark" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/arena/source/#L158" title="View source at line 158">Source</a></span></div>
<div class="doc-body">

Snapshot the current bump cursor offset (bytes used) for a later
`bump-arena-rewind`. Zero heap allocation.

</div>
</article>

<article class="doc-entry" id="v-bump-arena-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bump-arena-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/arena/#t-BumpArena" title="engine/mem/arena.BumpArena">BumpArena</a></code><span class="doc-sig-links"><a href="#v-bump-arena-new" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/arena/source/#L101" title="View source at line 101">Source</a></span></div>
<div class="doc-body">

Pre-allocate a DMA-backed bump arena with `cap-bytes` usable bytes.
Returns an invalid arena (`bump-arena-is-valid a == False`) if
`cap-bytes == 0`, arithmetic overflows, or DMA mapping fails.

</div>
</article>

<article class="doc-entry" id="v-bump-arena-remaining">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bump-arena-remaining</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/arena/#t-BumpArena" title="engine/mem/arena.BumpArena">BumpArena</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-bump-arena-remaining" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/arena/source/#L196" title="View source at line 196">Source</a></span></div>
<div class="doc-body">

Return the number of unallocated bytes remaining in `arena`.

</div>
</article>

<article class="doc-entry" id="v-bump-arena-reset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bump-arena-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/arena/#t-BumpArena" title="engine/mem/arena.BumpArena">BumpArena</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-bump-arena-reset" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/arena/source/#L182" title="View source at line 182">Source</a></span></div>
<div class="doc-body">

Reset the entire bump arena in O(1) via a single 64-bit zero store to
the cursor. Zero heap allocation.

</div>
</article>

<article class="doc-entry" id="v-bump-arena-rewind">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bump-arena-rewind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/arena/#t-BumpArena" title="engine/mem/arena.BumpArena">BumpArena</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-bump-arena-rewind" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/arena/source/#L166" title="View source at line 166">Source</a></span></div>
<div class="doc-body">

Rewind the bump cursor back to a previously saved `mark` (`<= used`).
Returns `False` if `arena` is invalid or `mark > used`. Zero heap allocation.

</div>
</article>

<article class="doc-entry" id="v-bump-arena-used">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bump-arena-used</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/arena/#t-BumpArena" title="engine/mem/arena.BumpArena">BumpArena</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-bump-arena-used" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/arena/source/#L190" title="View source at line 190">Source</a></span></div>
<div class="doc-body">

Return the number of bytes currently allocated from `arena`.

</div>
</article>
