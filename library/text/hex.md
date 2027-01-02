# text/hex

SIMD hexadecimal text/byte codecs, prefix-preserving decoding, append and destination operations, and formatted byte dumps.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/hex</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/hex/source/">View source</a><a href="/packages/search/?q=%2Btext/hex">Search module</a><a href="/reference-sources/text/hex.cinch" download="hex.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bytes](../data/bytes.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md).

<details class="doc-notes"><summary>Module notes</summary>

Hexadecimal conversion between byte buffers and text.
Encoding emits two lowercase ASCII characters per byte. Decoding accepts either
case, without whitespace or prefixes. Invalid-byte offsets count UTF-8 bytes;
an invalid final byte takes precedence over an odd-length error. Whole-text
decoding rejects the input on error; prefix and append APIs retain completed
bytes alongside the error. Complete blocks use portable 128-bit SIMD nibble lanes;
short tails and precise error reporting use the scalar path.

</details>

<details class="doc-synopsis" open><summary>Synopsis (14 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#v-decode">decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/hex/#t-Error" title="text/hex.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-decode-append">decode-append</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/hex/#t-Error" title="text/hex.Error">Error</a>)</code></li><li><a class="syn-name" href="#v-decode-into">decode-into</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/hex/#t-Error" title="text/hex.Error">Error</a>)</code></li><li><a class="syn-name" href="#v-decode-prefix">decode-prefix</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/hex/#t-Error" title="text/hex.Error">Error</a>)</code></li><li><a class="syn-name" href="#v-decoded-length">decoded-length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoded-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-dump">dump</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dump</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-dump-bytes">dump-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dump-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode">encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-encode-append">encode-append</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode-bytes">encode-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode-into">encode-into</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/hex/#t-Error" title="text/hex.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-encoded-length">encoded-length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoded-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/hex/#t-Error" title="text/hex.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/hex/source/#L27" title="View source at line 27">Source</a></span></div>
<div class="doc-body">

A hexadecimal input or destination is invalid. Prefix APIs return completed output alongside this error.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-OddHexLength"><code><strong class="tok-constructor">OddHexLength</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/hex/#t-Error" title="text/hex.Error">Error</a></code><div class="doc-child-prose">The final valid hexadecimal digit has no matching low digit.</div></li><li id="k-InvalidHexByte"><code><strong class="tok-constructor">InvalidHexByte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/hex/#t-Error" title="text/hex.Error">Error</a></code><div class="doc-child-prose">An invalid UTF-8 byte, represented by its zero-based byte offset followed by its value.</div></li><li id="k-ShortDestination"><code><strong class="tok-constructor">ShortDestination</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/hex/#t-Error" title="text/hex.Error">Error</a></code><div class="doc-child-prose">Required output bytes and available destination bytes.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/hex/#t-Error" title="text/hex.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decode" title="Permalink">#</a><a href="/packages/stdlib/text/hex/source/#L100" title="View source at line 100">Source</a></span></div>
<div class="doc-body">

Decode text atomically: malformed input returns only an error, without a partial buffer.

</div>
</article>

<article class="doc-entry" id="v-decode-append">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/hex/#t-Error" title="text/hex.Error">Error</a>)</code><span class="doc-sig-links"><a href="#v-decode-append" title="Permalink">#</a><a href="/packages/stdlib/text/hex/source/#L112" title="View source at line 112">Source</a></span></div>
<div class="doc-body">

Append decoded bytes to a copied prefix, retaining completed pairs even if later input is invalid.
Error offsets refer to the encoded input, independently of the prefix length.

</div>
</article>

<article class="doc-entry" id="v-decode-into">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/hex/#t-Error" title="text/hex.Error">Error</a>)</code><span class="doc-sig-links"><a href="#v-decode-into" title="Permalink">#</a><a href="/packages/stdlib/text/hex/source/#L125" title="View source at line 125">Source</a></span></div>
<div class="doc-body">

Decode into a destination and return completed bytes plus any decoding error.
A short range returns zero and HexShortDestination before mutation; malformed input
retains its valid decoded prefix. The source is snapshotted so overlap is safe.

</div>
</article>

<article class="doc-entry" id="v-decode-prefix">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/hex/#t-Error" title="text/hex.Error">Error</a>)</code><span class="doc-sig-links"><a href="#v-decode-prefix" title="Permalink">#</a><a href="/packages/stdlib/text/hex/source/#L107" title="View source at line 107">Source</a></span></div>
<div class="doc-body">

Decode all complete valid pairs from arbitrary encoded bytes, preserving a prefix on error.
Invalid byte offsets refer to the original input, including invalid non-UTF-8 bytes.

</div>
</article>

<article class="doc-entry" id="v-decoded-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoded-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-decoded-length" title="Permalink">#</a><a href="/packages/stdlib/text/hex/source/#L47" title="View source at line 47">Source</a></span></div>
<div class="doc-body">

The maximum complete decoded byte count for an encoded length: floor(length / 2). This does not validate the input.

</div>
</article>

<article class="doc-entry" id="v-dump">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dump</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-dump" title="Permalink">#</a><a href="/packages/stdlib/text/hex/source/#L308" title="View source at line 308">Source</a></span></div>
<div class="doc-body">

Render sixteen-byte rows with eight-digit offsets, grouped lowercase hex and printable ASCII.
Non-printable bytes become dots. Empty input is empty text; no final offset-only row is emitted.

</div>
</article>

<article class="doc-entry" id="v-dump-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dump-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-dump-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/hex/source/#L316" title="View source at line 316">Source</a></span></div>
<div class="doc-body">

Render a dump as ASCII bytes starting at an explicit 32-bit line offset.
Offsets wrap modulo 2^32. A short last row is padded only before its ASCII column.

</div>
</article>

<article class="doc-entry" id="v-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-encode" title="Permalink">#</a><a href="/packages/stdlib/text/hex/source/#L57" title="View source at line 57">Source</a></span></div>
<div class="doc-body">

Encode all bytes as lowercase hexadecimal ASCII. Empty input produces empty text; complete blocks use SIMD and the tail is exact.

</div>
</article>

<article class="doc-entry" id="v-encode-append">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-append" title="Permalink">#</a><a href="/packages/stdlib/text/hex/source/#L72" title="View source at line 72">Source</a></span></div>
<div class="doc-body">

Append encoded bytes to a copied prefix. Neither input buffer is mutated or retained by alias.

</div>
</article>

<article class="doc-entry" id="v-encode-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/hex/source/#L66" title="View source at line 66">Source</a></span></div>
<div class="doc-body">

Encode directly to a fresh lowercase ASCII buffer, without a text conversion.

</div>
</article>

<article class="doc-entry" id="v-encode-into">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/hex/#t-Error" title="text/hex.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-encode-into" title="Permalink">#</a><a href="/packages/stdlib/text/hex/source/#L81" title="View source at line 81">Source</a></span></div>
<div class="doc-body">

Encode into a destination starting at an offset and return the written byte count.
The entire destination range is checked before writing. Source/destination overlap is safe.

</div>
</article>

<article class="doc-entry" id="v-encoded-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoded-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-encoded-length" title="Permalink">#</a><a href="/packages/stdlib/text/hex/source/#L43" title="View source at line 43">Source</a></span></div>
<div class="doc-body">

The exact encoded character and byte count for a buffer of the given length: twice its length.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/hex/#t-Error" title="text/hex.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/hex/source/#L36" title="View source at line 36">Source</a></span></div>
<div class="doc-body">

Render a diagnostic with original byte positions or the required output capacity.

</div>
</article>
