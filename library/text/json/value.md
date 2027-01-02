# text/json/value

Owned JSON documents and navigation tapes, raw number spellings, exact numeric values and input-bearing errors, resumable lexical state and byte-preserving formatting.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/json/value</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/json/value/source/">View source</a><a href="/packages/search/?q=%2Btext/json/value">Search module</a><a href="/reference-sources/text/json/value.cinch" download="value.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/array](../../data/array.md), [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/bytes/word](../../data/bytes/word.md), [data/char](../../data/char.md), [data/int](../../data/int.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [data/unicode/kernel](../../data/unicode/kernel.md), [data/wide](../../data/wide.md), [text/json/binary32](binary32.md), [text/show](../show.md).

<details class="doc-notes"><summary>Module notes</summary>

Exact JSON syntax, immutable source-backed values and byte-preserving formatting.
Documents own one byte snap-range and an immutable navigation tape. Returned
byte buffers are independent copies; scalar strings replace malformed UTF-8
and unmatched surrogate escapes while number spellings remain exact.

Use json-document to validate once, then json-object-lookup or json-array-get
to select a subtree. Lookup returns the last matching decoded name. For one
pass in source order, json-object-fold and json-array-fold avoid building
lists. Use json-object-cursor and json-next-member to stop partway through
an object. Retaining a view or cursor also retains the source document.

</details>

<details class="doc-synopsis"><summary>Synopsis (144 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Document">Document</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Document</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-JsonLexeme">JsonLexeme</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">JsonLexeme</strong></code></li><li><a class="syn-name" href="#t-Kind">Kind</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Kind</strong></code></li><li><a class="syn-name" href="#t-LexState">LexState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">LexState</strong></code></li><li><a class="syn-name" href="#t-LexStep">LexStep</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">LexStep</strong></code></li><li><a class="syn-name" href="#t-LexTag">LexTag</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">LexTag</strong></code></li><li><a class="syn-name" href="#t-Member">Member</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Member</strong></code></li><li><a class="syn-name" href="#t-Number">Number</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Number</strong></code></li><li><a class="syn-name" href="#t-NumericError">NumericError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">NumericError</strong></code></li><li><a class="syn-name" href="#t-NumericErrorKind">NumericErrorKind</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">NumericErrorKind</strong></code></li><li><a class="syn-name" href="#t-NumericResult">NumericResult</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">NumericResult</strong> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#t-ObjectCursor">ObjectCursor</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ObjectCursor</strong></code></li><li><a class="syn-name" href="#t-RawMessage">RawMessage</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RawMessage</strong></code></li><li><a class="syn-name" href="#t-ScanResult">ScanResult</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ScanResult</strong></code></li><li><a class="syn-name" href="#t-SemanticInfo">SemanticInfo</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SemanticInfo</strong></code></li><li><a class="syn-name" href="#t-SyntacticInfo">SyntacticInfo</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SyntacticInfo</strong></code></li><li><a class="syn-name" href="#t-TypeInfo">TypeInfo</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TypeInfo</strong></code></li><li><a class="syn-name" href="#t-Value">Value</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Value</strong></code></li><li><a class="syn-name" href="#t-WriteInfo">WriteInfo</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">WriteInfo</strong></code></li><li><a class="syn-name" href="#v-append-compact">append-compact</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-compact</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-append-html-escape">append-html-escape</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-html-escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-append-indent">append-indent</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-indent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-append-indent-bytes">append-indent-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-indent-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-array-fold">array-fold</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">array-fold</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-array-get">array-get</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">array-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a></code></li><li><a class="syn-name" href="#v-array-length">array-length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">array-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-array-values">array-values</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">array-values</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a>)</code></li><li><a class="syn-name" href="#v-bool">bool</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-compact">compact</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compact</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-complete">complete</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">complete</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-container-refusal">container-refusal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">container-refusal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code></li><li><a class="syn-name" href="#v-document">document</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">document</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Document" title="text/json/value.Document">Document</a></code></li><li><a class="syn-name" href="#v-document-input">document-input</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">document-input</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Document" title="text/json/value.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-document-value">document-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">document-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Document" title="text/json/value.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a></code></li><li><a class="syn-name" href="#v-empty-number">empty-number</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">empty-number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a></code></li><li><a class="syn-name" href="#v-error-cause">error-cause</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-cause</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code></li><li><a class="syn-name" href="#v-error-invalid-value">error-invalid-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-invalid-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-error-numeric">error-numeric</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-numeric</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericError" title="text/json/value.NumericError">NumericError</a></code></li><li><a class="syn-name" href="#v-error-offset">error-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-error-path">error-path</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-error-preserved-context">error-preserved-context</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-preserved-context</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code></li><li><a class="syn-name" href="#v-error-returned">error-returned</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-returned</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code></li><li><a class="syn-name" href="#v-error-semantic">error-semantic</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-semantic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a></code></li><li><a class="syn-name" href="#v-error-syntactic">error-syntactic</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-syntactic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SyntacticInfo" title="text/json/value.SyntacticInfo">SyntacticInfo</a></code></li><li><a class="syn-name" href="#v-error-type-info">error-type-info</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-type-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-TypeInfo" title="text/json/value.TypeInfo">TypeInfo</a></code></li><li><a class="syn-name" href="#v-error-value">error-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-error-write-info">error-write-info</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-write-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-WriteInfo" title="text/json/value.WriteInfo">WriteInfo</a></code></li><li><a class="syn-name" href="#v-error-written-bytes">error-written-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-written-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-html-escape">html-escape</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">html-escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-indent">indent</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">indent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-indent-bytes">indent-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">indent-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-indent-prefix">indent-prefix</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">indent-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-json-error-record">json-error-record</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">json-error-record</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-json-error-type">json-error-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">json-error-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-lex-read">lex-read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lex-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexState" title="text/json/value.LexState">LexState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexStep" title="text/json/value.LexStep">LexStep</a></code></li><li><a class="syn-name" href="#v-lex-read-positioned">lex-read-positioned</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lex-read-positioned</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexState" title="text/json/value.LexState">LexState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexStep" title="text/json/value.LexStep">LexStep</a></code></li><li><a class="syn-name" href="#v-lex-start">lex-start</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lex-start</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexState" title="text/json/value.LexState">LexState</a></code></li><li><a class="syn-name" href="#v-lexeme-end">lexeme-end</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lexeme-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-JsonLexeme" title="text/json/value.JsonLexeme">JsonLexeme</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-lexeme-int64">lexeme-int64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lexeme-int64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-JsonLexeme" title="text/json/value.JsonLexeme">JsonLexeme</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-lexeme-start">lexeme-start</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lexeme-start</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-JsonLexeme" title="text/json/value.JsonLexeme">JsonLexeme</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-lexeme-string">lexeme-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lexeme-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-JsonLexeme" title="text/json/value.JsonLexeme">JsonLexeme</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-lexeme-tag">lexeme-tag</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lexeme-tag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-JsonLexeme" title="text/json/value.JsonLexeme">JsonLexeme</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexTag" title="text/json/value.LexTag">LexTag</a></code></li><li><a class="syn-name" href="#v-member-key">member-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">member-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Member" title="text/json/value.Member">Member</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a></code></li><li><a class="syn-name" href="#v-member-name">member-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">member-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Member" title="text/json/value.Member">Member</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-member-value">member-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">member-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Member" title="text/json/value.Member">Member</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a></code></li><li><a class="syn-name" href="#v-next-member">next-member</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">next-member</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-ObjectCursor" title="text/json/value.ObjectCursor">ObjectCursor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Member" title="text/json/value.Member">Member</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-ObjectCursor" title="text/json/value.ObjectCursor">ObjectCursor</a>)</code></li><li><a class="syn-name" href="#v-number">number</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a></code></li><li><a class="syn-name" href="#v-number-bytes">number-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">number-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-number-check">number-check</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">number-check</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a></code></li><li><a class="syn-name" href="#v-number-float32">number-float32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">number-float32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a></code></li><li><a class="syn-name" href="#v-number-float64">number-float64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">number-float64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code></li><li><a class="syn-name" href="#v-number-float64-result">number-float64-result</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">number-float64-result</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericResult" title="text/json/value.NumericResult">NumericResult</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code></li><li><a class="syn-name" href="#v-number-from-bytes">number-from-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">number-from-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a></code></li><li><a class="syn-name" href="#v-number-from-text">number-from-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">number-from-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a></code></li><li><a class="syn-name" href="#v-number-int64">number-int64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">number-int64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-number-int64-result">number-int64-result</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">number-int64-result</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericResult" title="text/json/value.NumericResult">NumericResult</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-number-text">number-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">number-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-numeric-error">numeric-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">numeric-error</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericResult" title="text/json/value.NumericResult">NumericResult</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericError" title="text/json/value.NumericError">NumericError</a></code></li><li><a class="syn-name" href="#v-numeric-error-bytes">numeric-error-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">numeric-error-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericError" title="text/json/value.NumericError">NumericError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-numeric-error-function">numeric-error-function</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">numeric-error-function</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericError" title="text/json/value.NumericError">NumericError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-numeric-error-info">numeric-error-info</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">numeric-error-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericErrorKind" title="text/json/value.NumericErrorKind">NumericErrorKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericError" title="text/json/value.NumericError">NumericError</a></code></li><li><a class="syn-name" href="#v-numeric-error-input">numeric-error-input</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">numeric-error-input</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericError" title="text/json/value.NumericError">NumericError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-numeric-error-kind">numeric-error-kind</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">numeric-error-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericError" title="text/json/value.NumericError">NumericError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericErrorKind" title="text/json/value.NumericErrorKind">NumericErrorKind</a></code></li><li><a class="syn-name" href="#v-numeric-error-message">numeric-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">numeric-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericError" title="text/json/value.NumericError">NumericError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-numeric-is-range">numeric-is-range</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">numeric-is-range</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericError" title="text/json/value.NumericError">NumericError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-numeric-result">numeric-result</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">numeric-result</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericResult" title="text/json/value.NumericResult">NumericResult</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericError" title="text/json/value.NumericError">NumericError</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-numeric-value">numeric-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">numeric-value</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericResult" title="text/json/value.NumericResult">NumericResult</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-object-cursor">object-cursor</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">object-cursor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-ObjectCursor" title="text/json/value.ObjectCursor">ObjectCursor</a></code></li><li><a class="syn-name" href="#v-object-fold">object-fold</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">object-fold</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Member" title="text/json/value.Member">Member</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-object-lookup">object-lookup</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">object-lookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a></code></li><li><a class="syn-name" href="#v-object-members">object-members</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">object-members</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Member" title="text/json/value.Member">Member</a>)</code></li><li><a class="syn-name" href="#v-prefix-next-offset">prefix-next-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prefix-next-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-preserve-error-context">preserve-error-context</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">preserve-error-context</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code></li><li><a class="syn-name" href="#v-quote">quote</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">quote</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-quote-bytes">quote-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">quote-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-raw-bytes">raw-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-RawMessage" title="text/json/value.RawMessage">RawMessage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-raw-from-bytes">raw-from-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-from-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-RawMessage" title="text/json/value.RawMessage">RawMessage</a></code></li><li><a class="syn-name" href="#v-raw-null">raw-null</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-null</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-RawMessage" title="text/json/value.RawMessage">RawMessage</a></code></li><li><a class="syn-name" href="#v-raw-replace">raw-replace</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-replace</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-RawMessage" title="text/json/value.RawMessage">RawMessage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-RawMessage" title="text/json/value.RawMessage">RawMessage</a></code></li><li><a class="syn-name" href="#v-refusal">refusal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">refusal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code></li><li><a class="syn-name" href="#v-scan-document">scan-document</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-document</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-ScanResult" title="text/json/value.ScanResult">ScanResult</a></code></li><li><a class="syn-name" href="#v-scan-error">scan-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-ScanResult" title="text/json/value.ScanResult">ScanResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code></li><li><a class="syn-name" href="#v-scan-value">scan-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-ScanResult" title="text/json/value.ScanResult">ScanResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a></code></li><li><a class="syn-name" href="#v-semantic-action">semantic-action</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">semantic-action</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-semantic-bytes">semantic-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">semantic-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-semantic-field-path">semantic-field-path</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">semantic-field-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-semantic-info">semantic-info</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">semantic-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a></code></li><li><a class="syn-name" href="#v-semantic-info-with-optional-type">semantic-info-with-optional-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">semantic-info-with-optional-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a></code></li><li><a class="syn-name" href="#v-semantic-info-with-value">semantic-info-with-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">semantic-info-with-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a></code></li><li><a class="syn-name" href="#v-semantic-kind">semantic-kind</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">semantic-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Kind" title="text/json/value.Kind">Kind</a></code></li><li><a class="syn-name" href="#v-semantic-kind-byte">semantic-kind-byte</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">semantic-kind-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-semantic-offset">semantic-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">semantic-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-semantic-pointer">semantic-pointer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">semantic-pointer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-semantic-reported-bytes">semantic-reported-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">semantic-reported-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-semantic-type">semantic-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">semantic-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-semantic-type-option">semantic-type-option</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">semantic-type-option</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-semantic-with-field-path">semantic-with-field-path</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">semantic-with-field-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a></code></li><li><a class="syn-name" href="#v-semantic-with-offset">semantic-with-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">semantic-with-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a></code></li><li><a class="syn-name" href="#v-semantic-with-pointer">semantic-with-pointer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">semantic-with-pointer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a></code></li><li><a class="syn-name" href="#v-semantic-with-type">semantic-with-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">semantic-with-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a></code></li><li><a class="syn-name" href="#v-source">source</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">source</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-structural-refusal">structural-refusal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">structural-refusal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code></li><li><a class="syn-name" href="#v-syntactic-info">syntactic-info</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">syntactic-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SyntacticInfo" title="text/json/value.SyntacticInfo">SyntacticInfo</a></code></li><li><a class="syn-name" href="#v-syntactic-offset">syntactic-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">syntactic-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SyntacticInfo" title="text/json/value.SyntacticInfo">SyntacticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-syntactic-pointer">syntactic-pointer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">syntactic-pointer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SyntacticInfo" title="text/json/value.SyntacticInfo">SyntacticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-type-error-field">type-error-field</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-error-field</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-TypeInfo" title="text/json/value.TypeInfo">TypeInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-type-error-offset">type-error-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-error-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-TypeInfo" title="text/json/value.TypeInfo">TypeInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-type-error-record">type-error-record</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-error-record</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-TypeInfo" title="text/json/value.TypeInfo">TypeInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-type-error-type">type-error-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-error-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-TypeInfo" title="text/json/value.TypeInfo">TypeInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-type-error-value">type-error-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-error-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-TypeInfo" title="text/json/value.TypeInfo">TypeInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-type-info">type-info</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-TypeInfo" title="text/json/value.TypeInfo">TypeInfo</a></code></li><li><a class="syn-name" href="#v-type-info-with-record-field">type-info-with-record-field</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-info-with-record-field</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-TypeInfo" title="text/json/value.TypeInfo">TypeInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-TypeInfo" title="text/json/value.TypeInfo">TypeInfo</a></code></li><li><a class="syn-name" href="#v-valid">valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-value-end">value-end</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-value-kind">value-kind</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Kind" title="text/json/value.Kind">Kind</a></code></li><li><a class="syn-name" href="#v-value-number">value-number</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a></code></li><li><a class="syn-name" href="#v-value-start">value-start</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-start</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-value-string">value-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-write-info">write-info</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-WriteInfo" title="text/json/value.WriteInfo">WriteInfo</a></code></li><li><a class="syn-name" href="#v-write-logical-prefix">write-logical-prefix</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-logical-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-WriteInfo" title="text/json/value.WriteInfo">WriteInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-write-written-bytes">write-written-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-written-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-WriteInfo" title="text/json/value.WriteInfo">WriteInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-zero-number">zero-number</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">zero-number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Document">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Document</strong></code><span class="doc-sig-links"><a href="#t-Document" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L684" title="View source at line 684">Source</a></span></div>
<div class="doc-body">

An immutable document retaining one owned source snap-range and its navigation tape.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Document"><code><strong class="tok-constructor">Document</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">Tape</span> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">JsonNode</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Document" title="text/json/value.Document">Document</a></code><div class="doc-child-prose">Private owned source, immutable navigation tape and selected root node.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L264" title="View source at line 264">Source</a></span></div>
<div class="doc-body">

Structured JSON syntax, type, configuration and custom conversion diagnostics.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SyntaxError"><code><strong class="tok-constructor">SyntaxError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><div class="doc-child-prose">Original byte offset and a syntax diagnostic; end-of-input offsets may be zero.</div></li><li id="k-SyntacticError"><code><strong class="tok-constructor">SyntacticError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SyntacticInfo" title="text/json/value.SyntacticInfo">SyntacticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><div class="doc-child-prose">Exact grammar context and its original lexical or structural diagnostic.</div></li><li id="k-TypeError"><code><strong class="tok-constructor">TypeError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><div class="doc-child-prose">Expected type, actual value description, original offset and application field path.</div></li><li id="k-TypeCause"><code><strong class="tok-constructor">TypeCause</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><div class="doc-child-prose">Conversion mismatch metadata and its retained numeric/text conversion cause.</div></li><li id="k-TypeInfoError"><code><strong class="tok-constructor">TypeInfoError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-TypeInfo" title="text/json/value.TypeInfo">TypeInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><div class="doc-child-prose">Exact optional type, record and field metadata with the original conversion cause.</div></li><li id="k-UnsupportedType"><code><strong class="tok-constructor">UnsupportedType</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><div class="doc-child-prose">A type descriptor with no supported JSON representation.</div></li><li id="k-ValueError"><code><strong class="tok-constructor">ValueError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><div class="doc-child-prose">An unsupported or unrepresentable value, with its application type label.</div></li><li id="k-TargetError"><code><strong class="tok-constructor">TargetError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><div class="doc-child-prose">An invalid application decoding descriptor or target configuration.</div></li><li id="k-UnknownField"><code><strong class="tok-constructor">UnknownField</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><div class="doc-child-prose">Unknown member name, original byte offset and application field path.</div></li><li id="k-CustomError"><code><strong class="tok-constructor">CustomError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><div class="doc-child-prose">A custom conversion's type label and original structured cause.</div></li><li id="k-ReturnedError"><code><strong class="tok-constructor">ReturnedError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><div class="doc-child-prose">A method-returned cause whose existing identity and context survive containing application values.</div></li><li id="k-WrittenError"><code><strong class="tok-constructor">WrittenError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-WriteInfo" title="text/json/value.WriteInfo">WriteInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><div class="doc-child-prose">Transparent diagnostic context with independently owned partial output and logical next-value bytes.</div></li><li id="k-PathError"><code><strong class="tok-constructor">PathError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><div class="doc-child-prose">Additional application path context around an existing conversion diagnostic.</div></li><li id="k-EncodingError"><code><strong class="tok-constructor">EncodingError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><div class="doc-child-prose">Explicit strict text conversion failure with its original byte offset.</div></li><li id="k-InvalidValueError"><code><strong class="tok-constructor">InvalidValueError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><div class="doc-child-prose">An unrepresentable encoding state without a valid application value or type label.</div></li><li id="k-NumberError"><code><strong class="tok-constructor">NumberError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericError" title="text/json/value.NumericError">NumericError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><div class="doc-child-prose">Structured numeric conversion metadata retained through JSON error adapters.</div></li><li id="k-SemanticError"><code><strong class="tok-constructor">SemanticError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><div class="doc-child-prose">A stopped semantic conversion with exact source context and its original structured cause.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-JsonLexeme">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">JsonLexeme</strong></code><span class="doc-sig-links"><a href="#t-JsonLexeme" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L941" title="View source at line 941">Source</a></span></div>
<div class="doc-body">

One lexical token's original byte interval.

</div>
</article>

<article class="doc-entry" id="t-Kind">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Kind</strong></code><span class="doc-sig-links"><a href="#t-Kind" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L617" title="View source at line 617">Source</a></span></div>
<div class="doc-body">

Public value categories, including an explicit invalid internal representation category.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-NullKind"><code><strong class="tok-constructor">NullKind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Kind" title="text/json/value.Kind">Kind</a></code><div class="doc-child-prose">The null literal.</div></li><li id="k-BooleanKind"><code><strong class="tok-constructor">BooleanKind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Kind" title="text/json/value.Kind">Kind</a></code><div class="doc-child-prose">Either boolean literal.</div></li><li id="k-NumberKind"><code><strong class="tok-constructor">NumberKind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Kind" title="text/json/value.Kind">Kind</a></code><div class="doc-child-prose">A grammar-valid exact number.</div></li><li id="k-StringKind"><code><strong class="tok-constructor">StringKind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Kind" title="text/json/value.Kind">Kind</a></code><div class="doc-child-prose">A quoted JSON string.</div></li><li id="k-ArrayKind"><code><strong class="tok-constructor">ArrayKind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Kind" title="text/json/value.Kind">Kind</a></code><div class="doc-child-prose">A JSON array.</div></li><li id="k-ObjectKind"><code><strong class="tok-constructor">ObjectKind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Kind" title="text/json/value.Kind">Kind</a></code><div class="doc-child-prose">A JSON object, with original member ordering and duplicates.</div></li><li id="k-InvalidKind"><code><strong class="tok-constructor">InvalidKind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Kind" title="text/json/value.Kind">Kind</a></code><div class="doc-child-prose">A non-value tape marker, never produced by successful public value construction.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-LexState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">LexState</strong></code><span class="doc-sig-links"><a href="#t-LexState" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L996" title="View source at line 996">Source</a></span></div>
<div class="doc-body">

An immutable resumable lexer state; source bytes remain owned by its caller.

</div>
</article>

<article class="doc-entry" id="t-LexStep">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">LexStep</strong></code><span class="doc-sig-links"><a href="#t-LexStep" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L1019" title="View source at line 1019">Source</a></span></div>
<div class="doc-body">

Incremental lexical progress distinguishes a complete token, clean EOF and a required continuation.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-LexEnd"><code><strong class="tok-constructor">LexEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexStep" title="text/json/value.LexStep">LexStep</a></code><div class="doc-child-prose">Clean final input with no unfinished token, at the returned buffer cursor.</div></li><li id="k-LexNeedInput"><code><strong class="tok-constructor">LexNeedInput</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexState" title="text/json/value.LexState">LexState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexStep" title="text/json/value.LexStep">LexStep</a></code><div class="doc-child-prose">Resume the retained grammar state after supplying more owned source bytes.</div></li><li id="k-LexToken"><code><strong class="tok-constructor">LexToken</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-JsonLexeme" title="text/json/value.JsonLexeme">JsonLexeme</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexStep" title="text/json/value.LexStep">LexStep</a></code><div class="doc-child-prose">A complete lexical token and the first unconsumed buffer position.</div></li><li id="k-LexFailure"><code><strong class="tok-constructor">LexFailure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexStep" title="text/json/value.LexStep">LexStep</a></code><div class="doc-child-prose">A syntax/configuration failure and its consumed buffer cursor.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-LexTag">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">LexTag</strong></code><span class="doc-sig-links"><a href="#t-LexTag" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L916" title="View source at line 916">Source</a></span></div>
<div class="doc-body">

Lexical categories shared by immutable documents and incremental stream readers.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-JsonLexNull"><code><strong class="tok-constructor">JsonLexNull</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexTag" title="text/json/value.LexTag">LexTag</a></code><div class="doc-child-prose">Null literal.</div></li><li id="k-JsonLexTrue"><code><strong class="tok-constructor">JsonLexTrue</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexTag" title="text/json/value.LexTag">LexTag</a></code><div class="doc-child-prose">True literal.</div></li><li id="k-JsonLexFalse"><code><strong class="tok-constructor">JsonLexFalse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexTag" title="text/json/value.LexTag">LexTag</a></code><div class="doc-child-prose">False literal.</div></li><li id="k-JsonLexNumber"><code><strong class="tok-constructor">JsonLexNumber</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexTag" title="text/json/value.LexTag">LexTag</a></code><div class="doc-child-prose">Exact numeric token.</div></li><li id="k-JsonLexString"><code><strong class="tok-constructor">JsonLexString</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexTag" title="text/json/value.LexTag">LexTag</a></code><div class="doc-child-prose">Quoted string token, including a possible object member name.</div></li><li id="k-JsonLexArrayStart"><code><strong class="tok-constructor">JsonLexArrayStart</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexTag" title="text/json/value.LexTag">LexTag</a></code><div class="doc-child-prose">Opening array delimiter.</div></li><li id="k-JsonLexArrayEnd"><code><strong class="tok-constructor">JsonLexArrayEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexTag" title="text/json/value.LexTag">LexTag</a></code><div class="doc-child-prose">Closing array delimiter.</div></li><li id="k-JsonLexObjectStart"><code><strong class="tok-constructor">JsonLexObjectStart</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexTag" title="text/json/value.LexTag">LexTag</a></code><div class="doc-child-prose">Opening object delimiter.</div></li><li id="k-JsonLexObjectEnd"><code><strong class="tok-constructor">JsonLexObjectEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexTag" title="text/json/value.LexTag">LexTag</a></code><div class="doc-child-prose">Closing object delimiter.</div></li><li id="k-JsonLexColon"><code><strong class="tok-constructor">JsonLexColon</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexTag" title="text/json/value.LexTag">LexTag</a></code><div class="doc-child-prose">Object member separator.</div></li><li id="k-JsonLexComma"><code><strong class="tok-constructor">JsonLexComma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexTag" title="text/json/value.LexTag">LexTag</a></code><div class="doc-child-prose">Array element or object member separator.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Member">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Member</strong></code><span class="doc-sig-links"><a href="#t-Member" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L747" title="View source at line 747">Source</a></span></div>
<div class="doc-body">

An object member retains its decoded name and source-backed value view.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Member"><code><strong class="tok-constructor">Member</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Member" title="text/json/value.Member">Member</a></code><div class="doc-child-prose">Private member name/value pair.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Number">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Number</strong></code><span class="doc-sig-links"><a href="#t-Number" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L555" title="View source at line 555">Source</a></span></div>
<div class="doc-body">

An exact number spelling with checked, raw-scalar and owned-byte construction.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Number"><code><strong class="tok-constructor">Number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a></code><div class="doc-child-prose">Private immutable ASCII spelling, including sign/fraction/exponent or the absent empty default.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-NumericError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">NumericError</strong></code><span class="doc-sig-links"><a href="#t-NumericError" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L93" title="View source at line 93">Source</a></span></div>
<div class="doc-body">

Immutable original function, input bytes and numeric refusal reason.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-NumericError"><code><strong class="tok-constructor">NumericError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericErrorKind" title="text/json/value.NumericErrorKind">NumericErrorKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericError" title="text/json/value.NumericError">NumericError</a></code><div class="doc-child-prose">Private function label, owned exact spelling and syntax/range reason.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-NumericErrorKind">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">NumericErrorKind</strong></code><span class="doc-sig-links"><a href="#t-NumericErrorKind" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L86" title="View source at line 86">Source</a></span></div>
<div class="doc-body">

The independent syntax or representability reason for a numeric conversion refusal.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-NumericSyntax"><code><strong class="tok-constructor">NumericSyntax</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericErrorKind" title="text/json/value.NumericErrorKind">NumericErrorKind</a></code><div class="doc-child-prose">The original bytes are outside the requested numeric grammar.</div></li><li id="k-NumericRange"><code><strong class="tok-constructor">NumericRange</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericErrorKind" title="text/json/value.NumericErrorKind">NumericErrorKind</a></code><div class="doc-child-prose">A valid numeric prefix or value exceeds the representable magnitude.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-NumericResult">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">NumericResult</strong> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#t-NumericResult" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L98" title="View source at line 98">Source</a></span></div>
<div class="doc-body">

A numeric value and its optional refusal, preserving saturated and infinite outcomes.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-NumericResult"><code><strong class="tok-constructor">NumericResult</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericError" title="text/json/value.NumericError">NumericError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericResult" title="text/json/value.NumericResult">NumericResult</a> <span class="tok-variable">a</span></code><div class="doc-child-prose">Private completed numeric value and original conversion error.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ObjectCursor">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ObjectCursor</strong></code><span class="doc-sig-links"><a href="#t-ObjectCursor" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2105" title="View source at line 2105">Source</a></span></div>
<div class="doc-body">

A forward cursor retains its source, refusal and exclusive end index.
Stepping skips a complete subtree without touching any nested keys.

</div>
</article>

<article class="doc-entry" id="t-RawMessage">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RawMessage</strong></code><span class="doc-sig-links"><a href="#t-RawMessage" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L594" title="View source at line 594">Source</a></span></div>
<div class="doc-body">

An immutable raw JSON message; null and a non-null empty buffer are distinct.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-RawMessage"><code><strong class="tok-constructor">RawMessage</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-RawMessage" title="text/json/value.RawMessage">RawMessage</a></code><div class="doc-child-prose">Private optional owned raw bytes, deliberately not required to be syntactically valid.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ScanResult">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ScanResult</strong></code><span class="doc-sig-links"><a href="#t-ScanResult" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L694" title="View source at line 694">Source</a></span></div>
<div class="doc-body">

An explicit partial scan retains a source-backed root and its optional first grammar refusal.

</div>
</article>

<article class="doc-entry" id="t-SemanticInfo">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SemanticInfo</strong></code><span class="doc-sig-links"><a href="#t-SemanticInfo" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L158" title="View source at line 158">Source</a></span></div>
<div class="doc-body">

Owned operation context for a conversion that stops at the first semantic failure.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SemanticInfo"><code><strong class="tok-constructor">SemanticInfo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a></code><div class="doc-child-prose">Private action, original byte offset, JSON pointer, exact token bytes, optional application type, lexical kind, reported bytes and optional conventional field path.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SyntacticInfo">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SyntacticInfo</strong></code><span class="doc-sig-links"><a href="#t-SyntacticInfo" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L108" title="View source at line 108">Source</a></span></div>
<div class="doc-body">

Exact zero-based syntax checkpoint and escaped pointer retained independently from diagnostic prose.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SyntacticInfo"><code><strong class="tok-constructor">SyntacticInfo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-constructor">TokenCheckpoint</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SyntacticInfo" title="text/json/value.SyntacticInfo">SyntacticInfo</a></code><div class="doc-child-prose">Private checkpoint and immutable pointer to the grammar location that refused input.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-TypeInfo">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TypeInfo</strong></code><span class="doc-sig-links"><a href="#t-TypeInfo" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L125" title="View source at line 125">Source</a></span></div>
<div class="doc-body">

Immutable optional application identity, actual value, source position and record context for a type refusal.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-TypeInfo"><code><strong class="tok-constructor">TypeInfo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-TypeInfo" title="text/json/value.TypeInfo">TypeInfo</a></code><div class="doc-child-prose">Private optional type, value description, byte offset, record name and field path.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Value">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Value</strong></code><span class="doc-sig-links"><a href="#t-Value" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L689" title="View source at line 689">Source</a></span></div>
<div class="doc-body">

An immutable value view retaining its document and selected node without copying the input.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Value"><code><strong class="tok-constructor">Value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Document" title="text/json/value.Document">Document</a> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">JsonNode</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a></code><div class="doc-child-prose">Private document owner, selected node and original optional scan refusal.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-WriteInfo">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">WriteInfo</strong></code><span class="doc-sig-links"><a href="#t-WriteInfo" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L243" title="View source at line 243">Source</a></span></div>
<div class="doc-body">

Owned bytes already emitted and the logical compact prefix before a failing next value.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-WriteInfo"><code><strong class="tok-constructor">WriteInfo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-WriteInfo" title="text/json/value.WriteInfo">WriteInfo</a></code><div class="doc-child-prose">Private immutable snapshots of written output and logical next-value context.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-append-compact">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-compact</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-compact" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2571" title="View source at line 2571">Source</a></span></div>
<div class="doc-body">

Append compact validated JSON while retaining numeric spellings and original string escape bytes.

</div>
</article>

<article class="doc-entry" id="v-append-html-escape">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-html-escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-html-escape" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2421" title="View source at line 2421">Source</a></span></div>
<div class="doc-body">

Append escaped source bytes to an independent copy of an existing destination prefix.

</div>
</article>

<article class="doc-entry" id="v-append-indent">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-indent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-indent" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2579" title="View source at line 2579">Source</a></span></div>
<div class="doc-body">

Append indented JSON, dropping leading whitespace and preserving original trailing whitespace.

</div>
</article>

<article class="doc-entry" id="v-append-indent-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-indent-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-indent-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2587" title="View source at line 2587">Source</a></span></div>
<div class="doc-body">

Append indented JSON with arbitrary byte prefixes, preserving malformed bytes and embedded NUL.

</div>
</article>

<article class="doc-entry" id="v-array-fold">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">array-fold</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-array-fold" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2080" title="View source at line 2080">Source</a></span></div>
<div class="doc-body">

Traverse only direct children. Nested arrays and objects are single
views, with the next sibling already recorded on the tape.

</div>
</article>

<article class="doc-entry" id="v-array-get">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">array-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a></code><span class="doc-sig-links"><a href="#v-array-get" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2068" title="View source at line 2068">Source</a></span></div>
<div class="doc-body">

Read one direct array element by zero-based index, retaining its original document owner.

</div>
</article>

<article class="doc-entry" id="v-array-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">array-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-array-length" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2052" title="View source at line 2052">Source</a></span></div>
<div class="doc-body">

Read the element count without traversing nested values or copying the source.

</div>
</article>

<article class="doc-entry" id="v-array-values">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">array-values</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a>)</code><span class="doc-sig-links"><a href="#v-array-values" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2098" title="View source at line 2098">Source</a></span></div>
<div class="doc-body">

Materialize views only for callers requesting a list.

</div>
</article>

<article class="doc-entry" id="v-bool">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-bool" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L814" title="View source at line 814">Source</a></span></div>
<div class="doc-body">

Read a boolean literal without treating other categories as false.

</div>
</article>

<article class="doc-entry" id="v-compact">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compact</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-compact" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2575" title="View source at line 2575">Source</a></span></div>
<div class="doc-body">

Remove insignificant whitespace from one complete validated JSON value.

</div>
</article>

<article class="doc-entry" id="v-complete">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">complete</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-complete" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L707" title="View source at line 707">Source</a></span></div>
<div class="doc-body">

Whether one selected value was completely recognized before its containing scan stopped.

</div>
</article>

<article class="doc-entry" id="v-container-refusal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">container-refusal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><span class="doc-sig-links"><a href="#v-container-refusal" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L739" title="View source at line 739">Source</a></span></div>
<div class="doc-body">

Recover the refusal after traversing the selected incomplete container without reinterpreting skipped child values.

</div>
</article>

<article class="doc-entry" id="v-document">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">document</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Document" title="text/json/value.Document">Document</a></code><span class="doc-sig-links"><a href="#v-document" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L1491" title="View source at line 1491">Source</a></span></div>
<div class="doc-body">

Validate and snap-range one complete JSON document, preserving all original source spellings.

</div>
</article>

<article class="doc-entry" id="v-document-input">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">document-input</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Document" title="text/json/value.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-document-input" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L764" title="View source at line 764">Source</a></span></div>
<div class="doc-body">

Copy the complete original document bytes before exposing mutable storage.

</div>
</article>

<article class="doc-entry" id="v-document-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">document-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Document" title="text/json/value.Document">Document</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a></code><span class="doc-sig-links"><a href="#v-document-value" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L760" title="View source at line 760">Source</a></span></div>
<div class="doc-body">

Obtain the validated root view without copying document storage.

</div>
</article>

<article class="doc-entry" id="v-empty-number">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">empty-number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a></code><span class="doc-sig-links"><a href="#v-empty-number" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L1761" title="View source at line 1761">Source</a></span></div>
<div class="doc-body">

An explicitly absent number spelling; typed marshaling represents this default as zero.
Checked integer and float conversions reject the empty spelling.

</div>
</article>

<article class="doc-entry" id="v-error-cause">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-cause</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><span class="doc-sig-links"><a href="#v-error-cause" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L398" title="View source at line 398">Source</a></span></div>
<div class="doc-body">

Inspect a wrapped custom conversion or path diagnostic without flattening it.

</div>
</article>

<article class="doc-entry" id="v-error-invalid-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-invalid-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-error-invalid-value" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L473" title="View source at line 473">Source</a></span></div>
<div class="doc-body">

Whether a value failure lacks a valid application value, after custom/path context is removed.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L304" title="View source at line 304">Source</a></span></div>
<div class="doc-body">

Render a diagnostic using JSON and application type names.

</div>
</article>

<article class="doc-entry" id="v-error-numeric">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-numeric</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericError" title="text/json/value.NumericError">NumericError</a></code><span class="doc-sig-links"><a href="#v-error-numeric" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L487" title="View source at line 487">Source</a></span></div>
<div class="doc-body">

Recover numeric metadata through custom, path and typed-cause wrappers.

</div>
</article>

<article class="doc-entry" id="v-error-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-error-offset" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L326" title="View source at line 326">Source</a></span></div>
<div class="doc-body">

Original byte offset when one exists, otherwise zero.

</div>
</article>

<article class="doc-entry" id="v-error-path">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-path" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L348" title="View source at line 348">Source</a></span></div>
<div class="doc-body">

Application member/index path carried by a diagnostic.

</div>
</article>

<article class="doc-entry" id="v-error-preserved-context">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-preserved-context</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><span class="doc-sig-links"><a href="#v-error-preserved-context" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L424" title="View source at line 424">Source</a></span></div>
<div class="doc-body">

Recover an origin-protected cause at the public encoding boundary without altering its error family.

</div>
</article>

<article class="doc-entry" id="v-error-returned">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-returned</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><span class="doc-sig-links"><a href="#v-error-returned" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L428" title="View source at line 428">Source</a></span></div>
<div class="doc-body">

Recover an original method-returned error through containing conversion wrappers.

</div>
</article>

<article class="doc-entry" id="v-error-semantic">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-semantic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a></code><span class="doc-sig-links"><a href="#v-error-semantic" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L502" title="View source at line 502">Source</a></span></div>
<div class="doc-body">

Recover semantic source context through containing custom, path and typed-cause adapters.

</div>
</article>

<article class="doc-entry" id="v-error-syntactic">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-syntactic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SyntacticInfo" title="text/json/value.SyntacticInfo">SyntacticInfo</a></code><span class="doc-sig-links"><a href="#v-error-syntactic" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L455" title="View source at line 455">Source</a></span></div>
<div class="doc-body">

Recover precise grammar context through transparent ownership and conversion adapters.

</div>
</article>

<article class="doc-entry" id="v-error-type-info">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-type-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-TypeInfo" title="text/json/value.TypeInfo">TypeInfo</a></code><span class="doc-sig-links"><a href="#v-error-type-info" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L442" title="View source at line 442">Source</a></span></div>
<div class="doc-body">

Recover exact type metadata through ordinary path and conversion context without flattening its cause.

</div>
</article>

<article class="doc-entry" id="v-error-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-value" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L381" title="View source at line 381">Source</a></span></div>
<div class="doc-body">

Actual value description associated with a conversion failure.

</div>
</article>

<article class="doc-entry" id="v-error-write-info">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-write-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-WriteInfo" title="text/json/value.WriteInfo">WriteInfo</a></code><span class="doc-sig-links"><a href="#v-error-write-info" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L412" title="View source at line 412">Source</a></span></div>
<div class="doc-body">

Inspect output context attached by an encoding boundary without treating a returned callback cause as emitted output.

</div>
</article>

<article class="doc-entry" id="v-error-written-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-written-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-error-written-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L416" title="View source at line 416">Source</a></span></div>
<div class="doc-body">

Export independently owned partial output when an encoding boundary retained it.

</div>
</article>

<article class="doc-entry" id="v-html-escape">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">html-escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-html-escape" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2427" title="View source at line 2427">Source</a></span></div>
<div class="doc-body">

Escape HTML-sensitive bytes and line separators without validating the source as JSON.

</div>
</article>

<article class="doc-entry" id="v-indent">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">indent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-indent" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2583" title="View source at line 2583">Source</a></span></div>
<div class="doc-body">

Indent one complete JSON value with arbitrary per-line prefix and indentation strings.

</div>
</article>

<article class="doc-entry" id="v-indent-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">indent-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-indent-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2591" title="View source at line 2591">Source</a></span></div>
<div class="doc-body">

Indent one complete value with byte-exact line-prefix and indentation fragments.

</div>
</article>

<article class="doc-entry" id="v-indent-prefix">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">indent-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-indent-prefix" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2552" title="View source at line 2552">Source</a></span></div>
<div class="doc-body">

Format a lexically complete JSON prefix without requiring its containers or pending members to be complete.
Every token must be complete. This operation retains only token spelling
and indentation; it does not accept a prefix as a complete JSON value.

</div>
</article>

<article class="doc-entry" id="v-json-error-record">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">json-error-record</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-json-error-record" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L469" title="View source at line 469">Source</a></span></div>
<div class="doc-body">

Inspect the root record name independently from the escaped field path.

</div>
</article>

<article class="doc-entry" id="v-json-error-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">json-error-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-json-error-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L364" title="View source at line 364">Source</a></span></div>
<div class="doc-body">

Application type label associated with a conversion failure.

</div>
</article>

<article class="doc-entry" id="v-lex-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lex-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexState" title="text/json/value.LexState">LexState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexStep" title="text/json/value.LexStep">LexStep</a></code><span class="doc-sig-links"><a href="#v-lex-read" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L1145" title="View source at line 1145">Source</a></span></div>
<div class="doc-body">

Scan at most one token from a checked owned buffer interval, resuming a partial prior token.
Base is the absolute position of buffer byte zero; returned cursors are local to this buffer.

</div>
</article>

<article class="doc-entry" id="v-lex-read-positioned">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lex-read-positioned</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexState" title="text/json/value.LexState">LexState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexStep" title="text/json/value.LexStep">LexStep</a></code><span class="doc-sig-links"><a href="#v-lex-read-positioned" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L1151" title="View source at line 1151">Source</a></span></div>
<div class="doc-body">

Retain an exact lexical refusal checkpoint without changing successful token or continuation ownership.

</div>
</article>

<article class="doc-entry" id="v-lex-start">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lex-start</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexState" title="text/json/value.LexState">LexState</a></code><span class="doc-sig-links"><a href="#v-lex-start" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L1015" title="View source at line 1015">Source</a></span></div>
<div class="doc-body">

Begin scanning one token without assuming any source chunk is already available.

</div>
</article>

<article class="doc-entry" id="v-lexeme-end">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lexeme-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-JsonLexeme" title="text/json/value.JsonLexeme">JsonLexeme</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-lexeme-end" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L950" title="View source at line 950">Source</a></span></div>
<div class="doc-body">

Observe a lexical token's original exclusive end.

</div>
</article>

<article class="doc-entry" id="v-lexeme-int64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lexeme-int64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-JsonLexeme" title="text/json/value.JsonLexeme">JsonLexeme</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-lexeme-int64" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L965" title="View source at line 965">Source</a></span></div>
<div class="doc-body">

Convert one lexed number, preserving range and syntax failures.

</div>
</article>

<article class="doc-entry" id="v-lexeme-start">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lexeme-start</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-JsonLexeme" title="text/json/value.JsonLexeme">JsonLexeme</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-lexeme-start" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L946" title="View source at line 946">Source</a></span></div>
<div class="doc-body">

Observe a lexical token's original start.

</div>
</article>

<article class="doc-entry" id="v-lexeme-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lexeme-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-JsonLexeme" title="text/json/value.JsonLexeme">JsonLexeme</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-lexeme-string" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L959" title="View source at line 959">Source</a></span></div>
<div class="doc-body">

Decode one string token in its original, zero-based buffer, without
constructing a document or walking the surrounding record.

</div>
</article>

<article class="doc-entry" id="v-lexeme-tag">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lexeme-tag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-JsonLexeme" title="text/json/value.JsonLexeme">JsonLexeme</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-LexTag" title="text/json/value.LexTag">LexTag</a></code><span class="doc-sig-links"><a href="#v-lexeme-tag" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L954" title="View source at line 954">Source</a></span></div>
<div class="doc-body">

Observe a lexical category without decoding its source bytes.

</div>
</article>

<article class="doc-entry" id="v-member-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">member-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Member" title="text/json/value.Member">Member</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a></code><span class="doc-sig-links"><a href="#v-member-key" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2609" title="View source at line 2609">Source</a></span></div>
<div class="doc-body">

Retain the exact original quoted member-name token as an immutable source-backed string view.

</div>
</article>

<article class="doc-entry" id="v-member-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">member-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Member" title="text/json/value.Member">Member</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-member-name" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L752" title="View source at line 752">Source</a></span></div>
<div class="doc-body">

Observe a decoded object member name.

</div>
</article>

<article class="doc-entry" id="v-member-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">member-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Member" title="text/json/value.Member">Member</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a></code><span class="doc-sig-links"><a href="#v-member-value" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L756" title="View source at line 756">Source</a></span></div>
<div class="doc-body">

Observe the member value while retaining its source document.

</div>
</article>

<article class="doc-entry" id="v-next-member">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">next-member</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-ObjectCursor" title="text/json/value.ObjectCursor">ObjectCursor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Member" title="text/json/value.Member">Member</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-ObjectCursor" title="text/json/value.ObjectCursor">ObjectCursor</a>)</code><span class="doc-sig-links"><a href="#v-next-member" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2118" title="View source at line 2118">Source</a></span></div>
<div class="doc-body">

Decode just the next key, leaving the associated value in the document.

</div>
</article>

<article class="doc-entry" id="v-number">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a></code><span class="doc-sig-links"><a href="#v-number" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L1773" title="View source at line 1773">Source</a></span></div>
<div class="doc-body">

Validate a complete number spelling without accepting surrounding whitespace or another value.

</div>
</article>

<article class="doc-entry" id="v-number-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">number-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-number-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L576" title="View source at line 576">Source</a></span></div>
<div class="doc-body">

Export a fresh exact spelling independently of scalar text projection.

</div>
</article>

<article class="doc-entry" id="v-number-check">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">number-check</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a></code><span class="doc-sig-links"><a href="#v-number-check" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L1998" title="View source at line 1998">Source</a></span></div>
<div class="doc-body">

Validate the exact spelling of a raw number without accepting repaired or surrounding text.

</div>
</article>

<article class="doc-entry" id="v-number-float32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">number-float32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a></code><span class="doc-sig-links"><a href="#v-number-float32" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2013" title="View source at line 2013">Source</a></span></div>
<div class="doc-body">

Round an exact number directly to finite binary32, rejecting empty spellings and overflow.

</div>
</article>

<article class="doc-entry" id="v-number-float64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">number-float64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code><span class="doc-sig-links"><a href="#v-number-float64" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2005" title="View source at line 2005">Source</a></span></div>
<div class="doc-body">

Convert an exact number to a finite binary float, naming overflow instead of returning infinity.

</div>
</article>

<article class="doc-entry" id="v-number-float64-result">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">number-float64-result</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericResult" title="text/json/value.NumericResult">NumericResult</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code><span class="doc-sig-links"><a href="#v-number-float64-result" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L1980" title="View source at line 1980">Source</a></span></div>
<div class="doc-body">

Convert arbitrary decimal, hexadecimal, separator and special spellings with exact original outcomes.

</div>
</article>

<article class="doc-entry" id="v-number-from-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">number-from-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a></code><span class="doc-sig-links"><a href="#v-number-from-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L572" title="View source at line 572">Source</a></span></div>
<div class="doc-body">

Snapshot an arbitrary byte spelling, preserving malformed UTF-8 for conversion diagnostics.

</div>
</article>

<article class="doc-entry" id="v-number-from-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">number-from-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a></code><span class="doc-sig-links"><a href="#v-number-from-text" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L568" title="View source at line 568">Source</a></span></div>
<div class="doc-body">

Preserve an arbitrary scalar spelling without treating its construction as numeric validation.

</div>
</article>

<article class="doc-entry" id="v-number-int64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">number-int64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-number-int64" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2021" title="View source at line 2021">Source</a></span></div>
<div class="doc-body">

Convert an integer-only exact spelling to a signed machine integer with explicit range checks.

</div>
</article>

<article class="doc-entry" id="v-number-int64-result">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">number-int64-result</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericResult" title="text/json/value.NumericResult">NumericResult</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-number-int64-result" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L1806" title="View source at line 1806">Source</a></span></div>
<div class="doc-body">

Convert arbitrary signed decimal spellings, returning saturated range outcomes and original metadata.

</div>
</article>

<article class="doc-entry" id="v-number-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">number-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-number-text" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L564" title="View source at line 564">Source</a></span></div>
<div class="doc-body">

Project the original spelling to scalar text; the byte view retains malformed UTF-8 exactly.

</div>
</article>

<article class="doc-entry" id="v-numeric-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">numeric-error</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericResult" title="text/json/value.NumericResult">NumericResult</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericError" title="text/json/value.NumericError">NumericError</a></code><span class="doc-sig-links"><a href="#v-numeric-error" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L547" title="View source at line 547">Source</a></span></div>
<div class="doc-body">

Inspect an optional original numeric refusal without discarding its completed value.

</div>
</article>

<article class="doc-entry" id="v-numeric-error-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">numeric-error-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericError" title="text/json/value.NumericError">NumericError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-numeric-error-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L520" title="View source at line 520">Source</a></span></div>
<div class="doc-body">

Export an independent copy of the original input, including malformed UTF-8.

</div>
</article>

<article class="doc-entry" id="v-numeric-error-function">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">numeric-error-function</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericError" title="text/json/value.NumericError">NumericError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-numeric-error-function" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L516" title="View source at line 516">Source</a></span></div>
<div class="doc-body">

Inspect the original operation label associated with a numeric refusal.

</div>
</article>

<article class="doc-entry" id="v-numeric-error-info">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">numeric-error-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericErrorKind" title="text/json/value.NumericErrorKind">NumericErrorKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericError" title="text/json/value.NumericError">NumericError</a></code><span class="doc-sig-links"><a href="#v-numeric-error-info" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L1786" title="View source at line 1786">Source</a></span></div>
<div class="doc-body">

Snapshot explicit operation, original bytes and refusal reason for an application error adapter.

</div>
</article>

<article class="doc-entry" id="v-numeric-error-input">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">numeric-error-input</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericError" title="text/json/value.NumericError">NumericError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-numeric-error-input" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L524" title="View source at line 524">Source</a></span></div>
<div class="doc-body">

Project the original input to scalar text, replacing malformed UTF-8 while its byte view stays exact.

</div>
</article>

<article class="doc-entry" id="v-numeric-error-kind">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">numeric-error-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericError" title="text/json/value.NumericError">NumericError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericErrorKind" title="text/json/value.NumericErrorKind">NumericErrorKind</a></code><span class="doc-sig-links"><a href="#v-numeric-error-kind" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L528" title="View source at line 528">Source</a></span></div>
<div class="doc-body">

Inspect the exact syntax or range classification independently of its message.

</div>
</article>

<article class="doc-entry" id="v-numeric-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">numeric-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericError" title="text/json/value.NumericError">NumericError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-numeric-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L536" title="View source at line 536">Source</a></span></div>
<div class="doc-body">

Render numeric metadata using the original operation and a scalar-safe quoted input.

</div>
</article>

<article class="doc-entry" id="v-numeric-is-range">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">numeric-is-range</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericError" title="text/json/value.NumericError">NumericError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-numeric-is-range" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L532" title="View source at line 532">Source</a></span></div>
<div class="doc-body">

Whether a numeric refusal reports representability rather than syntax.

</div>
</article>

<article class="doc-entry" id="v-numeric-result">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">numeric-result</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericResult" title="text/json/value.NumericResult">NumericResult</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericError" title="text/json/value.NumericError">NumericError</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-numeric-result" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L551" title="View source at line 551">Source</a></span></div>
<div class="doc-body">

Select an ordinary success or refusal when the caller does not need a partial numeric value.

</div>
</article>

<article class="doc-entry" id="v-numeric-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">numeric-value</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-NumericResult" title="text/json/value.NumericResult">NumericResult</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-numeric-value" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L543" title="View source at line 543">Source</a></span></div>
<div class="doc-body">

Inspect the completed value even when conversion also reports an error.

</div>
</article>

<article class="doc-entry" id="v-object-cursor">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">object-cursor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-ObjectCursor" title="text/json/value.ObjectCursor">ObjectCursor</a></code><span class="doc-sig-links"><a href="#v-object-cursor" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2110" title="View source at line 2110">Source</a></span></div>
<div class="doc-body">

Start a single-pass projection over a complete or partial object.

</div>
</article>

<article class="doc-entry" id="v-object-fold">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">object-fold</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Member" title="text/json/value.Member">Member</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-object-fold" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2133" title="View source at line 2133">Source</a></span></div>
<div class="doc-body">

Combine several projections in one pass by carrying them in the accumulator.

</div>
</article>

<article class="doc-entry" id="v-object-lookup">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">object-lookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a></code><span class="doc-sig-links"><a href="#v-object-lookup" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2181" title="View source at line 2181">Source</a></span></div>
<div class="doc-body">

Later exact matches replace earlier ones, including escaped equivalent names.

</div>
</article>

<article class="doc-entry" id="v-object-members">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">object-members</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Member" title="text/json/value.Member">Member</a>)</code><span class="doc-sig-links"><a href="#v-object-members" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2146" title="View source at line 2146">Source</a></span></div>
<div class="doc-body">

Read object members in original order, preserving repeated decoded names.

</div>
</article>

<article class="doc-entry" id="v-prefix-next-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prefix-next-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-prefix-next-offset" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2567" title="View source at line 2567">Source</a></span></div>
<div class="doc-body">

Count the logical byte position of a next value after a lexically complete prefix.
The caller includes any upcoming colon or comma in the prefix. Pretty
mode additionally counts colon spacing and pending container indentation.
This is a diagnostic operation, not complete-document validation.

</div>
</article>

<article class="doc-entry" id="v-preserve-error-context">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">preserve-error-context</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><span class="doc-sig-links"><a href="#v-preserve-error-context" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L420" title="View source at line 420">Source</a></span></div>
<div class="doc-body">

Retain application-owned context across automatic encoding container decoration.

</div>
</article>

<article class="doc-entry" id="v-quote">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">quote</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-quote" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2381" title="View source at line 2381">Source</a></span></div>
<div class="doc-body">

Encode an immutable scalar string with explicit HTML escaping policy.

</div>
</article>

<article class="doc-entry" id="v-quote-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">quote-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-quote-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2374" title="View source at line 2374">Source</a></span></div>
<div class="doc-body">

Encode arbitrary byte-string contents as valid quoted JSON, replacing each malformed UTF-8 byte.

</div>
</article>

<article class="doc-entry" id="v-raw-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-RawMessage" title="text/json/value.RawMessage">RawMessage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-raw-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L607" title="View source at line 607">Source</a></span></div>
<div class="doc-body">

Obtain an independent copy of raw storage, preserving the distinction between null and empty.

</div>
</article>

<article class="doc-entry" id="v-raw-from-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-from-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-RawMessage" title="text/json/value.RawMessage">RawMessage</a></code><span class="doc-sig-links"><a href="#v-raw-from-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L603" title="View source at line 603">Source</a></span></div>
<div class="doc-body">

Snapshot an arbitrary raw message without changing whitespace or validating its syntax.

</div>
</article>

<article class="doc-entry" id="v-raw-null">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-null</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-RawMessage" title="text/json/value.RawMessage">RawMessage</a></code><span class="doc-sig-links"><a href="#v-raw-null" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L599" title="View source at line 599">Source</a></span></div>
<div class="doc-body">

The absent raw message, which encodes as the JSON null literal.

</div>
</article>

<article class="doc-entry" id="v-raw-replace">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-replace</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-RawMessage" title="text/json/value.RawMessage">RawMessage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-RawMessage" title="text/json/value.RawMessage">RawMessage</a></code><span class="doc-sig-links"><a href="#v-raw-replace" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L613" title="View source at line 613">Source</a></span></div>
<div class="doc-body">

Replace a raw message with a fresh snap-range while retained earlier messages stay independent.

</div>
</article>

<article class="doc-entry" id="v-refusal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">refusal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><span class="doc-sig-links"><a href="#v-refusal" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L722" title="View source at line 722">Source</a></span></div>
<div class="doc-body">

Recover a scan refusal only for an incomplete value, preserving completed sibling independence.

</div>
</article>

<article class="doc-entry" id="v-scan-document">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-document</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-ScanResult" title="text/json/value.ScanResult">ScanResult</a></code><span class="doc-sig-links"><a href="#v-scan-document" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L1501" title="View source at line 1501">Source</a></span></div>
<div class="doc-body">

Scan once while retaining explicit partial value state and the first original grammar refusal.

</div>
</article>

<article class="doc-entry" id="v-scan-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-ScanResult" title="text/json/value.ScanResult">ScanResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><span class="doc-sig-links"><a href="#v-scan-error" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L703" title="View source at line 703">Source</a></span></div>
<div class="doc-body">

Inspect the first grammar refusal independently from completed child views.

</div>
</article>

<article class="doc-entry" id="v-scan-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-ScanResult" title="text/json/value.ScanResult">ScanResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a></code><span class="doc-sig-links"><a href="#v-scan-value" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L699" title="View source at line 699">Source</a></span></div>
<div class="doc-body">

Inspect a scan's retained root without implying that its source was a complete document.

</div>
</article>

<article class="doc-entry" id="v-semantic-action">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">semantic-action</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-semantic-action" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L207" title="View source at line 207">Source</a></span></div>
<div class="doc-body">

Inspect the conversion operation, such as marshal or unmarshal.

</div>
</article>

<article class="doc-entry" id="v-semantic-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">semantic-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-semantic-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L219" title="View source at line 219">Source</a></span></div>
<div class="doc-body">

Export an independent copy of the original complete source token.

</div>
</article>

<article class="doc-entry" id="v-semantic-field-path">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">semantic-field-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-semantic-field-path" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L235" title="View source at line 235">Source</a></span></div>
<div class="doc-body">

Inspect conventional field context only when supplied independently from the precise semantic pointer.

</div>
</article>

<article class="doc-entry" id="v-semantic-info">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">semantic-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a></code><span class="doc-sig-links"><a href="#v-semantic-info" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L163" title="View source at line 163">Source</a></span></div>
<div class="doc-body">

Snapshot exact source bytes while constructing explicit semantic conversion metadata.

</div>
</article>

<article class="doc-entry" id="v-semantic-info-with-optional-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">semantic-info-with-optional-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a></code><span class="doc-sig-links"><a href="#v-semantic-info-with-optional-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L183" title="View source at line 183">Source</a></span></div>
<div class="doc-body">

Snapshot exact semantic bytes while preserving absence of an application type independently of an empty label.

</div>
</article>

<article class="doc-entry" id="v-semantic-info-with-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">semantic-info-with-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a></code><span class="doc-sig-links"><a href="#v-semantic-info-with-value" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L179" title="View source at line 179">Source</a></span></div>
<div class="doc-body">

Snapshot source context and independently reported value bytes, retaining an explicit lexical kind byte.
Kind bytes use the opening delimiter, n/t/f for null and booleans, digit
zero for a number, and zero when the conversion does not identify a kind.

</div>
</article>

<article class="doc-entry" id="v-semantic-kind">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">semantic-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Kind" title="text/json/value.Kind">Kind</a></code><span class="doc-sig-links"><a href="#v-semantic-kind" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L191" title="View source at line 191">Source</a></span></div>
<div class="doc-body">

Inspect the semantic source category while retaining exact lexical distinctions through the byte getter.

</div>
</article>

<article class="doc-entry" id="v-semantic-kind-byte">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">semantic-kind-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-semantic-kind-byte" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L187" title="View source at line 187">Source</a></span></div>
<div class="doc-body">

Inspect the exact lexical kind byte, preserving true, false and unspecified distinctions.

</div>
</article>

<article class="doc-entry" id="v-semantic-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">semantic-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-semantic-offset" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L211" title="View source at line 211">Source</a></span></div>
<div class="doc-body">

Inspect the original zero-based byte offset at which semantic conversion began.

</div>
</article>

<article class="doc-entry" id="v-semantic-pointer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">semantic-pointer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-semantic-pointer" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L215" title="View source at line 215">Source</a></span></div>
<div class="doc-body">

Inspect the escaped JSON pointer identifying the original source value.

</div>
</article>

<article class="doc-entry" id="v-semantic-reported-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">semantic-reported-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-semantic-reported-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L199" title="View source at line 199">Source</a></span></div>
<div class="doc-body">

Export a fresh copy of the independently reported value, which may be empty despite retained original source bytes.

</div>
</article>

<article class="doc-entry" id="v-semantic-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">semantic-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-semantic-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L223" title="View source at line 223">Source</a></span></div>
<div class="doc-body">

Inspect the application type as text, using empty text when no identity was supplied.

</div>
</article>

<article class="doc-entry" id="v-semantic-type-option">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">semantic-type-option</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-semantic-type-option" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L227" title="View source at line 227">Source</a></span></div>
<div class="doc-body">

Inspect the optional application identity without conflating absence and an explicitly empty label.

</div>
</article>

<article class="doc-entry" id="v-semantic-with-field-path">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">semantic-with-field-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a></code><span class="doc-sig-links"><a href="#v-semantic-with-field-path" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L239" title="View source at line 239">Source</a></span></div>
<div class="doc-body">

Replace conventional field context while sharing immutable source, identity and reported-value owners.

</div>
</article>

<article class="doc-entry" id="v-semantic-with-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">semantic-with-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a></code><span class="doc-sig-links"><a href="#v-semantic-with-offset" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L260" title="View source at line 260">Source</a></span></div>
<div class="doc-body">

Replace only the semantic byte offset while sharing immutable token and reported-value owners.

</div>
</article>

<article class="doc-entry" id="v-semantic-with-pointer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">semantic-with-pointer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a></code><span class="doc-sig-links"><a href="#v-semantic-with-pointer" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L203" title="View source at line 203">Source</a></span></div>
<div class="doc-body">

Replace only the pointer while retaining immutable source, reported value and operation metadata.

</div>
</article>

<article class="doc-entry" id="v-semantic-with-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">semantic-with-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SemanticInfo" title="text/json/value.SemanticInfo">SemanticInfo</a></code><span class="doc-sig-links"><a href="#v-semantic-with-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L231" title="View source at line 231">Source</a></span></div>
<div class="doc-body">

Replace only optional application identity while retaining immutable source and reported-value owners.

</div>
</article>

<article class="doc-entry" id="v-source">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">source</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-source" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L806" title="View source at line 806">Source</a></span></div>
<div class="doc-body">

Copy the selected value's retained source interval, preserving exact bytes without implying completeness.

</div>
</article>

<article class="doc-entry" id="v-structural-refusal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">structural-refusal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><span class="doc-sig-links"><a href="#v-structural-refusal" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L743" title="View source at line 743">Source</a></span></div>
<div class="doc-body">

Recover the refusal after traversing every retained container in a structural value tree.

</div>
</article>

<article class="doc-entry" id="v-syntactic-info">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">syntactic-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SyntacticInfo" title="text/json/value.SyntacticInfo">SyntacticInfo</a></code><span class="doc-sig-links"><a href="#v-syntactic-info" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L113" title="View source at line 113">Source</a></span></div>
<div class="doc-body">

Construct precise syntax context without replacing its original structured refusal.

</div>
</article>

<article class="doc-entry" id="v-syntactic-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">syntactic-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SyntacticInfo" title="text/json/value.SyntacticInfo">SyntacticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-syntactic-offset" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L117" title="View source at line 117">Source</a></span></div>
<div class="doc-body">

Inspect the exact byte checkpoint before the offending token or at incomplete input.

</div>
</article>

<article class="doc-entry" id="v-syntactic-pointer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">syntactic-pointer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-SyntacticInfo" title="text/json/value.SyntacticInfo">SyntacticInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-syntactic-pointer" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L121" title="View source at line 121">Source</a></span></div>
<div class="doc-body">

Inspect the original escaped grammar pointer of a syntax refusal.

</div>
</article>

<article class="doc-entry" id="v-type-error-field">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-error-field</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-TypeInfo" title="text/json/value.TypeInfo">TypeInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-type-error-field" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L150" title="View source at line 150">Source</a></span></div>
<div class="doc-body">

Inspect the original escaped application field path.

</div>
</article>

<article class="doc-entry" id="v-type-error-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-error-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-TypeInfo" title="text/json/value.TypeInfo">TypeInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-type-error-offset" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L142" title="View source at line 142">Source</a></span></div>
<div class="doc-body">

Inspect the original byte offset reported by a type refusal.

</div>
</article>

<article class="doc-entry" id="v-type-error-record">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-error-record</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-TypeInfo" title="text/json/value.TypeInfo">TypeInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-type-error-record" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L146" title="View source at line 146">Source</a></span></div>
<div class="doc-body">

Inspect the independently named root application record.

</div>
</article>

<article class="doc-entry" id="v-type-error-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-error-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-TypeInfo" title="text/json/value.TypeInfo">TypeInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-type-error-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L134" title="View source at line 134">Source</a></span></div>
<div class="doc-body">

Inspect the optional application identity of a type refusal.

</div>
</article>

<article class="doc-entry" id="v-type-error-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-error-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-TypeInfo" title="text/json/value.TypeInfo">TypeInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-type-error-value" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L138" title="View source at line 138">Source</a></span></div>
<div class="doc-body">

Inspect the original source value description of a type refusal.

</div>
</article>

<article class="doc-entry" id="v-type-info">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-TypeInfo" title="text/json/value.TypeInfo">TypeInfo</a></code><span class="doc-sig-links"><a href="#v-type-info" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L130" title="View source at line 130">Source</a></span></div>
<div class="doc-body">

Construct explicit type metadata without conflating an absent identity and an empty application label.

</div>
</article>

<article class="doc-entry" id="v-type-info-with-record-field">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-info-with-record-field</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-TypeInfo" title="text/json/value.TypeInfo">TypeInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-TypeInfo" title="text/json/value.TypeInfo">TypeInfo</a></code><span class="doc-sig-links"><a href="#v-type-info-with-record-field" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L154" title="View source at line 154">Source</a></span></div>
<div class="doc-body">

Replace record and field context while sharing immutable identity and value metadata.

</div>
</article>

<article class="doc-entry" id="v-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-valid" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L1518" title="View source at line 1518">Source</a></span></div>
<div class="doc-body">

Validate JSON byte grammar without constructing a document or decoding scalar strings.

</div>
</article>

<article class="doc-entry" id="v-value-end">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-value-end" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L780" title="View source at line 780">Source</a></span></div>
<div class="doc-body">

Observe the selected value's original exclusive source end.

</div>
</article>

<article class="doc-entry" id="v-value-kind">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Kind" title="text/json/value.Kind">Kind</a></code><span class="doc-sig-links"><a href="#v-value-kind" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L784" title="View source at line 784">Source</a></span></div>
<div class="doc-body">

Observe a value category without traversing or decoding its subtree.

</div>
</article>

<article class="doc-entry" id="v-value-number">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a></code><span class="doc-sig-links"><a href="#v-value-number" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L1765" title="View source at line 1765">Source</a></span></div>
<div class="doc-body">

Read a validated exact number from a source-backed scalar view.

</div>
</article>

<article class="doc-entry" id="v-value-start">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-start</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-value-start" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L776" title="View source at line 776">Source</a></span></div>
<div class="doc-body">

Observe the selected value's zero-based original source start.

</div>
</article>

<article class="doc-entry" id="v-value-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-value-string" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L2190" title="View source at line 2190">Source</a></span></div>
<div class="doc-body">

Decode a string value without exposing mutable source storage.

</div>
</article>

<article class="doc-entry" id="v-write-info">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-WriteInfo" title="text/json/value.WriteInfo">WriteInfo</a></code><span class="doc-sig-links"><a href="#v-write-info" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L248" title="View source at line 248">Source</a></span></div>
<div class="doc-body">

Snapshot written output and logical delimiter context independently from caller mutation.

</div>
</article>

<article class="doc-entry" id="v-write-logical-prefix">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-logical-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-WriteInfo" title="text/json/value.WriteInfo">WriteInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-write-logical-prefix" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L256" title="View source at line 256">Source</a></span></div>
<div class="doc-body">

Export the compact next-value context, including delimiters counted before they are emitted.

</div>
</article>

<article class="doc-entry" id="v-write-written-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-written-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-WriteInfo" title="text/json/value.WriteInfo">WriteInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-write-written-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L252" title="View source at line 252">Source</a></span></div>
<div class="doc-body">

Export a fresh copy of the output emitted before an encoding refusal.

</div>
</article>

<article class="doc-entry" id="v-zero-number">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">zero-number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a></code><span class="doc-sig-links"><a href="#v-zero-number" title="Permalink">#</a><a href="/packages/stdlib/text/json/value/source/#L1756" title="View source at line 1756">Source</a></span></div>
<div class="doc-body">

The invariant exact integer-zero number, usable as a total descriptor default.

</div>
</article>
