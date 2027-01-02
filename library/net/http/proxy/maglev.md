# net/http/proxy/maglev

Zero-allocation (`#[no-alloc]`) Google Maglev Consistent Hashing engine with weighted backend support, bitmap health masking / deterministic skip-unhealthy fallback probing, and lock-free epoch-swapped double-buffered table publication (`EpochRouter`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/http/proxy/maglev</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/http/proxy/maglev/source/">View source</a><a href="/packages/search/?q=%2Bnet/http/proxy/maglev">Search module</a><a href="/reference-sources/net/http/proxy/maglev.cinch" download="maglev.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../../data/bool.md), [data/core](../../../data/core.md), [data/machine](../../../data/machine.md), [engine/types](../../../engine/types.md), [prim/atomic](../../../prim/atomic.md).

<details class="doc-notes"><summary>Module notes</summary>

Zero-allocation (`#[no-alloc]`) Google Maglev Consistent Hashing engine
with weighted backend support, bitmap health masking / deterministic
skip-unhealthy fallback probing, and lock-free epoch-swapped double-buffered
table publication (`MaglevEpochRouter`).

Exact Google Maglev algorithm (Eisenbud et al., NSDI 2016):
  * Prime lookup table size `M` (default `65537`, or configurable primes such
    as `4099` / `257` for fast deterministic simulations).
  * Flat DMA-backed `U16` lookup table (`M * 2` bytes) inside one contiguous
    4 KiB-aligned anonymous `mmap` slab (`engine-dma-alloc`).
  * Two independent 64-bit hashes per backend `i`:
      `offset[i] = h1(key[i]) % M`
      `skip[i]   = (h2(key[i]) % (M - 1)) + 1`
  * Round-robin greedy fill (with per-backend weights) populates all `M`
    slots using exact modular stepping `cur = (cur + skip) % M` with zero
    divisions in the inner loop.
  * O(1) `#[no-alloc]` `maglev-lookup` and `maglev-lookup-healthy`.
  * Zero-downtime backend reload via `MaglevEpochRouter`: control plane
    rebuilds the standby table in place and publishes its slab pointer with
    `Prim.Atomic.atomic-store-release-i64`; data-plane readers acquire via
    `Prim.Atomic.atomic-load-acquire-i64` with zero locks and zero heap
    allocations.

</details>

<details class="doc-synopsis"><summary>Synopsis (39 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-EpochRouter">EpochRouter</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">EpochRouter</strong></code></li><li><a class="syn-name" href="#t-Table">Table</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Table</strong></code></li><li><a class="syn-name" href="#v-backend-is-healthy">backend-is-healthy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">backend-is-healthy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-backend-set-health">backend-set-health</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">backend-set-health</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-clear-backends">clear-backends</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">clear-backends</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-default-size">default-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">default-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-empty-slot">empty-slot</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">empty-slot</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-hash-key">hash-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hash-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-hash1">hash1</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hash1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-hash2">hash2</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hash2</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-lookup">lookup</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-lookup-healthy">lookup-healthy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lookup-healthy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-lookup-with-mask">lookup-with-mask</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lookup-with-mask</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-max-backends">max-backends</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-backends</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-rebuild">rebuild</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rebuild</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-remove-backend">remove-backend</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">remove-backend</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-router-active-table">router-active-table</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">router-active-table</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-EpochRouter" title="net/http/proxy/maglev.EpochRouter">EpochRouter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a></code></li><li><a class="syn-name" href="#v-router-destroy">router-destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">router-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-EpochRouter" title="net/http/proxy/maglev.EpochRouter">EpochRouter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-router-empty">router-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">router-empty</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-EpochRouter" title="net/http/proxy/maglev.EpochRouter">EpochRouter</a></code></li><li><a class="syn-name" href="#v-router-epoch">router-epoch</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">router-epoch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-EpochRouter" title="net/http/proxy/maglev.EpochRouter">EpochRouter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-router-lookup">router-lookup</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">router-lookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-EpochRouter" title="net/http/proxy/maglev.EpochRouter">EpochRouter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-router-lookup-healthy">router-lookup-healthy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">router-lookup-healthy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-EpochRouter" title="net/http/proxy/maglev.EpochRouter">EpochRouter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-router-new">router-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">router-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-EpochRouter" title="net/http/proxy/maglev.EpochRouter">EpochRouter</a></code></li><li><a class="syn-name" href="#v-router-standby-table">router-standby-table</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">router-standby-table</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-EpochRouter" title="net/http/proxy/maglev.EpochRouter">EpochRouter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a></code></li><li><a class="syn-name" href="#v-router-swap">router-swap</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">router-swap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-EpochRouter" title="net/http/proxy/maglev.EpochRouter">EpochRouter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-router-valid">router-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">router-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-EpochRouter" title="net/http/proxy/maglev.EpochRouter">EpochRouter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-set-backend">set-backend</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">set-backend</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-set-health-mask-u64">set-health-mask-u64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">set-health-mask-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-size257">size257</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">size257</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-size4099">size4099</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">size4099</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-table-backend-count">table-backend-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table-backend-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-table-destroy">table-destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code></li><li><a class="syn-name" href="#v-table-empty">table-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table-empty</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a></code></li><li><a class="syn-name" href="#v-table-epoch">table-epoch</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table-epoch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-table-max-backends">table-max-backends</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table-max-backends</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-table-new">table-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a></code></li><li><a class="syn-name" href="#v-table-populated">table-populated</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table-populated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-table-size">table-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-table-valid">table-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-EpochRouter">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">EpochRouter</strong></code><span class="doc-sig-links"><a href="#t-EpochRouter" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L687" title="View source at line 687">Source</a></span></div>
<div class="doc-body">

Double-buffered lock-free Maglev router (`#[repr(C, value)]` POD).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-EpochRouter"><code><strong class="tok-constructor">EpochRouter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-EpochRouter" title="net/http/proxy/maglev.EpochRouter">EpochRouter</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">mr-ctrl-base</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">mr-t0-base</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">mr-t1-base</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">mr-slab-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">mr-table-size</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">mr-max-backends</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Table">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Table</strong></code><span class="doc-sig-links"><a href="#t-Table" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L243" title="View source at line 243">Source</a></span></div>
<div class="doc-body">

24-byte `#[repr(C, value)]` POD handle to a DMA-backed Maglev table.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Table"><code><strong class="tok-constructor">Table</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">base</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">slab-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">table-size</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">max-backends</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-backend-is-healthy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">backend-is-healthy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-backend-is-healthy" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L442" title="View source at line 442">Source</a></span></div>
<div class="doc-body">

Query whether backend `id` is currently marked healthy in the bitmap.

</div>
</article>

<article class="doc-entry" id="v-backend-set-health">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">backend-set-health</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-backend-set-health" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L424" title="View source at line 424">Source</a></span></div>
<div class="doc-body">

Set backend `id`'s health bit (`True` = healthy, `False` = unhealthy).

</div>
</article>

<article class="doc-entry" id="v-clear-backends">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">clear-backends</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-clear-backends" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L412" title="View source at line 412">Source</a></span></div>
<div class="doc-body">

Clear all configured backends from `t` (zero heap allocation).

</div>
</article>

<article class="doc-entry" id="v-default-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">default-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-default-size" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L121" title="View source at line 121">Source</a></span></div>
<div class="doc-body">

Default Google Maglev prime table size `M = 65537`.

</div>
</article>

<article class="doc-entry" id="v-empty-slot">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">empty-slot</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-empty-slot" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L136" title="View source at line 136">Source</a></span></div>
<div class="doc-body">

Sentinel `U16` slot indicating an unpopulated or unavailable backend.

</div>
</article>

<article class="doc-entry" id="v-hash-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hash-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-hash-key" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L167" title="View source at line 167">Source</a></span></div>
<div class="doc-body">

Convenience 64-bit request key mixer for callers with sequential IDs.

</div>
</article>

<article class="doc-entry" id="v-hash1">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hash1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-hash1" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L147" title="View source at line 147">Source</a></span></div>
<div class="doc-body">

Independent 64-bit avalanche hash #1 (SplitMix64 finalizer).

</div>
</article>

<article class="doc-entry" id="v-hash2">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hash2</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-hash2" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L157" title="View source at line 157">Source</a></span></div>
<div class="doc-body">

Independent 64-bit avalanche hash #2 (distinct MurmurHash3 / Moremur constants).

</div>
</article>

<article class="doc-entry" id="v-lookup">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-lookup" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L575" title="View source at line 575">Source</a></span></div>
<div class="doc-body">

O(1) `#[no-alloc]` Maglev consistent-hash lookup: maps 64-bit `key-hash`
to backend ID `0..max-backends-1` (or `maglev-empty-slot` if table empty).

</div>
</article>

<article class="doc-entry" id="v-lookup-healthy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lookup-healthy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-lookup-healthy" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L610" title="View source at line 610">Source</a></span></div>
<div class="doc-body">

O(1) fast-path Maglev lookup with deterministic skip-unhealthy fallback
probing against the table's internal health bitmap. Zero heap allocations.

</div>
</article>

<article class="doc-entry" id="v-lookup-with-mask">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lookup-with-mask</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-lookup-with-mask" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L648" title="View source at line 648">Source</a></span></div>
<div class="doc-body">

Maglev lookup using an explicit 64-bit `health-mask` (bit `i` = 1 means
backend `i` is healthy). Zero heap allocations.

</div>
</article>

<article class="doc-entry" id="v-max-backends">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-backends</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-max-backends" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L141" title="View source at line 141">Source</a></span></div>
<div class="doc-body">

Upper limit on configured backends per Maglev table.

</div>
</article>

<article class="doc-entry" id="v-rebuild">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rebuild</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-rebuild" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L546" title="View source at line 546">Source</a></span></div>
<div class="doc-body">

Rebuild the Maglev lookup table in place using exact Google Maglev
permutation round-robin greedy fill. Zero heap allocations.
Returns the number of populated slots (`M` if at least 1 active backend, else `0`).

</div>
</article>

<article class="doc-entry" id="v-remove-backend">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">remove-backend</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-remove-backend" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L385" title="View source at line 385">Source</a></span></div>
<div class="doc-body">

Remove backend `id` from active participation (call `maglev-rebuild` to apply).

</div>
</article>

<article class="doc-entry" id="v-router-active-table">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">router-active-table</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-EpochRouter" title="net/http/proxy/maglev.EpochRouter">EpochRouter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a></code><span class="doc-sig-links"><a href="#v-router-active-table" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L742" title="View source at line 742">Source</a></span></div>
<div class="doc-body">

Lock-free acquire-load of the currently active `MaglevTable`.

</div>
</article>

<article class="doc-entry" id="v-router-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">router-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-EpochRouter" title="net/http/proxy/maglev.EpochRouter">EpochRouter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-router-destroy" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L730" title="View source at line 730">Source</a></span></div>
<div class="doc-body">

Unmap control slab and both double-buffered Maglev tables.

</div>
</article>

<article class="doc-entry" id="v-router-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">router-empty</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-EpochRouter" title="net/http/proxy/maglev.EpochRouter">EpochRouter</a></code><span class="doc-sig-links"><a href="#v-router-empty" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L697" title="View source at line 697">Source</a></span></div>
</article>

<article class="doc-entry" id="v-router-epoch">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">router-epoch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-EpochRouter" title="net/http/proxy/maglev.EpochRouter">EpochRouter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-router-epoch" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L781" title="View source at line 781">Source</a></span></div>
<div class="doc-body">

Read the current router reload epoch with acquire ordering.

</div>
</article>

<article class="doc-entry" id="v-router-lookup">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">router-lookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-EpochRouter" title="net/http/proxy/maglev.EpochRouter">EpochRouter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-router-lookup" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L789" title="View source at line 789">Source</a></span></div>
<div class="doc-body">

Lock-free O(1) `#[no-alloc]` lookup against the atomically acquired active table.

</div>
</article>

<article class="doc-entry" id="v-router-lookup-healthy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">router-lookup-healthy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-EpochRouter" title="net/http/proxy/maglev.EpochRouter">EpochRouter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-router-lookup-healthy" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L796" title="View source at line 796">Source</a></span></div>
<div class="doc-body">

Lock-free O(1) `#[no-alloc]` healthy lookup against the active table.

</div>
</article>

<article class="doc-entry" id="v-router-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">router-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-EpochRouter" title="net/http/proxy/maglev.EpochRouter">EpochRouter</a></code><span class="doc-sig-links"><a href="#v-router-new" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L708" title="View source at line 708">Source</a></span></div>
<div class="doc-body">

Allocate a double-buffered lock-free `MaglevEpochRouter` with two
identical DMA-backed `MaglevTable` buffers (`table-size`, `max-backends`).

</div>
</article>

<article class="doc-entry" id="v-router-standby-table">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">router-standby-table</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-EpochRouter" title="net/http/proxy/maglev.EpochRouter">EpochRouter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a></code><span class="doc-sig-links"><a href="#v-router-standby-table" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L753" title="View source at line 753">Source</a></span></div>
<div class="doc-body">

Return the inactive standby `MaglevTable` so the control plane can
reconfigure backends and call `maglev-rebuild` with zero reader contention.

</div>
</article>

<article class="doc-entry" id="v-router-swap">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">router-swap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-EpochRouter" title="net/http/proxy/maglev.EpochRouter">EpochRouter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-router-swap" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L764" title="View source at line 764">Source</a></span></div>
<div class="doc-body">

Atomically publish the standby table as the new active table using
`release` ordering and increment the router epoch. Returns the new epoch.

</div>
</article>

<article class="doc-entry" id="v-router-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">router-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-EpochRouter" title="net/http/proxy/maglev.EpochRouter">EpochRouter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-router-valid" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L702" title="View source at line 702">Source</a></span></div>
</article>

<article class="doc-entry" id="v-set-backend">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">set-backend</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-set-backend" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L360" title="View source at line 360">Source</a></span></div>
<div class="doc-body">

Configure backend slot `id` (`0..max-backends-1`) with stable 64-bit
identity `key`, relative `weight` (`0` treated as `1`), and `active` flag.
Call `maglev-rebuild` after batch edits to recompute the lookup table.

</div>
</article>

<article class="doc-entry" id="v-set-health-mask-u64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">set-health-mask-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-set-health-mask-u64" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L458" title="View source at line 458">Source</a></span></div>
<div class="doc-body">

Bulk-update the first 64 backends' health bits from a single `U64` mask.

</div>
</article>

<article class="doc-entry" id="v-size257">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">size257</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-size257" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L131" title="View source at line 131">Source</a></span></div>
<div class="doc-body">

Compact prime table size `M = 257` (for fast unit/DST checks).

</div>
</article>

<article class="doc-entry" id="v-size4099">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">size4099</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-size4099" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L126" title="View source at line 126">Source</a></span></div>
<div class="doc-body">

Medium prime table size `M = 4099`.

</div>
</article>

<article class="doc-entry" id="v-table-backend-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table-backend-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-table-backend-count" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L278" title="View source at line 278">Source</a></span></div>
</article>

<article class="doc-entry" id="v-table-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code><span class="doc-sig-links"><a href="#v-table-destroy" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L340" title="View source at line 340">Source</a></span></div>
<div class="doc-body">

Unmap the DMA slab backing `tbl`.

</div>
</article>

<article class="doc-entry" id="v-table-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table-empty</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a></code><span class="doc-sig-links"><a href="#v-table-empty" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L251" title="View source at line 251">Source</a></span></div>
</article>

<article class="doc-entry" id="v-table-epoch">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table-epoch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-table-epoch" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L285" title="View source at line 285">Source</a></span></div>
</article>

<article class="doc-entry" id="v-table-max-backends">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table-max-backends</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-table-max-backends" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L266" title="View source at line 266">Source</a></span></div>
</article>

<article class="doc-entry" id="v-table-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a></code><span class="doc-sig-links"><a href="#v-table-new" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L309" title="View source at line 309">Source</a></span></div>
<div class="doc-body">

Allocate a new DMA-backed Maglev lookup table of prime size `table-size`
(pass `0` for default `65537`; must be `>= 3` and odd/prime) supporting up
to `max-backends` backends (`1..4096`).

</div>
</article>

<article class="doc-entry" id="v-table-populated">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table-populated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-table-populated" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L271" title="View source at line 271">Source</a></span></div>
</article>

<article class="doc-entry" id="v-table-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-table-size" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L261" title="View source at line 261">Source</a></span></div>
</article>

<article class="doc-entry" id="v-table-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/maglev/#t-Table" title="net/http/proxy/maglev.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-table-valid" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/maglev/source/#L256" title="View source at line 256">Source</a></span></div>
</article>
