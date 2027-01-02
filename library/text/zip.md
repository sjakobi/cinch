# text/zip

Read stored, deflated and Zip64 zip archives with CRC-32 verification and write stored or text/flate-compressed deflated archives.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/zip</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/zip/source/">View source</a><a href="/packages/search/?q=%2Btext/zip">Search module</a><a href="/reference-sources/text/zip.cinch" download="zip.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/bytes/word](../data/bytes/word.md), [data/int](../data/int.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md), [text/checksum](checksum.md), [text/flate](flate.md), [text/zlib](zlib.md).

<details class="doc-notes"><summary>Module notes</summary>

Zip archives: read stored and deflated entries (including Zip64) and write stored or deflated archives.
Reading locates the end-of-central-directory record (and its Zip64
counterpart when present), decodes every central directory entry with its
Zip64 sizes and extended timestamp, and opens an entry on demand, inflating
DEFLATE data and verifying its CRC-32 and size. Writing emits each file's
local header, data and data descriptor followed by the central directory,
marking UTF-8 names, recording Unix modes and the modification time both as
MS-DOS fields and as an extended timestamp, and switching to Zip64 records
when sizes or offsets require them. Times are Unix seconds interpreted as
UTC; names and comments are raw bytes.

</details>

<details class="doc-synopsis"><summary>Synopsis (35 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Archive">Archive</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Archive</strong></code></li><li><a class="syn-name" href="#t-Entry">Entry</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Entry</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-File">File</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">File</strong></code></li><li><a class="syn-name" href="#v-comment">comment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">comment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Archive" title="text/zip.Archive">Archive</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-decompress-payload">decompress-payload</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decompress-payload</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Error" title="text/zip.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-deflate">deflate</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">deflate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-encode-end-record">encode-end-record</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-end-record</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode-entry">encode-entry</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-entry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-File" title="text/zip.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Error" title="text/zip.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-entries">entries</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">entries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Archive" title="text/zip.Archive">Archive</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a></code></li><li><a class="syn-name" href="#v-entry-comment">entry-comment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">entry-comment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-entry-compressed-size">entry-compressed-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">entry-compressed-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-entry-crc32">entry-crc32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">entry-crc32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-entry-creator">entry-creator</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">entry-creator</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-entry-external-attrs">entry-external-attrs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">entry-external-attrs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-entry-extra">entry-extra</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">entry-extra</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-entry-flags">entry-flags</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">entry-flags</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-entry-is-directory">entry-is-directory</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">entry-is-directory</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-entry-local-offset">entry-local-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">entry-local-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-entry-method">entry-method</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">entry-method</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-entry-mode">entry-mode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">entry-mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-entry-modified">entry-modified</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">entry-modified</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code></li><li><a class="syn-name" href="#v-entry-name">entry-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">entry-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-entry-size">entry-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">entry-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Error" title="text/zip.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-file">file</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">file</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-File" title="text/zip.File">File</a></code></li><li><a class="syn-name" href="#v-file-with-comment">file-with-comment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">file-with-comment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-File" title="text/zip.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-File" title="text/zip.File">File</a></code></li><li><a class="syn-name" href="#v-file-with-level">file-with-level</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">file-with-level</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/flate/#t-Compression" title="text/flate.Compression">Compression</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-File" title="text/zip.File">File</a></code></li><li><a class="syn-name" href="#v-file-with-mode">file-with-mode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">file-with-mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-File" title="text/zip.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-File" title="text/zip.File">File</a></code></li><li><a class="syn-name" href="#v-file-with-modified">file-with-modified</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">file-with-modified</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-File" title="text/zip.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-File" title="text/zip.File">File</a></code></li><li><a class="syn-name" href="#v-open">open</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Error" title="text/zip.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-parse-directory">parse-directory</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-directory</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Error" title="text/zip.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a>)</code></li><li><a class="syn-name" href="#v-read">read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Error" title="text/zip.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Archive" title="text/zip.Archive">Archive</a></code></li><li><a class="syn-name" href="#v-store">store</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">store</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-write">write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-File" title="text/zip.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Error" title="text/zip.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Archive">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Archive</strong></code><span class="doc-sig-links"><a href="#t-Archive" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L90" title="View source at line 90">Source</a></span></div>
<div class="doc-body">

A parsed archive: its entries in directory order and its comment.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Archive"><code><strong class="tok-constructor">Archive</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Archive" title="text/zip.Archive">Archive</a></code><div class="doc-child-prose">Private fields: entries and comment.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Entry">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Entry</strong></code><span class="doc-sig-links"><a href="#t-Entry" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L85" title="View source at line 85">Source</a></span></div>
<div class="doc-body">

A central directory entry: name, comment, extra fields, creator version, flags, method, MS-DOS time
and date, CRC-32, compressed and uncompressed sizes, external attributes, local header offset and
the modification time in Unix seconds.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Entry"><code><strong class="tok-constructor">Entry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a></code><div class="doc-child-prose">Private fields in the order listed above.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L55" title="View source at line 55">Source</a></span></div>
<div class="doc-body">

A malformed archive, an unsupported entry or corrupted data.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-NotFound"><code><strong class="tok-constructor">NotFound</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Error" title="text/zip.Error">Error</a></code><div class="doc-child-prose">No end-of-central-directory record was found.</div></li><li id="k-BadEntry"><code><strong class="tok-constructor">BadEntry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Error" title="text/zip.Error">Error</a></code><div class="doc-child-prose">A directory or local header at this offset is malformed.</div></li><li id="k-Truncated"><code><strong class="tok-constructor">Truncated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Error" title="text/zip.Error">Error</a></code><div class="doc-child-prose">The archive ends inside the record at this offset.</div></li><li id="k-UnsupportedMethod"><code><strong class="tok-constructor">UnsupportedMethod</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Error" title="text/zip.Error">Error</a></code><div class="doc-child-prose">The entry uses this compression method, which is not supported.</div></li><li id="k-ChecksumMismatch"><code><strong class="tok-constructor">ChecksumMismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Error" title="text/zip.Error">Error</a></code><div class="doc-child-prose">The data's CRC-32 (second) does not match the recorded value (first).</div></li><li id="k-SizeMismatch"><code><strong class="tok-constructor">SizeMismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Error" title="text/zip.Error">Error</a></code><div class="doc-child-prose">The decompressed size (second) does not match the recorded size (first).</div></li><li id="k-BadDeflate"><code><strong class="tok-constructor">BadDeflate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Error" title="text/zip.Error">Error</a></code><div class="doc-child-prose">The DEFLATE data is malformed.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-File">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">File</strong></code><span class="doc-sig-links"><a href="#t-File" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L348" title="View source at line 348">Source</a></span></div>
<div class="doc-body">

A file to write: name, comment, method, compression level, Unix mode (zero for none), modification time and data.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-File"><code><strong class="tok-constructor">File</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/flate/#t-Compression" title="text/flate.Compression">Compression</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-File" title="text/zip.File">File</a></code><div class="doc-child-prose">Private fields in the order listed above, with a flag recording whether a time was set.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-comment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">comment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Archive" title="text/zip.Archive">Archive</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-comment" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L151" title="View source at line 151">Source</a></span></div>
<div class="doc-body">

Archive comment.

</div>
</article>

<article class="doc-entry" id="v-decompress-payload">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decompress-payload</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Error" title="text/zip.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decompress-payload" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L563" title="View source at line 563">Source</a></span></div>
<div class="doc-body">

Decompress and verify a single entry's raw compressed payload against `method`, `expected-crc`, and `expected-size`.

</div>
</article>

<article class="doc-entry" id="v-deflate">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">deflate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-deflate" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L51" title="View source at line 51">Source</a></span></div>
<div class="doc-body">

Method code for DEFLATE data.

</div>
</article>

<article class="doc-entry" id="v-encode-end-record">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-end-record</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-end-record" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L555" title="View source at line 555">Source</a></span></div>
<div class="doc-body">

Encode the EOCD (and Zip64 EOCD/locator when needed) for `count` entries, `dir-size`, `dir-offset`, and `comment`.

</div>
</article>

<article class="doc-entry" id="v-encode-entry">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-entry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-File" title="text/zip.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Error" title="text/zip.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-encode-entry" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L551" title="View source at line 551">Source</a></span></div>
<div class="doc-body">

Encode one `ZipFile` at `offset`, returning `(local-record-bytes, central-directory-record-bytes)`.

</div>
</article>

<article class="doc-entry" id="v-entries">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">entries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Archive" title="text/zip.Archive">Archive</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a></code><span class="doc-sig-links"><a href="#v-entries" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L147" title="View source at line 147">Source</a></span></div>
<div class="doc-body">

Entries in central directory order.

</div>
</article>

<article class="doc-entry" id="v-entry-comment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">entry-comment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-entry-comment" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L99" title="View source at line 99">Source</a></span></div>
<div class="doc-body">

Entry comment.

</div>
</article>

<article class="doc-entry" id="v-entry-compressed-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">entry-compressed-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-entry-compressed-size" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L123" title="View source at line 123">Source</a></span></div>
<div class="doc-body">

Compressed size in bytes.

</div>
</article>

<article class="doc-entry" id="v-entry-crc32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">entry-crc32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-entry-crc32" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L119" title="View source at line 119">Source</a></span></div>
<div class="doc-body">

Recorded CRC-32 of the uncompressed data.

</div>
</article>

<article class="doc-entry" id="v-entry-creator">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">entry-creator</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-entry-creator" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L107" title="View source at line 107">Source</a></span></div>
<div class="doc-body">

Version made by: the high byte names the creating system (3 is Unix).

</div>
</article>

<article class="doc-entry" id="v-entry-external-attrs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">entry-external-attrs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-entry-external-attrs" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L131" title="View source at line 131">Source</a></span></div>
<div class="doc-body">

External attributes; for Unix creators the high sixteen bits hold the mode.

</div>
</article>

<article class="doc-entry" id="v-entry-extra">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">entry-extra</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-entry-extra" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L103" title="View source at line 103">Source</a></span></div>
<div class="doc-body">

Raw central directory extra fields.

</div>
</article>

<article class="doc-entry" id="v-entry-flags">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">entry-flags</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-entry-flags" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L111" title="View source at line 111">Source</a></span></div>
<div class="doc-body">

General-purpose flags (bit 3: data descriptor, bit 11: UTF-8 name).

</div>
</article>

<article class="doc-entry" id="v-entry-is-directory">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">entry-is-directory</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-entry-is-directory" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L143" title="View source at line 143">Source</a></span></div>
<div class="doc-body">

Whether the entry names a directory (its name ends with a slash).

</div>
</article>

<article class="doc-entry" id="v-entry-local-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">entry-local-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-entry-local-offset" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L547" title="View source at line 547">Source</a></span></div>
<div class="doc-body">

Byte offset of an entry's local file header in the archive.

</div>
</article>

<article class="doc-entry" id="v-entry-method">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">entry-method</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-entry-method" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L115" title="View source at line 115">Source</a></span></div>
<div class="doc-body">

Compression method.

</div>
</article>

<article class="doc-entry" id="v-entry-mode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">entry-mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-entry-mode" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L139" title="View source at line 139">Source</a></span></div>
<div class="doc-body">

Unix permission and type bits for Unix creators, otherwise zero.

</div>
</article>

<article class="doc-entry" id="v-entry-modified">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">entry-modified</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code><span class="doc-sig-links"><a href="#v-entry-modified" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L135" title="View source at line 135">Source</a></span></div>
<div class="doc-body">

Modification time in Unix seconds: the extended timestamp when present, otherwise the MS-DOS fields as UTC.

</div>
</article>

<article class="doc-entry" id="v-entry-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">entry-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-entry-name" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L95" title="View source at line 95">Source</a></span></div>
<div class="doc-body">

Entry name.

</div>
</article>

<article class="doc-entry" id="v-entry-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">entry-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-entry-size" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L127" title="View source at line 127">Source</a></span></div>
<div class="doc-body">

Uncompressed size in bytes.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Error" title="text/zip.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L72" title="View source at line 72">Source</a></span></div>
<div class="doc-body">

Render a zip error.

</div>
</article>

<article class="doc-entry" id="v-file">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">file</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-File" title="text/zip.File">File</a></code><span class="doc-sig-links"><a href="#v-file" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L354" title="View source at line 354">Source</a></span></div>
<div class="doc-body">

A file with the given name, method and data, no mode, no comment and no modification time.
Names ending in a slash are written as directories, always stored and without data.

</div>
</article>

<article class="doc-entry" id="v-file-with-comment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">file-with-comment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-File" title="text/zip.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-File" title="text/zip.File">File</a></code><span class="doc-sig-links"><a href="#v-file-with-comment" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L371" title="View source at line 371">Source</a></span></div>
<div class="doc-body">

Attach a per-file comment.

</div>
</article>

<article class="doc-entry" id="v-file-with-level">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">file-with-level</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/flate/#t-Compression" title="text/flate.Compression">Compression</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-File" title="text/zip.File">File</a></code><span class="doc-sig-links"><a href="#v-file-with-level" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L359" title="View source at line 359">Source</a></span></div>
<div class="doc-body">

A deflated file with the given name, compression level and data, no mode, no comment and no modification time.
Names ending in a slash are written as directories, always stored and without data.

</div>
</article>

<article class="doc-entry" id="v-file-with-mode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">file-with-mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-File" title="text/zip.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-File" title="text/zip.File">File</a></code><span class="doc-sig-links"><a href="#v-file-with-mode" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L363" title="View source at line 363">Source</a></span></div>
<div class="doc-body">

Record Unix permission and type bits (for example 0o100644 for a regular file or 0o40755 for a directory).

</div>
</article>

<article class="doc-entry" id="v-file-with-modified">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">file-with-modified</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-File" title="text/zip.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-File" title="text/zip.File">File</a></code><span class="doc-sig-links"><a href="#v-file-with-modified" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L367" title="View source at line 367">Source</a></span></div>
<div class="doc-body">

Record a modification time in Unix seconds (UTC).

</div>
</article>

<article class="doc-entry" id="v-open">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Error" title="text/zip.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-open" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L315" title="View source at line 315">Source</a></span></div>
<div class="doc-body">

Read and verify an entry's data: stored bytes are copied, DEFLATE data is inflated, and the CRC-32
and uncompressed size must match the directory.

</div>
</article>

<article class="doc-entry" id="v-parse-directory">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-directory</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Error" title="text/zip.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Entry" title="text/zip.Entry">Entry</a>)</code><span class="doc-sig-links"><a href="#v-parse-directory" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L559" title="View source at line 559">Source</a></span></div>
<div class="doc-body">

Parse `count` central directory entries starting at byte 0 of `dir-bytes`.

</div>
</article>

<article class="doc-entry" id="v-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Error" title="text/zip.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Archive" title="text/zip.Archive">Archive</a></code><span class="doc-sig-links"><a href="#v-read" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L195" title="View source at line 195">Source</a></span></div>
<div class="doc-body">

Parse the central directory of a complete archive.

</div>
</article>

<article class="doc-entry" id="v-store">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">store</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-store" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L47" title="View source at line 47">Source</a></span></div>
<div class="doc-body">

Method code for uncompressed data.

</div>
</article>

<article class="doc-entry" id="v-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-File" title="text/zip.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/zip/#t-Error" title="text/zip.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-write" title="Permalink">#</a><a href="/packages/stdlib/text/zip/source/#L375" title="View source at line 375">Source</a></span></div>
<div class="doc-body">

Write files and an archive comment as a complete archive.

</div>
</article>
