# data/ascii

ASCII-refined values and checked construction at text boundaries.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/ascii</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/ascii/source/">View source</a><a href="/packages/search/?q=%2Bdata/ascii">Search module</a><a href="/reference-sources/data/ascii.cinch" download="ascii.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/semigroup](../algebra/semigroup.md), [data/string](string.md).

<details class="doc-notes"><summary>Module notes</summary>

Data.Ascii: the ASCII string as a refinement (refinement types
design; decision D151).

`type Ascii = refine (s :: String) with Ascii s`: `Ascii` IS `String`
at runtime (the witness is `Prop`-erased, decision D31). The
predicate `Ascii` decides text values (`String`, and `Bytes` for the
buffer-level twin); over anything else it is refused naming the
predicate. `String` wraps its `Bytes` backing (decision D88), so the
decision procedure reads the bytes directly.

The total constructor `to-ascii` discharges at runtime through the
`Dec`/`decide` world and returns `Option`; the transparent
constructor `Ascii s w` takes the string and its witness.

The instance below is the container's own `<>` (string
concatenation, the transfer rule): the concatenation of ASCII
strings is ASCII (preserved), and concatenation is associative;
both checked sample-wise by the law layer.

</details>

<details class="doc-synopsis" open><summary>Synopsis (2 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Ascii">Ascii</a><code class="syn-sig"><span class="tok-keyword">type</span> <strong class="doc-decl-name tok-constructor">Ascii</strong> = { <span class="tok-variable">s</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> | <span class="tok-constructor">Ascii</span> <span class="tok-variable">s</span> }</code></li><li><a class="syn-name" href="#v-to">to</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/ascii/#t-Ascii" title="data/ascii.Ascii">Ascii</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Ascii">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">type</span> <strong class="doc-decl-name tok-constructor">Ascii</strong> = { <span class="tok-variable">s</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> | <span class="tok-constructor">Ascii</span> <span class="tok-variable">s</span> }</code><span class="doc-sig-links"><a href="#t-Ascii" title="Permalink">#</a><a href="/packages/stdlib/data/ascii/source/#L23" title="View source at line 23">Source</a></span></div>
</article>

# Values

<article class="doc-entry" id="v-to">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/ascii/#t-Ascii" title="data/ascii.Ascii">Ascii</a></code><span class="doc-sig-links"><a href="#v-to" title="Permalink">#</a><a href="/packages/stdlib/data/ascii/source/#L26" title="View source at line 26">Source</a></span></div>
<div class="doc-body">

The total constructor (refinement types design: the total API).

</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Semigroup_Ascii"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/semigroup/#c-Semigroup" title="algebra/semigroup.Semigroup">Semigroup</a> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> | <span class="tok-constructor">Ascii</span> <span class="tok-variable">r</span> }</code> <span class="doc-inst-meta">Explicit · <code>data/ascii.Semigroup_Ascii</code></span></li>
</ul>
