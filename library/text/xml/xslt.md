# text/xml/xslt

Wireform's XSLT subset over XML value trees.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/xml/xslt</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/xml/xslt/source/">View source</a><a href="/packages/search/?q=%2Btext/xml/xslt">Search module</a><a href="/reference-sources/text/xml/xslt.cinch" download="xslt.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/semigroup](../../algebra/semigroup.md), [data/bytes](../../data/bytes.md), [data/list](../../data/list.md), [data/nat](../../data/nat.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [text/scan](../scan.md), [text/xml](../xml.md), [text/xml/path](path.md), [text/xml/value](value.md).

<details class="doc-notes"><summary>Module notes</summary>

Wireform's XSLT subset over XML value trees.

</details>

<details class="doc-synopsis" open><summary>Synopsis (5 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-OutputMethod">OutputMethod</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">OutputMethod</strong></code></li><li><a class="syn-name" href="#t-Stylesheet">Stylesheet</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Stylesheet</strong></code></li><li><a class="syn-name" href="#v-parse-stylesheet">parse-stylesheet</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-stylesheet</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/xslt/#t-Stylesheet" title="text/xml/xslt.Stylesheet">Stylesheet</a></code></li><li><a class="syn-name" href="#v-transform">transform</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">transform</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/xslt/#t-Stylesheet" title="text/xml/xslt.Stylesheet">Stylesheet</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Document" title="text/xml/value.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Document" title="text/xml/value.Document">Document</a></code></li><li><a class="syn-name" href="#v-transform-bytes">transform-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">transform-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/xslt/#t-Stylesheet" title="text/xml/xslt.Stylesheet">Stylesheet</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Document" title="text/xml/value.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-OutputMethod">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">OutputMethod</strong></code><span class="doc-sig-links"><a href="#t-OutputMethod" title="Permalink">#</a><a href="/packages/stdlib/text/xml/xslt/source/#L25" title="View source at line 25">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Output"><code><strong class="tok-constructor">Output</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/xslt/#t-OutputMethod" title="text/xml/xslt.OutputMethod">OutputMethod</a></code></li><li id="k-HtmlOutput"><code><strong class="tok-constructor">HtmlOutput</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/xslt/#t-OutputMethod" title="text/xml/xslt.OutputMethod">OutputMethod</a></code></li><li id="k-TextOutput"><code><strong class="tok-constructor">TextOutput</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/xslt/#t-OutputMethod" title="text/xml/xslt.OutputMethod">OutputMethod</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Stylesheet">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Stylesheet</strong></code><span class="doc-sig-links"><a href="#t-Stylesheet" title="Permalink">#</a><a href="/packages/stdlib/text/xml/xslt/source/#L31" title="View source at line 31">Source</a></span></div>
<div class="doc-body">

Templates in stylesheet order, with the output method.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Stylesheet"><code><strong class="tok-constructor">Stylesheet</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-constructor">XmlTemplate</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/xslt/#t-OutputMethod" title="text/xml/xslt.OutputMethod">OutputMethod</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/xslt/#t-Stylesheet" title="text/xml/xslt.Stylesheet">Stylesheet</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-parse-stylesheet">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-stylesheet</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/xslt/#t-Stylesheet" title="text/xml/xslt.Stylesheet">Stylesheet</a></code><span class="doc-sig-links"><a href="#v-parse-stylesheet" title="Permalink">#</a><a href="/packages/stdlib/text/xml/xslt/source/#L42" title="View source at line 42">Source</a></span></div>
<div class="doc-body">

Read the template rules from an XSLT stylesheet element.

</div>
</article>

<article class="doc-entry" id="v-transform">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">transform</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/xslt/#t-Stylesheet" title="text/xml/xslt.Stylesheet">Stylesheet</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Document" title="text/xml/value.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Document" title="text/xml/value.Document">Document</a></code><span class="doc-sig-links"><a href="#v-transform" title="Permalink">#</a><a href="/packages/stdlib/text/xml/xslt/source/#L75" title="View source at line 75">Source</a></span></div>
<div class="doc-body">

Apply the first matching template, or the standard built-in rule.

</div>
</article>

<article class="doc-entry" id="v-transform-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">transform-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/xslt/#t-Stylesheet" title="text/xml/xslt.Stylesheet">Stylesheet</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Document" title="text/xml/value.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-transform-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/xml/xslt/source/#L84" title="View source at line 84">Source</a></span></div>
<div class="doc-body">

Serialize all output nodes using the output method.

</div>
</article>
