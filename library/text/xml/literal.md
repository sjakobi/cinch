# text/xml/literal

Entry points for XML literals and XSD source generation in ordinary Cinch builds.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/xml/literal</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/xml/literal/source/">View source</a><a href="/packages/search/?q=%2Btext/xml/literal">Search module</a><a href="/reference-sources/text/xml/literal.cinch" download="literal.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bytes](../../data/bytes.md), [data/list](../../data/list.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [text/xml](../xml.md), [text/xml/code-gen](code-gen.md), [text/xml/schema](schema.md), [text/xml/value](value.md).

<details class="doc-notes"><summary>Module notes</summary>

Entry points for XML literals and XSD source generation in ordinary Cinch builds.

</details>

<details class="doc-synopsis" open><summary>Synopsis (3 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#v-literal">literal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">literal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Document" title="text/xml/value.Document">Document</a></code></li><li><a class="syn-name" href="#v-literal-source">literal-source</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">literal-source</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-xsd">xsd</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xsd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul>
</details>

# Values

<article class="doc-entry" id="v-literal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">literal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/value/#t-Document" title="text/xml/value.Document">Document</a></code><span class="doc-sig-links"><a href="#v-literal" title="Permalink">#</a><a href="/packages/stdlib/text/xml/literal/source/#L22" title="View source at line 22">Source</a></span></div>
<div class="doc-body">

Parse an XML string literal to a value tree, reporting XML errors.

</div>
</article>

<article class="doc-entry" id="v-literal-source">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">literal-source</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-literal-source" title="Permalink">#</a><a href="/packages/stdlib/text/xml/literal/source/#L26" title="View source at line 26">Source</a></span></div>
<div class="doc-body">

Validate a literal at generation time and emit its tree as Cinch constructors.

</div>
</article>

<article class="doc-entry" id="v-xsd">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xsd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-xsd" title="Permalink">#</a><a href="/packages/stdlib/text/xml/literal/source/#L77" title="View source at line 77">Source</a></span></div>
<div class="doc-body">

Compile an XSD string literal into Cinch declarations and codec instances.

</div>
</article>
