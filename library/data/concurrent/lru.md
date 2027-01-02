# data/concurrent/lru

A bounded concurrent approximate-LRU cache (`Lru k v`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/concurrent/lru</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/concurrent/lru/source/">View source</a><a href="/packages/search/?q=%2Bdata/concurrent/lru">Search module</a><a href="/reference-sources/data/concurrent/lru.cinch" download="lru.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../bool.md), [data/concurrent/hash-map](hash-map.md), [data/hash](../hash.md), [data/list](../list.md), [data/machine](../machine.md), [data/nat](../nat.md), [data/option](../option.md), [effect/concurrent/atomic](../../effect/concurrent/atomic.md), [relation/eq](../../relation/eq.md).

<details class="doc-notes"><summary>Module notes</summary>

Data.Concurrent.Lru: a bounded concurrent approximate-LRU cache (`ConcurrentLru k v`).

Built on `ConcurrentHashMap k (LruEntry v)` plus a monotonic `AtomicU64`
insert clock and an `AtomicI64` entry counter:
  * `lru-get` performs a read-only `atomic-u64-load` on the shared clock and
    only updates the per-entry timestamp when it lags behind, eliminating
    shared cache-line RMW contention across concurrent readers.
  * `lru-insert` tracks entry count in O(1) (`AtomicI64`) and skips eviction
    checks completely on key overwrites or when under capacity (avoiding the
    64-shard `cmap-size` scan on the common path).
  * When insertions exceed `capacity`, the oldest entry (lowest access tick)
    is swept out.

</details>

<details class="doc-synopsis" open><summary>Synopsis (8 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Lru">Lru</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Lru</strong> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code></li><li><a class="syn-name" href="#v-capacity">capacity</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">capacity</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/lru/#t-Lru" title="data/concurrent/lru.Lru">Lru</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-clear">clear</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">clear</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/lru/#t-Lru" title="data/concurrent/lru.Lru">Lru</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-get">get</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">get</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. (<span class="tok-variable">h</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/hash/#c-Hash" title="data/hash.Hash">Hash</a> <span class="tok-variable">k</span>, <span class="tok-variable">eq</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/lru/#t-Lru" title="data/concurrent/lru.Lru">Lru</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">v</span></code></li><li><a class="syn-name" href="#v-insert">insert</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">insert</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. (<span class="tok-variable">h</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/hash/#c-Hash" title="data/hash.Hash">Hash</a> <span class="tok-variable">k</span>, <span class="tok-variable">eq</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/lru/#t-Lru" title="data/concurrent/lru.Lru">Lru</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/lru/#t-Lru" title="data/concurrent/lru.Lru">Lru</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code></li><li><a class="syn-name" href="#v-remove">remove</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">remove</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. (<span class="tok-variable">h</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/hash/#c-Hash" title="data/hash.Hash">Hash</a> <span class="tok-variable">k</span>, <span class="tok-variable">eq</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/lru/#t-Lru" title="data/concurrent/lru.Lru">Lru</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">v</span></code></li><li><a class="syn-name" href="#v-size">size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">size</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/lru/#t-Lru" title="data/concurrent/lru.Lru">Lru</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Lru">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Lru</strong> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code><span class="doc-sig-links"><a href="#t-Lru" title="Permalink">#</a><a href="/packages/stdlib/data/concurrent/lru/source/#L36" title="View source at line 36">Source</a></span></div>
<div class="doc-body">

A bounded concurrent LRU cache. Constructors are private.

</div>
</article>

# Values

<article class="doc-entry" id="v-capacity">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">capacity</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/lru/#t-Lru" title="data/concurrent/lru.Lru">Lru</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-capacity" title="Permalink">#</a><a href="/packages/stdlib/data/concurrent/lru/source/#L49" title="View source at line 49">Source</a></span></div>
<div class="doc-body">

Return the configured maximum entry capacity.

</div>
</article>

<article class="doc-entry" id="v-clear">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">clear</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/lru/#t-Lru" title="data/concurrent/lru.Lru">Lru</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-clear" title="Permalink">#</a><a href="/packages/stdlib/data/concurrent/lru/source/#L126" title="View source at line 126">Source</a></span></div>
<div class="doc-body">

Remove all entries from the cache.

</div>
</article>

<article class="doc-entry" id="v-get">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">get</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. (<span class="tok-variable">h</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/hash/#c-Hash" title="data/hash.Hash">Hash</a> <span class="tok-variable">k</span>, <span class="tok-variable">eq</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/lru/#t-Lru" title="data/concurrent/lru.Lru">Lru</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">v</span></code><span class="doc-sig-links"><a href="#v-get" title="Permalink">#</a><a href="/packages/stdlib/data/concurrent/lru/source/#L61" title="View source at line 61">Source</a></span></div>
<div class="doc-body">

Look up `key`, refreshing its access timestamp on a hit without taking
a global write lock or performing an atomic RMW on the shared clock.

</div>
</article>

<article class="doc-entry" id="v-insert">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">insert</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. (<span class="tok-variable">h</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/hash/#c-Hash" title="data/hash.Hash">Hash</a> <span class="tok-variable">k</span>, <span class="tok-variable">eq</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/lru/#t-Lru" title="data/concurrent/lru.Lru">Lru</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-insert" title="Permalink">#</a><a href="/packages/stdlib/data/concurrent/lru/source/#L102" title="View source at line 102">Source</a></span></div>
<div class="doc-body">

Insert `key -> val`, evicting least-recently-used entries if `capacity`
is exceeded. If `capacity == 0`, the insertion is a no-op.

</div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/lru/#t-Lru" title="data/concurrent/lru.Lru">Lru</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/data/concurrent/lru/source/#L40" title="View source at line 40">Source</a></span></div>
<div class="doc-body">

Create an empty `ConcurrentLru` with the given maximum entry `capacity`.

</div>
</article>

<article class="doc-entry" id="v-remove">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">remove</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. (<span class="tok-variable">h</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/hash/#c-Hash" title="data/hash.Hash">Hash</a> <span class="tok-variable">k</span>, <span class="tok-variable">eq</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/lru/#t-Lru" title="data/concurrent/lru.Lru">Lru</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">v</span></code><span class="doc-sig-links"><a href="#v-remove" title="Permalink">#</a><a href="/packages/stdlib/data/concurrent/lru/source/#L117" title="View source at line 117">Source</a></span></div>
<div class="doc-body">

Remove `key`, returning its previous cached value if present.

</div>
</article>

<article class="doc-entry" id="v-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">size</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/lru/#t-Lru" title="data/concurrent/lru.Lru">Lru</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-size" title="Permalink">#</a><a href="/packages/stdlib/data/concurrent/lru/source/#L53" title="View source at line 53">Source</a></span></div>
<div class="doc-body">

Return the current number of cached entries in O(1).

</div>
</article>
