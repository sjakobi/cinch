# text/url/model

Immutable URL components, raw encoding hints, rendering and independent copied observations.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/url/model</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/url/model/source/">View source</a><a href="/packages/search/?q=%2Btext/url/model">Search module</a><a href="/reference-sources/text/url/model.cinch" download="model.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/list](../../data/list.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [text/url/codec](codec.md), [text/url/error](error.md), [text/url/query](query.md), [text/url/scan](scan.md), [text/url/userinfo](userinfo.md).

<details class="doc-synopsis"><summary>Synopsis (31 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Components">Components</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Components</strong></code></li><li><a class="syn-name" href="#t-Url">Url</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Url</strong></code></li><li><a class="syn-name" href="#v-append-binary">append-binary</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-binary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-clone">clone</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">clone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-components">components</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Components" title="text/url/model.Components">Components</a></code></li><li><a class="syn-name" href="#v-empty">empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-escaped-fragment">escaped-fragment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">escaped-fragment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-escaped-path">escaped-path</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">escaped-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-force-query">force-query</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">force-query</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-fragment">fragment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fragment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-from-components">from-components</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Components" title="text/url/model.Components">Components</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-host">host</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">host</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-hostname">hostname</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hostname</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-is-absolute">is-absolute</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-absolute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-marshal-binary">marshal-binary</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">marshal-binary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-omit-host">omit-host</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">omit-host</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-path">path</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-port">port</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">port</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-query">query</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">query</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code></li><li><a class="syn-name" href="#v-raw-fragment">raw-fragment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-fragment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-raw-path">raw-path</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-raw-query">raw-query</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-query</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-redacted">redacted</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redacted</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-request-uri">request-uri</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">request-uri</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-scheme">scheme</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scheme</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-to-bytes">to-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-to-text">to-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-url-opaque">url-opaque</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">url-opaque</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-userinfo">userinfo</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">userinfo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a></code></li><li><a class="syn-name" href="#v-with-fragment">with-fragment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-fragment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li><li><a class="syn-name" href="#v-with-path">with-path</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Components">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Components</strong></code><span class="doc-sig-links"><a href="#t-Components" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L34" title="View source at line 34">Source</a></span></div>
<div class="doc-body">

Explicit URL fields: scheme, opaque, user, host, path, fragment, raw query,
raw path hint, raw fragment hint, forced query delimiter and omitted host.
Byte fields may contain arbitrary bytes; constructing a URL snapshots them.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Parts"><code><strong class="tok-constructor">Parts</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Components" title="text/url/model.Components">Components</a></code><div class="doc-child-prose">A complete field bundle, including explicit user/password and delimiter presence.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Url">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Url</strong></code><span class="doc-sig-links"><a href="#t-Url" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L39" title="View source at line 39">Source</a></span></div>
<div class="doc-body">

An immutable URL whose component byte buffers have no external mutable aliases.

</div>
</article>

# Values

<article class="doc-entry" id="v-append-binary">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-binary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-binary" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L237" title="View source at line 237">Source</a></span></div>
<div class="doc-body">

Append serialized URL bytes to a copied prefix without mutating either input.

</div>
</article>

<article class="doc-entry" id="v-clone">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">clone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-clone" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L59" title="View source at line 59">Source</a></span></div>
<div class="doc-body">

Retain an independent immutable URL version without copying private buffers.

</div>
</article>

<article class="doc-entry" id="v-components">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Components" title="text/url/model.Components">Components</a></code><span class="doc-sig-links"><a href="#v-components" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L49" title="View source at line 49">Source</a></span></div>
<div class="doc-body">

Return a fresh editable component snapshot without exposing the private owners.

</div>
</article>

<article class="doc-entry" id="v-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-empty" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L55" title="View source at line 55">Source</a></span></div>
<div class="doc-body">

Construct the empty relative reference.

</div>
</article>

<article class="doc-entry" id="v-escaped-fragment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">escaped-fragment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-escaped-fragment" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L116" title="View source at line 116">Source</a></span></div>
<div class="doc-body">

Choose a valid raw fragment spelling only when it decodes to the stored fragment.

</div>
</article>

<article class="doc-entry" id="v-escaped-path">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">escaped-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-escaped-path" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L107" title="View source at line 107">Source</a></span></div>
<div class="doc-body">

Choose a valid raw path spelling only when it decodes to the stored path.

</div>
</article>

<article class="doc-entry" id="v-force-query">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">force-query</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-force-query" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L99" title="View source at line 99">Source</a></span></div>
<div class="doc-body">

Observe force query without exposing mutable storage.

</div>
</article>

<article class="doc-entry" id="v-fragment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fragment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-fragment" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L83" title="View source at line 83">Source</a></span></div>
<div class="doc-body">

Observe fragment as a fresh byte buffer.

</div>
</article>

<article class="doc-entry" id="v-from-components">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Components" title="text/url/model.Components">Components</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-from-components" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L44" title="View source at line 44">Source</a></span></div>
<div class="doc-body">

Snapshot every externally mutable byte field in a component bundle.

</div>
</article>

<article class="doc-entry" id="v-host">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">host</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-host" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L75" title="View source at line 75">Source</a></span></div>
<div class="doc-body">

Observe host as a fresh byte buffer.

</div>
</article>

<article class="doc-entry" id="v-hostname">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hostname</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-hostname" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L203" title="View source at line 203">Source</a></span></div>
<div class="doc-body">

Return host bytes without a valid optional port and without enclosing IP brackets.

</div>
</article>

<article class="doc-entry" id="v-is-absolute">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-absolute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-absolute" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L188" title="View source at line 188">Source</a></span></div>
<div class="doc-body">

A URL is absolute precisely when its scheme is nonempty.

</div>
</article>

<article class="doc-entry" id="v-marshal-binary">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">marshal-binary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-marshal-binary" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L233" title="View source at line 233">Source</a></span></div>
<div class="doc-body">

Serialize a URL to its fresh byte representation.

</div>
</article>

<article class="doc-entry" id="v-omit-host">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">omit-host</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-omit-host" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L103" title="View source at line 103">Source</a></span></div>
<div class="doc-body">

Observe omit host without exposing mutable storage.

</div>
</article>

<article class="doc-entry" id="v-path">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-path" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L79" title="View source at line 79">Source</a></span></div>
<div class="doc-body">

Observe path as a fresh byte buffer.

</div>
</article>

<article class="doc-entry" id="v-port">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">port</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-port" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L210" title="View source at line 210">Source</a></span></div>
<div class="doc-body">

Return lexical decimal port bytes, including an empty result for an absent or empty port.

</div>
</article>

<article class="doc-entry" id="v-query">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">query</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/query/#t-Values" title="text/url/query.Values">Values</a></code><span class="doc-sig-links"><a href="#v-query" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L214" title="View source at line 214">Source</a></span></div>
<div class="doc-body">

Parse raw query fields with the default bound, discarding malformed pairs and their diagnostics.

</div>
</article>

<article class="doc-entry" id="v-raw-fragment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-fragment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-raw-fragment" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L95" title="View source at line 95">Source</a></span></div>
<div class="doc-body">

Observe raw fragment as a fresh byte buffer.

</div>
</article>

<article class="doc-entry" id="v-raw-path">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-raw-path" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L91" title="View source at line 91">Source</a></span></div>
<div class="doc-body">

Observe raw path as a fresh byte buffer.

</div>
</article>

<article class="doc-entry" id="v-raw-query">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-query</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-raw-query" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L87" title="View source at line 87">Source</a></span></div>
<div class="doc-body">

Observe raw query as a fresh byte buffer.

</div>
</article>

<article class="doc-entry" id="v-redacted">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redacted</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-redacted" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L218" title="View source at line 218">Source</a></span></div>
<div class="doc-body">

Return fresh URL bytes with a present password replaced by five lowercase x bytes.

</div>
</article>

<article class="doc-entry" id="v-request-uri">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">request-uri</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-request-uri" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L225" title="View source at line 225">Source</a></span></div>
<div class="doc-body">

Render a request target, excluding fragment and using slash for an empty hierarchical path.

</div>
</article>

<article class="doc-entry" id="v-scheme">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scheme</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-scheme" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L63" title="View source at line 63">Source</a></span></div>
<div class="doc-body">

Observe scheme as a fresh byte buffer.

</div>
</article>

<article class="doc-entry" id="v-to-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-to-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L169" title="View source at line 169">Source</a></span></div>
<div class="doc-body">

Reassemble fresh URL bytes, preserving raw query and opaque bytes exactly.

</div>
</article>

<article class="doc-entry" id="v-to-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-to-text" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L184" title="View source at line 184">Source</a></span></div>
<div class="doc-body">

Decode rendered bytes as UTF-8 only when every preserved byte is valid text.

</div>
</article>

<article class="doc-entry" id="v-url-opaque">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">url-opaque</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-url-opaque" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L67" title="View source at line 67">Source</a></span></div>
<div class="doc-body">

Observe opaque as a fresh byte buffer.

</div>
</article>

<article class="doc-entry" id="v-userinfo">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">userinfo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a></code><span class="doc-sig-links"><a href="#v-userinfo" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L71" title="View source at line 71">Source</a></span></div>
<div class="doc-body">

Observe user without exposing mutable storage.

</div>
</article>

<article class="doc-entry" id="v-with-fragment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-fragment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-with-fragment" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L133" title="View source at line 133">Source</a></span></div>
<div class="doc-body">

Set an escaped fragment, preserving a noncanonical raw hint and decoded bytes.

</div>
</article>

<article class="doc-entry" id="v-with-path">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a></code><span class="doc-sig-links"><a href="#v-with-path" title="Permalink">#</a><a href="/packages/stdlib/text/url/model/source/#L125" title="View source at line 125">Source</a></span></div>
<div class="doc-body">

Set an escaped path on a copied field snapshot, preserving a noncanonical raw hint.

</div>
</article>
