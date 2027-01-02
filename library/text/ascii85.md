# text/ascii85

ASCII85 text, caller-buffer and incremental codecs with consumed-input progress, checked source offsets, SIMD groups and control-run scanning.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/ascii85</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/ascii85/source/">View source</a><a href="/packages/search/?q=%2Btext/ascii85">Search module</a><a href="/reference-sources/text/ascii85.cinch" download="ascii85.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md).

<details class="doc-notes"><summary>Module notes</summary>

ASCII85 byte encoding with incremental encoder and decoder state.
Four bytes become five symbols from ! through u; a complete zero word
becomes z. No document delimiters are added or accepted. Decoding ignores
bytes 0 through 32, counts errors in original input bytes, and accumulates
complete groups modulo 2^32, including noncanonical overflowing groups.
Complete groups use portable machine and SIMD digit arithmetic. Incremental calls
retain only an unfinished word; finishing emits the final short quantum.

</details>

<details class="doc-synopsis"><summary>Synopsis (22 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-BufferError">BufferError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BufferError</strong></code></li><li><a class="syn-name" href="#t-Decoder">Decoder</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Decoder</strong></code></li><li><a class="syn-name" href="#t-Encoder">Encoder</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Encoder</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#v-buffer-error-message">buffer-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">buffer-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-BufferError" title="text/ascii85.BufferError">BufferError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-decode">decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Error" title="text/ascii85.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-decode-at">decode-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-BufferError" title="text/ascii85.BufferError">BufferError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Error" title="text/ascii85.Error">Error</a>)</code></li><li><a class="syn-name" href="#v-decode-bytes">decode-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Error" title="text/ascii85.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-decode-into">decode-into</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-BufferError" title="text/ascii85.BufferError">BufferError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Error" title="text/ascii85.Error">Error</a>)</code></li><li><a class="syn-name" href="#v-decode-prefix">decode-prefix</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Error" title="text/ascii85.Error">Error</a>)</code></li><li><a class="syn-name" href="#v-decoder">decoder</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Decoder" title="text/ascii85.Decoder">Decoder</a></code></li><li><a class="syn-name" href="#v-decoder-feed">decoder-feed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder-feed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Decoder" title="text/ascii85.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Error" title="text/ascii85.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Decoder" title="text/ascii85.Decoder">Decoder</a>)</code></li><li><a class="syn-name" href="#v-decoder-finish">decoder-finish</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder-finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Decoder" title="text/ascii85.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Error" title="text/ascii85.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode">encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-encode-bytes">encode-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode-into">encode-into</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-BufferError" title="text/ascii85.BufferError">BufferError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-encoder">encoder</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Encoder" title="text/ascii85.Encoder">Encoder</a></code></li><li><a class="syn-name" href="#v-encoder-feed">encoder-feed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoder-feed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Encoder" title="text/ascii85.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Encoder" title="text/ascii85.Encoder">Encoder</a>)</code></li><li><a class="syn-name" href="#v-encoder-finish">encoder-finish</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoder-finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Encoder" title="text/ascii85.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Error" title="text/ascii85.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-error-offset">error-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Error" title="text/ascii85.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-max-encoded-length">max-encoded-length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-encoded-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-BufferError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BufferError</strong></code><span class="doc-sig-links"><a href="#t-BufferError" title="Permalink">#</a><a href="/packages/stdlib/text/ascii85/source/#L285" title="View source at line 285">Source</a></span></div>
<div class="doc-body">

A source offset or destination interval is outside its accessible buffer.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ShortDestination"><code><strong class="tok-constructor">ShortDestination</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-BufferError" title="text/ascii85.BufferError">BufferError</a></code><div class="doc-child-prose">Required bytes and available bytes; the destination has not been changed.</div></li><li id="k-InvalidSourceOffset"><code><strong class="tok-constructor">InvalidSourceOffset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-BufferError" title="text/ascii85.BufferError">BufferError</a></code><div class="doc-child-prose">Requested source offset and source length; no destination bytes were changed.</div></li><li id="k-InvalidDestinationOffset"><code><strong class="tok-constructor">InvalidDestinationOffset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-BufferError" title="text/ascii85.BufferError">BufferError</a></code><div class="doc-child-prose">Requested destination offset and destination length; no bytes were changed.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Decoder">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Decoder</strong></code><span class="doc-sig-links"><a href="#t-Decoder" title="Permalink">#</a><a href="/packages/stdlib/text/ascii85/source/#L56" title="View source at line 56">Source</a></span></div>
<div class="doc-body">

An immutable decoding continuation holding at most four pending symbols.

</div>
</article>

<article class="doc-entry" id="t-Encoder">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Encoder</strong></code><span class="doc-sig-links"><a href="#t-Encoder" title="Permalink">#</a><a href="/packages/stdlib/text/ascii85/source/#L51" title="View source at line 51">Source</a></span></div>
<div class="doc-body">

An immutable encoding continuation holding at most three pending bytes.

</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/ascii85/source/#L32" title="View source at line 32">Source</a></span></div>
<div class="doc-body">

Malformed encoded input. An unsuccessful feed returns no partial output.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidAscii85Byte"><code><strong class="tok-constructor">InvalidAscii85Byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Error" title="text/ascii85.Error">Error</a></code><div class="doc-child-prose">The absolute zero-based byte offset and invalid byte value.</div></li><li id="k-TruncatedAscii85Quantum"><code><strong class="tok-constructor">TruncatedAscii85Quantum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Error" title="text/ascii85.Error">Error</a></code><div class="doc-child-prose">A final single symbol cannot describe a byte; the offset is the input length.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-buffer-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">buffer-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-BufferError" title="text/ascii85.BufferError">BufferError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-buffer-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/ascii85/source/#L294" title="View source at line 294">Source</a></span></div>
<div class="doc-body">

Render an interval diagnostic with the requested size or offset and its available bound.

</div>
</article>

<article class="doc-entry" id="v-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Error" title="text/ascii85.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decode" title="Permalink">#</a><a href="/packages/stdlib/text/ascii85/source/#L273" title="View source at line 273">Source</a></span></div>
<div class="doc-body">

Decode complete text with error positions measured in UTF-8 input bytes.

</div>
</article>

<article class="doc-entry" id="v-decode-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-BufferError" title="text/ascii85.BufferError">BufferError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Error" title="text/ascii85.Error">Error</a>)</code><span class="doc-sig-links"><a href="#v-decode-at" title="Permalink">#</a><a href="/packages/stdlib/text/ascii85/source/#L371" title="View source at line 371">Source</a></span></div>
<div class="doc-body">

Decode from a checked source offset without copying an unconsumed suffix into a new input buffer.
Return written bytes and the number consumed from that offset. Errors retain their absolute
original-buffer positions. A caller can add the consumed count to its next source offset.
Four available destination bytes permit progress; final short output occupies only its actual bytes.
Overlapping intervals snapshot the source before writing; disjoint buffers keep their original owners.

</div>
</article>

<article class="doc-entry" id="v-decode-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Error" title="text/ascii85.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decode-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/ascii85/source/#L267" title="View source at line 267">Source</a></span></div>
<div class="doc-body">

Decode a complete byte buffer. Control bytes through space are ignored; framing is invalid.

</div>
</article>

<article class="doc-entry" id="v-decode-into">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-BufferError" title="text/ascii85.BufferError">BufferError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Error" title="text/ascii85.Error">Error</a>)</code><span class="doc-sig-links"><a href="#v-decode-into" title="Permalink">#</a><a href="/packages/stdlib/text/ascii85/source/#L363" title="View source at line 363">Source</a></span></div>
<div class="doc-body">

Decode into an existing interval and return written bytes, consumed input and an optional error.
A full quantum requires four available bytes; insufficient space returns completed progress.
With finish False, consumed input ends at the last full group so its unfinished suffix can be retried.
With finish True, valid short tails are emitted and all input is consumed. On malformed input,
completed output and its consumed boundary remain available alongside the absolute byte error.
An offset beyond the destination is rejected before mutation; overlapping input is snapshotted.

</div>
</article>

<article class="doc-entry" id="v-decode-prefix">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Error" title="text/ascii85.Error">Error</a>)</code><span class="doc-sig-links"><a href="#v-decode-prefix" title="Permalink">#</a><a href="/packages/stdlib/text/ascii85/source/#L383" title="View source at line 383">Source</a></span></div>
<div class="doc-body">

Decode to fresh bytes while exposing completed output, consumed input and any malformed suffix.
A non-final call leaves an unfinished quantum in the input suffix rather than hidden state.

</div>
</article>

<article class="doc-entry" id="v-decoder">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Decoder" title="text/ascii85.Decoder">Decoder</a></code><span class="doc-sig-links"><a href="#v-decoder" title="Permalink">#</a><a href="/packages/stdlib/text/ascii85/source/#L69" title="View source at line 69">Source</a></span></div>
<div class="doc-body">

Begin an independent decoding with absolute error offsets starting at zero.

</div>
</article>

<article class="doc-entry" id="v-decoder-feed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder-feed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Decoder" title="text/ascii85.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Error" title="text/ascii85.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Decoder" title="text/ascii85.Decoder">Decoder</a>)</code><span class="doc-sig-links"><a href="#v-decoder-feed" title="Permalink">#</a><a href="/packages/stdlib/text/ascii85/source/#L243" title="View source at line 243">Source</a></span></div>
<div class="doc-body">

Decode complete groups in arbitrary byte chunks, retaining unfinished symbols.
Invalid bytes return an absolute byte offset and no output for this feed.

</div>
</article>

<article class="doc-entry" id="v-decoder-finish">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder-finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Decoder" title="text/ascii85.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Error" title="text/ascii85.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decoder-finish" title="Permalink">#</a><a href="/packages/stdlib/text/ascii85/source/#L256" title="View source at line 256">Source</a></span></div>
<div class="doc-body">

Finish decoding: a single remaining symbol is invalid; two through four emit a byte tail.

</div>
</article>

<article class="doc-entry" id="v-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-encode" title="Permalink">#</a><a href="/packages/stdlib/text/ascii85/source/#L164" title="View source at line 164">Source</a></span></div>
<div class="doc-body">

Encode a complete buffer without document delimiters or inserted whitespace.

</div>
</article>

<article class="doc-entry" id="v-encode-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/ascii85/source/#L301" title="View source at line 301">Source</a></span></div>
<div class="doc-body">

Encode a complete buffer to fresh ASCII bytes, including an exact short final word.

</div>
</article>

<article class="doc-entry" id="v-encode-into">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-BufferError" title="text/ascii85.BufferError">BufferError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-encode-into" title="Permalink">#</a><a href="/packages/stdlib/text/ascii85/source/#L309" title="View source at line 309">Source</a></span></div>
<div class="doc-body">

Encode at a destination offset and return the actual byte count, including zero-word shorthand.
Capacity must hold ascii85-max-encoded-length; rejection precedes all writes.
Source and destination may overlap: overlapping input is snapshotted before mutation.

</div>
</article>

<article class="doc-entry" id="v-encoder">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Encoder" title="text/ascii85.Encoder">Encoder</a></code><span class="doc-sig-links"><a href="#v-encoder" title="Permalink">#</a><a href="/packages/stdlib/text/ascii85/source/#L65" title="View source at line 65">Source</a></span></div>
<div class="doc-body">

Begin an independent encoding. Empty feeds preserve the continuation.

</div>
</article>

<article class="doc-entry" id="v-encoder-feed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoder-feed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Encoder" title="text/ascii85.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Encoder" title="text/ascii85.Encoder">Encoder</a>)</code><span class="doc-sig-links"><a href="#v-encoder-feed" title="Permalink">#</a><a href="/packages/stdlib/text/ascii85/source/#L145" title="View source at line 145">Source</a></span></div>
<div class="doc-body">

Encode all complete words in a chunk and return their bytes plus the advanced state.
The returned output is independent of subsequent mutation of the input.

</div>
</article>

<article class="doc-entry" id="v-encoder-finish">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoder-finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Encoder" title="text/ascii85.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encoder-finish" title="Permalink">#</a><a href="/packages/stdlib/text/ascii85/source/#L153" title="View source at line 153">Source</a></span></div>
<div class="doc-body">

Finish an encoding, emitting two through four symbols for any pending bytes.
A partial zero word is never shortened to z. Finishing an empty state is empty.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Error" title="text/ascii85.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/ascii85/source/#L45" title="View source at line 45">Source</a></span></div>
<div class="doc-body">

Render a decoding diagnostic, including the offending byte or incomplete tail position.

</div>
</article>

<article class="doc-entry" id="v-error-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/ascii85/#t-Error" title="text/ascii85.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-error-offset" title="Permalink">#</a><a href="/packages/stdlib/text/ascii85/source/#L39" title="View source at line 39">Source</a></span></div>
<div class="doc-body">

The absolute original input byte offset associated with a decoding failure.

</div>
</article>

<article class="doc-entry" id="v-max-encoded-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-encoded-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-max-encoded-length" title="Permalink">#</a><a href="/packages/stdlib/text/ascii85/source/#L61" title="View source at line 61">Source</a></span></div>
<div class="doc-body">

A safe encoded byte bound, including a full five-symbol final allocation.

</div>
</article>
