# text/xml/schema

XML Schema declarations used by Wireform's schema-to-type generator.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/xml/schema</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/xml/schema/source/">View source</a><a href="/packages/search/?q=%2Btext/xml/schema">Search module</a><a href="/reference-sources/text/xml/schema.cinch" download="schema.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/semigroup](../../algebra/semigroup.md), [data/bytes](../../data/bytes.md), [data/char](../../data/char.md), [data/list](../../data/list.md), [data/nat](../../data/nat.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [text/scan](../scan.md), [text/xml](../xml.md), [text/xml/value](value.md).

<details class="doc-notes"><summary>Module notes</summary>

XML Schema declarations used by Wireform's schema-to-type generator.

</details>

<details class="doc-synopsis" open><summary>Synopsis (8 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Content">Content</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Content</strong></code></li><li><a class="syn-name" href="#t-Field">Field</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Field</strong></code></li><li><a class="syn-name" href="#t-Occurrence">Occurrence</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Occurrence</strong></code></li><li><a class="syn-name" href="#t-XmlSchema">XmlSchema</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">XmlSchema</strong></code></li><li><a class="syn-name" href="#t-XmlSchemaType">XmlSchemaType</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">XmlSchemaType</strong></code></li><li><a class="syn-name" href="#v-local-type">local-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">local-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-read">read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-XmlSchema" title="text/xml/schema.XmlSchema">XmlSchema</a></code></li><li><a class="syn-name" href="#v-types">types</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">types</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-XmlSchema" title="text/xml/schema.XmlSchema">XmlSchema</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-XmlSchemaType" title="text/xml/schema.XmlSchemaType">XmlSchemaType</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Content">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Content</strong></code><span class="doc-sig-links"><a href="#t-Content" title="Permalink">#</a><a href="/packages/stdlib/text/xml/schema/source/#L32" title="View source at line 32">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-XsdSequence"><code><strong class="tok-constructor">XsdSequence</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-Field" title="text/xml/schema.Field">Field</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-Content" title="text/xml/schema.Content">Content</a></code></li><li id="k-XsdChoice"><code><strong class="tok-constructor">XsdChoice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-Field" title="text/xml/schema.Field">Field</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-Content" title="text/xml/schema.Content">Content</a></code></li><li id="k-XsdAll"><code><strong class="tok-constructor">XsdAll</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-Field" title="text/xml/schema.Field">Field</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-Content" title="text/xml/schema.Content">Content</a></code></li><li id="k-XsdSimpleContent"><code><strong class="tok-constructor">XsdSimpleContent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-Content" title="text/xml/schema.Content">Content</a></code></li><li id="k-XsdEmpty"><code><strong class="tok-constructor">XsdEmpty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-Content" title="text/xml/schema.Content">Content</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Field">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Field</strong></code><span class="doc-sig-links"><a href="#t-Field" title="Permalink">#</a><a href="/packages/stdlib/text/xml/schema/source/#L40" title="View source at line 40">Source</a></span></div>
<div class="doc-body">

Name, declared type, nillability, occurrence interval, and attribute placement.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-XsdField"><code><strong class="tok-constructor">XsdField</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-Occurrence" title="text/xml/schema.Occurrence">Occurrence</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-Field" title="text/xml/schema.Field">Field</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Occurrence">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Occurrence</strong></code><span class="doc-sig-links"><a href="#t-Occurrence" title="Permalink">#</a><a href="/packages/stdlib/text/xml/schema/source/#L43" title="View source at line 43">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-XsdOnce"><code><strong class="tok-constructor">XsdOnce</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-Occurrence" title="text/xml/schema.Occurrence">Occurrence</a></code></li><li id="k-XsdOptional"><code><strong class="tok-constructor">XsdOptional</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-Occurrence" title="text/xml/schema.Occurrence">Occurrence</a></code></li><li id="k-XsdUnbounded"><code><strong class="tok-constructor">XsdUnbounded</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-Occurrence" title="text/xml/schema.Occurrence">Occurrence</a></code></li><li id="k-XsdRange"><code><strong class="tok-constructor">XsdRange</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-Occurrence" title="text/xml/schema.Occurrence">Occurrence</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-XmlSchema">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">XmlSchema</strong></code><span class="doc-sig-links"><a href="#t-XmlSchema" title="Permalink">#</a><a href="/packages/stdlib/text/xml/schema/source/#L25" title="View source at line 25">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-XsdSchema"><code><strong class="tok-constructor">XsdSchema</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-XmlSchemaType" title="text/xml/schema.XmlSchemaType">XmlSchemaType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-XmlSchema" title="text/xml/schema.XmlSchema">XmlSchema</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-XmlSchemaType">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">XmlSchemaType</strong></code><span class="doc-sig-links"><a href="#t-XmlSchemaType" title="Permalink">#</a><a href="/packages/stdlib/text/xml/schema/source/#L28" title="View source at line 28">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-XsdSimple"><code><strong class="tok-constructor">XsdSimple</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-XmlSchemaType" title="text/xml/schema.XmlSchemaType">XmlSchemaType</a></code></li><li id="k-XsdComplex"><code><strong class="tok-constructor">XsdComplex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-Content" title="text/xml/schema.Content">Content</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-Field" title="text/xml/schema.Field">Field</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-XmlSchemaType" title="text/xml/schema.XmlSchemaType">XmlSchemaType</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-local-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">local-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-local-type" title="Permalink">#</a><a href="/packages/stdlib/text/xml/schema/source/#L53" title="View source at line 53">Source</a></span></div>
<div class="doc-body">

Local spelling of an XML Schema type reference.

</div>
</article>

<article class="doc-entry" id="v-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-XmlSchema" title="text/xml/schema.XmlSchema">XmlSchema</a></code><span class="doc-sig-links"><a href="#v-read" title="Permalink">#</a><a href="/packages/stdlib/text/xml/schema/source/#L62" title="View source at line 62">Source</a></span></div>
<div class="doc-body">

Read named types, top-level elements, element groups and attributes from XSD.

</div>
</article>

<article class="doc-entry" id="v-types">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">types</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-XmlSchema" title="text/xml/schema.XmlSchema">XmlSchema</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-XmlSchemaType" title="text/xml/schema.XmlSchemaType">XmlSchemaType</a></code><span class="doc-sig-links"><a href="#v-types" title="Permalink">#</a><a href="/packages/stdlib/text/xml/schema/source/#L49" title="View source at line 49">Source</a></span></div>
</article>
