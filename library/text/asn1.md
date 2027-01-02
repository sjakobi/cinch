# text/asn1

ASN.1 value trees with a strict DER decoder and canonical DER encoder, including explicit and implicit tags and times.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/asn1</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/asn1/source/">View source</a><a href="/packages/search/?q=%2Btext/asn1">Search module</a><a href="/reference-sources/text/asn1.cinch" download="asn1.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/int](../data/int.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md).

<details class="doc-notes"><summary>Module notes</summary>

ASN.1 values in DER: a typed value tree with a strict decoder and a canonical encoder.
Values cover booleans, arbitrary-precision integers and enumerations, bit and
octet strings, null, object identifiers, the common character string types,
UTC and generalized times, sequences, sets and raw values of any class and tag
(for explicit and implicit tagging). Decoding enforces DER: definite minimal
lengths, minimal two's-complement integers, booleans of 0x00 or 0xFF, zero
padding bits in bit strings, minimal object identifier arcs and no trailing
data. Encoding produces DER, sorting the members of a set by their encodings.

</details>

<details class="doc-synopsis"><summary>Synopsis (21 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Asn1">Asn1</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Asn1</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#v-class-application">class-application</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">class-application</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-class-context">class-context</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">class-context</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-class-private">class-private</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">class-private</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-class-universal">class-universal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">class-universal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-decode">decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Error" title="text/asn1.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code></li><li><a class="syn-name" href="#v-encode">encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Error" title="text/asn1.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-explicit">explicit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">explicit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code></li><li><a class="syn-name" href="#v-implicit">implicit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">implicit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code></li><li><a class="syn-name" href="#v-members">members</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">members</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code></li><li><a class="syn-name" href="#v-sequence">sequence</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sequence</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code></li><li><a class="syn-name" href="#v-set">set</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code></li><li><a class="syn-name" href="#v-tag-bmp-string">tag-bmp-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tag-bmp-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-tag-ia5-string">tag-ia5-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tag-ia5-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-tag-numeric-string">tag-numeric-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tag-numeric-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-tag-printable-string">tag-printable-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tag-printable-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-tag-t61-string">tag-t61-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tag-t61-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-tag-utf8-string">tag-utf8-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tag-utf8-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-time-seconds">time-seconds</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">time-seconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Asn1">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Asn1</strong></code><span class="doc-sig-links"><a href="#t-Asn1" title="Permalink">#</a><a href="/packages/stdlib/text/asn1/source/#L80" title="View source at line 80">Source</a></span></div>
<div class="doc-body">

An ASN.1 value.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Asn1Boolean"><code><strong class="tok-constructor">Asn1Boolean</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><div class="doc-child-prose">BOOLEAN.</div></li><li id="k-Asn1Integer"><code><strong class="tok-constructor">Asn1Integer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><div class="doc-child-prose">INTEGER of any size.</div></li><li id="k-Asn1Enumerated"><code><strong class="tok-constructor">Asn1Enumerated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><div class="doc-child-prose">ENUMERATED.</div></li><li id="k-Asn1BitString"><code><strong class="tok-constructor">Asn1BitString</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><div class="doc-child-prose">BIT STRING: the bytes and the bit length (the final byte's unused low bits are zero).</div></li><li id="k-Asn1OctetString"><code><strong class="tok-constructor">Asn1OctetString</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><div class="doc-child-prose">OCTET STRING.</div></li><li id="k-Asn1Null"><code><strong class="tok-constructor">Asn1Null</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><div class="doc-child-prose">NULL.</div></li><li id="k-Asn1Oid"><code><strong class="tok-constructor">Asn1Oid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><div class="doc-child-prose">OBJECT IDENTIFIER as its arcs.</div></li><li id="k-Asn1String"><code><strong class="tok-constructor">Asn1String</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><div class="doc-child-prose">A character string with its universal tag (such as tag-utf8-string) and raw content bytes.</div></li><li id="k-Asn1UtcTime"><code><strong class="tok-constructor">Asn1UtcTime</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><div class="doc-child-prose">UTCTime with its text (YYMMDDHHMMSSZ).</div></li><li id="k-Asn1GeneralizedTime"><code><strong class="tok-constructor">Asn1GeneralizedTime</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><div class="doc-child-prose">GeneralizedTime with its text (YYYYMMDDHHMMSSZ, optionally with fractional seconds).</div></li><li id="k-Asn1Sequence"><code><strong class="tok-constructor">Asn1Sequence</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><div class="doc-child-prose">SEQUENCE, holding its members as an Asn1Member/Asn1End spine (build with asn1-sequence).</div></li><li id="k-Asn1Set"><code><strong class="tok-constructor">Asn1Set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><div class="doc-child-prose">SET, holding its members as a spine (build with asn1-set); encoded with members sorted by encoding.</div></li><li id="k-Asn1Member"><code><strong class="tok-constructor">Asn1Member</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><div class="doc-child-prose">A spine cell: one member and the rest.</div></li><li id="k-Asn1End"><code><strong class="tok-constructor">Asn1End</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><div class="doc-child-prose">The end of a member spine.</div></li><li id="k-Asn1Raw"><code><strong class="tok-constructor">Asn1Raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><div class="doc-child-prose">Any other element: class, tag number, whether constructed, and content octets.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/asn1/source/#L136" title="View source at line 136">Source</a></span></div>
<div class="doc-body">

A DER violation; offsets locate the element.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Truncated"><code><strong class="tok-constructor">Truncated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Error" title="text/asn1.Error">Error</a></code><div class="doc-child-prose">The input ends inside the element at this offset.</div></li><li id="k-BadLength"><code><strong class="tok-constructor">BadLength</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Error" title="text/asn1.Error">Error</a></code><div class="doc-child-prose">The element at this offset has an indefinite, non-minimal or oversized length.</div></li><li id="k-BadContent"><code><strong class="tok-constructor">BadContent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Error" title="text/asn1.Error">Error</a></code><div class="doc-child-prose">The element at this offset has content that is not valid DER for its type.</div></li><li id="k-TrailingData"><code><strong class="tok-constructor">TrailingData</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Error" title="text/asn1.Error">Error</a></code><div class="doc-child-prose">Bytes follow the complete value at this offset.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-class-application">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">class-application</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-class-application" title="Permalink">#</a><a href="/packages/stdlib/text/asn1/source/#L68" title="View source at line 68">Source</a></span></div>
<div class="doc-body">

The application class.

</div>
</article>

<article class="doc-entry" id="v-class-context">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">class-context</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-class-context" title="Permalink">#</a><a href="/packages/stdlib/text/asn1/source/#L72" title="View source at line 72">Source</a></span></div>
<div class="doc-body">

The context-specific class, used for tagged fields.

</div>
</article>

<article class="doc-entry" id="v-class-private">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">class-private</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-class-private" title="Permalink">#</a><a href="/packages/stdlib/text/asn1/source/#L76" title="View source at line 76">Source</a></span></div>
<div class="doc-body">

The private class.

</div>
</article>

<article class="doc-entry" id="v-class-universal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">class-universal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-class-universal" title="Permalink">#</a><a href="/packages/stdlib/text/asn1/source/#L64" title="View source at line 64">Source</a></span></div>
<div class="doc-body">

The universal class.

</div>
</article>

<article class="doc-entry" id="v-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Error" title="text/asn1.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><span class="doc-sig-links"><a href="#v-decode" title="Permalink">#</a><a href="/packages/stdlib/text/asn1/source/#L178" title="View source at line 178">Source</a></span></div>
<div class="doc-body">

Decode exactly one DER value occupying the whole input.

</div>
</article>

<article class="doc-entry" id="v-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode" title="Permalink">#</a><a href="/packages/stdlib/text/asn1/source/#L350" title="View source at line 350">Source</a></span></div>
<div class="doc-body">

Encode a value in DER.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Error" title="text/asn1.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/asn1/source/#L147" title="View source at line 147">Source</a></span></div>
<div class="doc-body">

Render an ASN.1 error.

</div>
</article>

<article class="doc-entry" id="v-explicit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">explicit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><span class="doc-sig-links"><a href="#v-explicit" title="Permalink">#</a><a href="/packages/stdlib/text/asn1/source/#L155" title="View source at line 155">Source</a></span></div>
<div class="doc-body">

Wrap a value in an explicit context-specific tag.

</div>
</article>

<article class="doc-entry" id="v-implicit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">implicit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><span class="doc-sig-links"><a href="#v-implicit" title="Permalink">#</a><a href="/packages/stdlib/text/asn1/source/#L159" title="View source at line 159">Source</a></span></div>
<div class="doc-body">

Replace a value's identifier with an implicit context-specific tag, keeping its content and form.

</div>
</article>

<article class="doc-entry" id="v-members">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">members</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><span class="doc-sig-links"><a href="#v-members" title="Permalink">#</a><a href="/packages/stdlib/text/asn1/source/#L121" title="View source at line 121">Source</a></span></div>
<div class="doc-body">

Members of a SEQUENCE or SET in order; other values have none.

</div>
</article>

<article class="doc-entry" id="v-sequence">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sequence</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><span class="doc-sig-links"><a href="#v-sequence" title="Permalink">#</a><a href="/packages/stdlib/text/asn1/source/#L113" title="View source at line 113">Source</a></span></div>
<div class="doc-body">

A SEQUENCE of the given members.

</div>
</article>

<article class="doc-entry" id="v-set">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><span class="doc-sig-links"><a href="#v-set" title="Permalink">#</a><a href="/packages/stdlib/text/asn1/source/#L117" title="View source at line 117">Source</a></span></div>
<div class="doc-body">

A SET of the given members.

</div>
</article>

<article class="doc-entry" id="v-tag-bmp-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tag-bmp-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-tag-bmp-string" title="Permalink">#</a><a href="/packages/stdlib/text/asn1/source/#L60" title="View source at line 60">Source</a></span></div>
<div class="doc-body">

Universal tag of BMPString.

</div>
</article>

<article class="doc-entry" id="v-tag-ia5-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tag-ia5-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-tag-ia5-string" title="Permalink">#</a><a href="/packages/stdlib/text/asn1/source/#L56" title="View source at line 56">Source</a></span></div>
<div class="doc-body">

Universal tag of IA5String.

</div>
</article>

<article class="doc-entry" id="v-tag-numeric-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tag-numeric-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-tag-numeric-string" title="Permalink">#</a><a href="/packages/stdlib/text/asn1/source/#L44" title="View source at line 44">Source</a></span></div>
<div class="doc-body">

Universal tag of NumericString.

</div>
</article>

<article class="doc-entry" id="v-tag-printable-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tag-printable-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-tag-printable-string" title="Permalink">#</a><a href="/packages/stdlib/text/asn1/source/#L48" title="View source at line 48">Source</a></span></div>
<div class="doc-body">

Universal tag of PrintableString.

</div>
</article>

<article class="doc-entry" id="v-tag-t61-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tag-t61-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-tag-t61-string" title="Permalink">#</a><a href="/packages/stdlib/text/asn1/source/#L52" title="View source at line 52">Source</a></span></div>
<div class="doc-body">

Universal tag of T61String (TeletexString).

</div>
</article>

<article class="doc-entry" id="v-tag-utf8-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tag-utf8-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-tag-utf8-string" title="Permalink">#</a><a href="/packages/stdlib/text/asn1/source/#L40" title="View source at line 40">Source</a></span></div>
<div class="doc-body">

Universal tag of UTF8String.

</div>
</article>

<article class="doc-entry" id="v-time-seconds">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">time-seconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code><span class="doc-sig-links"><a href="#v-time-seconds" title="Permalink">#</a><a href="/packages/stdlib/text/asn1/source/#L490" title="View source at line 490">Source</a></span></div>
<div class="doc-body">

Unix seconds of a UTCTime (years 50-99 are 1950-1999) or GeneralizedTime in the Z form, ignoring
fractional seconds; None for any other value or text.

</div>
</article>
