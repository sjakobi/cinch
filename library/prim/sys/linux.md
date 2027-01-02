# prim/sys/linux

The Linux half of the syscall layer: prim bodies that issue syscall with the pinned number per architecture (x86_64 and aarch64), with the kernel negative result mapped to the same named errors as the Darwin module.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import prim/sys/linux</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/prim/sys/linux/source/">View source</a><a href="/packages/search/?q=%2Bprim/sys/linux">Search module</a><a href="/reference-sources/prim/sys/linux.cinch" download="linux.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../../algebra/arithmetic.md), [data/bytes](../../data/bytes.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/result](../../data/result.md), [data/string](../../data/string.md).

<details class="doc-notes"><summary>Module notes</summary>

Prim.Sys.Linux: the Linux filesystem calls, in Cinch, on the `syscall`
instruction.

This module is the Linux half of the syscall layer the design says
belongs in the language (design/base-as-a-package.md section 5). Unlike
Darwin, Linux has a stable syscall ABI, so there is no C library in the
path: every entry here is a `prim` whose `unsafe llvm` body issues
`syscall` (x86_64) or `svc #0` (aarch64) with the number pinned in the
body itself.

#### NOT EXECUTED ON ANY MACHINE AS OF THIS WRITING

The development machine is macOS arm64, so this module has been
checked, emitted, assembled and linked but never run: its bodies would
issue Linux syscall numbers to the Darwin kernel and trap. Treat the
numbers below as unverified until a Linux machine runs a program that
imports this module. The arch that emitted here is aarch64
(`cinch emit-ir` on a program that imports the module shows
`call i64 asm sideeffect "mov x0, ... svc #0 ..."`).

#### One file, two architectures

A prim body can be gated on the compile target: `when arch aarch64`,
`when os linux`, or both as one body's conjunction, and the checker
selects the matching body against the target profile (pinned by
`seed/tests/prim.rs`'s `platform_gated_asm_bodies_select_per_arch`
and `clauses_on_one_body_are_a_conjunction`). That is why the two
architectures live in one module here: the architecture is expressible
in the body, so no per-architecture split is needed. `Prim.Sys.Darwin`
is a separate module because its implementation differs in kind (a
libSystem call rather than a `syscall` instruction), not because a
`when` clause cannot see the operating system.

Every primitive also carries a portable baseline body (the `llvm` one
after the two `when` bodies) that answers the kernel's `ENOSYS`, 38
negated. On an architecture with no pinned numbers that is what a call
reports: "this route is not implemented here", which is a named `Err`
rather than a wrong number sent to a kernel. The baseline is also what
keeps this module checkable, and therefore part of the prelude, on a
target such as wasm32 that has neither body.

#### The clobbers are the point

`syscall` destroys `rcx` and `r11` on x86_64 and the number register on
aarch64, so every constraint string names them (`~{rcx}`, `~{r11}`,
`~{x8}`) beside `~{memory}`. The `asm { ... }` body form takes its
constraints from the parameter classes only and cannot name a clobber,
which is why these bodies are written as `unsafe llvm` with the
constraints spelled out. `\0A` is the newline separator inside a `llvm`
body and survives the lexer because that body is verbatim text.

#### The error convention

The kernel answers `-errno` in the return register, so the wrapper
compares the raw value (there is no error slot to read on this path)
and maps the six POSIX-fixed numbers onto `SysError`, whose
constructors `Effect.Fs` maps onto its own named vocabulary. The
constructor names are the same as `Prim.Sys.Darwin`'s, so the two
modules swap with one import line.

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
