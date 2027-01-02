# text/quoted-printable

Quoted-printable byte encoding and decoding with checked line wrapping, escape and malformed-input policies.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/quoted-printable</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/quoted-printable/source/">View source</a><a href="/packages/search/?q=%2Btext/quoted-printable">Search module</a><a href="/reference-sources/text/quoted-printable.cinch" download="quoted-printable.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/semigroup](../algebra/semigroup.md), [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md), [text/show](show.md).

<details class="doc-notes"><summary>Module notes</summary>

Quoted-printable byte codecs with explicit newline modes and continuation state.
Text mode normalizes CR, LF and CRLF to CRLF; binary mode escapes them.
Encoded lines contain at most 76 symbols, including a soft-break marker.
Continuations snapshot unfinished input. Returned byte buffers are fresh and
may be mutated without changing a continuation or another returned buffer.
Decoding accepts lowercase hex, raw high bytes and malformed non-newline
escapes as literals; precise errors retain the successfully decoded prefix.

</details>

<details class="doc-synopsis"><summary>Synopsis (24 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Decoder">Decoder</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Decoder</strong></code></li><li><a class="syn-name" href="#t-Encoder">Encoder</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Encoder</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Mode">Mode</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Mode</strong></code></li><li><a class="syn-name" href="#v-decode-bytes">decode-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Error" title="text/quoted-printable.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-decode-prefix">decode-prefix</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Error" title="text/quoted-printable.Error">Error</a>)</code></li><li><a class="syn-name" href="#v-decoder">decoder</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Decoder" title="text/quoted-printable.Decoder">Decoder</a></code></li><li><a class="syn-name" href="#v-decoder-capacity">decoder-capacity</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder-capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Decoder" title="text/quoted-printable.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-decoder-end">decoder-end</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Decoder" title="text/quoted-printable.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Error" title="text/quoted-printable.Error">Error</a>)</code></li><li><a class="syn-name" href="#v-decoder-error">decoder-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Decoder" title="text/quoted-printable.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Error" title="text/quoted-printable.Error">Error</a></code></li><li><a class="syn-name" href="#v-decoder-feed">decoder-feed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder-feed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Decoder" title="text/quoted-printable.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Decoder" title="text/quoted-printable.Decoder">Decoder</a>))</code></li><li><a class="syn-name" href="#v-decoder-finish">decoder-finish</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder-finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Decoder" title="text/quoted-printable.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Error" title="text/quoted-printable.Error">Error</a>)</code></li><li><a class="syn-name" href="#v-decoder-position">decoder-position</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Decoder" title="text/quoted-printable.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-encode">encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Mode" title="text/quoted-printable.Mode">Mode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-encode-bytes">encode-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Mode" title="text/quoted-printable.Mode">Mode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encoder">encoder</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Mode" title="text/quoted-printable.Mode">Mode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Encoder" title="text/quoted-printable.Encoder">Encoder</a></code></li><li><a class="syn-name" href="#v-encoder-events">encoder-events</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoder-events</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Encoder" title="text/quoted-printable.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Encoder" title="text/quoted-printable.Encoder">Encoder</a>)</code></li><li><a class="syn-name" href="#v-encoder-feed">encoder-feed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoder-feed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Encoder" title="text/quoted-printable.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Encoder" title="text/quoted-printable.Encoder">Encoder</a>)</code></li><li><a class="syn-name" href="#v-encoder-finish">encoder-finish</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoder-finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Encoder" title="text/quoted-printable.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encoder-finish-events">encoder-finish-events</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoder-finish-events</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Encoder" title="text/quoted-printable.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-encoder-mode">encoder-mode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoder-mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Mode" title="text/quoted-printable.Mode">Mode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Encoder" title="text/quoted-printable.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Encoder" title="text/quoted-printable.Encoder">Encoder</a></code></li><li><a class="syn-name" href="#v-encoder-policy">encoder-policy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoder-policy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Encoder" title="text/quoted-printable.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Mode" title="text/quoted-printable.Mode">Mode</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Error" title="text/quoted-printable.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-error-offset">error-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Error" title="text/quoted-printable.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Decoder">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Decoder</strong></code><span class="doc-sig-links"><a href="#t-Decoder" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L329" title="View source at line 329">Source</a></span></div>
<div class="doc-body">

Immutable decoder continuation owning its unfinished physical-line snapshot.
Feed results count consumed input separately from the failure's precise offset.

</div>
</article>

<article class="doc-entry" id="t-Encoder">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Encoder</strong></code><span class="doc-sig-links"><a href="#t-Encoder" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L50" title="View source at line 50">Source</a></span></div>
<div class="doc-body">

Immutable encoding continuation. Feeds clone its private line before writing.

</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L273" title="View source at line 273">Source</a></span></div>
<div class="doc-body">

Malformed input or an overlong physical line. Prefix APIs retain all
decoded bytes preceding the failure; offsets count original input bytes.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidByte"><code><strong class="tok-constructor">InvalidByte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 255 } <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Error" title="text/quoted-printable.Error">Error</a></code><div class="doc-child-prose">An unescaped control or DEL byte, with its absolute original offset.</div></li><li id="k-InvalidHex"><code><strong class="tok-constructor">InvalidHex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 255 } <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Error" title="text/quoted-printable.Error">Error</a></code><div class="doc-child-prose">A non-hexadecimal CR/LF byte in an escape that cannot be taken literally.</div></li><li id="k-IncompleteEscape"><code><strong class="tok-constructor">IncompleteEscape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Error" title="text/quoted-printable.Error">Error</a></code><div class="doc-child-prose">A final escape in a completed soft line has too few hexadecimal digits.</div></li><li id="k-InvalidSoftBreak"><code><strong class="tok-constructor">InvalidSoftBreak</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Error" title="text/quoted-printable.Error">Error</a></code><div class="doc-child-prose">Invalid transport bytes after a soft marker, retained as immutable escaped text.</div></li><li id="k-LineTooLong"><code><strong class="tok-constructor">LineTooLong</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Error" title="text/quoted-printable.Error">Error</a></code><div class="doc-child-prose">The next input offset after a full 4096-byte physical-line fragment.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Mode">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Mode</strong></code><span class="doc-sig-links"><a href="#t-Mode" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L40" title="View source at line 40">Source</a></span></div>
<div class="doc-body">

Newline policy for subsequent input; mode changes preserve pending bytes and CR carry.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Text"><code><strong class="tok-constructor">Text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Mode" title="text/quoted-printable.Mode">Mode</a></code><div class="doc-child-prose">Normalize input line endings to CRLF and quote only trailing whitespace.</div></li><li id="k-Binary"><code><strong class="tok-constructor">Binary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Mode" title="text/quoted-printable.Mode">Mode</a></code><div class="doc-child-prose">Treat CR and LF as binary bytes and encode them as hexadecimal escapes.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-decode-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Error" title="text/quoted-printable.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decode-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L558" title="View source at line 558">Source</a></span></div>
<div class="doc-body">

Return fresh decoded bytes or the first failure under the decoder
acceptance rules. Lowercase hex and malformed non-newline escapes are accepted.
Use decode-prefix when the successfully decoded bytes before an error matter.

</div>
</article>

<article class="doc-entry" id="v-decode-prefix">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Error" title="text/quoted-printable.Error">Error</a>)</code><span class="doc-sig-links"><a href="#v-decode-prefix" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L549" title="View source at line 549">Source</a></span></div>
<div class="doc-body">

Decode a complete buffer to fresh bytes and an optional first error.

</div>
</article>

<article class="doc-entry" id="v-decoder">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Decoder" title="text/quoted-printable.Decoder">Decoder</a></code><span class="doc-sig-links"><a href="#v-decoder" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L339" title="View source at line 339">Source</a></span></div>
<div class="doc-body">

Begin independent decoding with original offsets starting at zero.

</div>
</article>

<article class="doc-entry" id="v-decoder-capacity">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder-capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Decoder" title="text/quoted-printable.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-decoder-capacity" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L349" title="View source at line 349">Source</a></span></div>
<div class="doc-body">

Number of bytes that may be fetched without reading past the decoder's
current physical-line buffer capacity. Failed decoders request no input.

</div>
</article>

<article class="doc-entry" id="v-decoder-end">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Decoder" title="text/quoted-printable.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Error" title="text/quoted-printable.Error">Error</a>)</code><span class="doc-sig-links"><a href="#v-decoder-end" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L538" title="View source at line 538">Source</a></span></div>
<div class="doc-body">

End an unfinished physical line, distinguishing genuine EOF from an
interrupted source. A codec error may supersede a pending source failure.

</div>
</article>

<article class="doc-entry" id="v-decoder-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Decoder" title="text/quoted-printable.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Error" title="text/quoted-printable.Error">Error</a></code><span class="doc-sig-links"><a href="#v-decoder-error" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L343" title="View source at line 343">Source</a></span></div>
<div class="doc-body">

Observe the first sticky codec failure without advancing the continuation.

</div>
</article>

<article class="doc-entry" id="v-decoder-feed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder-feed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Decoder" title="text/quoted-printable.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Decoder" title="text/quoted-printable.Decoder">Decoder</a>))</code><span class="doc-sig-links"><a href="#v-decoder-feed" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L530" title="View source at line 530">Source</a></span></div>
<div class="doc-body">

Decode complete physical lines from a feed, returning fresh prefix bytes,
the consumed input count, and an advanced immutable continuation. Input after
a terminal error remains unconsumed; previously returned buffers never alias state.

</div>
</article>

<article class="doc-entry" id="v-decoder-finish">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder-finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Decoder" title="text/quoted-printable.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Error" title="text/quoted-printable.Error">Error</a>)</code><span class="doc-sig-links"><a href="#v-decoder-finish" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L545" title="View source at line 545">Source</a></span></div>
<div class="doc-body">

Finish at genuine EOF, preserving decoded prefix bytes before a final error.

</div>
</article>

<article class="doc-entry" id="v-decoder-position">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Decoder" title="text/quoted-printable.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-decoder-position" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L356" title="View source at line 356">Source</a></span></div>
<div class="doc-body">

Original input bytes consumed so far, including the unfinished physical line.

</div>
</article>

<article class="doc-entry" id="v-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Mode" title="text/quoted-printable.Mode">Mode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-encode" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L266" title="View source at line 266">Source</a></span></div>
<div class="doc-body">

Encode a complete buffer as ASCII text; all possible input bytes are representable.

</div>
</article>

<article class="doc-entry" id="v-encode-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Mode" title="text/quoted-printable.Mode">Mode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L261" title="View source at line 261">Source</a></span></div>
<div class="doc-body">

Encode a complete buffer as fresh ASCII bytes using an explicit newline policy.

</div>
</article>

<article class="doc-entry" id="v-encoder">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Mode" title="text/quoted-printable.Mode">Mode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Encoder" title="text/quoted-printable.Encoder">Encoder</a></code><span class="doc-sig-links"><a href="#v-encoder" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L60" title="View source at line 60">Source</a></span></div>
<div class="doc-body">

Begin encoding with empty line state under an explicit newline policy.

</div>
</article>

<article class="doc-entry" id="v-encoder-events">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoder-events</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Encoder" title="text/quoted-printable.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Encoder" title="text/quoted-printable.Encoder">Encoder</a>)</code><span class="doc-sig-links"><a href="#v-encoder-events" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L214" title="View source at line 214">Source</a></span></div>
<div class="doc-body">

Encode a feed as complete sink-write events and an advanced continuation.
Each event carries the input prefix reportable if its sink write fails.
No event or retained state aliases the caller's mutable input.

</div>
</article>

<article class="doc-entry" id="v-encoder-feed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoder-feed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Encoder" title="text/quoted-printable.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Encoder" title="text/quoted-printable.Encoder">Encoder</a>)</code><span class="doc-sig-links"><a href="#v-encoder-feed" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L252" title="View source at line 252">Source</a></span></div>
<div class="doc-body">

Encode complete lines from one feed and retain only the unfinished private line.

</div>
</article>

<article class="doc-entry" id="v-encoder-finish">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoder-finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Encoder" title="text/quoted-printable.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encoder-finish" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L257" title="View source at line 257">Source</a></span></div>
<div class="doc-body">

Finish an immutable continuation and return the independent final encoded bytes.

</div>
</article>

<article class="doc-entry" id="v-encoder-finish-events">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoder-finish-events</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Encoder" title="text/quoted-printable.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-encoder-finish-events" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L221" title="View source at line 221">Source</a></span></div>
<div class="doc-body">

Flush the final line as fresh events, quoting its last space or tab.
The zero-length final event records a logical flush; byte streams may
treat it as an inert empty write under their existing protocol.

</div>
</article>

<article class="doc-entry" id="v-encoder-mode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoder-mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Mode" title="text/quoted-printable.Mode">Mode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Encoder" title="text/quoted-printable.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Encoder" title="text/quoted-printable.Encoder">Encoder</a></code><span class="doc-sig-links"><a href="#v-encoder-mode" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L64" title="View source at line 64">Source</a></span></div>
<div class="doc-body">

Change the policy for later feeds without flushing or changing pending input.

</div>
</article>

<article class="doc-entry" id="v-encoder-policy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoder-policy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Encoder" title="text/quoted-printable.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Mode" title="text/quoted-printable.Mode">Mode</a></code><span class="doc-sig-links"><a href="#v-encoder-policy" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L69" title="View source at line 69">Source</a></span></div>
<div class="doc-body">

Observe the policy used for subsequent feeds without advancing or copying state.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Error" title="text/quoted-printable.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L313" title="View source at line 313">Source</a></span></div>
<div class="doc-body">

Human-readable diagnostics preserving the exact offending byte or transport suffix.

</div>
</article>

<article class="doc-entry" id="v-error-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/quoted-printable/#t-Error" title="text/quoted-printable.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-error-offset" title="Permalink">#</a><a href="/packages/stdlib/text/quoted-printable/source/#L286" title="View source at line 286">Source</a></span></div>
<div class="doc-body">

The absolute original input position associated with a codec failure.

</div>
</article>
