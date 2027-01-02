# text/json/binary32

Exact decimal rounding and shortest finite binary32 JSON coefficients, with preserved signed zero and midpoint comparisons.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/json/binary32</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/json/binary32/source/">View source</a><a href="/packages/search/?q=%2Btext/json/binary32">Search module</a><a href="/reference-sources/text/json/binary32.cinch" download="binary32.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/bytes-builder](../../data/bytes-builder.md), [data/bytes/word](../../data/bytes/word.md), [data/int](../../data/int.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/string](../../data/string.md), [data/wide](../../data/wide.md).

<details class="doc-synopsis" open><summary>Synopsis (2 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#v-from-decimal">from-decimal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-decimal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a></code></li><li><a class="syn-name" href="#v-to-decimal">to-decimal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-decimal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul>
</details>

# Values

<article class="doc-entry" id="v-from-decimal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-decimal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a></code><span class="doc-sig-links"><a href="#v-from-decimal" title="Permalink">#</a><a href="/packages/stdlib/text/json/binary32/source/#L126" title="View source at line 126">Source</a></span></div>
<div class="doc-body">

Round a validated nonempty JSON decimal exactly to binary32, including signed underflow and overflow.

</div>
</article>

<article class="doc-entry" id="v-to-decimal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-decimal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-to-decimal" title="Permalink">#</a><a href="/packages/stdlib/text/json/binary32/source/#L496" title="View source at line 496">Source</a></span></div>
<div class="doc-body">

Format a finite binary32 as its shortest exact JSON decimal, preserving negative zero, using standalone Dragonbox.

</div>
</article>
