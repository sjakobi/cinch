# text/csv/record

Configurable Unicode-delimited and lossless byte CSV records, checked partial results, positions and incremental parser state.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/csv/record</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/csv/record/source/">View source</a><a href="/packages/search/?q=%2Btext/csv/record">Search module</a><a href="/reference-sources/text/csv/record.cinch" download="record.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/bytes/word](../../data/bytes/word.md), [data/char](../../data/char.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [data/wide](../../data/wide.md).

<details class="doc-notes"><summary>Module notes</summary>

Configurable CSV records with immutable reader continuations and byte-accurate positions.
Delimiters and comments are Unicode scalars. CRLF becomes LF inside records,
blank physical lines and configured comment lines are skipped. Byte records
preserve arbitrary field bytes; text records validate UTF-8. Both interfaces
preserve completed fields alongside parse errors.
Open-prefix readers distinguish a complete row from input that may continue.

</details>

<details class="doc-synopsis"><summary>Synopsis (49 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-ByteRead">ByteRead</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ByteRead</strong></code></li><li><a class="syn-name" href="#t-ByteReader">ByteReader</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ByteReader</strong></code></li><li><a class="syn-name" href="#t-ByteRecord">ByteRecord</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ByteRecord</strong></code></li><li><a class="syn-name" href="#t-ConfigError">ConfigError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ConfigError</strong></code></li><li><a class="syn-name" href="#t-FieldPolicy">FieldPolicy</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FieldPolicy</strong></code></li><li><a class="syn-name" href="#t-Options">Options</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Options</strong></code></li><li><a class="syn-name" href="#t-Read">Read</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Read</strong></code></li><li><a class="syn-name" href="#t-Reader">Reader</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Reader</strong></code></li><li><a class="syn-name" href="#t-Record">Record</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Record</strong></code></li><li><a class="syn-name" href="#t-RecordError">RecordError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RecordError</strong></code></li><li><a class="syn-name" href="#v-byte-reader">byte-reader</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteReader" title="text/csv/record.ByteReader">ByteReader</a></code></li><li><a class="syn-name" href="#v-byte-reader-at">byte-reader-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-reader-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteReader" title="text/csv/record.ByteReader">ByteReader</a></code></li><li><a class="syn-name" href="#v-byte-reader-configure">byte-reader-configure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-reader-configure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteReader" title="text/csv/record.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteReader" title="text/csv/record.ByteReader">ByteReader</a></code></li><li><a class="syn-name" href="#v-byte-reader-input-offset">byte-reader-input-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-reader-input-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteReader" title="text/csv/record.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-byte-reader-next-line">byte-reader-next-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-reader-next-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteReader" title="text/csv/record.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-byte-reader-options">byte-reader-options</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-reader-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteReader" title="text/csv/record.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a></code></li><li><a class="syn-name" href="#v-byte-reader-read">byte-reader-read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-reader-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteReader" title="text/csv/record.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteRead" title="text/csv/record.ByteRead">ByteRead</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteReader" title="text/csv/record.ByteReader">ByteReader</a>)</code></li><li><a class="syn-name" href="#v-byte-reader-read-all">byte-reader-read-all</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-reader-read-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteReader" title="text/csv/record.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-RecordError" title="text/csv/record.RecordError">RecordError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteRecord" title="text/csv/record.ByteRecord">ByteRecord</a>)</code></li><li><a class="syn-name" href="#v-byte-record-field-position">byte-record-field-position</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-record-field-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteRecord" title="text/csv/record.ByteRecord">ByteRecord</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code></li><li><a class="syn-name" href="#v-byte-record-fields">byte-record-fields</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-record-fields</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteRecord" title="text/csv/record.ByteRecord">ByteRecord</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-byte-record-start-line">byte-record-start-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-record-start-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteRecord" title="text/csv/record.ByteRecord">ByteRecord</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-byte-record-text">byte-record-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-record-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteRecord" title="text/csv/record.ByteRecord">ByteRecord</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Record" title="text/csv/record.Record">Record</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-RecordError" title="text/csv/record.RecordError">RecordError</a>)</code></li><li><a class="syn-name" href="#v-config-error-message">config-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ConfigError" title="text/csv/record.ConfigError">ConfigError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-default-options">default-options</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">default-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a></code></li><li><a class="syn-name" href="#v-error-column">error-column</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-column</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-RecordError" title="text/csv/record.RecordError">RecordError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-error-line">error-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-RecordError" title="text/csv/record.RecordError">RecordError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-options">options</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-FieldPolicy" title="text/csv/record.FieldPolicy">FieldPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ConfigError" title="text/csv/record.ConfigError">ConfigError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a></code></li><li><a class="syn-name" href="#v-options-comment">options-comment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">options-comment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code></li><li><a class="syn-name" href="#v-options-delimiter">options-delimiter</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">options-delimiter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code></li><li><a class="syn-name" href="#v-options-field-policy">options-field-policy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">options-field-policy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-FieldPolicy" title="text/csv/record.FieldPolicy">FieldPolicy</a></code></li><li><a class="syn-name" href="#v-options-lazy-quotes">options-lazy-quotes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">options-lazy-quotes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-options-trim-leading-space">options-trim-leading-space</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">options-trim-leading-space</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-reader">reader</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Reader" title="text/csv/record.Reader">Reader</a></code></li><li><a class="syn-name" href="#v-reader-at">reader-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reader-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Reader" title="text/csv/record.Reader">Reader</a></code></li><li><a class="syn-name" href="#v-reader-configure">reader-configure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reader-configure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Reader" title="text/csv/record.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Reader" title="text/csv/record.Reader">Reader</a></code></li><li><a class="syn-name" href="#v-reader-input-offset">reader-input-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reader-input-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Reader" title="text/csv/record.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-reader-next-line">reader-next-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reader-next-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Reader" title="text/csv/record.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-reader-options">reader-options</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reader-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Reader" title="text/csv/record.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a></code></li><li><a class="syn-name" href="#v-reader-read">reader-read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reader-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Reader" title="text/csv/record.Reader">Reader</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Read" title="text/csv/record.Read">Read</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Reader" title="text/csv/record.Reader">Reader</a>)</code></li><li><a class="syn-name" href="#v-reader-read-all">reader-read-all</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reader-read-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Reader" title="text/csv/record.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-RecordError" title="text/csv/record.RecordError">RecordError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Record" title="text/csv/record.Record">Record</a>)</code></li><li><a class="syn-name" href="#v-record-error-message">record-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-RecordError" title="text/csv/record.RecordError">RecordError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-record-error-start-line">record-error-start-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-error-start-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-RecordError" title="text/csv/record.RecordError">RecordError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-record-field-position">record-field-position</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-field-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Record" title="text/csv/record.Record">Record</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code></li><li><a class="syn-name" href="#v-record-fields">record-fields</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-fields</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Record" title="text/csv/record.Record">Record</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-record-start-line">record-start-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-start-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Record" title="text/csv/record.Record">Record</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-render-byte-record">render-byte-record</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">render-byte-record</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-render-byte-records">render-byte-records</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">render-byte-records</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-render-record">render-record</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">render-record</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-render-records">render-records</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">render-records</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-ByteRead">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ByteRead</strong></code><span class="doc-sig-links"><a href="#t-ByteRead" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L247" title="View source at line 247">Source</a></span></div>
<div class="doc-body">

A lossless byte reader step retains completed arbitrary-byte fields and parse errors together.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ByteEnd"><code><strong class="tok-constructor">ByteEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteRead" title="text/csv/record.ByteRead">ByteRead</a></code><div class="doc-child-prose">Closed byte input has no more records.</div></li><li id="k-ByteNeedInput"><code><strong class="tok-constructor">ByteNeedInput</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteRead" title="text/csv/record.ByteRead">ByteRead</a></code><div class="doc-child-prose">An open byte prefix may continue and needs more source input.</div></li><li id="k-ReadByteRecord"><code><strong class="tok-constructor">ReadByteRecord</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteRecord" title="text/csv/record.ByteRecord">ByteRecord</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-RecordError" title="text/csv/record.RecordError">RecordError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteRead" title="text/csv/record.ByteRead">ByteRead</a></code><div class="doc-child-prose">A complete or partial byte record with an optional quote or field-count error.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ByteReader">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ByteReader</strong></code><span class="doc-sig-links"><a href="#t-ByteReader" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L261" title="View source at line 261">Source</a></span></div>
<div class="doc-body">

An immutable lossless byte-input reader that cannot be mistaken for a validated text reader.

</div>
</article>

<article class="doc-entry" id="t-ByteRecord">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ByteRecord</strong></code><span class="doc-sig-links"><a href="#t-ByteRecord" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L118" title="View source at line 118">Source</a></span></div>
<div class="doc-body">

Immutable arbitrary-byte fields with the same original source positions as text records.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ByteRecord"><code><strong class="tok-constructor">ByteRecord</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteRecord" title="text/csv/record.ByteRecord">ByteRecord</a></code><div class="doc-child-prose">Private independently owned field buffers and their one-based byte positions.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ConfigError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ConfigError</strong></code><span class="doc-sig-links"><a href="#t-ConfigError" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L59" title="View source at line 59">Source</a></span></div>
<div class="doc-body">

Invalid delimiter/comment configuration is rejected before reading or writing.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidDelimiter"><code><strong class="tok-constructor">InvalidDelimiter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ConfigError" title="text/csv/record.ConfigError">ConfigError</a></code><div class="doc-child-prose">Delimiters cannot be NUL, quote, CR, LF or the replacement scalar.</div></li><li id="k-InvalidComment"><code><strong class="tok-constructor">InvalidComment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ConfigError" title="text/csv/record.ConfigError">ConfigError</a></code><div class="doc-child-prose">Comment markers follow the delimiter's scalar restrictions.</div></li><li id="k-DelimiterCommentCollision"><code><strong class="tok-constructor">DelimiterCommentCollision</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ConfigError" title="text/csv/record.ConfigError">ConfigError</a></code><div class="doc-child-prose">Delimiter and comment marker must differ.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-FieldPolicy">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FieldPolicy</strong></code><span class="doc-sig-links"><a href="#t-FieldPolicy" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L45" title="View source at line 45">Source</a></span></div>
<div class="doc-body">

A row's field-count rule, independent of text quoting and separators.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AnyFields"><code><strong class="tok-constructor">AnyFields</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-FieldPolicy" title="text/csv/record.FieldPolicy">FieldPolicy</a></code><div class="doc-child-prose">Accept each row's field count independently.</div></li><li id="k-InferFields"><code><strong class="tok-constructor">InferFields</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-FieldPolicy" title="text/csv/record.FieldPolicy">FieldPolicy</a></code><div class="doc-child-prose">Infer a positive count from the first row and require that count afterward.</div></li><li id="k-ExactFields"><code><strong class="tok-constructor">ExactFields</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-FieldPolicy" title="text/csv/record.FieldPolicy">FieldPolicy</a></code><div class="doc-child-prose">Require the specified count while still returning the mismatching row.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Options">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Options</strong></code><span class="doc-sig-links"><a href="#t-Options" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L54" title="View source at line 54">Source</a></span></div>
<div class="doc-body">

A validated immutable CSV dialect and parsing policy.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Options"><code><strong class="tok-constructor">Options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-FieldPolicy" title="text/csv/record.FieldPolicy">FieldPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a></code><div class="doc-child-prose">Private delimiter, optional comment, field policy, lazy-quote and leading-space flags.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Read">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Read</strong></code><span class="doc-sig-links"><a href="#t-Read" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L238" title="View source at line 238">Source</a></span></div>
<div class="doc-body">

One reader step distinguishes EOF, an unfinished open prefix and a row with optional error.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-End"><code><strong class="tok-constructor">End</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Read" title="text/csv/record.Read">Read</a></code><div class="doc-child-prose">Closed input has no more records.</div></li><li id="k-NeedInput"><code><strong class="tok-constructor">NeedInput</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Read" title="text/csv/record.Read">Read</a></code><div class="doc-child-prose">An open prefix needs more input; the returned reader stops before the unfinished row.</div></li><li id="k-ReadRecord"><code><strong class="tok-constructor">ReadRecord</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Record" title="text/csv/record.Record">Record</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-RecordError" title="text/csv/record.RecordError">RecordError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Read" title="text/csv/record.Read">Read</a></code><div class="doc-child-prose">A complete or partial row, with an optional quote or field-count error.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Reader">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Reader</strong></code><span class="doc-sig-links"><a href="#t-Reader" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L256" title="View source at line 256">Source</a></span></div>
<div class="doc-body">

Immutable in-memory reader with an original byte/line origin and explicit EOF policy.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Reader"><code><strong class="tok-constructor">Reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Reader" title="text/csv/record.Reader">Reader</a></code><div class="doc-child-prose">Private options, copied UTF-8 bytes, relative cursor, next physical line, byte origin and closed flag.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Record">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Record</strong></code><span class="doc-sig-links"><a href="#t-Record" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L113" title="View source at line 113">Source</a></span></div>
<div class="doc-body">

A row's immutable fields, original starting line and one-based byte positions.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Record"><code><strong class="tok-constructor">Record</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Record" title="text/csv/record.Record">Record</a></code><div class="doc-child-prose">Private fields and matching field-start positions in source order.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-RecordError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RecordError</strong></code><span class="doc-sig-links"><a href="#t-RecordError" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L163" title="View source at line 163">Source</a></span></div>
<div class="doc-body">

CSV row errors retain original one-based physical lines and byte columns.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-BareQuote"><code><strong class="tok-constructor">BareQuote</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-RecordError" title="text/csv/record.RecordError">RecordError</a></code><div class="doc-child-prose">Record start line, error line and column of a quote inside an unquoted field.</div></li><li id="k-Quote"><code><strong class="tok-constructor">Quote</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-RecordError" title="text/csv/record.RecordError">RecordError</a></code><div class="doc-child-prose">Record start line, error line and column of a non-escaped closing quote.</div></li><li id="k-UnclosedQuote"><code><strong class="tok-constructor">UnclosedQuote</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-RecordError" title="text/csv/record.RecordError">RecordError</a></code><div class="doc-child-prose">Record start line and the line/column reached before a quoted field could close.</div></li><li id="k-FieldCount"><code><strong class="tok-constructor">FieldCount</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-RecordError" title="text/csv/record.RecordError">RecordError</a></code><div class="doc-child-prose">Record start line, error line/column, expected count and actual count.</div></li><li id="k-FieldEncoding"><code><strong class="tok-constructor">FieldEncoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-RecordError" title="text/csv/record.RecordError">RecordError</a></code><div class="doc-child-prose">Record start line, invalid field's starting line/column and its zero-based field index.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-byte-reader">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteReader" title="text/csv/record.ByteReader">ByteReader</a></code><span class="doc-sig-links"><a href="#v-byte-reader" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L266" title="View source at line 266">Source</a></span></div>
<div class="doc-body">

Begin lossless reading of arbitrary CSV bytes, snapshotting the caller's mutable buffer.

</div>
</article>

<article class="doc-entry" id="v-byte-reader-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-reader-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteReader" title="text/csv/record.ByteReader">ByteReader</a></code><span class="doc-sig-links"><a href="#v-byte-reader-at" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L270" title="View source at line 270">Source</a></span></div>
<div class="doc-body">

Begin reading an arbitrary byte prefix with an original byte/line origin and explicit EOF status.

</div>
</article>

<article class="doc-entry" id="v-byte-reader-configure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-reader-configure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteReader" title="text/csv/record.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteReader" title="text/csv/record.ByteReader">ByteReader</a></code><span class="doc-sig-links"><a href="#v-byte-reader-configure" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L313" title="View source at line 313">Source</a></span></div>
<div class="doc-body">

Reconfigure the next lossless byte record without discarding unread bytes or changing an earlier reader.

</div>
</article>

<article class="doc-entry" id="v-byte-reader-input-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-reader-input-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteReader" title="text/csv/record.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-byte-reader-input-offset" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L274" title="View source at line 274">Source</a></span></div>
<div class="doc-body">

Observe the original input offset after the last consumed raw physical line.

</div>
</article>

<article class="doc-entry" id="v-byte-reader-next-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-reader-next-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteReader" title="text/csv/record.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-byte-reader-next-line" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L278" title="View source at line 278">Source</a></span></div>
<div class="doc-body">

Observe the next physical line in an immutable byte-reader continuation.

</div>
</article>

<article class="doc-entry" id="v-byte-reader-options">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-reader-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteReader" title="text/csv/record.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a></code><span class="doc-sig-links"><a href="#v-byte-reader-options" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L282" title="View source at line 282">Source</a></span></div>
<div class="doc-body">

Observe validated options and the field count inferred by prior byte records.

</div>
</article>

<article class="doc-entry" id="v-byte-reader-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-reader-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteReader" title="text/csv/record.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteRead" title="text/csv/record.ByteRead">ByteRead</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteReader" title="text/csv/record.ByteReader">ByteReader</a>)</code><span class="doc-sig-links"><a href="#v-byte-reader-read" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L642" title="View source at line 642">Source</a></span></div>
<div class="doc-body">

Read the next lossless byte record, retaining complete fields beside later quote/count errors.

</div>
</article>

<article class="doc-entry" id="v-byte-reader-read-all">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-reader-read-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteReader" title="text/csv/record.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-RecordError" title="text/csv/record.RecordError">RecordError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteRecord" title="text/csv/record.ByteRecord">ByteRecord</a>)</code><span class="doc-sig-links"><a href="#v-byte-reader-read-all" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L648" title="View source at line 648">Source</a></span></div>
<div class="doc-body">

Read all remaining byte records atomically, preserving arbitrary field bytes on success.

</div>
</article>

<article class="doc-entry" id="v-byte-record-field-position">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-record-field-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteRecord" title="text/csv/record.ByteRecord">ByteRecord</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code><span class="doc-sig-links"><a href="#v-byte-record-field-position" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L141" title="View source at line 141">Source</a></span></div>
<div class="doc-body">

Safely observe the one-based physical line and byte column of a zero-based raw field index.

</div>
</article>

<article class="doc-entry" id="v-byte-record-fields">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-record-fields</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteRecord" title="text/csv/record.ByteRecord">ByteRecord</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-byte-record-fields" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L123" title="View source at line 123">Source</a></span></div>
<div class="doc-body">

Return independent copies of every field, preserving invalid UTF-8 and embedded NUL bytes.

</div>
</article>

<article class="doc-entry" id="v-byte-record-start-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-record-start-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteRecord" title="text/csv/record.ByteRecord">ByteRecord</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-byte-record-start-line" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L137" title="View source at line 137">Source</a></span></div>
<div class="doc-body">

Observe the starting physical line without decoding a field's bytes.

</div>
</article>

<article class="doc-entry" id="v-byte-record-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-record-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteRecord" title="text/csv/record.ByteRecord">ByteRecord</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Record" title="text/csv/record.Record">Record</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-RecordError" title="text/csv/record.RecordError">RecordError</a>)</code><span class="doc-sig-links"><a href="#v-byte-record-text" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L213" title="View source at line 213">Source</a></span></div>
<div class="doc-body">

Convert raw fields to immutable text, preserving the valid field prefix on an encoding error.
A failed conversion points at the offending field's original start and leaves the byte record unchanged.

</div>
</article>

<article class="doc-entry" id="v-config-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ConfigError" title="text/csv/record.ConfigError">ConfigError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-config-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L68" title="View source at line 68">Source</a></span></div>
<div class="doc-body">

Render a configuration diagnostic without accessing input or output storage.

</div>
</article>

<article class="doc-entry" id="v-default-options">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">default-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a></code><span class="doc-sig-links"><a href="#v-default-options" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L89" title="View source at line 89">Source</a></span></div>
<div class="doc-body">

Comma-separated records with inferred field count, strict quotes and no space trimming or comments.

</div>
</article>

<article class="doc-entry" id="v-error-column">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-column</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-RecordError" title="text/csv/record.RecordError">RecordError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-error-column" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L194" title="View source at line 194">Source</a></span></div>
<div class="doc-body">

One-based original byte column containing the error.

</div>
</article>

<article class="doc-entry" id="v-error-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-RecordError" title="text/csv/record.RecordError">RecordError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-error-line" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L185" title="View source at line 185">Source</a></span></div>
<div class="doc-body">

Physical line containing the error, which can differ from its row's starting line.

</div>
</article>

<article class="doc-entry" id="v-options">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-FieldPolicy" title="text/csv/record.FieldPolicy">FieldPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ConfigError" title="text/csv/record.ConfigError">ConfigError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a></code><span class="doc-sig-links"><a href="#v-options" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L79" title="View source at line 79">Source</a></span></div>
<div class="doc-body">

Validate delimiter/comment scalars and choose the row's field/quote policies.

</div>
</article>

<article class="doc-entry" id="v-options-comment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">options-comment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code><span class="doc-sig-links"><a href="#v-options-comment" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L101" title="View source at line 101">Source</a></span></div>
<div class="doc-body">

Observe the optional comment marker, which is recognized only at physical column one.

</div>
</article>

<article class="doc-entry" id="v-options-delimiter">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">options-delimiter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code><span class="doc-sig-links"><a href="#v-options-delimiter" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L93" title="View source at line 93">Source</a></span></div>
<div class="doc-body">

Observe the validated delimiter scalar.

</div>
</article>

<article class="doc-entry" id="v-options-field-policy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">options-field-policy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-FieldPolicy" title="text/csv/record.FieldPolicy">FieldPolicy</a></code><span class="doc-sig-links"><a href="#v-options-field-policy" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L97" title="View source at line 97">Source</a></span></div>
<div class="doc-body">

Observe the current field-count rule, including an inferred count after reading.

</div>
</article>

<article class="doc-entry" id="v-options-lazy-quotes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">options-lazy-quotes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-options-lazy-quotes" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L105" title="View source at line 105">Source</a></span></div>
<div class="doc-body">

Whether quotation marks inside unquoted fields or non-escaped quoted fields are accepted literally.

</div>
</article>

<article class="doc-entry" id="v-options-trim-leading-space">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">options-trim-leading-space</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-options-trim-leading-space" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L109" title="View source at line 109">Source</a></span></div>
<div class="doc-body">

Whether leading Unicode White_Space is removed before deciding each field's quoted form.

</div>
</article>

<article class="doc-entry" id="v-reader">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Reader" title="text/csv/record.Reader">Reader</a></code><span class="doc-sig-links"><a href="#v-reader" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L286" title="View source at line 286">Source</a></span></div>
<div class="doc-body">

Begin reading a complete immutable UTF-8 document at byte zero and physical line one.

</div>
</article>

<article class="doc-entry" id="v-reader-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reader-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Reader" title="text/csv/record.Reader">Reader</a></code><span class="doc-sig-links"><a href="#v-reader-at" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L292" title="View source at line 292">Source</a></span></div>
<div class="doc-body">

Read a UTF-8 prefix with an original byte origin and first physical line.
A false closed flag returns CsvNeedInput when the last row may continue.
This permits stream adapters to retain one unfinished row rather than a whole source.

</div>
</article>

<article class="doc-entry" id="v-reader-configure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reader-configure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Reader" title="text/csv/record.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Reader" title="text/csv/record.Reader">Reader</a></code><span class="doc-sig-links"><a href="#v-reader-configure" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L309" title="View source at line 309">Source</a></span></div>
<div class="doc-body">

Select validated policies for the next record while preserving the input cursor and original positions.
Retaining the previous reader preserves its previous policies and continuation.

</div>
</article>

<article class="doc-entry" id="v-reader-input-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reader-input-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Reader" title="text/csv/record.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-reader-input-offset" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L296" title="View source at line 296">Source</a></span></div>
<div class="doc-body">

Original input byte offset immediately after the last consumed physical line.

</div>
</article>

<article class="doc-entry" id="v-reader-next-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reader-next-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Reader" title="text/csv/record.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-reader-next-line" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L300" title="View source at line 300">Source</a></span></div>
<div class="doc-body">

Physical line number that the next read will begin with.

</div>
</article>

<article class="doc-entry" id="v-reader-options">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reader-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Reader" title="text/csv/record.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a></code><span class="doc-sig-links"><a href="#v-reader-options" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L304" title="View source at line 304">Source</a></span></div>
<div class="doc-body">

Observe the current options, including any field count learned from a previous row.

</div>
</article>

<article class="doc-entry" id="v-reader-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reader-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Reader" title="text/csv/record.Reader">Reader</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Read" title="text/csv/record.Read">Read</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Reader" title="text/csv/record.Reader">Reader</a>)</code><span class="doc-sig-links"><a href="#v-reader-read" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L633" title="View source at line 633">Source</a></span></div>
<div class="doc-body">

Read the next validated text record with completed-field progress and an advanced reader.
Input originated as immutable UTF-8 text; byte fields are converted after common CSV parsing.

</div>
</article>

<article class="doc-entry" id="v-reader-read-all">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reader-read-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Reader" title="text/csv/record.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-RecordError" title="text/csv/record.RecordError">RecordError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Record" title="text/csv/record.Record">Record</a>)</code><span class="doc-sig-links"><a href="#v-reader-read-all" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L662" title="View source at line 662">Source</a></span></div>
<div class="doc-body">

Read the remaining records atomically, returning the first parse error without a partial document.
An open unfinished prefix returns the same unfinished-quote error vocabulary at its next line.

</div>
</article>

<article class="doc-entry" id="v-record-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-RecordError" title="text/csv/record.RecordError">RecordError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-record-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L203" title="View source at line 203">Source</a></span></div>
<div class="doc-body">

Render a stable semantic diagnostic; structured accessors retain the full source position.

</div>
</article>

<article class="doc-entry" id="v-record-error-start-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-error-start-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-RecordError" title="text/csv/record.RecordError">RecordError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-record-error-start-line" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L176" title="View source at line 176">Source</a></span></div>
<div class="doc-body">

Starting physical line of the row associated with an error.

</div>
</article>

<article class="doc-entry" id="v-record-field-position">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-field-position</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Record" title="text/csv/record.Record">Record</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code><span class="doc-sig-links"><a href="#v-record-field-position" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L153" title="View source at line 153">Source</a></span></div>
<div class="doc-body">

Safely observe a field's one-based physical line and byte column by zero-based field index.

</div>
</article>

<article class="doc-entry" id="v-record-fields">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-fields</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Record" title="text/csv/record.Record">Record</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-record-fields" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L145" title="View source at line 145">Source</a></span></div>
<div class="doc-body">

Observe all fields, including completed fields returned with a later parse error.

</div>
</article>

<article class="doc-entry" id="v-record-start-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-start-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Record" title="text/csv/record.Record">Record</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-record-start-line" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L149" title="View source at line 149">Source</a></span></div>
<div class="doc-body">

The one-based physical line where the row began, before any multiline quoted field.

</div>
</article>

<article class="doc-entry" id="v-render-byte-record">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">render-byte-record</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-render-byte-record" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L813" title="View source at line 813">Source</a></span></div>
<div class="doc-body">

Render arbitrary byte fields with minimal quoting and an explicit LF or CRLF terminator.
Invalid UTF-8 and embedded NUL bytes are preserved; quoted CR is omitted and LF becomes CRLF when selected.

</div>
</article>

<article class="doc-entry" id="v-render-byte-records">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">render-byte-records</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-render-byte-records" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L828" title="View source at line 828">Source</a></span></div>
<div class="doc-body">

Render multiple arbitrary-byte records in order without requiring UTF-8 text conversion.

</div>
</article>

<article class="doc-entry" id="v-render-record">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">render-record</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-render-record" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L840" title="View source at line 840">Source</a></span></div>
<div class="doc-body">

Render one immutable text record with the same minimal quoting and newline policy as byte records.

</div>
</article>

<article class="doc-entry" id="v-render-records">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">render-records</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-render-records" title="Permalink">#</a><a href="/packages/stdlib/text/csv/record/source/#L852" title="View source at line 852">Source</a></span></div>
<div class="doc-body">

Render text records in order with a consistent delimiter and LF/CRLF policy.

</div>
</article>
