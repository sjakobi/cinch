# image/jpeg

Baseline and progressive JPEG decoding to YCbCr, gray, RGB or CMYK planes, and baseline encoding, with vector IDCT, FDCT, Huffman and colour kernels.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import image/jpeg</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/image/jpeg/source/">View source</a><a href="/packages/search/?q=%2Bimage/jpeg">Search module</a><a href="/reference-sources/image/jpeg.cinch" download="jpeg.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/bytes/word](../data/bytes/word.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md), [image/raster](raster.md).

<details class="doc-notes"><summary>Module notes</summary>

JPEG images: baseline, extended-sequential and progressive Huffman decoding, and baseline encoding.
Decoding yields the image in its coded colour space: one component as a Gray8 raster, YCbCr as planes
with their chroma subsampling (4:4:4, 4:2:2, 4:2:0, 4:4:0, 4:1:1 or 4:1:0), RGB (an Adobe marker with
transform 0, or components named R, G and B without a JFIF marker) as an Rgb8 raster, and four
components (Adobe CMYK or YCCK) as CMYK samples; jpeg-to-raster converts any of them to a raster.
Restart intervals, non-interleaved scans, spectral selection and successive approximation are
supported; arithmetic coding, the lossless and hierarchical processes and 12-bit samples are refused.
jpeg-decode-config reads the size and colour model without decoding pixels.

Entropy-coded segments are destuffed sixteen bytes at a time and then read by bit offset. Huffman
codes resolve through an eight-bit lookup table, with a portable SIMD search over all sixteen code
lengths for longer codes, extending the magnitude bits in the same pass. Dequantization and the
two-pass integer inverse DCT (after the MPEG Software Simulation Group's) run in portable 32-bit
vector lanes with the scalar definition's wrapping arithmetic, so any input decodes to the same
samples on every target; colour conversion runs four pixels per step.

The encoder writes baseline streams with the standard Annex K tables scaled by a quality from 1 to
100 (75 by default): Gray8 rasters as one component and everything else as YCbCr 4:2:0, replicating
edge pixels into partial blocks. Pixels with alpha are premultiplied first, as sixteen-bit colour
readers do. The forward DCT follows the Independent JPEG Group's integer jfdctint; its row pass, its
column pass with rounding quantization, colour conversion and chroma averaging run in portable SIMD lanes.

</details>

<details class="doc-synopsis"><summary>Synopsis (37 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-ChromaRatio">ChromaRatio</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ChromaRatio</strong></code></li><li><a class="syn-name" href="#t-CmykImage">CmykImage</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CmykImage</strong></code></li><li><a class="syn-name" href="#t-ColorModel">ColorModel</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ColorModel</strong></code></li><li><a class="syn-name" href="#t-Config">Config</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Config</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Image">Image</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Image</strong></code></li><li><a class="syn-name" href="#t-YcbcrImage">YcbcrImage</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">YcbcrImage</strong></code></li><li><a class="syn-name" href="#v-chroma-height">chroma-height</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">chroma-height</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ChromaRatio" title="image/jpeg.ChromaRatio">ChromaRatio</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-chroma-width">chroma-width</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">chroma-width</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ChromaRatio" title="image/jpeg.ChromaRatio">ChromaRatio</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-cmyk-height">cmyk-height</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cmyk-height</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-CmykImage" title="image/jpeg.CmykImage">CmykImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-cmyk-image">cmyk-image</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cmyk-image</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-CmykImage" title="image/jpeg.CmykImage">CmykImage</a></code></li><li><a class="syn-name" href="#v-cmyk-pixels">cmyk-pixels</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cmyk-pixels</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-CmykImage" title="image/jpeg.CmykImage">CmykImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-cmyk-to-raster">cmyk-to-raster</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cmyk-to-raster</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-CmykImage" title="image/jpeg.CmykImage">CmykImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code></li><li><a class="syn-name" href="#v-cmyk-width">cmyk-width</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cmyk-width</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-CmykImage" title="image/jpeg.CmykImage">CmykImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-config-height">config-height</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-height</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Config" title="image/jpeg.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-config-model">config-model</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Config" title="image/jpeg.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ColorModel" title="image/jpeg.ColorModel">ColorModel</a></code></li><li><a class="syn-name" href="#v-config-width">config-width</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-width</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Config" title="image/jpeg.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-decode">decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Error" title="image/jpeg.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Image" title="image/jpeg.Image">Image</a></code></li><li><a class="syn-name" href="#v-decode-config">decode-config</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-config</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Error" title="image/jpeg.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Config" title="image/jpeg.Config">Config</a></code></li><li><a class="syn-name" href="#v-default-quality">default-quality</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">default-quality</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-encode">encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Error" title="image/jpeg.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode-ycbcr">encode-ycbcr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-ycbcr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Error" title="image/jpeg.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Error" title="image/jpeg.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-to-raster">to-raster</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-raster</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Image" title="image/jpeg.Image">Image</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code></li><li><a class="syn-name" href="#v-ycbcr-c-offset">ycbcr-c-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ycbcr-c-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-ycbcr-c-stride">ycbcr-c-stride</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ycbcr-c-stride</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-ycbcr-cb">ycbcr-cb</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ycbcr-cb</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-ycbcr-cr">ycbcr-cr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ycbcr-cr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-ycbcr-from-planes">ycbcr-from-planes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ycbcr-from-planes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ChromaRatio" title="image/jpeg.ChromaRatio">ChromaRatio</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a></code></li><li><a class="syn-name" href="#v-ycbcr-height">ycbcr-height</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ycbcr-height</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-ycbcr-image">ycbcr-image</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ycbcr-image</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ChromaRatio" title="image/jpeg.ChromaRatio">ChromaRatio</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a></code></li><li><a class="syn-name" href="#v-ycbcr-ratio">ycbcr-ratio</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ycbcr-ratio</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ChromaRatio" title="image/jpeg.ChromaRatio">ChromaRatio</a></code></li><li><a class="syn-name" href="#v-ycbcr-to-raster">ycbcr-to-raster</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ycbcr-to-raster</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code></li><li><a class="syn-name" href="#v-ycbcr-width">ycbcr-width</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ycbcr-width</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-ycbcr-y">ycbcr-y</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ycbcr-y</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-ycbcr-y-offset">ycbcr-y-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ycbcr-y-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-ycbcr-y-stride">ycbcr-y-stride</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ycbcr-y-stride</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-ChromaRatio">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ChromaRatio</strong></code><span class="doc-sig-links"><a href="#t-ChromaRatio" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L83" title="View source at line 83">Source</a></span></div>
<div class="doc-body">

How chroma planes are subsampled against the luma plane (horizontal then vertical factors).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Chroma444"><code><strong class="tok-constructor">Chroma444</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ChromaRatio" title="image/jpeg.ChromaRatio">ChromaRatio</a></code><div class="doc-child-prose">Full resolution.</div></li><li id="k-Chroma422"><code><strong class="tok-constructor">Chroma422</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ChromaRatio" title="image/jpeg.ChromaRatio">ChromaRatio</a></code><div class="doc-child-prose">Half horizontal resolution.</div></li><li id="k-Chroma420"><code><strong class="tok-constructor">Chroma420</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ChromaRatio" title="image/jpeg.ChromaRatio">ChromaRatio</a></code><div class="doc-child-prose">Half horizontal and half vertical resolution.</div></li><li id="k-Chroma440"><code><strong class="tok-constructor">Chroma440</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ChromaRatio" title="image/jpeg.ChromaRatio">ChromaRatio</a></code><div class="doc-child-prose">Half vertical resolution.</div></li><li id="k-Chroma411"><code><strong class="tok-constructor">Chroma411</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ChromaRatio" title="image/jpeg.ChromaRatio">ChromaRatio</a></code><div class="doc-child-prose">Quarter horizontal resolution.</div></li><li id="k-Chroma410"><code><strong class="tok-constructor">Chroma410</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ChromaRatio" title="image/jpeg.ChromaRatio">ChromaRatio</a></code><div class="doc-child-prose">Quarter horizontal and half vertical resolution.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-CmykImage">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CmykImage</strong></code><span class="doc-sig-links"><a href="#t-CmykImage" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L243" title="View source at line 243">Source</a></span></div>
<div class="doc-body">

CMYK samples: width, height and four bytes per pixel (cyan, magenta, yellow, black), rows packed.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-CmykImage"><code><strong class="tok-constructor">CmykImage</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-CmykImage" title="image/jpeg.CmykImage">CmykImage</a></code><div class="doc-child-prose">Fields in the order listed above.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ColorModel">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ColorModel</strong></code><span class="doc-sig-links"><a href="#t-ColorModel" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L300" title="View source at line 300">Source</a></span></div>
<div class="doc-body">

The colour model a JPEG decodes to.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-GrayModel"><code><strong class="tok-constructor">GrayModel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ColorModel" title="image/jpeg.ColorModel">ColorModel</a></code><div class="doc-child-prose">One gray component.</div></li><li id="k-YcbcrModel"><code><strong class="tok-constructor">YcbcrModel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ColorModel" title="image/jpeg.ColorModel">ColorModel</a></code><div class="doc-child-prose">Luma and chroma.</div></li><li id="k-RgbModel"><code><strong class="tok-constructor">RgbModel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ColorModel" title="image/jpeg.ColorModel">ColorModel</a></code><div class="doc-child-prose">Red, green and blue.</div></li><li id="k-CmykModel"><code><strong class="tok-constructor">CmykModel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ColorModel" title="image/jpeg.ColorModel">ColorModel</a></code><div class="doc-child-prose">Cyan, magenta, yellow and black.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Config">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Config</strong></code><span class="doc-sig-links"><a href="#t-Config" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L311" title="View source at line 311">Source</a></span></div>
<div class="doc-body">

Header facts: colour model, width and height.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Config"><code><strong class="tok-constructor">Config</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ColorModel" title="image/jpeg.ColorModel">ColorModel</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Config" title="image/jpeg.Config">Config</a></code><div class="doc-child-prose">Fields in the order listed above.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L64" title="View source at line 64">Source</a></span></div>
<div class="doc-body">

Why a JPEG could not be decoded or encoded.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-FormatError"><code><strong class="tok-constructor">FormatError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Error" title="image/jpeg.Error">Error</a></code><div class="doc-child-prose">The data breaks a rule of the format; the message names it.</div></li><li id="k-Unsupported"><code><strong class="tok-constructor">Unsupported</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Error" title="image/jpeg.Error">Error</a></code><div class="doc-child-prose">The data uses a feature this codec does not implement; the message names it.</div></li><li id="k-Truncated"><code><strong class="tok-constructor">Truncated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Error" title="image/jpeg.Error">Error</a></code><div class="doc-child-prose">The data ended before the end-of-image marker.</div></li><li id="k-TooLarge"><code><strong class="tok-constructor">TooLarge</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Error" title="image/jpeg.Error">Error</a></code><div class="doc-child-prose">An image to encode has a side of 65536 pixels or more.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Image">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Image</strong></code><span class="doc-sig-links"><a href="#t-Image" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L281" title="View source at line 281">Source</a></span></div>
<div class="doc-body">

A decoded image in its coded colour space.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Gray"><code><strong class="tok-constructor">Gray</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Image" title="image/jpeg.Image">Image</a></code><div class="doc-child-prose">One component, as a Gray8 raster.</div></li><li id="k-Ycbcr"><code><strong class="tok-constructor">Ycbcr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Image" title="image/jpeg.Image">Image</a></code><div class="doc-child-prose">Luma and chroma planes.</div></li><li id="k-Rgb"><code><strong class="tok-constructor">Rgb</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Image" title="image/jpeg.Image">Image</a></code><div class="doc-child-prose">Red, green and blue components, as an Rgb8 raster.</div></li><li id="k-Cmyk"><code><strong class="tok-constructor">Cmyk</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-CmykImage" title="image/jpeg.CmykImage">CmykImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Image" title="image/jpeg.Image">Image</a></code><div class="doc-child-prose">Cyan, magenta, yellow and black samples.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-YcbcrImage">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">YcbcrImage</strong></code><span class="doc-sig-links"><a href="#t-YcbcrImage" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L127" title="View source at line 127">Source</a></span></div>
<div class="doc-body">

A YCbCr image as planes: ratio, width, height, luma stride, chroma stride, then the Y, Cb and Cr planes.
Sample (x, y) has luma at ycbcr-y-offset and chroma at ycbcr-c-offset.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-YcbcrImage"><code><strong class="tok-constructor">YcbcrImage</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ChromaRatio" title="image/jpeg.ChromaRatio">ChromaRatio</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a></code><div class="doc-child-prose">Fields in the order listed above.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-chroma-height">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">chroma-height</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ChromaRatio" title="image/jpeg.ChromaRatio">ChromaRatio</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-chroma-height" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L122" title="View source at line 122">Source</a></span></div>
<div class="doc-body">

The height of a chroma plane for a luma height (rounded up).

</div>
</article>

<article class="doc-entry" id="v-chroma-width">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">chroma-width</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ChromaRatio" title="image/jpeg.ChromaRatio">ChromaRatio</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-chroma-width" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L118" title="View source at line 118">Source</a></span></div>
<div class="doc-body">

The width of a chroma plane for a luma width (rounded up).

</div>
</article>

<article class="doc-entry" id="v-cmyk-height">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cmyk-height</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-CmykImage" title="image/jpeg.CmykImage">CmykImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-cmyk-height" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L256" title="View source at line 256">Source</a></span></div>
<div class="doc-body">

The height in pixels.

</div>
</article>

<article class="doc-entry" id="v-cmyk-image">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cmyk-image</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-CmykImage" title="image/jpeg.CmykImage">CmykImage</a></code><span class="doc-sig-links"><a href="#v-cmyk-image" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L248" title="View source at line 248">Source</a></span></div>
<div class="doc-body">

A CMYK image over existing samples; None when they are too short.

</div>
</article>

<article class="doc-entry" id="v-cmyk-pixels">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cmyk-pixels</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-CmykImage" title="image/jpeg.CmykImage">CmykImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-cmyk-pixels" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L260" title="View source at line 260">Source</a></span></div>
<div class="doc-body">

The samples, four bytes per pixel.

</div>
</article>

<article class="doc-entry" id="v-cmyk-to-raster">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cmyk-to-raster</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-CmykImage" title="image/jpeg.CmykImage">CmykImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code><span class="doc-sig-links"><a href="#v-cmyk-to-raster" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L264" title="View source at line 264">Source</a></span></div>
<div class="doc-body">

Convert to an Rgb8 raster: each channel is (65535 - 257c) * (65535 - 257k) / 65535, high byte.

</div>
</article>

<article class="doc-entry" id="v-cmyk-width">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cmyk-width</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-CmykImage" title="image/jpeg.CmykImage">CmykImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-cmyk-width" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L252" title="View source at line 252">Source</a></span></div>
<div class="doc-body">

The width in pixels.

</div>
</article>

<article class="doc-entry" id="v-config-height">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-height</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Config" title="image/jpeg.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-config-height" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L324" title="View source at line 324">Source</a></span></div>
<div class="doc-body">

The height in pixels.

</div>
</article>

<article class="doc-entry" id="v-config-model">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-model</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Config" title="image/jpeg.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ColorModel" title="image/jpeg.ColorModel">ColorModel</a></code><span class="doc-sig-links"><a href="#v-config-model" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L316" title="View source at line 316">Source</a></span></div>
<div class="doc-body">

The colour model.

</div>
</article>

<article class="doc-entry" id="v-config-width">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-width</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Config" title="image/jpeg.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-config-width" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L320" title="View source at line 320">Source</a></span></div>
<div class="doc-body">

The width in pixels.

</div>
</article>

<article class="doc-entry" id="v-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Error" title="image/jpeg.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Image" title="image/jpeg.Image">Image</a></code><span class="doc-sig-links"><a href="#v-decode" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L479" title="View source at line 479">Source</a></span></div>
<div class="doc-body">

Decode a whole image.

</div>
</article>

<article class="doc-entry" id="v-decode-config">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-config</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Error" title="image/jpeg.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Config" title="image/jpeg.Config">Config</a></code><span class="doc-sig-links"><a href="#v-decode-config" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L490" title="View source at line 490">Source</a></span></div>
<div class="doc-body">

Read the colour model and size: stops at the frame header after a JFIF marker, otherwise at the first scan.

</div>
</article>

<article class="doc-entry" id="v-default-quality">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">default-quality</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-default-quality" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L1727" title="View source at line 1727">Source</a></span></div>
<div class="doc-body">

The quality used when none is chosen.

</div>
</article>

<article class="doc-entry" id="v-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Error" title="image/jpeg.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L1732" title="View source at line 1732">Source</a></span></div>
<div class="doc-body">

Encode a raster at a quality (clamped to 1..100): Gray8 as one component, every other format as YCbCr
4:2:0 after premultiplying alpha.

</div>
</article>

<article class="doc-entry" id="v-encode-ycbcr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-ycbcr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Error" title="image/jpeg.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-ycbcr" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L1743" title="View source at line 1743">Source</a></span></div>
<div class="doc-body">

Encode YCbCr planes at a quality as YCbCr 4:2:0; each pixel takes the chroma sample covering it, and
each 2x2 neighbourhood is averaged.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Error" title="image/jpeg.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L75" title="View source at line 75">Source</a></span></div>
<div class="doc-body">

A readable description of an error.

</div>
</article>

<article class="doc-entry" id="v-to-raster">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-raster</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-Image" title="image/jpeg.Image">Image</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code><span class="doc-sig-links"><a href="#v-to-raster" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L292" title="View source at line 292">Source</a></span></div>
<div class="doc-body">

The image as a raster: Gray8 for grayscale, Rgb8 otherwise.

</div>
</article>

<article class="doc-entry" id="v-ycbcr-c-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ycbcr-c-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-ycbcr-c-offset" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L184" title="View source at line 184">Source</a></span></div>
<div class="doc-body">

The chroma offset of pixel (x, y).

</div>
</article>

<article class="doc-entry" id="v-ycbcr-c-stride">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ycbcr-c-stride</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-ycbcr-c-stride" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L164" title="View source at line 164">Source</a></span></div>
<div class="doc-body">

Bytes between vertically adjacent chroma samples.

</div>
</article>

<article class="doc-entry" id="v-ycbcr-cb">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ycbcr-cb</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-ycbcr-cb" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L172" title="View source at line 172">Source</a></span></div>
<div class="doc-body">

The blue-difference chroma plane.

</div>
</article>

<article class="doc-entry" id="v-ycbcr-cr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ycbcr-cr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-ycbcr-cr" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L176" title="View source at line 176">Source</a></span></div>
<div class="doc-body">

The red-difference chroma plane.

</div>
</article>

<article class="doc-entry" id="v-ycbcr-from-planes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ycbcr-from-planes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ChromaRatio" title="image/jpeg.ChromaRatio">ChromaRatio</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a></code><span class="doc-sig-links"><a href="#v-ycbcr-from-planes" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L139" title="View source at line 139">Source</a></span></div>
<div class="doc-body">

A YCbCr image over existing planes; None when a stride is narrower than its plane or a plane is too short.

</div>
</article>

<article class="doc-entry" id="v-ycbcr-height">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ycbcr-height</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-ycbcr-height" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L156" title="View source at line 156">Source</a></span></div>
<div class="doc-body">

The height in pixels.

</div>
</article>

<article class="doc-entry" id="v-ycbcr-image">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ycbcr-image</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ChromaRatio" title="image/jpeg.ChromaRatio">ChromaRatio</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a></code><span class="doc-sig-links"><a href="#v-ycbcr-image" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L132" title="View source at line 132">Source</a></span></div>
<div class="doc-body">

A zeroed YCbCr image with tight strides.

</div>
</article>

<article class="doc-entry" id="v-ycbcr-ratio">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ycbcr-ratio</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-ChromaRatio" title="image/jpeg.ChromaRatio">ChromaRatio</a></code><span class="doc-sig-links"><a href="#v-ycbcr-ratio" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L148" title="View source at line 148">Source</a></span></div>
<div class="doc-body">

The chroma ratio.

</div>
</article>

<article class="doc-entry" id="v-ycbcr-to-raster">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ycbcr-to-raster</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code><span class="doc-sig-links"><a href="#v-ycbcr-to-raster" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L189" title="View source at line 189">Source</a></span></div>
<div class="doc-body">

Convert to an Rgb8 raster with the 8-bit YCbCr to RGB conversion, taking each pixel's chroma from the
sample covering it; four pixels per kernel step.

</div>
</article>

<article class="doc-entry" id="v-ycbcr-width">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ycbcr-width</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-ycbcr-width" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L152" title="View source at line 152">Source</a></span></div>
<div class="doc-body">

The width in pixels.

</div>
</article>

<article class="doc-entry" id="v-ycbcr-y">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ycbcr-y</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-ycbcr-y" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L168" title="View source at line 168">Source</a></span></div>
<div class="doc-body">

The luma plane.

</div>
</article>

<article class="doc-entry" id="v-ycbcr-y-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ycbcr-y-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-ycbcr-y-offset" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L180" title="View source at line 180">Source</a></span></div>
<div class="doc-body">

The luma offset of pixel (x, y).

</div>
</article>

<article class="doc-entry" id="v-ycbcr-y-stride">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ycbcr-y-stride</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/jpeg/#t-YcbcrImage" title="image/jpeg.YcbcrImage">YcbcrImage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-ycbcr-y-stride" title="Permalink">#</a><a href="/packages/stdlib/image/jpeg/source/#L160" title="View source at line 160">Source</a></span></div>
<div class="doc-body">

Bytes between vertically adjacent luma samples.

</div>
</article>
