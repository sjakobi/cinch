# text/xml/value

Wireform's XML value tree with a preserved declaration, qualified names and CDATA.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/xml/value</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/xml/value/source/">View source</a><a href="/packages/search/?q=%2Btext/xml/value">Search module</a><a href="/reference-sources/text/xml/value.cinch" download="value.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bytes](../../data/bytes.md), [data/bytes-builder](../../data/bytes-builder.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [data/wide](../../data/wide.md), [text/scan](../scan.md), [text/xml](../xml.md).

<details class="doc-notes"><summary>Module notes</summary>

Wireform's XML value tree with a preserved declaration, qualified names and CDATA.

</details>

<details class="doc-synopsis" open><summary>Synopsis (15 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Document">Document</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Document</strong></code></li><li><a class="syn-name" href="#t-Node">Node</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Node</strong></code></li><li><a class="syn-name" href="#v-value-attribute">value-attribute</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-attribute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-value-attributes">value-attributes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-attributes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxAttribute" title="text/xml.SaxAttribute">SaxAttribute</a></code></li><li><a class="syn-name" href="#v-value-children">value-children</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-children</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a></code></li><li><a class="syn-name" href="#v-value-decode">value-decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Document" title="text/xml/value.Document">Document</a></code></li><li><a class="syn-name" href="#v-value-encode">value-encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Document" title="text/xml/value.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-value-encode-html">value-encode-html</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-encode-html</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-value-encode-node">value-encode-node</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-encode-node</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-value-encode-pretty">value-encode-pretty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-encode-pretty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Document" title="text/xml/value.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-value-from-children">value-from-children</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-from-children</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a></code></li><li><a class="syn-name" href="#v-value-local">value-local</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-local</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-value-name">value-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-QualifiedName" title="text/xml.QualifiedName">QualifiedName</a></code></li><li><a class="syn-name" href="#v-value-root">value-root</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-root</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Document" title="text/xml/value.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a></code></li><li><a class="syn-name" href="#v-value-text">value-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Document">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Document</strong></code><span class="doc-sig-links"><a href="#t-Document" title="Permalink">#</a><a href="/packages/stdlib/text/xml/value/source/#L30" title="View source at line 30">Source</a></span></div>
<div class="doc-body">

A declaration and the document element.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ValueDoc"><code><strong class="tok-constructor">ValueDoc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Declaration" title="text/xml.Declaration">Declaration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Document" title="text/xml/value.Document">Document</a></code><div class="doc-child-prose">An optional XML declaration and the root.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Node">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Node</strong></code><span class="doc-sig-links"><a href="#t-Node" title="Permalink">#</a><a href="/packages/stdlib/text/xml/value/source/#L35" title="View source at line 35">Source</a></span></div>
<div class="doc-body">

Nodes distinguish text, CDATA, comments and processing instructions.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Element"><code><strong class="tok-constructor">Element</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-QualifiedName" title="text/xml.QualifiedName">QualifiedName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxAttribute" title="text/xml.SaxAttribute">SaxAttribute</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a></code><div class="doc-child-prose">A qualified name, ordered attributes and ordered children.</div></li><li id="k-Text"><code><strong class="tok-constructor">Text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a></code><div class="doc-child-prose">Decoded UTF-8 character data.</div></li><li id="k-CdataValue"><code><strong class="tok-constructor">CdataValue</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a></code><div class="doc-child-prose">UTF-8 content of a CDATA section.</div></li><li id="k-CommentValue"><code><strong class="tok-constructor">CommentValue</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a></code><div class="doc-child-prose">Comment content without delimiters.</div></li><li id="k-ProcessingInstruction"><code><strong class="tok-constructor">ProcessingInstruction</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a></code><div class="doc-child-prose">Target and processing instruction data.</div></li><li id="k-ValueChild"><code><strong class="tok-constructor">ValueChild</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a></code><div class="doc-child-prose">A node and the next child in document order.</div></li><li id="k-ValueEnd"><code><strong class="tok-constructor">ValueEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a></code><div class="doc-child-prose">The end of an element's children.</div></li></ul></div>
<details class="doc-instances"><summary>Instances (2)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/codec/#c-FromXml" title="text/xml/codec.FromXml">FromXml</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/text/xml/codec/#instances">text/xml/codec</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/codec/#c-ToXml" title="text/xml/codec.ToXml">ToXml</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/text/xml/codec/#instances">text/xml/codec</a></span></li></ul></details>
</div>
</article>

# Values

<article class="doc-entry" id="v-value-attribute">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-attribute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-value-attribute" title="Permalink">#</a><a href="/packages/stdlib/text/xml/value/source/#L87" title="View source at line 87">Source</a></span></div>
<div class="doc-body">

Find the first attribute with this local name.

</div>
</article>

<article class="doc-entry" id="v-value-attributes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-attributes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxAttribute" title="text/xml.SaxAttribute">SaxAttribute</a></code><span class="doc-sig-links"><a href="#v-value-attributes" title="Permalink">#</a><a href="/packages/stdlib/text/xml/value/source/#L75" title="View source at line 75">Source</a></span></div>
<div class="doc-body">

The source attribute list.

</div>
</article>

<article class="doc-entry" id="v-value-children">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-children</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a></code><span class="doc-sig-links"><a href="#v-value-children" title="Permalink">#</a><a href="/packages/stdlib/text/xml/value/source/#L56" title="View source at line 56">Source</a></span></div>
<div class="doc-body">

Direct children in source order.

</div>
</article>

<article class="doc-entry" id="v-value-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Document" title="text/xml/value.Document">Document</a></code><span class="doc-sig-links"><a href="#v-value-decode" title="Permalink">#</a><a href="/packages/stdlib/text/xml/value/source/#L122" title="View source at line 122">Source</a></span></div>
<div class="doc-body">

Parse an XML document through SAX without first allocating a list of events.

</div>
</article>

<article class="doc-entry" id="v-value-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Document" title="text/xml/value.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-value-encode" title="Permalink">#</a><a href="/packages/stdlib/text/xml/value/source/#L163" title="View source at line 163">Source</a></span></div>
<div class="doc-body">

Serialize a document with its declaration, if present.

</div>
</article>

<article class="doc-entry" id="v-value-encode-html">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-encode-html</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-value-encode-html" title="Permalink">#</a><a href="/packages/stdlib/text/xml/value/source/#L205" title="View source at line 205">Source</a></span></div>
<div class="doc-body">

Serialize an XSLT HTML result, using HTML rules for unqualified elements.

</div>
</article>

<article class="doc-entry" id="v-value-encode-node">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-encode-node</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-value-encode-node" title="Permalink">#</a><a href="/packages/stdlib/text/xml/value/source/#L169" title="View source at line 169">Source</a></span></div>
<div class="doc-body">

Serialize a single node.

</div>
</article>

<article class="doc-entry" id="v-value-encode-pretty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-encode-pretty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Document" title="text/xml/value.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-value-encode-pretty" title="Permalink">#</a><a href="/packages/stdlib/text/xml/value/source/#L173" title="View source at line 173">Source</a></span></div>
<div class="doc-body">

Indent each nested level by the supplied number of spaces.

</div>
</article>

<article class="doc-entry" id="v-value-from-children">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-from-children</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a></code><span class="doc-sig-links"><a href="#v-value-from-children" title="Permalink">#</a><a href="/packages/stdlib/text/xml/value/source/#L69" title="View source at line 69">Source</a></span></div>
<div class="doc-body">

Build a sibling spine in list order.

</div>
</article>

<article class="doc-entry" id="v-value-local">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-local</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-value-local" title="Permalink">#</a><a href="/packages/stdlib/text/xml/value/source/#L83" title="View source at line 83">Source</a></span></div>
<div class="doc-body">

An element's local name, or the empty string for a non-element.

</div>
</article>

<article class="doc-entry" id="v-value-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-QualifiedName" title="text/xml.QualifiedName">QualifiedName</a></code><span class="doc-sig-links"><a href="#v-value-name" title="Permalink">#</a><a href="/packages/stdlib/text/xml/value/source/#L79" title="View source at line 79">Source</a></span></div>
<div class="doc-body">

An element's qualified name.

</div>
</article>

<article class="doc-entry" id="v-value-root">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-root</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Document" title="text/xml/value.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a></code><span class="doc-sig-links"><a href="#v-value-root" title="Permalink">#</a><a href="/packages/stdlib/text/xml/value/source/#L52" title="View source at line 52">Source</a></span></div>
<div class="doc-body">

The document element.

</div>
</article>

<article class="doc-entry" id="v-value-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Node" title="text/xml/value.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-value-text" title="Permalink">#</a><a href="/packages/stdlib/text/xml/value/source/#L98" title="View source at line 98">Source</a></span></div>
<div class="doc-body">

Concatenate descendant text and CDATA in document order.

</div>
</article>
