# text/url/resolve

URL reference resolution, lexical path joining and copied persistent URL updates.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/url/resolve</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/url/resolve/source/">View source</a><a href="/packages/search/?q=%2Btext/url/resolve">Search module</a><a href="/reference-sources/text/url/resolve.cinch" download="resolve.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/list](../../data/list.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [text/url/error](error.md), [text/url/model](model.md), [text/url/parser](parser.md), [text/url/scan](scan.md), [text/url/userinfo](userinfo.md).

<details class="doc-synopsis" open><summary>Synopsis (5 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#v-join">join</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">join</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-join-path">join-path</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">join-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-join-path-checked">join-path-checked</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">join-path-checked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-parse-reference">parse-reference</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-reference</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-resolve-reference">resolve-reference</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">resolve-reference</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li></ul>
</details>

# Values

<article class="doc-entry" id="v-join">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">join</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-join" title="Permalink">#</a><a href="/packages/stdlib/text/url/resolve/source/#L139" title="View source at line 139">Source</a></span></div>
<div class="doc-body">

Parse a base and join escaped elements, wrapping join failures with the original base bytes.

</div>
</article>

<article class="doc-entry" id="v-join-path">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">join-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-join-path" title="Permalink">#</a><a href="/packages/stdlib/text/url/resolve/source/#L135" title="View source at line 135">Source</a></span></div>
<div class="doc-body">

Join escaped paths; malformed percent escapes retain the original immutable URL value.

</div>
</article>

<article class="doc-entry" id="v-join-path-checked">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">join-path-checked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-join-path-checked" title="Permalink">#</a><a href="/packages/stdlib/text/url/resolve/source/#L123" title="View source at line 123">Source</a></span></div>
<div class="doc-body">

Join escaped path elements with lexical separator/dot cleaning and report malformed escapes.
Traversal above the root is clamped; the base path's absolute/relative form is preserved.

</div>
</article>

<article class="doc-entry" id="v-parse-reference">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-reference</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a>) <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-parse-reference" title="Permalink">#</a><a href="/packages/stdlib/text/url/resolve/source/#L108" title="View source at line 108">Source</a></span></div>
<div class="doc-body">

Parse and resolve reference bytes, retaining a typed parse failure and its exact input.

</div>
</article>

<article class="doc-entry" id="v-resolve-reference">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">resolve-reference</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-resolve-reference" title="Permalink">#</a><a href="/packages/stdlib/text/url/resolve/source/#L88" title="View source at line 88">Source</a></span></div>
<div class="doc-body">

Resolve an already parsed reference against a base with independent immutable result ownership.

</div>
</article>
