# image/color/palette

Immutable factories for the ordered 256-color Plan 9 and 216-color WebSafe palettes.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import image/color/palette</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/image/color/palette/source/">View source</a><a href="/packages/search/?q=%2Bimage/color/palette">Search module</a><a href="/reference-sources/image/color/palette.cinch" download="palette.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/core](../../data/core.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [image/color](../color.md).

<details class="doc-notes"><summary>Module notes</summary>

Construct immutable fixed color palettes in their exact published order.

</details>

<details class="doc-synopsis" open><summary>Synopsis (2 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#v-palette-plan9">palette-plan9</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">palette-plan9</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Palette" title="image/color.Palette">Palette</a></code></li><li><a class="syn-name" href="#v-palette-web-safe">palette-web-safe</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">palette-web-safe</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Palette" title="image/color.Palette">Palette</a></code></li></ul>
</details>

# Values

<article class="doc-entry" id="v-palette-plan9">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">palette-plan9</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Palette" title="image/color.Palette">Palette</a></code><span class="doc-sig-links"><a href="#v-palette-plan9" title="Permalink">#</a><a href="/packages/stdlib/image/color/palette/source/#L12" title="View source at line 12">Source</a></span></div>
<div class="doc-body">

Return all256 Plan9 colors as opaque RGBA8 values in palette order.

</div>
</article>

<article class="doc-entry" id="v-palette-web-safe">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">palette-web-safe</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Palette" title="image/color.Palette">Palette</a></code><span class="doc-sig-links"><a href="#v-palette-web-safe" title="Permalink">#</a><a href="/packages/stdlib/image/color/palette/source/#L16" title="View source at line 16">Source</a></span></div>
<div class="doc-body">

Return all216 web-safe colors as opaque RGBA8 values in palette order.

</div>
</article>
