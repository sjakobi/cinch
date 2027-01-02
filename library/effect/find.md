# effect/find

Filesystem walking/search utilities with the module's traversal and error policy.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/find</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/find/source/">View source</a><a href="/packages/search/?q=%2Beffect/find">Search module</a><a href="/reference-sources/effect/find.cinch" download="find.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/list](../data/list.md), [data/path](../data/path.md), [data/result](../data/result.md), [effect/fs](fs.md).

<details class="doc-notes"><summary>Module notes</summary>

Effect.Find: the recursive directory walk (P40, the Ruby `Find`
port named in design/stdlib-parity-ruby.md's OS-utilities sweep).

`find` enumerates a subtree depth-first in PRE-ORDER: the root is
reported first, then each directory's entries in `fs-list`'s order
(names ascending, the listing order decision D335 records, recorded
in compiler/CONFORMANCE.md), a directory entered before its next
sibling. That is Ruby's `Find.find` order, and the entry order is
the contract: after a reported directory `d` and before the next
sibling of `d`, every reported path lies beneath `d`.

The visitor is asked once per entry, in that same order, and answers
with a `Step`:
  `Continue` descends into the entry when it is a directory;
  `Prune` keeps the entry and skips its contents (Ruby's
    `Find.prune`; on a non-directory it is a no-op);
  `Stop` ends the walk at that entry, which is the last one
    reported.

Laws:
  `find` reports every visited path exactly once, and reports the
    root first (a root that does not exist is `Err` with nothing
    reported);
  `Prune` at `p` removes exactly the descendants of `p` (when `p`
    names a directory) and moves no other entry;
  `Stop` at `p` makes the result the reported prefix ending at `p`;
  `find-files r` is the `FileIsFile` sublist of the walk that
    descends through everything and `find-dirs r` the
    `FileIsDirectory` one, so a filter changes what is reported,
    never what is visited.

Named refusals (boundaries this module deliberately does not
cross):
  partial results: the first named `FsError` ends the walk and `Err`
    carries nothing collected (a truncated list would be
    indistinguishable from a complete one); a caller who wants the
    frontier reads `fs-list`/`fs-metadata` directly;
  error swallowing: there is no `ignore_error` flag (Ruby's default
    skips a directory it cannot read); a skip would make the result
    a claim about a tree the walk did not read;
  symlink cycles: nothing here detects them, and `fs-metadata`
    reports the target's kind (Effect.Fs's rule), so a directory
    symlink cycle walks until the OS refuses a path; the caller
    breaks it with `Prune`;
  effectful visitors: the visitor is a plain value
    (`Path -> Step`), so the walk's row is the filesystem's `{IO}`
    alone; a caller whose visit acts collects the paths first and
    acts afterwards;
  a depth bound: the recursion follows the tree's shape, so its
    depth is the tree's.

Module scheme (design/base-library.md): `Effect.*` is the effect
system's vocabulary, and `Effect.Fs` is the capability walked here.

</details>

<details class="doc-synopsis" open><summary>Synopsis (4 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Step">Step</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Step</strong></code></li><li><a class="syn-name" href="#v-dirs">dirs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dirs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a>)</code></li><li><a class="syn-name" href="#v-files">files</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">files</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a>)</code></li><li><a class="syn-name" href="#v-find">find</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">find</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/find/#t-Step" title="effect/find.Step">Step</a>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a>)</code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Step">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Step</strong></code><span class="doc-sig-links"><a href="#t-Step" title="Permalink">#</a><a href="/packages/stdlib/effect/find/source/#L65" title="View source at line 65">Source</a></span></div>
<div class="doc-body">

What the visitor decides about the entry it is shown.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Continue"><code><strong class="tok-constructor">Continue</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/find/#t-Step" title="effect/find.Step">Step</a></code></li><li id="k-Prune"><code><strong class="tok-constructor">Prune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/find/#t-Step" title="effect/find.Step">Step</a></code></li><li id="k-Stop"><code><strong class="tok-constructor">Stop</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/find/#t-Step" title="effect/find.Step">Step</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-dirs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dirs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a>)</code><span class="doc-sig-links"><a href="#v-dirs" title="Permalink">#</a><a href="/packages/stdlib/effect/find/source/#L158" title="View source at line 158">Source</a></span></div>
<div class="doc-body">

Every directory beneath `root` (the root included when it is one),
pre-order.

</div>
</article>

<article class="doc-entry" id="v-files">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">files</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a>)</code><span class="doc-sig-links"><a href="#v-files" title="Permalink">#</a><a href="/packages/stdlib/effect/find/source/#L153" title="View source at line 153">Source</a></span></div>
<div class="doc-body">

Every file beneath `root` (the root itself only when it is one),
pre-order, descending through every directory.

</div>
</article>

<article class="doc-entry" id="v-find">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">find</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/find/#t-Step" title="effect/find.Step">Step</a>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a>)</code><span class="doc-sig-links"><a href="#v-find" title="Permalink">#</a><a href="/packages/stdlib/effect/find/source/#L148" title="View source at line 148">Source</a></span></div>
<div class="doc-body">

The subtree beneath `root`, pre-order, reporting the paths the
visitor's decisions leave in the walk (see the header for the
order guarantee and the decisions).

</div>
</article>
