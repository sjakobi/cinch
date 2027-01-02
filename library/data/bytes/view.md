# data/bytes/view

Owner-retaining checked byte views, relative UTF-8 observations, stable compiled substring patterns and bounded search, cut and comparison operations.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/bytes/view</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/bytes/view/source/">View source</a><a href="/packages/search/?q=%2Bdata/bytes/view">Search module</a><a href="/reference-sources/data/bytes/view.cinch" download="view.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../bool.md), [data/bytes](../bytes.md), [data/bytes/utf8](utf8.md), [data/machine](../machine.md), [data/nat](../nat.md), [data/option](../option.md), [data/result](../result.md), [data/wide](../wide.md).

<details class="doc-synopsis"><summary>Synopsis (53 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Pattern">Pattern</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Pattern</strong></code></li><li><a class="syn-name" href="#t-View">View</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">View</strong></code></li><li><a class="syn-name" href="#t-ViewError">ViewError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ViewError</strong></code></li><li><a class="syn-name" href="#v-ascii-space-run-end">ascii-space-run-end</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ascii-space-run-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-byte-contains">byte-contains</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-contains</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-byte-count">byte-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-byte-cut">byte-cut</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-cut</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>)</code></li><li><a class="syn-name" href="#v-byte-cut-last">byte-cut-last</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-cut-last</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>)</code></li><li><a class="syn-name" href="#v-byte-cut-prefix">byte-cut-prefix</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-cut-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code></li><li><a class="syn-name" href="#v-byte-cut-suffix">byte-cut-suffix</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-cut-suffix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code></li><li><a class="syn-name" href="#v-byte-has-prefix">byte-has-prefix</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-has-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-byte-has-suffix">byte-has-suffix</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-has-suffix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-byte-index">byte-index</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-byte-last-index">byte-last-index</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-last-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-byte-length">byte-length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-byte-pattern-bytes">byte-pattern-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-pattern-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-byte-pattern-length">byte-pattern-length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-pattern-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-byte-view-snapshot">byte-view-snapshot</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-view-snapshot</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-clone">clone</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">clone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code></li><li><a class="syn-name" href="#v-compare">compare</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compare</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-compile-pattern">compile-pattern</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compile-pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a></code></li><li><a class="syn-name" href="#v-contains">contains</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">contains</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-contains-pattern">contains-pattern</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">contains-pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-copy-into">copy-into</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">copy-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-ViewError" title="data/bytes/view.ViewError">ViewError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-count">count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-count-pattern">count-pattern</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">count-pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-cut">cut</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cut</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>)</code></li><li><a class="syn-name" href="#v-cut-last">cut-last</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cut-last</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>)</code></li><li><a class="syn-name" href="#v-cut-last-pattern">cut-last-pattern</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cut-last-pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>)</code></li><li><a class="syn-name" href="#v-cut-pattern">cut-pattern</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cut-pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>)</code></li><li><a class="syn-name" href="#v-cut-prefix">cut-prefix</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cut-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code></li><li><a class="syn-name" href="#v-cut-prefix-pattern">cut-prefix-pattern</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cut-prefix-pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code></li><li><a class="syn-name" href="#v-cut-suffix">cut-suffix</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cut-suffix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code></li><li><a class="syn-name" href="#v-cut-suffix-pattern">cut-suffix-pattern</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cut-suffix-pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code></li><li><a class="syn-name" href="#v-drop">drop</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">drop</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code></li><li><a class="syn-name" href="#v-equal">equal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-get">get</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-has-prefix">has-prefix</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">has-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-has-prefix-pattern">has-prefix-pattern</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">has-prefix-pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-has-suffix">has-suffix</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">has-suffix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-has-suffix-pattern">has-suffix-pattern</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">has-suffix-pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-index">index</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-index-byte">index-byte</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">index-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-index-pattern">index-pattern</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">index-pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-is-empty">is-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-last-index">last-index</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">last-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-last-index-pattern">last-index-pattern</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">last-index-pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-set">set</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-slice">slice</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-ViewError" title="data/bytes/view.ViewError">ViewError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code></li><li><a class="syn-name" href="#v-take">take</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">take</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code></li><li><a class="syn-name" href="#v-utf8-at">utf8-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">utf8-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a></code></li><li><a class="syn-name" href="#v-view">view</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code></li><li><a class="syn-name" href="#v-view-range">view-range</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">view-range</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-ViewError" title="data/bytes/view.ViewError">ViewError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Pattern">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Pattern</strong></code><span class="doc-sig-links"><a href="#t-Pattern" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L194" title="View source at line 194">Source</a></span></div>
<div class="doc-body">

A stable private needle snapshot and its complete proper-prefix failure table.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Pattern"><code><strong class="tok-constructor">Pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a></code><div class="doc-child-prose">Own both immutable-by-interface buffers; neither has an outward mutable alias.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-View">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">View</strong></code><span class="doc-sig-links"><a href="#t-View" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L55" title="View source at line 55">Source</a></span></div>
<div class="doc-body">

An opaque fixed range retaining the owner buffer and checked half-open endpoints.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-View"><code><strong class="tok-constructor">View</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code><div class="doc-child-prose">Retain the complete fixed owner and an ordered pair of bounded endpoints.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ViewError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ViewError</strong></code><span class="doc-sig-links"><a href="#t-ViewError" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L60" title="View source at line 60">Source</a></span></div>
<div class="doc-body">

A refused view range or complete-copy destination; refusals never mutate storage.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ViewReversedRange"><code><strong class="tok-constructor">ViewReversedRange</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-ViewError" title="data/bytes/view.ViewError">ViewError</a></code><div class="doc-child-prose">The requested starting coordinate exceeds the requested ending coordinate.</div></li><li id="k-ViewPastEnd"><code><strong class="tok-constructor">ViewPastEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-ViewError" title="data/bytes/view.ViewError">ViewError</a></code><div class="doc-child-prose">The requested coordinate exceeds the available logical range length.</div></li><li id="k-ViewShortDestination"><code><strong class="tok-constructor">ViewShortDestination</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-ViewError" title="data/bytes/view.ViewError">ViewError</a></code><div class="doc-child-prose">A destination offset, required byte count and available buffer length do not fit.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-ascii-space-run-end">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ascii-space-run-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-ascii-space-run-end" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L995" title="View source at line 995">Source</a></span></div>
<div class="doc-body">

End a maximal ASCII whitespace or non-whitespace run from a relative position.
True selects exactly TAB through CR and SPACE; False selects other ASCII bytes.
A non-ASCII byte ends either run. End positions are valid; positions past the view return None.
Observes current aliases, retains the whole owner and never reads outside the logical view.

</div>
</article>

<article class="doc-entry" id="v-byte-contains">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-contains</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-byte-contains" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L857" title="View source at line 857">Source</a></span></div>
<div class="doc-body">

Test exact raw needle containment without copying the view.

</div>
</article>

<article class="doc-entry" id="v-byte-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-byte-count" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L861" title="View source at line 861">Source</a></span></div>
<div class="doc-body">

Count a raw needle with bounded malformed-byte counting for empty patterns.

</div>
</article>

<article class="doc-entry" id="v-byte-cut">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-cut</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>)</code><span class="doc-sig-links"><a href="#v-byte-cut" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L882" title="View source at line 882">Source</a></span></div>
<div class="doc-body">

Cut at the first raw match into aliases that retain the complete original owner.

</div>
</article>

<article class="doc-entry" id="v-byte-cut-last">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-cut-last</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>)</code><span class="doc-sig-links"><a href="#v-byte-cut-last" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L886" title="View source at line 886">Source</a></span></div>
<div class="doc-body">

Cut at the final raw match, including overlapping candidates.

</div>
</article>

<article class="doc-entry" id="v-byte-cut-prefix">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-cut-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code><span class="doc-sig-links"><a href="#v-byte-cut-prefix" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L890" title="View source at line 890">Source</a></span></div>
<div class="doc-body">

Remove a raw prefix as an owner-retaining alias, including an unchanged empty prefix.

</div>
</article>

<article class="doc-entry" id="v-byte-cut-suffix">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-cut-suffix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code><span class="doc-sig-links"><a href="#v-byte-cut-suffix" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L895" title="View source at line 895">Source</a></span></div>
<div class="doc-body">

Remove a raw suffix as an owner-retaining alias, including an unchanged empty suffix.

</div>
</article>

<article class="doc-entry" id="v-byte-has-prefix">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-has-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-byte-has-prefix" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L865" title="View source at line 865">Source</a></span></div>
<div class="doc-body">

Test an exact raw prefix with SIMD block comparisons and no snapshots or pattern allocation.

</div>
</article>

<article class="doc-entry" id="v-byte-has-suffix">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-has-suffix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-byte-has-suffix" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L873" title="View source at line 873">Source</a></span></div>
<div class="doc-body">

Test an exact raw suffix with no snapshots, pattern allocation or unrelated prefix scan.

</div>
</article>

<article class="doc-entry" id="v-byte-index">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-byte-index" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L849" title="View source at line 849">Source</a></span></div>
<div class="doc-body">

Find a raw needle relative to a retained view, compiling one stable snapshot for this query.

</div>
</article>

<article class="doc-entry" id="v-byte-last-index">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-last-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-byte-last-index" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L853" title="View source at line 853">Source</a></span></div>
<div class="doc-body">

Find the last raw needle, including overlapping matches and the empty end position.

</div>
</article>

<article class="doc-entry" id="v-byte-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-byte-length" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L87" title="View source at line 87">Source</a></span></div>
<div class="doc-body">

Count logical bytes in a view without copying or releasing its retained owner.

</div>
</article>

<article class="doc-entry" id="v-byte-pattern-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-pattern-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-byte-pattern-bytes" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L268" title="View source at line 268">Source</a></span></div>
<div class="doc-body">

Copy the compiled needle into fresh caller-owned storage.

</div>
</article>

<article class="doc-entry" id="v-byte-pattern-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-pattern-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-byte-pattern-length" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L264" title="View source at line 264">Source</a></span></div>
<div class="doc-body">

Count exact needle bytes without exposing private snapshot storage.

</div>
</article>

<article class="doc-entry" id="v-byte-view-snapshot">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-view-snapshot</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-byte-view-snapshot" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L131" title="View source at line 131">Source</a></span></div>
<div class="doc-body">

Copy exactly the logical range into fresh mutable storage without retaining the source owner.

</div>
</article>

<article class="doc-entry" id="v-clone">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">clone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code><span class="doc-sig-links"><a href="#v-clone" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L139" title="View source at line 139">Source</a></span></div>
<div class="doc-body">

Clone a view into a new independent whole-buffer view, including empty ranges.

</div>
</article>

<article class="doc-entry" id="v-compare">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compare</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-compare" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L832" title="View source at line 832">Source</a></span></div>
<div class="doc-body">

Compare raw view bytes lexicographically, returning exactly negative one, zero or one.

</div>
</article>

<article class="doc-entry" id="v-compile-pattern">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compile-pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a></code><span class="doc-sig-links"><a href="#v-compile-pattern" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L251" title="View source at line 251">Source</a></span></div>
<div class="doc-body">

Compile an independent needle snapshot and a reusable linear-search failure table.
Caller mutation after compilation never changes this pattern or its later search results.

</div>
</article>

<article class="doc-entry" id="v-contains">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">contains</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-contains" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L910" title="View source at line 910">Source</a></span></div>
<div class="doc-body">

Test raw needle containment in a complete fixed buffer.

</div>
</article>

<article class="doc-entry" id="v-contains-pattern">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">contains-pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-contains-pattern" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L663" title="View source at line 663">Source</a></span></div>
<div class="doc-body">

Test whether a compiled needle occurs, including the empty needle in an empty view.

</div>
</article>

<article class="doc-entry" id="v-copy-into">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">copy-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-ViewError" title="data/bytes/view.ViewError">ViewError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-copy-into" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L144" title="View source at line 144">Source</a></span></div>
<div class="doc-body">

Copy a complete view into a checked destination interval with overlap-safe range copying.
Destination refusal is atomic; the required and available sizes are preserved in the error.

</div>
</article>

<article class="doc-entry" id="v-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-count" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L914" title="View source at line 914">Source</a></span></div>
<div class="doc-body">

Count nonoverlapping raw matches, or decoded scalars plus one for an empty needle.

</div>
</article>

<article class="doc-entry" id="v-count-pattern">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">count-pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-count-pattern" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L759" title="View source at line 759">Source</a></span></div>
<div class="doc-body">

Count nonoverlapping compiled matches; an empty pattern counts bounded decoded scalars plus one.
Malformed or view-truncated bytes each make one replacement-scalar step without copying the view.

</div>
</article>

<article class="doc-entry" id="v-cut">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cut</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>)</code><span class="doc-sig-links"><a href="#v-cut" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L926" title="View source at line 926">Source</a></span></div>
<div class="doc-body">

Cut a complete fixed buffer at its first raw match into retained mutable aliases.

</div>
</article>

<article class="doc-entry" id="v-cut-last">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cut-last</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>)</code><span class="doc-sig-links"><a href="#v-cut-last" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L930" title="View source at line 930">Source</a></span></div>
<div class="doc-body">

Cut a complete fixed buffer at its final raw match into retained mutable aliases.

</div>
</article>

<article class="doc-entry" id="v-cut-last-pattern">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cut-last-pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>)</code><span class="doc-sig-links"><a href="#v-cut-last-pattern" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L708" title="View source at line 708">Source</a></span></div>
<div class="doc-body">

Cut around the final compiled match, preserving overlapping last-match semantics.

</div>
</article>

<article class="doc-entry" id="v-cut-pattern">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cut-pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a>)</code><span class="doc-sig-links"><a href="#v-cut-pattern" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L702" title="View source at line 702">Source</a></span></div>
<div class="doc-body">

Cut around the first compiled match; empty needles produce empty-before and the complete view.

</div>
</article>

<article class="doc-entry" id="v-cut-prefix">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cut-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code><span class="doc-sig-links"><a href="#v-cut-prefix" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L934" title="View source at line 934">Source</a></span></div>
<div class="doc-body">

Remove an exact prefix from a complete buffer while retaining its whole owner.

</div>
</article>

<article class="doc-entry" id="v-cut-prefix-pattern">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cut-prefix-pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code><span class="doc-sig-links"><a href="#v-cut-prefix-pattern" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L714" title="View source at line 714">Source</a></span></div>
<div class="doc-body">

Remove an exact compiled prefix as an owner-retaining alias, or report no match.

</div>
</article>

<article class="doc-entry" id="v-cut-suffix">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cut-suffix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code><span class="doc-sig-links"><a href="#v-cut-suffix" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L938" title="View source at line 938">Source</a></span></div>
<div class="doc-body">

Remove an exact suffix from a complete buffer while retaining its whole owner.

</div>
</article>

<article class="doc-entry" id="v-cut-suffix-pattern">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cut-suffix-pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code><span class="doc-sig-links"><a href="#v-cut-suffix-pattern" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L719" title="View source at line 719">Source</a></span></div>
<div class="doc-body">

Remove an exact compiled suffix as an owner-retaining alias, or report no match.

</div>
</article>

<article class="doc-entry" id="v-drop">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">drop</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code><span class="doc-sig-links"><a href="#v-drop" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L169" title="View source at line 169">Source</a></span></div>
<div class="doc-body">

Drop up to the requested leading bytes, clamping at an empty view of the original end.

</div>
</article>

<article class="doc-entry" id="v-equal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-equal" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L779" title="View source at line 779">Source</a></span></div>
<div class="doc-body">

Compare two exact view ranges using SIMD blocks and scalar fringes, preserving shared mutations.

</div>
</article>

<article class="doc-entry" id="v-get">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-get" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L108" title="View source at line 108">Source</a></span></div>
<div class="doc-body">

Read an exact relative byte, or no value when the coordinate is outside the view.

</div>
</article>

<article class="doc-entry" id="v-has-prefix">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">has-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-has-prefix" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L918" title="View source at line 918">Source</a></span></div>
<div class="doc-body">

Test whether a complete fixed buffer starts with exact raw bytes.

</div>
</article>

<article class="doc-entry" id="v-has-prefix-pattern">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">has-prefix-pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-has-prefix-pattern" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L667" title="View source at line 667">Source</a></span></div>
<div class="doc-body">

Test an exact compiled prefix using SIMD block comparisons and checked view lengths.

</div>
</article>

<article class="doc-entry" id="v-has-suffix">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">has-suffix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-has-suffix" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L922" title="View source at line 922">Source</a></span></div>
<div class="doc-body">

Test whether a complete fixed buffer ends with exact raw bytes.

</div>
</article>

<article class="doc-entry" id="v-has-suffix-pattern">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">has-suffix-pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-has-suffix-pattern" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L676" title="View source at line 676">Source</a></span></div>
<div class="doc-body">

Test an exact compiled suffix without copying or scanning the unrelated prefix.

</div>
</article>

<article class="doc-entry" id="v-index">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-index" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L902" title="View source at line 902">Source</a></span></div>
<div class="doc-body">

Find the first raw needle in a complete fixed buffer as an optional byte offset.

</div>
</article>

<article class="doc-entry" id="v-index-byte">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">index-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-index-byte" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L632" title="View source at line 632">Source</a></span></div>
<div class="doc-body">

Find the first exact byte relative to the checked view, or None when it is absent.
Every byte value is compared directly, including malformed UTF-8 bytes; current aliases remain observable.

</div>
</article>

<article class="doc-entry" id="v-index-pattern">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">index-pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-index-pattern" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L639" title="View source at line 639">Source</a></span></div>
<div class="doc-body">

Find the first compiled needle match relative to the view; an empty needle matches zero.

</div>
</article>

<article class="doc-entry" id="v-is-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-empty" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L91" title="View source at line 91">Source</a></span></div>
<div class="doc-body">

Test whether a retained range has no logical bytes.

</div>
</article>

<article class="doc-entry" id="v-last-index">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">last-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-last-index" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L906" title="View source at line 906">Source</a></span></div>
<div class="doc-body">

Find the last raw needle in a complete fixed buffer, including overlaps.

</div>
</article>

<article class="doc-entry" id="v-last-index-pattern">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">last-index-pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-Pattern" title="data/bytes/view.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-last-index-pattern" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L648" title="View source at line 648">Source</a></span></div>
<div class="doc-body">

Find the final compiled match, including overlaps; an empty needle matches the view end.

</div>
</article>

<article class="doc-entry" id="v-set">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-set" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L119" title="View source at line 119">Source</a></span></div>
<div class="doc-body">

Write one exact relative byte and report whether it fit; refusal leaves all aliases unchanged.

</div>
</article>

<article class="doc-entry" id="v-slice">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-ViewError" title="data/bytes/view.ViewError">ViewError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code><span class="doc-sig-links"><a href="#v-slice" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L95" title="View source at line 95">Source</a></span></div>
<div class="doc-body">

Retain a checked half-open subrange relative to this view, preserving shared mutations.

</div>
</article>

<article class="doc-entry" id="v-take">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">take</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code><span class="doc-sig-links"><a href="#v-take" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L158" title="View source at line 158">Source</a></span></div>
<div class="doc-body">

Retain up to the requested leading bytes, clamping the count to this view's length.

</div>
</article>

<article class="doc-entry" id="v-utf8-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">utf8-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a></code><span class="doc-sig-links"><a href="#v-utf8-at" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L180" title="View source at line 180">Source</a></span></div>
<div class="doc-body">

Observe one bounded scalar at a relative byte position without copying or exposing backing storage.
The logical end returns Utf8End; positions past it return Utf8OutOfBounds.
Each malformed or view-truncated byte returns U+FFFD with width one and Utf8Invalid.

</div>
</article>

<article class="doc-entry" id="v-view">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code><span class="doc-sig-links"><a href="#v-view" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L69" title="View source at line 69">Source</a></span></div>
<div class="doc-body">

Retain the whole fixed mutable buffer without copying its contents.

</div>
</article>

<article class="doc-entry" id="v-view-range">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">view-range</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-ViewError" title="data/bytes/view.ViewError">ViewError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/view/#t-View" title="data/bytes/view.View">View</a></code><span class="doc-sig-links"><a href="#v-view-range" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/view/source/#L73" title="View source at line 73">Source</a></span></div>
<div class="doc-body">

Retain an explicitly checked half-open owner range, including empty ranges at the end.

</div>
</article>
