# text/punycode

Punycode (RFC 3492) encoding and decoding, and ASCII-compatible host names with xn-- labels.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/punycode</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/punycode/source/">View source</a><a href="/packages/search/?q=%2Btext/punycode">Search module</a><a href="/reference-sources/text/punycode.cinch" download="punycode.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/list](../data/list.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md).

<details class="doc-notes"><summary>Module notes</summary>

Punycode (RFC 3492): the bootstring encoding of Unicode labels in the ASCII letters, digits and hyphen
that internationalized domain names use, and the "xn--" per-label conversion of host names.

Encoding copies a label's ASCII code points, adds a hyphen when there were any, and then emits the
variable-length deltas that insert each remaining code point in increasing order, adapting the bias
after every insertion. Decoding runs the same state machine backwards and refuses digits that are not
base-36, deltas that overflow 32 bits and code points beyond U+10FFFF. Case folding and the other
IDNA mapping steps are not applied.

</details>

<details class="doc-synopsis" open><summary>Synopsis (5 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#v-decode">decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/punycode/#t-Error" title="text/punycode.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-encode">encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/punycode/#t-Error" title="text/punycode.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/punycode/#t-Error" title="text/punycode.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-to-ascii">to-ascii</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-ascii</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/punycode/#t-Error" title="text/punycode.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/punycode/source/#L25" title="View source at line 25">Source</a></span></div>
<div class="doc-body">

Why a label could not be converted.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Overflow"><code><strong class="tok-constructor">Overflow</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/punycode/#t-Error" title="text/punycode.Error">Error</a></code><div class="doc-child-prose">A delta does not fit in 32 bits.</div></li><li id="k-BadDigit"><code><strong class="tok-constructor">BadDigit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/punycode/#t-Error" title="text/punycode.Error">Error</a></code><div class="doc-child-prose">An encoded label holds a character that is not a base-36 digit.</div></li><li id="k-BadInput"><code><strong class="tok-constructor">BadInput</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/punycode/#t-Error" title="text/punycode.Error">Error</a></code><div class="doc-child-prose">The text is not valid UTF-8, or decodes to a code point beyond U+10FFFF.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/punycode/#t-Error" title="text/punycode.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-decode" title="Permalink">#</a><a href="/packages/stdlib/text/punycode/source/#L208" title="View source at line 208">Source</a></span></div>
<div class="doc-body">

Decode a label (without the "xn--" prefix).

</div>
</article>

<article class="doc-entry" id="v-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/punycode/#t-Error" title="text/punycode.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-encode" title="Permalink">#</a><a href="/packages/stdlib/text/punycode/source/#L145" title="View source at line 145">Source</a></span></div>
<div class="doc-body">

Encode a label (without the "xn--" prefix).

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/punycode/#t-Error" title="text/punycode.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/punycode/source/#L34" title="View source at line 34">Source</a></span></div>
<div class="doc-body">

A readable description of an error.

</div>
</article>

<article class="doc-entry" id="v-to-ascii">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-ascii</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/punycode/#t-Error" title="text/punycode.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-to-ascii" title="Permalink">#</a><a href="/packages/stdlib/text/punycode/source/#L274" title="View source at line 274">Source</a></span></div>
<div class="doc-body">

A host name with every non-ASCII label encoded as "xn--" and its Punycode.

</div>
</article>
