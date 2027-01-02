# meta/attr

Zero-keyword typed attributes as sealed `Table Closed (Attached a)` values with target validation (`AttrTarget`) and optional record defaults (`attr-defaults`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import meta/attr</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/meta/attr/source/">View source</a><a href="/packages/search/?q=%2Bmeta/attr">Search module</a><a href="/reference-sources/meta/attr.cinch" download="attr.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/array](../data/array.md), [data/bool](../data/bool.md), [data/core](../data/core.md), [data/reflect](../data/reflect.md), [data/table](../data/table.md), [prim/rel](../prim/rel.md), [relation/eq](../relation/eq.md).

<details class="doc-notes"><summary>Module notes</summary>

Meta.Attr: zero-keyword typed attributes as `Table Closed (Attached a)` values.

Declaring an attribute requires no bespoke `meta attr` grammar and no global
`attr/*` pseudo-module: a module simply exports a top-level `Table Closed (Attached a)`
binding defined via `attr` or `attr-defaults`:

  db-query: Table Closed (Attached Unit)
  db-query = meta/attr/attr [OnFunction]

  route: Table Closed (Attached (Method, String))
  route = meta/attr/attr [OnFunction]

  json: Table Closed (Attached Options)
  json = meta/attr/attr-defaults defaults [OnType]

At `#[...]` / `#![...]` sites, the attribute resolves through ordinary Cinch
module imports, validates its `AttrTarget`, typechecks its payload as a pure
Cinch value (desugaring `(field = val, ...)` to `{ ..defaults, field = val, ... }`
for `attr-defaults`), and populates the sealed `Table Closed (Attached a)` table.

</details>

<details class="doc-synopsis" open><summary>Synopsis (4 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Attached">Attached</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Attached</strong> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#t-AttrTarget">AttrTarget</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AttrTarget</strong></code></li><li><a class="syn-name" href="#v-attr">attr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attr</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/attr/#t-AttrTarget" title="meta/attr.AttrTarget">AttrTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Closed" title="prim/rel.Closed">Closed</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/attr/#t-Attached" title="meta/attr.Attached">Attached</a> <span class="tok-variable">a</span>)</code></li><li><a class="syn-name" href="#v-attr-defaults">attr-defaults</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attr-defaults</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/attr/#t-AttrTarget" title="meta/attr.AttrTarget">AttrTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Closed" title="prim/rel.Closed">Closed</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/attr/#t-Attached" title="meta/attr.Attached">Attached</a> <span class="tok-variable">a</span>)</code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Attached">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Attached</strong> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#t-Attached" title="Permalink">#</a><a href="/packages/stdlib/meta/attr/source/#L58" title="View source at line 58">Source</a></span></div>
<div class="doc-body">

One validated attachment of a typed attribute on a module, declaration,
record field, or constructor.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Attached"><code><strong class="tok-constructor">Attached</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/symbol/" title="Symbol">Symbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/reflect/#t-ModulePath" title="data/reflect.ModulePath">ModulePath</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/reflect/#t-Span" title="data/reflect.Span">Span</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/attr/#t-Attached" title="meta/attr.Attached">Attached</a> <span class="tok-variable">a</span></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">target</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/symbol/" title="Symbol">Symbol</a></code></li><li><code><span class="tok-variable">module</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/reflect/#t-ModulePath" title="data/reflect.ModulePath">ModulePath</a></code></li><li><code><span class="tok-variable">span</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/reflect/#t-Span" title="data/reflect.Span">Span</a></code></li><li><code><span class="tok-variable">member</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><code><span class="tok-variable">value</span>: <span class="tok-variable">a</span></code></li></ul></div>
<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/attr/#t-Attached" title="meta/attr.Attached">Attached</a> <span class="tok-variable">a</span>)</code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/meta/attr/#instances">meta/attr</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-AttrTarget">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AttrTarget</strong></code><span class="doc-sig-links"><a href="#t-AttrTarget" title="Permalink">#</a><a href="/packages/stdlib/meta/attr/source/#L35" title="View source at line 35">Source</a></span></div>
<div class="doc-body">

Declaration kinds a typed attribute may annotate.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-OnFunction"><code><strong class="tok-constructor">OnFunction</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/attr/#t-AttrTarget" title="meta/attr.AttrTarget">AttrTarget</a></code></li><li id="k-OnType"><code><strong class="tok-constructor">OnType</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/attr/#t-AttrTarget" title="meta/attr.AttrTarget">AttrTarget</a></code></li><li id="k-OnField"><code><strong class="tok-constructor">OnField</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/attr/#t-AttrTarget" title="meta/attr.AttrTarget">AttrTarget</a></code></li><li id="k-OnConstructor"><code><strong class="tok-constructor">OnConstructor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/attr/#t-AttrTarget" title="meta/attr.AttrTarget">AttrTarget</a></code></li><li id="k-OnModule"><code><strong class="tok-constructor">OnModule</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/attr/#t-AttrTarget" title="meta/attr.AttrTarget">AttrTarget</a></code></li><li id="k-OnInstance"><code><strong class="tok-constructor">OnInstance</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/attr/#t-AttrTarget" title="meta/attr.AttrTarget">AttrTarget</a></code></li></ul></div>
<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/attr/#t-AttrTarget" title="meta/attr.AttrTarget">AttrTarget</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/meta/attr/#instances">meta/attr</a></span></li></ul></details>
</div>
</article>

# Values

<article class="doc-entry" id="v-attr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attr</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/attr/#t-AttrTarget" title="meta/attr.AttrTarget">AttrTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Closed" title="prim/rel.Closed">Closed</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/attr/#t-Attached" title="meta/attr.Attached">Attached</a> <span class="tok-variable">a</span>)</code><span class="doc-sig-links"><a href="#v-attr" title="Permalink">#</a><a href="/packages/stdlib/meta/attr/source/#L81" title="View source at line 81">Source</a></span></div>
<div class="doc-body">

Declare a typed attribute accepting values of type `a` on `targets`.
Populated by the compiler from checked `#[...]` / `#![...]` annotations;
`Closed` prevents external `meta insert` forgery.

</div>
</article>

<article class="doc-entry" id="v-attr-defaults">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attr-defaults</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/attr/#t-AttrTarget" title="meta/attr.AttrTarget">AttrTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Table" title="prim/rel.Table">Table</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/table/#t-Closed" title="prim/rel.Closed">Closed</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/attr/#t-Attached" title="meta/attr.Attached">Attached</a> <span class="tok-variable">a</span>)</code><span class="doc-sig-links"><a href="#v-attr-defaults" title="Permalink">#</a><a href="/packages/stdlib/meta/attr/source/#L86" title="View source at line 86">Source</a></span></div>
<div class="doc-body">

Declare a record-valued attribute with `defaults`, allowing `#[name(field = val, ...)]`
to desugar directly to `{ ..defaults, field = val, ... }`.

</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Eq_Attached"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/attr/#t-Attached" title="meta/attr.Attached">Attached</a> <span class="tok-variable">a</span>)</code> <span class="doc-inst-meta">Implicit · <code>meta/attr.Eq_Attached</code></span></li>
<li id="i-Eq_AttrTarget"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/attr/#t-AttrTarget" title="meta/attr.AttrTarget">AttrTarget</a></code> <span class="doc-inst-meta">Implicit · <code>meta/attr.Eq_AttrTarget</code></span></li>
</ul>
