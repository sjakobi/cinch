# text/xml/code-gen

Generate native Cinch data declarations and typed XML codecs from XSD.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/xml/code-gen</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/xml/code-gen/source/">View source</a><a href="/packages/search/?q=%2Btext/xml/code-gen">Search module</a><a href="/reference-sources/text/xml/code-gen.cinch" download="code-gen.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/semigroup](../../algebra/semigroup.md), [data/char](../../data/char.md), [data/list](../../data/list.md), [data/nat](../../data/nat.md), [data/string](../../data/string.md), [text/scan](../scan.md), [text/show](../show.md), [text/xml/schema](schema.md).

<details class="doc-notes"><summary>Module notes</summary>

Generate native Cinch data declarations and typed XML codecs from XSD.

</details>

<details class="doc-synopsis" open><summary>Synopsis (2 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#v-cinch-literal">cinch-literal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cinch-literal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-generate-types">generate-types</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">generate-types</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-XmlSchema" title="text/xml/schema.XmlSchema">XmlSchema</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul>
</details>

# Values

<article class="doc-entry" id="v-cinch-literal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cinch-literal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-cinch-literal" title="Permalink">#</a><a href="/packages/stdlib/text/xml/code-gen/source/#L267" title="View source at line 267">Source</a></span></div>
<div class="doc-body">

Escape a string for native Cinch source generation.

</div>
</article>

<article class="doc-entry" id="v-generate-types">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">generate-types</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/schema/#t-XmlSchema" title="text/xml/schema.XmlSchema">XmlSchema</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-generate-types" title="Permalink">#</a><a href="/packages/stdlib/text/xml/code-gen/source/#L21" title="View source at line 21">Source</a></span></div>
<div class="doc-body">

Emit a source module suitable for a normal Cinch build.

</div>
</article>
