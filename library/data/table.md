# data/table

Phantom-moded relational tables (`Table Open a`, `Table Closed a`, `Table Equiv (a, a)`) and exhaustive finite lookup tables (`TotalTable k a`) with compile-time completeness checks and `O(1)` indexed lookups.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/table</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/table/source/">View source</a><a href="/packages/search/?q=%2Bdata/table">Search module</a><a href="/reference-sources/data/table.cinch" download="table.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [category/foldable](../category/foldable.md), [data/array](array.md), [data/bool](bool.md), [data/core](core.md), [data/finite](finite.md), [data/list](list.md), [data/machine](machine.md), [data/nat](nat.md), [data/set](set.md), [prim/rel](../prim/rel.md), [relation/eq](../relation/eq.md), [relation/ord](../relation/ord.md).

<details class="doc-notes"><summary>Module notes</summary>

Data.Table: phantom-moded relational tables (`Table Open a`, `Table Closed a`,
`Table Equiv (a, a)`) and exhaustive finite lookup tables (`TotalTable k a`).

Putting `mode` first gives `Table mode : Type -> Type`, so `Foldable (Table mode)`
covers compile-time extensible collector tables (`Table Open a`), equivalence
relations (`Table Equiv (a, a)`), and sealed read-only tables (`Table Closed a`).

</details>

<details class="doc-synopsis"><summary>Synopsis (26 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Closed">Closed</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Closed</strong></code></li><li><a class="syn-name" href="#t-Equiv">Equiv</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Equiv</strong></code></li><li><a class="syn-name" href="#t-Open">Open</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Open</strong></code></li><li><a class="syn-name" href="#t-Table">Table</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Table</strong> <span class="tok-variable">mode</span> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#t-TotalTable">TotalTable</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TotalTable</strong> <span class="tok-variable">k</span> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#c-WritableTable">WritableTable</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">WritableTable</strong> <span class="tok-variable">mode</span></code></li><li><a class="syn-name" href="#v-close">close</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">close</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">f</span>: <span class="tok-constructor">Type</span> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">Type</span>) <span class="tok-variable">a</span>. (<span class="tok-variable">ff</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/category/foldable/#c-Foldable" title="category/foldable.Foldable">Foldable</a> <span class="tok-variable">f</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">f</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Closed" title="prim/rel.Closed">Closed</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-close-total">close-total</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">close-total</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">a</span>. (<span class="tok-variable">fk</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/finite/#c-Finite" title="data/finite.Finite">Finite</a> <span class="tok-variable">k</span>, <span class="tok-variable">ek</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">k</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Open" title="prim/rel.Open">Open</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-TotalTable" title="prim/rel.TotalTable">TotalTable</a> <span class="tok-variable">k</span> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-equiv-classes">equiv-classes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">equiv-classes</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ea</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Equiv" title="prim/rel.Equiv">Equiv</a> (<span class="tok-variable">a</span>, <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<span class="tok-variable">a</span>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span>)</code></li><li><a class="syn-name" href="#v-equiv-from-pairs">equiv-from-pairs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">equiv-from-pairs</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ea</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<span class="tok-variable">a</span>, <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Equiv" title="prim/rel.Equiv">Equiv</a> (<span class="tok-variable">a</span>, <span class="tok-variable">a</span>)</code></li><li><a class="syn-name" href="#v-equiv-rep">equiv-rep</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">equiv-rep</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ea</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Equiv" title="prim/rel.Equiv">Equiv</a> (<span class="tok-variable">a</span>, <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-from-json">from-json</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-json</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Closed" title="prim/rel.Closed">Closed</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-from-list">from-list</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-list</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ea</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Closed" title="prim/rel.Closed">Closed</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-is-empty">is-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-empty</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">mode</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <span class="tok-variable">mode</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-lookup-total">lookup-total</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lookup-total</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">a</span>. (<span class="tok-variable">fk</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/finite/#c-Finite" title="data/finite.Finite">Finite</a> <span class="tok-variable">k</span>, <span class="tok-variable">ek</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-TotalTable" title="prim/rel.TotalTable">TotalTable</a> <span class="tok-variable">k</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-member">member</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">member</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">mode</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ea</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <span class="tok-variable">mode</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-open">open</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">open</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Open" title="prim/rel.Open">Open</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-open-equiv">open-equiv</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">open-equiv</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ea</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Equiv" title="prim/rel.Equiv">Equiv</a> (<span class="tok-variable">a</span>, <span class="tok-variable">a</span>)</code></li><li><a class="syn-name" href="#v-open-keyed">open-keyed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">open-keyed</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">k</span>. (<span class="tok-variable">ek</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">k</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Open" title="prim/rel.Open">Open</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-same-equiv_3f">same-equiv?</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">same-equiv?</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ea</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Equiv" title="prim/rel.Equiv">Equiv</a> (<span class="tok-variable">a</span>, <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-size">size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">size</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">mode</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <span class="tok-variable">mode</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-to-array">to-array</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-array</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">mode</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <span class="tok-variable">mode</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/array/" title="Array">Array</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-to-list">to-list</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-list</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Closed" title="prim/rel.Closed">Closed</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-to-set">to-set</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-set</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">oa</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Closed" title="prim/rel.Closed">Closed</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-total-size">total-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">total-size</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-TotalTable" title="prim/rel.TotalTable">TotalTable</a> <span class="tok-variable">k</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-total-to-table">total-to-table</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">total-to-table</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-TotalTable" title="prim/rel.TotalTable">TotalTable</a> <span class="tok-variable">k</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Closed" title="prim/rel.Closed">Closed</a> <span class="tok-variable">a</span></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Closed">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Closed</strong></code><span class="doc-sig-links"><a href="#t-Closed" title="Permalink">#</a><a href="/packages/stdlib/prim/rel/source/#L74" title="View source at line 74">Source</a></span></div>
<div class="doc-body">

Phantom mode tag for sealed, read-only tables.

</div>
</article>

<article class="doc-entry" id="t-Equiv">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Equiv</strong></code><span class="doc-sig-links"><a href="#t-Equiv" title="Permalink">#</a><a href="/packages/stdlib/prim/rel/source/#L77" title="View source at line 77">Source</a></span></div>
<div class="doc-body">

Phantom mode tag for compile-time extensible equivalence-relation tables.

<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#c-WritableTable" title="prim/rel.WritableTable">WritableTable</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Equiv" title="prim/rel.Equiv">Equiv</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/prim/rel/#instances">prim/rel</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-Open">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Open</strong></code><span class="doc-sig-links"><a href="#t-Open" title="Permalink">#</a><a href="/packages/stdlib/prim/rel/source/#L71" title="View source at line 71">Source</a></span></div>
<div class="doc-body">

Phantom mode tag for compile-time extensible collector tables populated via `meta insert`.

<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#c-WritableTable" title="prim/rel.WritableTable">WritableTable</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Open" title="prim/rel.Open">Open</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/prim/rel/#instances">prim/rel</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-Table">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Table</strong> <span class="tok-variable">mode</span> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#t-Table" title="Permalink">#</a><a href="/packages/stdlib/prim/rel/source/#L83" title="View source at line 83">Source</a></span></div>
<div class="doc-body">

Phantom-moded relational table of rows of type `a`. Putting `mode` first gives
`Table mode : Type -> Type`, so `Foldable (Table mode)` covers `Table Open a`,
`Table Closed a`, and `Table Equiv (a, a)`.

<details class="doc-instances"><summary>Instances (4)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/convert/#c-FromK" title="data/convert.FromK">FromK</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <span class="tok-variable">mode</span>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/query/#t-Query" title="prim/rel.Query">Query</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/query/#instances">data/query</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/query/#c-IntoQuery" title="data/query.IntoQuery">IntoQuery</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <span class="tok-variable">mode</span>)</code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/query/#instances">data/query</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <span class="tok-variable">mode</span>) <span class="tok-variable">a</span>)</code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/table/#instances">data/table</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/category/foldable/#c-Foldable" title="category/foldable.Foldable">Foldable</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <span class="tok-variable">mode</span>)</code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/table/#instances">data/table</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-TotalTable">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TotalTable</strong> <span class="tok-variable">k</span> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#t-TotalTable" title="Permalink">#</a><a href="/packages/stdlib/prim/rel/source/#L101" title="View source at line 101">Source</a></span></div>
<div class="doc-body">

Exhaustive, duplicate-free total lookup table keyed over every inhabitant of
`Finite k`. Top-level `close-total` bindings verify complete domain coverage
(`E-TABLE-INCOMPLETE`) and key uniqueness (`E-TABLE-KEY-CONFLICT`) at compile time.

<details class="doc-instances"><summary>Instances (4)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/convert/#c-FromK" title="data/convert.FromK">FromK</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-TotalTable" title="prim/rel.TotalTable">TotalTable</a> <span class="tok-variable">k</span>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/query/#t-Query" title="prim/rel.Query">Query</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/query/#instances">data/query</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/query/#c-IntoQuery" title="data/query.IntoQuery">IntoQuery</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-TotalTable" title="prim/rel.TotalTable">TotalTable</a> <span class="tok-variable">k</span>)</code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/query/#instances">data/query</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-TotalTable" title="prim/rel.TotalTable">TotalTable</a> <span class="tok-variable">k</span>) <span class="tok-variable">a</span>)</code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/table/#instances">data/table</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/category/foldable/#c-Foldable" title="category/foldable.Foldable">Foldable</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-TotalTable" title="prim/rel.TotalTable">TotalTable</a> <span class="tok-variable">k</span>)</code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/table/#instances">data/table</a></span></li></ul></details>
</div>
</article>

# Signatures

<article class="doc-entry" id="c-WritableTable">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">WritableTable</strong> <span class="tok-variable">mode</span></code><span class="doc-sig-links"><a href="#c-WritableTable" title="Permalink">#</a><a href="/packages/stdlib/prim/rel/source/#L88" title="View source at line 88">Source</a></span></div>
<div class="doc-body">

Capability signature restricting `meta insert` targets to `Table Open` and
`Table Equiv` (rejecting `Table Closed`).

<details class="doc-instances"><summary>Instances (2)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#c-WritableTable" title="prim/rel.WritableTable">WritableTable</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Equiv" title="prim/rel.Equiv">Equiv</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/prim/rel/#instances">prim/rel</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#c-WritableTable" title="prim/rel.WritableTable">WritableTable</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Open" title="prim/rel.Open">Open</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/prim/rel/#instances">prim/rel</a></span></li></ul></details>
</div>
</article>

# Values

<article class="doc-entry" id="v-close">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">close</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">f</span>: <span class="tok-constructor">Type</span> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">Type</span>) <span class="tok-variable">a</span>. (<span class="tok-variable">ff</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/category/foldable/#c-Foldable" title="category/foldable.Foldable">Foldable</a> <span class="tok-variable">f</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">f</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Closed" title="prim/rel.Closed">Closed</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-close" title="Permalink">#</a><a href="/packages/stdlib/data/table/source/#L60" title="View source at line 60">Source</a></span></div>
<div class="doc-body">

Seal any `Foldable` source (`Table Open a`, `Query a`, `List a`, `Option a`)
into a read-only `Table Closed a` view.

</div>
</article>

<article class="doc-entry" id="v-close-total">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">close-total</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">a</span>. (<span class="tok-variable">fk</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/finite/#c-Finite" title="data/finite.Finite">Finite</a> <span class="tok-variable">k</span>, <span class="tok-variable">ek</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">k</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Open" title="prim/rel.Open">Open</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-TotalTable" title="prim/rel.TotalTable">TotalTable</a> <span class="tok-variable">k</span> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-close-total" title="Permalink">#</a><a href="/packages/stdlib/data/table/source/#L197" title="View source at line 197">Source</a></span></div>
<div class="doc-body">

Seal an open collector table into a `TotalTable k a` ordered densely over
`Finite k`. Top-level bindings verify compile-time exhaustiveness
(`E-TABLE-INCOMPLETE`) and key uniqueness (`E-TABLE-KEY-CONFLICT`).

</div>
</article>

<article class="doc-entry" id="v-equiv-classes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">equiv-classes</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ea</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Equiv" title="prim/rel.Equiv">Equiv</a> (<span class="tok-variable">a</span>, <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<span class="tok-variable">a</span>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span>)</code><span class="doc-sig-links"><a href="#v-equiv-classes" title="Permalink">#</a><a href="/packages/stdlib/data/table/source/#L388" title="View source at line 388">Source</a></span></div>
<div class="doc-body">

Partition all elements recorded in `tbl` into `(canonical_rep, class_members)` pairs.

</div>
</article>

<article class="doc-entry" id="v-equiv-from-pairs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">equiv-from-pairs</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ea</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<span class="tok-variable">a</span>, <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Equiv" title="prim/rel.Equiv">Equiv</a> (<span class="tok-variable">a</span>, <span class="tok-variable">a</span>)</code><span class="doc-sig-links"><a href="#v-equiv-from-pairs" title="Permalink">#</a><a href="/packages/stdlib/data/table/source/#L339" title="View source at line 339">Source</a></span></div>
<div class="doc-body">

Build a `Table Equiv (a, a)` from equivalence pairs `(u, v)` in `O(N * alpha(N))`,
storing one `(element, canonical_representative)` entry per distinct element.

</div>
</article>

<article class="doc-entry" id="v-equiv-rep">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">equiv-rep</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ea</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Equiv" title="prim/rel.Equiv">Equiv</a> (<span class="tok-variable">a</span>, <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-equiv-rep" title="Permalink">#</a><a href="/packages/stdlib/data/table/source/#L360" title="View source at line 360">Source</a></span></div>
<div class="doc-body">

Return the canonical class representative of `x` in `tbl` (or `x` itself by
reflexivity when `x` has no recorded equivalences). Compile-time converged
equivalence tables automatically use a precomputed `O(1)` index.

</div>
</article>

<article class="doc-entry" id="v-from-json">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-json</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Closed" title="prim/rel.Closed">Closed</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-from-json" title="Permalink">#</a><a href="/packages/stdlib/data/table/source/#L64" title="View source at line 64">Source</a></span></div>
<div class="doc-body">

Load a compile-time JSON snapshot into a sealed `Table Closed a`.

</div>
</article>

<article class="doc-entry" id="v-from-list">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-list</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ea</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Closed" title="prim/rel.Closed">Closed</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-from-list" title="Permalink">#</a><a href="/packages/stdlib/data/table/source/#L68" title="View source at line 68">Source</a></span></div>
<div class="doc-body">

Deduplicate `xs` in first-seen order into a sealed `Table Closed a`.

</div>
</article>

<article class="doc-entry" id="v-is-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-empty</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">mode</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <span class="tok-variable">mode</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-empty" title="Permalink">#</a><a href="/packages/stdlib/data/table/source/#L102" title="View source at line 102">Source</a></span></div>
<div class="doc-body">

Return `True` when `tbl` contains zero rows.

</div>
</article>

<article class="doc-entry" id="v-lookup-total">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lookup-total</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">a</span>. (<span class="tok-variable">fk</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/finite/#c-Finite" title="data/finite.Finite">Finite</a> <span class="tok-variable">k</span>, <span class="tok-variable">ek</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-TotalTable" title="prim/rel.TotalTable">TotalTable</a> <span class="tok-variable">k</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-lookup-total" title="Permalink">#</a><a href="/packages/stdlib/data/table/source/#L211" title="View source at line 211">Source</a></span></div>
<div class="doc-body">

Total lookup over `TotalTable k a`: returns the row `a` directly without `Option`.
Compile-time converged tables use direct `O(1)` key indexing.

</div>
</article>

<article class="doc-entry" id="v-member">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">member</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">mode</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ea</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <span class="tok-variable">mode</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-member" title="Permalink">#</a><a href="/packages/stdlib/data/table/source/#L108" title="View source at line 108">Source</a></span></div>
<div class="doc-body">

Test whether `want` is a row of `tbl`.
Compile-time converged scalar tables automatically use a precomputed `O(1)` index.

</div>
</article>

<article class="doc-entry" id="v-open">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">open</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Open" title="prim/rel.Open">Open</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-open" title="Permalink">#</a><a href="/packages/stdlib/data/table/source/#L44" title="View source at line 44">Source</a></span></div>
<div class="doc-body">

Declare an open compile-time collector table populated via `meta insert`.

</div>
</article>

<article class="doc-entry" id="v-open-equiv">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">open-equiv</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ea</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Equiv" title="prim/rel.Equiv">Equiv</a> (<span class="tok-variable">a</span>, <span class="tok-variable">a</span>)</code><span class="doc-sig-links"><a href="#v-open-equiv" title="Permalink">#</a><a href="/packages/stdlib/data/table/source/#L55" title="View source at line 55">Source</a></span></div>
<div class="doc-body">

Declare a compile-time extensible equivalence relation populated via `meta insert`.
Equivalence classes are maintained in `O(N * alpha(N))` without materializing
quadratic transitive-closure pairs.

</div>
</article>

<article class="doc-entry" id="v-open-keyed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">open-keyed</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">k</span>. (<span class="tok-variable">ek</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">k</span>) <span class="tok-operator">=&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">k</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Open" title="prim/rel.Open">Open</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-open-keyed" title="Permalink">#</a><a href="/packages/stdlib/data/table/source/#L49" title="View source at line 49">Source</a></span></div>
<div class="doc-body">

Declare an open compile-time collector table enforcing functional uniqueness on `key-fn`.
Duplicate keys with unequal rows fail compilation with `E-META-CONFLICT`.

</div>
</article>

<article class="doc-entry" id="v-same-equiv_3f">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">same-equiv?</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ea</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Equiv" title="prim/rel.Equiv">Equiv</a> (<span class="tok-variable">a</span>, <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-same-equiv_3f" title="Permalink">#</a><a href="/packages/stdlib/data/table/source/#L368" title="View source at line 368">Source</a></span></div>
<div class="doc-body">

Test whether `x` and `y` belong to the same equivalence class in `tbl`.

</div>
</article>

<article class="doc-entry" id="v-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">size</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">mode</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <span class="tok-variable">mode</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-size" title="Permalink">#</a><a href="/packages/stdlib/data/table/source/#L97" title="View source at line 97">Source</a></span></div>
<div class="doc-body">

Number of rows in `tbl` in `O(1)`.

</div>
</article>

<article class="doc-entry" id="v-to-array">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-array</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">mode</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <span class="tok-variable">mode</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/array/" title="Array">Array</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-to-array" title="Permalink">#</a><a href="/packages/stdlib/data/table/source/#L84" title="View source at line 84">Source</a></span></div>
<div class="doc-body">

View the rows of `tbl` as a contiguous `Array a` in `O(1)`.

</div>
</article>

<article class="doc-entry" id="v-to-list">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-list</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Closed" title="prim/rel.Closed">Closed</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-to-list" title="Permalink">#</a><a href="/packages/stdlib/data/table/source/#L89" title="View source at line 89">Source</a></span></div>
<div class="doc-body">

Materialize a sealed `Table Closed a` as a `List a` in canonical row order.

</div>
</article>

<article class="doc-entry" id="v-to-set">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-set</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">oa</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Closed" title="prim/rel.Closed">Closed</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-to-set" title="Permalink">#</a><a href="/packages/stdlib/data/table/source/#L93" title="View source at line 93">Source</a></span></div>
<div class="doc-body">

Materialize a sealed `Table Closed a` as an ordered `Set a`.

</div>
</article>

<article class="doc-entry" id="v-total-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">total-size</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-TotalTable" title="prim/rel.TotalTable">TotalTable</a> <span class="tok-variable">k</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-total-size" title="Permalink">#</a><a href="/packages/stdlib/data/table/source/#L223" title="View source at line 223">Source</a></span></div>
<div class="doc-body">

Number of rows in `tbl` in `O(1)` (equal to the cardinality of `Finite k`).

</div>
</article>

<article class="doc-entry" id="v-total-to-table">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">total-to-table</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-TotalTable" title="prim/rel.TotalTable">TotalTable</a> <span class="tok-variable">k</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Closed" title="prim/rel.Closed">Closed</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-total-to-table" title="Permalink">#</a><a href="/packages/stdlib/data/table/source/#L218" title="View source at line 218">Source</a></span></div>
<div class="doc-body">

View a `TotalTable k a` as a sealed `Table Closed a` without copying rows.

</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Eq_Table"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <span class="tok-variable">mode</span>) <span class="tok-variable">a</span>)</code> <span class="doc-inst-meta">Implicit · <code>data/table.Eq_Table</code></span></li>
<li id="i-Eq_TotalTable"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-TotalTable" title="prim/rel.TotalTable">TotalTable</a> <span class="tok-variable">k</span>) <span class="tok-variable">a</span>)</code> <span class="doc-inst-meta">Implicit · <code>data/table.Eq_TotalTable</code></span></li>
<li id="i-Foldable_Table"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/category/foldable/#c-Foldable" title="category/foldable.Foldable">Foldable</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <span class="tok-variable">mode</span>)</code> <span class="doc-inst-meta">Implicit · <code>data/table.Foldable_Table</code></span></li>
<li id="i-Foldable_TotalTable"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/category/foldable/#c-Foldable" title="category/foldable.Foldable">Foldable</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-TotalTable" title="prim/rel.TotalTable">TotalTable</a> <span class="tok-variable">k</span>)</code> <span class="doc-inst-meta">Implicit · <code>data/table.Foldable_TotalTable</code></span></li>
</ul>
