# data/map

Ordered maps with comparison constraints, lookup, insertion, removal, traversal, and collection-literal support.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/map</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/map/source/">View source</a><a href="/packages/search/?q=%2Bdata/map">Search module</a><a href="/reference-sources/data/map.cinch" download="map.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [category/applicative](../category/applicative.md), [category/filterable](../category/filterable.md), [data/from-map](from-map.md), [data/list](list.md), [data/machine](machine.md), [data/option](option.md), [relation/ord](../relation/ord.md).

<details class="doc-notes"><summary>Module notes</summary>

Data.Map: the ordered map.

An unbalanced binary search tree over `Ord k` (decision D105).
`map-insert` keeps the left subtree strictly smaller and the right
strictly greater, so a repeated key replaces the stored value in
place.

Module scheme (design/base-library.md): the type's home carries its
`FromMap` instance (map literals at `Map`).

</details>

<details class="doc-synopsis" open><summary>Synopsis (16 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Map">Map</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Map</strong> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code></li><li><a class="syn-name" href="#v-delete">delete</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">delete</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code></li><li><a class="syn-name" href="#v-empty">empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">empty</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code></li><li><a class="syn-name" href="#v-filter">filter</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">filter</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. (<span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code></li><li><a class="syn-name" href="#v-fold">fold</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fold</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-variable">b</span>. (<span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span></code></li><li><a class="syn-name" href="#v-from-pairs">from-pairs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-pairs</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<span class="tok-variable">k</span>, <span class="tok-variable">v</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code></li><li><a class="syn-name" href="#v-insert">insert</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">insert</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code></li><li><a class="syn-name" href="#v-is-empty">is-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-empty</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-keys">keys</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">keys</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">k</span></code></li><li><a class="syn-name" href="#v-lookup">lookup</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lookup</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">v</span></code></li><li><a class="syn-name" href="#v-map">map</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-variable">w</span>. (<span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">w</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">w</span></code></li><li><a class="syn-name" href="#v-size">size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">size</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-to-list">to-list</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-list</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<span class="tok-variable">k</span>, <span class="tok-variable">v</span>)</code></li><li><a class="syn-name" href="#v-union">union</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">union</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code></li><li><a class="syn-name" href="#v-union-with">union-with</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">union-with</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> (<span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">v</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code></li><li><a class="syn-name" href="#v-values">values</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">v</span></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Map">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Map</strong> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code><span class="doc-sig-links"><a href="#t-Map" title="Permalink">#</a><a href="/packages/stdlib/data/map/source/#L28" title="View source at line 28">Source</a></span></div>
<div class="doc-body">

The ordered map: an unbalanced binary search tree over `Ord k`
(decision D105). `map-insert` keeps the left subtree strictly
smaller and the right strictly greater, so a repeated key replaces
the stored value in place.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Tip"><code><strong class="tok-constructor">Tip</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code></li><li id="k-Bin"><code><strong class="tok-constructor">Bin</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code></li></ul></div>
<details class="doc-instances"><summary>Instances (4)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/category/filterable/#c-Filterable" title="category/filterable.Filterable">Filterable</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span>)</code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/map/#instances">data/map</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/from-map/#c-FromMap" title="data/from-map.FromMap">FromMap</a> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span>) <span class="tok-variable">v</span>) <span class="tok-variable">k</span> <span class="tok-variable">v</span></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/map/#instances">data/map</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/types/#c-FromJSON" title="text/json/types.FromJSON">FromJSON</a> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span>) <span class="tok-variable">v</span>)</code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/text/json/types/#instances">text/json/types</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/types/#c-ToJSON" title="text/json/types.ToJSON">ToJSON</a> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span>) <span class="tok-variable">v</span>)</code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/text/json/types/#instances">text/json/types</a></span></li></ul></details>
</div>
</article>

# Values

<article class="doc-entry" id="v-delete">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">delete</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code><span class="doc-sig-links"><a href="#v-delete" title="Permalink">#</a><a href="/packages/stdlib/data/map/source/#L64" title="View source at line 64">Source</a></span></div>
<div class="doc-body">

Removal: the search descends as `map-lookup` does, and the found
node's subtrees rejoin through `map-glue`. An absent key rebuilds
the same tree, so no view can tell a delete of an absent key from
the identity.

</div>
</article>

<article class="doc-entry" id="v-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">empty</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code><span class="doc-sig-links"><a href="#v-empty" title="Permalink">#</a><a href="/packages/stdlib/data/map/source/#L57" title="View source at line 57">Source</a></span></div>
<div class="doc-body">

The empty map, as a name (the family's other homes already spell
theirs `set-empty`/`hash-map-empty`; the bootstrap exposed `Tip`
only through the data declaration).

</div>
</article>

<article class="doc-entry" id="v-filter">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">filter</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. (<span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code><span class="doc-sig-links"><a href="#v-filter" title="Permalink">#</a><a href="/packages/stdlib/data/map/source/#L169" title="View source at line 169">Source</a></span></div>
<div class="doc-body">

Keep the entries the predicate accepts; a dropped node's children
rejoin with `map-glue`, so no `Ord` is needed either (Data.Map's
`filterWithKey`). The predicate sees the KEY as well as the value:
the entry, not the bare value, is what this module lists.

</div>
</article>

<article class="doc-entry" id="v-fold">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fold</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-variable">b</span>. (<span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span></code><span class="doc-sig-links"><a href="#v-fold" title="Permalink">#</a><a href="/packages/stdlib/data/map/source/#L180" title="View source at line 180">Source</a></span></div>
<div class="doc-body">

A RIGHT fold in ascending key order (Data.Map's `foldrWithKey`).
The right direction is the one that agrees with the view: folding
with `Cons` rebuilds `map-to-list` exactly, and the empty map is
the identity. The accumulator's role is the right (second) value.

</div>
</article>

<article class="doc-entry" id="v-from-pairs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-pairs</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<span class="tok-variable">k</span>, <span class="tok-variable">v</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code><span class="doc-sig-links"><a href="#v-from-pairs" title="Permalink">#</a><a href="/packages/stdlib/data/map/source/#L48" title="View source at line 48">Source</a></span></div>
</article>

<article class="doc-entry" id="v-insert">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">insert</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code><span class="doc-sig-links"><a href="#v-insert" title="Permalink">#</a><a href="/packages/stdlib/data/map/source/#L32" title="View source at line 32">Source</a></span></div>
</article>

<article class="doc-entry" id="v-is-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-empty</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-empty" title="Permalink">#</a><a href="/packages/stdlib/data/map/source/#L153" title="View source at line 153">Source</a></span></div>
<div class="doc-body">

Named `map-is-empty` because the bare `is-empty` is the list's
(`List a -> Bool`) and this language has no overloading to share
one spelling across carriers; the module prefix is how the family
disambiguates. (`map-null` was the alternative; `null` is the
`Foldable` class method's name and would suggest that class.)

</div>
</article>

<article class="doc-entry" id="v-keys">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">keys</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">k</span></code><span class="doc-sig-links"><a href="#v-keys" title="Permalink">#</a><a href="/packages/stdlib/data/map/source/#L123" title="View source at line 123">Source</a></span></div>
<div class="doc-body">

The keys in ascending order.

</div>
</article>

<article class="doc-entry" id="v-lookup">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lookup</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">v</span></code><span class="doc-sig-links"><a href="#v-lookup" title="Permalink">#</a><a href="/packages/stdlib/data/map/source/#L40" title="View source at line 40">Source</a></span></div>
</article>

<article class="doc-entry" id="v-map">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-variable">w</span>. (<span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">w</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">w</span></code><span class="doc-sig-links"><a href="#v-map" title="Permalink">#</a><a href="/packages/stdlib/data/map/source/#L160" title="View source at line 160">Source</a></span></div>
<div class="doc-body">

Rewrite the values, leave the keys where they are. The shape is
preserved, so no `Ord` is needed (Data.Map's `map`).

</div>
</article>

<article class="doc-entry" id="v-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">size</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-size" title="Permalink">#</a><a href="/packages/stdlib/data/map/source/#L143" title="View source at line 143">Source</a></span></div>
<div class="doc-body">

The entry count: the O(n) walk (the node carries no size, only the
key/value pair).

</div>
</article>

<article class="doc-entry" id="v-to-list">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-list</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<span class="tok-variable">k</span>, <span class="tok-variable">v</span>)</code><span class="doc-sig-links"><a href="#v-to-list" title="Permalink">#</a><a href="/packages/stdlib/data/map/source/#L114" title="View source at line 114">Source</a></span></div>
<div class="doc-body">

The entries in ascending key order. The tree IS an ordered search
tree, so this order is observable and stable: the tests pin it
against a known construction, and a caller may rely on it.

</div>
</article>

<article class="doc-entry" id="v-union">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">union</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code><span class="doc-sig-links"><a href="#v-union" title="Permalink">#</a><a href="/packages/stdlib/data/map/source/#L88" title="View source at line 88">Source</a></span></div>
<div class="doc-body">

The LEFT map's value wins a shared key (Data.Map's `union`): the
left map's entries are inserted into the right, and `map-insert`
replaces the stored value in place. Two n-entry maps cost
O(n log n).

</div>
</article>

<article class="doc-entry" id="v-union-with">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">union-with</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> (<span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">v</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code><span class="doc-sig-links"><a href="#v-union-with" title="Permalink">#</a><a href="/packages/stdlib/data/map/source/#L94" title="View source at line 94">Source</a></span></div>
<div class="doc-body">

The union of `map-union` with a shared key combined instead of
chosen: `f` sees the LEFT value first and the right value second
(Data.Map's `unionWith`).

</div>
</article>

<article class="doc-entry" id="v-values">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">v</span></code><span class="doc-sig-links"><a href="#v-values" title="Permalink">#</a><a href="/packages/stdlib/data/map/source/#L133" title="View source at line 133">Source</a></span></div>
<div class="doc-body">

The values in ascending KEY order (Data.Map's `elems`), never in
insertion order.

</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Filterable_Map"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/category/filterable/#c-Filterable" title="category/filterable.Filterable">Filterable</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span>)</code> <span class="doc-inst-meta">Implicit · <code>data/map.Filterable_Map</code></span></li>
<li id="i-FromMap_Map"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/from-map/#c-FromMap" title="data/from-map.FromMap">FromMap</a> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <span class="tok-variable">k</span>) <span class="tok-variable">v</span>) <span class="tok-variable">k</span> <span class="tok-variable">v</span></code> <span class="doc-inst-meta">Implicit · <code>data/map.FromMap_Map</code></span></li>
</ul>
