# data/sql

Pure typed SQL values, NULLs, named parameters, isolation levels, column metadata, errors and checked row scanners.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/sql</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/sql/source/">View source</a><a href="/packages/search/?q=%2Bdata/sql">Search module</a><a href="/reference-sources/data/sql.cinch" download="sql.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](bool.md), [data/bytes](bytes.md), [data/list](list.md), [data/machine](machine.md), [data/nat](nat.md), [data/option](option.md), [data/result](result.md), [data/string](string.md), [relation/eq](../relation/eq.md), [text/show](../text/show.md).

<details class="doc-notes"><summary>Module notes</summary>

Pure SQL value model, column metadata, transaction options, named
parameters, structured errors, and typed row scanning.

Values are represented explicitly by `SqlValue`, avoiding untyped pointer
reflection. Nullable columns decode directly to `Option` through the
`scan-null-*` family, and every scanning or bounds failure produces a named
`SqlError` value. Byte buffers returned from `scan-bytes` are freshly copied
so callers cannot alias or mutate an immutable `SqlRow`.

</details>

<details class="doc-synopsis"><summary>Synopsis (77 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-ColumnType">ColumnType</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ColumnType</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-ExecResult">ExecResult</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ExecResult</strong></code></li><li><a class="syn-name" href="#t-Isolation">Isolation</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Isolation</strong></code></li><li><a class="syn-name" href="#t-NamedArg">NamedArg</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">NamedArg</strong></code></li><li><a class="syn-name" href="#t-Row">Row</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Row</strong></code></li><li><a class="syn-name" href="#t-TxOptions">TxOptions</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TxOptions</strong></code></li><li><a class="syn-name" href="#t-Value">Value</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Value</strong></code></li><li><a class="syn-name" href="#v-arg">arg</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">arg</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-NamedArg" title="data/sql.NamedArg">NamedArg</a></code></li><li><a class="syn-name" href="#v-arg-name">arg-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">arg-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-NamedArg" title="data/sql.NamedArg">NamedArg</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-arg-value">arg-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">arg-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-NamedArg" title="data/sql.NamedArg">NamedArg</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a></code></li><li><a class="syn-name" href="#v-column-database-type-name">column-database-type-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">column-database-type-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ColumnType" title="data/sql.ColumnType">ColumnType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-column-decimal-size">column-decimal-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">column-decimal-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ColumnType" title="data/sql.ColumnType">ColumnType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code></li><li><a class="syn-name" href="#v-column-length">column-length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">column-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ColumnType" title="data/sql.ColumnType">ColumnType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-column-name">column-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">column-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ColumnType" title="data/sql.ColumnType">ColumnType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-column-nullable">column-nullable</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">column-nullable</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ColumnType" title="data/sql.ColumnType">ColumnType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-column-precision">column-precision</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">column-precision</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ColumnType" title="data/sql.ColumnType">ColumnType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-column-scale">column-scale</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">column-scale</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ColumnType" title="data/sql.ColumnType">ColumnType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-column-type">column-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">column-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ColumnType" title="data/sql.ColumnType">ColumnType</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-exec-result">exec-result</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">exec-result</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ExecResult" title="data/sql.ExecResult">ExecResult</a></code></li><li><a class="syn-name" href="#v-exec-result-no-rows">exec-result-no-rows</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">exec-result-no-rows</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ExecResult" title="data/sql.ExecResult">ExecResult</a></code></li><li><a class="syn-name" href="#v-isolation-name">isolation-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">isolation-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Isolation" title="data/sql.Isolation">Isolation</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-last-insert-id">last-insert-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">last-insert-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ExecResult" title="data/sql.ExecResult">ExecResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-named">named</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">named</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-NamedArg" title="data/sql.NamedArg">NamedArg</a></code></li><li><a class="syn-name" href="#v-row">row</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">row</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a></code></li><li><a class="syn-name" href="#v-row-column-index">row-column-index</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">row-column-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-row-columns">row-columns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">row-columns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-row-get">row-get</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">row-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a></code></li><li><a class="syn-name" href="#v-row-get-by-name">row-get-by-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">row-get-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a></code></li><li><a class="syn-name" href="#v-row-len">row-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">row-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-row-values">row-values</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">row-values</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a></code></li><li><a class="syn-name" href="#v-rows-affected">rows-affected</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rows-affected</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ExecResult" title="data/sql.ExecResult">ExecResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-scan-bool">scan-bool</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-scan-bool-by-name">scan-bool-by-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-bool-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-scan-bytes">scan-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-scan-bytes-by-name">scan-bytes-by-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-bytes-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-scan-f64">scan-f64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-f64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code></li><li><a class="syn-name" href="#v-scan-f64-by-name">scan-f64-by-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-f64-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code></li><li><a class="syn-name" href="#v-scan-i64">scan-i64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-i64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-scan-i64-by-name">scan-i64-by-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-i64-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-scan-null-bool">scan-null-bool</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-null-bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>)</code></li><li><a class="syn-name" href="#v-scan-null-bool-by-name">scan-null-bool-by-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-null-bool-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>)</code></li><li><a class="syn-name" href="#v-scan-null-bytes">scan-null-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-null-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-scan-null-bytes-by-name">scan-null-bytes-by-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-null-bytes-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-scan-null-f64">scan-null-f64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-null-f64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>)</code></li><li><a class="syn-name" href="#v-scan-null-f64-by-name">scan-null-f64-by-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-null-f64-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>)</code></li><li><a class="syn-name" href="#v-scan-null-i64">scan-null-i64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-null-i64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code></li><li><a class="syn-name" href="#v-scan-null-i64-by-name">scan-null-i64-by-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-null-i64-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code></li><li><a class="syn-name" href="#v-scan-null-string">scan-null-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-null-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code></li><li><a class="syn-name" href="#v-scan-null-string-by-name">scan-null-string-by-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-null-string-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code></li><li><a class="syn-name" href="#v-scan-null-timestamp">scan-null-timestamp</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-null-timestamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code></li><li><a class="syn-name" href="#v-scan-null-timestamp-by-name">scan-null-timestamp-by-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-null-timestamp-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code></li><li><a class="syn-name" href="#v-scan-string">scan-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-scan-string-by-name">scan-string-by-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-string-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-scan-timestamp">scan-timestamp</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-timestamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-scan-timestamp-by-name">scan-timestamp-by-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-timestamp-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-tx-isolation">tx-isolation</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tx-isolation</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-TxOptions" title="data/sql.TxOptions">TxOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Isolation" title="data/sql.Isolation">Isolation</a></code></li><li><a class="syn-name" href="#v-tx-options">tx-options</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tx-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Isolation" title="data/sql.Isolation">Isolation</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-TxOptions" title="data/sql.TxOptions">TxOptions</a></code></li><li><a class="syn-name" href="#v-tx-options-default">tx-options-default</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tx-options-default</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-TxOptions" title="data/sql.TxOptions">TxOptions</a></code></li><li><a class="syn-name" href="#v-tx-read-only">tx-read-only</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tx-read-only</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-TxOptions" title="data/sql.TxOptions">TxOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-value-as-bool">value-as-bool</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-as-bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-value-as-bytes">value-as-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-as-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-value-as-f64">value-as-f64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-as-f64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code></li><li><a class="syn-name" href="#v-value-as-i64">value-as-i64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-as-i64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-value-as-null-bool">value-as-null-bool</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-as-null-bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>)</code></li><li><a class="syn-name" href="#v-value-as-null-bytes">value-as-null-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-as-null-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-value-as-null-f64">value-as-null-f64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-as-null-f64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>)</code></li><li><a class="syn-name" href="#v-value-as-null-i64">value-as-null-i64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-as-null-i64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code></li><li><a class="syn-name" href="#v-value-as-null-string">value-as-null-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-as-null-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code></li><li><a class="syn-name" href="#v-value-as-null-timestamp">value-as-null-timestamp</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-as-null-timestamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code></li><li><a class="syn-name" href="#v-value-as-string">value-as-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-as-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-value-as-timestamp">value-as-timestamp</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-as-timestamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-value-eq">value-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-value-is-null">value-is-null</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-is-null</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-value-show">value-show</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-show</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-value-type-name">value-type-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-type-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-ColumnType">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ColumnType</strong></code><span class="doc-sig-links"><a href="#t-ColumnType" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L97" title="View source at line 97">Source</a></span></div>
<div class="doc-body">

Metadata describing a single column in a query result set.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MkSqlColumnType"><code><strong class="tok-constructor">MkSqlColumnType</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ColumnType" title="data/sql.ColumnType">ColumnType</a></code><div class="doc-child-prose">Column name, database type name, optional nullability, optional length, optional precision, and optional scale.</div></li></ul></div>
<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ColumnType" title="data/sql.ColumnType">ColumnType</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/sql/#instances">data/sql</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L107" title="View source at line 107">Source</a></span></div>
<div class="doc-body">

Named SQL, pooling, driver, and row-scanning errors.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ErrNoRows"><code><strong class="tok-constructor">ErrNoRows</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a></code><div class="doc-child-prose">A single-row query returned an empty result set.</div></li><li id="k-ErrTxDone"><code><strong class="tok-constructor">ErrTxDone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a></code><div class="doc-child-prose">An operation was attempted on a transaction that was already committed or rolled back.</div></li><li id="k-ErrConnDone"><code><strong class="tok-constructor">ErrConnDone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a></code><div class="doc-child-prose">An operation was attempted on a connection that has already been closed or returned.</div></li><li id="k-ErrPoolClosed"><code><strong class="tok-constructor">ErrPoolClosed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a></code><div class="doc-child-prose">An operation was attempted on a closed database connection pool.</div></li><li id="k-ErrBadConn"><code><strong class="tok-constructor">ErrBadConn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a></code><div class="doc-child-prose">The driver reported a broken connection eligible for transparent retry.</div></li><li id="k-ErrDriver"><code><strong class="tok-constructor">ErrDriver</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a></code><div class="doc-child-prose">A driver-specific error with its diagnostic message.</div></li><li id="k-ErrScan"><code><strong class="tok-constructor">ErrScan</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a></code><div class="doc-child-prose">A row-scanning error with its diagnostic message.</div></li><li id="k-ErrTypeMismatch"><code><strong class="tok-constructor">ErrTypeMismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a></code><div class="doc-child-prose">A typed scanner expected one SQL type name but encountered another.</div></li><li id="k-ErrColumnOutOfRange"><code><strong class="tok-constructor">ErrColumnOutOfRange</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a></code><div class="doc-child-prose">A column index exceeded the row width (requested index and column count).</div></li><li id="k-ErrSkip"><code><strong class="tok-constructor">ErrSkip</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a></code><div class="doc-child-prose">A driver declined a fast path and asked the pool to fall back to prepare and execute.</div></li></ul></div>
<details class="doc-instances"><summary>Instances (2)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/sql/#instances">data/sql</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/show/#c-Show" title="text/show.Show">Show</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/sql/#instances">data/sql</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-ExecResult">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ExecResult</strong></code><span class="doc-sig-links"><a href="#t-ExecResult" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L102" title="View source at line 102">Source</a></span></div>
<div class="doc-body">

Summary returned by a statement execution that does not yield rows.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MkSqlExecResult"><code><strong class="tok-constructor">MkSqlExecResult</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ExecResult" title="data/sql.ExecResult">ExecResult</a></code><div class="doc-child-prose">Optional generated insert identifier and optional count of affected rows.</div></li></ul></div>
<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ExecResult" title="data/sql.ExecResult">ExecResult</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/sql/#instances">data/sql</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-Isolation">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Isolation</strong></code><span class="doc-sig-links"><a href="#t-Isolation" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L73" title="View source at line 73">Source</a></span></div>
<div class="doc-body">

Transaction isolation level requested when beginning a transaction.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Default"><code><strong class="tok-constructor">Default</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Isolation" title="data/sql.Isolation">Isolation</a></code><div class="doc-child-prose">Use the driver or database default isolation level.</div></li><li id="k-ReadUncommitted"><code><strong class="tok-constructor">ReadUncommitted</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Isolation" title="data/sql.Isolation">Isolation</a></code><div class="doc-child-prose">Allow dirty reads of uncommitted changes.</div></li><li id="k-ReadCommitted"><code><strong class="tok-constructor">ReadCommitted</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Isolation" title="data/sql.Isolation">Isolation</a></code><div class="doc-child-prose">Only read committed data.</div></li><li id="k-WriteCommitted"><code><strong class="tok-constructor">WriteCommitted</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Isolation" title="data/sql.Isolation">Isolation</a></code><div class="doc-child-prose">Prevent dirty writes while permitting non-repeatable reads.</div></li><li id="k-RepeatableRead"><code><strong class="tok-constructor">RepeatableRead</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Isolation" title="data/sql.Isolation">Isolation</a></code><div class="doc-child-prose">Repeated reads within the transaction observe consistent values.</div></li><li id="k-Snapshot"><code><strong class="tok-constructor">Snapshot</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Isolation" title="data/sql.Isolation">Isolation</a></code><div class="doc-child-prose">Reads observe a consistent point-in-time snapshot.</div></li><li id="k-Serializable"><code><strong class="tok-constructor">Serializable</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Isolation" title="data/sql.Isolation">Isolation</a></code><div class="doc-child-prose">Full serializable isolation.</div></li><li id="k-Linearizable"><code><strong class="tok-constructor">Linearizable</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Isolation" title="data/sql.Isolation">Isolation</a></code><div class="doc-child-prose">Strict linearizable consistency.</div></li></ul></div>
<details class="doc-instances"><summary>Instances (2)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Isolation" title="data/sql.Isolation">Isolation</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/sql/#instances">data/sql</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/show/#c-Show" title="text/show.Show">Show</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Isolation" title="data/sql.Isolation">Isolation</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/sql/#instances">data/sql</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-NamedArg">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">NamedArg</strong></code><span class="doc-sig-links"><a href="#t-NamedArg" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L66" title="View source at line 66">Source</a></span></div>
<div class="doc-body">

A query parameter bound either by ordinal position or by explicit name.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Positional"><code><strong class="tok-constructor">Positional</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-NamedArg" title="data/sql.NamedArg">NamedArg</a></code><div class="doc-child-prose">Positional parameter bound in argument list order.</div></li><li id="k-Named"><code><strong class="tok-constructor">Named</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-NamedArg" title="data/sql.NamedArg">NamedArg</a></code><div class="doc-child-prose">Named parameter bound to the matching placeholder name without prefix.</div></li></ul></div>
<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-NamedArg" title="data/sql.NamedArg">NamedArg</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/sql/#instances">data/sql</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-Row">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Row</strong></code><span class="doc-sig-links"><a href="#t-Row" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L130" title="View source at line 130">Source</a></span></div>
<div class="doc-body">

An immutable materialized result row pairing column names with typed values.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MkSqlRow"><code><strong class="tok-constructor">MkSqlRow</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a></code><div class="doc-child-prose">Column names and corresponding typed cell values.</div></li></ul></div>
<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/sql/#instances">data/sql</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-TxOptions">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TxOptions</strong></code><span class="doc-sig-links"><a href="#t-TxOptions" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L92" title="View source at line 92">Source</a></span></div>
<div class="doc-body">

Options configuring a new database transaction.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MkSqlTxOptions"><code><strong class="tok-constructor">MkSqlTxOptions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Isolation" title="data/sql.Isolation">Isolation</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-TxOptions" title="data/sql.TxOptions">TxOptions</a></code><div class="doc-child-prose">Isolation level and read-only flag.</div></li></ul></div>
<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-TxOptions" title="data/sql.TxOptions">TxOptions</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/sql/#instances">data/sql</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-Value">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Value</strong></code><span class="doc-sig-links"><a href="#t-Value" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L49" title="View source at line 49">Source</a></span></div>
<div class="doc-body">

A typed SQL scalar value carried by query parameters and result rows.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SqlNull"><code><strong class="tok-constructor">SqlNull</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a></code><div class="doc-child-prose">SQL NULL.</div></li><li id="k-SqlBool"><code><strong class="tok-constructor">SqlBool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a></code><div class="doc-child-prose">SQL boolean value.</div></li><li id="k-SqlInt"><code><strong class="tok-constructor">SqlInt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a></code><div class="doc-child-prose">SQL 64-bit signed integer value.</div></li><li id="k-SqlFloat"><code><strong class="tok-constructor">SqlFloat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a></code><div class="doc-child-prose">SQL 64-bit IEEE-754 floating-point value.</div></li><li id="k-SqlString"><code><strong class="tok-constructor">SqlString</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a></code><div class="doc-child-prose">SQL UTF-8 text value.</div></li><li id="k-SqlBytes"><code><strong class="tok-constructor">SqlBytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a></code><div class="doc-child-prose">SQL binary blob value.</div></li><li id="k-SqlTimestamp"><code><strong class="tok-constructor">SqlTimestamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a></code><div class="doc-child-prose">SQL timestamp stored as signed Unix nanoseconds since the epoch.</div></li></ul></div>
<details class="doc-instances"><summary>Instances (2)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/sql/#instances">data/sql</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/show/#c-Show" title="text/show.Show">Show</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/sql/#instances">data/sql</a></span></li></ul></details>
</div>
</article>

# Values

<article class="doc-entry" id="v-arg">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">arg</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-NamedArg" title="data/sql.NamedArg">NamedArg</a></code><span class="doc-sig-links"><a href="#v-arg" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L252" title="View source at line 252">Source</a></span></div>
<div class="doc-body">

Construct a positional query argument.

</div>
</article>

<article class="doc-entry" id="v-arg-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">arg-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-NamedArg" title="data/sql.NamedArg">NamedArg</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-arg-name" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L260" title="View source at line 260">Source</a></span></div>
<div class="doc-body">

Return the explicit parameter name, or `None` for positional arguments.

</div>
</article>

<article class="doc-entry" id="v-arg-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">arg-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-NamedArg" title="data/sql.NamedArg">NamedArg</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a></code><span class="doc-sig-links"><a href="#v-arg-value" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L266" title="View source at line 266">Source</a></span></div>
<div class="doc-body">

Extract the underlying `SqlValue` from a query argument.

</div>
</article>

<article class="doc-entry" id="v-column-database-type-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">column-database-type-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ColumnType" title="data/sql.ColumnType">ColumnType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-column-database-type-name" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L352" title="View source at line 352">Source</a></span></div>
<div class="doc-body">

Return the database system type name (empty when unsupported).

</div>
</article>

<article class="doc-entry" id="v-column-decimal-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">column-decimal-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ColumnType" title="data/sql.ColumnType">ColumnType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code><span class="doc-sig-links"><a href="#v-column-decimal-size" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L377" title="View source at line 377">Source</a></span></div>
<div class="doc-body">

Return `(precision, scale)` when both decimal size attributes are available.

</div>
</article>

<article class="doc-entry" id="v-column-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">column-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ColumnType" title="data/sql.ColumnType">ColumnType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-column-length" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L362" title="View source at line 362">Source</a></span></div>
<div class="doc-body">

Return the declared length for variable-length column types, when known.

</div>
</article>

<article class="doc-entry" id="v-column-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">column-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ColumnType" title="data/sql.ColumnType">ColumnType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-column-name" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L347" title="View source at line 347">Source</a></span></div>
<div class="doc-body">

Return the column name or alias.

</div>
</article>

<article class="doc-entry" id="v-column-nullable">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">column-nullable</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ColumnType" title="data/sql.ColumnType">ColumnType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-column-nullable" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L357" title="View source at line 357">Source</a></span></div>
<div class="doc-body">

Report whether the column may contain NULL, when known by the driver.

</div>
</article>

<article class="doc-entry" id="v-column-precision">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">column-precision</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ColumnType" title="data/sql.ColumnType">ColumnType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-column-precision" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L367" title="View source at line 367">Source</a></span></div>
<div class="doc-body">

Return the decimal precision, when applicable and known.

</div>
</article>

<article class="doc-entry" id="v-column-scale">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">column-scale</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ColumnType" title="data/sql.ColumnType">ColumnType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-column-scale" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L372" title="View source at line 372">Source</a></span></div>
<div class="doc-body">

Return the decimal scale, when applicable and known.

</div>
</article>

<article class="doc-entry" id="v-column-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">column-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ColumnType" title="data/sql.ColumnType">ColumnType</a></code><span class="doc-sig-links"><a href="#v-column-type" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L342" title="View source at line 342">Source</a></span></div>
<div class="doc-body">

Construct column metadata.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L429" title="View source at line 429">Source</a></span></div>
<div class="doc-body">

Format a `SqlError` as a human-readable diagnostic message.

</div>
</article>

<article class="doc-entry" id="v-exec-result">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">exec-result</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ExecResult" title="data/sql.ExecResult">ExecResult</a></code><span class="doc-sig-links"><a href="#v-exec-result" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L405" title="View source at line 405">Source</a></span></div>
<div class="doc-body">

Construct a statement execution summary.

</div>
</article>

<article class="doc-entry" id="v-exec-result-no-rows">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">exec-result-no-rows</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ExecResult" title="data/sql.ExecResult">ExecResult</a></code><span class="doc-sig-links"><a href="#v-exec-result-no-rows" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L409" title="View source at line 409">Source</a></span></div>
<div class="doc-body">

Execution summary for statements (such as DDL) reporting neither an insert ID nor affected row count.

</div>
</article>

<article class="doc-entry" id="v-isolation-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">isolation-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Isolation" title="data/sql.Isolation">Isolation</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-isolation-name" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L284" title="View source at line 284">Source</a></span></div>
<div class="doc-body">

Human-readable name for a transaction isolation level.

</div>
</article>

<article class="doc-entry" id="v-last-insert-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">last-insert-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ExecResult" title="data/sql.ExecResult">ExecResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-last-insert-id" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L413" title="View source at line 413">Source</a></span></div>
<div class="doc-body">

Return the generated insert identifier, if reported by the driver.

</div>
</article>

<article class="doc-entry" id="v-named">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">named</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-NamedArg" title="data/sql.NamedArg">NamedArg</a></code><span class="doc-sig-links"><a href="#v-named" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L256" title="View source at line 256">Source</a></span></div>
<div class="doc-body">

Construct a named query argument.

</div>
</article>

<article class="doc-entry" id="v-row">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">row</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a></code><span class="doc-sig-links"><a href="#v-row" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L473" title="View source at line 473">Source</a></span></div>
<div class="doc-body">

Construct an immutable `SqlRow` from column names and cell values.

</div>
</article>

<article class="doc-entry" id="v-row-column-index">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">row-column-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-row-column-index" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L510" title="View source at line 510">Source</a></span></div>
<div class="doc-body">

Return the zero-based index of the first column with the given name.

</div>
</article>

<article class="doc-entry" id="v-row-columns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">row-columns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-row-columns" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L477" title="View source at line 477">Source</a></span></div>
<div class="doc-body">

Return the column names of a row.

</div>
</article>

<article class="doc-entry" id="v-row-get">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">row-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a></code><span class="doc-sig-links"><a href="#v-row-get" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L515" title="View source at line 515">Source</a></span></div>
<div class="doc-body">

Retrieve the cell value at zero-based column index `idx`, or `SqlErrColumnOutOfRange`.

</div>
</article>

<article class="doc-entry" id="v-row-get-by-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">row-get-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a></code><span class="doc-sig-links"><a href="#v-row-get-by-name" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L522" title="View source at line 522">Source</a></span></div>
<div class="doc-body">

Retrieve the cell value for the first column matching `name`.

</div>
</article>

<article class="doc-entry" id="v-row-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">row-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-row-len" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L493" title="View source at line 493">Source</a></span></div>
<div class="doc-body">

Return the number of values in a row.

</div>
</article>

<article class="doc-entry" id="v-row-values">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">row-values</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a></code><span class="doc-sig-links"><a href="#v-row-values" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L482" title="View source at line 482">Source</a></span></div>
<div class="doc-body">

Return the raw typed cell values of a row.

</div>
</article>

<article class="doc-entry" id="v-rows-affected">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rows-affected</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ExecResult" title="data/sql.ExecResult">ExecResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-rows-affected" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L418" title="View source at line 418">Source</a></span></div>
<div class="doc-body">

Return the number of rows affected, if reported by the driver.

</div>
</article>

<article class="doc-entry" id="v-scan-bool">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-scan-bool" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L633" title="View source at line 633">Source</a></span></div>
<div class="doc-body">

Scan a non-null `Bool` column at index `idx`.

</div>
</article>

<article class="doc-entry" id="v-scan-bool-by-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-bool-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-scan-bool-by-name" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L705" title="View source at line 705">Source</a></span></div>
<div class="doc-body">

Scan a non-null `Bool` column by column name.

</div>
</article>

<article class="doc-entry" id="v-scan-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-scan-bytes" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L645" title="View source at line 645">Source</a></span></div>
<div class="doc-body">

Scan a non-null `Bytes` column at index `idx`, returning a fresh copy.

</div>
</article>

<article class="doc-entry" id="v-scan-bytes-by-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-bytes-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-scan-bytes-by-name" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L717" title="View source at line 717">Source</a></span></div>
<div class="doc-body">

Scan a non-null `Bytes` column by column name, returning a fresh copy.

</div>
</article>

<article class="doc-entry" id="v-scan-f64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-f64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code><span class="doc-sig-links"><a href="#v-scan-f64" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L627" title="View source at line 627">Source</a></span></div>
<div class="doc-body">

Scan a non-null `F64` column at index `idx`.

</div>
</article>

<article class="doc-entry" id="v-scan-f64-by-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-f64-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code><span class="doc-sig-links"><a href="#v-scan-f64-by-name" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L699" title="View source at line 699">Source</a></span></div>
<div class="doc-body">

Scan a non-null `F64` column by column name.

</div>
</article>

<article class="doc-entry" id="v-scan-i64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-i64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-scan-i64" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L621" title="View source at line 621">Source</a></span></div>
<div class="doc-body">

Scan a non-null `I64` column at index `idx`.

</div>
</article>

<article class="doc-entry" id="v-scan-i64-by-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-i64-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-scan-i64-by-name" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L693" title="View source at line 693">Source</a></span></div>
<div class="doc-body">

Scan a non-null `I64` column by column name.

</div>
</article>

<article class="doc-entry" id="v-scan-null-bool">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-null-bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>)</code><span class="doc-sig-links"><a href="#v-scan-null-bool" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L669" title="View source at line 669">Source</a></span></div>
<div class="doc-body">

Scan a nullable `Bool` column at index `idx`.

</div>
</article>

<article class="doc-entry" id="v-scan-null-bool-by-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-null-bool-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>)</code><span class="doc-sig-links"><a href="#v-scan-null-bool-by-name" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L741" title="View source at line 741">Source</a></span></div>
<div class="doc-body">

Scan a nullable `Bool` column by column name.

</div>
</article>

<article class="doc-entry" id="v-scan-null-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-null-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-scan-null-bytes" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L681" title="View source at line 681">Source</a></span></div>
<div class="doc-body">

Scan a nullable `Bytes` column at index `idx`, returning a fresh copy when present.

</div>
</article>

<article class="doc-entry" id="v-scan-null-bytes-by-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-null-bytes-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-scan-null-bytes-by-name" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L753" title="View source at line 753">Source</a></span></div>
<div class="doc-body">

Scan a nullable `Bytes` column by column name, returning a fresh copy when present.

</div>
</article>

<article class="doc-entry" id="v-scan-null-f64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-null-f64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>)</code><span class="doc-sig-links"><a href="#v-scan-null-f64" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L663" title="View source at line 663">Source</a></span></div>
<div class="doc-body">

Scan a nullable `F64` column at index `idx`.

</div>
</article>

<article class="doc-entry" id="v-scan-null-f64-by-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-null-f64-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>)</code><span class="doc-sig-links"><a href="#v-scan-null-f64-by-name" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L735" title="View source at line 735">Source</a></span></div>
<div class="doc-body">

Scan a nullable `F64` column by column name.

</div>
</article>

<article class="doc-entry" id="v-scan-null-i64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-null-i64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code><span class="doc-sig-links"><a href="#v-scan-null-i64" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L657" title="View source at line 657">Source</a></span></div>
<div class="doc-body">

Scan a nullable `I64` column at index `idx`.

</div>
</article>

<article class="doc-entry" id="v-scan-null-i64-by-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-null-i64-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code><span class="doc-sig-links"><a href="#v-scan-null-i64-by-name" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L729" title="View source at line 729">Source</a></span></div>
<div class="doc-body">

Scan a nullable `I64` column by column name.

</div>
</article>

<article class="doc-entry" id="v-scan-null-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-null-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code><span class="doc-sig-links"><a href="#v-scan-null-string" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L675" title="View source at line 675">Source</a></span></div>
<div class="doc-body">

Scan a nullable `String` column at index `idx`.

</div>
</article>

<article class="doc-entry" id="v-scan-null-string-by-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-null-string-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code><span class="doc-sig-links"><a href="#v-scan-null-string-by-name" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L747" title="View source at line 747">Source</a></span></div>
<div class="doc-body">

Scan a nullable `String` column by column name.

</div>
</article>

<article class="doc-entry" id="v-scan-null-timestamp">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-null-timestamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code><span class="doc-sig-links"><a href="#v-scan-null-timestamp" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L687" title="View source at line 687">Source</a></span></div>
<div class="doc-body">

Scan a nullable timestamp (`I64` Unix nanoseconds) column at index `idx`.

</div>
</article>

<article class="doc-entry" id="v-scan-null-timestamp-by-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-null-timestamp-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code><span class="doc-sig-links"><a href="#v-scan-null-timestamp-by-name" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L759" title="View source at line 759">Source</a></span></div>
<div class="doc-body">

Scan a nullable timestamp (`I64` Unix nanoseconds) column by column name.

</div>
</article>

<article class="doc-entry" id="v-scan-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-scan-string" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L639" title="View source at line 639">Source</a></span></div>
<div class="doc-body">

Scan a non-null `String` column at index `idx`.

</div>
</article>

<article class="doc-entry" id="v-scan-string-by-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-string-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-scan-string-by-name" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L711" title="View source at line 711">Source</a></span></div>
<div class="doc-body">

Scan a non-null `String` column by column name.

</div>
</article>

<article class="doc-entry" id="v-scan-timestamp">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-timestamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-scan-timestamp" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L651" title="View source at line 651">Source</a></span></div>
<div class="doc-body">

Scan a non-null timestamp (`I64` Unix nanoseconds) column at index `idx`.

</div>
</article>

<article class="doc-entry" id="v-scan-timestamp-by-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-timestamp-by-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-scan-timestamp-by-name" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L723" title="View source at line 723">Source</a></span></div>
<div class="doc-body">

Scan a non-null timestamp (`I64` Unix nanoseconds) column by column name.

</div>
</article>

<article class="doc-entry" id="v-tx-isolation">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tx-isolation</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-TxOptions" title="data/sql.TxOptions">TxOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Isolation" title="data/sql.Isolation">Isolation</a></code><span class="doc-sig-links"><a href="#v-tx-isolation" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L326" title="View source at line 326">Source</a></span></div>
<div class="doc-body">

Read the isolation level from transaction options.

</div>
</article>

<article class="doc-entry" id="v-tx-options">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tx-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Isolation" title="data/sql.Isolation">Isolation</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-TxOptions" title="data/sql.TxOptions">TxOptions</a></code><span class="doc-sig-links"><a href="#v-tx-options" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L322" title="View source at line 322">Source</a></span></div>
<div class="doc-body">

Construct transaction options with an isolation level and read-only flag.

</div>
</article>

<article class="doc-entry" id="v-tx-options-default">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tx-options-default</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-TxOptions" title="data/sql.TxOptions">TxOptions</a></code><span class="doc-sig-links"><a href="#v-tx-options-default" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L318" title="View source at line 318">Source</a></span></div>
<div class="doc-body">

Default transaction options: default isolation level and read-write access.

</div>
</article>

<article class="doc-entry" id="v-tx-read-only">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tx-read-only</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-TxOptions" title="data/sql.TxOptions">TxOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-tx-read-only" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L331" title="View source at line 331">Source</a></span></div>
<div class="doc-body">

Read whether transaction options request a read-only transaction.

</div>
</article>

<article class="doc-entry" id="v-value-as-bool">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-as-bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-value-as-bool" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L555" title="View source at line 555">Source</a></span></div>
<div class="doc-body">

Decode a non-null `SqlBool` into a `Bool`.

</div>
</article>

<article class="doc-entry" id="v-value-as-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-as-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-value-as-bytes" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L567" title="View source at line 567">Source</a></span></div>
<div class="doc-body">

Decode a non-null `SqlBytes` into a fresh copy of its `Bytes`.

</div>
</article>

<article class="doc-entry" id="v-value-as-f64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-as-f64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code><span class="doc-sig-links"><a href="#v-value-as-f64" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L549" title="View source at line 549">Source</a></span></div>
<div class="doc-body">

Decode a non-null `SqlFloat` into an `F64`.

</div>
</article>

<article class="doc-entry" id="v-value-as-i64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-as-i64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-value-as-i64" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L543" title="View source at line 543">Source</a></span></div>
<div class="doc-body">

Decode a non-null `SqlInt` into an `I64`.

</div>
</article>

<article class="doc-entry" id="v-value-as-null-bool">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-as-null-bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>)</code><span class="doc-sig-links"><a href="#v-value-as-null-bool" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L593" title="View source at line 593">Source</a></span></div>
<div class="doc-body">

Decode a nullable `SqlBool` into `Option Bool`.

</div>
</article>

<article class="doc-entry" id="v-value-as-null-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-as-null-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-value-as-null-bytes" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L607" title="View source at line 607">Source</a></span></div>
<div class="doc-body">

Decode a nullable `SqlBytes` into `Option Bytes`, copying non-null buffers.

</div>
</article>

<article class="doc-entry" id="v-value-as-null-f64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-as-null-f64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>)</code><span class="doc-sig-links"><a href="#v-value-as-null-f64" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L586" title="View source at line 586">Source</a></span></div>
<div class="doc-body">

Decode a nullable `SqlFloat` into `Option F64`.

</div>
</article>

<article class="doc-entry" id="v-value-as-null-i64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-as-null-i64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code><span class="doc-sig-links"><a href="#v-value-as-null-i64" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L579" title="View source at line 579">Source</a></span></div>
<div class="doc-body">

Decode a nullable `SqlInt` into `Option I64`.

</div>
</article>

<article class="doc-entry" id="v-value-as-null-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-as-null-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code><span class="doc-sig-links"><a href="#v-value-as-null-string" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L600" title="View source at line 600">Source</a></span></div>
<div class="doc-body">

Decode a nullable `SqlString` into `Option String`.

</div>
</article>

<article class="doc-entry" id="v-value-as-null-timestamp">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-as-null-timestamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code><span class="doc-sig-links"><a href="#v-value-as-null-timestamp" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L614" title="View source at line 614">Source</a></span></div>
<div class="doc-body">

Decode a nullable `SqlTimestamp` into `Option I64` Unix nanoseconds.

</div>
</article>

<article class="doc-entry" id="v-value-as-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-as-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-value-as-string" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L561" title="View source at line 561">Source</a></span></div>
<div class="doc-body">

Decode a non-null `SqlString` into a `String`.

</div>
</article>

<article class="doc-entry" id="v-value-as-timestamp">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-as-timestamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-value-as-timestamp" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L573" title="View source at line 573">Source</a></span></div>
<div class="doc-body">

Decode a non-null `SqlTimestamp` into Unix nanoseconds (`I64`).

</div>
</article>

<article class="doc-entry" id="v-value-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-value-eq" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L220" title="View source at line 220">Source</a></span></div>
<div class="doc-body">

Structural equality on `SqlValue`.

</div>
</article>

<article class="doc-entry" id="v-value-is-null">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-is-null</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-value-is-null" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L208" title="View source at line 208">Source</a></span></div>
<div class="doc-body">

Report whether a SQL value is `SqlNull`.

</div>
</article>

<article class="doc-entry" id="v-value-show">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-show</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-value-show" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L232" title="View source at line 232">Source</a></span></div>
<div class="doc-body">

Human-readable representation of a `SqlValue`.

</div>
</article>

<article class="doc-entry" id="v-value-type-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-type-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-value-type-name" title="Permalink">#</a><a href="/packages/stdlib/data/sql/source/#L197" title="View source at line 197">Source</a></span></div>
<div class="doc-body">

Return the canonical uppercase SQL type name for a value.

</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Eq_SqlColumnType"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ColumnType" title="data/sql.ColumnType">ColumnType</a></code> <span class="doc-inst-meta">Implicit · <code>data/sql.Eq_SqlColumnType</code></span><div class="doc-child-prose">Structural equality instance for SqlColumnType.</div></li>
<li id="i-Eq_SqlError"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a></code> <span class="doc-inst-meta">Implicit · <code>data/sql.Eq_SqlError</code></span><div class="doc-child-prose">Structural equality instance for SqlError.</div></li>
<li id="i-Eq_SqlExecResult"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-ExecResult" title="data/sql.ExecResult">ExecResult</a></code> <span class="doc-inst-meta">Implicit · <code>data/sql.Eq_SqlExecResult</code></span><div class="doc-child-prose">Structural equality instance for SqlExecResult.</div></li>
<li id="i-Eq_SqlIsolation"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Isolation" title="data/sql.Isolation">Isolation</a></code> <span class="doc-inst-meta">Implicit · <code>data/sql.Eq_SqlIsolation</code></span><div class="doc-child-prose">Structural equality instance for SqlIsolation.</div></li>
<li id="i-Eq_SqlNamedArg"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-NamedArg" title="data/sql.NamedArg">NamedArg</a></code> <span class="doc-inst-meta">Implicit · <code>data/sql.Eq_SqlNamedArg</code></span><div class="doc-child-prose">Structural equality instance for SqlNamedArg.</div></li>
<li id="i-Eq_SqlTxOptions"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-TxOptions" title="data/sql.TxOptions">TxOptions</a></code> <span class="doc-inst-meta">Implicit · <code>data/sql.Eq_SqlTxOptions</code></span><div class="doc-child-prose">Structural equality instance for SqlTxOptions.</div></li>
<li id="i-Eq_SqlValue"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a></code> <span class="doc-inst-meta">Implicit · <code>data/sql.Eq_SqlValue</code></span><div class="doc-child-prose">Structural equality instance for SqlValue.</div></li>
<li id="i-Show_SqlError"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/show/#c-Show" title="text/show.Show">Show</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Error" title="data/sql.Error">Error</a></code> <span class="doc-inst-meta">Implicit · <code>data/sql.Show_SqlError</code></span><div class="doc-child-prose">Text rendering instance for SqlError.</div></li>
<li id="i-Show_SqlIsolation"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/show/#c-Show" title="text/show.Show">Show</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Isolation" title="data/sql.Isolation">Isolation</a></code> <span class="doc-inst-meta">Implicit · <code>data/sql.Show_SqlIsolation</code></span><div class="doc-child-prose">Text rendering instance for SqlIsolation.</div></li>
<li id="i-Show_SqlValue"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/show/#c-Show" title="text/show.Show">Show</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Value" title="data/sql.Value">Value</a></code> <span class="doc-inst-meta">Implicit · <code>data/sql.Show_SqlValue</code></span><div class="doc-child-prose">Text rendering instance for SqlValue.</div></li>
<li id="i-_inst_538_1"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/#t-Row" title="data/sql.Row">Row</a></code> <span class="doc-inst-meta">Implicit · <code>data/sql._inst_538_1</code></span><div class="doc-child-prose">Structural equality instance for SqlRow.</div></li>
</ul>
