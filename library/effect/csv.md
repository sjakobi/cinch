# effect/csv

Bounded CSV readers and writers with explicit continuation, record counts, position tracking and advanced handles after failures.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/csv</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/csv/source/">View source</a><a href="/packages/search/?q=%2Beffect/csv">Search module</a><a href="/reference-sources/effect/csv.cinch" download="csv.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/word](../data/bytes/word.md), [data/char](../data/char.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md), [effect/stream](stream.md), [text/csv/record](../text/csv/record.md).

<details class="doc-notes"><summary>Module notes</summary>

Incremental CSV record readers and inspectable synchronous writers.
Readers retain one unfinished record plus a bounded source chunk. Immutable
continuations preserve advanced sources/sinks on success and failure. Source
failures are sticky; CSV parse errors carry partial records and permit the
next record to be read. No operation closes or flushes a borrowed descriptor.

</details>

<details class="doc-synopsis"><summary>Synopsis (27 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-ByteStreamReader">ByteStreamReader</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ByteStreamReader</strong></code></li><li><a class="syn-name" href="#t-StreamFailure">StreamFailure</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamFailure</strong></code></li><li><a class="syn-name" href="#t-StreamReader">StreamReader</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamReader</strong></code></li><li><a class="syn-name" href="#t-StreamWriter">StreamWriter</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamWriter</strong></code></li><li><a class="syn-name" href="#v-byte-stream-input-offset">byte-stream-input-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-stream-input-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-ByteStreamReader" title="effect/csv.ByteStreamReader">ByteStreamReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-byte-stream-read">byte-stream-read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-stream-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-ByteStreamReader" title="effect/csv.ByteStreamReader">ByteStreamReader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteRead" title="text/csv/record.ByteRead">ByteRead</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-ByteStreamReader" title="effect/csv.ByteStreamReader">ByteStreamReader</a>)</code></li><li><a class="syn-name" href="#v-byte-stream-read-all">byte-stream-read-all</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-stream-read-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-ByteStreamReader" title="effect/csv.ByteStreamReader">ByteStreamReader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamFailure" title="effect/csv.StreamFailure">StreamFailure</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteRecord" title="text/csv/record.ByteRecord">ByteRecord</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-ByteStreamReader" title="effect/csv.ByteStreamReader">ByteStreamReader</a>)</code></li><li><a class="syn-name" href="#v-byte-stream-reader">byte-stream-reader</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-stream-reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-ByteStreamReader" title="effect/csv.ByteStreamReader">ByteStreamReader</a></code></li><li><a class="syn-name" href="#v-byte-stream-reader-configure">byte-stream-reader-configure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-stream-reader-configure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-ByteStreamReader" title="effect/csv.ByteStreamReader">ByteStreamReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-ByteStreamReader" title="effect/csv.ByteStreamReader">ByteStreamReader</a></code></li><li><a class="syn-name" href="#v-byte-stream-reader-error">byte-stream-reader-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-stream-reader-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-ByteStreamReader" title="effect/csv.ByteStreamReader">ByteStreamReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a></code></li><li><a class="syn-name" href="#v-byte-stream-reader-source">byte-stream-reader-source</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-stream-reader-source</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-ByteStreamReader" title="effect/csv.ByteStreamReader">ByteStreamReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code></li><li><a class="syn-name" href="#v-byte-stream-write">byte-stream-write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-stream-write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a>)</code></li><li><a class="syn-name" href="#v-byte-stream-write-all">byte-stream-write-all</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-stream-write-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a>)</code></li><li><a class="syn-name" href="#v-stream-flush">stream-flush</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-flush</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a>)</code></li><li><a class="syn-name" href="#v-stream-input-offset">stream-input-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-input-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamReader" title="effect/csv.StreamReader">StreamReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-stream-read">stream-read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamReader" title="effect/csv.StreamReader">StreamReader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Read" title="text/csv/record.Read">Read</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamReader" title="effect/csv.StreamReader">StreamReader</a>)</code></li><li><a class="syn-name" href="#v-stream-read-all">stream-read-all</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-read-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamReader" title="effect/csv.StreamReader">StreamReader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamFailure" title="effect/csv.StreamFailure">StreamFailure</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Record" title="text/csv/record.Record">Record</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamReader" title="effect/csv.StreamReader">StreamReader</a>)</code></li><li><a class="syn-name" href="#v-stream-reader">stream-reader</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamReader" title="effect/csv.StreamReader">StreamReader</a></code></li><li><a class="syn-name" href="#v-stream-reader-configure">stream-reader-configure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-reader-configure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamReader" title="effect/csv.StreamReader">StreamReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamReader" title="effect/csv.StreamReader">StreamReader</a></code></li><li><a class="syn-name" href="#v-stream-reader-error">stream-reader-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-reader-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamReader" title="effect/csv.StreamReader">StreamReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a></code></li><li><a class="syn-name" href="#v-stream-reader-source">stream-reader-source</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-reader-source</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamReader" title="effect/csv.StreamReader">StreamReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code></li><li><a class="syn-name" href="#v-stream-write">stream-write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a>)</code></li><li><a class="syn-name" href="#v-stream-write-all">stream-write-all</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-write-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a>)</code></li><li><a class="syn-name" href="#v-stream-writer">stream-writer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a></code></li><li><a class="syn-name" href="#v-stream-writer-configure">stream-writer-configure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-writer-configure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a></code></li><li><a class="syn-name" href="#v-stream-writer-error">stream-writer-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-writer-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a></code></li><li><a class="syn-name" href="#v-stream-writer-sink">stream-writer-sink</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-writer-sink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-ByteStreamReader">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ByteStreamReader</strong></code><span class="doc-sig-links"><a href="#t-ByteStreamReader" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L79" title="View source at line 79">Source</a></span></div>
<div class="doc-body">

A lossless byte-stream reader kept distinct from a validating UTF-8 text-stream reader.

</div>
</article>

<article class="doc-entry" id="t-StreamFailure">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamFailure</strong></code><span class="doc-sig-links"><a href="#t-StreamFailure" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L42" title="View source at line 42">Source</a></span></div>
<div class="doc-body">

A materializing read-all failure distinguishes CSV syntax from source protocol failures.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ParseFailure"><code><strong class="tok-constructor">ParseFailure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-RecordError" title="text/csv/record.RecordError">RecordError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamFailure" title="effect/csv.StreamFailure">StreamFailure</a></code><div class="doc-child-prose">A CSV parse or field-count failure after any completed record prefix.</div></li><li id="k-SourceFailure"><code><strong class="tok-constructor">SourceFailure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamFailure" title="effect/csv.StreamFailure">StreamFailure</a></code><div class="doc-child-prose">An underlying read failure, invalid source count or invalid UTF-8 input.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-StreamReader">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamReader</strong></code><span class="doc-sig-links"><a href="#t-StreamReader" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L72" title="View source at line 72">Source</a></span></div>
<div class="doc-body">

Immutable CSV source continuation retaining at most one record and bounded source lookahead.

</div>
</article>

<article class="doc-entry" id="t-StreamWriter">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamWriter</strong></code><span class="doc-sig-links"><a href="#t-StreamWriter" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L437" title="View source at line 437">Source</a></span></div>
<div class="doc-body">

Immutable synchronous record writer with sticky output failure and an inspectable sink.

</div>
</article>

# Values

<article class="doc-entry" id="v-byte-stream-input-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-stream-input-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-ByteStreamReader" title="effect/csv.ByteStreamReader">ByteStreamReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-byte-stream-input-offset" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L121" title="View source at line 121">Source</a></span></div>
<div class="doc-body">

Logical original byte position after the last complete byte record or skipped comment/blank prefix.

</div>
</article>

<article class="doc-entry" id="v-byte-stream-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-stream-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-ByteStreamReader" title="effect/csv.ByteStreamReader">ByteStreamReader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteRead" title="text/csv/record.ByteRead">ByteRead</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-ByteStreamReader" title="effect/csv.ByteStreamReader">ByteStreamReader</a>)</code><span class="doc-sig-links"><a href="#v-byte-stream-read" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L402" title="View source at line 402">Source</a></span></div>
<div class="doc-body">

Read one lossless arbitrary-byte record while preserving quote/count errors and completed fields.

</div>
</article>

<article class="doc-entry" id="v-byte-stream-read-all">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-stream-read-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-ByteStreamReader" title="effect/csv.ByteStreamReader">ByteStreamReader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamFailure" title="effect/csv.StreamFailure">StreamFailure</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-ByteRecord" title="text/csv/record.ByteRecord">ByteRecord</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-ByteStreamReader" title="effect/csv.ByteStreamReader">ByteStreamReader</a>)</code><span class="doc-sig-links"><a href="#v-byte-stream-read-all" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L408" title="View source at line 408">Source</a></span></div>
<div class="doc-body">

Materialize remaining lossless byte records, returning the first parse/source failure and advanced reader.

</div>
</article>

<article class="doc-entry" id="v-byte-stream-reader">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-stream-reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-ByteStreamReader" title="effect/csv.ByteStreamReader">ByteStreamReader</a></code><span class="doc-sig-links"><a href="#v-byte-stream-reader" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L90" title="View source at line 90">Source</a></span></div>
<div class="doc-body">

Begin lossless arbitrary-byte CSV reading with bounded 4096-byte source lookahead.
Delimiters/comments remain Unicode scalars; invalid UTF-8 field bytes are preserved rather than rejected.

</div>
</article>

<article class="doc-entry" id="v-byte-stream-reader-configure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-stream-reader-configure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-ByteStreamReader" title="effect/csv.ByteStreamReader">ByteStreamReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-ByteStreamReader" title="effect/csv.ByteStreamReader">ByteStreamReader</a></code><span class="doc-sig-links"><a href="#v-byte-stream-reader-configure" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L131" title="View source at line 131">Source</a></span></div>
<div class="doc-body">

Reconfigure the next lossless byte record while preserving its advanced source and unread lookahead.

</div>
</article>

<article class="doc-entry" id="v-byte-stream-reader-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-stream-reader-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-ByteStreamReader" title="effect/csv.ByteStreamReader">ByteStreamReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a></code><span class="doc-sig-links"><a href="#v-byte-stream-reader-error" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L117" title="View source at line 117">Source</a></span></div>
<div class="doc-body">

Observe a sticky underlying failure without discarding byte-record progress.

</div>
</article>

<article class="doc-entry" id="v-byte-stream-reader-source">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-stream-reader-source</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-ByteStreamReader" title="effect/csv.ByteStreamReader">ByteStreamReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code><span class="doc-sig-links"><a href="#v-byte-stream-reader-source" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L113" title="View source at line 113">Source</a></span></div>
<div class="doc-body">

Observe the advanced underlying byte source, including after a sticky source failure.

</div>
</article>

<article class="doc-entry" id="v-byte-stream-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-stream-write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a>)</code><span class="doc-sig-links"><a href="#v-byte-stream-write" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L476" title="View source at line 476">Source</a></span></div>
<div class="doc-body">

Render and synchronously write arbitrary byte fields, preserving invalid UTF-8 and embedded NUL bytes.

</div>
</article>

<article class="doc-entry" id="v-byte-stream-write-all">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-stream-write-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a>)</code><span class="doc-sig-links"><a href="#v-byte-stream-write-all" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L499" title="View source at line 499">Source</a></span></div>
<div class="doc-body">

Write arbitrary-byte records in order, preserving the first sticky output failure and advanced sink.

</div>
</article>

<article class="doc-entry" id="v-stream-flush">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-flush</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a>)</code><span class="doc-sig-links"><a href="#v-stream-flush" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L485" title="View source at line 485">Source</a></span></div>
<div class="doc-body">

Observe synchronous completion or a sticky failure; preceding writes already reached the sink.
This does not flush or close the borrowed sink, whose protocol has no flush operation.

</div>
</article>

<article class="doc-entry" id="v-stream-input-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-input-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamReader" title="effect/csv.StreamReader">StreamReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-stream-input-offset" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L107" title="View source at line 107">Source</a></span></div>
<div class="doc-body">

Original byte position after the last consumed CSV record or skipped blank/comment prefix.
Lookahead and an unfinished record do not advance this logical input offset.

</div>
</article>

<article class="doc-entry" id="v-stream-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamReader" title="effect/csv.StreamReader">StreamReader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Read" title="text/csv/record.Read">Read</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamReader" title="effect/csv.StreamReader">StreamReader</a>)</code><span class="doc-sig-links"><a href="#v-stream-read" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L392" title="View source at line 392">Source</a></span></div>
<div class="doc-body">

Read one validated UTF-8 record with parse progress and an advanced source continuation.

</div>
</article>

<article class="doc-entry" id="v-stream-read-all">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-read-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamReader" title="effect/csv.StreamReader">StreamReader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamFailure" title="effect/csv.StreamFailure">StreamFailure</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Record" title="text/csv/record.Record">Record</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamReader" title="effect/csv.StreamReader">StreamReader</a>)</code><span class="doc-sig-links"><a href="#v-stream-read-all" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L423" title="View source at line 423">Source</a></span></div>
<div class="doc-body">

Materialize remaining records, returning the first parse/source failure and the advanced reader.
Use csv-stream-read to bound application memory to one record or retain partial records.

</div>
</article>

<article class="doc-entry" id="v-stream-reader">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamReader" title="effect/csv.StreamReader">StreamReader</a></code><span class="doc-sig-links"><a href="#v-stream-reader" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L85" title="View source at line 85">Source</a></span></div>
<div class="doc-body">

Begin incrementally reading UTF-8 CSV using bounded 4096-byte source reads.
Memory scales with the largest record, not the total source. Fields remain immutable text.

</div>
</article>

<article class="doc-entry" id="v-stream-reader-configure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-reader-configure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamReader" title="effect/csv.StreamReader">StreamReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamReader" title="effect/csv.StreamReader">StreamReader</a></code><span class="doc-sig-links"><a href="#v-stream-reader-configure" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L125" title="View source at line 125">Source</a></span></div>
<div class="doc-body">

Select validated policies for the next record, preserving owned lookahead and any sticky source failure.

</div>
</article>

<article class="doc-entry" id="v-stream-reader-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-reader-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamReader" title="effect/csv.StreamReader">StreamReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a></code><span class="doc-sig-links"><a href="#v-stream-reader-error" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L100" title="View source at line 100">Source</a></span></div>
<div class="doc-body">

Observe a sticky source or UTF-8 error; ordinary CSV parse errors accompany their partial record.

</div>
</article>

<article class="doc-entry" id="v-stream-reader-source">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-reader-source</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamReader" title="effect/csv.StreamReader">StreamReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code><span class="doc-sig-links"><a href="#v-stream-reader-source" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L94" title="View source at line 94">Source</a></span></div>
<div class="doc-body">

Observe the advanced underlying source, including after a sticky read failure.

</div>
</article>

<article class="doc-entry" id="v-stream-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a>)</code><span class="doc-sig-links"><a href="#v-stream-write" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L466" title="View source at line 466">Source</a></span></div>
<div class="doc-body">

Render and write one complete record, retrying valid short writes and preserving failures.

</div>
</article>

<article class="doc-entry" id="v-stream-write-all">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-write-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a>)</code><span class="doc-sig-links"><a href="#v-stream-write-all" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L491" title="View source at line 491">Source</a></span></div>
<div class="doc-body">

Write records in order, stopping at the first output failure with its advanced sink.

</div>
</article>

<article class="doc-entry" id="v-stream-writer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a></code><span class="doc-sig-links"><a href="#v-stream-writer" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L444" title="View source at line 444">Source</a></span></div>
<div class="doc-body">

Begin writing minimally quoted records without buffering or taking ownership of the sink.

</div>
</article>

<article class="doc-entry" id="v-stream-writer-configure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-writer-configure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/csv/record/#t-Options" title="text/csv/record.Options">Options</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a></code><span class="doc-sig-links"><a href="#v-stream-writer-configure" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L448" title="View source at line 448">Source</a></span></div>
<div class="doc-body">

Select delimiter and newline policies for subsequent records without discarding a sticky output failure.

</div>
</article>

<article class="doc-entry" id="v-stream-writer-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-writer-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a></code><span class="doc-sig-links"><a href="#v-stream-writer-error" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L460" title="View source at line 460">Source</a></span></div>
<div class="doc-body">

Observe a sticky write failure without performing more output.

</div>
</article>

<article class="doc-entry" id="v-stream-writer-sink">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-writer-sink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/csv/#t-StreamWriter" title="effect/csv.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code><span class="doc-sig-links"><a href="#v-stream-writer-sink" title="Permalink">#</a><a href="/packages/stdlib/effect/csv/source/#L454" title="View source at line 454">Source</a></span></div>
<div class="doc-body">

Observe the advanced sink, including its accepted prefix after a failed write.

</div>
</article>
