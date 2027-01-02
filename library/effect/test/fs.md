# effect/test/fs

Immutable in-memory MapFs with synthesized directories, path validation, globbing, subtrees and filesystem conformance checks.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/test/fs</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/test/fs/source/">View source</a><a href="/packages/search/?q=%2Beffect/test/fs">Search module</a><a href="/reference-sources/effect/test/fs.cinch" download="fs.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/semigroup](../../algebra/semigroup.md), [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [data/map](../../data/map.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [effect/stream](../stream.md), [text/path](../../text/path.md).

<details class="doc-notes"><summary>Module notes</summary>

Immutable in-memory test filesystem and conformance verification suite.
Models slash-separated relative paths, automatic parent directory synthesis,
lexical directory listings, shell-pattern globbing, subtree projection,
stream opening, and full structural conformance checks.

</details>

<details class="doc-synopsis"><summary>Synopsis (33 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-MapDirEntry">MapDirEntry</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MapDirEntry</strong></code></li><li><a class="syn-name" href="#t-MapFile">MapFile</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MapFile</strong></code></li><li><a class="syn-name" href="#t-MapFileInfo">MapFileInfo</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MapFileInfo</strong></code></li><li><a class="syn-name" href="#t-MapFs">MapFs</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MapFs</strong></code></li><li><a class="syn-name" href="#t-MapFsError">MapFsError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MapFsError</strong></code></li><li><a class="syn-name" href="#v-dir-entry-info">dir-entry-info</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dir-entry-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapDirEntry" title="effect/test/fs.MapDirEntry">MapDirEntry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFileInfo" title="effect/test/fs.MapFileInfo">MapFileInfo</a></code></li><li><a class="syn-name" href="#v-dir-entry-is-dir">dir-entry-is-dir</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dir-entry-is-dir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapDirEntry" title="effect/test/fs.MapDirEntry">MapDirEntry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-dir-entry-name">dir-entry-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dir-entry-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapDirEntry" title="effect/test/fs.MapDirEntry">MapDirEntry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-dir-entry-type">dir-entry-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dir-entry-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapDirEntry" title="effect/test/fs.MapDirEntry">MapDirEntry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-file-info-is-dir">file-info-is-dir</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">file-info-is-dir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFileInfo" title="effect/test/fs.MapFileInfo">MapFileInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-file-info-mod-time">file-info-mod-time</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">file-info-mod-time</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFileInfo" title="effect/test/fs.MapFileInfo">MapFileInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-file-info-mode">file-info-mode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">file-info-mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFileInfo" title="effect/test/fs.MapFileInfo">MapFileInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-file-info-name">file-info-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">file-info-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFileInfo" title="effect/test/fs.MapFileInfo">MapFileInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-file-info-size">file-info-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">file-info-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFileInfo" title="effect/test/fs.MapFileInfo">MapFileInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-fs">fs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-map-dir">map-dir</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-dir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFile" title="effect/test/fs.MapFile">MapFile</a></code></li><li><a class="syn-name" href="#v-map-file">map-file</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-file</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFile" title="effect/test/fs.MapFile">MapFile</a></code></li><li><a class="syn-name" href="#v-map-file-data">map-file-data</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-file-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFile" title="effect/test/fs.MapFile">MapFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-map-file-is-dir">map-file-is-dir</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-file-is-dir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFile" title="effect/test/fs.MapFile">MapFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-map-file-mod-time">map-file-mod-time</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-file-mod-time</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFile" title="effect/test/fs.MapFile">MapFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-map-file-mode">map-file-mode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-file-mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFile" title="effect/test/fs.MapFile">MapFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-map-fs-empty">map-fs-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-fs-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a></code></li><li><a class="syn-name" href="#v-map-fs-error-message">map-fs-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-fs-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFsError" title="effect/test/fs.MapFsError">MapFsError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-map-fs-from-list">map-fs-from-list</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-fs-from-list</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFile" title="effect/test/fs.MapFile">MapFile</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a></code></li><li><a class="syn-name" href="#v-map-fs-glob">map-fs-glob</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-fs-glob</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFsError" title="effect/test/fs.MapFsError">MapFsError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code></li><li><a class="syn-name" href="#v-map-fs-insert">map-fs-insert</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-fs-insert</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFile" title="effect/test/fs.MapFile">MapFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a></code></li><li><a class="syn-name" href="#v-map-fs-open-reader">map-fs-open-reader</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-fs-open-reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFsError" title="effect/test/fs.MapFsError">MapFsError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code></li><li><a class="syn-name" href="#v-map-fs-read-dir">map-fs-read-dir</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-fs-read-dir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFsError" title="effect/test/fs.MapFsError">MapFsError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapDirEntry" title="effect/test/fs.MapDirEntry">MapDirEntry</a>)</code></li><li><a class="syn-name" href="#v-map-fs-read-file">map-fs-read-file</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-fs-read-file</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFsError" title="effect/test/fs.MapFsError">MapFsError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-map-fs-stat">map-fs-stat</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-fs-stat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFsError" title="effect/test/fs.MapFsError">MapFsError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFileInfo" title="effect/test/fs.MapFileInfo">MapFileInfo</a></code></li><li><a class="syn-name" href="#v-map-fs-sub">map-fs-sub</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-fs-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFsError" title="effect/test/fs.MapFsError">MapFsError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a></code></li><li><a class="syn-name" href="#v-mode-dir">mode-dir</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mode-dir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-valid-path">valid-path</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">valid-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-MapDirEntry">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MapDirEntry</strong></code><span class="doc-sig-links"><a href="#t-MapDirEntry" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L102" title="View source at line 102">Source</a></span></div>
<div class="doc-body">

A single entry returned by map-fs-read-dir.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MapDirEntry"><code><strong class="tok-constructor">MapDirEntry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFileInfo" title="effect/test/fs.MapFileInfo">MapFileInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapDirEntry" title="effect/test/fs.MapDirEntry">MapDirEntry</a></code><div class="doc-child-prose">Entry base name, directory flag, type mode bits, and full metadata.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-MapFile">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MapFile</strong></code><span class="doc-sig-links"><a href="#t-MapFile" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L47" title="View source at line 47">Source</a></span></div>
<div class="doc-body">

A single file or explicit directory stored in a MapFs.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MapFile"><code><strong class="tok-constructor">MapFile</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFile" title="effect/test/fs.MapFile">MapFile</a></code><div class="doc-child-prose">File payload bytes, mode bits, modification timestamp in Unix seconds, and directory flag.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-MapFileInfo">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MapFileInfo</strong></code><span class="doc-sig-links"><a href="#t-MapFileInfo" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L77" title="View source at line 77">Source</a></span></div>
<div class="doc-body">

Metadata describing a file or directory within a MapFs.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MapFileInfo"><code><strong class="tok-constructor">MapFileInfo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFileInfo" title="effect/test/fs.MapFileInfo">MapFileInfo</a></code><div class="doc-child-prose">Base name, byte size (zero for directories), mode bits, modification time, and directory flag.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-MapFs">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MapFs</strong></code><span class="doc-sig-links"><a href="#t-MapFs" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L145" title="View source at line 145">Source</a></span></div>
<div class="doc-body">

An immutable in-memory filesystem keyed by slash-separated relative paths.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MapFs"><code><strong class="tok-constructor">MapFs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFile" title="effect/test/fs.MapFile">MapFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a></code><div class="doc-child-prose">Ordered map from relative path strings to snapshotted MapFile values.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-MapFsError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MapFsError</strong></code><span class="doc-sig-links"><a href="#t-MapFsError" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L123" title="View source at line 123">Source</a></span></div>
<div class="doc-body">

Named errors returned by MapFs operations.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidPath"><code><strong class="tok-constructor">InvalidPath</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFsError" title="effect/test/fs.MapFsError">MapFsError</a></code><div class="doc-child-prose">The supplied path violated relative slash-separated path rules.</div></li><li id="k-NotFound"><code><strong class="tok-constructor">NotFound</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFsError" title="effect/test/fs.MapFsError">MapFsError</a></code><div class="doc-child-prose">No file or synthesized directory existed at the given path.</div></li><li id="k-IsDirectory"><code><strong class="tok-constructor">IsDirectory</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFsError" title="effect/test/fs.MapFsError">MapFsError</a></code><div class="doc-child-prose">A file-only operation was invoked on a directory.</div></li><li id="k-NotDirectory"><code><strong class="tok-constructor">NotDirectory</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFsError" title="effect/test/fs.MapFsError">MapFsError</a></code><div class="doc-child-prose">A directory-only operation was invoked on a regular file.</div></li><li id="k-BadPattern"><code><strong class="tok-constructor">BadPattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFsError" title="effect/test/fs.MapFsError">MapFsError</a></code><div class="doc-child-prose">A glob pattern had invalid shell-pattern syntax.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-dir-entry-info">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dir-entry-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapDirEntry" title="effect/test/fs.MapDirEntry">MapDirEntry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFileInfo" title="effect/test/fs.MapFileInfo">MapFileInfo</a></code><span class="doc-sig-links"><a href="#v-dir-entry-info" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L119" title="View source at line 119">Source</a></span></div>
<div class="doc-body">

Return the full MapFileInfo associated with a directory entry.

</div>
</article>

<article class="doc-entry" id="v-dir-entry-is-dir">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dir-entry-is-dir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapDirEntry" title="effect/test/fs.MapDirEntry">MapDirEntry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-dir-entry-is-dir" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L111" title="View source at line 111">Source</a></span></div>
<div class="doc-body">

Report whether a directory entry refers to a subdirectory.

</div>
</article>

<article class="doc-entry" id="v-dir-entry-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dir-entry-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapDirEntry" title="effect/test/fs.MapDirEntry">MapDirEntry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-dir-entry-name" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L107" title="View source at line 107">Source</a></span></div>
<div class="doc-body">

Return the base name of a directory entry.

</div>
</article>

<article class="doc-entry" id="v-dir-entry-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dir-entry-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapDirEntry" title="effect/test/fs.MapDirEntry">MapDirEntry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-dir-entry-type" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L115" title="View source at line 115">Source</a></span></div>
<div class="doc-body">

Return the file type mode bits for a directory entry.

</div>
</article>

<article class="doc-entry" id="v-file-info-is-dir">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">file-info-is-dir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFileInfo" title="effect/test/fs.MapFileInfo">MapFileInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-file-info-is-dir" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L98" title="View source at line 98">Source</a></span></div>
<div class="doc-body">

Report whether the described entry is a directory.

</div>
</article>

<article class="doc-entry" id="v-file-info-mod-time">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">file-info-mod-time</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFileInfo" title="effect/test/fs.MapFileInfo">MapFileInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-file-info-mod-time" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L94" title="View source at line 94">Source</a></span></div>
<div class="doc-body">

Return the modification timestamp recorded for the entry.

</div>
</article>

<article class="doc-entry" id="v-file-info-mode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">file-info-mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFileInfo" title="effect/test/fs.MapFileInfo">MapFileInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-file-info-mode" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L90" title="View source at line 90">Source</a></span></div>
<div class="doc-body">

Return the mode bits recorded for the entry.

</div>
</article>

<article class="doc-entry" id="v-file-info-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">file-info-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFileInfo" title="effect/test/fs.MapFileInfo">MapFileInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-file-info-name" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L82" title="View source at line 82">Source</a></span></div>
<div class="doc-body">

Return the base name of the described entry, or "." for the root directory.

</div>
</article>

<article class="doc-entry" id="v-file-info-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">file-info-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFileInfo" title="effect/test/fs.MapFileInfo">MapFileInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-file-info-size" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L86" title="View source at line 86">Source</a></span></div>
<div class="doc-body">

Return the payload size in bytes (zero for directories).

</div>
</article>

<article class="doc-entry" id="v-fs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-fs" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L480" title="View source at line 480">Source</a></span></div>
<div class="doc-body">

Run structural conformance checks on a MapFs and verify expected paths.
If expected is empty, the filesystem must contain no entries beneath root ".".
Otherwise, every listed path must exist and pass metadata, listing, read, glob,
subtree, and invalid-path rejection checks.

</div>
</article>

<article class="doc-entry" id="v-map-dir">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-dir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFile" title="effect/test/fs.MapFile">MapFile</a></code><span class="doc-sig-links"><a href="#v-map-dir" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L56" title="View source at line 56">Source</a></span></div>
<div class="doc-body">

Construct an explicit empty directory MapFile with the given permission bits and timestamp.

</div>
</article>

<article class="doc-entry" id="v-map-file">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-file</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFile" title="effect/test/fs.MapFile">MapFile</a></code><span class="doc-sig-links"><a href="#v-map-file" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L52" title="View source at line 52">Source</a></span></div>
<div class="doc-body">

Construct a regular MapFile with default mode and zero modification time.

</div>
</article>

<article class="doc-entry" id="v-map-file-data">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-file-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFile" title="effect/test/fs.MapFile">MapFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-map-file-data" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L60" title="View source at line 60">Source</a></span></div>
<div class="doc-body">

Read a fresh copy of the payload bytes stored in a MapFile.

</div>
</article>

<article class="doc-entry" id="v-map-file-is-dir">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-file-is-dir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFile" title="effect/test/fs.MapFile">MapFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-map-file-is-dir" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L72" title="View source at line 72">Source</a></span></div>
<div class="doc-body">

Report whether a MapFile represents a directory via its flag or directory mode bit.

</div>
</article>

<article class="doc-entry" id="v-map-file-mod-time">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-file-mod-time</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFile" title="effect/test/fs.MapFile">MapFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-map-file-mod-time" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L68" title="View source at line 68">Source</a></span></div>
<div class="doc-body">

Return the modification timestamp of a MapFile.

</div>
</article>

<article class="doc-entry" id="v-map-file-mode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-file-mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFile" title="effect/test/fs.MapFile">MapFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-map-file-mode" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L64" title="View source at line 64">Source</a></span></div>
<div class="doc-body">

Return the mode bits of a MapFile.

</div>
</article>

<article class="doc-entry" id="v-map-fs-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-fs-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a></code><span class="doc-sig-links"><a href="#v-map-fs-empty" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L166" title="View source at line 166">Source</a></span></div>
<div class="doc-body">

Create an empty in-memory filesystem containing only the synthesized root directory ".".

</div>
</article>

<article class="doc-entry" id="v-map-fs-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-fs-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFsError" title="effect/test/fs.MapFsError">MapFsError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-map-fs-error-message" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L136" title="View source at line 136">Source</a></span></div>
<div class="doc-body">

Render a human-readable diagnostic for a MapFsError.

</div>
</article>

<article class="doc-entry" id="v-map-fs-from-list">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-fs-from-list</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFile" title="effect/test/fs.MapFile">MapFile</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a></code><span class="doc-sig-links"><a href="#v-map-fs-from-list" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L175" title="View source at line 175">Source</a></span></div>
<div class="doc-body">

Construct a MapFs from a list of (path, file) pairs, keeping later entries on duplicate keys.

</div>
</article>

<article class="doc-entry" id="v-map-fs-glob">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-fs-glob</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFsError" title="effect/test/fs.MapFsError">MapFsError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code><span class="doc-sig-links"><a href="#v-map-fs-glob" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L427" title="View source at line 427">Source</a></span></div>
<div class="doc-body">

Find all paths in a MapFs matching a shell pattern in ascending lexical order.

</div>
</article>

<article class="doc-entry" id="v-map-fs-insert">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-fs-insert</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFile" title="effect/test/fs.MapFile">MapFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a></code><span class="doc-sig-links"><a href="#v-map-fs-insert" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L170" title="View source at line 170">Source</a></span></div>
<div class="doc-body">

Insert or replace a single path entry in a MapFs, snapshotting its byte payload.

</div>
</article>

<article class="doc-entry" id="v-map-fs-open-reader">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-fs-open-reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFsError" title="effect/test/fs.MapFsError">MapFsError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code><span class="doc-sig-links"><a href="#v-map-fs-open-reader" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L323" title="View source at line 323">Source</a></span></div>
<div class="doc-body">

Open a regular file in a MapFs as an Effect.Stream ByteReader.

</div>
</article>

<article class="doc-entry" id="v-map-fs-read-dir">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-fs-read-dir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFsError" title="effect/test/fs.MapFsError">MapFsError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapDirEntry" title="effect/test/fs.MapDirEntry">MapDirEntry</a>)</code><span class="doc-sig-links"><a href="#v-map-fs-read-dir" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L329" title="View source at line 329">Source</a></span></div>
<div class="doc-body">

List direct children of a directory in ascending lexical order, deduplicating synthesized subdirectories.

</div>
</article>

<article class="doc-entry" id="v-map-fs-read-file">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-fs-read-file</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFsError" title="effect/test/fs.MapFsError">MapFsError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-map-fs-read-file" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L307" title="View source at line 307">Source</a></span></div>
<div class="doc-body">

Read the complete byte contents of a regular file.

</div>
</article>

<article class="doc-entry" id="v-map-fs-stat">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-fs-stat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFsError" title="effect/test/fs.MapFsError">MapFsError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFileInfo" title="effect/test/fs.MapFileInfo">MapFileInfo</a></code><span class="doc-sig-links"><a href="#v-map-fs-stat" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L292" title="View source at line 292">Source</a></span></div>
<div class="doc-body">

Inspect metadata for a file or directory, synthesizing parent directories automatically.

</div>
</article>

<article class="doc-entry" id="v-map-fs-sub">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-fs-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFsError" title="effect/test/fs.MapFsError">MapFsError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/fs/#t-MapFs" title="effect/test/fs.MapFs">MapFs</a></code><span class="doc-sig-links"><a href="#v-map-fs-sub" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L370" title="View source at line 370">Source</a></span></div>
<div class="doc-body">

Project a subdirectory of a MapFs into a new MapFs rooted at that directory.

</div>
</article>

<article class="doc-entry" id="v-mode-dir">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mode-dir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-mode-dir" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L39" title="View source at line 39">Source</a></span></div>
<div class="doc-body">

Mode bit marking a directory entry (bit 31, matching POSIX/virtual filesystem directory flag).

</div>
</article>

<article class="doc-entry" id="v-valid-path">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">valid-path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-valid-path" title="Permalink">#</a><a href="/packages/stdlib/effect/test/fs/source/#L235" title="View source at line 235">Source</a></span></div>
<div class="doc-body">

Validate a relative slash-separated filesystem path.
"." is valid for the root directory; empty paths, leading or trailing slashes,
empty segments ("//"), and "." or ".." components are rejected.

</div>
</article>
