# effect/file

Streaming file handles, extended file metadata (stat/lstat), symbolic links, permissions (`chmod`), working directory (`getwd`/`chdir`), and `effect/stream` / `effect/stream/section` adapters under `[IO r]`.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/file</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/file/source/">View source</a><a href="/packages/search/?q=%2Beffect/file">Search module</a><a href="/reference-sources/effect/file.cinch" download="file.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/path](../data/path.md), [data/result](../data/result.md), [data/string](../data/string.md), [effect/dispose](dispose.md), [effect/fs](fs.md), [effect/stream](stream.md), [effect/stream/section](stream/section.md), [effect/throw](throw.md), [prim/sys](../prim/sys.md).

<details class="doc-notes"><summary>Module notes</summary>

Streaming file handles, extended file metadata (stat/lstat), symbolic links,
permissions (`chmod`), working directory (`getwd`/`chdir`), and `Effect.Stream`
/ `Effect.Stream.Section` adapters under `[IO]`.

</details>

<details class="doc-synopsis"><summary>Synopsis (44 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-File">File</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">File</strong></code></li><li><a class="syn-name" href="#t-FileEffect">FileEffect</a><code class="syn-sig"><span class="tok-keyword">effect</span> <strong class="doc-decl-name tok-constructor">FileEffect</strong></code></li><li><a class="syn-name" href="#t-Handle">Handle</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Handle</strong></code></li><li><a class="syn-name" href="#t-Stat">Stat</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Stat</strong></code></li><li><a class="syn-name" href="#t-StatKind">StatKind</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StatKind</strong></code></li><li><a class="syn-name" href="#v-close">close</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-create">create</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">create</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a></code></li><li><a class="syn-name" href="#v-file-handle">file-handle</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">file-handle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-flush">flush</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flush</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-fs-canonicalize">fs-canonicalize</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fs-canonicalize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a></code></li><li><a class="syn-name" href="#v-fs-chdir">fs-chdir</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fs-chdir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-fs-chmod">fs-chmod</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fs-chmod</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-fs-getwd">fs-getwd</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fs-getwd</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a></code></li><li><a class="syn-name" href="#v-fs-lstat">fs-lstat</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fs-lstat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Stat" title="effect/file.Stat">Stat</a></code></li><li><a class="syn-name" href="#v-fs-readlink">fs-readlink</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fs-readlink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a></code></li><li><a class="syn-name" href="#v-fs-stat">fs-stat</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fs-stat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Stat" title="effect/file.Stat">Stat</a></code></li><li><a class="syn-name" href="#v-fs-symlink">fs-symlink</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fs-symlink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-open">open</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a></code></li><li><a class="syn-name" href="#v-open_21">open!</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">open!</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-FileEffect" title="effect/file.FileEffect">FileEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Handle" title="effect/file.Handle">Handle</a></code></li><li><a class="syn-name" href="#v-open-flag-append">open-flag-append</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">open-flag-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-open-flag-create">open-flag-create</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">open-flag-create</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-open-flag-excl">open-flag-excl</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">open-flag-excl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-open-flag-read">open-flag-read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">open-flag-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-open-flag-truncate">open-flag-truncate</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">open-flag-truncate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-open-flag-write">open-flag-write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">open-flag-write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-open-flags">open-flags</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">open-flags</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a></code></li><li><a class="syn-name" href="#v-read">read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-read-at">read-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-read-bytes_21">read-bytes!</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-bytes!</strong>: <span class="tok-keyword">forall</span> {<span class="tok-variable">s</span>: <span class="tok-constructor">Region</span>}. <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">s</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Handle" title="effect/file.Handle">Handle</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-FileEffect" title="effect/file.FileEffect">FileEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-reader">reader</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code></li><li><a class="syn-name" href="#v-reader-at">reader-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reader-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteReaderAt" title="effect/stream/section.ByteReaderAt">ByteReaderAt</a></code></li><li><a class="syn-name" href="#v-seek">seek</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">seek</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-SeekOrigin" title="effect/stream/section.SeekOrigin">SeekOrigin</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-stat-is-dir">stat-is-dir</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stat-is-dir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Stat" title="effect/file.Stat">Stat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-stat-is-symlink">stat-is-symlink</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stat-is-symlink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Stat" title="effect/file.Stat">Stat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-stat-kind">stat-kind</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stat-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Stat" title="effect/file.Stat">Stat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-StatKind" title="effect/file.StatKind">StatKind</a></code></li><li><a class="syn-name" href="#v-stat-mode">stat-mode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stat-mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Stat" title="effect/file.Stat">Stat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-stat-mtime-ns">stat-mtime-ns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stat-mtime-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Stat" title="effect/file.Stat">Stat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-stat-size">stat-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stat-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Stat" title="effect/file.Stat">Stat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sync-close_21">sync-close!</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sync-close!</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Handle" title="effect/file.Handle">Handle</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-FileEffect" title="effect/file.FileEffect">FileEffect</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-truncate">truncate</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">truncate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-with-file_21">with-file!</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-file!</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. ([<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-FileEffect" title="effect/file.FileEffect">FileEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Handle" title="effect/file.Handle">Handle</a>) <span class="tok-operator">-&gt;</span> (<span class="tok-keyword">forall</span> (<span class="tok-variable">s</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">s</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Handle" title="effect/file.Handle">Handle</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-FileEffect" title="effect/file.FileEffect">FileEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-FileEffect" title="effect/file.FileEffect">FileEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-write">write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-write-bytes_21">write-bytes!</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-bytes!</strong>: <span class="tok-keyword">forall</span> {<span class="tok-variable">s</span>: <span class="tok-constructor">Region</span>}. <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">s</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Handle" title="effect/file.Handle">Handle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-FileEffect" title="effect/file.FileEffect">FileEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-writer">writer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-File">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">File</strong></code><span class="doc-sig-links"><a href="#t-File" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L43" title="View source at line 43">Source</a></span></div>
<div class="doc-body">

An open OS file handle owned by the runtime file handle table.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-File"><code><strong class="tok-constructor">File</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a></code><div class="doc-child-prose">Wrap the opaque runtime file handle word.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-FileEffect">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">effect</span> <strong class="doc-decl-name tok-constructor">FileEffect</strong></code><span class="doc-sig-links"><a href="#t-FileEffect" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L348" title="View source at line 348">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Operations</h4><ul><li><code><span class="tok-variable">open!</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-FileEffect" title="effect/file.FileEffect">FileEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Handle" title="effect/file.Handle">Handle</a></code></li><li><code><span class="tok-variable">read-bytes!</span>: <span class="tok-keyword">forall</span> {<span class="tok-variable">s</span>: <span class="tok-constructor">Region</span>}. <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">s</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Handle" title="effect/file.Handle">Handle</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-FileEffect" title="effect/file.FileEffect">FileEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><code><span class="tok-variable">write-bytes!</span>: <span class="tok-keyword">forall</span> {<span class="tok-variable">s</span>: <span class="tok-constructor">Region</span>}. <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">s</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Handle" title="effect/file.Handle">Handle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-FileEffect" title="effect/file.FileEffect">FileEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><code><span class="tok-variable">sync-close!</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Handle" title="effect/file.Handle">Handle</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-FileEffect" title="effect/file.FileEffect">FileEffect</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Handle">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Handle</strong></code><span class="doc-sig-links"><a href="#t-Handle" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L344" title="View source at line 344">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MkFileHandle"><code><strong class="tok-constructor">MkFileHandle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Handle" title="effect/file.Handle">Handle</a></code></li></ul></div>
<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/dispose/#c-Dispose" title="effect/dispose.Dispose">Dispose</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Handle" title="effect/file.Handle">Handle</a> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-FileEffect" title="effect/file.FileEffect">FileEffect</a>]</code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/effect/file/#instances">effect/file</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-Stat">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Stat</strong></code><span class="doc-sig-links"><a href="#t-Stat" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L87" title="View source at line 87">Source</a></span></div>
<div class="doc-body">

Extended file metadata: kind, byte size, Unix mode bits, and modification time in Unix nanoseconds.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Stat"><code><strong class="tok-constructor">Stat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-StatKind" title="effect/file.StatKind">StatKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Stat" title="effect/file.Stat">Stat</a></code><div class="doc-child-prose">Kind, size in bytes, permission/mode bits, and mtime in Unix nanoseconds.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-StatKind">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StatKind</strong></code><span class="doc-sig-links"><a href="#t-StatKind" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L76" title="View source at line 76">Source</a></span></div>
<div class="doc-body">

Detailed file kind distinguishing regular files, directories, symlinks, and special nodes.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-StatFile"><code><strong class="tok-constructor">StatFile</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-StatKind" title="effect/file.StatKind">StatKind</a></code><div class="doc-child-prose">Regular file.</div></li><li id="k-StatDir"><code><strong class="tok-constructor">StatDir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-StatKind" title="effect/file.StatKind">StatKind</a></code><div class="doc-child-prose">Directory.</div></li><li id="k-StatSymlink"><code><strong class="tok-constructor">StatSymlink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-StatKind" title="effect/file.StatKind">StatKind</a></code><div class="doc-child-prose">Symbolic link (returned by fs-lstat).</div></li><li id="k-StatOther"><code><strong class="tok-constructor">StatOther</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-StatKind" title="effect/file.StatKind">StatKind</a></code><div class="doc-child-prose">Other filesystem node (socket, FIFO, device).</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-close">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-close" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L244" title="View source at line 244">Source</a></span></div>
<div class="doc-body">

Close an open file handle. Subsequent calls on the handle return `Err InvalidName`.

</div>
</article>

<article class="doc-entry" id="v-create">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">create</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a></code><span class="doc-sig-links"><a href="#v-create" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L180" title="View source at line 180">Source</a></span></div>
<div class="doc-body">

Create or truncate a file for reading and writing (mode `0o644`).

</div>
</article>

<article class="doc-entry" id="v-file-handle">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">file-handle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-file-handle" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L48" title="View source at line 48">Source</a></span></div>
<div class="doc-body">

Extract the underlying runtime handle word of a `File`.

</div>
</article>

<article class="doc-entry" id="v-flush">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flush</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-flush" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L228" title="View source at line 228">Source</a></span></div>
<div class="doc-body">

Flush and sync buffered data to storage.

</div>
</article>

<article class="doc-entry" id="v-fs-canonicalize">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fs-canonicalize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a></code><span class="doc-sig-links"><a href="#v-fs-canonicalize" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L333" title="View source at line 333">Source</a></span></div>
<div class="doc-body">

Resolve all symbolic links and relative components to a canonical absolute path.

</div>
</article>

<article class="doc-entry" id="v-fs-chdir">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fs-chdir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-fs-chdir" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L327" title="View source at line 327">Source</a></span></div>
<div class="doc-body">

Change the current working directory of this process.

</div>
</article>

<article class="doc-entry" id="v-fs-chmod">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fs-chmod</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-fs-chmod" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L312" title="View source at line 312">Source</a></span></div>
<div class="doc-body">

Change POSIX permission bits on `p`.

</div>
</article>

<article class="doc-entry" id="v-fs-getwd">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fs-getwd</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a></code><span class="doc-sig-links"><a href="#v-fs-getwd" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L319" title="View source at line 319">Source</a></span></div>
<div class="doc-body">

Return the current working directory of this process.

</div>
</article>

<article class="doc-entry" id="v-fs-lstat">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fs-lstat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Stat" title="effect/file.Stat">Stat</a></code><span class="doc-sig-links"><a href="#v-fs-lstat" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L292" title="View source at line 292">Source</a></span></div>
<div class="doc-body">

Query extended metadata without following a final symbolic link (`lstat`).

</div>
</article>

<article class="doc-entry" id="v-fs-readlink">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fs-readlink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a></code><span class="doc-sig-links"><a href="#v-fs-readlink" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L304" title="View source at line 304">Source</a></span></div>
<div class="doc-body">

Read the target of the symbolic link at `p`.

</div>
</article>

<article class="doc-entry" id="v-fs-stat">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fs-stat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Stat" title="effect/file.Stat">Stat</a></code><span class="doc-sig-links"><a href="#v-fs-stat" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L286" title="View source at line 286">Source</a></span></div>
<div class="doc-body">

Query extended metadata following symbolic links (`stat`).

</div>
</article>

<article class="doc-entry" id="v-fs-symlink">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fs-symlink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-fs-symlink" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L298" title="View source at line 298">Source</a></span></div>
<div class="doc-body">

Create a symbolic link at `link-path` pointing to `dest`.

</div>
</article>

<article class="doc-entry" id="v-open">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a></code><span class="doc-sig-links"><a href="#v-open" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L176" title="View source at line 176">Source</a></span></div>
<div class="doc-body">

Open an existing file for reading.

</div>
</article>

<article class="doc-entry" id="v-open_21">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">open!</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-FileEffect" title="effect/file.FileEffect">FileEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Handle" title="effect/file.Handle">Handle</a></code><span class="doc-sig-links"><a href="#v-open_21" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L349" title="View source at line 349">Source</a></span></div>
</article>

<article class="doc-entry" id="v-open-flag-append">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">open-flag-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-open-flag-append" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L68" title="View source at line 68">Source</a></span></div>
<div class="doc-body">

Open flag: append writes to end of file (`16`).

</div>
</article>

<article class="doc-entry" id="v-open-flag-create">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">open-flag-create</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-open-flag-create" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L60" title="View source at line 60">Source</a></span></div>
<div class="doc-body">

Open flag: create file if missing (`4`).

</div>
</article>

<article class="doc-entry" id="v-open-flag-excl">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">open-flag-excl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-open-flag-excl" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L72" title="View source at line 72">Source</a></span></div>
<div class="doc-body">

Open flag: fail with `AlreadyExists` if file already exists (`32`, exclusive creation).

</div>
</article>

<article class="doc-entry" id="v-open-flag-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">open-flag-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-open-flag-read" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L52" title="View source at line 52">Source</a></span></div>
<div class="doc-body">

Open flag: read access (`1`).

</div>
</article>

<article class="doc-entry" id="v-open-flag-truncate">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">open-flag-truncate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-open-flag-truncate" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L64" title="View source at line 64">Source</a></span></div>
<div class="doc-body">

Open flag: truncate existing file to zero length (`8`).

</div>
</article>

<article class="doc-entry" id="v-open-flag-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">open-flag-write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-open-flag-write" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L56" title="View source at line 56">Source</a></span></div>
<div class="doc-body">

Open flag: write access (`2`).

</div>
</article>

<article class="doc-entry" id="v-open-flags">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">open-flags</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a></code><span class="doc-sig-links"><a href="#v-open-flags" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L169" title="View source at line 169">Source</a></span></div>
<div class="doc-body">

Open a file with explicit bitmask `flags` and Unix creation `mode` (0 uses OS default 0o666 masked by umask).

</div>
</article>

<article class="doc-entry" id="v-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-read" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L184" title="View source at line 184">Source</a></span></div>
<div class="doc-body">

Read up to `max-bytes` from an open file (empty `Bytes` indicates EOF).

</div>
</article>

<article class="doc-entry" id="v-read-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-read-at" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L214" title="View source at line 214">Source</a></span></div>
<div class="doc-body">

Read up to `max-bytes` starting at absolute byte `offset` without moving the file cursor.

</div>
</article>

<article class="doc-entry" id="v-read-bytes_21">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-bytes!</strong>: <span class="tok-keyword">forall</span> {<span class="tok-variable">s</span>: <span class="tok-constructor">Region</span>}. <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">s</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Handle" title="effect/file.Handle">Handle</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-FileEffect" title="effect/file.FileEffect">FileEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-read-bytes_21" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L350" title="View source at line 350">Source</a></span></div>
</article>

<article class="doc-entry" id="v-reader">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code><span class="doc-sig-links"><a href="#v-reader" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L252" title="View source at line 252">Source</a></span></div>
<div class="doc-body">

Adapt an open `File` as an `Effect.Stream.ByteReader` (borrows handle; caller closes it).

</div>
</article>

<article class="doc-entry" id="v-reader-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reader-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-ByteReaderAt" title="effect/stream/section.ByteReaderAt">ByteReaderAt</a></code><span class="doc-sig-links"><a href="#v-reader-at" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L267" title="View source at line 267">Source</a></span></div>
<div class="doc-body">

Adapt an open `File` as an `Effect.Stream.Section.ByteReaderAt` for random-access streaming (e.g. `Effect.Zip`).

</div>
</article>

<article class="doc-entry" id="v-seek">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">seek</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/section/#t-SeekOrigin" title="effect/stream/section.SeekOrigin">SeekOrigin</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-seek" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L205" title="View source at line 205">Source</a></span></div>
<div class="doc-body">

Seek an open file relative to `SeekStart`, `SeekCurrent`, or `SeekEnd`, returning the new offset.

</div>
</article>

<article class="doc-entry" id="v-stat-is-dir">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stat-is-dir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Stat" title="effect/file.Stat">Stat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-stat-is-dir" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L108" title="View source at line 108">Source</a></span></div>
<div class="doc-body">

Whether the stat describes a directory.

</div>
</article>

<article class="doc-entry" id="v-stat-is-symlink">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stat-is-symlink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Stat" title="effect/file.Stat">Stat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-stat-is-symlink" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L112" title="View source at line 112">Source</a></span></div>
<div class="doc-body">

Whether the stat describes a symbolic link.

</div>
</article>

<article class="doc-entry" id="v-stat-kind">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stat-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Stat" title="effect/file.Stat">Stat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-StatKind" title="effect/file.StatKind">StatKind</a></code><span class="doc-sig-links"><a href="#v-stat-kind" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L92" title="View source at line 92">Source</a></span></div>
<div class="doc-body">

File kind reported by `fs-stat` or `fs-lstat`.

</div>
</article>

<article class="doc-entry" id="v-stat-mode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stat-mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Stat" title="effect/file.Stat">Stat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-stat-mode" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L100" title="View source at line 100">Source</a></span></div>
<div class="doc-body">

Unix permission bits (e.g. `0o644` = 420, `0o755` = 493).

</div>
</article>

<article class="doc-entry" id="v-stat-mtime-ns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stat-mtime-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Stat" title="effect/file.Stat">Stat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-stat-mtime-ns" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L104" title="View source at line 104">Source</a></span></div>
<div class="doc-body">

Modification time in nanoseconds since the Unix epoch.

</div>
</article>

<article class="doc-entry" id="v-stat-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stat-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Stat" title="effect/file.Stat">Stat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-stat-size" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L96" title="View source at line 96">Source</a></span></div>
<div class="doc-body">

File size in bytes.

</div>
</article>

<article class="doc-entry" id="v-sync-close_21">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sync-close!</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Handle" title="effect/file.Handle">Handle</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-FileEffect" title="effect/file.FileEffect">FileEffect</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-sync-close_21" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L352" title="View source at line 352">Source</a></span></div>
</article>

<article class="doc-entry" id="v-truncate">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">truncate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-truncate" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L235" title="View source at line 235">Source</a></span></div>
<div class="doc-body">

Truncate or extend an open file to `size` bytes.

</div>
</article>

<article class="doc-entry" id="v-with-file_21">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-file!</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. ([<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-FileEffect" title="effect/file.FileEffect">FileEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Handle" title="effect/file.Handle">Handle</a>) <span class="tok-operator">-&gt;</span> (<span class="tok-keyword">forall</span> (<span class="tok-variable">s</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">s</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Handle" title="effect/file.Handle">Handle</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-FileEffect" title="effect/file.FileEffect">FileEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-FileEffect" title="effect/file.FileEffect">FileEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-with-file_21" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L354" title="View source at line 354">Source</a></span></div>
</article>

<article class="doc-entry" id="v-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-write" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L196" title="View source at line 196">Source</a></span></div>
<div class="doc-body">

Write `bs` to an open file, returning the number of bytes written.

</div>
</article>

<article class="doc-entry" id="v-write-bytes_21">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-bytes!</strong>: <span class="tok-keyword">forall</span> {<span class="tok-variable">s</span>: <span class="tok-constructor">Region</span>}. <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">s</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Handle" title="effect/file.Handle">Handle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-FileEffect" title="effect/file.FileEffect">FileEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-write-bytes_21" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L351" title="View source at line 351">Source</a></span></div>
</article>

<article class="doc-entry" id="v-writer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-File" title="effect/file.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code><span class="doc-sig-links"><a href="#v-writer" title="Permalink">#</a><a href="/packages/stdlib/effect/file/source/#L260" title="View source at line 260">Source</a></span></div>
<div class="doc-body">

Adapt an open `File` as an `Effect.Stream.ByteWriter` (borrows handle; caller closes it).

</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Dispose_FileHandle"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/dispose/#c-Dispose" title="effect/dispose.Dispose">Dispose</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-Handle" title="effect/file.Handle">Handle</a> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/file/#t-FileEffect" title="effect/file.FileEffect">FileEffect</a>]</code> <span class="doc-inst-meta">Implicit · <code>effect/file.Dispose_FileHandle</code></span></li>
</ul>
