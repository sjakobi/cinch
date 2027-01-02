# prim/sys

The syscall layer for the compile target under one name: conditional imports and re-exports select prim/sys/darwin on a Darwin target, prim/sys/linux on a Linux target, and the portable floor everywhere else, so a caller imports one module and never names an operating system.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import prim/sys</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/prim/sys/source/">View source</a><a href="/packages/search/?q=%2Bprim/sys">Search module</a><a href="/reference-sources/prim/sys.cinch" download="sys.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [prim/sys/bsd](sys/bsd.md), [prim/sys/darwin](sys/darwin.md), [prim/sys/linux](sys/linux.md), [prim/sys/portable](sys/portable.md), [prim/sys/posix](sys/posix.md), [prim/sys/windows](sys/windows.md).

<details class="doc-notes"><summary>Module notes</summary>

Prim.Sys: the operating system's filesystem calls, whichever way this
target makes them.

The syscall layer has one module per implementation kind, not one per
concept: `Prim.Sys.Darwin` binds libSystem with `foreign import ccall`,
and `Prim.Sys.Linux` issues the `syscall` instruction from `prim`
bodies. Both export the same entry names and the same `SysError`
constructors, so a caller needs one name and not two.

This module is that one name. Its imports are conditional on the
compile target's operating system, and its re-exports are conditional
with them, so the surface here is exactly the selected backend's
surface: on a Darwin target `Prim.Sys` is `Prim.Sys.Darwin` name for
name, on a Linux target it is `Prim.Sys.Linux` name for name, and a
module importing `Prim.Sys` never has to know which one it got.

The selection is fixed at compile time against the artifact's target
and never against the build host (primitive operations and inline
target IR specification section 13; modules specification section 11),
so one compiler binary cross compiling for `x86_64-unknown-linux-gnu`
selects the Linux bodies while running on a Darwin machine.

A target with neither of those (wasm32, or a Windows profile) gets
`Prim.Sys.Portable`: the same names, the same types and the same
`SysError` constructors, with every entry point answering
`Err SysIoError`. A real backend for such a target joins the other two
and the facade selects it; the portable module stays the floor, so the
facade's surface is never empty and the prelude family checks for every
profile.

</details>

<details class="doc-synopsis" open><summary>Synopsis (18 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#v-close">close</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-cpath">cpath</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cpath</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-create">create</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">create</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-error-of">error-of</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-of</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a></code></li><li><a class="syn-name" href="#v-fstat-into">fstat-into</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fstat-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-fsync">fsync</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fsync</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-getpid">getpid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">getpid</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-lseek">lseek</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lseek</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-mkdir">mkdir</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mkdir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-o-rdonly">o-rdonly</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">o-rdonly</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-open-read">open-read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">open-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-read">read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-rename">rename</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rename</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-seek-end">seek-end</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">seek-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-seek-set">seek-set</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">seek-set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-unlink">unlink</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unlink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-write">write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/prim/sys/linux/source/#L81" title="View source at line 81">Source</a></span></div>
<div class="doc-body">

What the kernel said, named. The same constructors as the Darwin
module's, so a caller's mapping is written once.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-NotFound"><code><strong class="tok-constructor">NotFound</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a></code></li><li id="k-PermissionDenied"><code><strong class="tok-constructor">PermissionDenied</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a></code></li><li id="k-AlreadyExists"><code><strong class="tok-constructor">AlreadyExists</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a></code></li><li id="k-NotADirectory"><code><strong class="tok-constructor">NotADirectory</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a></code></li><li id="k-IsADirectory"><code><strong class="tok-constructor">IsADirectory</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a></code></li><li id="k-InvalidName"><code><strong class="tok-constructor">InvalidName</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a></code></li><li id="k-IoError"><code><strong class="tok-constructor">IoError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-close">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-close" title="Permalink">#</a><a href="/packages/stdlib/prim/sys/linux/source/#L988" title="View source at line 988">Source</a></span></div>
<div class="doc-body">

Close `fd`.

</div>
</article>

<article class="doc-entry" id="v-cpath">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cpath</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-cpath" title="Permalink">#</a><a href="/packages/stdlib/prim/sys/linux/source/#L944" title="View source at line 944">Source</a></span></div>
<div class="doc-body">

`s` as a C string, the same shape as the Darwin module's.

</div>
</article>

<article class="doc-entry" id="v-create">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">create</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-create" title="Permalink">#</a><a href="/packages/stdlib/prim/sys/linux/source/#L969" title="View source at line 969">Source</a></span></div>
<div class="doc-body">

Create or truncate `path` for writing: the descriptor.

</div>
</article>

<article class="doc-entry" id="v-error-of">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-of</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a></code><span class="doc-sig-links"><a href="#v-error-of" title="Permalink">#</a><a href="/packages/stdlib/prim/sys/linux/source/#L921" title="View source at line 921">Source</a></span></div>
<div class="doc-body">

The kernel's negative return as the named vocabulary. The six numbers
are fixed by POSIX; anything else is `SysIoError`.

</div>
</article>

<article class="doc-entry" id="v-fstat-into">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fstat-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-fstat-into" title="Permalink">#</a><a href="/packages/stdlib/prim/sys/linux/source/#L1033" title="View source at line 1033">Source</a></span></div>
<div class="doc-body">

Fill `buf` with the raw `struct stat` of `path`. The layout belongs
to the caller that reads the fields out of it.

</div>
</article>

<article class="doc-entry" id="v-fsync">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fsync</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-fsync" title="Permalink">#</a><a href="/packages/stdlib/prim/sys/linux/source/#L1026" title="View source at line 1026">Source</a></span></div>
<div class="doc-body">

Flush `fd` to the storage device.

</div>
</article>

<article class="doc-entry" id="v-getpid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">getpid</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-getpid" title="Permalink">#</a><a href="/packages/stdlib/prim/sys/linux/source/#L1042" title="View source at line 1042">Source</a></span></div>
<div class="doc-body">

This process's own id.

</div>
</article>

<article class="doc-entry" id="v-lseek">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lseek</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-lseek" title="Permalink">#</a><a href="/packages/stdlib/prim/sys/linux/source/#L994" title="View source at line 994">Source</a></span></div>
<div class="doc-body">

Move `fd`'s offset.

</div>
</article>

<article class="doc-entry" id="v-mkdir">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mkdir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-mkdir" title="Permalink">#</a><a href="/packages/stdlib/prim/sys/linux/source/#L1008" title="View source at line 1008">Source</a></span></div>
<div class="doc-body">

Create the directory `path`, one level.

</div>
</article>

<article class="doc-entry" id="v-o-rdonly">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">o-rdonly</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-o-rdonly" title="Permalink">#</a><a href="/packages/stdlib/prim/sys/linux/source/#L96" title="View source at line 96">Source</a></span></div>
<div class="doc-body">

`O_RDONLY`.

</div>
</article>

<article class="doc-entry" id="v-open-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">open-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-open-read" title="Permalink">#</a><a href="/packages/stdlib/prim/sys/linux/source/#L963" title="View source at line 963">Source</a></span></div>
<div class="doc-body">

Open `path` for reading: the descriptor.

</div>
</article>

<article class="doc-entry" id="v-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-read" title="Permalink">#</a><a href="/packages/stdlib/prim/sys/linux/source/#L975" title="View source at line 975">Source</a></span></div>
<div class="doc-body">

Read up to `count` bytes of `fd` into `buf` at `at`: the count read.

</div>
</article>

<article class="doc-entry" id="v-rename">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rename</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-rename" title="Permalink">#</a><a href="/packages/stdlib/prim/sys/linux/source/#L998" title="View source at line 998">Source</a></span></div>
<div class="doc-body">

Rename `from` onto `dst`, atomically.

</div>
</article>

<article class="doc-entry" id="v-seek-end">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">seek-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-seek-end" title="Permalink">#</a><a href="/packages/stdlib/prim/sys/linux/source/#L113" title="View source at line 113">Source</a></span></div>
<div class="doc-body">

`SEEK_END`.

</div>
</article>

<article class="doc-entry" id="v-seek-set">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">seek-set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-seek-set" title="Permalink">#</a><a href="/packages/stdlib/prim/sys/linux/source/#L109" title="View source at line 109">Source</a></span></div>
<div class="doc-body">

`SEEK_SET`.

</div>
</article>

<article class="doc-entry" id="v-unlink">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unlink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-unlink" title="Permalink">#</a><a href="/packages/stdlib/prim/sys/linux/source/#L1018" title="View source at line 1018">Source</a></span></div>
<div class="doc-body">

Remove the name `path` with `unlinkat`'s flag word: 0 removes a file
or a link, `sys-at-removedir` (0x200) an empty directory. The flag is
spelled out so the caller owns the choice.

</div>
</article>

<article class="doc-entry" id="v-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/prim/sys/linux/#t-Error" title="prim/sys/linux.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-write" title="Permalink">#</a><a href="/packages/stdlib/prim/sys/linux/source/#L982" title="View source at line 982">Source</a></span></div>
<div class="doc-body">

Write up to `count` bytes of `buf` from `at` to `fd`: the count
written.

</div>
</article>
