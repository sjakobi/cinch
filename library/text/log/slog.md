# text/log/slog

Pure structured logging (structured log records and classic line formatting).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/log/slog</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/log/slog/source/">View source</a><a href="/packages/search/?q=%2Btext/log/slog">Search module</a><a href="/reference-sources/text/log/slog.cinch" download="slog.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/char](../../data/char.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [data/option](../../data/option.md), [data/string](../../data/string.md), [relation/eq](../../relation/eq.md), [text/builder](../builder.md).

<details class="doc-notes"><summary>Module notes</summary>

Pure structured logging (structured log records and classic line formatting).
Provides signed `SlogLevel` values with offsets (`INFO+2`, `DEBUG-1`), typed
`SlogValue` / `SlogAttr` pairs with nested groups, `SlogRecord`, RFC 3339
timestamp rendering, logfmt (`slog-format-text`), JSON Lines (`slog-format-json`),
and classic `log.Logger` flag formatting (`log-format-line`).

</details>

<details class="doc-synopsis"><summary>Synopsis (49 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Attr">Attr</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Attr</strong></code></li><li><a class="syn-name" href="#t-Level">Level</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Level</strong></code></li><li><a class="syn-name" href="#t-Options">Options</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Options</strong></code></li><li><a class="syn-name" href="#t-Record">Record</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Record</strong></code></li><li><a class="syn-name" href="#t-Value">Value</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Value</strong></code></li><li><a class="syn-name" href="#v-attr">attr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Value" title="text/log/slog.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a></code></li><li><a class="syn-name" href="#v-attr-is-empty">attr-is-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attr-is-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-attr-key">attr-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attr-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-attr-value">attr-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attr-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Value" title="text/log/slog.Value">Value</a></code></li><li><a class="syn-name" href="#v-bool">bool</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a></code></li><li><a class="syn-name" href="#v-default-options">default-options</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">default-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Options" title="text/log/slog.Options">Options</a></code></li><li><a class="syn-name" href="#v-duration">duration</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">duration</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a></code></li><li><a class="syn-name" href="#v-flag-date">flag-date</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flag-date</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-flag-microseconds">flag-microseconds</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flag-microseconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-flag-msgprefix">flag-msgprefix</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flag-msgprefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-flag-std">flag-std</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flag-std</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-flag-time">flag-time</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flag-time</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-flag-utc">flag-utc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flag-utc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-float64">float64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">float64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a></code></li><li><a class="syn-name" href="#v-format-duration-ns">format-duration-ns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">format-duration-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-format-json">format-json</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">format-json</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Options" title="text/log/slog.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Record" title="text/log/slog.Record">Record</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-format-line">format-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">format-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-format-rfc3339-ns">format-rfc3339-ns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">format-rfc3339-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-format-text">format-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">format-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Options" title="text/log/slog.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Record" title="text/log/slog.Record">Record</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-group">group</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">group</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a></code></li><li><a class="syn-name" href="#v-int">int</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a></code></li><li><a class="syn-name" href="#v-int64">int64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">int64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a></code></li><li><a class="syn-name" href="#v-level">level</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">level</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a></code></li><li><a class="syn-name" href="#v-level-add">level-add</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">level-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a></code></li><li><a class="syn-name" href="#v-level-debug">level-debug</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">level-debug</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a></code></li><li><a class="syn-name" href="#v-level-error">level-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">level-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a></code></li><li><a class="syn-name" href="#v-level-ge">level-ge</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">level-ge</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-level-info">level-info</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">level-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a></code></li><li><a class="syn-name" href="#v-level-int">level-int</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">level-int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-level-parse">level-parse</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">level-parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a></code></li><li><a class="syn-name" href="#v-level-string">level-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">level-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-level-warn">level-warn</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">level-warn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a></code></li><li><a class="syn-name" href="#v-options-level">options-level</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">options-level</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Options" title="text/log/slog.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a></code></li><li><a class="syn-name" href="#v-options-with-level">options-with-level</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">options-with-level</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Options" title="text/log/slog.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Options" title="text/log/slog.Options">Options</a></code></li><li><a class="syn-name" href="#v-options-with-replace">options-with-replace</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">options-with-replace</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Options" title="text/log/slog.Options">Options</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Options" title="text/log/slog.Options">Options</a></code></li><li><a class="syn-name" href="#v-record-add-attrs">record-add-attrs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-add-attrs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Record" title="text/log/slog.Record">Record</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Record" title="text/log/slog.Record">Record</a></code></li><li><a class="syn-name" href="#v-record-attrs">record-attrs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-attrs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Record" title="text/log/slog.Record">Record</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a></code></li><li><a class="syn-name" href="#v-record-level">record-level</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-level</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Record" title="text/log/slog.Record">Record</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a></code></li><li><a class="syn-name" href="#v-record-message">record-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Record" title="text/log/slog.Record">Record</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-record-time">record-time</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-time</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Record" title="text/log/slog.Record">Record</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-slog-record">slog-record</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">slog-record</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Record" title="text/log/slog.Record">Record</a></code></li><li><a class="syn-name" href="#v-string">string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a></code></li><li><a class="syn-name" href="#v-time">time</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">time</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a></code></li><li><a class="syn-name" href="#v-uint64">uint64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">uint64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Attr">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Attr</strong></code><span class="doc-sig-links"><a href="#t-Attr" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L189" title="View source at line 189">Source</a></span></div>
<div class="doc-body">

Key-value structured log attribute.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Attr"><code><strong class="tok-constructor">Attr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Value" title="text/log/slog.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a></code><div class="doc-child-prose">Attribute key and value.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Level">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Level</strong></code><span class="doc-sig-links"><a href="#t-Level" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L36" title="View source at line 36">Source</a></span></div>
<div class="doc-body">

Signed severity level (`Debug = -4`, `Info = 0`, `Warn = 4`, `Error = 8`).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Level"><code><strong class="tok-constructor">Level</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a></code><div class="doc-child-prose">Wrap an arbitrary signed level value.</div></li></ul></div>
<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/text/log/slog/#instances">text/log/slog</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-Options">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Options</strong></code><span class="doc-sig-links"><a href="#t-Options" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L304" title="View source at line 304">Source</a></span></div>
<div class="doc-body">

Handler formatting options: minimum level and optional attribute replacement hook.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Options"><code><strong class="tok-constructor">Options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Options" title="text/log/slog.Options">Options</a></code><div class="doc-child-prose">Minimum enabled level and optional replace-attr(groups, attr) -&gt; attr transformer.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Record">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Record</strong></code><span class="doc-sig-links"><a href="#t-Record" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L268" title="View source at line 268">Source</a></span></div>
<div class="doc-body">

One structured log event: optional Unix nanosecond timestamp, level, message, and attributes.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Record"><code><strong class="tok-constructor">Record</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Record" title="text/log/slog.Record">Record</a></code><div class="doc-child-prose">Timestamp (0 omits time), severity level, message, and attributes.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Value">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Value</strong></code><span class="doc-sig-links"><a href="#t-Value" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L170" title="View source at line 170">Source</a></span></div>
<div class="doc-body">

Typed attribute value in a structured log record.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SlogString"><code><strong class="tok-constructor">SlogString</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Value" title="text/log/slog.Value">Value</a></code><div class="doc-child-prose">UTF-8 text value.</div></li><li id="k-SlogInt64"><code><strong class="tok-constructor">SlogInt64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Value" title="text/log/slog.Value">Value</a></code><div class="doc-child-prose">Signed 64-bit integer value.</div></li><li id="k-SlogUint64"><code><strong class="tok-constructor">SlogUint64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Value" title="text/log/slog.Value">Value</a></code><div class="doc-child-prose">Unsigned 64-bit integer value.</div></li><li id="k-SlogFloat64"><code><strong class="tok-constructor">SlogFloat64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Value" title="text/log/slog.Value">Value</a></code><div class="doc-child-prose">64-bit floating-point value.</div></li><li id="k-SlogBool"><code><strong class="tok-constructor">SlogBool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Value" title="text/log/slog.Value">Value</a></code><div class="doc-child-prose">Boolean value.</div></li><li id="k-SlogDuration"><code><strong class="tok-constructor">SlogDuration</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Value" title="text/log/slog.Value">Value</a></code><div class="doc-child-prose">Duration in nanoseconds.</div></li><li id="k-SlogTime"><code><strong class="tok-constructor">SlogTime</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Value" title="text/log/slog.Value">Value</a></code><div class="doc-child-prose">UTC timestamp in Unix nanoseconds.</div></li><li id="k-SlogGroup"><code><strong class="tok-constructor">SlogGroup</strong>: <span class="tok-constructor">SlogAttrChain</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Value" title="text/log/slog.Value">Value</a></code><div class="doc-child-prose">Nested group of attributes.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-attr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Value" title="text/log/slog.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a></code><span class="doc-sig-links"><a href="#v-attr" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L206" title="View source at line 206">Source</a></span></div>
<div class="doc-body">

Construct a `SlogAttr`.

</div>
</article>

<article class="doc-entry" id="v-attr-is-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attr-is-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-attr-is-empty" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L254" title="View source at line 254">Source</a></span></div>
<div class="doc-body">

Whether an attribute is considered empty (empty key and empty value or empty group).

</div>
</article>

<article class="doc-entry" id="v-attr-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attr-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-attr-key" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L246" title="View source at line 246">Source</a></span></div>
<div class="doc-body">

Attribute key.

</div>
</article>

<article class="doc-entry" id="v-attr-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attr-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Value" title="text/log/slog.Value">Value</a></code><span class="doc-sig-links"><a href="#v-attr-value" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L250" title="View source at line 250">Source</a></span></div>
<div class="doc-body">

Attribute value.

</div>
</article>

<article class="doc-entry" id="v-bool">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a></code><span class="doc-sig-links"><a href="#v-bool" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L230" title="View source at line 230">Source</a></span></div>
<div class="doc-body">

Boolean attribute helper.

</div>
</article>

<article class="doc-entry" id="v-default-options">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">default-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Options" title="text/log/slog.Options">Options</a></code><span class="doc-sig-links"><a href="#v-default-options" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L309" title="View source at line 309">Source</a></span></div>
<div class="doc-body">

Default options (`INFO` minimum level, no replacement hook).

</div>
</article>

<article class="doc-entry" id="v-duration">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">duration</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a></code><span class="doc-sig-links"><a href="#v-duration" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L234" title="View source at line 234">Source</a></span></div>
<div class="doc-body">

Nanosecond duration attribute helper.

</div>
</article>

<article class="doc-entry" id="v-flag-date">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flag-date</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-flag-date" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L667" title="View source at line 667">Source</a></span></div>
<div class="doc-body">

Bit flag: include date `YYYY/MM/DD` (`log.Ldate = 1`).

</div>
</article>

<article class="doc-entry" id="v-flag-microseconds">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flag-microseconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-flag-microseconds" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L675" title="View source at line 675">Source</a></span></div>
<div class="doc-body">

Bit flag: include `.uuuuuu` microseconds (`log.Lmicroseconds = 4`).

</div>
</article>

<article class="doc-entry" id="v-flag-msgprefix">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flag-msgprefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-flag-msgprefix" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L683" title="View source at line 683">Source</a></span></div>
<div class="doc-body">

Bit flag: place prefix immediately before message rather than at start of line (`log.Lmsgprefix = 64`).

</div>
</article>

<article class="doc-entry" id="v-flag-std">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flag-std</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-flag-std" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L687" title="View source at line 687">Source</a></span></div>
<div class="doc-body">

Standard line-logger flags (`date | time = 3`).

</div>
</article>

<article class="doc-entry" id="v-flag-time">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flag-time</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-flag-time" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L671" title="View source at line 671">Source</a></span></div>
<div class="doc-body">

Bit flag: include time `HH:MM:SS` (`log.Ltime = 2`).

</div>
</article>

<article class="doc-entry" id="v-flag-utc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flag-utc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-flag-utc" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L679" title="View source at line 679">Source</a></span></div>
<div class="doc-body">

Bit flag: UTC timestamp (`log.LUTC = 32`).

</div>
</article>

<article class="doc-entry" id="v-float64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">float64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a></code><span class="doc-sig-links"><a href="#v-float64" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L226" title="View source at line 226">Source</a></span></div>
<div class="doc-body">

Floating-point attribute helper.

</div>
</article>

<article class="doc-entry" id="v-format-duration-ns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">format-duration-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-format-duration-ns" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L423" title="View source at line 423">Source</a></span></div>
<div class="doc-body">

Format a duration in nanoseconds (human-readable duration units).

</div>
</article>

<article class="doc-entry" id="v-format-json">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">format-json</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Options" title="text/log/slog.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Record" title="text/log/slog.Record">Record</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-format-json" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L605" title="View source at line 605">Source</a></span></div>
<div class="doc-body">

Format a `SlogRecord` with `SlogOptions` as a single newline-terminated JSON object (JSON Lines format).

</div>
</article>

<article class="doc-entry" id="v-format-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">format-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-format-line" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L710" title="View source at line 710">Source</a></span></div>
<div class="doc-body">

Format a classic line-logger entry with prefix, bit flags, UTC nanosecond timestamp, and message.

</div>
</article>

<article class="doc-entry" id="v-format-rfc3339-ns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">format-rfc3339-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-format-rfc3339-ns" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L335" title="View source at line 335">Source</a></span></div>
<div class="doc-body">

Format Unix nanoseconds as UTC RFC 3339 (`YYYY-MM-DDTHH:MM:SS.nnnnnnnnnZ`, trimming trailing fractional zeros).

</div>
</article>

<article class="doc-entry" id="v-format-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">format-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Options" title="text/log/slog.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Record" title="text/log/slog.Record">Record</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-format-text" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L536" title="View source at line 536">Source</a></span></div>
<div class="doc-body">

Format a `SlogRecord` with `SlogOptions` as a single newline-terminated logfmt line (logfmt text format).

</div>
</article>

<article class="doc-entry" id="v-group">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">group</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a></code><span class="doc-sig-links"><a href="#v-group" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L242" title="View source at line 242">Source</a></span></div>
<div class="doc-body">

Nested group attribute helper.

</div>
</article>

<article class="doc-entry" id="v-int">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a></code><span class="doc-sig-links"><a href="#v-int" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L214" title="View source at line 214">Source</a></span></div>
<div class="doc-body">

Signed 64-bit integer attribute helper.

</div>
</article>

<article class="doc-entry" id="v-int64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">int64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a></code><span class="doc-sig-links"><a href="#v-int64" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L218" title="View source at line 218">Source</a></span></div>
<div class="doc-body">

Signed 64-bit integer attribute helper.

</div>
</article>

<article class="doc-entry" id="v-level">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">level</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a></code><span class="doc-sig-links"><a href="#v-level" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L41" title="View source at line 41">Source</a></span></div>
<div class="doc-body">

Construct a `SlogLevel` from a signed 64-bit integer.

</div>
</article>

<article class="doc-entry" id="v-level-add">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">level-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a></code><span class="doc-sig-links"><a href="#v-level-add" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L65" title="View source at line 65">Source</a></span></div>
<div class="doc-body">

Offset a level by `delta` (e.g. `slog-level-add slog-level-info 2` -> `INFO+2`).

</div>
</article>

<article class="doc-entry" id="v-level-debug">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">level-debug</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a></code><span class="doc-sig-links"><a href="#v-level-debug" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L49" title="View source at line 49">Source</a></span></div>
<div class="doc-body">

Standard debug level (`-4`).

</div>
</article>

<article class="doc-entry" id="v-level-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">level-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a></code><span class="doc-sig-links"><a href="#v-level-error" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L61" title="View source at line 61">Source</a></span></div>
<div class="doc-body">

Standard error level (`8`).

</div>
</article>

<article class="doc-entry" id="v-level-ge">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">level-ge</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-level-ge" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L69" title="View source at line 69">Source</a></span></div>
<div class="doc-body">

Whether level `a` is at least as severe as `b`.

</div>
</article>

<article class="doc-entry" id="v-level-info">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">level-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a></code><span class="doc-sig-links"><a href="#v-level-info" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L53" title="View source at line 53">Source</a></span></div>
<div class="doc-body">

Standard info level (`0`).

</div>
</article>

<article class="doc-entry" id="v-level-int">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">level-int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-level-int" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L45" title="View source at line 45">Source</a></span></div>
<div class="doc-body">

Extract the numeric severity value.

</div>
</article>

<article class="doc-entry" id="v-level-parse">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">level-parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a></code><span class="doc-sig-links"><a href="#v-level-parse" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L94" title="View source at line 94">Source</a></span></div>
<div class="doc-body">

Parse a case-insensitive level string such as `"info"`, `"WARN+2"`, or `"DEBUG-1"`.

</div>
</article>

<article class="doc-entry" id="v-level-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">level-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-level-string" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L78" title="View source at line 78">Source</a></span></div>
<div class="doc-body">

Render a level (`DEBUG`, `INFO`, `WARN`, `ERROR`, with optional `+N`/`-N`).

</div>
</article>

<article class="doc-entry" id="v-level-warn">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">level-warn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a></code><span class="doc-sig-links"><a href="#v-level-warn" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L57" title="View source at line 57">Source</a></span></div>
<div class="doc-body">

Standard warning level (`4`).

</div>
</article>

<article class="doc-entry" id="v-options-level">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">options-level</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Options" title="text/log/slog.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a></code><span class="doc-sig-links"><a href="#v-options-level" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L313" title="View source at line 313">Source</a></span></div>
<div class="doc-body">

Configured minimum level.

</div>
</article>

<article class="doc-entry" id="v-options-with-level">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">options-with-level</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Options" title="text/log/slog.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Options" title="text/log/slog.Options">Options</a></code><span class="doc-sig-links"><a href="#v-options-with-level" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L317" title="View source at line 317">Source</a></span></div>
<div class="doc-body">

Set minimum level on `SlogOptions`.

</div>
</article>

<article class="doc-entry" id="v-options-with-replace">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">options-with-replace</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Options" title="text/log/slog.Options">Options</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Options" title="text/log/slog.Options">Options</a></code><span class="doc-sig-links"><a href="#v-options-with-replace" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L321" title="View source at line 321">Source</a></span></div>
<div class="doc-body">

Attach a `ReplaceAttr` hook `(groups -> attr -> attr)` to `SlogOptions`.

</div>
</article>

<article class="doc-entry" id="v-record-add-attrs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-add-attrs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Record" title="text/log/slog.Record">Record</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Record" title="text/log/slog.Record">Record</a></code><span class="doc-sig-links"><a href="#v-record-add-attrs" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L293" title="View source at line 293">Source</a></span></div>
<div class="doc-body">

Append additional attributes to a record.

</div>
</article>

<article class="doc-entry" id="v-record-attrs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-attrs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Record" title="text/log/slog.Record">Record</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a></code><span class="doc-sig-links"><a href="#v-record-attrs" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L289" title="View source at line 289">Source</a></span></div>
<div class="doc-body">

Attributes attached to the record.

</div>
</article>

<article class="doc-entry" id="v-record-level">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-level</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Record" title="text/log/slog.Record">Record</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a></code><span class="doc-sig-links"><a href="#v-record-level" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L281" title="View source at line 281">Source</a></span></div>
<div class="doc-body">

Severity level.

</div>
</article>

<article class="doc-entry" id="v-record-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Record" title="text/log/slog.Record">Record</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-record-message" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L285" title="View source at line 285">Source</a></span></div>
<div class="doc-body">

Log message text.

</div>
</article>

<article class="doc-entry" id="v-record-time">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-time</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Record" title="text/log/slog.Record">Record</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-record-time" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L277" title="View source at line 277">Source</a></span></div>
<div class="doc-body">

Timestamp in Unix nanoseconds (`0` means unset).

</div>
</article>

<article class="doc-entry" id="v-slog-record">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">slog-record</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Record" title="text/log/slog.Record">Record</a></code><span class="doc-sig-links"><a href="#v-slog-record" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L273" title="View source at line 273">Source</a></span></div>
<div class="doc-body">

Construct a `SlogRecord`.

</div>
</article>

<article class="doc-entry" id="v-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a></code><span class="doc-sig-links"><a href="#v-string" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L210" title="View source at line 210">Source</a></span></div>
<div class="doc-body">

String attribute helper.

</div>
</article>

<article class="doc-entry" id="v-time">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">time</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a></code><span class="doc-sig-links"><a href="#v-time" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L238" title="View source at line 238">Source</a></span></div>
<div class="doc-body">

Unix nanosecond timestamp attribute helper.

</div>
</article>

<article class="doc-entry" id="v-uint64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">uint64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Attr" title="text/log/slog.Attr">Attr</a></code><span class="doc-sig-links"><a href="#v-uint64" title="Permalink">#</a><a href="/packages/stdlib/text/log/slog/source/#L222" title="View source at line 222">Source</a></span></div>
<div class="doc-body">

Unsigned 64-bit integer attribute helper.

</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Eq_SlogLevel"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/log/slog/#t-Level" title="text/log/slog.Level">Level</a></code> <span class="doc-inst-meta">Implicit · <code>text/log/slog.Eq_SlogLevel</code></span><div class="doc-child-prose">Eq instance for SlogLevel.</div></li>
</ul>
