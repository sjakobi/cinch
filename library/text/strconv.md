# text/strconv

Explicit-base and width-aware integer codecs, exact decimal and hexadecimal float parsing and formatting, complex parsing/formatting and Go string/rune quoting.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/strconv</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/strconv/source/">View source</a><a href="/packages/search/?q=%2Btext/strconv">Search module</a><a href="/reference-sources/text/strconv.cinch" download="strconv.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes-builder](../data/bytes-builder.md), [data/char](../data/char.md), [data/float](../data/float.md), [data/int](../data/int.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/unicode/kernel](../data/unicode/kernel.md), [data/wide](../data/wide.md), [relation/eq](../relation/eq.md), [text/builder](builder.md), [text/show](show.md).

<details class="doc-synopsis"><summary>Synopsis (55 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#v-append-bool">append-bool</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-append-float32">append-float32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-float32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-append-float64">append-float64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-float64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-append-int">append-int</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-append-quote">append-quote</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-quote</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-append-quote-rune">append-quote-rune</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-quote-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-append-quote-rune-to-ascii">append-quote-rune-to-ascii</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-quote-rune-to-ascii</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-append-quote-rune-to-graphic">append-quote-rune-to-graphic</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-quote-rune-to-graphic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-append-quote-to-ascii">append-quote-to-ascii</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-quote-to-ascii</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-append-quote-to-graphic">append-quote-to-graphic</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-quote-to-graphic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-append-uint">append-uint</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-uint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-atoi">atoi</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">atoi</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-atoi-with-clamp">atoi-with-clamp</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">atoi-with-clamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a>)</code></li><li><a class="syn-name" href="#v-can-backquote">can-backquote</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">can-backquote</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-dragonbox-f32">dragonbox-f32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dragonbox-f32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code></li><li><a class="syn-name" href="#v-dragonbox-f64">dragonbox-f64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dragonbox-f64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-format-bool">format-bool</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">format-bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-format-complex128">format-complex128</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">format-complex128</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-format-complex64">format-complex64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">format-complex64</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-format-float32">format-float32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">format-float32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-format-float64">format-float64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">format-float64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-format-int">format-int</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">format-int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-format-uint">format-uint</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">format-uint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-int-size">int-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">int-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-is-graphic">is-graphic</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-graphic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-print">is-print</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-print</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-itoa">itoa</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">itoa</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-parse-bool">parse-bool</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-parse-complex128">parse-complex128</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-complex128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>)</code></li><li><a class="syn-name" href="#v-parse-complex128-with-clamp">parse-complex128-with-clamp</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-complex128-with-clamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a>)</code></li><li><a class="syn-name" href="#v-parse-complex64">parse-complex64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-complex64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a>)</code></li><li><a class="syn-name" href="#v-parse-complex64-with-clamp">parse-complex64-with-clamp</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-complex64-with-clamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a>)</code></li><li><a class="syn-name" href="#v-parse-float32">parse-float32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-float32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a></code></li><li><a class="syn-name" href="#v-parse-float32-with-clamp">parse-float32-with-clamp</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-float32-with-clamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a>)</code></li><li><a class="syn-name" href="#v-parse-float64">parse-float64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-float64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code></li><li><a class="syn-name" href="#v-parse-float64-with-clamp">parse-float64-with-clamp</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-float64-with-clamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a>)</code></li><li><a class="syn-name" href="#v-parse-int">parse-int</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-parse-int-with-clamp">parse-int-with-clamp</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-int-with-clamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a>)</code></li><li><a class="syn-name" href="#v-parse-uint">parse-uint</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-uint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-parse-uint-with-clamp">parse-uint-with-clamp</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-uint-with-clamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a>)</code></li><li><a class="syn-name" href="#v-quote">quote</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">quote</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-quote-bytes">quote-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">quote-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-quote-bytes-to-ascii">quote-bytes-to-ascii</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">quote-bytes-to-ascii</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-quote-bytes-to-graphic">quote-bytes-to-graphic</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">quote-bytes-to-graphic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-quote-rune">quote-rune</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">quote-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-quote-rune-to-ascii">quote-rune-to-ascii</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">quote-rune-to-ascii</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-quote-rune-to-graphic">quote-rune-to-graphic</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">quote-rune-to-graphic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-quote-to-ascii">quote-to-ascii</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">quote-to-ascii</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-quote-to-graphic">quote-to-graphic</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">quote-to-graphic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-quoted-prefix">quoted-prefix</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">quoted-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-unquote">unquote</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unquote</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-unquote-bytes">unquote-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unquote-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-unquote-char">unquote-char</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unquote-char</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L74" title="View source at line 74">Source</a></span></div>
<div class="doc-body">

Why a string conversion failed.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Syntax"><code><strong class="tok-constructor">Syntax</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a></code><div class="doc-child-prose">The input string does not satisfy the expected literal or numeric grammar.</div></li><li id="k-Range"><code><strong class="tok-constructor">Range</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a></code><div class="doc-child-prose">The parsed numeric value overflows the target representation.</div></li><li id="k-BadBase"><code><strong class="tok-constructor">BadBase</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a></code><div class="doc-child-prose">The requested numeric base is outside the supported range.</div></li><li id="k-BadBitSize"><code><strong class="tok-constructor">BadBitSize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a></code><div class="doc-child-prose">The requested integer bit width is outside 0..64.</div></li><li id="k-BadFormat"><code><strong class="tok-constructor">BadFormat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a></code><div class="doc-child-prose">The requested floating-point format specifier is not one of b, e, E, f, g, G, x, X.</div></li></ul></div>
<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/text/strconv/#instances">text/strconv</a></span></li></ul></details>
</div>
</article>

# Values

<article class="doc-entry" id="v-append-bool">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-bool" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L238" title="View source at line 238">Source</a></span></div>
<div class="doc-body">

Append "true" or "false" to a byte buffer, returning a fresh buffer.

</div>
</article>

<article class="doc-entry" id="v-append-float32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-float32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-float32" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L1154" title="View source at line 1154">Source</a></span></div>
<div class="doc-body">

Append the formatted binary32 string to a byte buffer.

</div>
</article>

<article class="doc-entry" id="v-append-float64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-float64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-float64" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L1148" title="View source at line 1148">Source</a></span></div>
<div class="doc-body">

Append the formatted binary64 string to a byte buffer.

</div>
</article>

<article class="doc-entry" id="v-append-int">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-int" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L602" title="View source at line 602">Source</a></span></div>
<div class="doc-body">

Append the base-b representation of a signed 64-bit integer to a byte buffer.

</div>
</article>

<article class="doc-entry" id="v-append-quote">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-quote</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-quote" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2416" title="View source at line 2416">Source</a></span></div>
<div class="doc-body">

Append the double-quoted literal of a string to a byte buffer.

</div>
</article>

<article class="doc-entry" id="v-append-quote-rune">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-quote-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-quote-rune" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2447" title="View source at line 2447">Source</a></span></div>
<div class="doc-body">

Append the single-quoted literal of a character to a byte buffer.

</div>
</article>

<article class="doc-entry" id="v-append-quote-rune-to-ascii">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-quote-rune-to-ascii</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-quote-rune-to-ascii" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2451" title="View source at line 2451">Source</a></span></div>
<div class="doc-body">

Append the ASCII-only single-quoted literal of a character to a byte buffer.

</div>
</article>

<article class="doc-entry" id="v-append-quote-rune-to-graphic">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-quote-rune-to-graphic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-quote-rune-to-graphic" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2455" title="View source at line 2455">Source</a></span></div>
<div class="doc-body">

Append the graphic-preserving single-quoted literal of a character to a byte buffer.

</div>
</article>

<article class="doc-entry" id="v-append-quote-to-ascii">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-quote-to-ascii</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-quote-to-ascii" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2420" title="View source at line 2420">Source</a></span></div>
<div class="doc-body">

Append the ASCII-only double-quoted literal of a string to a byte buffer.

</div>
</article>

<article class="doc-entry" id="v-append-quote-to-graphic">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-quote-to-graphic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-quote-to-graphic" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2424" title="View source at line 2424">Source</a></span></div>
<div class="doc-body">

Append the graphic-preserving double-quoted literal of a string to a byte buffer.

</div>
</article>

<article class="doc-entry" id="v-append-uint">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-uint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-uint" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L612" title="View source at line 612">Source</a></span></div>
<div class="doc-body">

Append the base-b representation of an unsigned 64-bit integer to a byte buffer.

</div>
</article>

<article class="doc-entry" id="v-atoi">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">atoi</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-atoi" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L517" title="View source at line 517">Source</a></span></div>
<div class="doc-body">

Parse a base-10 64-bit signed integer.

</div>
</article>

<article class="doc-entry" id="v-atoi-with-clamp">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">atoi-with-clamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a>)</code><span class="doc-sig-links"><a href="#v-atoi-with-clamp" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L513" title="View source at line 513">Source</a></span></div>
<div class="doc-body">

Parse a base-10 64-bit signed integer, returning the clamped value alongside any error.

</div>
</article>

<article class="doc-entry" id="v-can-backquote">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">can-backquote</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-can-backquote" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2459" title="View source at line 2459">Source</a></span></div>
<div class="doc-body">

Report whether a string can be represented unchanged as a single-line backquoted literal without control characters other than tab.

</div>
</article>

<article class="doc-entry" id="v-dragonbox-f32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dragonbox-f32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code><span class="doc-sig-links"><a href="#v-dragonbox-f32" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L955" title="View source at line 955">Source</a></span></div>
<div class="doc-body">

Run Dragonbox on a finite binary32 value, returning shortest (significand, exp10) with |f| = sig * 10^exp10.

</div>
</article>

<article class="doc-entry" id="v-dragonbox-f64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dragonbox-f64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code><span class="doc-sig-links"><a href="#v-dragonbox-f64" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L934" title="View source at line 934">Source</a></span></div>
<div class="doc-body">

Run Dragonbox on a finite binary64 value, returning shortest (significand, exp10) with |f| = sig * 10^exp10.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L101" title="View source at line 101">Source</a></span></div>
<div class="doc-body">

Human-readable message describing a conversion error.

</div>
</article>

<article class="doc-entry" id="v-format-bool">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">format-bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-format-bool" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L234" title="View source at line 234">Source</a></span></div>
<div class="doc-body">

Format a boolean as "true" or "false".

</div>
</article>

<article class="doc-entry" id="v-format-complex128">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">format-complex128</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-format-complex128" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2269" title="View source at line 2269">Source</a></span></div>
<div class="doc-body">

Format a 128-bit complex number (real, imag) as "(a+bi)".

</div>
</article>

<article class="doc-entry" id="v-format-complex64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">format-complex64</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-format-complex64" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2278" title="View source at line 2278">Source</a></span></div>
<div class="doc-body">

Format a 64-bit complex number (real, imag) as "(a+bi)".

</div>
</article>

<article class="doc-entry" id="v-format-float32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">format-float32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-format-float32" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L1130" title="View source at line 1130">Source</a></span></div>
<div class="doc-body">

Format a binary32 floating-point value according to format specifier and precision.

</div>
</article>

<article class="doc-entry" id="v-format-float64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">format-float64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-format-float64" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L1112" title="View source at line 1112">Source</a></span></div>
<div class="doc-body">

Format a binary64 floating-point value according to format specifier and precision.
Supported formats: 'b', 'e', 'E', 'f', 'g', 'G', 'x', 'X'. Negative precision selects shortest round-trip digits.

</div>
</article>

<article class="doc-entry" id="v-format-int">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">format-int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-format-int" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L588" title="View source at line 588">Source</a></span></div>
<div class="doc-body">

Format a signed 64-bit integer in the given base (2..36) using lowercase letters a..z.

</div>
</article>

<article class="doc-entry" id="v-format-uint">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">format-uint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-format-uint" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L580" title="View source at line 580">Source</a></span></div>
<div class="doc-body">

Format an unsigned 64-bit integer in the given base (2..36) using lowercase letters a..z.

</div>
</article>

<article class="doc-entry" id="v-int-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">int-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-int-size" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L70" title="View source at line 70">Source</a></span></div>
<div class="doc-body">

Size in bits of the default machine integer width used when bit size 0 is requested.

</div>
</article>

<article class="doc-entry" id="v-is-graphic">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-graphic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-graphic" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2295" title="View source at line 2295">Source</a></span></div>
<div class="doc-body">

Report whether a Unicode scalar is a Unicode graphic character (categories L, M, N, P, S, and Zs).

</div>
</article>

<article class="doc-entry" id="v-is-print">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-print</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-print" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2291" title="View source at line 2291">Source</a></span></div>
<div class="doc-body">

Report whether a Unicode scalar is printable (letters, marks, numbers, punctuation, symbols, and ASCII space).

</div>
</article>

<article class="doc-entry" id="v-itoa">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">itoa</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-itoa" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L598" title="View source at line 598">Source</a></span></div>
<div class="doc-body">

Format a signed 64-bit integer in base 10.

</div>
</article>

<article class="doc-entry" id="v-parse-bool">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-parse-bool" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L227" title="View source at line 227">Source</a></span></div>
<div class="doc-body">

Parse a boolean string accepting 1, t, T, TRUE, true, True, 0, f, F, FALSE, false, False.

</div>
</article>

<article class="doc-entry" id="v-parse-complex128">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-complex128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>)</code><span class="doc-sig-links"><a href="#v-parse-complex128" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2217" title="View source at line 2217">Source</a></span></div>
<div class="doc-body">

Parse a 128-bit complex number of the form N, Ni, or N±Ni (optionally parenthesized).

</div>
</article>

<article class="doc-entry" id="v-parse-complex128-with-clamp">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-complex128-with-clamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a>)</code><span class="doc-sig-links"><a href="#v-parse-complex128-with-clamp" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2189" title="View source at line 2189">Source</a></span></div>
<div class="doc-body">

Parse a 128-bit complex number (pair of F64), returning clamped components alongside StrconvRange on overflow.

</div>
</article>

<article class="doc-entry" id="v-parse-complex64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-complex64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a>)</code><span class="doc-sig-links"><a href="#v-parse-complex64" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2251" title="View source at line 2251">Source</a></span></div>
<div class="doc-body">

Parse a 64-bit complex number of the form N, Ni, or N±Ni (optionally parenthesized).

</div>
</article>

<article class="doc-entry" id="v-parse-complex64-with-clamp">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-complex64-with-clamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a>)</code><span class="doc-sig-links"><a href="#v-parse-complex64-with-clamp" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2223" title="View source at line 2223">Source</a></span></div>
<div class="doc-body">

Parse a 64-bit complex number (pair of F32), returning clamped components alongside StrconvRange on overflow.

</div>
</article>

<article class="doc-entry" id="v-parse-float32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-float32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a></code><span class="doc-sig-links"><a href="#v-parse-float32" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2179" title="View source at line 2179">Source</a></span></div>
<div class="doc-body">

Parse a binary32 floating-point number with exact single-rounding IEEE-754 semantics.

</div>
</article>

<article class="doc-entry" id="v-parse-float32-with-clamp">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-float32-with-clamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a>)</code><span class="doc-sig-links"><a href="#v-parse-float32-with-clamp" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2167" title="View source at line 2167">Source</a></span></div>
<div class="doc-body">

Parse a binary32 float, returning ±Inf alongside StrconvRange on overflow.

</div>
</article>

<article class="doc-entry" id="v-parse-float64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-float64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code><span class="doc-sig-links"><a href="#v-parse-float64" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2161" title="View source at line 2161">Source</a></span></div>
<div class="doc-body">

Parse a binary64 floating-point number (decimal, hexadecimal, NaN, or ±Inf/Infinity).

</div>
</article>

<article class="doc-entry" id="v-parse-float64-with-clamp">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-float64-with-clamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a>)</code><span class="doc-sig-links"><a href="#v-parse-float64-with-clamp" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2149" title="View source at line 2149">Source</a></span></div>
<div class="doc-body">

Parse a binary64 float, returning ±Inf alongside StrconvRange on overflow.

</div>
</article>

<article class="doc-entry" id="v-parse-int">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-parse-int" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L507" title="View source at line 507">Source</a></span></div>
<div class="doc-body">

Parse a signed integer in the given base (0, or 2..36) and bit size (0..64).

</div>
</article>

<article class="doc-entry" id="v-parse-int-with-clamp">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-int-with-clamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a>)</code><span class="doc-sig-links"><a href="#v-parse-int-with-clamp" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L476" title="View source at line 476">Source</a></span></div>
<div class="doc-body">

Parse a signed integer, returning both the value (clamped to the bit-size minimum or maximum on overflow) and any error.

</div>
</article>

<article class="doc-entry" id="v-parse-uint">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-uint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-parse-uint" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L470" title="View source at line 470">Source</a></span></div>
<div class="doc-body">

Parse an unsigned integer in the given base (0, or 2..36) and bit size (0..64).

</div>
</article>

<article class="doc-entry" id="v-parse-uint-with-clamp">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-uint-with-clamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a>)</code><span class="doc-sig-links"><a href="#v-parse-uint-with-clamp" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L465" title="View source at line 465">Source</a></span></div>
<div class="doc-body">

Parse an unsigned integer, returning both the value (clamped to the bit-size maximum on overflow) and any error.

</div>
</article>

<article class="doc-entry" id="v-quote">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">quote</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-quote" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2404" title="View source at line 2404">Source</a></span></div>
<div class="doc-body">

Return a double-quoted string literal escaping control and non-printable characters.

</div>
</article>

<article class="doc-entry" id="v-quote-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">quote-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-quote-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2392" title="View source at line 2392">Source</a></span></div>
<div class="doc-body">

Return a double-quoted literal representing raw bytes, escaping control, non-printable, and invalid UTF-8 bytes.

</div>
</article>

<article class="doc-entry" id="v-quote-bytes-to-ascii">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">quote-bytes-to-ascii</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-quote-bytes-to-ascii" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2396" title="View source at line 2396">Source</a></span></div>
<div class="doc-body">

Return an ASCII-only double-quoted literal representing raw bytes.

</div>
</article>

<article class="doc-entry" id="v-quote-bytes-to-graphic">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">quote-bytes-to-graphic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-quote-bytes-to-graphic" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2400" title="View source at line 2400">Source</a></span></div>
<div class="doc-body">

Return a double-quoted literal preserving Unicode graphic characters and escaping non-graphic or invalid bytes.

</div>
</article>

<article class="doc-entry" id="v-quote-rune">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">quote-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-quote-rune" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2435" title="View source at line 2435">Source</a></span></div>
<div class="doc-body">

Return a single-quoted character literal representing a Unicode scalar.

</div>
</article>

<article class="doc-entry" id="v-quote-rune-to-ascii">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">quote-rune-to-ascii</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-quote-rune-to-ascii" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2439" title="View source at line 2439">Source</a></span></div>
<div class="doc-body">

Return an ASCII-only single-quoted character literal representing a Unicode scalar.

</div>
</article>

<article class="doc-entry" id="v-quote-rune-to-graphic">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">quote-rune-to-graphic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-quote-rune-to-graphic" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2443" title="View source at line 2443">Source</a></span></div>
<div class="doc-body">

Return a single-quoted character literal preserving Unicode graphic scalars.

</div>
</article>

<article class="doc-entry" id="v-quote-to-ascii">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">quote-to-ascii</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-quote-to-ascii" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2408" title="View source at line 2408">Source</a></span></div>
<div class="doc-body">

Return a double-quoted ASCII-only string literal escaping non-ASCII and non-printable characters.

</div>
</article>

<article class="doc-entry" id="v-quote-to-graphic">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">quote-to-graphic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-quote-to-graphic" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2412" title="View source at line 2412">Source</a></span></div>
<div class="doc-body">

Return a double-quoted string literal preserving Unicode graphic characters and escaping non-graphic characters.

</div>
</article>

<article class="doc-entry" id="v-quoted-prefix">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">quoted-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-quoted-prefix" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2625" title="View source at line 2625">Source</a></span></div>
<div class="doc-body">

Return the verbatim quoted string literal at the prefix of `s`.

</div>
</article>

<article class="doc-entry" id="v-unquote">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unquote</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-unquote" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2646" title="View source at line 2646">Source</a></span></div>
<div class="doc-body">

Interpret a single-quoted, double-quoted, or backquoted literal as a UTF-8 string.

</div>
</article>

<article class="doc-entry" id="v-unquote-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unquote-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-unquote-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2636" title="View source at line 2636">Source</a></span></div>
<div class="doc-body">

Interpret a single-quoted, double-quoted, or backquoted literal, returning its exact unescaped bytes.

</div>
</article>

<article class="doc-entry" id="v-unquote-char">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unquote-char</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code><span class="doc-sig-links"><a href="#v-unquote-char" title="Permalink">#</a><a href="/packages/stdlib/text/strconv/source/#L2551" title="View source at line 2551">Source</a></span></div>
<div class="doc-body">

Decode the first character or byte escape in a quoted literal body.
Returns the decoded character, whether it requires multibyte UTF-8 encoding, and the remaining tail string.

</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Eq_StrconvError"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/strconv/#t-Error" title="text/strconv.Error">Error</a></code> <span class="doc-inst-meta">Implicit · <code>text/strconv.Eq_StrconvError</code></span><div class="doc-child-prose">Structural equality for conversion errors.</div></li>
</ul>
