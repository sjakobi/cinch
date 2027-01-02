# image/decode

Format-sniffing image decoder and extensible format registry (image decoding, `image.DecodeConfig`, and `image.RegisterFormat`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import image/decode</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/image/decode/source/">View source</a><a href="/packages/search/?q=%2Bimage/decode">Search module</a><a href="/reference-sources/image/decode.cinch" download="decode.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/list](../data/list.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [image/gif](gif.md), [image/jpeg](jpeg.md), [image/png](png.md), [image/raster](raster.md), [relation/eq](../relation/eq.md).

<details class="doc-notes"><summary>Module notes</summary>

Format-sniffing image decoder and extensible format registry (image decoding,
`image.DecodeConfig`, and `image.RegisterFormat`). Supports `?`-wildcard magic
headers and ships built-in registrations for PNG, JPEG, and GIF.

</details>

<details class="doc-synopsis"><summary>Synopsis (20 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Config">Config</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Config</strong></code></li><li><a class="syn-name" href="#t-DecodeError">DecodeError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DecodeError</strong></code></li><li><a class="syn-name" href="#t-Registration">Registration</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Registration</strong></code></li><li><a class="syn-name" href="#t-Registry">Registry</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Registry</strong></code></li><li><a class="syn-name" href="#v-config">config</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-PixelFormat" title="image/raster.PixelFormat">PixelFormat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Config" title="image/decode.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-format">config-format</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-format</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Config" title="image/decode.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-config-height">config-height</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-height</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Config" title="image/decode.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-config-pixel-format">config-pixel-format</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-pixel-format</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Config" title="image/decode.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-PixelFormat" title="image/raster.PixelFormat">PixelFormat</a></code></li><li><a class="syn-name" href="#v-config-width">config-width</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-width</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Config" title="image/decode.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-decode">decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-DecodeError" title="image/decode.DecodeError">DecodeError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code></li><li><a class="syn-name" href="#v-decode-config">decode-config</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-config</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-DecodeError" title="image/decode.DecodeError">DecodeError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Config" title="image/decode.Config">Config</a></code></li><li><a class="syn-name" href="#v-decode-config-with">decode-config-with</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-config-with</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Registry" title="image/decode.Registry">Registry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-DecodeError" title="image/decode.DecodeError">DecodeError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Config" title="image/decode.Config">Config</a></code></li><li><a class="syn-name" href="#v-decode-with">decode-with</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-with</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Registry" title="image/decode.Registry">Registry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-DecodeError" title="image/decode.DecodeError">DecodeError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code></li><li><a class="syn-name" href="#v-default-image-registry">default-image-registry</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">default-image-registry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Registry" title="image/decode.Registry">Registry</a></code></li><li><a class="syn-name" href="#v-empty-image-registry">empty-image-registry</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">empty-image-registry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Registry" title="image/decode.Registry">Registry</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-DecodeError" title="image/decode.DecodeError">DecodeError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-magic-match">magic-match</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">magic-match</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-register-image-format">register-image-format</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">register-image-format</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Registry" title="image/decode.Registry">Registry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-DecodeError" title="image/decode.DecodeError">DecodeError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-DecodeError" title="image/decode.DecodeError">DecodeError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Config" title="image/decode.Config">Config</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Registry" title="image/decode.Registry">Registry</a></code></li><li><a class="syn-name" href="#v-sniff">sniff</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sniff</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-sniff-with">sniff-with</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sniff-with</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Registry" title="image/decode.Registry">Registry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Config">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Config</strong></code><span class="doc-sig-links"><a href="#t-Config" title="Permalink">#</a><a href="/packages/stdlib/image/decode/source/#L32" title="View source at line 32">Source</a></span></div>
<div class="doc-body">

Decoded image dimensions, pixel format, and format name (e.g. `"png"`, `"jpeg"`, `"gif"`).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Config"><code><strong class="tok-constructor">Config</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-PixelFormat" title="image/raster.PixelFormat">PixelFormat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Config" title="image/decode.Config">Config</a></code><div class="doc-child-prose">Width, height, pixel format, and format name.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-DecodeError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DecodeError</strong></code><span class="doc-sig-links"><a href="#t-DecodeError" title="Permalink">#</a><a href="/packages/stdlib/image/decode/source/#L57" title="View source at line 57">Source</a></span></div>
<div class="doc-body">

Errors produced by format sniffing or dispatching.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-UnknownFormat"><code><strong class="tok-constructor">UnknownFormat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-DecodeError" title="image/decode.DecodeError">DecodeError</a></code><div class="doc-child-prose">No registered magic header matched the input bytes.</div></li><li id="k-FormatError"><code><strong class="tok-constructor">FormatError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-DecodeError" title="image/decode.DecodeError">DecodeError</a></code><div class="doc-child-prose">A matched decoder reported a format-specific error (format name and message).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Registration">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Registration</strong></code><span class="doc-sig-links"><a href="#t-Registration" title="Permalink">#</a><a href="/packages/stdlib/image/decode/source/#L70" title="View source at line 70">Source</a></span></div>
<div class="doc-body">

One registered format: name, magic pattern (`?` = 63 matches any byte), decoder, and config decoder.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Registration"><code><strong class="tok-constructor">Registration</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-DecodeError" title="image/decode.DecodeError">DecodeError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-DecodeError" title="image/decode.DecodeError">DecodeError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Config" title="image/decode.Config">Config</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Registration" title="image/decode.Registration">Registration</a></code><div class="doc-child-prose">Format name, magic bytes, full decoder, and header-only config decoder.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Registry">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Registry</strong></code><span class="doc-sig-links"><a href="#t-Registry" title="Permalink">#</a><a href="/packages/stdlib/image/decode/source/#L75" title="View source at line 75">Source</a></span></div>
<div class="doc-body">

Ordered list of registered image formats (checked in registration order).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Registry"><code><strong class="tok-constructor">Registry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Registration" title="image/decode.Registration">Registration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Registry" title="image/decode.Registry">Registry</a></code><div class="doc-child-prose">Private list of format registrations.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-config">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-PixelFormat" title="image/raster.PixelFormat">PixelFormat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Config" title="image/decode.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config" title="Permalink">#</a><a href="/packages/stdlib/image/decode/source/#L37" title="View source at line 37">Source</a></span></div>
<div class="doc-body">

Construct an `ImageConfig`.

</div>
</article>

<article class="doc-entry" id="v-config-format">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-format</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Config" title="image/decode.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-config-format" title="Permalink">#</a><a href="/packages/stdlib/image/decode/source/#L53" title="View source at line 53">Source</a></span></div>
<div class="doc-body">

Registered format name (such as `"png"`, `"jpeg"`, or `"gif"`).

</div>
</article>

<article class="doc-entry" id="v-config-height">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-height</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Config" title="image/decode.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-config-height" title="Permalink">#</a><a href="/packages/stdlib/image/decode/source/#L45" title="View source at line 45">Source</a></span></div>
<div class="doc-body">

Height in pixels.

</div>
</article>

<article class="doc-entry" id="v-config-pixel-format">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-pixel-format</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Config" title="image/decode.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-PixelFormat" title="image/raster.PixelFormat">PixelFormat</a></code><span class="doc-sig-links"><a href="#v-config-pixel-format" title="Permalink">#</a><a href="/packages/stdlib/image/decode/source/#L49" title="View source at line 49">Source</a></span></div>
<div class="doc-body">

Raster pixel format produced by decoding.

</div>
</article>

<article class="doc-entry" id="v-config-width">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-width</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Config" title="image/decode.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-config-width" title="Permalink">#</a><a href="/packages/stdlib/image/decode/source/#L41" title="View source at line 41">Source</a></span></div>
<div class="doc-body">

Width in pixels.

</div>
</article>

<article class="doc-entry" id="v-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-DecodeError" title="image/decode.DecodeError">DecodeError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code><span class="doc-sig-links"><a href="#v-decode" title="Permalink">#</a><a href="/packages/stdlib/image/decode/source/#L203" title="View source at line 203">Source</a></span></div>
<div class="doc-body">

Decode an image using `default-image-registry`, returning `(Raster, format-name)`.

</div>
</article>

<article class="doc-entry" id="v-decode-config">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-config</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-DecodeError" title="image/decode.DecodeError">DecodeError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Config" title="image/decode.Config">Config</a></code><span class="doc-sig-links"><a href="#v-decode-config" title="Permalink">#</a><a href="/packages/stdlib/image/decode/source/#L214" title="View source at line 214">Source</a></span></div>
<div class="doc-body">

Decode image metadata without decompressing pixels using `default-image-registry`.

</div>
</article>

<article class="doc-entry" id="v-decode-config-with">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-config-with</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Registry" title="image/decode.Registry">Registry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-DecodeError" title="image/decode.DecodeError">DecodeError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Config" title="image/decode.Config">Config</a></code><span class="doc-sig-links"><a href="#v-decode-config-with" title="Permalink">#</a><a href="/packages/stdlib/image/decode/source/#L207" title="View source at line 207">Source</a></span></div>
<div class="doc-body">

Decode image metadata without decompressing pixels using a custom registry.

</div>
</article>

<article class="doc-entry" id="v-decode-with">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-with</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Registry" title="image/decode.Registry">Registry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-DecodeError" title="image/decode.DecodeError">DecodeError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code><span class="doc-sig-links"><a href="#v-decode-with" title="Permalink">#</a><a href="/packages/stdlib/image/decode/source/#L194" title="View source at line 194">Source</a></span></div>
<div class="doc-body">

Decode an image using a custom registry, returning `(Raster, format-name)`.

</div>
</article>

<article class="doc-entry" id="v-default-image-registry">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">default-image-registry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Registry" title="image/decode.Registry">Registry</a></code><span class="doc-sig-links"><a href="#v-default-image-registry" title="Permalink">#</a><a href="/packages/stdlib/image/decode/source/#L167" title="View source at line 167">Source</a></span></div>
<div class="doc-body">

Default registry containing PNG, JPEG, and GIF.

</div>
</article>

<article class="doc-entry" id="v-empty-image-registry">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">empty-image-registry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Registry" title="image/decode.Registry">Registry</a></code><span class="doc-sig-links"><a href="#v-empty-image-registry" title="Permalink">#</a><a href="/packages/stdlib/image/decode/source/#L80" title="View source at line 80">Source</a></span></div>
<div class="doc-body">

An empty format registry.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-DecodeError" title="image/decode.DecodeError">DecodeError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/image/decode/source/#L64" title="View source at line 64">Source</a></span></div>
<div class="doc-body">

Render an image decode error as text.

</div>
</article>

<article class="doc-entry" id="v-magic-match">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">magic-match</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-magic-match" title="Permalink">#</a><a href="/packages/stdlib/image/decode/source/#L95" title="View source at line 95">Source</a></span></div>
<div class="doc-body">

Match `magic` against the prefix of `input`; byte 63 (`'?'`) matches any single byte.

</div>
</article>

<article class="doc-entry" id="v-register-image-format">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">register-image-format</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Registry" title="image/decode.Registry">Registry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-DecodeError" title="image/decode.DecodeError">DecodeError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/raster/#t-Raster" title="image/raster.Raster">Raster</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-DecodeError" title="image/decode.DecodeError">DecodeError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Config" title="image/decode.Config">Config</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Registry" title="image/decode.Registry">Registry</a></code><span class="doc-sig-links"><a href="#v-register-image-format" title="Permalink">#</a><a href="/packages/stdlib/image/decode/source/#L84" title="View source at line 84">Source</a></span></div>
<div class="doc-body">

Register a format at the end of the registry, preserving registration order.

</div>
</article>

<article class="doc-entry" id="v-sniff">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sniff</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-sniff" title="Permalink">#</a><a href="/packages/stdlib/image/decode/source/#L190" title="View source at line 190">Source</a></span></div>
<div class="doc-body">

Sniff the format name using `default-image-registry` (`"png"`, `"jpeg"`, `"gif"`).

</div>
</article>

<article class="doc-entry" id="v-sniff-with">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sniff-with</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/image/decode/#t-Registry" title="image/decode.Registry">Registry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-sniff-with" title="Permalink">#</a><a href="/packages/stdlib/image/decode/source/#L183" title="View source at line 183">Source</a></span></div>
<div class="doc-body">

Sniff the format name using a custom registry.

</div>
</article>
