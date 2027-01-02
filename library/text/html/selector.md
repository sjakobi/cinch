# text/html/selector

Parse and match CSS selectors against the native HTML DOM.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/html/selector</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/html/selector/source/">View source</a><a href="/packages/search/?q=%2Btext/html/selector">Search module</a><a href="/reference-sources/text/html/selector.cinch" download="selector.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bytes](../../data/bytes.md), [data/char](../../data/char.md), [data/int](../../data/int.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [text/html/document](document.md), [text/html/tokenizer](tokenizer.md), [text/scan](../scan.md).

<details class="doc-notes"><summary>Module notes</summary>

Parse and match CSS selectors against the native HTML DOM.
As in Wireform, selector chains are matched from the subject back to
the leftmost compound and only element siblings affect structural tests.

</details>

<details class="doc-synopsis" open><summary>Synopsis (9 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Selector">Selector</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Selector</strong></code></li><li><a class="syn-name" href="#t-SelectorError">SelectorError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SelectorError</strong></code></li><li><a class="syn-name" href="#v-html-matches">html-matches</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">html-matches</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/selector/#t-Selector" title="text/html/selector.Selector">Selector</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-match-path">match-path</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">match-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/selector/#t-Selector" title="text/html/selector.Selector">Selector</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-parse-selector">parse-selector</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-selector</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/selector/#t-SelectorError" title="text/html/selector.SelectorError">SelectorError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/selector/#t-Selector" title="text/html/selector.Selector">Selector</a></code></li><li><a class="syn-name" href="#v-query">query</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">query</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/selector/#t-Selector" title="text/html/selector.Selector">Selector</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a></code></li><li><a class="syn-name" href="#v-select">select</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">select</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/selector/#t-SelectorError" title="text/html/selector.SelectorError">SelectorError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a></code></li><li><a class="syn-name" href="#v-select-in">select-in</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">select-in</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/selector/#t-SelectorError" title="text/html/selector.SelectorError">SelectorError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a></code></li><li><a class="syn-name" href="#v-stream-selector">stream-selector</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-selector</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/selector/#t-Selector" title="text/html/selector.Selector">Selector</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Selector">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Selector</strong></code><span class="doc-sig-links"><a href="#t-Selector" title="Permalink">#</a><a href="/packages/stdlib/text/html/selector/source/#L36" title="View source at line 36">Source</a></span></div>
<div class="doc-body">

A CSS selector list, with each chain stored subject-first.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Selector"><code><strong class="tok-constructor">Selector</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<span class="tok-constructor">Relation</span>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-constructor">Test</span>)) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/selector/#t-Selector" title="text/html/selector.Selector">Selector</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SelectorError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SelectorError</strong></code><span class="doc-sig-links"><a href="#t-SelectorError" title="Permalink">#</a><a href="/packages/stdlib/text/html/selector/source/#L31" title="View source at line 31">Source</a></span></div>
<div class="doc-body">

A CSS syntax error at a byte offset.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidSelector"><code><strong class="tok-constructor">InvalidSelector</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/selector/#t-SelectorError" title="text/html/selector.SelectorError">SelectorError</a></code><div class="doc-child-prose">Byte offset of the first unrecognized input.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-html-matches">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">html-matches</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/selector/#t-Selector" title="text/html/selector.Selector">Selector</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-html-matches" title="Permalink">#</a><a href="/packages/stdlib/text/html/selector/source/#L442" title="View source at line 442">Source</a></span></div>
<div class="doc-body">

Match a standalone element in a context with no parent or siblings.

</div>
</article>

<article class="doc-entry" id="v-match-path">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">match-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/selector/#t-Selector" title="text/html/selector.Selector">Selector</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-match-path" title="Permalink">#</a><a href="/packages/stdlib/text/html/selector/source/#L458" title="View source at line 458">Source</a></span></div>
<div class="doc-body">

Match the current element followed by its nearest-first open ancestors.

</div>
</article>

<article class="doc-entry" id="v-parse-selector">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-selector</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/selector/#t-SelectorError" title="text/html/selector.SelectorError">SelectorError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/selector/#t-Selector" title="text/html/selector.Selector">Selector</a></code><span class="doc-sig-links"><a href="#v-parse-selector" title="Permalink">#</a><a href="/packages/stdlib/text/html/selector/source/#L168" title="View source at line 168">Source</a></span></div>
<div class="doc-body">

Parse a nonempty comma-separated list.

</div>
</article>

<article class="doc-entry" id="v-query">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">query</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/selector/#t-Selector" title="text/html/selector.Selector">Selector</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a></code><span class="doc-sig-links"><a href="#v-query" title="Permalink">#</a><a href="/packages/stdlib/text/html/selector/source/#L424" title="View source at line 424">Source</a></span></div>
<div class="doc-body">

Match a parsed selector against a document's root and descendants.

</div>
</article>

<article class="doc-entry" id="v-select">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">select</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/selector/#t-SelectorError" title="text/html/selector.SelectorError">SelectorError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a></code><span class="doc-sig-links"><a href="#v-select" title="Permalink">#</a><a href="/packages/stdlib/text/html/selector/source/#L436" title="View source at line 436">Source</a></span></div>
<div class="doc-body">

Parse HTML and return matches in document order.

</div>
</article>

<article class="doc-entry" id="v-select-in">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">select-in</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/selector/#t-SelectorError" title="text/html/selector.SelectorError">SelectorError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-Node" title="text/html/document.Node">Node</a></code><span class="doc-sig-links"><a href="#v-select-in" title="Permalink">#</a><a href="/packages/stdlib/text/html/selector/source/#L428" title="View source at line 428">Source</a></span></div>
<div class="doc-body">

Parse and match CSS against an already parsed node's descendants.

</div>
</article>

<article class="doc-entry" id="v-stream-selector">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-selector</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/selector/#t-Selector" title="text/html/selector.Selector">Selector</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-stream-selector" title="Permalink">#</a><a href="/packages/stdlib/text/html/selector/source/#L446" title="View source at line 446">Source</a></span></div>
<div class="doc-body">

Check the streaming-compatible subset (child and descendant combinators and simple tests).

</div>
</article>
