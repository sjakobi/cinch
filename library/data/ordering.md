# data/ordering

The LT, EQ, and GT comparison result vocabulary and its instances.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/ordering</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/ordering/source/">View source</a><a href="/packages/search/?q=%2Bdata/ordering">Search module</a><a href="/reference-sources/data/ordering.cinch" download="ordering.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/monoid](../algebra/monoid.md), [algebra/semigroup](../algebra/semigroup.md).

<details class="doc-notes"><summary>Module notes</summary>

Data.Ordering: the three-way comparison result.

Module scheme (design/base-library.md): the type's home carries its
instance family (the parked-instance deviation of D159 is over).

</details>

<details class="doc-synopsis" open><summary>Synopsis (1 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Ordering">Ordering</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Ordering</strong></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Ordering">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Ordering</strong></code><span class="doc-sig-links"><a href="#t-Ordering" title="Permalink">#</a><a href="/packages/stdlib/data/ordering/source/#L11" title="View source at line 11">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-LT"><code><strong class="tok-constructor">LT</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/ordering/#t-Ordering" title="data/ordering.Ordering">Ordering</a></code></li><li id="k-EQ"><code><strong class="tok-constructor">EQ</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/ordering/#t-Ordering" title="data/ordering.Ordering">Ordering</a></code></li><li id="k-GT"><code><strong class="tok-constructor">GT</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/ordering/#t-Ordering" title="data/ordering.Ordering">Ordering</a></code></li></ul></div>
<details class="doc-instances"><summary>Instances (5)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/monoid/#c-Monoid" title="algebra/monoid.Monoid">Monoid</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/ordering/#t-Ordering" title="data/ordering.Ordering">Ordering</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/ordering/#instances">data/ordering</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/semigroup/#c-Semigroup" title="algebra/semigroup.Semigroup">Semigroup</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/ordering/#t-Ordering" title="data/ordering.Ordering">Ordering</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/ordering/#instances">data/ordering</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/types/#c-FromJSON" title="text/json/types.FromJSON">FromJSON</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/ordering/#t-Ordering" title="data/ordering.Ordering">Ordering</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/text/json/types/#instances">text/json/types</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/types/#c-ToJSON" title="text/json/types.ToJSON">ToJSON</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/ordering/#t-Ordering" title="data/ordering.Ordering">Ordering</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/text/json/types/#instances">text/json/types</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/show/#c-Show" title="text/show.Show">Show</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/ordering/#t-Ordering" title="data/ordering.Ordering">Ordering</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/text/show/#instances">text/show</a></span></li></ul></details>
</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Monoid_Ordering"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/monoid/#c-Monoid" title="algebra/monoid.Monoid">Monoid</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/ordering/#t-Ordering" title="data/ordering.Ordering">Ordering</a></code> <span class="doc-inst-meta">Implicit · <code>data/ordering.Monoid_Ordering</code></span><div class="doc-child-prose">EQ is the identity (moved from Algebra.Monoid).</div></li>
<li id="i-Semigroup_Ordering"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/semigroup/#c-Semigroup" title="algebra/semigroup.Semigroup">Semigroup</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/ordering/#t-Ordering" title="data/ordering.Ordering">Ordering</a></code> <span class="doc-inst-meta">Implicit · <code>data/ordering.Semigroup_Ordering</code></span><div class="doc-child-prose">Lexicographic composition of comparisons: compare x y &lt;&gt; compare y z gives compare x z when the first is not EQ (moved from Algebra.Semigroup at the prelude split).</div></li>
</ul>
