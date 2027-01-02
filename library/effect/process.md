# effect/process

One-shot and live subprocesses, command arguments/environment additions, pipes, exit codes, and this process's arguments.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/process</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/process/source/">View source</a><a href="/packages/search/?q=%2Beffect/process">Search module</a><a href="/reference-sources/effect/process.cinch" download="process.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [data/bytes](../data/bytes.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/path](../data/path.md), [data/result](../data/result.md), [data/string](../data/string.md), [relation/eq](../relation/eq.md).

<details class="doc-notes"><summary>Module notes</summary>

Effect.Process: subprocesses over real pipes (P34, the platform
layer: the shape that drives `clang` and `lld`), one shot and live.

A `Command` names a program, its arguments and its environment
additions; `process-run` runs it with the given input on its stdin,
captures its stdout and reports its exit code, and `process-spawn`
starts a LIVE `Child` whose three stdio pipes the caller drives
(`child-write-stdin`, `child-close-stdin`, `child-read`,
`child-wait`, `child-close`), all under `[IO]` in the
mold of the runtime's `IO` operations (decision D45: subprocesses
run at runtime through the capability, never ambient at compile
time; a `stage` body reaches a subprocess only through staging's own
recorded `StageProcess` capability, and this home has no staging
path). Failures are NAMED `ProcessError` values in a `Result` (the
house style), never faults.

Two boundary conventions live here, both in
`seed/runtime/src/platform.rs`: the one-shot `cinch_proc_*`/
`cinch_buf_*` externs are plain `foreign import ccall` declarations
whose paths, arguments and output cross through runtime word buffers
one byte at a time (see Effect.Fs's bridge), while the live-child
`cinch.runtime.process*` units take `Bytes` words for the program,
the NUL-separated argument and environment words and every payload
(a long-lived child is a value stream, not a byte-at-a-time bridge).
Those units are pure at the boundary, as every `cinch.runtime.*`
intrinsic is; the `IO` discipline lives in this module's wrappers,
exactly as the primitive-type home wraps `bytesNew`.

This module also closes the argv gap that made a real bootstrap tool
impossible: `cinch_argv_*` (`cinch_argv_init`, then
`cinch_argv_count`/`cinch_argv_get`) is THIS process's own command
line, captured by the generated entry glue BEFORE any program code
runs (the native `@main` of `seed/src/codegen.rs`), and
`process-args` is the binding a program reads it with. The capture
mirrors the operating system exactly: word 0 is the program name and
the count includes it, so `process-args` reports the words AFTER the
program name, in the order they were given. An index outside the
capture is the boundary's own defined out-of-bounds fault (the
`bytesGet` convention), which only a caller walking past the count
can reach, not `process-args`.

Named refusals (boundaries this module deliberately does not
cross):
  the process's own environment: the command line is captured, the
    environment is not. It is the SAME SIZE to add (one sibling
    `cinch_env_count`/`cinch_env_get` pair over `environ`, or the
    entry's third parameter `envp`, plus one `Effect.Env`-style
    binding), and it is refused here only because environment access
    is its own home's vocabulary, not the process home's; a caller
    that needs it gets it from the same entry glue;
  a non-UTF-8 word: a command line is OS bytes, so `process-args`
    reports `ProcessInvalidArgument` instead of substituting or
    dropping text (the `fs-list` refusal, one vocabulary up);
  the live child's pipes are separate: a caller reads stdout and
    stderr on its own schedule, so a child that fills one pipe while
    the caller reads the other blocks until it is drained (there is
    no select or multiplexing here), and `child-wait` blocks, so the
    caller drains what it needs before it waits;
  stderr capture of the one-shot shape: `process-run`'s child
    inherits this process's stderr (only stdout is captured), while a
    spawned child's stderr is its own pipe;
  killing by signal: an exit code is the child's own (a signal death
    reports 128 + the signal number, the shell convention), and the
    only signal this module sends is the kill a `child-close` of an
    unreaped child does;
  a stdin payload larger than the pipe buffer while the child does
    not read: the write blocks (the worked drivers consume theirs);
  no pseudo-terminal: a child's stdio here are pipes, never a
    terminal; the terminal-backed child is its own home, `Effect.Pty`
    (`pty-spawn` and its siblings);
  an empty argument is not expressible: the argument list crosses
    NUL-separated, so an empty word between separators is refused
    (`ProcessInvalidArgument`) rather than dropped.

Module scheme (design/base-library.md): `Effect.*` is the effect
system's vocabulary.

</details>

<details class="doc-synopsis" open><summary>Synopsis (17 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Child">Child</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Child</strong></code></li><li><a class="syn-name" href="#t-Command">Command</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Command</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Stream">Stream</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Stream</strong></code></li><li><a class="syn-name" href="#v-args">args</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">args</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code></li><li><a class="syn-name" href="#v-child-close">child-close</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">child-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Child" title="effect/process.Child">Child</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-child-close-stdin">child-close-stdin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">child-close-stdin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Child" title="effect/process.Child">Child</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-child-handle">child-handle</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">child-handle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Child" title="effect/process.Child">Child</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-child-kill">child-kill</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">child-kill</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Child" title="effect/process.Child">Child</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-child-pid">child-pid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">child-pid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Child" title="effect/process.Child">Child</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-child-read">child-read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">child-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Child" title="effect/process.Child">Child</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Stream" title="effect/process.Stream">Stream</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-child-wait">child-wait</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">child-wait</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Child" title="effect/process.Child">Child</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-child-write-stdin">child-write-stdin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">child-write-stdin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Child" title="effect/process.Child">Child</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-command">command</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">command</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Command" title="effect/process.Command">Command</a></code></li><li><a class="syn-name" href="#v-command-with-env">command-with-env</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">command-with-env</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Command" title="effect/process.Command">Command</a></code></li><li><a class="syn-name" href="#v-run">run</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">run</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Command" title="effect/process.Command">Command</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-spawn">spawn</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">spawn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Command" title="effect/process.Command">Command</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Child" title="effect/process.Child">Child</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Child">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Child</strong></code><span class="doc-sig-links"><a href="#t-Child" title="Permalink">#</a><a href="/packages/stdlib/effect/process/source/#L336" title="View source at line 336">Source</a></span></div>
<div class="doc-body">

A live child with three stdio pipes of its own.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Child"><code><strong class="tok-constructor">Child</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Child" title="effect/process.Child">Child</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Command">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Command</strong></code><span class="doc-sig-links"><a href="#t-Command" title="Permalink">#</a><a href="/packages/stdlib/effect/process/source/#L110" title="View source at line 110">Source</a></span></div>
<div class="doc-body">

A program with its arguments and its environment additions
(`KEY=VALUE` pairs, added to this process's own environment).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Command"><code><strong class="tok-constructor">Command</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Command" title="effect/process.Command">Command</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/effect/process/source/#L102" title="View source at line 102">Source</a></span></div>
<div class="doc-body">

What went wrong before the child's own exit code could exist.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-NotFound"><code><strong class="tok-constructor">NotFound</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a></code></li><li id="k-PermissionDenied"><code><strong class="tok-constructor">PermissionDenied</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a></code></li><li id="k-InvalidArgument"><code><strong class="tok-constructor">InvalidArgument</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a></code></li><li id="k-IoError"><code><strong class="tok-constructor">IoError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Stream">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Stream</strong></code><span class="doc-sig-links"><a href="#t-Stream" title="Permalink">#</a><a href="/packages/stdlib/effect/process/source/#L340" title="View source at line 340">Source</a></span></div>
<div class="doc-body">

Which of the child's two output pipes a read takes.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Stdout"><code><strong class="tok-constructor">Stdout</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Stream" title="effect/process.Stream">Stream</a></code></li><li id="k-Stderr"><code><strong class="tok-constructor">Stderr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Stream" title="effect/process.Stream">Stream</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-args">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">args</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code><span class="doc-sig-links"><a href="#v-args" title="Permalink">#</a><a href="/packages/stdlib/effect/process/source/#L316" title="View source at line 316">Source</a></span></div>
<div class="doc-body">

The arguments this process was invoked with, the program name
(word 0) excluded, decoded as text. An empty command line is
`Ok Nil`, and a word that is not valid UTF-8 is `Err
ProcessInvalidArgument` (a command line is OS bytes: the `fs-list`
refusal, one vocabulary up). Words that carry a space, a `-` or
nothing at all arrive intact: this reads the operating system's
own `argv` words, so there is no splitting, quoting or trimming
between the shell's exec and this list.
`process-args` is an effectful computation, so it takes the `Unit`
an effectful value always takes in this tree (`main :: Unit ->{IO
r} Int`'s shape): `process-args ()`.

</div>
</article>

<article class="doc-entry" id="v-child-close">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">child-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Child" title="effect/process.Child">Child</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-child-close" title="Permalink">#</a><a href="/packages/stdlib/effect/process/source/#L466" title="View source at line 466">Source</a></span></div>
<div class="doc-body">

Close the child: a child no wait reaped is killed and reaped
first, and the handle is gone afterwards (a second close is the
named error).

</div>
</article>

<article class="doc-entry" id="v-child-close-stdin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">child-close-stdin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Child" title="effect/process.Child">Child</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-child-close-stdin" title="Permalink">#</a><a href="/packages/stdlib/effect/process/source/#L434" title="View source at line 434">Source</a></span></div>
<div class="doc-body">

Close the child's stdin, which is how it sees the end of its
input: the unit, or the named error.

</div>
</article>

<article class="doc-entry" id="v-child-handle">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">child-handle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Child" title="effect/process.Child">Child</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-child-handle" title="Permalink">#</a><a href="/packages/stdlib/effect/process/source/#L345" title="View source at line 345">Source</a></span></div>
<div class="doc-body">

The child's handle word, for the layers above this one.

</div>
</article>

<article class="doc-entry" id="v-child-kill">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">child-kill</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Child" title="effect/process.Child">Child</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-child-kill" title="Permalink">#</a><a href="/packages/stdlib/effect/process/source/#L482" title="View source at line 482">Source</a></span></div>
<div class="doc-body">

Send a POSIX signal number (e.g. `9` for SIGKILL, `15` for SIGTERM) to a live child process.

</div>
</article>

<article class="doc-entry" id="v-child-pid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">child-pid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Child" title="effect/process.Child">Child</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-child-pid" title="Permalink">#</a><a href="/packages/stdlib/effect/process/source/#L473" title="View source at line 473">Source</a></span></div>
<div class="doc-body">

Return the OS process ID of a live child process.

</div>
</article>

<article class="doc-entry" id="v-child-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">child-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Child" title="effect/process.Child">Child</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Stream" title="effect/process.Stream">Stream</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-child-read" title="Permalink">#</a><a href="/packages/stdlib/effect/process/source/#L443" title="View source at line 443">Source</a></span></div>
<div class="doc-body">

Read up to `max` bytes of one of the child's output pipes: `Ok` of
what one platform call produced (empty at that pipe's end), or the
named error.

</div>
</article>

<article class="doc-entry" id="v-child-wait">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">child-wait</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Child" title="effect/process.Child">Child</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-child-wait" title="Permalink">#</a><a href="/packages/stdlib/effect/process/source/#L457" title="View source at line 457">Source</a></span></div>
<div class="doc-body">

Wait for the child: its exit code (128 + the signal number for a
signal death, the shell convention), or the named error.

</div>
</article>

<article class="doc-entry" id="v-child-write-stdin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">child-write-stdin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Child" title="effect/process.Child">Child</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-child-write-stdin" title="Permalink">#</a><a href="/packages/stdlib/effect/process/source/#L426" title="View source at line 426">Source</a></span></div>
<div class="doc-body">

Write `bs` to the child's stdin: the byte count, or the named
error.

</div>
</article>

<article class="doc-entry" id="v-command">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">command</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Command" title="effect/process.Command">Command</a></code><span class="doc-sig-links"><a href="#v-command" title="Permalink">#</a><a href="/packages/stdlib/effect/process/source/#L114" title="View source at line 114">Source</a></span></div>
<div class="doc-body">

A command without environment additions.

</div>
</article>

<article class="doc-entry" id="v-command-with-env">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">command-with-env</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Command" title="effect/process.Command">Command</a></code><span class="doc-sig-links"><a href="#v-command-with-env" title="Permalink">#</a><a href="/packages/stdlib/effect/process/source/#L118" title="View source at line 118">Source</a></span></div>
<div class="doc-body">

A command with environment additions.

</div>
</article>

<article class="doc-entry" id="v-run">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">run</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Command" title="effect/process.Command">Command</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-run" title="Permalink">#</a><a href="/packages/stdlib/effect/process/source/#L205" title="View source at line 205">Source</a></span></div>
<div class="doc-body">

Run `cmd` with `input` on its stdin: the child's exit code and
its captured stdout (raw bytes), or the named error.

</div>
</article>

<article class="doc-entry" id="v-spawn">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">spawn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Command" title="effect/process.Command">Command</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Error" title="effect/process.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/process/#t-Child" title="effect/process.Child">Child</a></code><span class="doc-sig-links"><a href="#v-spawn" title="Permalink">#</a><a href="/packages/stdlib/effect/process/source/#L378" title="View source at line 378">Source</a></span></div>
<div class="doc-body">

Start `cmd` with its three stdio pipes, running in `dir` (`None`
inherits this process's own directory): the live child, or the
named error. The child inherits this process's environment plus
`cmd`'s additions.

</div>
</article>
