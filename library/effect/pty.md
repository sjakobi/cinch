# effect/pty

Pseudo-terminal-backed child processes, terminal I/O, and lifecycle operations.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/pty</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/pty/source/">View source</a><a href="/packages/search/?q=%2Beffect/pty">Search module</a><a href="/reference-sources/effect/pty.cinch" download="pty.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [data/bytes](../data/bytes.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/path](../data/path.md), [data/result](../data/result.md), [data/string](../data/string.md), [effect/dispose](dispose.md), [effect/throw](throw.md), [relation/eq](../relation/eq.md).

<details class="doc-notes"><summary>Module notes</summary>

Effect.Pty: pseudo-terminal children (the `Open3`/`PTY` shape).

A pseudo-terminal is a terminal device pair: the parent reads and
writes the MASTER end and the child's stdin, stdout and stderr are the
SLAVE end. `pty-open` allocates the pair, `pty-spawn` starts a program
with the slave as all three of its standard streams, and the caller
drives the master with `pty-read` and `pty-write`, waits with
`pty-wait`, sizes the window with `pty-resize`, and releases the
handle with `pty-close`. The handle is LINEAR: every operation takes
it at `%1` and, except `pty-close`, hands it back, so a terminal is
threaded through a program rather than aliased. This is the
`Open3`/`PTY` shape of design/stdlib-parity-ruby.md under P34's
Process capability, the refusal D367 that the piped-child ABI
(`Effect.Process`) recorded because the runtime had no
pseudo-terminal support.

The operations run under `[IO]` (decision D45's
determinism rule: a terminal is consulted when a program with the
capability calls it, never ambient at compile time). Every failure is
a NAMED `PtyError` value in a `Result` (the house style), never a
fault: the boundary's raw word carries the shared platform error codes
(`seed/runtime/src/platform.rs`), which `pty-error-code` maps one
for one.

The boundary words themselves are the `cinch.runtime.pty*` units
(machine scalars and `Bytes`; see the runtime module's header for the
return-code convention). Those units are pure at the boundary, as
every `cinch.runtime.*` intrinsic is (a primitive's declared type is
its `sig()`, which carries no effect row); this module's wrappers are
where the `IO` discipline lives, exactly as the primitive-type home
wraps `bytesNew`.

THE LAW SHAPE (what the slice's tests pin):
  1. round trip: bytes written to the master reach the child's stdin,
     and what the child writes to its stdout or stderr is what
     `pty-read` answers. The terminal's line discipline echoes the
     input and may interleave it with the child's own output, so a
     caller matches on the substring's presence, never an exact
     buffer;
  2. the handle is threaded: every operation takes it at `%1` and,
     except `pty-close`, hands it back. A `%1` parameter must be used
     exactly once on every path, so the handle a closed terminal was
     is gone: a program has no variable left to read from after a
     close, none to close twice, and none to use on one branch only.
     Read-after-close and double-close are therefore not writable
     programs, and the compiler says so (a second use of the parameter
     is `multiplicity %1: p must be used exactly once on every path,
     but is used 1 to 2 time(s)`; using it on one branch only answers
     the same with `(unused on some path)` appended). The boundary
     still refuses a handle word the caller fabricated (`Pty 4096`
     answers `PtyInvalidArgument`): the discipline removes the
     accidental misuses, the runtime check remains for invented
     words;
  3. the slave is consumed once: a handle whose child already holds
     the slave refuses a second spawn (`PtyInvalidArgument`). This
     stays a runtime refusal, since a threaded handle can legally be
     spawned twice; what the discipline removes is the spawn of a
     handle that is already gone;
  4. refusal is a value: a program that does not exist answers `Err`
     (the documented code), never a fault;
  5. the child's exit code is its own, or 128 + the signal number for
     a signal death (the shell convention).

WHY THE RETURN SHAPE KEEPS THE HANDLE ON THE ERROR PATH: an operation
answers `(Pty, Result PtyError a)` rather than `Result PtyError a`
because the failure does not free the handle. A bare `Result` would
drop the handle on the error path, and dropping it is exactly the leak
this shape exists to prevent. `pty-spawn` is the one operation whose
error path really does free the handle (the slave is consumed by the
attempt, so the handle is closed rather than handed back), which is
why it answers a bare `Result PtyError Pty`: there is nothing left to
return.

WHAT THE THREADING DOES NOT GIVE YOU (stated so the shape is not
overread):
  a terminal opened and never closed stays legal. A `let` or `case`
    binder defaults to `%many` and cannot carry a multiplicity
    annotation, so a `Pty` bound from `pty-open` and never handed to
    `pty-close` is accepted, and so is a handle dropped on one branch
    of a `case` on some other value. The discipline is enforced where
    a `%1` arrow exists: it forbids misusing a handle you hold, not
    holding one. Closing the last handle is a caller obligation, not a
    type error;
  no unrestricted wrapper. linear-base's `Ur a` (a regular value
    inside a constructor, extracted without a linear use) needs `Copy`
    evidence the language does not give (`Copy` is compiler-known and
    cannot be declared or given instances), so there is no `Ur Pty`
    spelling and no way to say "unrestricted once inside";
  no multiplicity-polymorphic binder and no user-declared
    `Consumable`/`Dupable`/`Movable` classes: a function cannot let its
    caller pick the discipline per use site, and the classes that would
    name that choice cannot be declared;
  no linear closure: a lambda body's uses are not counted per
    parameter, so a `%1 ->` continuation has to be a named function.
    The threading holds at the module's function boundaries.

Named refusals (boundaries this module deliberately does not cross):
  no terminal emulation beyond the pseudo-terminal itself: no
    escape-sequence interpretation and no screen buffer;
  no job control: the terminal's line discipline and process groups
    are the platform's;
  no session or detach manipulation: no `setsid`, no `TIOCNOTTY`;
  no Windows: `openpty` is POSIX;
  one read, not a filled length: `pty-read` returns what one platform
    call produced, never a loop to fill the requested size.

Module scheme (design/base-library.md): `Effect.*` is the effect
system's vocabulary.

</details>

<details class="doc-synopsis"><summary>Synopsis (19 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Command">Command</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Command</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Handle">Handle</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Handle</strong></code></li><li><a class="syn-name" href="#t-Pty">Pty</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Pty</strong></code></li><li><a class="syn-name" href="#t-PtyEffect">PtyEffect</a><code class="syn-sig"><span class="tok-keyword">effect</span> <strong class="doc-decl-name tok-constructor">PtyEffect</strong></code></li><li><a class="syn-name" href="#v-close">close</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-close_21">close!</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">close!</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Handle" title="effect/pty.Handle">Handle</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-PtyEffect" title="effect/pty.PtyEffect">PtyEffect</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-command">command</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">command</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Command" title="effect/pty.Command">Command</a></code></li><li><a class="syn-name" href="#v-command-with-env">command-with-env</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">command-with-env</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Command" title="effect/pty.Command">Command</a></code></li><li><a class="syn-name" href="#v-open">open</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">open</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a></code></li><li><a class="syn-name" href="#v-open_21">open!</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">open!</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-PtyEffect" title="effect/pty.PtyEffect">PtyEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Handle" title="effect/pty.Handle">Handle</a></code></li><li><a class="syn-name" href="#v-pty-handle">pty-handle</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pty-handle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-read">read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-read_21">read!</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read!</strong>: <span class="tok-keyword">forall</span> {<span class="tok-variable">s</span>: <span class="tok-constructor">Region</span>}. <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">s</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Handle" title="effect/pty.Handle">Handle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-PtyEffect" title="effect/pty.PtyEffect">PtyEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-resize">resize</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">resize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>)</code></li><li><a class="syn-name" href="#v-spawn">spawn</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">spawn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Command" title="effect/pty.Command">Command</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a></code></li><li><a class="syn-name" href="#v-wait">wait</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wait</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>)</code></li><li><a class="syn-name" href="#v-write">write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>)</code></li><li><a class="syn-name" href="#v-write_21">write!</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write!</strong>: <span class="tok-keyword">forall</span> {<span class="tok-variable">s</span>: <span class="tok-constructor">Region</span>}. <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">s</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Handle" title="effect/pty.Handle">Handle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-PtyEffect" title="effect/pty.PtyEffect">PtyEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Command">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Command</strong></code><span class="doc-sig-links"><a href="#t-Command" title="Permalink">#</a><a href="/packages/stdlib/effect/pty/source/#L164" title="View source at line 164">Source</a></span></div>
<div class="doc-body">

A program with its arguments and its environment additions
(`KEY=VALUE` pairs, added to this process's own environment).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Command"><code><strong class="tok-constructor">Command</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Command" title="effect/pty.Command">Command</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/effect/pty/source/#L136" title="View source at line 136">Source</a></span></div>
<div class="doc-body">

What went wrong before the child's own exit code could exist. The
constructors correspond one for one to the platform layer's shared
codes.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-NotFound"><code><strong class="tok-constructor">NotFound</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a></code></li><li id="k-PermissionDenied"><code><strong class="tok-constructor">PermissionDenied</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a></code></li><li id="k-InvalidArgument"><code><strong class="tok-constructor">InvalidArgument</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a></code></li><li id="k-IoError"><code><strong class="tok-constructor">IoError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Handle">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Handle</strong></code><span class="doc-sig-links"><a href="#t-Handle" title="Permalink">#</a><a href="/packages/stdlib/effect/pty/source/#L353" title="View source at line 353">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MkPtyHandle"><code><strong class="tok-constructor">MkPtyHandle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Handle" title="effect/pty.Handle">Handle</a></code></li></ul></div>
<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/dispose/#c-Dispose" title="effect/dispose.Dispose">Dispose</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Handle" title="effect/pty.Handle">Handle</a> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-PtyEffect" title="effect/pty.PtyEffect">PtyEffect</a>]</code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/effect/pty/#instances">effect/pty</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-Pty">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Pty</strong></code><span class="doc-sig-links"><a href="#t-Pty" title="Permalink">#</a><a href="/packages/stdlib/effect/pty/source/#L148" title="View source at line 148">Source</a></span></div>
<div class="doc-body">

A live pseudo-terminal, as the runtime's handle word. The handle
owns the master end and the child; the slave end belongs to the
child once a spawn consumed it. The operations below take it at
`%1`, so a live terminal is a value threaded by hand rather than a
reference copied around. The handle stays the runtime's `I64` word:
it only ever goes back to the runtime.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Pty"><code><strong class="tok-constructor">Pty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-PtyEffect">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">effect</span> <strong class="doc-decl-name tok-constructor">PtyEffect</strong></code><span class="doc-sig-links"><a href="#t-PtyEffect" title="Permalink">#</a><a href="/packages/stdlib/effect/pty/source/#L357" title="View source at line 357">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Operations</h4><ul><li><code><span class="tok-variable">open!</span>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-PtyEffect" title="effect/pty.PtyEffect">PtyEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Handle" title="effect/pty.Handle">Handle</a></code></li><li><code><span class="tok-variable">read!</span>: <span class="tok-keyword">forall</span> {<span class="tok-variable">s</span>: <span class="tok-constructor">Region</span>}. <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">s</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Handle" title="effect/pty.Handle">Handle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-PtyEffect" title="effect/pty.PtyEffect">PtyEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><code><span class="tok-variable">write!</span>: <span class="tok-keyword">forall</span> {<span class="tok-variable">s</span>: <span class="tok-constructor">Region</span>}. <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">s</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Handle" title="effect/pty.Handle">Handle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-PtyEffect" title="effect/pty.PtyEffect">PtyEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">close!</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Handle" title="effect/pty.Handle">Handle</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-PtyEffect" title="effect/pty.PtyEffect">PtyEffect</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-close">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-close" title="Permalink">#</a><a href="/packages/stdlib/effect/pty/source/#L299" title="View source at line 299">Source</a></span></div>
<div class="doc-body">

Close the terminal: a child no wait reaped is killed and reaped
first, and the handle is consumed. This is the one operation that
does not hand the handle back, which is the whole point: after it
there is no value to read from or to close a second time, so those
programs cannot be written. The named error is the boundary's
answer for a handle word that was never live.

</div>
</article>

<article class="doc-entry" id="v-close_21">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">close!</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Handle" title="effect/pty.Handle">Handle</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-PtyEffect" title="effect/pty.PtyEffect">PtyEffect</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-close_21" title="Permalink">#</a><a href="/packages/stdlib/effect/pty/source/#L361" title="View source at line 361">Source</a></span></div>
</article>

<article class="doc-entry" id="v-command">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">command</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Command" title="effect/pty.Command">Command</a></code><span class="doc-sig-links"><a href="#v-command" title="Permalink">#</a><a href="/packages/stdlib/effect/pty/source/#L168" title="View source at line 168">Source</a></span></div>
<div class="doc-body">

A command without environment additions.

</div>
</article>

<article class="doc-entry" id="v-command-with-env">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">command-with-env</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Command" title="effect/pty.Command">Command</a></code><span class="doc-sig-links"><a href="#v-command-with-env" title="Permalink">#</a><a href="/packages/stdlib/effect/pty/source/#L172" title="View source at line 172">Source</a></span></div>
<div class="doc-body">

A command with environment additions.

</div>
</article>

<article class="doc-entry" id="v-open">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">open</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a></code><span class="doc-sig-links"><a href="#v-open" title="Permalink">#</a><a href="/packages/stdlib/effect/pty/source/#L201" title="View source at line 201">Source</a></span></div>
<div class="doc-body">

Open a pseudo-terminal pair: the master and slave ends in a handle,
or the named error. The slave belongs to the handle until a spawn
hands it to the child.

</div>
</article>

<article class="doc-entry" id="v-open_21">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">open!</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-PtyEffect" title="effect/pty.PtyEffect">PtyEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Handle" title="effect/pty.Handle">Handle</a></code><span class="doc-sig-links"><a href="#v-open_21" title="Permalink">#</a><a href="/packages/stdlib/effect/pty/source/#L358" title="View source at line 358">Source</a></span></div>
</article>

<article class="doc-entry" id="v-pty-handle">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pty-handle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-pty-handle" title="Permalink">#</a><a href="/packages/stdlib/effect/pty/source/#L158" title="View source at line 158">Source</a></span></div>
<div class="doc-body">

The handle word of a terminal, for the layers above this one. The
word is not a handle, and the projection is the one hole in the
discipline: a `Pty` minted from a word is a second value for the
same terminal, which the runtime answers with `PtyInvalidArgument`
once the real handle is closed (and a word that was never live
answers the same). The threading's guarantee covers the handles the
operations hand out, not the bare word.

</div>
</article>

<article class="doc-entry" id="v-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-read" title="Permalink">#</a><a href="/packages/stdlib/effect/pty/source/#L277" title="View source at line 277">Source</a></span></div>
<div class="doc-body">

Read up to `max` bytes of the terminal's master (what the child
wrote to its stdout or stderr, plus the terminal's echo of the
input): the handle and `Ok` of what one platform call produced, or
the handle and the named error. A failed read leaves the session
live, so the handle is handed back rather than dropped.

</div>
</article>

<article class="doc-entry" id="v-read_21">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read!</strong>: <span class="tok-keyword">forall</span> {<span class="tok-variable">s</span>: <span class="tok-constructor">Region</span>}. <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">s</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Handle" title="effect/pty.Handle">Handle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-PtyEffect" title="effect/pty.PtyEffect">PtyEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-read_21" title="Permalink">#</a><a href="/packages/stdlib/effect/pty/source/#L359" title="View source at line 359">Source</a></span></div>
</article>

<article class="doc-entry" id="v-resize">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">resize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>)</code><span class="doc-sig-links"><a href="#v-resize" title="Permalink">#</a><a href="/packages/stdlib/effect/pty/source/#L308" title="View source at line 308">Source</a></span></div>
<div class="doc-body">

Set the terminal's window size to `cols` columns by `rows` rows:
the handle and the unit, or the handle and the named error (the
handle comes back for the same reason as `pty-write`'s).

</div>
</article>

<article class="doc-entry" id="v-spawn">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">spawn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Command" title="effect/pty.Command">Command</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a></code><span class="doc-sig-links"><a href="#v-spawn" title="Permalink">#</a><a href="/packages/stdlib/effect/pty/source/#L217" title="View source at line 217">Source</a></span></div>
<div class="doc-body">

Start `cmd` on the terminal `p`, running in `dir` (`None` inherits
this process's own directory): the same handle with the child beside
its master, or the named error. The child's stdin, stdout and stderr
are all the slave end, so it is a terminal session. The handle is
consumed at `%1`: the slave leaves it for the child, so the handle
the caller held is the one the attempt used, and it is a fresh
result (never the same variable). A handle whose child already holds
the slave refuses a second spawn; on a spawn failure the handle is
closed rather than left live with a consumed slave, which is why the
error path carries no handle: it is already freed, and handing back
a closed one would be a trap for the caller.

</div>
</article>

<article class="doc-entry" id="v-wait">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wait</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>)</code><span class="doc-sig-links"><a href="#v-wait" title="Permalink">#</a><a href="/packages/stdlib/effect/pty/source/#L287" title="View source at line 287">Source</a></span></div>
<div class="doc-body">

Wait for the child: the handle and its exit code (128 + the signal
number for a signal death, the shell convention), or the handle and
the named error. A second wait answers the same code, so waiting is
not what ends the handle's life; `pty-close` is.

</div>
</article>

<article class="doc-entry" id="v-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a> <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Pty" title="effect/pty.Pty">Pty</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>)</code><span class="doc-sig-links"><a href="#v-write" title="Permalink">#</a><a href="/packages/stdlib/effect/pty/source/#L266" title="View source at line 266">Source</a></span></div>
<div class="doc-body">

Write `bs` to the terminal's master (the child reads it on its
stdin): the handle and the byte count (the whole buffer goes), or
the handle and the named error. The handle comes back because a
failed write is a failed write, not a dead terminal: the caller
keeps the session.

</div>
</article>

<article class="doc-entry" id="v-write_21">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write!</strong>: <span class="tok-keyword">forall</span> {<span class="tok-variable">s</span>: <span class="tok-constructor">Region</span>}. <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">s</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Handle" title="effect/pty.Handle">Handle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-PtyEffect" title="effect/pty.PtyEffect">PtyEffect</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Throw" title="effect/throw.Throw">Throw</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Error" title="effect/pty.Error">Error</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-write_21" title="Permalink">#</a><a href="/packages/stdlib/effect/pty/source/#L360" title="View source at line 360">Source</a></span></div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Dispose_PtyHandle"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/dispose/#c-Dispose" title="effect/dispose.Dispose">Dispose</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-Handle" title="effect/pty.Handle">Handle</a> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/pty/#t-PtyEffect" title="effect/pty.PtyEffect">PtyEffect</a>]</code> <span class="doc-inst-meta">Implicit · <code>effect/pty.Dispose_PtyHandle</code></span></li>
</ul>
