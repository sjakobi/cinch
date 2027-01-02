# text/template

Data-driven text templates: pipelines, control actions, definitions, builtins and printf over dynamic values.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/template</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/template/source/">View source</a><a href="/packages/search/?q=%2Btext/template">Search module</a><a href="/reference-sources/text/template.cinch" download="template.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/int](../data/int.md), [data/json](../data/json.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/unicode/kernel](../data/unicode/kernel.md), [data/wide](../data/wide.md), [text/show](show.md).

<details class="doc-notes"><summary>Module notes</summary>

Text templates: data-driven text with actions in delimiters, as in "Hello, {{.name}}!".
A template set holds a main template and the templates it defines. Text is
copied through; actions evaluate pipelines over a dynamic value (nil,
booleans, integers, floats, strings, lists and string-keyed maps) and print
the result. Actions cover fields and variables, function calls and
pipelines, if/else-if, range (lists, maps in key order, and integers, with
break and continue), with/else-with, template invocation, define and block,
comments, trim markers ("{{- " and " -}}") and custom delimiters. The
builtin functions are and, or, not, len, index, slice, print, printf,
println, eq, ne, lt, le, gt, ge, html, js and urlquery; printf follows the
usual verbs, flags, widths and precisions, with exactly rounded floats.
Further functions take dynamic values and may fail. The source is lexed,
then parsed into node spines, then executed by an explicit evaluator; the
search for delimiters and HTML escaping scan sixteen bytes at a time.

</details>

<details class="doc-synopsis"><summary>Synopsis (23 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Function">Function</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Function</strong></code></li><li><a class="syn-name" href="#t-MissingKey">MissingKey</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MissingKey</strong></code></li><li><a class="syn-name" href="#t-Template">Template</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Template</strong></code></li><li><a class="syn-name" href="#t-Value">Value</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Value</strong></code></li><li><a class="syn-name" href="#v-delims">delims</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">delims</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Error" title="text/template.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-execute">execute</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">execute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Error" title="text/template.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-execute-named">execute-named</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">execute-named</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Error" title="text/template.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-from-json">from-json</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-json</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a></code></li><li><a class="syn-name" href="#v-funcs">funcs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">funcs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Function" title="text/template.Function">Function</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a></code></li><li><a class="syn-name" href="#v-html-escape">html-escape</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">html-escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-is-true">is-true</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-true</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-js-escape">js-escape</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">js-escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-list">list</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">list</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a></code></li><li><a class="syn-name" href="#v-map">map</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a></code></li><li><a class="syn-name" href="#v-missing-key">missing-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">missing-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-MissingKey" title="text/template.MissingKey">MissingKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a></code></li><li><a class="syn-name" href="#v-name">name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-names">names</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">names</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a></code></li><li><a class="syn-name" href="#v-parse">parse</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Error" title="text/template.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a></code></li><li><a class="syn-name" href="#v-sprintf">sprintf</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sprintf</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-url-query-escape">url-query-escape</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">url-query-escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/template/source/#L125" title="View source at line 125">Source</a></span></div>
<div class="doc-body">

A failure: parsing ("template: name:line: problem") or executing ("template: name: problem").

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ParseError"><code><strong class="tok-constructor">ParseError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Error" title="text/template.Error">Error</a></code><div class="doc-child-prose">The template text is malformed.</div></li><li id="k-ExecError"><code><strong class="tok-constructor">ExecError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Error" title="text/template.Error">Error</a></code><div class="doc-child-prose">Execution failed.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Function">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Function</strong></code><span class="doc-sig-links"><a href="#t-Function" title="Permalink">#</a><a href="/packages/stdlib/text/template/source/#L145" title="View source at line 145">Source</a></span></div>
<div class="doc-body">

A user function: its arguments in order give a value or an error message.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Function"><code><strong class="tok-constructor">Function</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Function" title="text/template.Function">Function</a></code><div class="doc-child-prose">The function.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-MissingKey">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MissingKey</strong></code><span class="doc-sig-links"><a href="#t-MissingKey" title="Permalink">#</a><a href="/packages/stdlib/text/template/source/#L136" title="View source at line 136">Source</a></span></div>
<div class="doc-body">

What a missing map key evaluates to.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MissingKeyDefault"><code><strong class="tok-constructor">MissingKeyDefault</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-MissingKey" title="text/template.MissingKey">MissingKey</a></code><div class="doc-child-prose">No value (printed as &quot;&lt;no value&gt;&quot;).</div></li><li id="k-MissingKeyZero"><code><strong class="tok-constructor">MissingKeyZero</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-MissingKey" title="text/template.MissingKey">MissingKey</a></code><div class="doc-child-prose">The zero value, which for dynamic maps is also no value.</div></li><li id="k-MissingKeyError"><code><strong class="tok-constructor">MissingKeyError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-MissingKey" title="text/template.MissingKey">MissingKey</a></code><div class="doc-child-prose">An execution error.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Template">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Template</strong></code><span class="doc-sig-links"><a href="#t-Template" title="Permalink">#</a><a href="/packages/stdlib/text/template/source/#L150" title="View source at line 150">Source</a></span></div>
<div class="doc-body">

A template set: its name, delimiters, missing-key mode, functions and the parsed templates by name.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Template"><code><strong class="tok-constructor">Template</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-MissingKey" title="text/template.MissingKey">MissingKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Function" title="text/template.Function">Function</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <span class="tok-constructor">Node</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a></code><div class="doc-child-prose">Fields in the order listed above.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Value">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Value</strong></code><span class="doc-sig-links"><a href="#t-Value" title="Permalink">#</a><a href="/packages/stdlib/text/template/source/#L53" title="View source at line 53">Source</a></span></div>
<div class="doc-body">

A dynamic value: lists and maps are spines, and map entries are kept in increasing key order.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-TvNil"><code><strong class="tok-constructor">TvNil</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a></code><div class="doc-child-prose">No value: a missing field or an explicit null.</div></li><li id="k-TvBool"><code><strong class="tok-constructor">TvBool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a></code><div class="doc-child-prose">A boolean.</div></li><li id="k-TvInt"><code><strong class="tok-constructor">TvInt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a></code><div class="doc-child-prose">An integer.</div></li><li id="k-TvFloat"><code><strong class="tok-constructor">TvFloat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a></code><div class="doc-child-prose">A binary64 float.</div></li><li id="k-TvString"><code><strong class="tok-constructor">TvString</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a></code><div class="doc-child-prose">A string.</div></li><li id="k-TvList"><code><strong class="tok-constructor">TvList</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a></code><div class="doc-child-prose">A list element followed by the rest of the list.</div></li><li id="k-TvListEnd"><code><strong class="tok-constructor">TvListEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a></code><div class="doc-child-prose">The end of a list (alone, the empty list).</div></li><li id="k-TvMap"><code><strong class="tok-constructor">TvMap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a></code><div class="doc-child-prose">A map entry (key and value) followed by the entries with greater keys.</div></li><li id="k-TvMapEnd"><code><strong class="tok-constructor">TvMapEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a></code><div class="doc-child-prose">The end of a map (alone, the empty map).</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-delims">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">delims</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a></code><span class="doc-sig-links"><a href="#v-delims" title="Permalink">#</a><a href="/packages/stdlib/text/template/source/#L159" title="View source at line 159">Source</a></span></div>
<div class="doc-body">

Set the delimiters used by later parses; empty strings restore the defaults.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Error" title="text/template.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/template/source/#L132" title="View source at line 132">Source</a></span></div>
<div class="doc-body">

Render an error.

</div>
</article>

<article class="doc-entry" id="v-execute">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">execute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Error" title="text/template.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-execute" title="Permalink">#</a><a href="/packages/stdlib/text/template/source/#L234" title="View source at line 234">Source</a></span></div>
<div class="doc-body">

Execute the main template with data.

</div>
</article>

<article class="doc-entry" id="v-execute-named">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">execute-named</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Error" title="text/template.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-execute-named" title="Permalink">#</a><a href="/packages/stdlib/text/template/source/#L238" title="View source at line 238">Source</a></span></div>
<div class="doc-body">

Execute a named template of the set with data.

</div>
</article>

<article class="doc-entry" id="v-from-json">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-json</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a></code><span class="doc-sig-links"><a href="#v-from-json" title="Permalink">#</a><a href="/packages/stdlib/text/template/source/#L95" title="View source at line 95">Source</a></span></div>
<div class="doc-body">

Convert a JSON value: null, booleans, integers, floats, strings, arrays and objects.

</div>
</article>

<article class="doc-entry" id="v-funcs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">funcs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Function" title="text/template.Function">Function</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a></code><span class="doc-sig-links"><a href="#v-funcs" title="Permalink">#</a><a href="/packages/stdlib/text/template/source/#L168" title="View source at line 168">Source</a></span></div>
<div class="doc-body">

Add functions (later entries replace earlier ones with the same name).

</div>
</article>

<article class="doc-entry" id="v-html-escape">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">html-escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-html-escape" title="Permalink">#</a><a href="/packages/stdlib/text/template/source/#L1958" title="View source at line 1958">Source</a></span></div>
<div class="doc-body">

Escape for HTML text: quotes, "&", "<" and ">" become references and NUL becomes U+FFFD. Plain runs are found
sixteen bytes at a time.

</div>
</article>

<article class="doc-entry" id="v-is-true">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-true</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-true" title="Permalink">#</a><a href="/packages/stdlib/text/template/source/#L108" title="View source at line 108">Source</a></span></div>
<div class="doc-body">

Truth: false for nil, false, zero, the empty string and empty lists and maps.

</div>
</article>

<article class="doc-entry" id="v-js-escape">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">js-escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-js-escape" title="Permalink">#</a><a href="/packages/stdlib/text/template/source/#L1975" title="View source at line 1975">Source</a></span></div>
<div class="doc-body">

Escape for JavaScript strings: backslash and quotes get backslashes; "<", ">", "&", "=" and ASCII controls
become \u00XX; non-printable code points become \uXXXX.

</div>
</article>

<article class="doc-entry" id="v-list">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">list</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a></code><span class="doc-sig-links"><a href="#v-list" title="Permalink">#</a><a href="/packages/stdlib/text/template/source/#L74" title="View source at line 74">Source</a></span></div>
<div class="doc-body">

A list value from elements in order.

</div>
</article>

<article class="doc-entry" id="v-map">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a></code><span class="doc-sig-links"><a href="#v-map" title="Permalink">#</a><a href="/packages/stdlib/text/template/source/#L78" title="View source at line 78">Source</a></span></div>
<div class="doc-body">

A map value from entries in any order; a repeated key keeps its last value.

</div>
</article>

<article class="doc-entry" id="v-missing-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">missing-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-MissingKey" title="text/template.MissingKey">MissingKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a></code><span class="doc-sig-links"><a href="#v-missing-key" title="Permalink">#</a><a href="/packages/stdlib/text/template/source/#L164" title="View source at line 164">Source</a></span></div>
<div class="doc-body">

Set the missing-key mode.

</div>
</article>

<article class="doc-entry" id="v-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-name" title="Permalink">#</a><a href="/packages/stdlib/text/template/source/#L176" title="View source at line 176">Source</a></span></div>
<div class="doc-body">

The set's main name.

</div>
</article>

<article class="doc-entry" id="v-names">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">names</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-names" title="Permalink">#</a><a href="/packages/stdlib/text/template/source/#L180" title="View source at line 180">Source</a></span></div>
<div class="doc-body">

Names of the templates defined so far.

</div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/text/template/source/#L155" title="View source at line 155">Source</a></span></div>
<div class="doc-body">

An empty set named name, with "{{" and "}}" delimiters.

</div>
</article>

<article class="doc-entry" id="v-parse">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Error" title="text/template.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Template" title="text/template.Template">Template</a></code><span class="doc-sig-links"><a href="#v-parse" title="Permalink">#</a><a href="/packages/stdlib/text/template/source/#L189" title="View source at line 189">Source</a></span></div>
<div class="doc-body">

Parse text as the main template, adding the templates it defines. A body that is only white space does not
replace a template that already has one.

</div>
</article>

<article class="doc-entry" id="v-sprintf">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sprintf</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-sprintf" title="Permalink">#</a><a href="/packages/stdlib/text/template/source/#L1540" title="View source at line 1540">Source</a></span></div>
<div class="doc-body">

Format arguments by a format string: verbs %v %d %b %o %O %x %X %c %q %U %e %E %f %F %g %G %s %t %T and %%,
flags "-+# 0", widths and precisions (including "*"). Problems are written in place as %!verb(type=value),
%!verb(MISSING), %!(NOVERB) and a trailing %!(EXTRA type=value, ...).

</div>
</article>

<article class="doc-entry" id="v-url-query-escape">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">url-query-escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-url-query-escape" title="Permalink">#</a><a href="/packages/stdlib/text/template/source/#L1998" title="View source at line 1998">Source</a></span></div>
<div class="doc-body">

Escape for a URL query component: letters, digits and "-_.~" stay, a space becomes "+", other bytes become %XX.

</div>
</article>
