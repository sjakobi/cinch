# image/color

Color representations, conversion models and immutable palettes with first-nearest lookup.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import image/color</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/image/color/source/">View source</a><a href="/packages/search/?q=%2Bimage/color">Search module</a><a href="/reference-sources/image/color.cinch" download="color.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md).

<details class="doc-notes"><summary>Module notes</summary>

Pure color values, explicit conversion models and immutable palettes.
Standard representations retain raw channel widths and model identity.
Canonical observation yields premultiplied16-bit RGBA in wider machine words.
Conversion rounding, first palette ties and zero-alpha behavior are explicit.

</details>

<details class="doc-synopsis"><summary>Synopsis (58 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Color">Color</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Color</strong></code></li><li><a class="syn-name" href="#t-Kind">Kind</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Kind</strong></code></li><li><a class="syn-name" href="#t-Model">Model</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Model</strong></code></li><li><a class="syn-name" href="#t-Palette">Palette</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Palette</strong></code></li><li><a class="syn-name" href="#v-alpha16">alpha16</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">alpha16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code></li><li><a class="syn-name" href="#v-alpha16-components">alpha16-components</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">alpha16-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-alpha16-model">alpha16-model</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">alpha16-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code></li><li><a class="syn-name" href="#v-alpha8">alpha8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">alpha8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code></li><li><a class="syn-name" href="#v-alpha8-components">alpha8-components</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">alpha8-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-alpha8-model">alpha8-model</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">alpha8-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code></li><li><a class="syn-name" href="#v-black">black</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">black</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code></li><li><a class="syn-name" href="#v-cmyk">cmyk</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cmyk</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code></li><li><a class="syn-name" href="#v-cmyk-components">cmyk-components</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cmyk-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>)</code></li><li><a class="syn-name" href="#v-cmyk-model">cmyk-model</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cmyk-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code></li><li><a class="syn-name" href="#v-cmyk-to-rgb">cmyk-to-rgb</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cmyk-to-rgb</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>)</code></li><li><a class="syn-name" href="#v-color-opaque">color-opaque</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">color-opaque</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code></li><li><a class="syn-name" href="#v-convert">convert</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">convert</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code></li><li><a class="syn-name" href="#v-gray16">gray16</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gray16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code></li><li><a class="syn-name" href="#v-gray16-components">gray16-components</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gray16-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-gray16-model">gray16-model</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gray16-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code></li><li><a class="syn-name" href="#v-gray8">gray8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gray8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code></li><li><a class="syn-name" href="#v-gray8-components">gray8-components</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gray8-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-gray8-model">gray8-model</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gray8-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code></li><li><a class="syn-name" href="#v-kind">kind</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Kind" title="image/color.Kind">Kind</a></code></li><li><a class="syn-name" href="#v-model">model</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">model</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code></li><li><a class="syn-name" href="#v-model-kind">model-kind</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">model-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Kind" title="image/color.Kind">Kind</a></code></li><li><a class="syn-name" href="#v-model-total">model-total</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">model-total</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code></li><li><a class="syn-name" href="#v-nrgba16">nrgba16</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">nrgba16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code></li><li><a class="syn-name" href="#v-nrgba16-components">nrgba16-components</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">nrgba16-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>)</code></li><li><a class="syn-name" href="#v-nrgba16-model">nrgba16-model</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">nrgba16-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code></li><li><a class="syn-name" href="#v-nrgba8">nrgba8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">nrgba8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code></li><li><a class="syn-name" href="#v-nrgba8-components">nrgba8-components</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">nrgba8-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>)</code></li><li><a class="syn-name" href="#v-nrgba8-model">nrgba8-model</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">nrgba8-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code></li><li><a class="syn-name" href="#v-palette">palette</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">palette</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Palette" title="image/color.Palette">Palette</a></code></li><li><a class="syn-name" href="#v-palette-colors">palette-colors</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">palette-colors</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Palette" title="image/color.Palette">Palette</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code></li><li><a class="syn-name" href="#v-palette-convert">palette-convert</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">palette-convert</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Palette" title="image/color.Palette">Palette</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code></li><li><a class="syn-name" href="#v-palette-index">palette-index</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">palette-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Palette" title="image/color.Palette">Palette</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-palette-model">palette-model</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">palette-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Palette" title="image/color.Palette">Palette</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code></li><li><a class="syn-name" href="#v-rgb-to-cmyk">rgb-to-cmyk</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rgb-to-cmyk</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>)</code></li><li><a class="syn-name" href="#v-rgb-to-ycbcr">rgb-to-ycbcr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rgb-to-ycbcr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>)</code></li><li><a class="syn-name" href="#v-rgba">rgba</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rgba</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a>)</code></li><li><a class="syn-name" href="#v-rgba16">rgba16</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rgba16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code></li><li><a class="syn-name" href="#v-rgba16-components">rgba16-components</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rgba16-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>)</code></li><li><a class="syn-name" href="#v-rgba16-model">rgba16-model</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rgba16-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code></li><li><a class="syn-name" href="#v-rgba8">rgba8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rgba8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code></li><li><a class="syn-name" href="#v-rgba8-components">rgba8-components</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rgba8-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>)</code></li><li><a class="syn-name" href="#v-rgba8-model">rgba8-model</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rgba8-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code></li><li><a class="syn-name" href="#v-source">source</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">source</strong>: (<a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>)) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code></li><li><a class="syn-name" href="#v-transparent">transparent</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">transparent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code></li><li><a class="syn-name" href="#v-white">white</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">white</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code></li><li><a class="syn-name" href="#v-ycbcr">ycbcr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ycbcr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code></li><li><a class="syn-name" href="#v-ycbcr-components">ycbcr-components</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ycbcr-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>)</code></li><li><a class="syn-name" href="#v-ycbcr-model">ycbcr-model</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ycbcr-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code></li><li><a class="syn-name" href="#v-ycbcr-to-rgb">ycbcr-to-rgb</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ycbcr-to-rgb</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>)</code></li><li><a class="syn-name" href="#v-ycbcra">ycbcra</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ycbcra</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code></li><li><a class="syn-name" href="#v-ycbcra-base">ycbcra-base</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ycbcra-base</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code></li><li><a class="syn-name" href="#v-ycbcra-components">ycbcra-components</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ycbcra-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>)</code></li><li><a class="syn-name" href="#v-ycbcra-model">ycbcra-model</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ycbcra-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Color">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Color</strong></code><span class="doc-sig-links"><a href="#t-Color" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L60" title="View source at line 60">Source</a></span></div>
<div class="doc-body">

Opaque immutable color retaining its source identity and exact raw fields.

</div>
</article>

<article class="doc-entry" id="t-Kind">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Kind</strong></code><span class="doc-sig-links"><a href="#t-Kind" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L33" title="View source at line 33">Source</a></span></div>
<div class="doc-body">

Observable identity of each standard representation or custom channel source.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Rgba8Kind"><code><strong class="tok-constructor">Rgba8Kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Kind" title="image/color.Kind">Kind</a></code><div class="doc-child-prose">The premultiplied8-bit red, green, blue and alpha representation.</div></li><li id="k-Rgba16Kind"><code><strong class="tok-constructor">Rgba16Kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Kind" title="image/color.Kind">Kind</a></code><div class="doc-child-prose">The premultiplied16-bit red, green, blue and alpha representation.</div></li><li id="k-Nrgba8Kind"><code><strong class="tok-constructor">Nrgba8Kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Kind" title="image/color.Kind">Kind</a></code><div class="doc-child-prose">The straight8-bit red, green, blue and alpha representation.</div></li><li id="k-Nrgba16Kind"><code><strong class="tok-constructor">Nrgba16Kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Kind" title="image/color.Kind">Kind</a></code><div class="doc-child-prose">The straight16-bit red, green, blue and alpha representation.</div></li><li id="k-Alpha8Kind"><code><strong class="tok-constructor">Alpha8Kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Kind" title="image/color.Kind">Kind</a></code><div class="doc-child-prose">The 8-bit alpha representation.</div></li><li id="k-Alpha16Kind"><code><strong class="tok-constructor">Alpha16Kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Kind" title="image/color.Kind">Kind</a></code><div class="doc-child-prose">The 16-bit alpha representation.</div></li><li id="k-Gray8Kind"><code><strong class="tok-constructor">Gray8Kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Kind" title="image/color.Kind">Kind</a></code><div class="doc-child-prose">The opaque8-bit gray representation.</div></li><li id="k-Gray16Kind"><code><strong class="tok-constructor">Gray16Kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Kind" title="image/color.Kind">Kind</a></code><div class="doc-child-prose">The opaque16-bit gray representation.</div></li><li id="k-YcbcrKind"><code><strong class="tok-constructor">YcbcrKind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Kind" title="image/color.Kind">Kind</a></code><div class="doc-child-prose">The opaque8-bit luma and chroma representation.</div></li><li id="k-YcbcraKind"><code><strong class="tok-constructor">YcbcraKind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Kind" title="image/color.Kind">Kind</a></code><div class="doc-child-prose">The straight8-bit luma, chroma and alpha representation.</div></li><li id="k-CmykKind"><code><strong class="tok-constructor">CmykKind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Kind" title="image/color.Kind">Kind</a></code><div class="doc-child-prose">The opaque8-bit cyan, magenta, yellow and black representation.</div></li><li id="k-RgbaSourceKind"><code><strong class="tok-constructor">RgbaSourceKind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Kind" title="image/color.Kind">Kind</a></code><div class="doc-child-prose">A caller-supplied pure source of canonical premultiplied channels.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Model">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Model</strong></code><span class="doc-sig-links"><a href="#t-Model" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L67" title="View source at line 67">Source</a></span></div>
<div class="doc-body">

Explicit pure conversion capability with optional output for absent conversions.

</div>
</article>

<article class="doc-entry" id="t-Palette">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Palette</strong></code><span class="doc-sig-links"><a href="#t-Palette" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L76" title="View source at line 76">Source</a></span></div>
<div class="doc-body">

An immutable sequence; construction and observation preserve color identities.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Palette"><code><strong class="tok-constructor">Palette</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Palette" title="image/color.Palette">Palette</a></code><div class="doc-child-prose">Private sequence storage shared without mutable byte buffers.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-alpha16">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">alpha16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code><span class="doc-sig-links"><a href="#v-alpha16" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L191" title="View source at line 191">Source</a></span></div>
<div class="doc-body">

Construct 16-bit alpha; raw channels are retained without alpha clamping.

</div>
</article>

<article class="doc-entry" id="v-alpha16-components">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">alpha16-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-alpha16-components" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L195" title="View source at line 195">Source</a></span></div>
<div class="doc-body">

Observe exact raw alpha16 fields, returning absent for other representations.

</div>
</article>

<article class="doc-entry" id="v-alpha16-model">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">alpha16-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code><span class="doc-sig-links"><a href="#v-alpha16-model" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L201" title="View source at line 201">Source</a></span></div>
<div class="doc-body">

Convert to the alpha16 representation; already matching values retain their fields.

</div>
</article>

<article class="doc-entry" id="v-alpha8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">alpha8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code><span class="doc-sig-links"><a href="#v-alpha8" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L177" title="View source at line 177">Source</a></span></div>
<div class="doc-body">

Construct 8-bit alpha; raw channels are retained without alpha clamping.

</div>
</article>

<article class="doc-entry" id="v-alpha8-components">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">alpha8-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-alpha8-components" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L181" title="View source at line 181">Source</a></span></div>
<div class="doc-body">

Observe exact raw alpha8 fields, returning absent for other representations.

</div>
</article>

<article class="doc-entry" id="v-alpha8-model">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">alpha8-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code><span class="doc-sig-links"><a href="#v-alpha8-model" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L187" title="View source at line 187">Source</a></span></div>
<div class="doc-body">

Convert to the alpha8 representation; already matching values retain their fields.

</div>
</article>

<article class="doc-entry" id="v-black">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">black</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code><span class="doc-sig-links"><a href="#v-black" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L281" title="View source at line 281">Source</a></span></div>
<div class="doc-body">

Preserve the conventional opaque black grayscale representation.

</div>
</article>

<article class="doc-entry" id="v-cmyk">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cmyk</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code><span class="doc-sig-links"><a href="#v-cmyk" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L261" title="View source at line 261">Source</a></span></div>
<div class="doc-body">

Construct opaque8-bit cyan, magenta, yellow and black; raw channels are retained without alpha clamping.

</div>
</article>

<article class="doc-entry" id="v-cmyk-components">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cmyk-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>)</code><span class="doc-sig-links"><a href="#v-cmyk-components" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L265" title="View source at line 265">Source</a></span></div>
<div class="doc-body">

Observe exact raw cmyk fields, returning absent for other representations.

</div>
</article>

<article class="doc-entry" id="v-cmyk-model">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cmyk-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code><span class="doc-sig-links"><a href="#v-cmyk-model" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L271" title="View source at line 271">Source</a></span></div>
<div class="doc-body">

Convert to the cmyk representation; already matching values retain their fields.

</div>
</article>

<article class="doc-entry" id="v-cmyk-to-rgb">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cmyk-to-rgb</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>)</code><span class="doc-sig-links"><a href="#v-cmyk-to-rgb" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L379" title="View source at line 379">Source</a></span></div>
<div class="doc-body">

Convert8-bit ink channels through16-bit products before reducing precision.

</div>
</article>

<article class="doc-entry" id="v-color-opaque">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">color-opaque</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code><span class="doc-sig-links"><a href="#v-color-opaque" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L293" title="View source at line 293">Source</a></span></div>
<div class="doc-body">

Preserve the full-alpha-only representation of opacity.

</div>
</article>

<article class="doc-entry" id="v-convert">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">convert</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code><span class="doc-sig-links"><a href="#v-convert" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L309" title="View source at line 309">Source</a></span></div>
<div class="doc-body">

Dispatch an explicit conversion without adding mutable state or hidden registration.

</div>
</article>

<article class="doc-entry" id="v-gray16">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gray16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code><span class="doc-sig-links"><a href="#v-gray16" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L219" title="View source at line 219">Source</a></span></div>
<div class="doc-body">

Construct opaque16-bit gray; raw channels are retained without alpha clamping.

</div>
</article>

<article class="doc-entry" id="v-gray16-components">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gray16-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-gray16-components" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L223" title="View source at line 223">Source</a></span></div>
<div class="doc-body">

Observe exact raw gray16 fields, returning absent for other representations.

</div>
</article>

<article class="doc-entry" id="v-gray16-model">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gray16-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code><span class="doc-sig-links"><a href="#v-gray16-model" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L229" title="View source at line 229">Source</a></span></div>
<div class="doc-body">

Convert to the gray16 representation; already matching values retain their fields.

</div>
</article>

<article class="doc-entry" id="v-gray8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gray8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code><span class="doc-sig-links"><a href="#v-gray8" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L205" title="View source at line 205">Source</a></span></div>
<div class="doc-body">

Construct opaque8-bit gray; raw channels are retained without alpha clamping.

</div>
</article>

<article class="doc-entry" id="v-gray8-components">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gray8-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-gray8-components" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L209" title="View source at line 209">Source</a></span></div>
<div class="doc-body">

Observe exact raw gray8 fields, returning absent for other representations.

</div>
</article>

<article class="doc-entry" id="v-gray8-model">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gray8-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code><span class="doc-sig-links"><a href="#v-gray8-model" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L215" title="View source at line 215">Source</a></span></div>
<div class="doc-body">

Convert to the gray8 representation; already matching values retain their fields.

</div>
</article>

<article class="doc-entry" id="v-kind">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Kind" title="image/color.Kind">Kind</a></code><span class="doc-sig-links"><a href="#v-kind" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L97" title="View source at line 97">Source</a></span></div>
<div class="doc-body">

Observe the retained representation without forcing a custom channel callback.

</div>
</article>

<article class="doc-entry" id="v-model">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">model</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code><span class="doc-sig-links"><a href="#v-model" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L297" title="View source at line 297">Source</a></span></div>
<div class="doc-body">

Retain a pure model callback including its possible absent result.

</div>
</article>

<article class="doc-entry" id="v-model-kind">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">model-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Kind" title="image/color.Kind">Kind</a></code><span class="doc-sig-links"><a href="#v-model-kind" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L305" title="View source at line 305">Source</a></span></div>
<div class="doc-body">

Observe a standard target kind; callbacks and palettes have no standard target tag.

</div>
</article>

<article class="doc-entry" id="v-model-total">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">model-total</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code><span class="doc-sig-links"><a href="#v-model-total" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L301" title="View source at line 301">Source</a></span></div>
<div class="doc-body">

Retain a total pure model callback, wrapping its returned color as present.

</div>
</article>

<article class="doc-entry" id="v-nrgba16">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">nrgba16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code><span class="doc-sig-links"><a href="#v-nrgba16" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L163" title="View source at line 163">Source</a></span></div>
<div class="doc-body">

Construct straight16-bit red, green, blue and alpha; raw channels are retained without alpha clamping.

</div>
</article>

<article class="doc-entry" id="v-nrgba16-components">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">nrgba16-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>)</code><span class="doc-sig-links"><a href="#v-nrgba16-components" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L167" title="View source at line 167">Source</a></span></div>
<div class="doc-body">

Observe exact raw nrgba16 fields, returning absent for other representations.

</div>
</article>

<article class="doc-entry" id="v-nrgba16-model">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">nrgba16-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code><span class="doc-sig-links"><a href="#v-nrgba16-model" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L173" title="View source at line 173">Source</a></span></div>
<div class="doc-body">

Convert to the nrgba16 representation; already matching values retain their fields.

</div>
</article>

<article class="doc-entry" id="v-nrgba8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">nrgba8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code><span class="doc-sig-links"><a href="#v-nrgba8" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L149" title="View source at line 149">Source</a></span></div>
<div class="doc-body">

Construct straight8-bit red, green, blue and alpha; raw channels are retained without alpha clamping.

</div>
</article>

<article class="doc-entry" id="v-nrgba8-components">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">nrgba8-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>)</code><span class="doc-sig-links"><a href="#v-nrgba8-components" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L153" title="View source at line 153">Source</a></span></div>
<div class="doc-body">

Observe exact raw nrgba8 fields, returning absent for other representations.

</div>
</article>

<article class="doc-entry" id="v-nrgba8-model">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">nrgba8-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code><span class="doc-sig-links"><a href="#v-nrgba8-model" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L159" title="View source at line 159">Source</a></span></div>
<div class="doc-body">

Convert to the nrgba8 representation; already matching values retain their fields.

</div>
</article>

<article class="doc-entry" id="v-palette">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">palette</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Palette" title="image/color.Palette">Palette</a></code><span class="doc-sig-links"><a href="#v-palette" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L383" title="View source at line 383">Source</a></span></div>
<div class="doc-body">

Capture an immutable color sequence, including an explicit empty palette.

</div>
</article>

<article class="doc-entry" id="v-palette-colors">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">palette-colors</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Palette" title="image/color.Palette">Palette</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code><span class="doc-sig-links"><a href="#v-palette-colors" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L387" title="View source at line 387">Source</a></span></div>
<div class="doc-body">

Observe the same immutable color values in their original order.

</div>
</article>

<article class="doc-entry" id="v-palette-convert">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">palette-convert</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Palette" title="image/color.Palette">Palette</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code><span class="doc-sig-links"><a href="#v-palette-convert" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L402" title="View source at line 402">Source</a></span></div>
<div class="doc-body">

Return the original nearest color, with absence for an empty palette.

</div>
</article>

<article class="doc-entry" id="v-palette-index">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">palette-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Palette" title="image/color.Palette">Palette</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-palette-index" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L395" title="View source at line 395">Source</a></span></div>
<div class="doc-body">

Return the first nearest index using all four premultiplied channels; empty is zero.

</div>
</article>

<article class="doc-entry" id="v-palette-model">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">palette-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Palette" title="image/color.Palette">Palette</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code><span class="doc-sig-links"><a href="#v-palette-model" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L391" title="View source at line 391">Source</a></span></div>
<div class="doc-body">

Treat a palette as an explicit model; empty conversion remains absent.

</div>
</article>

<article class="doc-entry" id="v-rgb-to-cmyk">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rgb-to-cmyk</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>)</code><span class="doc-sig-links"><a href="#v-rgb-to-cmyk" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L375" title="View source at line 375">Source</a></span></div>
<div class="doc-body">

Convert an8-bit RGB triple with the explicit all-black singularity.

</div>
</article>

<article class="doc-entry" id="v-rgb-to-ycbcr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rgb-to-ycbcr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>)</code><span class="doc-sig-links"><a href="#v-rgb-to-ycbcr" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L367" title="View source at line 367">Source</a></span></div>
<div class="doc-body">

Convert an8-bit RGB triple with exact fixed-point luma/chroma rounding.

</div>
</article>

<article class="doc-entry" id="v-rgba">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rgba</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a>)</code><span class="doc-sig-links"><a href="#v-rgba" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L316" title="View source at line 316">Source</a></span></div>
<div class="doc-body">

Observe sixteen-bit premultiplied channels widened for multiplication without overflow.

</div>
</article>

<article class="doc-entry" id="v-rgba16">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rgba16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code><span class="doc-sig-links"><a href="#v-rgba16" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L135" title="View source at line 135">Source</a></span></div>
<div class="doc-body">

Construct premultiplied16-bit red, green, blue and alpha; raw channels are retained without alpha clamping.

</div>
</article>

<article class="doc-entry" id="v-rgba16-components">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rgba16-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>)</code><span class="doc-sig-links"><a href="#v-rgba16-components" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L139" title="View source at line 139">Source</a></span></div>
<div class="doc-body">

Observe exact raw rgba16 fields, returning absent for other representations.

</div>
</article>

<article class="doc-entry" id="v-rgba16-model">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rgba16-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code><span class="doc-sig-links"><a href="#v-rgba16-model" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L145" title="View source at line 145">Source</a></span></div>
<div class="doc-body">

Convert to the rgba16 representation; already matching values retain their fields.

</div>
</article>

<article class="doc-entry" id="v-rgba8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rgba8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code><span class="doc-sig-links"><a href="#v-rgba8" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L121" title="View source at line 121">Source</a></span></div>
<div class="doc-body">

Construct premultiplied8-bit red, green, blue and alpha; raw channels are retained without alpha clamping.

</div>
</article>

<article class="doc-entry" id="v-rgba8-components">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rgba8-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>)</code><span class="doc-sig-links"><a href="#v-rgba8-components" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L125" title="View source at line 125">Source</a></span></div>
<div class="doc-body">

Observe exact raw rgba8 fields, returning absent for other representations.

</div>
</article>

<article class="doc-entry" id="v-rgba8-model">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rgba8-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code><span class="doc-sig-links"><a href="#v-rgba8-model" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L131" title="View source at line 131">Source</a></span></div>
<div class="doc-body">

Convert to the rgba8 representation; already matching values retain their fields.

</div>
</article>

<article class="doc-entry" id="v-source">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">source</strong>: (<a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>)) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code><span class="doc-sig-links"><a href="#v-source" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L101" title="View source at line 101">Source</a></span></div>
<div class="doc-body">

Retain a pure callback; channels are sixteen-bit premultiplied values, not copied eagerly.

</div>
</article>

<article class="doc-entry" id="v-transparent">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">transparent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code><span class="doc-sig-links"><a href="#v-transparent" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L289" title="View source at line 289">Source</a></span></div>
<div class="doc-body">

Preserve the zero-alpha-only representation of transparency.

</div>
</article>

<article class="doc-entry" id="v-white">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">white</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code><span class="doc-sig-links"><a href="#v-white" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L285" title="View source at line 285">Source</a></span></div>
<div class="doc-body">

Preserve the conventional opaque white grayscale representation.

</div>
</article>

<article class="doc-entry" id="v-ycbcr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ycbcr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code><span class="doc-sig-links"><a href="#v-ycbcr" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L233" title="View source at line 233">Source</a></span></div>
<div class="doc-body">

Construct opaque8-bit luma and chroma; raw channels are retained without alpha clamping.

</div>
</article>

<article class="doc-entry" id="v-ycbcr-components">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ycbcr-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>)</code><span class="doc-sig-links"><a href="#v-ycbcr-components" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L237" title="View source at line 237">Source</a></span></div>
<div class="doc-body">

Observe exact raw ycbcr fields, returning absent for other representations.

</div>
</article>

<article class="doc-entry" id="v-ycbcr-model">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ycbcr-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code><span class="doc-sig-links"><a href="#v-ycbcr-model" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L243" title="View source at line 243">Source</a></span></div>
<div class="doc-body">

Convert to the ycbcr representation; already matching values retain their fields.

</div>
</article>

<article class="doc-entry" id="v-ycbcr-to-rgb">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ycbcr-to-rgb</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>)</code><span class="doc-sig-links"><a href="#v-ycbcr-to-rgb" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L371" title="View source at line 371">Source</a></span></div>
<div class="doc-body">

Convert an8-bit luma/chroma triple with saturated channels and y-dependent rounding.

</div>
</article>

<article class="doc-entry" id="v-ycbcra">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ycbcra</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code><span class="doc-sig-links"><a href="#v-ycbcra" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L247" title="View source at line 247">Source</a></span></div>
<div class="doc-body">

Construct straight8-bit luma, chroma and alpha; raw channels are retained without alpha clamping.

</div>
</article>

<article class="doc-entry" id="v-ycbcra-base">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ycbcra-base</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a></code><span class="doc-sig-links"><a href="#v-ycbcra-base" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L275" title="View source at line 275">Source</a></span></div>
<div class="doc-body">

Observe the embedded luma/chroma value without changing the independent alpha channel.

</div>
</article>

<article class="doc-entry" id="v-ycbcra-components">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ycbcra-components</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Color" title="image/color.Color">Color</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>)</code><span class="doc-sig-links"><a href="#v-ycbcra-components" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L251" title="View source at line 251">Source</a></span></div>
<div class="doc-body">

Observe exact raw ycbcra fields, returning absent for other representations.

</div>
</article>

<article class="doc-entry" id="v-ycbcra-model">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ycbcra-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/color/#t-Model" title="image/color.Model">Model</a></code><span class="doc-sig-links"><a href="#v-ycbcra-model" title="Permalink">#</a><a href="/packages/stdlib/image/color/source/#L257" title="View source at line 257">Source</a></span></div>
<div class="doc-body">

Convert to the ycbcra representation; already matching values retain their fields.

</div>
</article>
