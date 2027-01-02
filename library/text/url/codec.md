# text/url/codec

Checked percent codecs for URL components, exact escaped sizing and optional UTF-8 text views.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/url/codec</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/url/codec/source/">View source</a><a href="/packages/search/?q=%2Btext/url/codec">Search module</a><a href="/reference-sources/text/url/codec.cinch" download="codec.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bytes](../../data/bytes.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [data/wide](../../data/wide.md), [text/url/error](error.md).

<details class="doc-notes"><summary>Module notes</summary>

Byte-preserving percent escaping for URL components.
Query components map spaces to plus and decode plus as space. Other contexts
preserve plus. Percent decoding validates the complete input before returning
fresh bytes; arbitrary decoded bytes never pass through a text conversion.
Host and zone policies enforce their additional escape restrictions. Portable
16-byte SIMD classifiers skip complete ordinary spans over checked byte buffers.
Checked bulk copies write percent triplets and ordinary runs.

</details>

<details class="doc-synopsis" open><summary>Synopsis (12 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Encoding">Encoding</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Encoding</strong></code></li><li><a class="syn-name" href="#v-escape">escape</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-escaped-length">escaped-length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">escaped-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-path-escape">path-escape</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">path-escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-path-escape-text">path-escape-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">path-escape-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-path-unescape">path-unescape</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">path-unescape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-query-escape">query-escape</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">query-escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-query-escape-text">query-escape-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">query-escape-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-query-unescape">query-unescape</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">query-unescape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-unescape">unescape</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unescape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-unescape-fragment-hint">unescape-fragment-hint</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unescape-fragment-hint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-unescape-path-hint">unescape-path-hint</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unescape-path-hint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Encoding">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Encoding</strong></code><span class="doc-sig-links"><a href="#t-Encoding" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L27" title="View source at line 27">Source</a></span></div>
<div class="doc-body">

The independent byte grammar of one URL component.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Path"><code><strong class="tok-constructor">Path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a></code><div class="doc-child-prose">A complete path, preserving path separators and path punctuation.</div></li><li id="k-PathSegment"><code><strong class="tok-constructor">PathSegment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a></code><div class="doc-child-prose">One path segment, escaping slashes, semicolons, commas and question marks.</div></li><li id="k-Host"><code><strong class="tok-constructor">Host</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a></code><div class="doc-child-prose">A complete host and optional port, preserving accepted host punctuation.</div></li><li id="k-Zone"><code><strong class="tok-constructor">Zone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a></code><div class="doc-child-prose">An IPv6 zone identifier, with restricted percent-decoded bytes.</div></li><li id="k-UserPassword"><code><strong class="tok-constructor">UserPassword</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a></code><div class="doc-child-prose">One username or password, escaping structural authority delimiters.</div></li><li id="k-QueryComponent"><code><strong class="tok-constructor">QueryComponent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a></code><div class="doc-child-prose">One query key or value, using plus for spaces and escaping reserved bytes.</div></li><li id="k-Fragment"><code><strong class="tok-constructor">Fragment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a></code><div class="doc-child-prose">A fragment, preserving its allowed reserved punctuation.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-escape">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-escape" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L278" title="View source at line 278">Source</a></span></div>
<div class="doc-body">

Encode one complete component into fresh bytes, preserving no caller aliases.

</div>
</article>

<article class="doc-entry" id="v-escaped-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">escaped-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-escaped-length" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L189" title="View source at line 189">Source</a></span></div>
<div class="doc-body">

Exact percent-encoded byte count; query-space substitution does not change length.

</div>
</article>

<article class="doc-entry" id="v-path-escape">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">path-escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-path-escape" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L480" title="View source at line 480">Source</a></span></div>
<div class="doc-body">

Escape one arbitrary-byte path segment, including every slash inside the segment.

</div>
</article>

<article class="doc-entry" id="v-path-escape-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">path-escape-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-path-escape-text" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L496" title="View source at line 496">Source</a></span></div>
<div class="doc-body">

Escape UTF-8 text as an ASCII path segment; decoding remains byte based.

</div>
</article>

<article class="doc-entry" id="v-path-unescape">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">path-unescape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-path-unescape" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L484" title="View source at line 484">Source</a></span></div>
<div class="doc-body">

Percent-decode a path component without treating plus as a space.

</div>
</article>

<article class="doc-entry" id="v-query-escape">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">query-escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-query-escape" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L488" title="View source at line 488">Source</a></span></div>
<div class="doc-body">

Escape one arbitrary-byte query key or value, using plus for space.

</div>
</article>

<article class="doc-entry" id="v-query-escape-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">query-escape-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-query-escape-text" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L500" title="View source at line 500">Source</a></span></div>
<div class="doc-body">

Escape UTF-8 text as an ASCII query component; decoding remains byte based.

</div>
</article>

<article class="doc-entry" id="v-query-unescape">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">query-unescape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-query-unescape" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L492" title="View source at line 492">Source</a></span></div>
<div class="doc-body">

Decode a query key or value, mapping plus to space and retaining arbitrary decoded bytes.

</div>
</article>

<article class="doc-entry" id="v-unescape">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unescape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/codec/#t-Encoding" title="text/url/codec.Encoding">Encoding</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-unescape" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L415" title="View source at line 415">Source</a></span></div>
<div class="doc-body">

Decode a complete component to fresh arbitrary bytes, or return a precise failure without partial output.

</div>
</article>

<article class="doc-entry" id="v-unescape-fragment-hint">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unescape-fragment-hint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-unescape-fragment-hint" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L476" title="View source at line 476">Source</a></span></div>
<div class="doc-body">

Decode a raw fragment hint only when its pchar spellings and percent triplets are valid.

</div>
</article>

<article class="doc-entry" id="v-unescape-path-hint">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unescape-path-hint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-unescape-path-hint" title="Permalink">#</a><a href="/packages/stdlib/text/url/codec/source/#L472" title="View source at line 472">Source</a></span></div>
<div class="doc-body">

Decode a raw path hint only when its pchar spellings and percent triplets are valid.

</div>
</article>
