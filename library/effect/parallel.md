# effect/parallel

Ordered rounds of pure work.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/parallel</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/parallel/source/">View source</a><a href="/packages/search/?q=%2Beffect/parallel">Search module</a><a href="/reference-sources/effect/parallel.cinch" download="parallel.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/result](../data/result.md).

<details class="doc-notes"><summary>Module notes</summary>

Ordered rounds of pure work. A caller supplies the join so that each
parBoth lambda captures concrete values at the checked launch site.
Use effect/concurrent for tasks that need IO or asynchronous cancellation.

</details>

<details class="doc-synopsis" open><summary>Synopsis (3 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Command">Command</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Command</strong></code></li><li><a class="syn-name" href="#t-Outcome">Outcome</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Outcome</strong> <span class="tok-variable">s</span> <span class="tok-variable">err</span></code></li><li><a class="syn-name" href="#v-rounds">rounds</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rounds</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span> <span class="tok-variable">err</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. (<span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/parallel/#t-Command" title="effect/parallel.Command">Command</a>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <span class="tok-variable">err</span> <span class="tok-variable">a</span>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <span class="tok-variable">err</span> <span class="tok-variable">b</span>)) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">s</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/parallel/#t-Outcome" title="effect/parallel.Outcome">Outcome</a> <span class="tok-variable">s</span> <span class="tok-variable">err</span></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Command">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Command</strong></code><span class="doc-sig-links"><a href="#t-Command" title="Permalink">#</a><a href="/packages/stdlib/effect/parallel/source/#L9" title="View source at line 9">Source</a></span></div>
<div class="doc-body">

Decide before launching the next pair of actions.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Finish"><code><strong class="tok-constructor">Finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/parallel/#t-Command" title="effect/parallel.Command">Command</a></code></li><li id="k-Cancel"><code><strong class="tok-constructor">Cancel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/parallel/#t-Command" title="effect/parallel.Command">Command</a></code></li><li id="k-Run"><code><strong class="tok-constructor">Run</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/parallel/#t-Command" title="effect/parallel.Command">Command</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Outcome">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Outcome</strong> <span class="tok-variable">s</span> <span class="tok-variable">err</span></code><span class="doc-sig-links"><a href="#t-Outcome" title="Permalink">#</a><a href="/packages/stdlib/effect/parallel/source/#L16" title="View source at line 16">Source</a></span></div>
<div class="doc-body">

The state is always the most recent committed checkpoint. A failure
also carries the selected error from the attempted round.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Finished"><code><strong class="tok-constructor">Finished</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span> <span class="tok-variable">err</span>. <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/parallel/#t-Outcome" title="effect/parallel.Outcome">Outcome</a> <span class="tok-variable">s</span> <span class="tok-variable">err</span></code></li><li id="k-Cancelled"><code><strong class="tok-constructor">Cancelled</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span> <span class="tok-variable">err</span>. <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/parallel/#t-Outcome" title="effect/parallel.Outcome">Outcome</a> <span class="tok-variable">s</span> <span class="tok-variable">err</span></code></li><li id="k-Failed"><code><strong class="tok-constructor">Failed</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span> <span class="tok-variable">err</span>. <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">err</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/parallel/#t-Outcome" title="effect/parallel.Outcome">Outcome</a> <span class="tok-variable">s</span> <span class="tok-variable">err</span></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-rounds">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rounds</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span> <span class="tok-variable">err</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. (<span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/parallel/#t-Command" title="effect/parallel.Command">Command</a>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <span class="tok-variable">err</span> <span class="tok-variable">a</span>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <span class="tok-variable">err</span> <span class="tok-variable">b</span>)) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">s</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/parallel/#t-Outcome" title="effect/parallel.Outcome">Outcome</a> <span class="tok-variable">s</span> <span class="tok-variable">err</span></code><span class="doc-sig-links"><a href="#v-rounds" title="Permalink">#</a><a href="/packages/stdlib/effect/parallel/source/#L33" title="View source at line 33">Source</a></span></div>
<div class="doc-body">

Run until decide returns Finish or Cancel, or a joined action fails.
Both actions see the same state. The left error wins if both fail,
independent of completion order. Only two successes call advance,
in argument order. Cancellation is a decision between rounds and
cannot interrupt an action already running.

Example with two independent computations returning Result values:
  work state = parBoth (\() -> left state) (\() -> right state)
  result = rounds decide work advance initial

A decision that always returns Run can run forever.

</div>
</article>
