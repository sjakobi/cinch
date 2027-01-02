# text/json/dynamic

Owned dynamic JSON trees, separate encoding and decoding descriptors, typed payloads and bounded construction.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/json/dynamic</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/json/dynamic/source/">View source</a><a href="/packages/search/?q=%2Btext/json/dynamic">Search module</a><a href="/reference-sources/text/json/dynamic.cinch" download="dynamic.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/bytes/utf8](../../data/bytes/utf8.md), [data/char](../../data/char.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [text/json/codec](codec.md), [text/json/value](value.md).

<details class="doc-synopsis"><summary>Synopsis (24 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Any">Any</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Any</strong></code></li><li><a class="syn-name" href="#v-any-array">any-array</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-array</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code></li><li><a class="syn-name" href="#v-any-array-values">any-array-values</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-array-values</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a>)</code></li><li><a class="syn-name" href="#v-any-as-bool">any-as-bool</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-as-bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-any-as-bytes">any-as-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-as-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-any-as-float64">any-as-float64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-as-float64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code></li><li><a class="syn-name" href="#v-any-as-number">any-as-number</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-as-number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a></code></li><li><a class="syn-name" href="#v-any-as-string">any-as-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-as-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-any-bool">any-bool</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code></li><li><a class="syn-name" href="#v-any-bytes">any-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code></li><li><a class="syn-name" href="#v-any-container-is-null">any-container-is-null</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-container-is-null</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-any-float64">any-float64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-float64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code></li><li><a class="syn-name" href="#v-any-is-null">any-is-null</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-is-null</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-any-kind">any-kind</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Kind" title="text/json/value.Kind">Kind</a></code></li><li><a class="syn-name" href="#v-any-null">any-null</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-null</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code></li><li><a class="syn-name" href="#v-any-null-array">any-null-array</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-null-array</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code></li><li><a class="syn-name" href="#v-any-null-object">any-null-object</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-null-object</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code></li><li><a class="syn-name" href="#v-any-number">any-number</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code></li><li><a class="syn-name" href="#v-any-object">any-object</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-object</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code></li><li><a class="syn-name" href="#v-any-object-members">any-object-members</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-object-members</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a>))</code></li><li><a class="syn-name" href="#v-any-string">any-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code></li><li><a class="syn-name" href="#v-any-typed">any-typed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-typed</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code></li><li><a class="syn-name" href="#v-any-typed-label">any-typed-label</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-typed-label</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-json-any-type">json-any-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">json-any-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Any">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Any</strong></code><span class="doc-sig-links"><a href="#t-Any" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L46" title="View source at line 46">Source</a></span></div>
<div class="doc-body">

Opaque dynamic payloads with direct recursive container spines.

</div>
</article>

# Values

<article class="doc-entry" id="v-any-array">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-array</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code><span class="doc-sig-links"><a href="#v-any-array" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L124" title="View source at line 124">Source</a></span></div>
<div class="doc-body">

Construct a present array in application order, retaining immutable child owners.

</div>
</article>

<article class="doc-entry" id="v-any-array-values">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-array-values</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a>)</code><span class="doc-sig-links"><a href="#v-any-array-values" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L196" title="View source at line 196">Source</a></span></div>
<div class="doc-body">

Inspect array items; a typed null array is represented by a present empty item list.

</div>
</article>

<article class="doc-entry" id="v-any-as-bool">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-as-bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-any-as-bool" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L172" title="View source at line 172">Source</a></span></div>
<div class="doc-body">

Inspect a present boolean, including false.

</div>
</article>

<article class="doc-entry" id="v-any-as-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-as-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-any-as-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L184" title="View source at line 184">Source</a></span></div>
<div class="doc-body">

Inspect independently copied exact application string bytes.

</div>
</article>

<article class="doc-entry" id="v-any-as-float64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-as-float64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code><span class="doc-sig-links"><a href="#v-any-as-float64" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L176" title="View source at line 176">Source</a></span></div>
<div class="doc-body">

Inspect a floating payload without coercing an exact-number payload.

</div>
</article>

<article class="doc-entry" id="v-any-as-number">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-as-number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a></code><span class="doc-sig-links"><a href="#v-any-as-number" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L180" title="View source at line 180">Source</a></span></div>
<div class="doc-body">

Inspect an exact-number payload without formatting floating values.

</div>
</article>

<article class="doc-entry" id="v-any-as-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-as-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-any-as-string" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L188" title="View source at line 188">Source</a></span></div>
<div class="doc-body">

Project application string bytes to scalars, replacing each malformed byte with U+FFFD.

</div>
</article>

<article class="doc-entry" id="v-any-bool">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code><span class="doc-sig-links"><a href="#v-any-bool" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L81" title="View source at line 81">Source</a></span></div>
<div class="doc-body">

Construct a present boolean application value.

</div>
</article>

<article class="doc-entry" id="v-any-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code><span class="doc-sig-links"><a href="#v-any-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L97" title="View source at line 97">Source</a></span></div>
<div class="doc-body">

Snapshot arbitrary application string bytes, preserving malformed sequences until encoding.

</div>
</article>

<article class="doc-entry" id="v-any-container-is-null">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-container-is-null</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-any-container-is-null" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L168" title="View source at line 168">Source</a></span></div>
<div class="doc-body">

Distinguish a present typed null collection from a present empty collection.

</div>
</article>

<article class="doc-entry" id="v-any-float64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-float64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code><span class="doc-sig-links"><a href="#v-any-float64" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L85" title="View source at line 85">Source</a></span></div>
<div class="doc-body">

Construct a binary64 payload; encoding reports nonfinite values explicitly.

</div>
</article>

<article class="doc-entry" id="v-any-is-null">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-is-null</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-any-is-null" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L164" title="View source at line 164">Source</a></span></div>
<div class="doc-body">

Only an absent dynamic payload is zero or empty for application-field omission.

</div>
</article>

<article class="doc-entry" id="v-any-kind">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Kind" title="text/json/value.Kind">Kind</a></code><span class="doc-sig-links"><a href="#v-any-kind" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L148" title="View source at line 148">Source</a></span></div>
<div class="doc-body">

Inspect known representation categories; an opaque typed callback has the unspecified category until encoded.

</div>
</article>

<article class="doc-entry" id="v-any-null">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-null</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code><span class="doc-sig-links"><a href="#v-any-null" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L77" title="View source at line 77">Source</a></span></div>
<div class="doc-body">

Construct the absent dynamic application value.

</div>
</article>

<article class="doc-entry" id="v-any-null-array">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-null-array</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code><span class="doc-sig-links"><a href="#v-any-null-array" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L101" title="View source at line 101">Source</a></span></div>
<div class="doc-body">

A typed null array remains a present dynamic payload and marshals as null.

</div>
</article>

<article class="doc-entry" id="v-any-null-object">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-null-object</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code><span class="doc-sig-links"><a href="#v-any-null-object" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L105" title="View source at line 105">Source</a></span></div>
<div class="doc-body">

A typed null object remains a present dynamic payload and marshals as null.

</div>
</article>

<article class="doc-entry" id="v-any-number">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code><span class="doc-sig-links"><a href="#v-any-number" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L89" title="View source at line 89">Source</a></span></div>
<div class="doc-body">

Construct an exact-number payload without silently converting it to binary64.

</div>
</article>

<article class="doc-entry" id="v-any-object">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-object</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code><span class="doc-sig-links"><a href="#v-any-object" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L144" title="View source at line 144">Source</a></span></div>
<div class="doc-body">

Construct an object with exact byte keys in lexical order; later equal keys replace earlier values.

</div>
</article>

<article class="doc-entry" id="v-any-object-members">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-object-members</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a>))</code><span class="doc-sig-links"><a href="#v-any-object-members" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L208" title="View source at line 208">Source</a></span></div>
<div class="doc-body">

Inspect exact application object names in raw-byte order, each returned name independently owned.

</div>
</article>

<article class="doc-entry" id="v-any-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code><span class="doc-sig-links"><a href="#v-any-string" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L93" title="View source at line 93">Source</a></span></div>
<div class="doc-body">

Construct a present scalar string with independently owned UTF-8 bytes.

</div>
</article>

<article class="doc-entry" id="v-any-typed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-typed</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code><span class="doc-sig-links"><a href="#v-any-typed" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L112" title="View source at line 112">Source</a></span></div>
<div class="doc-body">

Retain an application value and its descriptor for use inside mixed dynamic containers.
Encoding invokes the descriptor with the current options. A typed payload is
present for omission, including a typed value whose descriptor emits null.
Mutable application data follows the supplied descriptor's aliasing contract.

</div>
</article>

<article class="doc-entry" id="v-any-typed-label">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-typed-label</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-any-typed-label" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L116" title="View source at line 116">Source</a></span></div>
<div class="doc-body">

Inspect an opaque typed payload's label without fabricating a decoded representation.

</div>
</article>

<article class="doc-entry" id="v-json-any-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">json-any-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code><span class="doc-sig-links"><a href="#v-json-any-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/dynamic/source/#L402" title="View source at line 402">Source</a></span></div>
<div class="doc-body">

Dynamic descriptor: absent-only omission, exact-number selection and iterative owned traversal.

</div>
</article>
