# text/base64

Base64 encoding/decoding over bytes with explicit invalid-input results.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/base64</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/base64/source/">View source</a><a href="/packages/search/?q=%2Btext/base64">Search module</a><a href="/reference-sources/text/base64.cinch" download="base64.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/char](../data/char.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md).

<details class="doc-notes"><summary>Module notes</summary>

Text.Base64: Base64 text to and from `Bytes` (RFC 4648).

`base64-encode` and `base64-url-encode` use 128-bit SIMD 12-to-16 byte
encoding with `%1`-linear output buffer threading and O(1) stack depth.
`base64-decode`, `base64-url-decode`, and `base64-decode-lenient` operate
directly over UTF-8 backing bytes using 128-bit SIMD 16-to-12 byte decoding
with `%1`-linear output buffer threading, falling back to exact UTF-8 scalar
validation only on malformed input so all `Base64Error` diagnostics match
RFC 4648 and Ruby's strict/urlsafe/lenient semantics identically.

</details>

<details class="doc-synopsis" open><summary>Synopsis (6 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#v-decode">decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/#t-Error" title="text/base64.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-decode-lenient">decode-lenient</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-lenient</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode">encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-url-decode">url-decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">url-decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/#t-Error" title="text/base64.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-url-encode">url-encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">url-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/base64/source/#L34" title="View source at line 34">Source</a></span></div>
<div class="doc-body">

Named decode failures (total over every input, never a fault).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidBase64Character"><code><strong class="tok-constructor">InvalidBase64Character</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/#t-Error" title="text/base64.Error">Error</a></code><div class="doc-child-prose">A scalar value outside the alphabet the decoder accepts.</div></li><li id="k-InvalidBase64Length"><code><strong class="tok-constructor">InvalidBase64Length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/#t-Error" title="text/base64.Error">Error</a></code><div class="doc-child-prose">The scalar count is not a multiple of 4.</div></li><li id="k-InvalidBase64Padding"><code><strong class="tok-constructor">InvalidBase64Padding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/#t-Error" title="text/base64.Error">Error</a></code><div class="doc-child-prose">= appears before the last group or as a third pad.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/#t-Error" title="text/base64.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decode" title="Permalink">#</a><a href="/packages/stdlib/text/base64/source/#L278" title="View source at line 278">Source</a></span></div>
<div class="doc-body">

Decode standard Base64 text strictly.

</div>
</article>

<article class="doc-entry" id="v-decode-lenient">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-lenient</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decode-lenient" title="Permalink">#</a><a href="/packages/stdlib/text/base64/source/#L490" title="View source at line 490">Source</a></span></div>
<div class="doc-body">

Decode standard Base64 ignoring all non-alphabet scalars, never failing.

</div>
</article>

<article class="doc-entry" id="v-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-encode" title="Permalink">#</a><a href="/packages/stdlib/text/base64/source/#L162" title="View source at line 162">Source</a></span></div>
<div class="doc-body">

Encode raw bytes using the standard RFC 4648 alphabet with `=` padding.

</div>
</article>

<article class="doc-entry" id="v-url-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">url-decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/base64/#t-Error" title="text/base64.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-url-decode" title="Permalink">#</a><a href="/packages/stdlib/text/base64/source/#L282" title="View source at line 282">Source</a></span></div>
<div class="doc-body">

Decode URL-safe Base64 text strictly (also accepting standard `+`/`/`).

</div>
</article>

<article class="doc-entry" id="v-url-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">url-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-url-encode" title="Permalink">#</a><a href="/packages/stdlib/text/base64/source/#L166" title="View source at line 166">Source</a></span></div>
<div class="doc-body">

Encode raw bytes using the URL-safe RFC 4648 alphabet (`-`/`_`) with `=` padding.

</div>
</article>
