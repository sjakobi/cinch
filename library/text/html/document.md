# text/html/document

Native HTML5 document and fragment parsing and serialization.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/html/document</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/html/document/source/">View source</a><a href="/packages/search/?q=%2Btext/html/document">Search module</a><a href="/reference-sources/text/html/document.cinch" download="document.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/semigroup](../../algebra/semigroup.md), [data/bytes](../../data/bytes.md), [data/bytes-builder](../../data/bytes-builder.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/string](../../data/string.md), [data/wide](../../data/wide.md), [text/html/tokenizer](tokenizer.md), [text/scan](../scan.md).

<details class="doc-notes"><summary>Module notes</summary>

Native HTML5 document and fragment parsing and serialization.
The parser fuses Wireform's byte tokenizer and insertion-mode dispatcher.

</details>

<details class="doc-synopsis" open><summary>Synopsis (15 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-HtmlDoctype">HtmlDoctype</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">HtmlDoctype</strong></code></li><li><a class="syn-name" href="#t-HtmlDocument">HtmlDocument</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">HtmlDocument</strong></code></li><li><a class="syn-name" href="#t-Node">Node</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Node</strong></code></li><li><a class="syn-name" href="#v-attribute">attribute</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attribute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-element-mode">element-mode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">element-mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/tokenizer/#t-Mode" title="text/html/tokenizer.Mode">Mode</a></code></li><li><a class="syn-name" href="#v-escape-attribute-bytes">escape-attribute-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">escape-attribute-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-next">next</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">next</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a></code></li><li><a class="syn-name" href="#v-parse">parse</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-HtmlDocument" title="text/html/document.HtmlDocument">HtmlDocument</a></code></li><li><a class="syn-name" href="#v-parse-fragment">parse-fragment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-fragment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a></code></li><li><a class="syn-name" href="#v-parse-nodes">parse-nodes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-nodes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a></code></li><li><a class="syn-name" href="#v-serialize">serialize</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">serialize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-HtmlDocument" title="text/html/document.HtmlDocument">HtmlDocument</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-serialize-node">serialize-node</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">serialize-node</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-serialize-nodes">serialize-nodes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">serialize-nodes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-text-content">text-content</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">text-content</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-void-element">void-element</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">void-element</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-HtmlDoctype">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">HtmlDoctype</strong></code><span class="doc-sig-links"><a href="#t-HtmlDoctype" title="Permalink">#</a><a href="/packages/stdlib/text/html/document/source/#L39" title="View source at line 39">Source</a></span></div>
<div class="doc-body">

The optional name, public identifier and system identifier.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Doctype"><code><strong class="tok-constructor">Doctype</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-HtmlDoctype" title="text/html/document.HtmlDoctype">HtmlDoctype</a></code><div class="doc-child-prose">Construct a doctype from its three fields.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-HtmlDocument">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">HtmlDocument</strong></code><span class="doc-sig-links"><a href="#t-HtmlDocument" title="Permalink">#</a><a href="/packages/stdlib/text/html/document/source/#L34" title="View source at line 34">Source</a></span></div>
<div class="doc-body">

A doctype and the document element.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Document"><code><strong class="tok-constructor">Document</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-HtmlDoctype" title="text/html/document.HtmlDoctype">HtmlDoctype</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-HtmlDocument" title="text/html/document.HtmlDocument">HtmlDocument</a></code><div class="doc-child-prose">Optional doctype and root element.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Node">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Node</strong></code><span class="doc-sig-links"><a href="#t-Node" title="Permalink">#</a><a href="/packages/stdlib/text/html/document/source/#L44" title="View source at line 44">Source</a></span></div>
<div class="doc-body">

HTML nodes linked in document order.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-HtmlElement"><code><strong class="tok-constructor">HtmlElement</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a></code><div class="doc-child-prose">Element name, ordered attributes, children and next sibling.</div></li><li id="k-HtmlText"><code><strong class="tok-constructor">HtmlText</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a></code><div class="doc-child-prose">Character data and next sibling.</div></li><li id="k-HtmlComment"><code><strong class="tok-constructor">HtmlComment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a></code><div class="doc-child-prose">Comment contents and next sibling.</div></li><li id="k-HtmlDoctypeNode"><code><strong class="tok-constructor">HtmlDoctypeNode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a></code><div class="doc-child-prose">Doctype name, public identifier, system identifier and next sibling.</div></li><li id="k-HtmlNodesEnd"><code><strong class="tok-constructor">HtmlNodesEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a></code><div class="doc-child-prose">End of a sibling list.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-attribute">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attribute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-attribute" title="Permalink">#</a><a href="/packages/stdlib/text/html/document/source/#L130" title="View source at line 130">Source</a></span></div>
<div class="doc-body">

Find a named attribute on an element.

</div>
</article>

<article class="doc-entry" id="v-element-mode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">element-mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/tokenizer/#t-Mode" title="text/html/tokenizer.Mode">Mode</a></code><span class="doc-sig-links"><a href="#v-element-mode" title="Permalink">#</a><a href="/packages/stdlib/text/html/document/source/#L160" title="View source at line 160">Source</a></span></div>
<div class="doc-body">

The tokenizer state selected by an open HTML element.

</div>
</article>

<article class="doc-entry" id="v-escape-attribute-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">escape-attribute-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-escape-attribute-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/html/document/source/#L1841" title="View source at line 1841">Source</a></span></div>
<div class="doc-body">

Escape text for a double-quoted HTML attribute.

</div>
</article>

<article class="doc-entry" id="v-next">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">next</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a></code><span class="doc-sig-links"><a href="#v-next" title="Permalink">#</a><a href="/packages/stdlib/text/html/document/source/#L121" title="View source at line 121">Source</a></span></div>
<div class="doc-body">

The next sibling in the tree.

</div>
</article>

<article class="doc-entry" id="v-parse">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-HtmlDocument" title="text/html/document.HtmlDocument">HtmlDocument</a></code><span class="doc-sig-links"><a href="#v-parse" title="Permalink">#</a><a href="/packages/stdlib/text/html/document/source/#L1739" title="View source at line 1739">Source</a></span></div>
<div class="doc-body">

Parse an HTML document and obtain its doctype and root.

</div>
</article>

<article class="doc-entry" id="v-parse-fragment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-fragment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a></code><span class="doc-sig-links"><a href="#v-parse-fragment" title="Permalink">#</a><a href="/packages/stdlib/text/html/document/source/#L1757" title="View source at line 1757">Source</a></span></div>
<div class="doc-body">

Parse HTML in an element context, optionally in the SVG or MathML namespace.

</div>
</article>

<article class="doc-entry" id="v-parse-nodes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-nodes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a></code><span class="doc-sig-links"><a href="#v-parse-nodes" title="Permalink">#</a><a href="/packages/stdlib/text/html/document/source/#L1662" title="View source at line 1662">Source</a></span></div>
<div class="doc-body">

Parse top-level nodes, including document comments and any populated selected content.

</div>
</article>

<article class="doc-entry" id="v-serialize">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">serialize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-HtmlDocument" title="text/html/document.HtmlDocument">HtmlDocument</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-serialize" title="Permalink">#</a><a href="/packages/stdlib/text/html/document/source/#L1902" title="View source at line 1902">Source</a></span></div>
<div class="doc-body">

Serialize the document doctype and root to UTF-8 HTML bytes.

</div>
</article>

<article class="doc-entry" id="v-serialize-node">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">serialize-node</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-serialize-node" title="Permalink">#</a><a href="/packages/stdlib/text/html/document/source/#L1894" title="View source at line 1894">Source</a></span></div>
<div class="doc-body">

Serialize one node and its descendants to UTF-8 HTML bytes.

</div>
</article>

<article class="doc-entry" id="v-serialize-nodes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">serialize-nodes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-serialize-nodes" title="Permalink">#</a><a href="/packages/stdlib/text/html/document/source/#L1898" title="View source at line 1898">Source</a></span></div>
<div class="doc-body">

Serialize a sibling spine, such as the result of fragment parsing.

</div>
</article>

<article class="doc-entry" id="v-text-content">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">text-content</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-text-content" title="Permalink">#</a><a href="/packages/stdlib/text/html/document/source/#L1770" title="View source at line 1770">Source</a></span></div>
<div class="doc-body">

Collect character data from a node and its descendants.

</div>
</article>

<article class="doc-entry" id="v-void-element">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">void-element</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-void-element" title="Permalink">#</a><a href="/packages/stdlib/text/html/document/source/#L539" title="View source at line 539">Source</a></span></div>
<div class="doc-body">

Whether a parser element has an implicit close.

</div>
</article>
