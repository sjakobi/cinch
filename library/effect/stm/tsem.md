# effect/stm/tsem

A counting semaphore for transactions: wait takes a permit or retries, signal returns one.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/stm/tsem</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/stm/tsem/source/">View source</a><a href="/packages/search/?q=%2Beffect/stm/tsem">Search module</a><a href="/reference-sources/effect/stm/tsem.cinch" download="tsem.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/machine](../../data/machine.md), [effect/stm](../stm.md).

<details class="doc-notes"><summary>Module notes</summary>

Effect.Stm.TSem: a counting semaphore of transactions.

A semaphore holds a number of permits. `tsem-wait` takes one and
waits while there are none; `tsem-signal` returns one. Because both
are transactions, taking a permit composes with whatever else the
transaction does: it takes the permit and does the rest, or neither.

There is no fairness: a returned permit goes to whichever waiter
commits first.

Module scheme (design/base-library.md): a concrete type over
`Effect.Stm`, shipped beside it.

</details>

<details class="doc-synopsis" open><summary>Synopsis (8 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-TSem">TSem</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TSem</strong></code></li><li><a class="syn-name" href="#v-available">available</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">available</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tsem/#t-TSem" title="effect/stm/tsem.TSem">TSem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tsem/#t-TSem" title="effect/stm/tsem.TSem">TSem</a></code></li><li><a class="syn-name" href="#v-new-io">new-io</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new-io</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/" title="STM">STM</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tsem/#t-TSem" title="effect/stm/tsem.TSem">TSem</a></code></li><li><a class="syn-name" href="#v-signal">signal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">signal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tsem/#t-TSem" title="effect/stm/tsem.TSem">TSem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-signal-n">signal-n</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">signal-n</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tsem/#t-TSem" title="effect/stm/tsem.TSem">TSem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-try-wait">try-wait</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">try-wait</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tsem/#t-TSem" title="effect/stm/tsem.TSem">TSem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-wait">wait</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wait</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tsem/#t-TSem" title="effect/stm/tsem.TSem">TSem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-TSem">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TSem</strong></code><span class="doc-sig-links"><a href="#t-TSem" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tsem/source/#L22" title="View source at line 22">Source</a></span></div>
</article>

# Values

<article class="doc-entry" id="v-available">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">available</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tsem/#t-TSem" title="effect/stm/tsem.TSem">TSem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-available" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tsem/source/#L50" title="View source at line 50">Source</a></span></div>
<div class="doc-body">

The permits available at the transaction's instant.

</div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tsem/#t-TSem" title="effect/stm/tsem.TSem">TSem</a></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tsem/source/#L26" title="View source at line 26">Source</a></span></div>
<div class="doc-body">

A semaphore with `permits` permits.

</div>
</article>

<article class="doc-entry" id="v-new-io">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new-io</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/" title="STM">STM</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tsem/#t-TSem" title="effect/stm/tsem.TSem">TSem</a></code><span class="doc-sig-links"><a href="#v-new-io" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tsem/source/#L29" title="View source at line 29">Source</a></span></div>
</article>

<article class="doc-entry" id="v-signal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">signal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tsem/#t-TSem" title="effect/stm/tsem.TSem">TSem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-signal" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tsem/source/#L42" title="View source at line 42">Source</a></span></div>
<div class="doc-body">

Return a permit.

</div>
</article>

<article class="doc-entry" id="v-signal-n">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">signal-n</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tsem/#t-TSem" title="effect/stm/tsem.TSem">TSem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-signal-n" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tsem/source/#L46" title="View source at line 46">Source</a></span></div>
<div class="doc-body">

Return `k` permits at once.

</div>
</article>

<article class="doc-entry" id="v-try-wait">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">try-wait</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tsem/#t-TSem" title="effect/stm/tsem.TSem">TSem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-try-wait" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tsem/source/#L33" title="View source at line 33">Source</a></span></div>
<div class="doc-body">

Take a permit, or answer False when there is none.

</div>
</article>

<article class="doc-entry" id="v-wait">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wait</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tsem/#t-TSem" title="effect/stm/tsem.TSem">TSem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-wait" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tsem/source/#L38" title="View source at line 38">Source</a></span></div>
<div class="doc-body">

Take a permit. Waits while there is none.

</div>
</article>
