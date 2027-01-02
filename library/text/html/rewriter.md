# text/html/rewriter

Native incremental HTML rewriting over the original byte stream.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/html/rewriter</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/html/rewriter/source/">View source</a><a href="/packages/search/?q=%2Btext/html/rewriter">Search module</a><a href="/reference-sources/text/html/rewriter.cinch" download="rewriter.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/bytes-builder](../../data/bytes-builder.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [text/html/document](document.md), [text/html/selector](selector.md), [text/html/tokenizer](tokenizer.md).

<details class="doc-notes"><summary>Module notes</summary>

Native incremental HTML rewriting over the original byte stream.
Selector matches use the open-element path. Unedited tokens are copied
directly from their source spans, with no detour through a DOM serializer.

</details>

<details class="doc-synopsis" open><summary>Synopsis (14 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Content">Content</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Content</strong></code></li><li><a class="syn-name" href="#t-Edit">Edit</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Edit</strong></code></li><li><a class="syn-name" href="#t-HtmlRule">HtmlRule</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">HtmlRule</strong></code></li><li><a class="syn-name" href="#t-RewriteError">RewriteError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RewriteError</strong></code></li><li><a class="syn-name" href="#t-Rewriter">Rewriter</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Rewriter</strong></code></li><li><a class="syn-name" href="#v-comment-rule">comment-rule</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">comment-rule</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Content" title="text/html/rewriter.Content">Content</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-HtmlRule" title="text/html/rewriter.HtmlRule">HtmlRule</a></code></li><li><a class="syn-name" href="#v-doctype-rule">doctype-rule</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">doctype-rule</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-HtmlDoctype" title="text/html/document.HtmlDoctype">HtmlDoctype</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Content" title="text/html/rewriter.Content">Content</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-HtmlRule" title="text/html/rewriter.HtmlRule">HtmlRule</a></code></li><li><a class="syn-name" href="#v-element-rule">element-rule</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">element-rule</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Edit" title="text/html/rewriter.Edit">Edit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-RewriteError" title="text/html/rewriter.RewriteError">RewriteError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-HtmlRule" title="text/html/rewriter.HtmlRule">HtmlRule</a></code></li><li><a class="syn-name" href="#v-end-tag-rule">end-tag-rule</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">end-tag-rule</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Content" title="text/html/rewriter.Content">Content</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-RewriteError" title="text/html/rewriter.RewriteError">RewriteError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-HtmlRule" title="text/html/rewriter.HtmlRule">HtmlRule</a></code></li><li><a class="syn-name" href="#v-feed">feed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">feed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Rewriter" title="text/html/rewriter.Rewriter">Rewriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Rewriter" title="text/html/rewriter.Rewriter">Rewriter</a>)</code></li><li><a class="syn-name" href="#v-finish">finish</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Rewriter" title="text/html/rewriter.Rewriter">Rewriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-html-rewrite">html-rewrite</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">html-rewrite</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-HtmlRule" title="text/html/rewriter.HtmlRule">HtmlRule</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-rewriter">rewriter</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rewriter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-HtmlRule" title="text/html/rewriter.HtmlRule">HtmlRule</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Rewriter" title="text/html/rewriter.Rewriter">Rewriter</a></code></li><li><a class="syn-name" href="#v-text-rule">text-rule</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">text-rule</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Content" title="text/html/rewriter.Content">Content</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-RewriteError" title="text/html/rewriter.RewriteError">RewriteError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-HtmlRule" title="text/html/rewriter.HtmlRule">HtmlRule</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Content">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Content</strong></code><span class="doc-sig-links"><a href="#t-Content" title="Permalink">#</a><a href="/packages/stdlib/text/html/rewriter/source/#L48" title="View source at line 48">Source</a></span></div>
<div class="doc-body">

Insertion content interpreted as text or markup.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-PlainText"><code><strong class="tok-constructor">PlainText</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Content" title="text/html/rewriter.Content">Content</a></code></li><li id="k-Markup"><code><strong class="tok-constructor">Markup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Content" title="text/html/rewriter.Content">Content</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Edit">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Edit</strong></code><span class="doc-sig-links"><a href="#t-Edit" title="Permalink">#</a><a href="/packages/stdlib/text/html/rewriter/source/#L53" title="View source at line 53">Source</a></span></div>
<div class="doc-body">

Edit applied to an element as it enters the stream.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Rename"><code><strong class="tok-constructor">Rename</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Edit" title="text/html/rewriter.Edit">Edit</a></code></li><li id="k-SetAttribute"><code><strong class="tok-constructor">SetAttribute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Edit" title="text/html/rewriter.Edit">Edit</a></code></li><li id="k-RemoveAttribute"><code><strong class="tok-constructor">RemoveAttribute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Edit" title="text/html/rewriter.Edit">Edit</a></code></li><li id="k-Remove"><code><strong class="tok-constructor">Remove</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Edit" title="text/html/rewriter.Edit">Edit</a></code></li><li id="k-RemoveChildren"><code><strong class="tok-constructor">RemoveChildren</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Edit" title="text/html/rewriter.Edit">Edit</a></code></li><li id="k-Before"><code><strong class="tok-constructor">Before</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Content" title="text/html/rewriter.Content">Content</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Edit" title="text/html/rewriter.Edit">Edit</a></code></li><li id="k-Prepend"><code><strong class="tok-constructor">Prepend</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Content" title="text/html/rewriter.Content">Content</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Edit" title="text/html/rewriter.Edit">Edit</a></code></li><li id="k-Append"><code><strong class="tok-constructor">Append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Content" title="text/html/rewriter.Content">Content</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Edit" title="text/html/rewriter.Edit">Edit</a></code></li><li id="k-After"><code><strong class="tok-constructor">After</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Content" title="text/html/rewriter.Content">Content</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Edit" title="text/html/rewriter.Edit">Edit</a></code></li><li id="k-Replace"><code><strong class="tok-constructor">Replace</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Content" title="text/html/rewriter.Content">Content</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Edit" title="text/html/rewriter.Edit">Edit</a></code></li><li id="k-SetInner"><code><strong class="tok-constructor">SetInner</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Content" title="text/html/rewriter.Content">Content</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Edit" title="text/html/rewriter.Edit">Edit</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-HtmlRule">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">HtmlRule</strong></code><span class="doc-sig-links"><a href="#t-HtmlRule" title="Permalink">#</a><a href="/packages/stdlib/text/html/rewriter/source/#L40" title="View source at line 40">Source</a></span></div>
<div class="doc-body">

A selector and its ordered element edits.

</div>
</article>

<article class="doc-entry" id="t-RewriteError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RewriteError</strong></code><span class="doc-sig-links"><a href="#t-RewriteError" title="Permalink">#</a><a href="/packages/stdlib/text/html/rewriter/source/#L35" title="View source at line 35">Source</a></span></div>
<div class="doc-body">

A rewrite selector was invalid or relies on DOM-only relationships.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidRewriteSelector"><code><strong class="tok-constructor">InvalidRewriteSelector</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/selector/#t-SelectorError" title="text/html/selector.SelectorError">SelectorError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-RewriteError" title="text/html/rewriter.RewriteError">RewriteError</a></code></li><li id="k-UnsupportedRewriteSelector"><code><strong class="tok-constructor">UnsupportedRewriteSelector</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-RewriteError" title="text/html/rewriter.RewriteError">RewriteError</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Rewriter">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Rewriter</strong></code><span class="doc-sig-links"><a href="#t-Rewriter" title="Permalink">#</a><a href="/packages/stdlib/text/html/rewriter/source/#L67" title="View source at line 67">Source</a></span></div>
<div class="doc-body">

The compiled rules, open stack, script escape state and undecided suffix.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Rewriter"><code><strong class="tok-constructor">Rewriter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-HtmlRule" title="text/html/rewriter.HtmlRule">HtmlRule</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-constructor">OpenElement</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Rewriter" title="text/html/rewriter.Rewriter">Rewriter</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-comment-rule">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">comment-rule</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Content" title="text/html/rewriter.Content">Content</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-HtmlRule" title="text/html/rewriter.HtmlRule">HtmlRule</a></code><span class="doc-sig-links"><a href="#v-comment-rule" title="Permalink">#</a><a href="/packages/stdlib/text/html/rewriter/source/#L89" title="View source at line 89">Source</a></span></div>
<div class="doc-body">

Rewrite comment tokens using their decoded contents.

</div>
</article>

<article class="doc-entry" id="v-doctype-rule">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">doctype-rule</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/document/#t-HtmlDoctype" title="text/html/document.HtmlDoctype">HtmlDoctype</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Content" title="text/html/rewriter.Content">Content</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-HtmlRule" title="text/html/rewriter.HtmlRule">HtmlRule</a></code><span class="doc-sig-links"><a href="#v-doctype-rule" title="Permalink">#</a><a href="/packages/stdlib/text/html/rewriter/source/#L93" title="View source at line 93">Source</a></span></div>
<div class="doc-body">

Rewrite doctype tokens using the parsed name and identifiers.

</div>
</article>

<article class="doc-entry" id="v-element-rule">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">element-rule</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Edit" title="text/html/rewriter.Edit">Edit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-RewriteError" title="text/html/rewriter.RewriteError">RewriteError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-HtmlRule" title="text/html/rewriter.HtmlRule">HtmlRule</a></code><span class="doc-sig-links"><a href="#v-element-rule" title="Permalink">#</a><a href="/packages/stdlib/text/html/rewriter/source/#L81" title="View source at line 81">Source</a></span></div>
<div class="doc-body">

Parse a selector and require Wireform's streaming-compatible subset.

</div>
</article>

<article class="doc-entry" id="v-end-tag-rule">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">end-tag-rule</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Content" title="text/html/rewriter.Content">Content</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-RewriteError" title="text/html/rewriter.RewriteError">RewriteError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-HtmlRule" title="text/html/rewriter.HtmlRule">HtmlRule</a></code><span class="doc-sig-links"><a href="#v-end-tag-rule" title="Permalink">#</a><a href="/packages/stdlib/text/html/rewriter/source/#L97" title="View source at line 97">Source</a></span></div>
<div class="doc-body">

Rewrite the original closing tag of a matched open element.

</div>
</article>

<article class="doc-entry" id="v-feed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">feed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Rewriter" title="text/html/rewriter.Rewriter">Rewriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Rewriter" title="text/html/rewriter.Rewriter">Rewriter</a>)</code><span class="doc-sig-links"><a href="#v-feed" title="Permalink">#</a><a href="/packages/stdlib/text/html/rewriter/source/#L120" title="View source at line 120">Source</a></span></div>
<div class="doc-body">

Feed a chunk and obtain the complete output available so far.

</div>
</article>

<article class="doc-entry" id="v-finish">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Rewriter" title="text/html/rewriter.Rewriter">Rewriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-finish" title="Permalink">#</a><a href="/packages/stdlib/text/html/rewriter/source/#L129" title="View source at line 129">Source</a></span></div>
<div class="doc-body">

Finish the stream, emitting the final token and pending insertions.

</div>
</article>

<article class="doc-entry" id="v-html-rewrite">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">html-rewrite</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-HtmlRule" title="text/html/rewriter.HtmlRule">HtmlRule</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-html-rewrite" title="Permalink">#</a><a href="/packages/stdlib/text/html/rewriter/source/#L113" title="View source at line 113">Source</a></span></div>
<div class="doc-body">

Rewrite a complete input using its original byte spans.

</div>
</article>

<article class="doc-entry" id="v-rewriter">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rewriter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-HtmlRule" title="text/html/rewriter.HtmlRule">HtmlRule</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Rewriter" title="text/html/rewriter.Rewriter">Rewriter</a></code><span class="doc-sig-links"><a href="#v-rewriter" title="Permalink">#</a><a href="/packages/stdlib/text/html/rewriter/source/#L109" title="View source at line 109">Source</a></span></div>
<div class="doc-body">

Start a rewriter with an ordered list of rules.

</div>
</article>

<article class="doc-entry" id="v-text-rule">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">text-rule</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-Content" title="text/html/rewriter.Content">Content</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-RewriteError" title="text/html/rewriter.RewriteError">RewriteError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html/rewriter/#t-HtmlRule" title="text/html/rewriter.HtmlRule">HtmlRule</a></code><span class="doc-sig-links"><a href="#v-text-rule" title="Permalink">#</a><a href="/packages/stdlib/text/html/rewriter/source/#L85" title="View source at line 85">Source</a></span></div>
<div class="doc-body">

Rewrite text chunks within matching elements. A callback can preserve the source by returning None.

</div>
</article>
