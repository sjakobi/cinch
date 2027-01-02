# image/gif

Decode and encode GIF images and animations: palettes, transparency, delays, disposal, looping and interlace.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import image/gif</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/image/gif/source/">View source</a><a href="/packages/search/?q=%2Bimage/gif">Search module</a><a href="/reference-sources/image/gif.cinch" download="gif.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/int](../data/int.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md), [image/raster](raster.md), [text/lzw](../text/lzw.md), [text/show](../text/show.md).

<details class="doc-notes"><summary>Module notes</summary>

GIF images and animations (GIF87a and GIF89a): decoding and encoding of palette-indexed frames.
A file is a logical screen (width, height, an optional global palette and a
background index) holding frames. Each frame is an indexed raster placed at
an offset, with its own or the global palette, a delay in hundredths of a
second and a disposal method. A palette's transparent entry (from the
graphic control extension) decodes with alpha zero, and encoding marks the
first entry with alpha zero as transparent. Pixel data is LZW-compressed
(Text.Lzw, least significant bit first) in sub-blocks of up to 255 bytes;
interlaced frames are reordered on decoding, and encoding writes them
progressively. Decoding validates palette indices sixteen bytes at a time.
The encoder writes GIF89a with a global palette when one is given, reusing
it for frames whose palettes match it apart from the transparent entry.

</details>

<details class="doc-synopsis"><summary>Synopsis (29 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Disposal">Disposal</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Disposal</strong></code></li><li><a class="syn-name" href="#t-EncodeOptions">EncodeOptions</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">EncodeOptions</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Frame">Frame</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Frame</strong></code></li><li><a class="syn-name" href="#t-Gif">Gif</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Gif</strong></code></li><li><a class="syn-name" href="#t-Loop">Loop</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Loop</strong></code></li><li><a class="syn-name" href="#v-background-index">background-index</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">background-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Gif" title="image/gif.Gif">Gif</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-config">config</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-decode-all">decode-all</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Gif" title="image/gif.Gif">Gif</a></code></li><li><a class="syn-name" href="#v-encode">encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode-all">encode-all</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Gif" title="image/gif.Gif">Gif</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode-options">encode-options</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-EncodeOptions" title="image/gif.EncodeOptions">EncodeOptions</a></code></li><li><a class="syn-name" href="#v-encode-options-with-palette">encode-options-with-palette</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-options-with-palette</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-EncodeOptions" title="image/gif.EncodeOptions">EncodeOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-EncodeOptions" title="image/gif.EncodeOptions">EncodeOptions</a></code></li><li><a class="syn-name" href="#v-encode-raster">encode-raster</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-raster</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-EncodeOptions" title="image/gif.EncodeOptions">EncodeOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-frame">frame</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Disposal" title="image/gif.Disposal">Disposal</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Frame" title="image/gif.Frame">Frame</a></code></li><li><a class="syn-name" href="#v-frame-delay">frame-delay</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-delay</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Frame" title="image/gif.Frame">Frame</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-frame-disposal">frame-disposal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-disposal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Frame" title="image/gif.Frame">Frame</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Disposal" title="image/gif.Disposal">Disposal</a></code></li><li><a class="syn-name" href="#v-frame-left">frame-left</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-left</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Frame" title="image/gif.Frame">Frame</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-frame-raster">frame-raster</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-raster</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Frame" title="image/gif.Frame">Frame</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code></li><li><a class="syn-name" href="#v-frame-top">frame-top</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-top</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Frame" title="image/gif.Frame">Frame</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-frames">frames</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frames</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Gif" title="image/gif.Gif">Gif</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Frame" title="image/gif.Frame">Frame</a></code></li><li><a class="syn-name" href="#v-gif">gif</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gif</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Frame" title="image/gif.Frame">Frame</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Loop" title="image/gif.Loop">Loop</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Gif" title="image/gif.Gif">Gif</a></code></li><li><a class="syn-name" href="#v-gif-decode">gif-decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gif-decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code></li><li><a class="syn-name" href="#v-height">height</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">height</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Gif" title="image/gif.Gif">Gif</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-loop">loop</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">loop</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Gif" title="image/gif.Gif">Gif</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Loop" title="image/gif.Loop">Loop</a></code></li><li><a class="syn-name" href="#v-palette">palette</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">palette</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Gif" title="image/gif.Gif">Gif</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-quantize-raster">quantize-raster</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">quantize-raster</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-EncodeOptions" title="image/gif.EncodeOptions">EncodeOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code></li><li><a class="syn-name" href="#v-width">width</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">width</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Gif" title="image/gif.Gif">Gif</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Disposal">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Disposal</strong></code><span class="doc-sig-links"><a href="#t-Disposal" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L67" title="View source at line 67">Source</a></span></div>
<div class="doc-body">

What happens to a frame's area before the next frame is drawn.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-GifDisposalUnspecified"><code><strong class="tok-constructor">GifDisposalUnspecified</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Disposal" title="image/gif.Disposal">Disposal</a></code><div class="doc-child-prose">No disposal specified (0).</div></li><li id="k-GifDisposalNone"><code><strong class="tok-constructor">GifDisposalNone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Disposal" title="image/gif.Disposal">Disposal</a></code><div class="doc-child-prose">Leave the frame in place (1).</div></li><li id="k-GifDisposalBackground"><code><strong class="tok-constructor">GifDisposalBackground</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Disposal" title="image/gif.Disposal">Disposal</a></code><div class="doc-child-prose">Restore the area to the background (2).</div></li><li id="k-GifDisposalPrevious"><code><strong class="tok-constructor">GifDisposalPrevious</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Disposal" title="image/gif.Disposal">Disposal</a></code><div class="doc-child-prose">Restore the area to what was there before (3).</div></li><li id="k-GifDisposalReserved"><code><strong class="tok-constructor">GifDisposalReserved</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Disposal" title="image/gif.Disposal">Disposal</a></code><div class="doc-child-prose">A reserved method number (4 to 7).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-EncodeOptions">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">EncodeOptions</strong></code><span class="doc-sig-links"><a href="#t-EncodeOptions" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L708" title="View source at line 708">Source</a></span></div>
<div class="doc-body">

Options for encoding arbitrary (non-indexed) rasters as GIF: max palette size (2..256),
whether to apply Floyd-Steinberg error-diffusion dithering, and an optional custom RGBA palette.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-EncodeOptions"><code><strong class="tok-constructor">EncodeOptions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-EncodeOptions" title="image/gif.EncodeOptions">EncodeOptions</a></code><div class="doc-child-prose">Max colors, dither flag, and optional RGBA palette bytes.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L142" title="View source at line 142">Source</a></span></div>
<div class="doc-body">

Why decoding or encoding failed.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-BadHeader"><code><strong class="tok-constructor">BadHeader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a></code><div class="doc-child-prose">The signature is neither GIF87a nor GIF89a.</div></li><li id="k-Truncated"><code><strong class="tok-constructor">Truncated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a></code><div class="doc-child-prose">The input ends inside a structure.</div></li><li id="k-UnknownBlock"><code><strong class="tok-constructor">UnknownBlock</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a></code><div class="doc-child-prose">A block introducer other than an extension, image or trailer; its byte.</div></li><li id="k-UnknownExtension"><code><strong class="tok-constructor">UnknownExtension</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a></code><div class="doc-child-prose">An unknown extension label; its byte.</div></li><li id="k-BadGraphicControl"><code><strong class="tok-constructor">BadGraphicControl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a></code><div class="doc-child-prose">A graphic control extension with the wrong size or terminator.</div></li><li id="k-FrameOutOfBounds"><code><strong class="tok-constructor">FrameOutOfBounds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a></code><div class="doc-child-prose">A frame extends beyond the screen.</div></li><li id="k-NoColorTable"><code><strong class="tok-constructor">NoColorTable</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a></code><div class="doc-child-prose">A frame has no local palette and the file no global one.</div></li><li id="k-BadLiteralWidth"><code><strong class="tok-constructor">BadLiteralWidth</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a></code><div class="doc-child-prose">The LZW minimum code size is outside 2 to 8; its value.</div></li><li id="k-NotEnoughData"><code><strong class="tok-constructor">NotEnoughData</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a></code><div class="doc-child-prose">The pixel data ends before the frame is filled.</div></li><li id="k-TooMuchData"><code><strong class="tok-constructor">TooMuchData</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a></code><div class="doc-child-prose">Pixel data continues past the end of the frame.</div></li><li id="k-BadPixel"><code><strong class="tok-constructor">BadPixel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a></code><div class="doc-child-prose">A pixel indexes beyond the palette.</div></li><li id="k-BadImageData"><code><strong class="tok-constructor">BadImageData</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lzw/#t-Error" title="text/lzw.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a></code><div class="doc-child-prose">The compressed pixel data is malformed.</div></li><li id="k-MissingImage"><code><strong class="tok-constructor">MissingImage</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a></code><div class="doc-child-prose">The file ends without any frame.</div></li><li id="k-NoFrames"><code><strong class="tok-constructor">NoFrames</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a></code><div class="doc-child-prose">Encoding needs at least one frame.</div></li><li id="k-EmptyPalette"><code><strong class="tok-constructor">EmptyPalette</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a></code><div class="doc-child-prose">A frame to encode has an empty palette.</div></li><li id="k-PaletteTooLarge"><code><strong class="tok-constructor">PaletteTooLarge</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a></code><div class="doc-child-prose">A palette holds more than 256 entries.</div></li><li id="k-NotIndexed"><code><strong class="tok-constructor">NotIndexed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a></code><div class="doc-child-prose">Encoding takes indexed rasters only.</div></li><li id="k-TooLarge"><code><strong class="tok-constructor">TooLarge</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a></code><div class="doc-child-prose">A dimension, offset or delay does not fit in sixteen bits.</div></li><li id="k-LoopTooLarge"><code><strong class="tok-constructor">LoopTooLarge</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a></code><div class="doc-child-prose">A loop count does not fit in sixteen bits.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Frame">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Frame</strong></code><span class="doc-sig-links"><a href="#t-Frame" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L80" title="View source at line 80">Source</a></span></div>
<div class="doc-body">

One frame: an indexed raster, its left and top offsets on the screen, its delay and its disposal.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Frame"><code><strong class="tok-constructor">Frame</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Disposal" title="image/gif.Disposal">Disposal</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Frame" title="image/gif.Frame">Frame</a></code><div class="doc-child-prose">Fields in the order listed above.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Gif">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Gif</strong></code><span class="doc-sig-links"><a href="#t-Gif" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L85" title="View source at line 85">Source</a></span></div>
<div class="doc-body">

A GIF: screen width and height, frames, looping, background index and global palette (RGBA quadruples, possibly empty).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Gif"><code><strong class="tok-constructor">Gif</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Frame" title="image/gif.Frame">Frame</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Loop" title="image/gif.Loop">Loop</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Gif" title="image/gif.Gif">Gif</a></code><div class="doc-child-prose">Fields in the order listed above.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Loop">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Loop</strong></code><span class="doc-sig-links"><a href="#t-Loop" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L58" title="View source at line 58">Source</a></span></div>
<div class="doc-body">

How many times an animation plays.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-GifLoopForever"><code><strong class="tok-constructor">GifLoopForever</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Loop" title="image/gif.Loop">Loop</a></code><div class="doc-child-prose">Repeat forever.</div></li><li id="k-GifPlayOnce"><code><strong class="tok-constructor">GifPlayOnce</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Loop" title="image/gif.Loop">Loop</a></code><div class="doc-child-prose">Show the frames once (no looping extension).</div></li><li id="k-GifLoopTimes"><code><strong class="tok-constructor">GifLoopTimes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Loop" title="image/gif.Loop">Loop</a></code><div class="doc-child-prose">Restart this many times (1 to 65535) after the first showing.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-background-index">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">background-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Gif" title="image/gif.Gif">Gif</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-background-index" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L114" title="View source at line 114">Source</a></span></div>
<div class="doc-body">

Background palette index.

</div>
</article>

<article class="doc-entry" id="v-config">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-config" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L231" title="View source at line 231">Source</a></span></div>
<div class="doc-body">

The screen width, height and global palette, from the header alone.

</div>
</article>

<article class="doc-entry" id="v-decode-all">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Gif" title="image/gif.Gif">Gif</a></code><span class="doc-sig-links"><a href="#v-decode-all" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L221" title="View source at line 221">Source</a></span></div>
<div class="doc-body">

Decode every frame of a file.

</div>
</article>

<article class="doc-entry" id="v-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L505" title="View source at line 505">Source</a></span></div>
<div class="doc-body">

Encode one indexed raster as a single-frame GIF whose global palette is the raster's.

</div>
</article>

<article class="doc-entry" id="v-encode-all">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Gif" title="image/gif.Gif">Gif</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-all" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L509" title="View source at line 509">Source</a></span></div>
<div class="doc-body">

Encode an animation.

</div>
</article>

<article class="doc-entry" id="v-encode-options">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-EncodeOptions" title="image/gif.EncodeOptions">EncodeOptions</a></code><span class="doc-sig-links"><a href="#v-encode-options" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L713" title="View source at line 713">Source</a></span></div>
<div class="doc-body">

Default GIF encoding options with the requested color count (clamped to 2..256) and dithering flag.

</div>
</article>

<article class="doc-entry" id="v-encode-options-with-palette">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-options-with-palette</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-EncodeOptions" title="image/gif.EncodeOptions">EncodeOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-EncodeOptions" title="image/gif.EncodeOptions">EncodeOptions</a></code><span class="doc-sig-links"><a href="#v-encode-options-with-palette" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L717" title="View source at line 717">Source</a></span></div>
<div class="doc-body">

Supply an explicit RGBA palette (up to 256 entries) to `GifEncodeOptions`.

</div>
</article>

<article class="doc-entry" id="v-encode-raster">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-raster</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-EncodeOptions" title="image/gif.EncodeOptions">EncodeOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-raster" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L890" title="View source at line 890">Source</a></span></div>
<div class="doc-body">

Encode any `Raster` (indexed or non-indexed) as a single-frame GIF using `GifEncodeOptions`.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L183" title="View source at line 183">Source</a></span></div>
<div class="doc-body">

Render an error.

</div>
</article>

<article class="doc-entry" id="v-frame">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Disposal" title="image/gif.Disposal">Disposal</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Frame" title="image/gif.Frame">Frame</a></code><span class="doc-sig-links"><a href="#v-frame" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L94" title="View source at line 94">Source</a></span></div>
<div class="doc-body">

Make a frame from an indexed raster, its offsets, delay (hundredths of a second) and disposal.

</div>
</article>

<article class="doc-entry" id="v-frame-delay">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-delay</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Frame" title="image/gif.Frame">Frame</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-frame-delay" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L134" title="View source at line 134">Source</a></span></div>
<div class="doc-body">

A frame's delay in hundredths of a second.

</div>
</article>

<article class="doc-entry" id="v-frame-disposal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-disposal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Frame" title="image/gif.Frame">Frame</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Disposal" title="image/gif.Disposal">Disposal</a></code><span class="doc-sig-links"><a href="#v-frame-disposal" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L138" title="View source at line 138">Source</a></span></div>
<div class="doc-body">

A frame's disposal method.

</div>
</article>

<article class="doc-entry" id="v-frame-left">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-left</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Frame" title="image/gif.Frame">Frame</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-frame-left" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L126" title="View source at line 126">Source</a></span></div>
<div class="doc-body">

A frame's left offset.

</div>
</article>

<article class="doc-entry" id="v-frame-raster">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-raster</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Frame" title="image/gif.Frame">Frame</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code><span class="doc-sig-links"><a href="#v-frame-raster" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L122" title="View source at line 122">Source</a></span></div>
<div class="doc-body">

A frame's indexed raster (its palette is the frame's effective palette).

</div>
</article>

<article class="doc-entry" id="v-frame-top">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-top</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Frame" title="image/gif.Frame">Frame</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-frame-top" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L130" title="View source at line 130">Source</a></span></div>
<div class="doc-body">

A frame's top offset.

</div>
</article>

<article class="doc-entry" id="v-frames">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frames</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Gif" title="image/gif.Gif">Gif</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Frame" title="image/gif.Frame">Frame</a></code><span class="doc-sig-links"><a href="#v-frames" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L106" title="View source at line 106">Source</a></span></div>
<div class="doc-body">

Frames in order.

</div>
</article>

<article class="doc-entry" id="v-gif">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gif</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Frame" title="image/gif.Frame">Frame</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Loop" title="image/gif.Loop">Loop</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Gif" title="image/gif.Gif">Gif</a></code><span class="doc-sig-links"><a href="#v-gif" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L90" title="View source at line 90">Source</a></span></div>
<div class="doc-body">

Make a GIF from its parts.

</div>
</article>

<article class="doc-entry" id="v-gif-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gif-decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code><span class="doc-sig-links"><a href="#v-gif-decode" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L225" title="View source at line 225">Source</a></span></div>
<div class="doc-body">

Decode the first frame's raster, ignoring the rest of the file.

</div>
</article>

<article class="doc-entry" id="v-height">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">height</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Gif" title="image/gif.Gif">Gif</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-height" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L102" title="View source at line 102">Source</a></span></div>
<div class="doc-body">

Screen height.

</div>
</article>

<article class="doc-entry" id="v-loop">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">loop</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Gif" title="image/gif.Gif">Gif</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Loop" title="image/gif.Loop">Loop</a></code><span class="doc-sig-links"><a href="#v-loop" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L110" title="View source at line 110">Source</a></span></div>
<div class="doc-body">

Looping.

</div>
</article>

<article class="doc-entry" id="v-palette">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">palette</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Gif" title="image/gif.Gif">Gif</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-palette" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L118" title="View source at line 118">Source</a></span></div>
<div class="doc-body">

Global palette as RGBA quadruples, empty when there is none.

</div>
</article>

<article class="doc-entry" id="v-quantize-raster">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">quantize-raster</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-EncodeOptions" title="image/gif.EncodeOptions">EncodeOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Error" title="image/gif.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code><span class="doc-sig-links"><a href="#v-quantize-raster" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L870" title="View source at line 870">Source</a></span></div>
<div class="doc-body">

Quantize any `Raster` to an `Indexed` raster using the given options (already-indexed rasters pass through when no custom palette is forced).

</div>
</article>

<article class="doc-entry" id="v-width">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">width</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/gif/#t-Gif" title="image/gif.Gif">Gif</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-width" title="Permalink">#</a><a href="/packages/stdlib/image/gif/source/#L98" title="View source at line 98">Source</a></span></div>
<div class="doc-body">

Screen width.

</div>
</article>
