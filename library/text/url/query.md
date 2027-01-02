# text/url/query

Persistent byte-preserving query multimaps with deterministic encoding, checked parsing and copied observations.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/url/query</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/url/query/source/">View source</a><a href="/packages/search/?q=%2Btext/url/query">Search module</a><a href="/reference-sources/text/url/query.cinch" download="query.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [text/url/codec](codec.md), [text/url/error](error.md), [text/url/scan](scan.md).

<details class="doc-synopsis" open><summary>Synopsis (16 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Values">Values</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Values</strong></code></li><li><a class="syn-name" href="#v-parse-query">parse-query</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-query</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>)</code></li><li><a class="syn-name" href="#v-parse-query-limit">parse-query-limit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-query-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>)</code></li><li><a class="syn-name" href="#v-values-add">values-add</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code></li><li><a class="syn-name" href="#v-values-clone">values-clone</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-clone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code></li><li><a class="syn-name" href="#v-values-delete">values-delete</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-delete</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code></li><li><a class="syn-name" href="#v-values-empty">values-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code></li><li><a class="syn-name" href="#v-values-encode">values-encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-values-from-pairs">values-from-pairs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-from-pairs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code></li><li><a class="syn-name" href="#v-values-get">values-get</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-values-get-all">values-get-all</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-get-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-values-has">values-has</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-has</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-values-pairs">values-pairs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-pairs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-values-set">values-set</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code></li><li><a class="syn-name" href="#v-values-set-all">values-set-all</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-set-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code></li><li><a class="syn-name" href="#v-values-size">values-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Values">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Values</strong></code><span class="doc-sig-links"><a href="#t-Values" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L43" title="View source at line 43">Source</a></span></div>
<div class="doc-body">

An immutable query multimap with present-but-empty lists represented explicitly.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Values"><code><strong class="tok-constructor">Values</strong>: <span class="tok-constructor">Tree</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code><div class="doc-child-prose">Private root; sharing it is safe because no external mutable alias escapes.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-parse-query">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-query</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>)</code><span class="doc-sig-links"><a href="#v-parse-query" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L260" title="View source at line 260">Source</a></span></div>
<div class="doc-body">

Parse a query with a maximum of ten thousand raw ampersand-separated fields.

</div>
</article>

<article class="doc-entry" id="v-parse-query-limit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-query-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>)</code><span class="doc-sig-links"><a href="#v-parse-query-limit" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L253" title="View source at line 253">Source</a></span></div>
<div class="doc-body">

Parse query bytes with an inclusive field limit; zero disables the bound.
Valid fields survive malformed escapes and raw-semicolon fields. Excess raw
fields reject the complete query before decoding; offsets address original bytes.

</div>
</article>

<article class="doc-entry" id="v-values-add">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code><span class="doc-sig-links"><a href="#v-values-add" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L141" title="View source at line 141">Source</a></span></div>
<div class="doc-body">

Append a copied value to a key and return a new multimap version.

</div>
</article>

<article class="doc-entry" id="v-values-clone">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-clone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code><span class="doc-sig-links"><a href="#v-values-clone" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L137" title="View source at line 137">Source</a></span></div>
<div class="doc-body">

Retain an independent immutable version with no externally mutable aliases.

</div>
</article>

<article class="doc-entry" id="v-values-delete">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-delete</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code><span class="doc-sig-links"><a href="#v-values-delete" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L157" title="View source at line 157">Source</a></span></div>
<div class="doc-body">

Remove a key and all its values while retaining earlier versions unchanged.

</div>
</article>

<article class="doc-entry" id="v-values-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code><span class="doc-sig-links"><a href="#v-values-empty" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L129" title="View source at line 129">Source</a></span></div>
<div class="doc-body">

Construct an empty immutable query multimap.

</div>
</article>

<article class="doc-entry" id="v-values-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-values-encode" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L217" title="View source at line 217">Source</a></span></div>
<div class="doc-body">

Render sorted keys and insertion-ordered values as ASCII query bytes, omitting empty lists.

</div>
</article>

<article class="doc-entry" id="v-values-from-pairs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-from-pairs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code><span class="doc-sig-links"><a href="#v-values-from-pairs" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L191" title="View source at line 191">Source</a></span></div>
<div class="doc-body">

Snapshot pairs in order, replacing earlier lists when a key is repeated.

</div>
</article>

<article class="doc-entry" id="v-values-get">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-values-get" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L165" title="View source at line 165">Source</a></span></div>
<div class="doc-body">

Return a fresh first value, or fresh empty bytes for absent or empty-list keys.

</div>
</article>

<article class="doc-entry" id="v-values-get-all">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-get-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-values-get-all" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L172" title="View source at line 172">Source</a></span></div>
<div class="doc-body">

Return fresh value buffers in insertion order; absent and empty-list keys return an empty list.

</div>
</article>

<article class="doc-entry" id="v-values-has">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-has</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-values-has" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L161" title="View source at line 161">Source</a></span></div>
<div class="doc-body">

Test key presence independently of whether its value list is empty.

</div>
</article>

<article class="doc-entry" id="v-values-pairs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-pairs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-values-pairs" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L187" title="View source at line 187">Source</a></span></div>
<div class="doc-body">

Return keys in raw-byte order and copied value lists in insertion order.

</div>
</article>

<article class="doc-entry" id="v-values-set">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code><span class="doc-sig-links"><a href="#v-values-set" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L147" title="View source at line 147">Source</a></span></div>
<div class="doc-body">

Replace a key's values with one copied value.

</div>
</article>

<article class="doc-entry" id="v-values-set-all">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-set-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code><span class="doc-sig-links"><a href="#v-values-set-all" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L153" title="View source at line 153">Source</a></span></div>
<div class="doc-body">

Replace a key with a copied list; an empty list keeps the key present but emits no encoded pair.

</div>
</article>

<article class="doc-entry" id="v-values-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-values-size" title="Permalink">#</a><a href="/packages/stdlib/text/url/query/source/#L133" title="View source at line 133">Source</a></span></div>
<div class="doc-body">

Count distinct keys, including keys with an empty value list.

</div>
</article>
