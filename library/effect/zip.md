# effect/zip

Streaming Zip writer over `effect/stream/ByteWriter r` and positional Zip reader over `effect/stream/section/ByteReaderAt r` (streaming archive `NewWriter` / `NewReader`), enabling entry-at-a-time writing and random-access extraction without loading an entire archive into memory.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/zip</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/zip/source/">View source</a><a href="/packages/search/?q=%2Beffect/zip">Search module</a><a href="/reference-sources/effect/zip.cinch" download="zip.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [effect/stream](stream.md), [effect/stream/section](stream/section.md), [text/zip](../text/zip.md).

<details class="doc-notes"><summary>Module notes</summary>

Streaming Zip writer over `Effect.Stream.ByteWriter` and positional
Zip reader over `Effect.Stream.Section.ByteReaderAt` (streaming archive
`NewWriter` / `NewReader`), enabling entry-at-a-time writing and random-access
extraction without loading an entire archive into memory.

</details>

<details class="doc-synopsis" open><summary>Synopsis (13 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-StreamError">StreamError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamError</strong></code></li><li><a class="syn-name" href="#t-StreamReader">StreamReader</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamReader</strong></code></li><li><a class="syn-name" href="#t-StreamWriter">StreamWriter</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamWriter</strong></code></li><li><a class="syn-name" href="#v-stream-close">stream-close</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamWriter" title="effect/zip.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamError" title="effect/zip.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamWriter" title="effect/zip.StreamWriter">StreamWriter</a>)</code></li><li><a class="syn-name" href="#v-stream-comment">stream-comment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-comment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamReader" title="effect/zip.StreamReader">StreamReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-stream-entries">stream-entries</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-entries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamReader" title="effect/zip.StreamReader">StreamReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a></code></li><li><a class="syn-name" href="#v-stream-error-message">stream-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamError" title="effect/zip.StreamError">StreamError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-stream-open">stream-open</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteReaderAt" title="effect/stream/section.ByteReaderAt">ByteReaderAt</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamError" title="effect/zip.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamReader" title="effect/zip.StreamReader">StreamReader</a></code></li><li><a class="syn-name" href="#v-stream-open-entry">stream-open-entry</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-open-entry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamReader" title="effect/zip.StreamReader">StreamReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamError" title="effect/zip.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-stream-set-comment">stream-set-comment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-set-comment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamWriter" title="effect/zip.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamWriter" title="effect/zip.StreamWriter">StreamWriter</a></code></li><li><a class="syn-name" href="#v-stream-write-file">stream-write-file</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-write-file</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamWriter" title="effect/zip.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-File" title="text/zip.File">File</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamError" title="effect/zip.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamWriter" title="effect/zip.StreamWriter">StreamWriter</a>)</code></li><li><a class="syn-name" href="#v-stream-writer">stream-writer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamWriter" title="effect/zip.StreamWriter">StreamWriter</a></code></li><li><a class="syn-name" href="#v-stream-writer-sink">stream-writer-sink</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-writer-sink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamWriter" title="effect/zip.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-StreamError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamError</strong></code><span class="doc-sig-links"><a href="#t-StreamError" title="Permalink">#</a><a href="/packages/stdlib/effect/zip/source/#L31" title="View source at line 31">Source</a></span></div>
<div class="doc-body">

Errors produced by streaming zip reading or writing.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ZipStreamIo"><code><strong class="tok-constructor">ZipStreamIo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamError" title="effect/zip.StreamError">StreamError</a></code><div class="doc-child-prose">Underlying stream or positional reader failed.</div></li><li id="k-ZipStreamFormat"><code><strong class="tok-constructor">ZipStreamFormat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Error" title="text/zip.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamError" title="effect/zip.StreamError">StreamError</a></code><div class="doc-child-prose">Zip format, CRC, or decompression failure.</div></li><li id="k-ZipStreamClosed"><code><strong class="tok-constructor">ZipStreamClosed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamError" title="effect/zip.StreamError">StreamError</a></code><div class="doc-child-prose">Attempted to write to a closed ZipStreamWriter.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-StreamReader">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamReader</strong></code><span class="doc-sig-links"><a href="#t-StreamReader" title="Permalink">#</a><a href="/packages/stdlib/effect/zip/source/#L99" title="View source at line 99">Source</a></span></div>
<div class="doc-body">

Random-access zip reader holding the positional source, archive size, parsed central directory entries, and archive comment.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-StreamReader"><code><strong class="tok-constructor">StreamReader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteReaderAt" title="effect/stream/section.ByteReaderAt">ByteReaderAt</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamReader" title="effect/zip.StreamReader">StreamReader</a></code><div class="doc-child-prose">Positional reader, total size in bytes, entries in directory order, and archive comment.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-StreamWriter">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamWriter</strong></code><span class="doc-sig-links"><a href="#t-StreamWriter" title="Permalink">#</a><a href="/packages/stdlib/effect/zip/source/#L51" title="View source at line 51">Source</a></span></div>
<div class="doc-body">

Streaming zip writer holding only the sink, current byte offset, reversed central-directory records, comment, and closed flag.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-StreamWriter"><code><strong class="tok-constructor">StreamWriter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamWriter" title="effect/zip.StreamWriter">StreamWriter</a></code><div class="doc-child-prose">Destination sink, bytes written so far, reversed central directory records, archive comment, and closed flag.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-stream-close">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamWriter" title="effect/zip.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamError" title="effect/zip.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamWriter" title="effect/zip.StreamWriter">StreamWriter</a>)</code><span class="doc-sig-links"><a href="#v-stream-close" title="Permalink">#</a><a href="/packages/stdlib/effect/zip/source/#L81" title="View source at line 81">Source</a></span></div>
<div class="doc-body">

Write the central directory and EOCD/Zip64 trailer records to finish the zip archive.

</div>
</article>

<article class="doc-entry" id="v-stream-comment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-comment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamReader" title="effect/zip.StreamReader">StreamReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-stream-comment" title="Permalink">#</a><a href="/packages/stdlib/effect/zip/source/#L108" title="View source at line 108">Source</a></span></div>
<div class="doc-body">

Archive-level comment.

</div>
</article>

<article class="doc-entry" id="v-stream-entries">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-entries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamReader" title="effect/zip.StreamReader">StreamReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a></code><span class="doc-sig-links"><a href="#v-stream-entries" title="Permalink">#</a><a href="/packages/stdlib/effect/zip/source/#L104" title="View source at line 104">Source</a></span></div>
<div class="doc-body">

Entries in central directory order.

</div>
</article>

<article class="doc-entry" id="v-stream-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamError" title="effect/zip.StreamError">StreamError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-stream-error-message" title="Permalink">#</a><a href="/packages/stdlib/effect/zip/source/#L40" title="View source at line 40">Source</a></span></div>
<div class="doc-body">

Render a streaming zip error as text.

</div>
</article>

<article class="doc-entry" id="v-stream-open">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteReaderAt" title="effect/stream/section.ByteReaderAt">ByteReaderAt</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamError" title="effect/zip.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamReader" title="effect/zip.StreamReader">StreamReader</a></code><span class="doc-sig-links"><a href="#v-stream-open" title="Permalink">#</a><a href="/packages/stdlib/effect/zip/source/#L170" title="View source at line 170">Source</a></span></div>
<div class="doc-body">

Open a zip archive over a positional `ByteReaderAt` of known `total-size`, reading only the EOCD and central directory.

</div>
</article>

<article class="doc-entry" id="v-stream-open-entry">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-open-entry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamReader" title="effect/zip.StreamReader">StreamReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamError" title="effect/zip.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-stream-open-entry" title="Permalink">#</a><a href="/packages/stdlib/effect/zip/source/#L212" title="View source at line 212">Source</a></span></div>
<div class="doc-body">

Read, decompress, and verify a single `ZipEntry` on demand using only positional reads for that entry.

</div>
</article>

<article class="doc-entry" id="v-stream-set-comment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-set-comment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamWriter" title="effect/zip.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamWriter" title="effect/zip.StreamWriter">StreamWriter</a></code><span class="doc-sig-links"><a href="#v-stream-set-comment" title="Permalink">#</a><a href="/packages/stdlib/effect/zip/source/#L64" title="View source at line 64">Source</a></span></div>
<div class="doc-body">

Set the archive-level comment written in the EOCD record on close.

</div>
</article>

<article class="doc-entry" id="v-stream-write-file">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-write-file</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamWriter" title="effect/zip.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-File" title="text/zip.File">File</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamError" title="effect/zip.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamWriter" title="effect/zip.StreamWriter">StreamWriter</a>)</code><span class="doc-sig-links"><a href="#v-stream-write-file" title="Permalink">#</a><a href="/packages/stdlib/effect/zip/source/#L69" title="View source at line 69">Source</a></span></div>
<div class="doc-body">

Encode one `ZipFile` and stream its local header, payload, and data descriptor immediately to the `ByteWriter`.

</div>
</article>

<article class="doc-entry" id="v-stream-writer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamWriter" title="effect/zip.StreamWriter">StreamWriter</a></code><span class="doc-sig-links"><a href="#v-stream-writer" title="Permalink">#</a><a href="/packages/stdlib/effect/zip/source/#L56" title="View source at line 56">Source</a></span></div>
<div class="doc-body">

Create a streaming zip writer targeting `writer`.

</div>
</article>

<article class="doc-entry" id="v-stream-writer-sink">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-writer-sink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/zip/#t-StreamWriter" title="effect/zip.StreamWriter">StreamWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code><span class="doc-sig-links"><a href="#v-stream-writer-sink" title="Permalink">#</a><a href="/packages/stdlib/effect/zip/source/#L60" title="View source at line 60">Source</a></span></div>
<div class="doc-body">

Recover the underlying `ByteWriter` from a `ZipStreamWriter`.

</div>
</article>
