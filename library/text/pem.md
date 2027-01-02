# text/pem

Owned byte-preserving envelope blocks, persistent headers, exact malformed-input recovery and bounded payload encoding.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/pem</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/pem/source/">View source</a><a href="/packages/search/?q=%2Btext/pem">Search module</a><a href="/reference-sources/text/pem.cinch" download="pem.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/utf8](../data/bytes/utf8.md), [data/char](../data/char.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/unicode/kernel](../data/unicode/kernel.md), [data/wide](../data/wide.md), [effect/stream](../effect/stream.md), [text/base64/encoding](base64/encoding.md).

<details class="doc-synopsis"><summary>Synopsis (20 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Block">Block</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Block</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Header">Header</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Header</strong></code></li><li><a class="syn-name" href="#v-block">block</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">block</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Header" title="text/pem.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a></code></li><li><a class="syn-name" href="#v-block-bytes">block-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">block-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-block-headers">block-headers</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">block-headers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Header" title="text/pem.Header">Header</a></code></li><li><a class="syn-name" href="#v-decode">decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-encode-bytes">encode-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Error" title="text/pem.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Error" title="text/pem.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-header">header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Header" title="text/pem.Header">Header</a></code></li><li><a class="syn-name" href="#v-header-key">header-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Header" title="text/pem.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-header-value">header-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Header" title="text/pem.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-pem-block-type">pem-block-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pem-block-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-pem-find-header">pem-find-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pem-find-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-with-bytes">with-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a></code></li><li><a class="syn-name" href="#v-with-header">with-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Header" title="text/pem.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a></code></li><li><a class="syn-name" href="#v-with-headers">with-headers</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-headers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Header" title="text/pem.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a></code></li><li><a class="syn-name" href="#v-with-type">with-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a></code></li><li><a class="syn-name" href="#v-without-header">without-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">without-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a></code></li><li><a class="syn-name" href="#v-write">write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Error" title="text/pem.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a>)</code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Block">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Block</strong></code><span class="doc-sig-links"><a href="#t-Block" title="Permalink">#</a><a href="/packages/stdlib/text/pem/source/#L38" title="View source at line 38">Source</a></span></div>
<div class="doc-body">

An immutable envelope; labels and metadata may contain arbitrary non-UTF8 bytes.

</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/pem/source/#L43" title="View source at line 43">Source</a></span></div>
<div class="doc-body">

Encoding validation or transport failure, with no implicit sink closure.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidHeaderKey"><code><strong class="tok-constructor">InvalidHeaderKey</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Error" title="text/pem.Error">Error</a></code><div class="doc-child-prose">A key contains a colon; carries its zero-based index in byte-sorted header order.</div></li><li id="k-OutputError"><code><strong class="tok-constructor">OutputError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Error" title="text/pem.Error">Error</a></code><div class="doc-child-prose">An output operation failed; the advanced writer is returned separately.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Header">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Header</strong></code><span class="doc-sig-links"><a href="#t-Header" title="Permalink">#</a><a href="/packages/stdlib/text/pem/source/#L33" title="View source at line 33">Source</a></span></div>
<div class="doc-body">

Immutable header metadata; construction and byte observations copy caller storage.

</div>
</article>

# Values

<article class="doc-entry" id="v-block">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">block</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Header" title="text/pem.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a></code><span class="doc-sig-links"><a href="#v-block" title="Permalink">#</a><a href="/packages/stdlib/text/pem/source/#L159" title="View source at line 159">Source</a></span></div>
<div class="doc-body">

Construct an immutable envelope; duplicate byte keys use the final supplied value.

</div>
</article>

<article class="doc-entry" id="v-block-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">block-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-block-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/pem/source/#L167" title="View source at line 167">Source</a></span></div>
<div class="doc-body">

Observe an independently mutable copy of the decoded payload.

</div>
</article>

<article class="doc-entry" id="v-block-headers">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">block-headers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Header" title="text/pem.Header">Header</a></code><span class="doc-sig-links"><a href="#v-block-headers" title="Permalink">#</a><a href="/packages/stdlib/text/pem/source/#L171" title="View source at line 171">Source</a></span></div>
<div class="doc-body">

Observe immutable unique headers in byte-lexicographic key order.

</div>
</article>

<article class="doc-entry" id="v-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-decode" title="Permalink">#</a><a href="/packages/stdlib/text/pem/source/#L526" title="View source at line 526">Source</a></span></div>
<div class="doc-body">

Decode the next well-formed envelope and return a fresh independently mutable remainder.
Candidates start at a line boundary relative to recovery's current slice. Malformed
candidates are skipped by END trailer; absence or terminal malformed metadata returns
None and a fresh copy of the complete original input. Labels and headers preserve bytes.

</div>
</article>

<article class="doc-entry" id="v-encode-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Error" title="text/pem.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/pem/source/#L617" title="View source at line 617">Source</a></span></div>
<div class="doc-body">

Encode a complete fresh envelope or refuse a colon-bearing key without returning partial output.
Arbitrary labels and values are retained exactly, including line breaks; only header keys
containing a colon are refused. Empty payloads add no body line. Metadata is deterministic.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Error" title="text/pem.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/pem/source/#L50" title="View source at line 50">Source</a></span></div>
<div class="doc-body">

Explain a header refusal or identify a retained underlying stream failure.

</div>
</article>

<article class="doc-entry" id="v-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Header" title="text/pem.Header">Header</a></code><span class="doc-sig-links"><a href="#v-header" title="Permalink">#</a><a href="/packages/stdlib/text/pem/source/#L66" title="View source at line 66">Source</a></span></div>
<div class="doc-body">

Construct immutable byte metadata without validating or discarding unusual keys or values.

</div>
</article>

<article class="doc-entry" id="v-header-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Header" title="text/pem.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-header-key" title="Permalink">#</a><a href="/packages/stdlib/text/pem/source/#L70" title="View source at line 70">Source</a></span></div>
<div class="doc-body">

Observe an independently mutable copy of a header key.

</div>
</article>

<article class="doc-entry" id="v-header-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Header" title="text/pem.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-header-value" title="Permalink">#</a><a href="/packages/stdlib/text/pem/source/#L74" title="View source at line 74">Source</a></span></div>
<div class="doc-body">

Observe an independently mutable copy of a header value.

</div>
</article>

<article class="doc-entry" id="v-pem-block-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pem-block-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-pem-block-type" title="Permalink">#</a><a href="/packages/stdlib/text/pem/source/#L163" title="View source at line 163">Source</a></span></div>
<div class="doc-body">

Observe an independently mutable copy of the exact label bytes.

</div>
</article>

<article class="doc-entry" id="v-pem-find-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pem-find-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-pem-find-header" title="Permalink">#</a><a href="/packages/stdlib/text/pem/source/#L175" title="View source at line 175">Source</a></span></div>
<div class="doc-body">

Find an exact case-sensitive byte key, returning a fresh mutable value when present.

</div>
</article>

<article class="doc-entry" id="v-with-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a></code><span class="doc-sig-links"><a href="#v-with-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/pem/source/#L217" title="View source at line 217">Source</a></span></div>
<div class="doc-body">

Replace payload bytes with an owned snapshot while preserving metadata and the original block.

</div>
</article>

<article class="doc-entry" id="v-with-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Header" title="text/pem.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a></code><span class="doc-sig-links"><a href="#v-with-header" title="Permalink">#</a><a href="/packages/stdlib/text/pem/source/#L187" title="View source at line 187">Source</a></span></div>
<div class="doc-body">

Replace or add a header persistently; both blocks retain immutable independently observable metadata.

</div>
</article>

<article class="doc-entry" id="v-with-headers">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-headers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Header" title="text/pem.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a></code><span class="doc-sig-links"><a href="#v-with-headers" title="Permalink">#</a><a href="/packages/stdlib/text/pem/source/#L209" title="View source at line 209">Source</a></span></div>
<div class="doc-body">

Replace all metadata persistently, with sorted last-key-wins semantics and immutable payload sharing.

</div>
</article>

<article class="doc-entry" id="v-with-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a></code><span class="doc-sig-links"><a href="#v-with-type" title="Permalink">#</a><a href="/packages/stdlib/text/pem/source/#L213" title="View source at line 213">Source</a></span></div>
<div class="doc-body">

Replace a label with an owned snapshot, preserving the original block and shared immutable fields.

</div>
</article>

<article class="doc-entry" id="v-without-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">without-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a></code><span class="doc-sig-links"><a href="#v-without-header" title="Permalink">#</a><a href="/packages/stdlib/text/pem/source/#L191" title="View source at line 191">Source</a></span></div>
<div class="doc-body">

Remove a byte key persistently without copying unrelated private payload storage.

</div>
</article>

<article class="doc-entry" id="v-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Block" title="text/pem.Block">Block</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/pem/#t-Error" title="text/pem.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a>)</code><span class="doc-sig-links"><a href="#v-write" title="Permalink">#</a><a href="/packages/stdlib/text/pem/source/#L688" title="View source at line 688">Source</a></span></div>
<div class="doc-body">

Write an envelope with bounded payload storage and explicit continuation ownership.
Validate all keys before any callback. Positive short writes are retried; zero progress,
invalid counts and sink errors preserve the advanced writer and never replay accepted
output. Chunk boundaries are unspecified. This operation never flushes or closes its sink.

</div>
</article>
