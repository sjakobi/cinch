# image/draw

Composite rasters with Src and Over, masks and uniform colors, and dither onto palettes, with a vector Over kernel.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import image/draw</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/image/draw/source/">View source</a><a href="/packages/search/?q=%2Bimage/draw">Search module</a><a href="/reference-sources/image/draw.cinch" download="draw.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/word](../data/bytes/word.md), [data/int](../data/int.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/wide](../data/wide.md), [image/raster](raster.md).

<details class="doc-notes"><summary>Module notes</summary>

Image compositing: Porter-Duff Src and Over, with optional masks and uniform sources, and Floyd-Steinberg dithering.
Drawing fills a rectangle of the destination from a source starting at a
point (and a mask starting at another), after clipping the rectangle to the
destination, source and mask. Pixels are combined in 16-bit premultiplied
RGBA: sources are read in that form and results are stored back in the
destination's format (un-premultiplied for RGBA formats, as luma for gray,
as the nearest palette entry for indexed rasters). Src between rasters of one
non-indexed format copies the stored bytes, so no precision is lost to the
premultiplied round trip, and Over of non-premultiplied 8-bit RGBA runs four
pixels per vector step. Dithering spreads each
pixel's quantization error to its neighbours (7/16 right, 3/16, 5/16 and
1/16 below). Every operation returns a fresh raster; inputs are unchanged.

</details>

<details class="doc-synopsis" open><summary>Synopsis (7 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Op">Op</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Op</strong></code></li><li><a class="syn-name" href="#t-Rect">Rect</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Rect</strong></code></li><li><a class="syn-name" href="#v-draw">draw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">draw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/draw/#t-Rect" title="image/draw.Rect">Rect</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/draw/#t-Op" title="image/draw.Op">Op</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code></li><li><a class="syn-name" href="#v-floyd-steinberg">floyd-steinberg</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">floyd-steinberg</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/draw/#t-Rect" title="image/draw.Rect">Rect</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code></li><li><a class="syn-name" href="#v-mask">mask</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mask</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/draw/#t-Rect" title="image/draw.Rect">Rect</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/draw/#t-Op" title="image/draw.Op">Op</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code></li><li><a class="syn-name" href="#v-rect">rect</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rect</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/draw/#t-Rect" title="image/draw.Rect">Rect</a></code></li><li><a class="syn-name" href="#v-uniform">uniform</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">uniform</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/draw/#t-Rect" title="image/draw.Rect">Rect</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/draw/#t-Op" title="image/draw.Op">Op</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Op">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Op</strong></code><span class="doc-sig-links"><a href="#t-Op" title="Permalink">#</a><a href="/packages/stdlib/image/draw/source/#L36" title="View source at line 36">Source</a></span></div>
<div class="doc-body">

How source pixels combine with the destination.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Over"><code><strong class="tok-constructor">Over</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/draw/#t-Op" title="image/draw.Op">Op</a></code><div class="doc-child-prose">The source composited over the destination.</div></li><li id="k-Src"><code><strong class="tok-constructor">Src</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/draw/#t-Op" title="image/draw.Op">Op</a></code><div class="doc-child-prose">The source replaces the destination.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Rect">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Rect</strong></code><span class="doc-sig-links"><a href="#t-Rect" title="Permalink">#</a><a href="/packages/stdlib/image/draw/source/#L43" title="View source at line 43">Source</a></span></div>
<div class="doc-body">

A rectangle: left, top, right and bottom (right and bottom exclusive); coordinates may be negative.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Rect"><code><strong class="tok-constructor">Rect</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/draw/#t-Rect" title="image/draw.Rect">Rect</a></code><div class="doc-child-prose">Corners in the order listed above.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-draw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">draw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/draw/#t-Rect" title="image/draw.Rect">Rect</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/draw/#t-Op" title="image/draw.Op">Op</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code><span class="doc-sig-links"><a href="#v-draw" title="Permalink">#</a><a href="/packages/stdlib/image/draw/source/#L59" title="View source at line 59">Source</a></span></div>
<div class="doc-body">

Draw the source onto the destination within the rectangle, source point sp aligned with its corner.

</div>
</article>

<article class="doc-entry" id="v-floyd-steinberg">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">floyd-steinberg</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/draw/#t-Rect" title="image/draw.Rect">Rect</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code><span class="doc-sig-links"><a href="#v-floyd-steinberg" title="Permalink">#</a><a href="/packages/stdlib/image/draw/source/#L327" title="View source at line 327">Source</a></span></div>
<div class="doc-body">

Draw a source onto an indexed raster with Floyd-Steinberg error diffusion (Src compositing). Other rasters are
returned unchanged.

</div>
</article>

<article class="doc-entry" id="v-mask">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mask</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/draw/#t-Rect" title="image/draw.Rect">Rect</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/draw/#t-Op" title="image/draw.Op">Op</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code><span class="doc-sig-links"><a href="#v-mask" title="Permalink">#</a><a href="/packages/stdlib/image/draw/source/#L63" title="View source at line 63">Source</a></span></div>
<div class="doc-body">

Draw through a mask: the mask's alpha at point mp onward scales the source.

</div>
</article>

<article class="doc-entry" id="v-rect">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rect</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/draw/#t-Rect" title="image/draw.Rect">Rect</a></code><span class="doc-sig-links"><a href="#v-rect" title="Permalink">#</a><a href="/packages/stdlib/image/draw/source/#L48" title="View source at line 48">Source</a></span></div>
<div class="doc-body">

Make a rectangle from its corners.

</div>
</article>

<article class="doc-entry" id="v-uniform">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">uniform</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/draw/#t-Rect" title="image/draw.Rect">Rect</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/draw/#t-Op" title="image/draw.Op">Op</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code><span class="doc-sig-links"><a href="#v-uniform" title="Permalink">#</a><a href="/packages/stdlib/image/draw/source/#L67" title="View source at line 67">Source</a></span></div>
<div class="doc-body">

Draw one non-premultiplied 8-bit color (red, green, blue, alpha) over the rectangle.

</div>
</article>
