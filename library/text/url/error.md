# text/url/error

Structured URL failures with original byte offsets, context, diagnostics and explicit causes.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/url/error</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/url/error/source/">View source</a><a href="/packages/search/?q=%2Btext/url/error">Search module</a><a href="/reference-sources/text/url/error.cinch" download="error.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bytes](../../data/bytes.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/string](../../data/string.md).

<details class="doc-notes"><summary>Module notes</summary>

Byte-preserving URL failures and typed contextual errors.
URL failures own their diagnostic byte detail and expose copied buffers.
Contextual errors retain a typed cause, an operation and a copied original
input. Temporary and timeout classification is explicit for custom causes;
pure parsing and escaping failures use false for both classifications.

</details>

<details class="doc-synopsis" open><summary>Synopsis (18 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong> <span class="tok-variable">cause</span></code></li><li><a class="syn-name" href="#t-Failure">Failure</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Failure</strong></code></li><li><a class="syn-name" href="#t-FailureKind">FailureKind</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FailureKind</strong></code></li><li><a class="syn-name" href="#v-cause">cause</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cause</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">cause</span></code></li><li><a class="syn-name" href="#v-error">error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-failure">failure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">failure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a></code></li><li><a class="syn-name" href="#v-failure-detail">failure-detail</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">failure-detail</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-failure-kind">failure-kind</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">failure-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code></li><li><a class="syn-name" href="#v-failure-message">failure-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">failure-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-failure-offset">failure-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">failure-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-failure-shift">failure-shift</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">failure-shift</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a></code></li><li><a class="syn-name" href="#v-input">input</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">input</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-operation">operation</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">operation</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-quote-bytes">quote-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">quote-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-render">render</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">render</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. (<span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-temporary">temporary</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">temporary</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-timeout">timeout</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">timeout</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong> <span class="tok-variable">cause</span></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L160" title="View source at line 160">Source</a></span></div>
<div class="doc-body">

A typed cause and the original input for one named URL operation.

</div>
</article>

<article class="doc-entry" id="t-Failure">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Failure</strong></code><span class="doc-sig-links"><a href="#t-Failure" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L54" title="View source at line 54">Source</a></span></div>
<div class="doc-body">

An immutable failure class, component-relative byte offset and exact copied byte detail.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Failure"><code><strong class="tok-constructor">Failure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a></code><div class="doc-child-prose">Private owned diagnostic payload; getters never expose its mutable storage.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-FailureKind">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FailureKind</strong></code><span class="doc-sig-links"><a href="#t-FailureKind" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L25" title="View source at line 25">Source</a></span></div>
<div class="doc-body">

A precise class of malformed URL, percent escape or query input.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidEscape"><code><strong class="tok-constructor">InvalidEscape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">A percent sign is not followed by two allowed hexadecimal digits.</div></li><li id="k-InvalidHost"><code><strong class="tok-constructor">InvalidHost</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">An unescaped ASCII byte is not permitted in a host or zone.</div></li><li id="k-ControlByte"><code><strong class="tok-constructor">ControlByte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">The URL contains an ASCII control byte or DEL.</div></li><li id="k-MissingScheme"><code><strong class="tok-constructor">MissingScheme</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">A colon appears without a nonempty valid scheme prefix.</div></li><li id="k-InvalidRequest"><code><strong class="tok-constructor">InvalidRequest</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">A request target is neither an absolute URL nor an absolute path.</div></li><li id="k-EmptyRequest"><code><strong class="tok-constructor">EmptyRequest</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">A request target is empty.</div></li><li id="k-PathColon"><code><strong class="tok-constructor">PathColon</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">A relative URL's first path segment contains a colon.</div></li><li id="k-InvalidPort"><code><strong class="tok-constructor">InvalidPort</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">A host suffix after a colon is not an optional decimal port.</div></li><li id="k-MissingBracket"><code><strong class="tok-constructor">MissingBracket</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">A bracketed IP literal has no closing bracket.</div></li><li id="k-InvalidIpLiteral"><code><strong class="tok-constructor">InvalidIpLiteral</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">A bracketed address is not a valid IPv6 literal with an optional nonempty zone.</div></li><li id="k-InvalidUserinfo"><code><strong class="tok-constructor">InvalidUserinfo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">An authority contains unsupported unescaped user-information bytes.</div></li><li id="k-QuerySemicolon"><code><strong class="tok-constructor">QuerySemicolon</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">A query setting contains an unescaped semicolon.</div></li><li id="k-TooManyParameters"><code><strong class="tok-constructor">TooManyParameters</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><div class="doc-child-prose">The raw query contains more fields than its configured limit.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-cause">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cause</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">cause</span></code><span class="doc-sig-links"><a href="#v-cause" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L177" title="View source at line 177">Source</a></span></div>
<div class="doc-body">

Unwrap the original typed cause without erasing its type or information.

</div>
</article>

<article class="doc-entry" id="v-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span></code><span class="doc-sig-links"><a href="#v-error" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L165" title="View source at line 165">Source</a></span></div>
<div class="doc-body">

Wrap any typed cause with copied input and caller-supplied temporary/timeout flags.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L195" title="View source at line 195">Source</a></span></div>
<div class="doc-body">

Render a URL parsing or escaping context with its structured built-in failure.

</div>
</article>

<article class="doc-entry" id="v-failure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">failure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a></code><span class="doc-sig-links"><a href="#v-failure" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L64" title="View source at line 64">Source</a></span></div>
<div class="doc-body">

Construct a byte-precise failure without losing non-UTF-8 detail.

</div>
</article>

<article class="doc-entry" id="v-failure-detail">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">failure-detail</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-failure-detail" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L76" title="View source at line 76">Source</a></span></div>
<div class="doc-body">

Return a fresh copy of the exact offending bytes, including non-UTF-8 bytes.

</div>
</article>

<article class="doc-entry" id="v-failure-kind">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">failure-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-FailureKind" title="text/url/error.FailureKind">FailureKind</a></code><span class="doc-sig-links"><a href="#v-failure-kind" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L68" title="View source at line 68">Source</a></span></div>
<div class="doc-body">

Observe the named failure class.

</div>
</article>

<article class="doc-entry" id="v-failure-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">failure-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-failure-message" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L142" title="View source at line 142">Source</a></span></div>
<div class="doc-body">

Render a named failure while retaining its raw detail separately for programmatic handling.

</div>
</article>

<article class="doc-entry" id="v-failure-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">failure-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-failure-offset" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L72" title="View source at line 72">Source</a></span></div>
<div class="doc-body">

Observe the zero-based byte position within the component being processed.

</div>
</article>

<article class="doc-entry" id="v-failure-shift">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">failure-shift</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Failure" title="text/url/error.Failure">Failure</a></code><span class="doc-sig-links"><a href="#v-failure-shift" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L80" title="View source at line 80">Source</a></span></div>
<div class="doc-body">

Rebase a component-relative failure into a larger original byte interval.

</div>
</article>

<article class="doc-entry" id="v-input">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">input</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-input" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L173" title="View source at line 173">Source</a></span></div>
<div class="doc-body">

Return a fresh copy of the original operation input, without requiring valid UTF-8.

</div>
</article>

<article class="doc-entry" id="v-operation">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">operation</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-operation" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L169" title="View source at line 169">Source</a></span></div>
<div class="doc-body">

Observe the operation name associated with the failure.

</div>
</article>

<article class="doc-entry" id="v-quote-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">quote-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-quote-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L131" title="View source at line 131">Source</a></span></div>
<div class="doc-body">

Produce an ASCII byte-exact quoted diagnostic; non-ASCII bytes use hexadecimal escapes.

</div>
</article>

<article class="doc-entry" id="v-render">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">render</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. (<span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-render" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L189" title="View source at line 189">Source</a></span></div>
<div class="doc-body">

Render any typed contextual error using its supplied cause formatter.

</div>
</article>

<article class="doc-entry" id="v-temporary">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">temporary</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-temporary" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L181" title="View source at line 181">Source</a></span></div>
<div class="doc-body">

Observe explicit temporary classification; pure parsing failures are not temporary.

</div>
</article>

<article class="doc-entry" id="v-timeout">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">timeout</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">cause</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/error/#t-Error" title="text/url/error.Error">Error</a> <span class="tok-variable">cause</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-timeout" title="Permalink">#</a><a href="/packages/stdlib/text/url/error/source/#L185" title="View source at line 185">Source</a></span></div>
<div class="doc-body">

Observe explicit timeout classification; pure parsing failures do not time out.

</div>
</article>
