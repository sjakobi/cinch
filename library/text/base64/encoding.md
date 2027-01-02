# text/base64/encoding

Configurable Base64 byte alphabets, padding and strict trailing bits, SIMD codecs, persistent states and checked caller buffers.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/base64/encoding</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/base64/encoding/source/">View source</a><a href="/packages/search/?q=%2Btext/base64/encoding">Search module</a><a href="/reference-sources/text/base64/encoding.cinch" download="encoding.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [data/wide](../../data/wide.md).

<details class="doc-notes"><summary>Module notes</summary>

Configurable Base64 byte encodings with portable 128-bit SIMD quanta and persistent incremental state.
Alphabets and padding preserve exact byte values, including non-UTF-8 values.
Decoders ignore CR/LF, preserve completed output before failures, and count
original input bytes in diagnostics. Strict mode rejects nonzero unused bits.
All returned buffers are fresh; no caller-owned buffer aliases retained state.

</details>

<details class="doc-synopsis"><summary>Synopsis (35 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-ConfigError">ConfigError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ConfigError</strong></code></li><li><a class="syn-name" href="#t-Decoder">Decoder</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Decoder</strong></code></li><li><a class="syn-name" href="#t-Encoder">Encoder</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Encoder</strong></code></li><li><a class="syn-name" href="#t-Encoding">Encoding</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Encoding</strong></code></li><li><a class="syn-name" href="#t-InputError">InputError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">InputError</strong></code></li><li><a class="syn-name" href="#v-alphabet">alphabet</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">alphabet</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-config-error-message">config-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-ConfigError" title="text/base64/encoding.ConfigError">ConfigError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-decode-append">decode-append</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a>)</code></li><li><a class="syn-name" href="#v-decode-bytes">decode-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-decode-into">decode-into</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a>)</code></li><li><a class="syn-name" href="#v-decode-prefix">decode-prefix</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a>)</code></li><li><a class="syn-name" href="#v-decode-text">decode-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a>)</code></li><li><a class="syn-name" href="#v-decoded-length">decoded-length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoded-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-decoder">decoder</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Decoder" title="text/base64/encoding.Decoder">Decoder</a></code></li><li><a class="syn-name" href="#v-decoder-error">decoder-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Decoder" title="text/base64/encoding.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a></code></li><li><a class="syn-name" href="#v-decoder-feed">decoder-feed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder-feed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Decoder" title="text/base64/encoding.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Decoder" title="text/base64/encoding.Decoder">Decoder</a>)</code></li><li><a class="syn-name" href="#v-decoder-finish">decoder-finish</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder-finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Decoder" title="text/base64/encoding.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a>)</code></li><li><a class="syn-name" href="#v-encode-append">encode-append</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode-bytes">encode-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode-into">encode-into</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-encode-text">encode-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-encoded-length">encoded-length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoded-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-encoder">encoder</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoder" title="text/base64/encoding.Encoder">Encoder</a></code></li><li><a class="syn-name" href="#v-encoder-feed">encoder-feed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoder-feed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoder" title="text/base64/encoding.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoder" title="text/base64/encoding.Encoder">Encoder</a>)</code></li><li><a class="syn-name" href="#v-encoder-finish">encoder-finish</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoder-finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoder" title="text/base64/encoding.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encoding">encoding</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-ConfigError" title="text/base64/encoding.ConfigError">ConfigError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a></code></li><li><a class="syn-name" href="#v-input-error-message">input-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">input-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-input-error-offset">input-error-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">input-error-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-padding">padding</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">padding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-raw-standard-encoding">raw-standard-encoding</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-standard-encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a></code></li><li><a class="syn-name" href="#v-raw-url-encoding">raw-url-encoding</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-url-encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a></code></li><li><a class="syn-name" href="#v-standard-encoding">standard-encoding</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">standard-encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a></code></li><li><a class="syn-name" href="#v-strict">strict</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">strict</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a></code></li><li><a class="syn-name" href="#v-url-encoding">url-encoding</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">url-encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a></code></li><li><a class="syn-name" href="#v-with-padding">with-padding</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-padding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-ConfigError" title="text/base64/encoding.ConfigError">ConfigError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-ConfigError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ConfigError</strong></code><span class="doc-sig-links"><a href="#t-ConfigError" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L36" title="View source at line 36">Source</a></span></div>
<div class="doc-body">

Invalid alphabet or padding configuration, returned without mutating caller storage.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AlphabetLength"><code><strong class="tok-constructor">AlphabetLength</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-ConfigError" title="text/base64/encoding.ConfigError">ConfigError</a></code><div class="doc-child-prose">Actual alphabet length; exactly 64 bytes are required.</div></li><li id="k-AlphabetNewline"><code><strong class="tok-constructor">AlphabetNewline</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-ConfigError" title="text/base64/encoding.ConfigError">ConfigError</a></code><div class="doc-child-prose">Original alphabet offset of a forbidden CR or LF byte.</div></li><li id="k-AlphabetDuplicate"><code><strong class="tok-constructor">AlphabetDuplicate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-ConfigError" title="text/base64/encoding.ConfigError">ConfigError</a></code><div class="doc-child-prose">Original alphabet offset of a repeated byte.</div></li><li id="k-PaddingValue"><code><strong class="tok-constructor">PaddingValue</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-ConfigError" title="text/base64/encoding.ConfigError">ConfigError</a></code><div class="doc-child-prose">Rejected padding value: CR, LF or a number above 255.</div></li><li id="k-PaddingCollision"><code><strong class="tok-constructor">PaddingCollision</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-ConfigError" title="text/base64/encoding.ConfigError">ConfigError</a></code><div class="doc-child-prose">Rejected padding byte that is already an alphabet symbol.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Decoder">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Decoder</strong></code><span class="doc-sig-links"><a href="#t-Decoder" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L340" title="View source at line 340">Source</a></span></div>
<div class="doc-body">

Immutable decoder with a packed partial quantum, absolute offsets and sticky error.

</div>
</article>

<article class="doc-entry" id="t-Encoder">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Encoder</strong></code><span class="doc-sig-links"><a href="#t-Encoder" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L319" title="View source at line 319">Source</a></span></div>
<div class="doc-body">

Immutable encoding continuation with at most two copied pending input bytes.

</div>
</article>

<article class="doc-entry" id="t-Encoding">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Encoding</strong></code><span class="doc-sig-links"><a href="#t-Encoding" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L31" title="View source at line 31">Source</a></span></div>
<div class="doc-body">

Opaque immutable alphabet, optional padding and trailing-bit validation policy.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Encoding"><code><strong class="tok-constructor">Encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a></code><div class="doc-child-prose">Mode 0/1 uses fixed SIMD mapping; mode 2 owns copied 64/256-byte lookup tables.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-InputError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">InputError</strong></code><span class="doc-sig-links"><a href="#t-InputError" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L283" title="View source at line 283">Source</a></span></div>
<div class="doc-body">

Precise original-byte failures and caller-buffer capacity failures.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidBase64Byte"><code><strong class="tok-constructor">InvalidBase64Byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a></code><div class="doc-child-prose">Invalid original byte offset followed by its byte value.</div></li><li id="k-TruncatedBase64Quantum"><code><strong class="tok-constructor">TruncatedBase64Quantum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a></code><div class="doc-child-prose">Original offset of the first symbol in an unfinished final quantum.</div></li><li id="k-InvalidBase64TrailingBits"><code><strong class="tok-constructor">InvalidBase64TrailingBits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a></code><div class="doc-child-prose">Original offset of the final alphabet symbol whose unused low bits are nonzero.</div></li><li id="k-ShortDestination"><code><strong class="tok-constructor">ShortDestination</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a></code><div class="doc-child-prose">Required and available destination capacity, with no destination mutation.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-alphabet">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">alphabet</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-alphabet" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L114" title="View source at line 114">Source</a></span></div>
<div class="doc-body">

Return an independent copy of the complete byte alphabet.

</div>
</article>

<article class="doc-entry" id="v-config-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-ConfigError" title="text/base64/encoding.ConfigError">ConfigError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-config-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L49" title="View source at line 49">Source</a></span></div>
<div class="doc-body">

Describe the first invalid alphabet position or rejected padding value.

</div>
</article>

<article class="doc-entry" id="v-decode-append">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a>)</code><span class="doc-sig-links"><a href="#v-decode-append" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L551" title="View source at line 551">Source</a></span></div>
<div class="doc-body">

Append decoded bytes to a copied prefix, preserving any later input failure.

</div>
</article>

<article class="doc-entry" id="v-decode-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decode-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L541" title="View source at line 541">Source</a></span></div>
<div class="doc-body">

Decode complete input atomically; use the prefix API when progress is needed on failure.

</div>
</article>

<article class="doc-entry" id="v-decode-into">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a>)</code><span class="doc-sig-links"><a href="#v-decode-into" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L556" title="View source at line 556">Source</a></span></div>
<div class="doc-body">

Decode into a checked capacity bound; complete decoding before copying makes overlap safe.
A short range fails before mutation, otherwise completed output is retained beside its input error.

</div>
</article>

<article class="doc-entry" id="v-decode-prefix">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a>)</code><span class="doc-sig-links"><a href="#v-decode-prefix" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L536" title="View source at line 536">Source</a></span></div>
<div class="doc-body">

Decode all bytes while preserving the completed prefix beside a later input error.

</div>
</article>

<article class="doc-entry" id="v-decode-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a>)</code><span class="doc-sig-links"><a href="#v-decode-text" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L547" title="View source at line 547">Source</a></span></div>
<div class="doc-body">

Decode text with original UTF-8 byte offsets while preserving completed output on error.

</div>
</article>

<article class="doc-entry" id="v-decoded-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoded-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-decoded-length" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L165" title="View source at line 165">Source</a></span></div>
<div class="doc-body">

Maximum decoded byte count for an encoded byte count; this does not validate the bytes.

</div>
</article>

<article class="doc-entry" id="v-decoder">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Decoder" title="text/base64/encoding.Decoder">Decoder</a></code><span class="doc-sig-links"><a href="#v-decoder" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L345" title="View source at line 345">Source</a></span></div>
<div class="doc-body">

Begin an independent decoder; CR/LF remain ignored even in strict mode.

</div>
</article>

<article class="doc-entry" id="v-decoder-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Decoder" title="text/base64/encoding.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a></code><span class="doc-sig-links"><a href="#v-decoder-error" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L349" title="View source at line 349">Source</a></span></div>
<div class="doc-body">

Observe a sticky failure after retaining all output returned with its feed.

</div>
</article>

<article class="doc-entry" id="v-decoder-feed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder-feed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Decoder" title="text/base64/encoding.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Decoder" title="text/base64/encoding.Decoder">Decoder</a>)</code><span class="doc-sig-links"><a href="#v-decoder-feed" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L366" title="View source at line 366">Source</a></span></div>
<div class="doc-body">

Feed encoded bytes, preserving complete output before any malformed byte or strict-bit error.

</div>
</article>

<article class="doc-entry" id="v-decoder-finish">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder-finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Decoder" title="text/base64/encoding.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a>)</code><span class="doc-sig-links"><a href="#v-decoder-finish" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L522" title="View source at line 522">Source</a></span></div>
<div class="doc-body">

Validate EOF and render an allowed unpadded tail, retaining strict trailing-bit failures.

</div>
</article>

<article class="doc-entry" id="v-encode-append">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-append" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L274" title="View source at line 274">Source</a></span></div>
<div class="doc-body">

Append encoded bytes to a copied prefix without changing either input buffer.

</div>
</article>

<article class="doc-entry" id="v-encode-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L264" title="View source at line 264">Source</a></span></div>
<div class="doc-body">

Encode into fresh bytes, preserving custom bytes without a UTF-8 conversion.

</div>
</article>

<article class="doc-entry" id="v-encode-into">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-encode-into" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L310" title="View source at line 310">Source</a></span></div>
<div class="doc-body">

Encode into a complete destination range after checking capacity and snapshotting overlap.

</div>
</article>

<article class="doc-entry" id="v-encode-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-encode-text" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L270" title="View source at line 270">Source</a></span></div>
<div class="doc-body">

Return text only when the exact encoded byte sequence is valid UTF-8.

</div>
</article>

<article class="doc-entry" id="v-encoded-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoded-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-encoded-length" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L159" title="View source at line 159">Source</a></span></div>
<div class="doc-body">

Exact output byte count, including any final padding.

</div>
</article>

<article class="doc-entry" id="v-encoder">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoder" title="text/base64/encoding.Encoder">Encoder</a></code><span class="doc-sig-links"><a href="#v-encoder" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L324" title="View source at line 324">Source</a></span></div>
<div class="doc-body">

Begin an encoding that emits full quanta until explicitly finished.

</div>
</article>

<article class="doc-entry" id="v-encoder-feed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoder-feed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoder" title="text/base64/encoding.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoder" title="text/base64/encoding.Encoder">Encoder</a>)</code><span class="doc-sig-links"><a href="#v-encoder-feed" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L328" title="View source at line 328">Source</a></span></div>
<div class="doc-body">

Emit complete three-byte quanta and copy only the remaining zero to two input bytes.

</div>
</article>

<article class="doc-entry" id="v-encoder-finish">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoder-finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoder" title="text/base64/encoding.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encoder-finish" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L336" title="View source at line 336">Source</a></span></div>
<div class="doc-body">

Render the final short quantum with the selected padding, preserving the original continuation.

</div>
</article>

<article class="doc-entry" id="v-encoding">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-ConfigError" title="text/base64/encoding.ConfigError">ConfigError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a></code><span class="doc-sig-links"><a href="#v-encoding" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L94" title="View source at line 94">Source</a></span></div>
<div class="doc-body">

Construct an independent encoding from 64 distinct non-newline bytes.
The default pad is '='. If that byte is in the custom alphabet, change or
disable padding before relying on an invertible final short quantum.

</div>
</article>

<article class="doc-entry" id="v-input-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">input-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-input-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L302" title="View source at line 302">Source</a></span></div>
<div class="doc-body">

Render a diagnostic with an original byte position or complete destination capacity.

</div>
</article>

<article class="doc-entry" id="v-input-error-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">input-error-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-InputError" title="text/base64/encoding.InputError">InputError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-input-error-offset" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L294" title="View source at line 294">Source</a></span></div>
<div class="doc-body">

Original byte position for an input failure; capacity failures return zero.

</div>
</article>

<article class="doc-entry" id="v-padding">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">padding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-padding" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L122" title="View source at line 122">Source</a></span></div>
<div class="doc-body">

Observe the optional one-byte padding policy.

</div>
</article>

<article class="doc-entry" id="v-raw-standard-encoding">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-standard-encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a></code><span class="doc-sig-links"><a href="#v-raw-standard-encoding" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L66" title="View source at line 66">Source</a></span></div>
<div class="doc-body">

Standard alphabet without padding.

</div>
</article>

<article class="doc-entry" id="v-raw-url-encoding">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-url-encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a></code><span class="doc-sig-links"><a href="#v-raw-url-encoding" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L70" title="View source at line 70">Source</a></span></div>
<div class="doc-body">

URL alphabet without padding.

</div>
</article>

<article class="doc-entry" id="v-standard-encoding">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">standard-encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a></code><span class="doc-sig-links"><a href="#v-standard-encoding" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L58" title="View source at line 58">Source</a></span></div>
<div class="doc-body">

Standard alphabet with equals-sign padding and permissive unused trailing bits.

</div>
</article>

<article class="doc-entry" id="v-strict">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">strict</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a></code><span class="doc-sig-links"><a href="#v-strict" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L155" title="View source at line 155">Source</a></span></div>
<div class="doc-body">

Copy the encoding with unused trailing-bit validation enabled; encoding output is unchanged.

</div>
</article>

<article class="doc-entry" id="v-url-encoding">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">url-encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a></code><span class="doc-sig-links"><a href="#v-url-encoding" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L62" title="View source at line 62">Source</a></span></div>
<div class="doc-body">

URL alphabet with hyphen/underscore symbols and equals-sign padding.

</div>
</article>

<article class="doc-entry" id="v-with-padding">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-padding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-ConfigError" title="text/base64/encoding.ConfigError">ConfigError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/encoding/#t-Encoding" title="text/base64/encoding.Encoding">Encoding</a></code><span class="doc-sig-links"><a href="#v-with-padding" title="Permalink">#</a><a href="/packages/stdlib/text/base64/encoding/source/#L146" title="View source at line 146">Source</a></span></div>
<div class="doc-body">

Select a validated padding byte, or None for unpadded output.

</div>
</article>
