# data/finite

Exact finite domain enumeration for algebraic data and records, with `deriving (Finite)`.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/finite</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/finite/source/">View source</a><a href="/packages/search/?q=%2Bdata/finite">Search module</a><a href="/reference-sources/data/finite.cinch" download="finite.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](bool.md), [data/list](list.md), [data/option](option.md), [data/result](result.md).

<details class="doc-notes"><summary>Module notes</summary>

Types with finitely many values, and the list of all of them.

`deriving (Finite)` works for data types whose fields are `Finite` too:

```cinch
data Light deriving (Finite)
  | Off
  | On Bool
```

`enumerate ()` is then `[Off, On False, On True]`. Don't derive it for a recursive type:
`enumerate` would never return.

</details>

<details class="doc-synopsis" open><summary>Synopsis (3 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#c-Finite">Finite</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Finite</strong> <span class="tok-variable">a</span></code></li><li class="syn-sub"><a class="syn-name" href="#m-Finite-enumerate">enumerate</a><code class="syn-sig"><strong class="tok-variable">enumerate</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">dict</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/finite/#c-Finite" title="data/finite.Finite">Finite</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-cross">cross</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cross</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">b</span></code></li></ul>
</details>

# Signatures

<article class="doc-entry" id="c-Finite">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Finite</strong> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#c-Finite" title="Permalink">#</a><a href="/packages/stdlib/data/finite/source/#L22" title="View source at line 22">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Methods</h4><ul><li id="m-Finite-enumerate"><div class="doc-method-row"><code><strong class="tok-variable">enumerate</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">dict</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/finite/#c-Finite" title="data/finite.Finite">Finite</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#m-Finite-enumerate" title="Permalink">#</a><a href="/packages/stdlib/data/finite/source/#L24">Source</a></span></div><div class="doc-child-prose">Every value of the type, once.</div></li></ul></div>
<details class="doc-instances"><summary>Instances (7)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/finite/#c-Finite" title="data/finite.Finite">Finite</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/finite/#instances">data/finite</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/finite/#c-Finite" title="data/finite.Finite">Finite</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span>)</code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/finite/#instances">data/finite</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/finite/#c-Finite" title="data/finite.Finite">Finite</a> (<span class="tok-variable">a</span>, <span class="tok-variable">b</span>)</code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/finite/#instances">data/finite</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/finite/#c-Finite" title="data/finite.Finite">Finite</a> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <span class="tok-variable">e</span>) <span class="tok-variable">a</span>)</code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/finite/#instances">data/finite</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/finite/#c-Finite" title="data/finite.Finite">Finite</a> (<span class="tok-variable">a</span>, <span class="tok-variable">b</span>, <span class="tok-variable">c</span>)</code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/finite/#instances">data/finite</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/finite/#c-Finite" title="data/finite.Finite">Finite</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/finite/#instances">data/finite</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/finite/#c-Finite" title="data/finite.Finite">Finite</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/sql/kernel/#instances">data/sql/kernel</a></span></li></ul></details>
</div>
</article>

# Values

<article class="doc-entry" id="v-cross">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cross</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">b</span></code><span class="doc-sig-links"><a href="#v-cross" title="Permalink">#</a><a href="/packages/stdlib/data/finite/source/#L28" title="View source at line 28">Source</a></span></div>
<div class="doc-body">

Every function applied to every value: `cross [Some] [1, 2]` is `[Some 1, Some 2]`, and
`cross (map (\x y -> (x, y)) xs) ys` is every pair.

</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Finite_Bool"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/finite/#c-Finite" title="data/finite.Finite">Finite</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code> <span class="doc-inst-meta">Implicit · <code>data/finite.Finite_Bool</code></span></li>
<li id="i-Finite_Option"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/finite/#c-Finite" title="data/finite.Finite">Finite</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span>)</code> <span class="doc-inst-meta">Implicit · <code>data/finite.Finite_Option</code></span></li>
<li id="i-Finite_Pair"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/finite/#c-Finite" title="data/finite.Finite">Finite</a> (<span class="tok-variable">a</span>, <span class="tok-variable">b</span>)</code> <span class="doc-inst-meta">Implicit · <code>data/finite.Finite_Pair</code></span></li>
<li id="i-Finite_Result"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/finite/#c-Finite" title="data/finite.Finite">Finite</a> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <span class="tok-variable">e</span>) <span class="tok-variable">a</span>)</code> <span class="doc-inst-meta">Implicit · <code>data/finite.Finite_Result</code></span></li>
<li id="i-Finite_Triple"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/finite/#c-Finite" title="data/finite.Finite">Finite</a> (<span class="tok-variable">a</span>, <span class="tok-variable">b</span>, <span class="tok-variable">c</span>)</code> <span class="doc-inst-meta">Implicit · <code>data/finite.Finite_Triple</code></span></li>
<li id="i-Finite_Unit"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/finite/#c-Finite" title="data/finite.Finite">Finite</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code> <span class="doc-inst-meta">Implicit · <code>data/finite.Finite_Unit</code></span></li>
</ul>
