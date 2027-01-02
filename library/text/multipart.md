# text/multipart

Multipart wire primitives over arbitrary bytes, exact multi-value headers and explicit delimiter observations.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/multipart</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/multipart/source/">View source</a><a href="/packages/search/?q=%2Btext/multipart">Search module</a><a href="/reference-sources/text/multipart.cinch" download="multipart.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/word](../data/bytes/word.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/ordering](../data/ordering.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md), [text/mime](mime.md).

<details class="doc-synopsis"><summary>Synopsis (29 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-BodyScan">BodyScan</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BodyScan</strong></code></li><li><a class="syn-name" href="#t-Delimiter">Delimiter</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Delimiter</strong></code></li><li><a class="syn-name" href="#t-Headers">Headers</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Headers</strong></code></li><li><a class="syn-name" href="#t-MultipartSyntax">MultipartSyntax</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MultipartSyntax</strong></code></li><li><a class="syn-name" href="#v-body-scan">body-scan</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">body-scan</strong>: (<span class="tok-variable">len</span> <span class="tok-variable">arg0</span> <span class="tok-operator">&lt;=</span> 4096) <span class="tok-operator">=&gt;</span> (<span class="tok-variable">arg0</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">arg1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">arg2</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">arg3</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">arg4</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-BodyScan" title="text/multipart.BodyScan">BodyScan</a></code></li><li><a class="syn-name" href="#v-check-boundary">check-boundary</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">check-boundary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-MultipartSyntax" title="text/multipart.MultipartSyntax">MultipartSyntax</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-delimiter-line">delimiter-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">delimiter-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Delimiter" title="text/multipart.Delimiter">Delimiter</a></code></li><li><a class="syn-name" href="#v-field-disposition">field-disposition</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">field-disposition</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-file-disposition">file-disposition</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">file-disposition</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-form-content-type">form-content-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">form-content-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-header-append">header-append</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a></code></li><li><a class="syn-name" href="#v-header-append-raw">header-append-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-append-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a></code></li><li><a class="syn-name" href="#v-header-drop">header-drop</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-drop</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a></code></li><li><a class="syn-name" href="#v-header-drop-raw">header-drop-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-drop-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a></code></li><li><a class="syn-name" href="#v-header-get">header-get</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-header-key">header-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-header-pairs">header-pairs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-pairs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-header-set">header-set</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a></code></li><li><a class="syn-name" href="#v-header-set-raw">header-set-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-set-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a></code></li><li><a class="syn-name" href="#v-header-size">header-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-header-values">header-values</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-values</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-header-wire">header-wire</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-wire</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-headers">headers</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">headers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a></code></li><li><a class="syn-name" href="#v-multipart-find-byte">multipart-find-byte</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">multipart-find-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-parse-header-line">parse-header-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-header-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-MultipartSyntax" title="text/multipart.MultipartSyntax">MultipartSyntax</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-posix-filename">posix-filename</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">posix-filename</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-prefix">prefix</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-syntax-message">syntax-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">syntax-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-MultipartSyntax" title="text/multipart.MultipartSyntax">MultipartSyntax</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-trim-header-line">trim-header-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">trim-header-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-BodyScan">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BodyScan</strong></code><span class="doc-sig-links"><a href="#t-BodyScan" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L406" title="View source at line 406">Source</a></span></div>
<div class="doc-body">

A body scan separates confirmed payload from incomplete delimiters and end.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-BodyPrefix"><code><strong class="tok-constructor">BodyPrefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-BodyScan" title="text/multipart.BodyScan">BodyScan</a></code><div class="doc-child-prose">Emit the confirmed payload prefix before rescanning additional input.</div></li><li id="k-BodyNeedMore"><code><strong class="tok-constructor">BodyNeedMore</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-BodyScan" title="text/multipart.BodyScan">BodyScan</a></code><div class="doc-child-prose">Retain the entire span until additional bytes or terminal status arrive.</div></li><li id="k-BodyEnd"><code><strong class="tok-constructor">BodyEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-BodyScan" title="text/multipart.BodyScan">BodyScan</a></code><div class="doc-child-prose">A valid delimiter begins after this exact payload prefix.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Delimiter">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Delimiter</strong></code><span class="doc-sig-links"><a href="#t-Delimiter" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L539" title="View source at line 539">Source</a></span></div>
<div class="doc-body">

Delimiter recognition retains the first ordinary line's newline policy.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-NoDelimiter"><code><strong class="tok-constructor">NoDelimiter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Delimiter" title="text/multipart.Delimiter">Delimiter</a></code><div class="doc-child-prose">The complete supplied line is neither an ordinary nor a final delimiter.</div></li><li id="k-NextDelimiter"><code><strong class="tok-constructor">NextDelimiter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Delimiter" title="text/multipart.Delimiter">Delimiter</a></code><div class="doc-child-prose">An ordinary delimiter selects this LF-only versus CRLF policy.</div></li><li id="k-FinalDelimiter"><code><strong class="tok-constructor">FinalDelimiter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Delimiter" title="text/multipart.Delimiter">Delimiter</a></code><div class="doc-child-prose">A final delimiter terminates the multipart message.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Headers">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Headers</strong></code><span class="doc-sig-links"><a href="#t-Headers" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L114" title="View source at line 114">Source</a></span></div>
<div class="doc-body">

Privately retained exact keys and ordered values.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Headers"><code><strong class="tok-constructor">Headers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a></code><div class="doc-child-prose">Private list storage; each exact key occurs at most once.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-MultipartSyntax">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MultipartSyntax</strong></code><span class="doc-sig-links"><a href="#t-MultipartSyntax" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L33" title="View source at line 33">Source</a></span></div>
<div class="doc-body">

Named protocol refusals retain the original offending wire bytes.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-BoundaryLength"><code><strong class="tok-constructor">BoundaryLength</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-MultipartSyntax" title="text/multipart.MultipartSyntax">MultipartSyntax</a></code><div class="doc-child-prose">Writer boundaries contain between one and seventy bytes.</div></li><li id="k-BoundaryCharacter"><code><strong class="tok-constructor">BoundaryCharacter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-MultipartSyntax" title="text/multipart.MultipartSyntax">MultipartSyntax</a></code><div class="doc-child-prose">A writer boundary contains a forbidden byte or trailing space.</div></li><li id="k-HeaderInitial"><code><strong class="tok-constructor">HeaderInitial</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-MultipartSyntax" title="text/multipart.MultipartSyntax">MultipartSyntax</a></code><div class="doc-child-prose">A header block begins with a continuation line.</div></li><li id="k-HeaderMissingColon"><code><strong class="tok-constructor">HeaderMissingColon</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-MultipartSyntax" title="text/multipart.MultipartSyntax">MultipartSyntax</a></code><div class="doc-child-prose">The first physical header line lacks its field-name colon.</div></li><li id="k-HeaderMalformed"><code><strong class="tok-constructor">HeaderMalformed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-MultipartSyntax" title="text/multipart.MultipartSyntax">MultipartSyntax</a></code><div class="doc-child-prose">A field key or value contains a refused wire byte.</div></li><li id="k-MessageTooLarge"><code><strong class="tok-constructor">MessageTooLarge</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-MultipartSyntax" title="text/multipart.MultipartSyntax">MultipartSyntax</a></code><div class="doc-child-prose">A configured part, header or form-memory limit was exceeded.</div></li><li id="k-EmptyBoundary"><code><strong class="tok-constructor">EmptyBoundary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-MultipartSyntax" title="text/multipart.MultipartSyntax">MultipartSyntax</a></code><div class="doc-child-prose">A reader has an empty boundary.</div></li><li id="k-UnexpectedLine"><code><strong class="tok-constructor">UnexpectedLine</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-MultipartSyntax" title="text/multipart.MultipartSyntax">MultipartSyntax</a></code><div class="doc-child-prose">A post-part line is neither a separator nor a delimiter.</div></li><li id="k-ExpectedPart"><code><strong class="tok-constructor">ExpectedPart</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-MultipartSyntax" title="text/multipart.MultipartSyntax">MultipartSyntax</a></code><div class="doc-child-prose">A separator was followed by an unexpected next-part line.</div></li><li id="k-BufferFull"><code><strong class="tok-constructor">BufferFull</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-MultipartSyntax" title="text/multipart.MultipartSyntax">MultipartSyntax</a></code><div class="doc-child-prose">A bounded lookahead cannot contain the pending line or delimiter.</div></li><li id="k-UnexpectedEnd"><code><strong class="tok-constructor">UnexpectedEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-MultipartSyntax" title="text/multipart.MultipartSyntax">MultipartSyntax</a></code><div class="doc-child-prose">Input ended before a terminating multipart delimiter.</div></li><li id="k-InputEnd"><code><strong class="tok-constructor">InputEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-MultipartSyntax" title="text/multipart.MultipartSyntax">MultipartSyntax</a></code><div class="doc-child-prose">Ordinary EOF, retained distinctly when a higher-level operation wraps it.</div></li><li id="k-NoProgress"><code><strong class="tok-constructor">NoProgress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-MultipartSyntax" title="text/multipart.MultipartSyntax">MultipartSyntax</a></code><div class="doc-child-prose">A buffered source returned one hundred consecutive empty successful reads.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-body-scan">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">body-scan</strong>: (<span class="tok-variable">len</span> <span class="tok-variable">arg0</span> <span class="tok-operator">&lt;=</span> 4096) <span class="tok-operator">=&gt;</span> (<span class="tok-variable">arg0</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">arg1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">arg2</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">arg3</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">arg4</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-BodyScan" title="text/multipart.BodyScan">BodyScan</a></code><span class="doc-sig-links"><a href="#v-body-scan" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L466" title="View source at line 466">Source</a></span></div>
<div class="doc-body">

Observe one bounded raw-body span; terminal status decides ambiguous suffixes.

</div>
</article>

<article class="doc-entry" id="v-check-boundary">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">check-boundary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-MultipartSyntax" title="text/multipart.MultipartSyntax">MultipartSyntax</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-check-boundary" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L268" title="View source at line 268">Source</a></span></div>
<div class="doc-body">

Validate a writer boundary without imposing this restriction on readers.

</div>
</article>

<article class="doc-entry" id="v-delimiter-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">delimiter-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Delimiter" title="text/multipart.Delimiter">Delimiter</a></code><span class="doc-sig-links"><a href="#v-delimiter-line" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L557" title="View source at line 557">Source</a></span></div>
<div class="doc-body">

Classify a complete line without validating a reader's arbitrary boundary.

</div>
</article>

<article class="doc-entry" id="v-field-disposition">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">field-disposition</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-field-disposition" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L311" title="View source at line 311">Source</a></span></div>
<div class="doc-body">

Render the exact disposition for a named value field.

</div>
</article>

<article class="doc-entry" id="v-file-disposition">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">file-disposition</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-file-disposition" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L315" title="View source at line 315">Source</a></span></div>
<div class="doc-body">

Render the exact disposition for a named file field.

</div>
</article>

<article class="doc-entry" id="v-form-content-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">form-content-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-form-content-type" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L282" title="View source at line 282">Source</a></span></div>
<div class="doc-body">

Render a form content type with exactly the required boundary quoting.

</div>
</article>

<article class="doc-entry" id="v-header-append">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a></code><span class="doc-sig-links"><a href="#v-header-append" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L218" title="View source at line 218">Source</a></span></div>
<div class="doc-body">

Append a value under a canonicalized lookup key.

</div>
</article>

<article class="doc-entry" id="v-header-append-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-append-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a></code><span class="doc-sig-links"><a href="#v-header-append-raw" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L206" title="View source at line 206">Source</a></span></div>
<div class="doc-body">

Append an independently retained raw-key value without changing key spelling.

</div>
</article>

<article class="doc-entry" id="v-header-drop">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-drop</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a></code><span class="doc-sig-links"><a href="#v-header-drop" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L222" title="View source at line 222">Source</a></span></div>
<div class="doc-body">

Delete a canonicalized lookup key without touching differently spelled raw keys.

</div>
</article>

<article class="doc-entry" id="v-header-drop-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-drop-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a></code><span class="doc-sig-links"><a href="#v-header-drop-raw" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L210" title="View source at line 210">Source</a></span></div>
<div class="doc-body">

Delete only the exact raw-key entry.

</div>
</article>

<article class="doc-entry" id="v-header-get">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-header-get" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L198" title="View source at line 198">Source</a></span></div>
<div class="doc-body">

Read the first canonical-key value, using an empty buffer for absent/empty lists.

</div>
</article>

<article class="doc-entry" id="v-header-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-header-key" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L188" title="View source at line 188">Source</a></span></div>
<div class="doc-body">

Canonicalize token keys; invalid and space-containing raw keys stay exact.

</div>
</article>

<article class="doc-entry" id="v-header-pairs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-pairs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-header-pairs" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L161" title="View source at line 161">Source</a></span></div>
<div class="doc-body">

Observe sorted raw keys and original per-key value order in fresh storage.

</div>
</article>

<article class="doc-entry" id="v-header-set">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a></code><span class="doc-sig-links"><a href="#v-header-set" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L214" title="View source at line 214">Source</a></span></div>
<div class="doc-body">

Replace the values under a canonicalized lookup key.

</div>
</article>

<article class="doc-entry" id="v-header-set-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-set-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a></code><span class="doc-sig-links"><a href="#v-header-set-raw" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L202" title="View source at line 202">Source</a></span></div>
<div class="doc-body">

Replace an exact raw key with privately owned values.

</div>
</article>

<article class="doc-entry" id="v-header-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-header-size" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L234" title="View source at line 234">Source</a></span></div>
<div class="doc-body">

Exact form-budget charge: four hundred plus per-key and value overhead.

</div>
</article>

<article class="doc-entry" id="v-header-values">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-values</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-header-values" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L194" title="View source at line 194">Source</a></span></div>
<div class="doc-body">

Read every value for a canonicalized lookup key into fresh snapshots.

</div>
</article>

<article class="doc-entry" id="v-header-wire">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-wire</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-header-wire" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L252" title="View source at line 252">Source</a></span></div>
<div class="doc-body">

Serialize a complete header block with sorted raw keys and a final blank line.

</div>
</article>

<article class="doc-entry" id="v-headers">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">headers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-Headers" title="text/multipart.Headers">Headers</a></code><span class="doc-sig-links"><a href="#v-headers" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L148" title="View source at line 148">Source</a></span></div>
<div class="doc-body">

Construct exact-key headers, including empty lists and arbitrary raw keys.

</div>
</article>

<article class="doc-entry" id="v-multipart-find-byte">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">multipart-find-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-multipart-find-byte" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L388" title="View source at line 388">Source</a></span></div>
<div class="doc-body">

Return the first target byte at or after start, or the input length.

</div>
</article>

<article class="doc-entry" id="v-parse-header-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-header-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-MultipartSyntax" title="text/multipart.MultipartSyntax">MultipartSyntax</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-parse-header-line" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L508" title="View source at line 508">Source</a></span></div>
<div class="doc-body">

Parse one unfolded logical header line, preserving exact refused bytes.

</div>
</article>

<article class="doc-entry" id="v-posix-filename">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">posix-filename</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-posix-filename" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L531" title="View source at line 531">Source</a></span></div>
<div class="doc-body">

Apply the POSIX basename byte policy, including empty and all-separator cases.

</div>
</article>

<article class="doc-entry" id="v-prefix">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-prefix" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L402" title="View source at line 402">Source</a></span></div>
<div class="doc-body">

Test a complete raw prefix without exposing retained bytes.

</div>
</article>

<article class="doc-entry" id="v-syntax-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">syntax-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/multipart/#t-MultipartSyntax" title="text/multipart.MultipartSyntax">MultipartSyntax</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-syntax-message" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L62" title="View source at line 62">Source</a></span></div>
<div class="doc-body">

Render exact wire diagnostics while retaining the typed refusal.

</div>
</article>

<article class="doc-entry" id="v-trim-header-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">trim-header-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-trim-header-line" title="Permalink">#</a><a href="/packages/stdlib/text/multipart/source/#L489" title="View source at line 489">Source</a></span></div>
<div class="doc-body">

Trim only header space and tab, never Unicode whitespace or body bytes.

</div>
</article>
