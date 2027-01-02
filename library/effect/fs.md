# effect/fs

Filesystem reads/writes, directory and metadata operations, with Path values and named Result errors.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/fs</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/fs/source/">View source</a><a href="/packages/search/?q=%2Beffect/fs">Search module</a><a href="/reference-sources/effect/fs.cinch" download="fs.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [data/bytes](../data/bytes.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/path](../data/path.md), [data/result](../data/result.md), [data/string](../data/string.md), [effect/dispose](dispose.md), [effect/throw](throw.md), [prim/sys](../prim/sys.md), [relation/eq](../relation/eq.md), [relation/ord](../relation/ord.md).

<details class="doc-notes"><summary>Module notes</summary>

Effect.Fs: the filesystem capability (P34, the platform layer).

The operations read, write, list, stat and atomically rename
filesystem bytes, under `[IO]` in the mold of the
runtime's `IO` operations (decision D45: the filesystem is
consulted at runtime through the capability, never ambient at
compile time; a `stage` body cannot reach it, see Effect.Clock's
header). Paths are `Data.Path` values; content is `Bytes`; every
failure is a NAMED `FsError` value in a `Result` (the house style:
`Text.Parse`'s named vocabulary shape), never a fault.

Read, write and rename issue their calls in Cinch through `Prim.Sys`, the
facade over the platform layer: on a Darwin target it re-exports
`Prim.Sys.Darwin`, which binds `open`/`creat`/`read`/`write`/`close`/
`lseek` with `foreign import ccall`, and on a Linux target it
re-exports `Prim.Sys.Linux`, which carries the same entry points as
`prim` bodies that issue `syscall`. Both answer the same `SysError`
constructors, which map one for one onto the named constructors below
(`NotFound` ... `IoError`). The import line here is the same for every
target: the selection is the compile target's, made in the facade.

Metadata and directory listing still cross through the runtime's `cinch_fs_*` word buffers
(`seed/runtime/src/platform.rs`, the plain `foreign import ccall`
machinery): machine scalars only, so paths and content cross through
word buffers filled and drained one byte at a time below. The error
codes those words return map onto the same named constructors, so the
two routes present one vocabulary.

Named refusals (boundaries this module deliberately does not
cross):
  non-atomic write: `fs-write` creates or truncates and is NOT
    atomic; atomic replacement is write-then-`fs-rename` (the probe
    in seed/tests/platform.rs exercises exactly that);
  partial reads: `fs-read` reads the whole file or fails (there is
    no streaming reader in the bootstrap slice);
  permissions beyond the OS's own: the error vocabulary reports
    what the OS said and nothing is widened;
  recursive listing or deletion: `fs-list` names one directory's
    entries (sorted ascending for determinism), and nothing removes
    files;
  symlinks: the OS resolves them at the call (`fs-metadata` reports
    the target's kind).

Module scheme (design/base-library.md): `Effect.*` is the effect
system's vocabulary.

</details>

<details class="doc-synopsis" open><summary>Synopsis (17 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-File">File</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">File</strong></code></li><li><a class="syn-name" href="#t-FileKind">FileKind</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FileKind</strong></code></li><li><a class="syn-name" href="#t-FileMeta">FileMeta</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FileMeta</strong></code></li><li><a class="syn-name" href="#t-FsEffect">FsEffect</a><code class="syn-sig"><span class="tok-keyword">effect</span> <strong class="doc-decl-name tok-constructor">FsEffect</strong></code></li><li><a class="syn-name" href="#v-close-file_21">close-file!</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">close-file!</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-File" title="effect/fs.File">File</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FsEffect" title="effect/fs.FsEffect">FsEffect</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-file-meta-kind">file-meta-kind</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">file-meta-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FileMeta" title="effect/fs.FileMeta">FileMeta</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FileKind" title="effect/fs.FileKind">FileKind</a></code></li><li><a class="syn-name" href="#v-file-meta-size">file-meta-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">file-meta-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FileMeta" title="effect/fs.FileMeta">FileMeta</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-list">list</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">list</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code></li><li><a class="syn-name" href="#v-metadata">metadata</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">metadata</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FileMeta" title="effect/fs.FileMeta">FileMeta</a></code></li><li><a class="syn-name" href="#v-open-file_21">open-file!</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">open-file!</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FsEffect" title="effect/fs.FsEffect">FsEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-File" title="effect/fs.File">File</a></code></li><li><a class="syn-name" href="#v-read">read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-read-file_21">read-file!</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-file!</strong>: <span class="tok-keyword">forall</span> {<span class="tok-variable">s</span>: <span class="tok-constructor">Region</span>}. <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">s</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-File" title="effect/fs.File">File</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FsEffect" title="effect/fs.FsEffect">FsEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-rename">rename</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rename</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-with-fs-file_21">with-fs-file!</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-fs-file!</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. ([<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FsEffect" title="effect/fs.FsEffect">FsEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-File" title="effect/fs.File">File</a>) <span class="tok-operator">-&gt;</span> (<span class="tok-keyword">forall</span> (<span class="tok-variable">s</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">s</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-File" title="effect/fs.File">File</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FsEffect" title="effect/fs.FsEffect">FsEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FsEffect" title="effect/fs.FsEffect">FsEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-write">write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-write-file_21">write-file!</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-file!</strong>: <span class="tok-keyword">forall</span> {<span class="tok-variable">s</span>: <span class="tok-constructor">Region</span>}. <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">s</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-File" title="effect/fs.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FsEffect" title="effect/fs.FsEffect">FsEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/effect/fs/source/#L77" title="View source at line 77">Source</a></span></div>
<div class="doc-body">

What went wrong, named (the `std::io::ErrorKind` vocabulary the
runtime maps its codes from).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-NotFound"><code><strong class="tok-constructor">NotFound</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a></code></li><li id="k-PermissionDenied"><code><strong class="tok-constructor">PermissionDenied</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a></code></li><li id="k-AlreadyExists"><code><strong class="tok-constructor">AlreadyExists</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a></code></li><li id="k-NotADirectory"><code><strong class="tok-constructor">NotADirectory</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a></code></li><li id="k-IsADirectory"><code><strong class="tok-constructor">IsADirectory</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a></code></li><li id="k-InvalidName"><code><strong class="tok-constructor">InvalidName</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a></code></li><li id="k-IoError"><code><strong class="tok-constructor">IoError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-File">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">File</strong></code><span class="doc-sig-links"><a href="#t-File" title="Permalink">#</a><a href="/packages/stdlib/effect/fs/source/#L356" title="View source at line 356">Source</a></span></div>
<div class="doc-body">

A linear open-handle owned by the `Fs` effect.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MkFsFile"><code><strong class="tok-constructor">MkFsFile</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-File" title="effect/fs.File">File</a></code></li></ul></div>
<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/dispose/#c-Dispose" title="effect/dispose.Dispose">Dispose</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-File" title="effect/fs.File">File</a> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FsEffect" title="effect/fs.FsEffect">FsEffect</a>]</code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/effect/fs/#instances">effect/fs</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-FileKind">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FileKind</strong></code><span class="doc-sig-links"><a href="#t-FileKind" title="Permalink">#</a><a href="/packages/stdlib/effect/fs/source/#L87" title="View source at line 87">Source</a></span></div>
<div class="doc-body">

What a path names.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-IsFile"><code><strong class="tok-constructor">IsFile</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FileKind" title="effect/fs.FileKind">FileKind</a></code></li><li id="k-IsDirectory"><code><strong class="tok-constructor">IsDirectory</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FileKind" title="effect/fs.FileKind">FileKind</a></code></li><li id="k-IsOther"><code><strong class="tok-constructor">IsOther</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FileKind" title="effect/fs.FileKind">FileKind</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-FileMeta">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FileMeta</strong></code><span class="doc-sig-links"><a href="#t-FileMeta" title="Permalink">#</a><a href="/packages/stdlib/effect/fs/source/#L93" title="View source at line 93">Source</a></span></div>
<div class="doc-body">

A file's metadata: its kind and its size in bytes.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-FileMeta"><code><strong class="tok-constructor">FileMeta</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FileKind" title="effect/fs.FileKind">FileKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FileMeta" title="effect/fs.FileMeta">FileMeta</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-FsEffect">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">effect</span> <strong class="doc-decl-name tok-constructor">FsEffect</strong></code><span class="doc-sig-links"><a href="#t-FsEffect" title="Permalink">#</a><a href="/packages/stdlib/effect/fs/source/#L360" title="View source at line 360">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Operations</h4><ul><li><code><span class="tok-variable">open-file!</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FsEffect" title="effect/fs.FsEffect">FsEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-File" title="effect/fs.File">File</a></code></li><li><code><span class="tok-variable">read-file!</span>: <span class="tok-keyword">forall</span> {<span class="tok-variable">s</span>: <span class="tok-constructor">Region</span>}. <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">s</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-File" title="effect/fs.File">File</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FsEffect" title="effect/fs.FsEffect">FsEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><code><span class="tok-variable">write-file!</span>: <span class="tok-keyword">forall</span> {<span class="tok-variable">s</span>: <span class="tok-constructor">Region</span>}. <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">s</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-File" title="effect/fs.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FsEffect" title="effect/fs.FsEffect">FsEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><code><span class="tok-variable">close-file!</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-File" title="effect/fs.File">File</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FsEffect" title="effect/fs.FsEffect">FsEffect</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-close-file_21">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">close-file!</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-File" title="effect/fs.File">File</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FsEffect" title="effect/fs.FsEffect">FsEffect</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-close-file_21" title="Permalink">#</a><a href="/packages/stdlib/effect/fs/source/#L364" title="View source at line 364">Source</a></span></div>
</article>

<article class="doc-entry" id="v-file-meta-kind">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">file-meta-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FileMeta" title="effect/fs.FileMeta">FileMeta</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FileKind" title="effect/fs.FileKind">FileKind</a></code><span class="doc-sig-links"><a href="#v-file-meta-kind" title="Permalink">#</a><a href="/packages/stdlib/effect/fs/source/#L96" title="View source at line 96">Source</a></span></div>
</article>

<article class="doc-entry" id="v-file-meta-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">file-meta-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FileMeta" title="effect/fs.FileMeta">FileMeta</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-file-meta-size" title="Permalink">#</a><a href="/packages/stdlib/effect/fs/source/#L100" title="View source at line 100">Source</a></span></div>
</article>

<article class="doc-entry" id="v-list">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">list</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code><span class="doc-sig-links"><a href="#v-list" title="Permalink">#</a><a href="/packages/stdlib/effect/fs/source/#L314" title="View source at line 314">Source</a></span></div>
<div class="doc-body">

The names in the directory `p`, sorted ascending (the OS listing
order is not specified; the sorted listing is this home's
observable order).

</div>
</article>

<article class="doc-entry" id="v-metadata">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">metadata</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FileMeta" title="effect/fs.FileMeta">FileMeta</a></code><span class="doc-sig-links"><a href="#v-metadata" title="Permalink">#</a><a href="/packages/stdlib/effect/fs/source/#L288" title="View source at line 288">Source</a></span></div>
<div class="doc-body">

The kind and size of what `p` names.

</div>
</article>

<article class="doc-entry" id="v-open-file_21">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">open-file!</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FsEffect" title="effect/fs.FsEffect">FsEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-File" title="effect/fs.File">File</a></code><span class="doc-sig-links"><a href="#v-open-file_21" title="Permalink">#</a><a href="/packages/stdlib/effect/fs/source/#L361" title="View source at line 361">Source</a></span></div>
</article>

<article class="doc-entry" id="v-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-read" title="Permalink">#</a><a href="/packages/stdlib/effect/fs/source/#L191" title="View source at line 191">Source</a></span></div>
<div class="doc-body">

The whole file at `p`, or the named error (missing paths report
`NotFound`).

The calls are `Prim.Sys`'s: open, the size from `lseek`, one buffer
that large, then a read loop to the buffer's end, then close. The
size is the file's length when the read starts, so a file that grows
while it is being read is read to that length; a file that shrank is
read a second time at its new length, so the answer is exactly what
the kernel produced either way.

</div>
</article>

<article class="doc-entry" id="v-read-file_21">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-file!</strong>: <span class="tok-keyword">forall</span> {<span class="tok-variable">s</span>: <span class="tok-constructor">Region</span>}. <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">s</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-File" title="effect/fs.File">File</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FsEffect" title="effect/fs.FsEffect">FsEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-read-file_21" title="Permalink">#</a><a href="/packages/stdlib/effect/fs/source/#L362" title="View source at line 362">Source</a></span></div>
</article>

<article class="doc-entry" id="v-rename">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rename</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-rename" title="Permalink">#</a><a href="/packages/stdlib/effect/fs/source/#L270" title="View source at line 270">Source</a></span></div>
<div class="doc-body">

Atomically rename `from` to `to` (POSIX `rename`: the target sees
the whole old or the whole new content, never a partial).

</div>
</article>

<article class="doc-entry" id="v-with-fs-file_21">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-fs-file!</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. ([<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FsEffect" title="effect/fs.FsEffect">FsEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-File" title="effect/fs.File">File</a>) <span class="tok-operator">-&gt;</span> (<span class="tok-keyword">forall</span> (<span class="tok-variable">s</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">s</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-File" title="effect/fs.File">File</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FsEffect" title="effect/fs.FsEffect">FsEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FsEffect" title="effect/fs.FsEffect">FsEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-with-fs-file_21" title="Permalink">#</a><a href="/packages/stdlib/effect/fs/source/#L366" title="View source at line 366">Source</a></span></div>
</article>

<article class="doc-entry" id="v-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-write" title="Permalink">#</a><a href="/packages/stdlib/effect/fs/source/#L249" title="View source at line 249">Source</a></span></div>
<div class="doc-body">

Write `content` to `p`, creating or truncating it (NOT atomic;
atomic replacement is `fs-rename`). The calls are `Prim.Sys`'s:
`creat` (the fixed argument form of the creating open), a write loop
(a write may be short), then close.

</div>
</article>

<article class="doc-entry" id="v-write-file_21">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-file!</strong>: <span class="tok-keyword">forall</span> {<span class="tok-variable">s</span>: <span class="tok-constructor">Region</span>}. <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">s</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-File" title="effect/fs.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FsEffect" title="effect/fs.FsEffect">FsEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-write-file_21" title="Permalink">#</a><a href="/packages/stdlib/effect/fs/source/#L363" title="View source at line 363">Source</a></span></div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Dispose_FsFile"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/dispose/#c-Dispose" title="effect/dispose.Dispose">Dispose</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-File" title="effect/fs.File">File</a> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-FsEffect" title="effect/fs.FsEffect">FsEffect</a>]</code> <span class="doc-inst-meta">Implicit · <code>effect/fs.Dispose_FsFile</code></span></li>
</ul>
