# image/png

PNG decoding of every color type, depth and interlace method with SIMD scanline reconstruction, and PNG encoding.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import image/png</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/image/png/source/">View source</a><a href="/packages/search/?q=%2Bimage/png">Search module</a><a href="/reference-sources/image/png.cinch" download="png.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/bytes/word](../data/bytes/word.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md), [image/raster](raster.md), [text/checksum](../text/checksum.md), [text/flate](../text/flate.md), [text/zlib](../text/zlib.md).

<details class="doc-notes"><summary>Module notes</summary>

PNG images: decode every color type, bit depth and interlace method into rasters, and encode rasters.
Decoding verifies the signature and every chunk CRC, joins the IDAT stream
and inflates it, then reverses each scanline's filter in place: Up adds the
prior row sixteen bytes at a time in SIMD lanes, and Sub reconstructs sixteen
bytes per step with a lane-shift prefix scan specialized to the pixel size;
Average and Paeth depend on the byte to their left and run bytewise with a
branchless Paeth predictor. Samples below eight bits are widened (gray scaled
to the full range, palette indices kept), a gray or RGB transparency key
adds an alpha channel, and Adam7 passes are scattered into place. Encoding
writes a non-interlaced image, choosing each row's filter by the smallest sum
of absolute signed residuals.

</details>

<details class="doc-synopsis"><summary>Synopsis (24 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Compression">Compression</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Compression</strong></code></li><li><a class="syn-name" href="#t-EncodeOptions">EncodeOptions</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">EncodeOptions</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Meta">Meta</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Meta</strong></code></li><li><a class="syn-name" href="#t-Phys">Phys</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Phys</strong></code></li><li><a class="syn-name" href="#v-config">config</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Error" title="image/png.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-PixelFormat" title="image/raster.PixelFormat">PixelFormat</a>)</code></li><li><a class="syn-name" href="#v-decode">decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Error" title="image/png.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code></li><li><a class="syn-name" href="#v-decode-with-meta">decode-with-meta</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-with-meta</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Error" title="image/png.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a>)</code></li><li><a class="syn-name" href="#v-encode">encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode-options">encode-options</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Compression" title="image/png.Compression">Compression</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-EncodeOptions" title="image/png.EncodeOptions">EncodeOptions</a></code></li><li><a class="syn-name" href="#v-encode-options-with-meta">encode-options-with-meta</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-options-with-meta</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-EncodeOptions" title="image/png.EncodeOptions">EncodeOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-EncodeOptions" title="image/png.EncodeOptions">EncodeOptions</a></code></li><li><a class="syn-name" href="#v-encode-with-options">encode-with-options</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-with-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-EncodeOptions" title="image/png.EncodeOptions">EncodeOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Error" title="image/png.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-meta-empty">meta-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">meta-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a></code></li><li><a class="syn-name" href="#v-meta-gamma">meta-gamma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">meta-gamma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-meta-phys">meta-phys</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">meta-phys</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Phys" title="image/png.Phys">Phys</a></code></li><li><a class="syn-name" href="#v-meta-texts">meta-texts</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">meta-texts</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code></li><li><a class="syn-name" href="#v-meta-with-gamma">meta-with-gamma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">meta-with-gamma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a></code></li><li><a class="syn-name" href="#v-meta-with-phys">meta-with-phys</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">meta-with-phys</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Phys" title="image/png.Phys">Phys</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a></code></li><li><a class="syn-name" href="#v-meta-with-text">meta-with-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">meta-with-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a></code></li><li><a class="syn-name" href="#v-phys">phys</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">phys</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Phys" title="image/png.Phys">Phys</a></code></li><li><a class="syn-name" href="#v-phys-unit">phys-unit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">phys-unit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Phys" title="image/png.Phys">Phys</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-phys-x">phys-x</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">phys-x</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Phys" title="image/png.Phys">Phys</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-phys-y">phys-y</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">phys-y</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Phys" title="image/png.Phys">Phys</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Compression">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Compression</strong></code><span class="doc-sig-links"><a href="#t-Compression" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L132" title="View source at line 132">Source</a></span></div>
<div class="doc-body">

PNG encoder compression levels for DEFLATE stream encoding.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-DefaultCompression"><code><strong class="tok-constructor">DefaultCompression</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Compression" title="image/png.Compression">Compression</a></code><div class="doc-child-prose">Default DEFLATE compression.</div></li><li id="k-NoCompression"><code><strong class="tok-constructor">NoCompression</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Compression" title="image/png.Compression">Compression</a></code><div class="doc-child-prose">Uncompressed stored zlib blocks.</div></li><li id="k-BestSpeed"><code><strong class="tok-constructor">BestSpeed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Compression" title="image/png.Compression">Compression</a></code><div class="doc-child-prose">Fast DEFLATE compression.</div></li><li id="k-BestCompression"><code><strong class="tok-constructor">BestCompression</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Compression" title="image/png.Compression">Compression</a></code><div class="doc-child-prose">Maximum DEFLATE compression.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-EncodeOptions">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">EncodeOptions</strong></code><span class="doc-sig-links"><a href="#t-EncodeOptions" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L143" title="View source at line 143">Source</a></span></div>
<div class="doc-body">

PNG encoding options: compression level and optional ancillary metadata.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-EncodeOptions"><code><strong class="tok-constructor">EncodeOptions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Compression" title="image/png.Compression">Compression</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-EncodeOptions" title="image/png.EncodeOptions">EncodeOptions</a></code><div class="doc-child-prose">Compression level and ancillary metadata to emit.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L47" title="View source at line 47">Source</a></span></div>
<div class="doc-body">

A malformed or unsupported PNG file.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-BadSignature"><code><strong class="tok-constructor">BadSignature</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Error" title="image/png.Error">Error</a></code><div class="doc-child-prose">The eight-byte signature is missing.</div></li><li id="k-BadChunk"><code><strong class="tok-constructor">BadChunk</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Error" title="image/png.Error">Error</a></code><div class="doc-child-prose">The chunk at this offset is truncated or out of order.</div></li><li id="k-BadCrc"><code><strong class="tok-constructor">BadCrc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Error" title="image/png.Error">Error</a></code><div class="doc-child-prose">The chunk at this offset fails its CRC.</div></li><li id="k-BadHeader"><code><strong class="tok-constructor">BadHeader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Error" title="image/png.Error">Error</a></code><div class="doc-child-prose">The IHDR chunk is missing or describes an invalid image.</div></li><li id="k-MissingData"><code><strong class="tok-constructor">MissingData</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Error" title="image/png.Error">Error</a></code><div class="doc-child-prose">There is no image data, or an indexed image has no palette.</div></li><li id="k-BadData"><code><strong class="tok-constructor">BadData</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Error" title="image/png.Error">Error</a></code><div class="doc-child-prose">The compressed image data is malformed, too short, or uses an unknown filter.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Meta">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Meta</strong></code><span class="doc-sig-links"><a href="#t-Meta" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L93" title="View source at line 93">Source</a></span></div>
<div class="doc-body">

Ancillary PNG metadata: optional `gAMA` (gamma * 100000), optional `pHYs`, and `tEXt` keyword/value pairs.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Meta"><code><strong class="tok-constructor">Meta</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Phys" title="image/png.Phys">Phys</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a></code><div class="doc-child-prose">Gamma, physical dimensions, and text entries in document order.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Phys">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Phys</strong></code><span class="doc-sig-links"><a href="#t-Phys" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L72" title="View source at line 72">Source</a></span></div>
<div class="doc-body">

Physical pixel dimensions from a `pHYs` chunk: pixels per unit X, Y, and unit specifier (0 = unknown, 1 = meter).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Phys"><code><strong class="tok-constructor">Phys</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Phys" title="image/png.Phys">Phys</a></code><div class="doc-child-prose">X density, Y density, and unit specifier.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-config">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Error" title="image/png.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-PixelFormat" title="image/raster.PixelFormat">PixelFormat</a>)</code><span class="doc-sig-links"><a href="#v-config" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L214" title="View source at line 214">Source</a></span></div>
<div class="doc-body">

Read only the header: width, height and the raster format decoding would produce, without inflating
image data. Transparency is taken into account when a tRNS chunk precedes the first IDAT.

</div>
</article>

<article class="doc-entry" id="v-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Error" title="image/png.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a></code><span class="doc-sig-links"><a href="#v-decode" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L192" title="View source at line 192">Source</a></span></div>
<div class="doc-body">

Decode a complete PNG file into a `Raster`.

</div>
</article>

<article class="doc-entry" id="v-decode-with-meta">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-with-meta</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Error" title="image/png.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a>)</code><span class="doc-sig-links"><a href="#v-decode-with-meta" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L198" title="View source at line 198">Source</a></span></div>
<div class="doc-body">

Decode a complete PNG file together with its `gAMA`, `pHYs`, and `tEXt` ancillary metadata.

</div>
</article>

<article class="doc-entry" id="v-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L598" title="View source at line 598">Source</a></span></div>
<div class="doc-body">

Encode a raster as a non-interlaced PNG using default compression and no ancillary chunks.

</div>
</article>

<article class="doc-entry" id="v-encode-options">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Compression" title="image/png.Compression">Compression</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-EncodeOptions" title="image/png.EncodeOptions">EncodeOptions</a></code><span class="doc-sig-links"><a href="#v-encode-options" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L148" title="View source at line 148">Source</a></span></div>
<div class="doc-body">

Construct encoding options with the given compression level and empty metadata.

</div>
</article>

<article class="doc-entry" id="v-encode-options-with-meta">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-options-with-meta</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-EncodeOptions" title="image/png.EncodeOptions">EncodeOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-EncodeOptions" title="image/png.EncodeOptions">EncodeOptions</a></code><span class="doc-sig-links"><a href="#v-encode-options-with-meta" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L152" title="View source at line 152">Source</a></span></div>
<div class="doc-body">

Attach ancillary metadata to encoding options.

</div>
</article>

<article class="doc-entry" id="v-encode-with-options">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-with-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-EncodeOptions" title="image/png.EncodeOptions">EncodeOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-with-options" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L626" title="View source at line 626">Source</a></span></div>
<div class="doc-body">

Encode a raster as a non-interlaced PNG with explicit compression level and optional ancillary chunks.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Error" title="image/png.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L62" title="View source at line 62">Source</a></span></div>
<div class="doc-body">

Render a PNG error.

</div>
</article>

<article class="doc-entry" id="v-meta-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">meta-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a></code><span class="doc-sig-links"><a href="#v-meta-empty" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L98" title="View source at line 98">Source</a></span></div>
<div class="doc-body">

Empty ancillary metadata.

</div>
</article>

<article class="doc-entry" id="v-meta-gamma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">meta-gamma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-meta-gamma" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L102" title="View source at line 102">Source</a></span></div>
<div class="doc-body">

Decoded `gAMA` value (gamma * 100000), if present.

</div>
</article>

<article class="doc-entry" id="v-meta-phys">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">meta-phys</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Phys" title="image/png.Phys">Phys</a></code><span class="doc-sig-links"><a href="#v-meta-phys" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L106" title="View source at line 106">Source</a></span></div>
<div class="doc-body">

Decoded `pHYs` record, if present.

</div>
</article>

<article class="doc-entry" id="v-meta-texts">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">meta-texts</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code><span class="doc-sig-links"><a href="#v-meta-texts" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L110" title="View source at line 110">Source</a></span></div>
<div class="doc-body">

Decoded `tEXt` `(keyword, text)` entries in archive order.

</div>
</article>

<article class="doc-entry" id="v-meta-with-gamma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">meta-with-gamma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a></code><span class="doc-sig-links"><a href="#v-meta-with-gamma" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L114" title="View source at line 114">Source</a></span></div>
<div class="doc-body">

Set the `gAMA` value (gamma * 100000) on metadata.

</div>
</article>

<article class="doc-entry" id="v-meta-with-phys">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">meta-with-phys</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Phys" title="image/png.Phys">Phys</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a></code><span class="doc-sig-links"><a href="#v-meta-with-phys" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L118" title="View source at line 118">Source</a></span></div>
<div class="doc-body">

Set the `pHYs` physical pixel dimensions on metadata.

</div>
</article>

<article class="doc-entry" id="v-meta-with-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">meta-with-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Meta" title="image/png.Meta">Meta</a></code><span class="doc-sig-links"><a href="#v-meta-with-text" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L122" title="View source at line 122">Source</a></span></div>
<div class="doc-body">

Append a `tEXt` `(keyword, value)` chunk to metadata.

</div>
</article>

<article class="doc-entry" id="v-phys">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">phys</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Phys" title="image/png.Phys">Phys</a></code><span class="doc-sig-links"><a href="#v-phys" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L77" title="View source at line 77">Source</a></span></div>
<div class="doc-body">

Construct a `PngPhys` record.

</div>
</article>

<article class="doc-entry" id="v-phys-unit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">phys-unit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Phys" title="image/png.Phys">Phys</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-phys-unit" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L89" title="View source at line 89">Source</a></span></div>
<div class="doc-body">

Unit specifier (`0` = unknown aspect ratio, `1` = pixels per meter).

</div>
</article>

<article class="doc-entry" id="v-phys-x">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">phys-x</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Phys" title="image/png.Phys">Phys</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-phys-x" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L81" title="View source at line 81">Source</a></span></div>
<div class="doc-body">

Horizontal pixels per unit.

</div>
</article>

<article class="doc-entry" id="v-phys-y">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">phys-y</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/png/#t-Phys" title="image/png.Phys">Phys</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-phys-y" title="Permalink">#</a><a href="/packages/stdlib/image/png/source/#L85" title="View source at line 85">Source</a></span></div>
<div class="doc-body">

Vertical pixels per unit.

</div>
</article>
