# text/base32

Configurable Base32 byte alphabets and padding, SIMD codecs, prefix/caller-buffer operations and persistent incremental states.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/base32</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/base32/source/">View source</a><a href="/packages/search/?q=%2Btext/base32">Search module</a><a href="/reference-sources/text/base32.cinch" download="base32.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/char](../data/char.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md).

<details class="doc-notes"><summary>Module notes</summary>

RFC 4648 Base32 with fixed or custom byte alphabets and optional byte padding.
Fixed-alphabet text conveniences accept uppercase symbols and return atomic
errors. Configurable byte APIs preserve complete output before a later error,
count positions in original bytes and provide persistent encoder/decoder state.
CR and LF are ignored. Final lengths, padding and trailing data are validated;
unused low symbol bits are discarded. Complete quanta use portable 128-bit
SIMD and SWAR; custom lookup tables are private, immutable copies of caller bytes.

</details>

<details class="doc-synopsis"><summary>Synopsis (38 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Alphabet">Alphabet</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Alphabet</strong></code></li><li><a class="syn-name" href="#t-ConfigError">ConfigError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ConfigError</strong></code></li><li><a class="syn-name" href="#t-Decoder">Decoder</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Decoder</strong></code></li><li><a class="syn-name" href="#t-Encoder">Encoder</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Encoder</strong></code></li><li><a class="syn-name" href="#t-Encoding">Encoding</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Encoding</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-InputError">InputError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">InputError</strong></code></li><li><a class="syn-name" href="#v-base32-encode-into">base32-encode-into</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">base32-encode-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-InputError" title="text/base32.InputError">InputError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-config-error-message">config-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-ConfigError" title="text/base32.ConfigError">ConfigError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-decode">decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Alphabet" title="text/base32.Alphabet">Alphabet</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Error" title="text/base32.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-decode-append">decode-append</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-InputError" title="text/base32.InputError">InputError</a>)</code></li><li><a class="syn-name" href="#v-decode-bytes">decode-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-InputError" title="text/base32.InputError">InputError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-decode-into">decode-into</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-InputError" title="text/base32.InputError">InputError</a>)</code></li><li><a class="syn-name" href="#v-decode-prefix">decode-prefix</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-InputError" title="text/base32.InputError">InputError</a>)</code></li><li><a class="syn-name" href="#v-decode-text">decode-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-InputError" title="text/base32.InputError">InputError</a>)</code></li><li><a class="syn-name" href="#v-decoded-length">decoded-length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoded-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-decoder">decoder</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Decoder" title="text/base32.Decoder">Decoder</a></code></li><li><a class="syn-name" href="#v-decoder-error">decoder-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Decoder" title="text/base32.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-InputError" title="text/base32.InputError">InputError</a></code></li><li><a class="syn-name" href="#v-decoder-feed">decoder-feed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder-feed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Decoder" title="text/base32.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Decoder" title="text/base32.Decoder">Decoder</a>)</code></li><li><a class="syn-name" href="#v-decoder-finish">decoder-finish</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder-finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Decoder" title="text/base32.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-InputError" title="text/base32.InputError">InputError</a>)</code></li><li><a class="syn-name" href="#v-encode">encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Alphabet" title="text/base32.Alphabet">Alphabet</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-encode-append">encode-append</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode-bytes">encode-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode-text">encode-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-encoded-length">encoded-length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoded-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-encoder">encoder</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoder" title="text/base32.Encoder">Encoder</a></code></li><li><a class="syn-name" href="#v-encoder-feed">encoder-feed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoder-feed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoder" title="text/base32.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoder" title="text/base32.Encoder">Encoder</a>)</code></li><li><a class="syn-name" href="#v-encoder-finish">encoder-finish</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoder-finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoder" title="text/base32.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encoding">encoding</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-ConfigError" title="text/base32.ConfigError">ConfigError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a></code></li><li><a class="syn-name" href="#v-encoding-alphabet">encoding-alphabet</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoding-alphabet</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encoding-padding">encoding-padding</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoding-padding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-hex-encoding">hex-encoding</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hex-encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a></code></li><li><a class="syn-name" href="#v-input-error-message">input-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">input-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-InputError" title="text/base32.InputError">InputError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-input-error-offset">input-error-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">input-error-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-InputError" title="text/base32.InputError">InputError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-raw-decode">raw-decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Alphabet" title="text/base32.Alphabet">Alphabet</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Error" title="text/base32.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-raw-encode">raw-encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Alphabet" title="text/base32.Alphabet">Alphabet</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-standard-encoding">standard-encoding</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">standard-encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a></code></li><li><a class="syn-name" href="#v-with-padding">with-padding</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-padding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-ConfigError" title="text/base32.ConfigError">ConfigError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Alphabet">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Alphabet</strong></code><span class="doc-sig-links"><a href="#t-Alphabet" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L39" title="View source at line 39">Source</a></span></div>
<div class="doc-body">

The fixed 32-symbol alphabet for a Base32 encoding.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Standard"><code><strong class="tok-constructor">Standard</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Alphabet" title="text/base32.Alphabet">Alphabet</a></code><div class="doc-child-prose">The RFC 4648 alphabet A through Z followed by 2 through 7.</div></li><li id="k-Hex"><code><strong class="tok-constructor">Hex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Alphabet" title="text/base32.Alphabet">Alphabet</a></code><div class="doc-child-prose">The RFC 4648 extended-hex alphabet 0 through 9 followed by A through V.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ConfigError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ConfigError</strong></code><span class="doc-sig-links"><a href="#t-ConfigError" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L420" title="View source at line 420">Source</a></span></div>
<div class="doc-body">

Invalid alphabet or padding configuration; construction never changes caller storage.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AlphabetLength"><code><strong class="tok-constructor">AlphabetLength</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-ConfigError" title="text/base32.ConfigError">ConfigError</a></code><div class="doc-child-prose">The supplied alphabet byte count differs from the required 32.</div></li><li id="k-AlphabetNewline"><code><strong class="tok-constructor">AlphabetNewline</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-ConfigError" title="text/base32.ConfigError">ConfigError</a></code><div class="doc-child-prose">An alphabet contains CR or LF at the given byte offset.</div></li><li id="k-AlphabetDuplicate"><code><strong class="tok-constructor">AlphabetDuplicate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-ConfigError" title="text/base32.ConfigError">ConfigError</a></code><div class="doc-child-prose">An alphabet byte at the given offset duplicates an earlier symbol.</div></li><li id="k-PaddingValue"><code><strong class="tok-constructor">PaddingValue</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-ConfigError" title="text/base32.ConfigError">ConfigError</a></code><div class="doc-child-prose">A padding value exceeds 255 or is CR or LF.</div></li><li id="k-PaddingCollision"><code><strong class="tok-constructor">PaddingCollision</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-ConfigError" title="text/base32.ConfigError">ConfigError</a></code><div class="doc-child-prose">A padding byte is already a symbol in the selected alphabet.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Decoder">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Decoder</strong></code><span class="doc-sig-links"><a href="#t-Decoder" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L689" title="View source at line 689">Source</a></span></div>
<div class="doc-body">

Persistent decoding continuation with a packed unfinished quantum and sticky failure.

</div>
</article>

<article class="doc-entry" id="t-Encoder">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Encoder</strong></code><span class="doc-sig-links"><a href="#t-Encoder" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L665" title="View source at line 665">Source</a></span></div>
<div class="doc-body">

Persistent encoding continuation owning fewer than five pending input bytes.

</div>
</article>

<article class="doc-entry" id="t-Encoding">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Encoding</strong></code><span class="doc-sig-links"><a href="#t-Encoding" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L415" title="View source at line 415">Source</a></span></div>
<div class="doc-body">

An immutable byte alphabet, inverse lookup and optional one-byte padding policy.
Custom alphabets are copied. Fixed configurations use the existing SIMD classifiers.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Encoding"><code><strong class="tok-constructor">Encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a></code><div class="doc-child-prose">Private mode 0/1 selects a fixed alphabet; mode 2 owns exact 32/256-byte lookup tables.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L46" title="View source at line 46">Source</a></span></div>
<div class="doc-body">

Malformed input for the fixed-alphabet text conveniences; errors carry no partial output.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidBase32Character"><code><strong class="tok-constructor">InvalidBase32Character</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Error" title="text/base32.Error">Error</a></code><div class="doc-child-prose">A scalar outside the selected uppercase alphabet; CR and LF are ignored separately.</div></li><li id="k-InvalidBase32Length"><code><strong class="tok-constructor">InvalidBase32Length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Error" title="text/base32.Error">Error</a></code><div class="doc-child-prose">The number of alphabet symbols does not form a complete padded or raw final quantum.</div></li><li id="k-InvalidBase32Padding"><code><strong class="tok-constructor">InvalidBase32Padding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Error" title="text/base32.Error">Error</a></code><div class="doc-child-prose">Padding is forbidden, misplaced, incomplete, excessive, or followed by more data.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-InputError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">InputError</strong></code><span class="doc-sig-links"><a href="#t-InputError" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L632" title="View source at line 632">Source</a></span></div>
<div class="doc-body">

Invalid encoded bytes, an incomplete final quantum, or insufficient destination capacity.
Input positions count original bytes, including ignored CR and LF.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidBase32Byte"><code><strong class="tok-constructor">InvalidBase32Byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-InputError" title="text/base32.InputError">InputError</a></code><div class="doc-child-prose">Original zero-based byte offset followed by the invalid byte value.</div></li><li id="k-TruncatedBase32Quantum"><code><strong class="tok-constructor">TruncatedBase32Quantum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-InputError" title="text/base32.InputError">InputError</a></code><div class="doc-child-prose">Original byte offset of the first unfinished symbol and its non-newline quantum length.</div></li><li id="k-ShortDestination"><code><strong class="tok-constructor">ShortDestination</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-InputError" title="text/base32.InputError">InputError</a></code><div class="doc-child-prose">Required capacity and available capacity; no destination bytes were changed.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-base32-encode-into">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">base32-encode-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-InputError" title="text/base32.InputError">InputError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-base32-encode-into" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L656" title="View source at line 656">Source</a></span></div>
<div class="doc-body">

Encode into a complete checked destination interval, returning the written byte count.
Capacity is checked before mutation; a source snapshot makes overlap safe.

</div>
</article>

<article class="doc-entry" id="v-config-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-ConfigError" title="text/base32.ConfigError">ConfigError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-config-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L433" title="View source at line 433">Source</a></span></div>
<div class="doc-body">

Describe the precise alphabet offset or rejected padding value.

</div>
</article>

<article class="doc-entry" id="v-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Alphabet" title="text/base32.Alphabet">Alphabet</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Error" title="text/base32.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decode" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L205" title="View source at line 205">Source</a></span></div>
<div class="doc-body">

Decode padded Base32, ignoring CR/LF. Incomplete quanta, misplaced padding, lowercase and unknown symbols return named errors.

</div>
</article>

<article class="doc-entry" id="v-decode-append">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-InputError" title="text/base32.InputError">InputError</a>)</code><span class="doc-sig-links"><a href="#v-decode-append" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L827" title="View source at line 827">Source</a></span></div>
<div class="doc-body">

Append completed decoded bytes to a copied prefix, retaining a later malformed-input error.

</div>
</article>

<article class="doc-entry" id="v-decode-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-InputError" title="text/base32.InputError">InputError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decode-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L817" title="View source at line 817">Source</a></span></div>
<div class="doc-body">

Decode complete bytes atomically; use the prefix API when malformed-input progress is needed.

</div>
</article>

<article class="doc-entry" id="v-decode-into">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-InputError" title="text/base32.InputError">InputError</a>)</code><span class="doc-sig-links"><a href="#v-decode-into" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L834" title="View source at line 834">Source</a></span></div>
<div class="doc-body">

Decode into a checked destination and return progress plus a possible input error.
The actual completed output must fit before mutation. Decoding completes before
copying, so overlap is safe and valid padding never requires excess capacity.

</div>
</article>

<article class="doc-entry" id="v-decode-prefix">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-InputError" title="text/base32.InputError">InputError</a>)</code><span class="doc-sig-links"><a href="#v-decode-prefix" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L811" title="View source at line 811">Source</a></span></div>
<div class="doc-body">

Decode bytes with precise original offsets and retain all preceding complete output on error.

</div>
</article>

<article class="doc-entry" id="v-decode-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-InputError" title="text/base32.InputError">InputError</a>)</code><span class="doc-sig-links"><a href="#v-decode-text" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L823" title="View source at line 823">Source</a></span></div>
<div class="doc-body">

Decode UTF-8 text while preserving complete output and counting original UTF-8 byte offsets.

</div>
</article>

<article class="doc-entry" id="v-decoded-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoded-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-decoded-length" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L533" title="View source at line 533">Source</a></span></div>
<div class="doc-body">

Maximum decoded byte count from an encoded byte count; this does not validate input.
Newlines and padding can make the actual result shorter than this capacity bound.

</div>
</article>

<article class="doc-entry" id="v-decoder">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Decoder" title="text/base32.Decoder">Decoder</a></code><span class="doc-sig-links"><a href="#v-decoder" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L694" title="View source at line 694">Source</a></span></div>
<div class="doc-body">

Begin a strict byte decoder. CR/LF are ignored; padding and final lengths are validated.

</div>
</article>

<article class="doc-entry" id="v-decoder-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Decoder" title="text/base32.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-InputError" title="text/base32.InputError">InputError</a></code><span class="doc-sig-links"><a href="#v-decoder-error" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L698" title="View source at line 698">Source</a></span></div>
<div class="doc-body">

Observe a sticky feed failure while retaining any output returned with that feed.

</div>
</article>

<article class="doc-entry" id="v-decoder-feed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder-feed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Decoder" title="text/base32.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Decoder" title="text/base32.Decoder">Decoder</a>)</code><span class="doc-sig-links"><a href="#v-decoder-feed" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L703" title="View source at line 703">Source</a></span></div>
<div class="doc-body">

Emit complete quanta, preserving their output alongside a later sticky decoding failure.
An incomplete padded quantum is held until every required pad is validated.

</div>
</article>

<article class="doc-entry" id="v-decoder-finish">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder-finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Decoder" title="text/base32.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-InputError" title="text/base32.InputError">InputError</a>)</code><span class="doc-sig-links"><a href="#v-decoder-finish" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L797" title="View source at line 797">Source</a></span></div>
<div class="doc-body">

Validate EOF and render an allowed unpadded tail. Lengths 1, 3 and 6 are rejected.
Padded input requires every final pad; any data after a padded final quantum is invalid.

</div>
</article>

<article class="doc-entry" id="v-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Alphabet" title="text/base32.Alphabet">Alphabet</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-encode" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L117" title="View source at line 117">Source</a></span></div>
<div class="doc-body">

Encode with the selected alphabet and enough equals signs to complete an eight-character quantum. Empty input stays empty.

</div>
</article>

<article class="doc-entry" id="v-encode-append">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-append" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L622" title="View source at line 622">Source</a></span></div>
<div class="doc-body">

Append encoded bytes to a copied prefix without mutating or retaining either caller buffer.

</div>
</article>

<article class="doc-entry" id="v-encode-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L612" title="View source at line 612">Source</a></span></div>
<div class="doc-body">

Encode directly into fresh byte storage; arbitrary alphabet and padding bytes are preserved.

</div>
</article>

<article class="doc-entry" id="v-encode-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-encode-text" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L618" title="View source at line 618">Source</a></span></div>
<div class="doc-body">

Encode as text only when the exact encoded bytes form valid UTF-8.

</div>
</article>

<article class="doc-entry" id="v-encoded-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoded-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-encoded-length" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L526" title="View source at line 526">Source</a></span></div>
<div class="doc-body">

Exact encoded byte count for an input length, including the selected padding policy.

</div>
</article>

<article class="doc-entry" id="v-encoder">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoder" title="text/base32.Encoder">Encoder</a></code><span class="doc-sig-links"><a href="#v-encoder" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L670" title="View source at line 670">Source</a></span></div>
<div class="doc-body">

Begin an independent encoding; finish explicitly to emit its final short quantum.

</div>
</article>

<article class="doc-entry" id="v-encoder-feed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoder-feed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoder" title="text/base32.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoder" title="text/base32.Encoder">Encoder</a>)</code><span class="doc-sig-links"><a href="#v-encoder-feed" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L674" title="View source at line 674">Source</a></span></div>
<div class="doc-body">

Emit all complete five-byte quanta, retaining only a copied tail of at most four bytes.

</div>
</article>

<article class="doc-entry" id="v-encoder-finish">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoder-finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoder" title="text/base32.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encoder-finish" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L685" title="View source at line 685">Source</a></span></div>
<div class="doc-body">

Render the final short quantum and selected padding without changing the retained state.

</div>
</article>

<article class="doc-entry" id="v-encoding">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-ConfigError" title="text/base32.ConfigError">ConfigError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a></code><span class="doc-sig-links"><a href="#v-encoding" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L465" title="View source at line 465">Source</a></span></div>
<div class="doc-body">

Validate 32 distinct non-newline bytes and create an independent padded encoding.
Bytes above 127 retain their exact values. An equals-sign symbol is allowed;
select another padding byte or no padding before requiring an invertible tail.

</div>
</article>

<article class="doc-entry" id="v-encoding-alphabet">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoding-alphabet</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encoding-alphabet" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L485" title="View source at line 485">Source</a></span></div>
<div class="doc-body">

Return a fresh complete alphabet buffer, including for custom non-UTF-8 alphabets.

</div>
</article>

<article class="doc-entry" id="v-encoding-padding">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoding-padding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-encoding-padding" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L493" title="View source at line 493">Source</a></span></div>
<div class="doc-body">

Observe the optional padding byte; None selects an unpadded encoding.

</div>
</article>

<article class="doc-entry" id="v-hex-encoding">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hex-encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a></code><span class="doc-sig-links"><a href="#v-hex-encoding" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L446" title="View source at line 446">Source</a></span></div>
<div class="doc-body">

The extended-hex uppercase byte alphabet with equals-sign padding.

</div>
</article>

<article class="doc-entry" id="v-input-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">input-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-InputError" title="text/base32.InputError">InputError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-input-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L648" title="View source at line 648">Source</a></span></div>
<div class="doc-body">

Describe original-byte decoding failures or the complete required destination capacity.

</div>
</article>

<article class="doc-entry" id="v-input-error-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">input-error-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-InputError" title="text/base32.InputError">InputError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-input-error-offset" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L641" title="View source at line 641">Source</a></span></div>
<div class="doc-body">

Original input position associated with a malformed quantum; capacity errors return zero.

</div>
</article>

<article class="doc-entry" id="v-raw-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Alphabet" title="text/base32.Alphabet">Alphabet</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Error" title="text/base32.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-raw-decode" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L209" title="View source at line 209">Source</a></span></div>
<div class="doc-body">

Decode unpadded Base32, ignoring CR/LF. Padding and impossible final-quantum lengths are errors.

</div>
</article>

<article class="doc-entry" id="v-raw-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Alphabet" title="text/base32.Alphabet">Alphabet</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-raw-encode" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L108" title="View source at line 108">Source</a></span></div>
<div class="doc-body">

Encode with the selected alphabet and no padding. The output length is ceil(8 * byte-count / 5).

</div>
</article>

<article class="doc-entry" id="v-standard-encoding">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">standard-encoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a></code><span class="doc-sig-links"><a href="#v-standard-encoding" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L442" title="View source at line 442">Source</a></span></div>
<div class="doc-body">

The standard uppercase byte alphabet with equals-sign padding.

</div>
</article>

<article class="doc-entry" id="v-with-padding">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-padding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-ConfigError" title="text/base32.ConfigError">ConfigError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base32/#t-Encoding" title="text/base32.Encoding">Encoding</a></code><span class="doc-sig-links"><a href="#v-with-padding" title="Permalink">#</a><a href="/packages/stdlib/text/base32/source/#L512" title="View source at line 512">Source</a></span></div>
<div class="doc-body">

Copy an encoding with validated one-byte padding, or disable padding with None.
Newline values, values above 255 and alphabet collisions return named errors.

</div>
</article>
