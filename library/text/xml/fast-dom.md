# text/xml/fast-dom

Source-backed XML trees.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/xml/fast-dom</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/xml/fast-dom/source/">View source</a><a href="/packages/search/?q=%2Btext/xml/fast-dom">Search module</a><a href="/reference-sources/text/xml/fast-dom.cinch" download="fast-dom.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bytes](../../data/bytes.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [text/lex](../lex.md), [text/xml](../xml.md), [text/xml/value](value.md).

<details class="doc-notes"><summary>Module notes</summary>

Source-backed XML trees. Nodes and attributes retain byte intervals rather than copied values.

</details>

<details class="doc-synopsis" open><summary>Synopsis (15 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Attribute">Attribute</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Attribute</strong></code></li><li><a class="syn-name" href="#t-Document">Document</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Document</strong></code></li><li><a class="syn-name" href="#t-Node">Node</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Node</strong></code></li><li><a class="syn-name" href="#t-Span">Span</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Span</strong></code></li><li><a class="syn-name" href="#v-attribute-name">attribute-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attribute-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Document" title="text/xml/fast-dom.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Attribute" title="text/xml/fast-dom.Attribute">Attribute</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-attribute-value">attribute-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attribute-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Document" title="text/xml/fast-dom.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Attribute" title="text/xml/fast-dom.Attribute">Attribute</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-fast-attributes">fast-attributes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fast-attributes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Node" title="text/xml/fast-dom.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Attribute" title="text/xml/fast-dom.Attribute">Attribute</a></code></li><li><a class="syn-name" href="#v-fast-children">fast-children</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fast-children</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Node" title="text/xml/fast-dom.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Node" title="text/xml/fast-dom.Node">Node</a></code></li><li><a class="syn-name" href="#v-fast-materialize">fast-materialize</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fast-materialize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Document" title="text/xml/fast-dom.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Document" title="text/xml/value.Document">Document</a></code></li><li><a class="syn-name" href="#v-fast-parse">fast-parse</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fast-parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Document" title="text/xml/fast-dom.Document">Document</a></code></li><li><a class="syn-name" href="#v-fast-root">fast-root</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fast-root</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Document" title="text/xml/fast-dom.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Node" title="text/xml/fast-dom.Node">Node</a></code></li><li><a class="syn-name" href="#v-fast-source">fast-source</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fast-source</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Document" title="text/xml/fast-dom.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-fast-tag">fast-tag</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fast-tag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Document" title="text/xml/fast-dom.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Node" title="text/xml/fast-dom.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-fast-text">fast-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fast-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Document" title="text/xml/fast-dom.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Node" title="text/xml/fast-dom.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-span-read">span-read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">span-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Document" title="text/xml/fast-dom.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Span" title="text/xml/fast-dom.Span">Span</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Attribute">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Attribute</strong></code><span class="doc-sig-links"><a href="#t-Attribute" title="Permalink">#</a><a href="/packages/stdlib/text/xml/fast-dom/source/#L36" title="View source at line 36">Source</a></span></div>
<div class="doc-body">

A name and value interval, excluding the attribute's quotes.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-FastAttr"><code><strong class="tok-constructor">FastAttr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Span" title="text/xml/fast-dom.Span">Span</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Span" title="text/xml/fast-dom.Span">Span</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Attribute" title="text/xml/fast-dom.Attribute">Attribute</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Document">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Document</strong></code><span class="doc-sig-links"><a href="#t-Document" title="Permalink">#</a><a href="/packages/stdlib/text/xml/fast-dom/source/#L50" title="View source at line 50">Source</a></span></div>
<div class="doc-body">

The source is retained once for all spans.

</div>
</article>

<article class="doc-entry" id="t-Node">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Node</strong></code><span class="doc-sig-links"><a href="#t-Node" title="Permalink">#</a><a href="/packages/stdlib/text/xml/fast-dom/source/#L40" title="View source at line 40">Source</a></span></div>
<div class="doc-body">

Source-backed element, text, and markup nodes with a linked child list.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-FastElement"><code><strong class="tok-constructor">FastElement</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Span" title="text/xml/fast-dom.Span">Span</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Attribute" title="text/xml/fast-dom.Attribute">Attribute</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Node" title="text/xml/fast-dom.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Node" title="text/xml/fast-dom.Node">Node</a></code></li><li id="k-FastText"><code><strong class="tok-constructor">FastText</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Span" title="text/xml/fast-dom.Span">Span</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Node" title="text/xml/fast-dom.Node">Node</a></code></li><li id="k-FastCdata"><code><strong class="tok-constructor">FastCdata</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Span" title="text/xml/fast-dom.Span">Span</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Node" title="text/xml/fast-dom.Node">Node</a></code></li><li id="k-FastComment"><code><strong class="tok-constructor">FastComment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Span" title="text/xml/fast-dom.Span">Span</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Node" title="text/xml/fast-dom.Node">Node</a></code></li><li id="k-FastInstruction"><code><strong class="tok-constructor">FastInstruction</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Span" title="text/xml/fast-dom.Span">Span</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Span" title="text/xml/fast-dom.Span">Span</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Node" title="text/xml/fast-dom.Node">Node</a></code></li><li id="k-FastChild"><code><strong class="tok-constructor">FastChild</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Node" title="text/xml/fast-dom.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Node" title="text/xml/fast-dom.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Node" title="text/xml/fast-dom.Node">Node</a></code></li><li id="k-FastEnd"><code><strong class="tok-constructor">FastEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Node" title="text/xml/fast-dom.Node">Node</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Span">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Span</strong></code><span class="doc-sig-links"><a href="#t-Span" title="Permalink">#</a><a href="/packages/stdlib/text/xml/fast-dom/source/#L32" title="View source at line 32">Source</a></span></div>
<div class="doc-body">

Half-open interval measured in bytes of the original document.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ByteSpan"><code><strong class="tok-constructor">ByteSpan</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Span" title="text/xml/fast-dom.Span">Span</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-attribute-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attribute-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Document" title="text/xml/fast-dom.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Attribute" title="text/xml/fast-dom.Attribute">Attribute</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-attribute-name" title="Permalink">#</a><a href="/packages/stdlib/text/xml/fast-dom/source/#L92" title="View source at line 92">Source</a></span></div>
<div class="doc-body">

Read a raw attribute name, including any namespace prefix.

</div>
</article>

<article class="doc-entry" id="v-attribute-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attribute-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Document" title="text/xml/fast-dom.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Attribute" title="text/xml/fast-dom.Attribute">Attribute</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-attribute-value" title="Permalink">#</a><a href="/packages/stdlib/text/xml/fast-dom/source/#L96" title="View source at line 96">Source</a></span></div>
<div class="doc-body">

Read a raw attribute value, preserving source entity references.

</div>
</article>

<article class="doc-entry" id="v-fast-attributes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fast-attributes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Node" title="text/xml/fast-dom.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Attribute" title="text/xml/fast-dom.Attribute">Attribute</a></code><span class="doc-sig-links"><a href="#v-fast-attributes" title="Permalink">#</a><a href="/packages/stdlib/text/xml/fast-dom/source/#L84" title="View source at line 84">Source</a></span></div>
<div class="doc-body">

Get attributes in source order.

</div>
</article>

<article class="doc-entry" id="v-fast-children">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fast-children</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Node" title="text/xml/fast-dom.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Node" title="text/xml/fast-dom.Node">Node</a></code><span class="doc-sig-links"><a href="#v-fast-children" title="Permalink">#</a><a href="/packages/stdlib/text/xml/fast-dom/source/#L88" title="View source at line 88">Source</a></span></div>
<div class="doc-body">

Get direct children as a source-order sibling spine.

</div>
</article>

<article class="doc-entry" id="v-fast-materialize">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fast-materialize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Document" title="text/xml/fast-dom.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Document" title="text/xml/value.Document">Document</a></code><span class="doc-sig-links"><a href="#v-fast-materialize" title="Permalink">#</a><a href="/packages/stdlib/text/xml/fast-dom/source/#L202" title="View source at line 202">Source</a></span></div>
<div class="doc-body">

Materialize decoded names, attributes, and text into the ordinary DOM.

</div>
</article>

<article class="doc-entry" id="v-fast-parse">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fast-parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Document" title="text/xml/fast-dom.Document">Document</a></code><span class="doc-sig-links"><a href="#v-fast-parse" title="Permalink">#</a><a href="/packages/stdlib/text/xml/fast-dom/source/#L109" title="View source at line 109">Source</a></span></div>
<div class="doc-body">

Validate a document and build the source-backed tree. Keep the input stable while reading its spans.

</div>
</article>

<article class="doc-entry" id="v-fast-root">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fast-root</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Document" title="text/xml/fast-dom.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Node" title="text/xml/fast-dom.Node">Node</a></code><span class="doc-sig-links"><a href="#v-fast-root" title="Permalink">#</a><a href="/packages/stdlib/text/xml/fast-dom/source/#L61" title="View source at line 61">Source</a></span></div>
<div class="doc-body">

The document element.

</div>
</article>

<article class="doc-entry" id="v-fast-source">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fast-source</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Document" title="text/xml/fast-dom.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-fast-source" title="Permalink">#</a><a href="/packages/stdlib/text/xml/fast-dom/source/#L57" title="View source at line 57">Source</a></span></div>
<div class="doc-body">

The original input bytes.

</div>
</article>

<article class="doc-entry" id="v-fast-tag">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fast-tag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Document" title="text/xml/fast-dom.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Node" title="text/xml/fast-dom.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-fast-tag" title="Permalink">#</a><a href="/packages/stdlib/text/xml/fast-dom/source/#L78" title="View source at line 78">Source</a></span></div>
<div class="doc-body">

Read the source spelling of an element name.

</div>
</article>

<article class="doc-entry" id="v-fast-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fast-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Document" title="text/xml/fast-dom.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Node" title="text/xml/fast-dom.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-fast-text" title="Permalink">#</a><a href="/packages/stdlib/text/xml/fast-dom/source/#L100" title="View source at line 100">Source</a></span></div>
<div class="doc-body">

Read raw text, CDATA, or comment contents.

</div>
</article>

<article class="doc-entry" id="v-span-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">span-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Document" title="text/xml/fast-dom.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/fast-dom/#t-Span" title="text/xml/fast-dom.Span">Span</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-span-read" title="Permalink">#</a><a href="/packages/stdlib/text/xml/fast-dom/source/#L71" title="View source at line 71">Source</a></span></div>
<div class="doc-body">

Copy a span when the caller needs a standalone byte buffer.

</div>
</article>
