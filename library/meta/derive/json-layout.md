# meta/derive/json-layout

How the ToJSON and FromJSON derivers lay out constructors under the `#[json(...)]` options.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import meta/derive/json-layout</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/meta/derive/json-layout/source/">View source</a><a href="/packages/search/?q=%2Bmeta/derive/json-layout">Search module</a><a href="/reference-sources/meta/derive/json-layout.cinch" download="json-layout.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/list](../../data/list.md), [data/reflect](../../data/reflect.md), [data/string](../../data/string.md), [meta/attr/json](../attr/json.md), [meta/derive](../derive.md), [relation/eq](../../relation/eq.md).

<details class="doc-notes"><summary>Module notes</summary>

Meta.Derive.JsonLayout: how the `ToJSON` and `FromJSON` derivers lay a
type's constructors out under its `#[json(...)]` options
(meta/attr/json).

</details>

<details class="doc-synopsis" open><summary>Synopsis (3 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Layout">Layout</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Layout</strong></code></li><li><a class="syn-name" href="#v-is-optional">is-optional</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-optional</strong>: <span class="tok-constructor">MetaFields</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-layout">layout</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">layout</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/attr/json/#t-Options" title="meta/attr/json.Options">Options</a> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">MetaTypes</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-constructor">MetaCtors</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/derive/json-layout/#t-Layout" title="meta/derive/json-layout.Layout">Layout</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Layout">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Layout</strong></code><span class="doc-sig-links"><a href="#t-Layout" title="Permalink">#</a><a href="/packages/stdlib/meta/derive/json-layout/source/#L23" title="View source at line 23">Source</a></span></div>
<div class="doc-body">

How a derived instance encodes each constructor of a type: as its one
field (a `#[repr(transparent)]` wrapper, or a one-field record under
`unwrap_unary_records`), as its tag string (constructors without
fields, under `all_nullary_to_string_tag`), tagged as `sum` says
(several constructors, or one under `tag_single_constructors`), or as
its fields alone.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Unwrapped"><code><strong class="tok-constructor">Unwrapped</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/derive/json-layout/#t-Layout" title="meta/derive/json-layout.Layout">Layout</a></code></li><li id="k-StringTags"><code><strong class="tok-constructor">StringTags</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/derive/json-layout/#t-Layout" title="meta/derive/json-layout.Layout">Layout</a></code></li><li id="k-Tagged"><code><strong class="tok-constructor">Tagged</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/derive/json-layout/#t-Layout" title="meta/derive/json-layout.Layout">Layout</a></code></li><li id="k-Plain"><code><strong class="tok-constructor">Plain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/derive/json-layout/#t-Layout" title="meta/derive/json-layout.Layout">Layout</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-is-optional">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-optional</strong>: <span class="tok-constructor">MetaFields</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-optional" title="Permalink">#</a><a href="/packages/stdlib/meta/derive/json-layout/source/#L54" title="View source at line 54">Source</a></span></div>
<div class="doc-body">

Whether a field's type is an `Option`, which `omit_nothing` and
`allow_omitted_fields` treat as one that may be missing.

</div>
</article>

<article class="doc-entry" id="v-layout">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">layout</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/attr/json/#t-Options" title="meta/attr/json.Options">Options</a> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">MetaTypes</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-constructor">MetaCtors</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/derive/json-layout/#t-Layout" title="meta/derive/json-layout.Layout">Layout</a></code><span class="doc-sig-links"><a href="#v-layout" title="Permalink">#</a><a href="/packages/stdlib/meta/derive/json-layout/source/#L29" title="View source at line 29">Source</a></span></div>
</article>
