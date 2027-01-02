# text/html-template

Context-aware auto-escaping HTML template engine over text/template and text/html with typed safe content wrappers for HTML, attributes, URLs, JS, CSS and srcset.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/html-template</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/html-template/source/">View source</a><a href="/packages/search/?q=%2Btext/html-template">Search module</a><a href="/reference-sources/text/html-template.cinch" download="html-template.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/int](../data/int.md), [data/json](../data/json.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/unicode/kernel](../data/unicode/kernel.md), [text/html](html.md), [text/show](show.md), [text/template](template.md).

<details class="doc-notes"><summary>Module notes</summary>

Contextual HTML templates: data-driven HTML documents with automatic,
context-aware escaping to prevent cross-site scripting and injection attacks.
Templates share the syntax and control flow of `Text.Template` (fields,
variables, pipelines, `if`/`else if`, `range` with `break` and `continue`,
`with`/`else with`, `define`, `block`, `template`, trim markers, comments,
custom delimiters, missing-key modes, builtins, and custom functions) while
tracking the exact HTML, attribute, URL, srcset, JavaScript, CSS, RCDATA, and
comment parsing state at every action and static text span.

Values are represented by `HtmlValue`, which wraps `TemplateValue` along with
typed safe wrappers (`HvSafeHtml`, `HvSafeHtmlAttr`, `HvSafeCss`, `HvSafeJs`,
`HvSafeJsStr`, `HvSafeUrl`, `HvSafeSrcset`) and nested `HvList`/`HvMap`
containers so trusted content bypasses only the escaping layer that matches
its declared type. All lexing, parsing, contextual analysis, escaping, and
evaluation are implemented in pure portable code with zero inline LLVM.

</details>

<details class="doc-synopsis"><summary>Synopsis (30 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Function">Function</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Function</strong></code></li><li><a class="syn-name" href="#t-HtmlTemplate">HtmlTemplate</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">HtmlTemplate</strong></code></li><li><a class="syn-name" href="#t-Value">Value</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Value</strong></code></li><li><a class="syn-name" href="#v-delims">delims</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">delims</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Error" title="text/html-template.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-execute">execute</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">execute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Error" title="text/html-template.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-execute-named">execute-named</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">execute-named</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Error" title="text/html-template.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-from-template">from-template</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-template</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code></li><li><a class="syn-name" href="#v-funcs">funcs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">funcs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Function" title="text/html-template.Function">Function</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a></code></li><li><a class="syn-name" href="#v-html-escape-string">html-escape-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">html-escape-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-is-true">is-true</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-true</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-js-escape-string">js-escape-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">js-escape-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-list">list</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">list</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code></li><li><a class="syn-name" href="#v-map">map</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code></li><li><a class="syn-name" href="#v-missing-key">missing-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">missing-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-MissingKey" title="text/template.MissingKey">MissingKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a></code></li><li><a class="syn-name" href="#v-name">name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-names">names</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">names</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a></code></li><li><a class="syn-name" href="#v-parse">parse</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Error" title="text/html-template.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a></code></li><li><a class="syn-name" href="#v-safe-css">safe-css</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">safe-css</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code></li><li><a class="syn-name" href="#v-safe-html">safe-html</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">safe-html</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code></li><li><a class="syn-name" href="#v-safe-html-attr">safe-html-attr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">safe-html-attr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code></li><li><a class="syn-name" href="#v-safe-js">safe-js</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">safe-js</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code></li><li><a class="syn-name" href="#v-safe-js-str">safe-js-str</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">safe-js-str</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code></li><li><a class="syn-name" href="#v-safe-srcset">safe-srcset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">safe-srcset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code></li><li><a class="syn-name" href="#v-safe-url">safe-url</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">safe-url</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code></li><li><a class="syn-name" href="#v-to-template">to-template</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-template</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a></code></li><li><a class="syn-name" href="#v-url-query-escape-string">url-query-escape-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">url-query-escape-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-value-from-json">value-from-json</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-from-json</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L188" title="View source at line 188">Source</a></span></div>
<div class="doc-body">

A template failure: syntax parsing, contextual escaping analysis, or runtime execution.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ParseError"><code><strong class="tok-constructor">ParseError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Error" title="text/html-template.Error">Error</a></code><div class="doc-child-prose">The template source failed syntax lexing or parsing.</div></li><li id="k-EscapeError"><code><strong class="tok-constructor">EscapeError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Error" title="text/html-template.Error">Error</a></code><div class="doc-child-prose">Contextual auto-escaping rejected an unsafe, ambiguous, or malformed HTML/JS/CSS construct.</div></li><li id="k-ExecError"><code><strong class="tok-constructor">ExecError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Error" title="text/html-template.Error">Error</a></code><div class="doc-child-prose">Template execution failed at runtime.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Function">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Function</strong></code><span class="doc-sig-links"><a href="#t-Function" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L204" title="View source at line 204">Source</a></span></div>
<div class="doc-body">

A user-supplied template function mapping evaluated arguments to a result value or error message.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Function"><code><strong class="tok-constructor">Function</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Function" title="text/html-template.Function">Function</a></code><div class="doc-child-prose">Function implementation over HtmlValue arguments.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-HtmlTemplate">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">HtmlTemplate</strong></code><span class="doc-sig-links"><a href="#t-HtmlTemplate" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L209" title="View source at line 209">Source</a></span></div>
<div class="doc-body">

An immutable HTML template set: name, left/right delimiters, missing-key mode, custom functions, and parsed bodies.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-HtmlTemplate"><code><strong class="tok-constructor">HtmlTemplate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-MissingKey" title="text/template.MissingKey">MissingKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Function" title="text/html-template.Function">Function</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <span class="tok-constructor">Node</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a></code><div class="doc-child-prose">Fields in the order listed above.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Value">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Value</strong></code><span class="doc-sig-links"><a href="#t-Value" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L64" title="View source at line 64">Source</a></span></div>
<div class="doc-body">

A dynamic value for HTML templates: plain `TemplateValue` payloads,
typed safe strings, and lists or sorted string-keyed maps of `HtmlValue`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-HvTemplate"><code><strong class="tok-constructor">HvTemplate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code><div class="doc-child-prose">Any untrusted dynamic value from Text.Template.</div></li><li id="k-HvSafeHtml"><code><strong class="tok-constructor">HvSafeHtml</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code><div class="doc-child-prose">A known-safe HTML document fragment.</div></li><li id="k-HvSafeHtmlAttr"><code><strong class="tok-constructor">HvSafeHtmlAttr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code><div class="doc-child-prose">A known-safe HTML attribute (for example dir=&quot;ltr&quot;).</div></li><li id="k-HvSafeCss"><code><strong class="tok-constructor">HvSafeCss</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code><div class="doc-child-prose">Known-safe CSS content (value, declaration, rule, or stylesheet).</div></li><li id="k-HvSafeJs"><code><strong class="tok-constructor">HvSafeJs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code><div class="doc-child-prose">A known-safe JavaScript expression.</div></li><li id="k-HvSafeJsStr"><code><strong class="tok-constructor">HvSafeJsStr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code><div class="doc-child-prose">Known-safe characters for inclusion inside a JavaScript string literal.</div></li><li id="k-HvSafeUrl"><code><strong class="tok-constructor">HvSafeUrl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code><div class="doc-child-prose">A known-safe URL or URL substring.</div></li><li id="k-HvSafeSrcset"><code><strong class="tok-constructor">HvSafeSrcset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code><div class="doc-child-prose">A known-safe HTML srcset attribute value.</div></li><li id="k-HvList"><code><strong class="tok-constructor">HvList</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code><div class="doc-child-prose">A list element followed by the rest of the list.</div></li><li id="k-HvListEnd"><code><strong class="tok-constructor">HvListEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code><div class="doc-child-prose">The end of a list (alone, the empty list).</div></li><li id="k-HvMap"><code><strong class="tok-constructor">HvMap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code><div class="doc-child-prose">A map entry (key and value) followed by entries with greater keys.</div></li><li id="k-HvMapEnd"><code><strong class="tok-constructor">HvMapEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code><div class="doc-child-prose">The end of a map (alone, the empty map).</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-delims">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">delims</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a></code><span class="doc-sig-links"><a href="#v-delims" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L218" title="View source at line 218">Source</a></span></div>
<div class="doc-body">

Configure action delimiters for subsequent parses; empty strings restore `{{` and `}}`.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Error" title="text/html-template.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L197" title="View source at line 197">Source</a></span></div>
<div class="doc-body">

Extract the diagnostic message from an `HtmlTemplateError`.

</div>
</article>

<article class="doc-entry" id="v-execute">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">execute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Error" title="text/html-template.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-execute" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L311" title="View source at line 311">Source</a></span></div>
<div class="doc-body">

Contextually escape and execute the main template with `data-value`.

</div>
</article>

<article class="doc-entry" id="v-execute-named">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">execute-named</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Error" title="text/html-template.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-execute-named" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L315" title="View source at line 315">Source</a></span></div>
<div class="doc-body">

Contextually escape and execute a named template from the set with `data-value`.

</div>
</article>

<article class="doc-entry" id="v-from-template">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-template</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code><span class="doc-sig-links"><a href="#v-from-template" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L91" title="View source at line 91">Source</a></span></div>
<div class="doc-body">

Wrap a `TemplateValue` as an untrusted `HtmlValue`.

</div>
</article>

<article class="doc-entry" id="v-funcs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">funcs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Function" title="text/html-template.Function">Function</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a></code><span class="doc-sig-links"><a href="#v-funcs" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L229" title="View source at line 229">Source</a></span></div>
<div class="doc-body">

Register custom functions (later entries shadow earlier ones of the same name).

</div>
</article>

<article class="doc-entry" id="v-html-escape-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">html-escape-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-html-escape-string" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L250" title="View source at line 250">Source</a></span></div>
<div class="doc-body">

Escape plain text for HTML text nodes (`"`, `'`, `&`, `<`, `>`, and NUL to U+FFFD).

</div>
</article>

<article class="doc-entry" id="v-is-true">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-true</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-true" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L168" title="View source at line 168">Source</a></span></div>
<div class="doc-body">

Truthiness: false for nil, false, zero, empty strings, and empty lists or maps.

</div>
</article>

<article class="doc-entry" id="v-js-escape-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">js-escape-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-js-escape-string" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L254" title="View source at line 254">Source</a></span></div>
<div class="doc-body">

Escape plain text for JavaScript string literals.

</div>
</article>

<article class="doc-entry" id="v-list">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">list</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code><span class="doc-sig-links"><a href="#v-list" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L139" title="View source at line 139">Source</a></span></div>
<div class="doc-body">

Build an `HtmlValue` list spine from elements in order.

</div>
</article>

<article class="doc-entry" id="v-map">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code><span class="doc-sig-links"><a href="#v-map" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L145" title="View source at line 145">Source</a></span></div>
<div class="doc-body">

Build an `HtmlValue` map spine with keys kept in ascending byte order; repeated keys keep their last value.

</div>
</article>

<article class="doc-entry" id="v-missing-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">missing-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-MissingKey" title="text/template.MissingKey">MissingKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a></code><span class="doc-sig-links"><a href="#v-missing-key" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L224" title="View source at line 224">Source</a></span></div>
<div class="doc-body">

Set the missing-key mode for map field lookups.

</div>
</article>

<article class="doc-entry" id="v-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-name" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L238" title="View source at line 238">Source</a></span></div>
<div class="doc-body">

The main template name of the set.

</div>
</article>

<article class="doc-entry" id="v-names">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">names</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-names" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L242" title="View source at line 242">Source</a></span></div>
<div class="doc-body">

The names of all templates currently defined in the set.

</div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L214" title="View source at line 214">Source</a></span></div>
<div class="doc-body">

Create an empty HTML template set with default `{{` and `}}` delimiters.

</div>
</article>

<article class="doc-entry" id="v-parse">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Error" title="text/html-template.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-HtmlTemplate" title="text/html-template.HtmlTemplate">HtmlTemplate</a></code><span class="doc-sig-links"><a href="#v-parse" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L262" title="View source at line 262">Source</a></span></div>
<div class="doc-body">

Parse template source into the set's main template and any `define`/`block` templates it declares.

</div>
</article>

<article class="doc-entry" id="v-safe-css">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">safe-css</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code><span class="doc-sig-links"><a href="#v-safe-css" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L119" title="View source at line 119">Source</a></span></div>
<div class="doc-body">

Construct a known-safe CSS value.

</div>
</article>

<article class="doc-entry" id="v-safe-html">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">safe-html</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code><span class="doc-sig-links"><a href="#v-safe-html" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L111" title="View source at line 111">Source</a></span></div>
<div class="doc-body">

Construct a known-safe HTML fragment value.

</div>
</article>

<article class="doc-entry" id="v-safe-html-attr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">safe-html-attr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code><span class="doc-sig-links"><a href="#v-safe-html-attr" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L115" title="View source at line 115">Source</a></span></div>
<div class="doc-body">

Construct a known-safe HTML attribute value.

</div>
</article>

<article class="doc-entry" id="v-safe-js">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">safe-js</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code><span class="doc-sig-links"><a href="#v-safe-js" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L123" title="View source at line 123">Source</a></span></div>
<div class="doc-body">

Construct a known-safe JavaScript expression value.

</div>
</article>

<article class="doc-entry" id="v-safe-js-str">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">safe-js-str</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code><span class="doc-sig-links"><a href="#v-safe-js-str" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L127" title="View source at line 127">Source</a></span></div>
<div class="doc-body">

Construct a known-safe JavaScript string payload value.

</div>
</article>

<article class="doc-entry" id="v-safe-srcset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">safe-srcset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code><span class="doc-sig-links"><a href="#v-safe-srcset" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L135" title="View source at line 135">Source</a></span></div>
<div class="doc-body">

Construct a known-safe `srcset` attribute value.

</div>
</article>

<article class="doc-entry" id="v-safe-url">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">safe-url</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code><span class="doc-sig-links"><a href="#v-safe-url" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L131" title="View source at line 131">Source</a></span></div>
<div class="doc-body">

Construct a known-safe URL value.

</div>
</article>

<article class="doc-entry" id="v-to-template">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-template</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/template/#t-Value" title="text/template.Value">Value</a></code><span class="doc-sig-links"><a href="#v-to-template" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L95" title="View source at line 95">Source</a></span></div>
<div class="doc-body">

Strip safe content wrappers and convert an `HtmlValue` down to a plain `TemplateValue`.

</div>
</article>

<article class="doc-entry" id="v-url-query-escape-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">url-query-escape-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-url-query-escape-string" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L258" title="View source at line 258">Source</a></span></div>
<div class="doc-body">

Escape plain text for URL query components.

</div>
</article>

<article class="doc-entry" id="v-value-from-json">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-from-json</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/html-template/#t-Value" title="text/html-template.Value">Value</a></code><span class="doc-sig-links"><a href="#v-value-from-json" title="Permalink">#</a><a href="/packages/stdlib/text/html-template/source/#L164" title="View source at line 164">Source</a></span></div>
<div class="doc-body">

Convert a `Json` value into an untrusted `HtmlValue`.

</div>
</article>
