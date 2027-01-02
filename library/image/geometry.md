# image/geometry

Signed 2D points, half-open rectangles, sub-raster clipping, and alpha-mask helpers with standard 2D image geometry contracts.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import image/geometry</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/image/geometry/source/">View source</a><a href="/packages/search/?q=%2Bimage/geometry">Search module</a><a href="/reference-sources/image/geometry.cinch" download="geometry.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/int](../data/int.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/string](../data/string.md), [image/raster](raster.md), [relation/eq](../relation/eq.md), [text/show](../text/show.md).

<details class="doc-notes"><summary>Module notes</summary>

Image geometry and bounded sub-image views: signed 2D points, half-open
rectangles, sub-raster clipping, and alpha-mask helpers with standard 2D
image geometry contracts. Every declaration is pure and immutable.

</details>

<details class="doc-synopsis"><summary>Synopsis (42 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Point">Point</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Point</strong></code></li><li><a class="syn-name" href="#t-Rectangle">Rectangle</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Rectangle</strong></code></li><li><a class="syn-name" href="#t-SubRaster">SubRaster</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SubRaster</strong></code></li><li><a class="syn-name" href="#v-point-add">point-add</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">point-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a></code></li><li><a class="syn-name" href="#v-point-div">point-div</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">point-div</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a></code></li><li><a class="syn-name" href="#v-point-eq">point-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">point-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-point-in">point-in</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">point-in</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-point-mod">point-mod</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">point-mod</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a></code></li><li><a class="syn-name" href="#v-point-mul">point-mul</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">point-mul</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a></code></li><li><a class="syn-name" href="#v-point-string">point-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">point-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-point-sub">point-sub</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">point-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a></code></li><li><a class="syn-name" href="#v-point-x">point-x</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">point-x</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code></li><li><a class="syn-name" href="#v-point-y">point-y</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">point-y</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code></li><li><a class="syn-name" href="#v-point-zero">point-zero</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">point-zero</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a></code></li><li><a class="syn-name" href="#v-pt">pt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a></code></li><li><a class="syn-name" href="#v-raster-alpha-at">raster-alpha-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raster-alpha-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-raster-bounds">raster-bounds</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raster-bounds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code></li><li><a class="syn-name" href="#v-rect">rect</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rect</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code></li><li><a class="syn-name" href="#v-rect-add">rect-add</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rect-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code></li><li><a class="syn-name" href="#v-rect-bounds">rect-bounds</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rect-bounds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code></li><li><a class="syn-name" href="#v-rect-canon">rect-canon</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rect-canon</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code></li><li><a class="syn-name" href="#v-rect-dx">rect-dx</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rect-dx</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code></li><li><a class="syn-name" href="#v-rect-dy">rect-dy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rect-dy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code></li><li><a class="syn-name" href="#v-rect-empty">rect-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rect-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-rect-eq">rect-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rect-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-rect-in">rect-in</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rect-in</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-rect-inset">rect-inset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rect-inset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code></li><li><a class="syn-name" href="#v-rect-intersect">rect-intersect</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rect-intersect</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code></li><li><a class="syn-name" href="#v-rect-max">rect-max</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rect-max</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a></code></li><li><a class="syn-name" href="#v-rect-min">rect-min</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rect-min</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a></code></li><li><a class="syn-name" href="#v-rect-overlaps">rect-overlaps</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rect-overlaps</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-rect-size">rect-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rect-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a></code></li><li><a class="syn-name" href="#v-rect-string">rect-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rect-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-rect-sub">rect-sub</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rect-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code></li><li><a class="syn-name" href="#v-rect-union">rect-union</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rect-union</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code></li><li><a class="syn-name" href="#v-rect-zero">rect-zero</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rect-zero</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code></li><li><a class="syn-name" href="#v-sub-raster">sub-raster</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-raster</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-SubRaster" title="image/geometry.SubRaster">SubRaster</a></code></li><li><a class="syn-name" href="#v-sub-raster-bounds">sub-raster-bounds</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-raster-bounds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-SubRaster" title="image/geometry.SubRaster">SubRaster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code></li><li><a class="syn-name" href="#v-sub-raster-pixel">sub-raster-pixel</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-raster-pixel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-SubRaster" title="image/geometry.SubRaster">SubRaster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code></li><li><a class="syn-name" href="#v-sub-raster-to-raster">sub-raster-to-raster</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub-raster-to-raster</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-SubRaster" title="image/geometry.SubRaster">SubRaster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code></li><li><a class="syn-name" href="#v-to-alpha16">to-alpha16</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-alpha16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code></li><li><a class="syn-name" href="#v-to-alpha8">to-alpha8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-alpha8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Point">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Point</strong></code><span class="doc-sig-links"><a href="#t-Point" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L37" title="View source at line 37">Source</a></span></div>
<div class="doc-body">

A 2D signed coordinate pair `(X, Y)`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Point"><code><strong class="tok-constructor">Point</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a></code><div class="doc-child-prose">Construct a point from its x and y coordinates.</div></li></ul></div>
<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/image/geometry/#instances">image/geometry</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-Rectangle">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Rectangle</strong></code><span class="doc-sig-links"><a href="#t-Rectangle" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L105" title="View source at line 105">Source</a></span></div>
<div class="doc-body">

A half-open 2D rectangle `[Min, Max)` with signed integer coordinates.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Rectangle"><code><strong class="tok-constructor">Rectangle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code><div class="doc-child-prose">Construct a rectangle from its minimum and maximum corners.</div></li></ul></div>
<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/image/geometry/#instances">image/geometry</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-SubRaster">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SubRaster</strong></code><span class="doc-sig-links"><a href="#t-SubRaster" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L228" title="View source at line 228">Source</a></span></div>
<div class="doc-body">

A bounded sub-image view sharing an underlying `Raster` without copying pixels.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SubRaster"><code><strong class="tok-constructor">SubRaster</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-SubRaster" title="image/geometry.SubRaster">SubRaster</a></code><div class="doc-child-prose">Backing raster and clipped bounds rectangle.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-point-add">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">point-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a></code><span class="doc-sig-links"><a href="#v-point-add" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L58" title="View source at line 58">Source</a></span></div>
<div class="doc-body">

Vector sum `p + q`.

</div>
</article>

<article class="doc-entry" id="v-point-div">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">point-div</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a></code><span class="doc-sig-links"><a href="#v-point-div" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L70" title="View source at line 70">Source</a></span></div>
<div class="doc-body">

Divide a point's coordinates by `k` (truncating toward zero; dividing by 0 yields `(0, 0)`).

</div>
</article>

<article class="doc-entry" id="v-point-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">point-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-point-eq" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L74" title="View source at line 74">Source</a></span></div>
<div class="doc-body">

Structural equality of points.

</div>
</article>

<article class="doc-entry" id="v-point-in">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">point-in</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-point-in" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L88" title="View source at line 88">Source</a></span></div>
<div class="doc-body">

Whether `p` lies inside the half-open rectangle `r` (`Min.X <= X < Max.X` and `Min.Y <= Y < Max.Y`).

</div>
</article>

<article class="doc-entry" id="v-point-mod">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">point-mod</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a></code><span class="doc-sig-links"><a href="#v-point-mod" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L93" title="View source at line 93">Source</a></span></div>
<div class="doc-body">

Wrap `p` into the non-empty rectangle `r` modulo its width and height (periodic wrapping).

</div>
</article>

<article class="doc-entry" id="v-point-mul">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">point-mul</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a></code><span class="doc-sig-links"><a href="#v-point-mul" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L66" title="View source at line 66">Source</a></span></div>
<div class="doc-body">

Scale a point by an integer factor `k`.

</div>
</article>

<article class="doc-entry" id="v-point-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">point-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-point-string" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L83" title="View source at line 83">Source</a></span></div>
<div class="doc-body">

Render a point as `(x,y)` in canonical coordinate notation.

</div>
</article>

<article class="doc-entry" id="v-point-sub">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">point-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a></code><span class="doc-sig-links"><a href="#v-point-sub" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L62" title="View source at line 62">Source</a></span></div>
<div class="doc-body">

Vector difference `p - q`.

</div>
</article>

<article class="doc-entry" id="v-point-x">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">point-x</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code><span class="doc-sig-links"><a href="#v-point-x" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L50" title="View source at line 50">Source</a></span></div>
<div class="doc-body">

The horizontal coordinate of a point.

</div>
</article>

<article class="doc-entry" id="v-point-y">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">point-y</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code><span class="doc-sig-links"><a href="#v-point-y" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L54" title="View source at line 54">Source</a></span></div>
<div class="doc-body">

The vertical coordinate of a point.

</div>
</article>

<article class="doc-entry" id="v-point-zero">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">point-zero</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a></code><span class="doc-sig-links"><a href="#v-point-zero" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L46" title="View source at line 46">Source</a></span></div>
<div class="doc-body">

The origin point `(0, 0)`.

</div>
</article>

<article class="doc-entry" id="v-pt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a></code><span class="doc-sig-links"><a href="#v-pt" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L42" title="View source at line 42">Source</a></span></div>
<div class="doc-body">

Shorthand constructor for `Point`.

</div>
</article>

<article class="doc-entry" id="v-raster-alpha-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raster-alpha-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-raster-alpha-at" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L325" title="View source at line 325">Source</a></span></div>
<div class="doc-body">

Query the 16-bit alpha value at `(x, y)` (0 outside bounds).

</div>
</article>

<article class="doc-entry" id="v-raster-bounds">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raster-bounds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code><span class="doc-sig-links"><a href="#v-raster-bounds" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L224" title="View source at line 224">Source</a></span></div>
<div class="doc-body">

The bounding rectangle `[0, width) x [0, height)` of a `Raster`.

</div>
</article>

<article class="doc-entry" id="v-rect">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rect</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code><span class="doc-sig-links"><a href="#v-rect" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L110" title="View source at line 110">Source</a></span></div>
<div class="doc-body">

Construct a canonical rectangle from `(x0, y0, x1, y1)`, swapping inverted axes.

</div>
</article>

<article class="doc-entry" id="v-rect-add">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rect-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code><span class="doc-sig-links"><a href="#v-rect-add" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L147" title="View source at line 147">Source</a></span></div>
<div class="doc-body">

Translate a rectangle by point `p`.

</div>
</article>

<article class="doc-entry" id="v-rect-bounds">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rect-bounds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code><span class="doc-sig-links"><a href="#v-rect-bounds" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L215" title="View source at line 215">Source</a></span></div>
<div class="doc-body">

Identity bounds helper for `Rectangle`.

</div>
</article>

<article class="doc-entry" id="v-rect-canon">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rect-canon</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code><span class="doc-sig-links"><a href="#v-rect-canon" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L211" title="View source at line 211">Source</a></span></div>
<div class="doc-body">

Canonical version of `r` with `Min <= Max` on both axes.

</div>
</article>

<article class="doc-entry" id="v-rect-dx">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rect-dx</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code><span class="doc-sig-links"><a href="#v-rect-dx" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L131" title="View source at line 131">Source</a></span></div>
<div class="doc-body">

Width `Max.X - Min.X`.

</div>
</article>

<article class="doc-entry" id="v-rect-dy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rect-dy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code><span class="doc-sig-links"><a href="#v-rect-dy" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L135" title="View source at line 135">Source</a></span></div>
<div class="doc-body">

Height `Max.Y - Min.Y`.

</div>
</article>

<article class="doc-entry" id="v-rect-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rect-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-rect-empty" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L143" title="View source at line 143">Source</a></span></div>
<div class="doc-body">

Whether a rectangle contains no points (`Min.X >= Max.X || Min.Y >= Max.Y`).

</div>
</article>

<article class="doc-entry" id="v-rect-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rect-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-rect-eq" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L183" title="View source at line 183">Source</a></span></div>
<div class="doc-body">

Whether `r` and `s` represent the same point set (all empty rectangles are equal).

</div>
</article>

<article class="doc-entry" id="v-rect-in">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rect-in</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-rect-in" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L203" title="View source at line 203">Source</a></span></div>
<div class="doc-body">

Whether every point of `r` is also in `s` (an empty `r` is in every `s`).

</div>
</article>

<article class="doc-entry" id="v-rect-inset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rect-inset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code><span class="doc-sig-links"><a href="#v-rect-inset" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L155" title="View source at line 155">Source</a></span></div>
<div class="doc-body">

Inset a rectangle on all four sides by `n` (negative `n` expands). Collapses to midpoint when width/height < 2*n.

</div>
</article>

<article class="doc-entry" id="v-rect-intersect">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rect-intersect</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code><span class="doc-sig-links"><a href="#v-rect-intersect" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L164" title="View source at line 164">Source</a></span></div>
<div class="doc-body">

Largest rectangle contained by both `r` and `s`, or `rect-zero` if disjoint.

</div>
</article>

<article class="doc-entry" id="v-rect-max">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rect-max</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a></code><span class="doc-sig-links"><a href="#v-rect-max" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L127" title="View source at line 127">Source</a></span></div>
<div class="doc-body">

Maximum corner of a rectangle.

</div>
</article>

<article class="doc-entry" id="v-rect-min">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rect-min</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a></code><span class="doc-sig-links"><a href="#v-rect-min" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L123" title="View source at line 123">Source</a></span></div>
<div class="doc-body">

Minimum corner of a rectangle.

</div>
</article>

<article class="doc-entry" id="v-rect-overlaps">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rect-overlaps</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-rect-overlaps" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L195" title="View source at line 195">Source</a></span></div>
<div class="doc-body">

Whether `r` and `s` share a non-empty intersection.

</div>
</article>

<article class="doc-entry" id="v-rect-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rect-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a></code><span class="doc-sig-links"><a href="#v-rect-size" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L139" title="View source at line 139">Source</a></span></div>
<div class="doc-body">

Size `(Dx, Dy)` as a `Point`.

</div>
</article>

<article class="doc-entry" id="v-rect-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rect-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-rect-string" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L219" title="View source at line 219">Source</a></span></div>
<div class="doc-body">

Render a rectangle as `(x0,y0)-(x1,y1)`.

</div>
</article>

<article class="doc-entry" id="v-rect-sub">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rect-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code><span class="doc-sig-links"><a href="#v-rect-sub" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L151" title="View source at line 151">Source</a></span></div>
<div class="doc-body">

Translate a rectangle by `-p`.

</div>
</article>

<article class="doc-entry" id="v-rect-union">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rect-union</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code><span class="doc-sig-links"><a href="#v-rect-union" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L174" title="View source at line 174">Source</a></span></div>
<div class="doc-body">

Smallest rectangle containing both `r` and `s` (empty inputs are ignored).

</div>
</article>

<article class="doc-entry" id="v-rect-zero">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rect-zero</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code><span class="doc-sig-links"><a href="#v-rect-zero" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L119" title="View source at line 119">Source</a></span></div>
<div class="doc-body">

The empty rectangle `(0,0)-(0,0)`.

</div>
</article>

<article class="doc-entry" id="v-sub-raster">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-raster</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-SubRaster" title="image/geometry.SubRaster">SubRaster</a></code><span class="doc-sig-links"><a href="#v-sub-raster" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L233" title="View source at line 233">Source</a></span></div>
<div class="doc-body">

Create a sub-image view of `r` clipped to `bounds` (sharing pixel storage).

</div>
</article>

<article class="doc-entry" id="v-sub-raster-bounds">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-raster-bounds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-SubRaster" title="image/geometry.SubRaster">SubRaster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code><span class="doc-sig-links"><a href="#v-sub-raster-bounds" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L237" title="View source at line 237">Source</a></span></div>
<div class="doc-body">

Bounding rectangle of a `SubRaster`.

</div>
</article>

<article class="doc-entry" id="v-sub-raster-pixel">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-raster-pixel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-SubRaster" title="image/geometry.SubRaster">SubRaster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code><span class="doc-sig-links"><a href="#v-sub-raster-pixel" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L241" title="View source at line 241">Source</a></span></div>
<div class="doc-body">

Sample the 16-bit RGBA pixel at `(x, y)` in sub-image coordinates; `None` outside bounds.

</div>
</article>

<article class="doc-entry" id="v-sub-raster-to-raster">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub-raster-to-raster</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-SubRaster" title="image/geometry.SubRaster">SubRaster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code><span class="doc-sig-links"><a href="#v-sub-raster-to-raster" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L248" title="View source at line 248">Source</a></span></div>
<div class="doc-body">

Materialize a `SubRaster` into an independent tight `Raster` of the same pixel format.

</div>
</article>

<article class="doc-entry" id="v-to-alpha16">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-alpha16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code><span class="doc-sig-links"><a href="#v-to-alpha16" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L300" title="View source at line 300">Source</a></span></div>
<div class="doc-body">

Extract a 16-bit alpha mask (`Gray16` raster holding each pixel's big-endian 16-bit alpha).

</div>
</article>

<article class="doc-entry" id="v-to-alpha8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-alpha8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code><span class="doc-sig-links"><a href="#v-to-alpha8" title="Permalink">#</a><a href="/packages/stdlib/image/geometry/source/#L277" title="View source at line 277">Source</a></span></div>
<div class="doc-body">

Extract an 8-bit alpha mask (`Gray8` raster holding each pixel's 8-bit alpha channel).

</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Eq_Point"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Point" title="image/geometry.Point">Point</a></code> <span class="doc-inst-meta">Implicit · <code>image/geometry.Eq_Point</code></span><div class="doc-child-prose">Eq instance for Point.</div></li>
<li id="i-Eq_Rectangle"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/geometry/#t-Rectangle" title="image/geometry.Rectangle">Rectangle</a></code> <span class="doc-inst-meta">Implicit · <code>image/geometry.Eq_Rectangle</code></span><div class="doc-child-prose">Eq instance for Rectangle.</div></li>
</ul>
