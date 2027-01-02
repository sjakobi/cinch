# effect/stm/tqueue

An unbounded first-in first-out queue for transactions, as two lists so that writers and readers touch different variables.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/stm/tqueue</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/stm/tqueue/source/">View source</a><a href="/packages/search/?q=%2Beffect/stm/tqueue">Search module</a><a href="/reference-sources/effect/stm/tqueue.cinch" download="tqueue.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/list](../../data/list.md), [effect/stm](../stm.md).

<details class="doc-notes"><summary>Module notes</summary>

Effect.Stm.TQueue: an unbounded first-in, first-out queue of
transactions.

The queue is two lists in two variables: writers push onto the back
list, readers pop from the front list, and a reader that finds the
front empty takes the whole back list, reversed. Each element is
moved once, so a write and a read cost constant time amortized, and
writers and readers touch different variables: a write does not
conflict with a read unless the front has run dry.

`tqueue-read` waits while the queue is empty. Nothing bounds the
queue, so a writer never waits and a producer that outruns its
consumer grows the heap; `Effect.Stm.TBQueue` is the bounded form.

Module scheme (design/base-library.md): a concrete type over
`Effect.Stm`, shipped beside it.

</details>

<details class="doc-synopsis" open><summary>Synopsis (10 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-TQueue">TQueue</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TQueue</strong> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-flush">flush</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flush</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tqueue/#t-TQueue" title="effect/stm/tqueue.TQueue">TQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span>)</code></li><li><a class="syn-name" href="#v-is-empty">is-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-empty</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tqueue/#t-TQueue" title="effect/stm/tqueue.TQueue">TQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tqueue/#t-TQueue" title="effect/stm/tqueue.TQueue">TQueue</a> <span class="tok-variable">a</span>)</code></li><li><a class="syn-name" href="#v-new-io">new-io</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new-io</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/" title="STM">STM</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tqueue/#t-TQueue" title="effect/stm/tqueue.TQueue">TQueue</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-peek">peek</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">peek</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tqueue/#t-TQueue" title="effect/stm/tqueue.TQueue">TQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-read">read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tqueue/#t-TQueue" title="effect/stm/tqueue.TQueue">TQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-try-read">try-read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">try-read</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tqueue/#t-TQueue" title="effect/stm/tqueue.TQueue">TQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span>)</code></li><li><a class="syn-name" href="#v-unget">unget</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unget</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tqueue/#t-TQueue" title="effect/stm/tqueue.TQueue">TQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-write">write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tqueue/#t-TQueue" title="effect/stm/tqueue.TQueue">TQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-TQueue">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TQueue</strong> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#t-TQueue" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tqueue/source/#L30" title="View source at line 30">Source</a></span></div>
<div class="doc-body">

The front (next out first) and the back (last in first).

</div>
</article>

# Values

<article class="doc-entry" id="v-flush">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flush</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tqueue/#t-TQueue" title="effect/stm/tqueue.TQueue">TQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span>)</code><span class="doc-sig-links"><a href="#v-flush" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tqueue/source/#L66" title="View source at line 66">Source</a></span></div>
<div class="doc-body">

Every element, oldest first, leaving the queue empty.

</div>
</article>

<article class="doc-entry" id="v-is-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-empty</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tqueue/#t-TQueue" title="effect/stm/tqueue.TQueue">TQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-empty" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tqueue/source/#L77" title="View source at line 77">Source</a></span></div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tqueue/#t-TQueue" title="effect/stm/tqueue.TQueue">TQueue</a> <span class="tok-variable">a</span>)</code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tqueue/source/#L33" title="View source at line 33">Source</a></span></div>
</article>

<article class="doc-entry" id="v-new-io">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new-io</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/" title="STM">STM</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tqueue/#t-TQueue" title="effect/stm/tqueue.TQueue">TQueue</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-new-io" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tqueue/source/#L36" title="View source at line 36">Source</a></span></div>
</article>

<article class="doc-entry" id="v-peek">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">peek</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tqueue/#t-TQueue" title="effect/stm/tqueue.TQueue">TQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-peek" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tqueue/source/#L58" title="View source at line 58">Source</a></span></div>
<div class="doc-body">

The oldest element, left in place. Waits while the queue is empty.

</div>
</article>

<article class="doc-entry" id="v-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tqueue/#t-TQueue" title="effect/stm/tqueue.TQueue">TQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-read" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tqueue/source/#L52" title="View source at line 52">Source</a></span></div>
<div class="doc-body">

The oldest element, removed. Waits while the queue is empty.

</div>
</article>

<article class="doc-entry" id="v-try-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">try-read</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tqueue/#t-TQueue" title="effect/stm/tqueue.TQueue">TQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span>)</code><span class="doc-sig-links"><a href="#v-try-read" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tqueue/source/#L44" title="View source at line 44">Source</a></span></div>
<div class="doc-body">

The oldest element, removed, or `None` when the queue is empty.

</div>
</article>

<article class="doc-entry" id="v-unget">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unget</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tqueue/#t-TQueue" title="effect/stm/tqueue.TQueue">TQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-unget" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tqueue/source/#L62" title="View source at line 62">Source</a></span></div>
<div class="doc-body">

Put `x` back at the front: the next read answers it.

</div>
</article>

<article class="doc-entry" id="v-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tqueue/#t-TQueue" title="effect/stm/tqueue.TQueue">TQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-write" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tqueue/source/#L40" title="View source at line 40">Source</a></span></div>
<div class="doc-body">

Append `x`. Never waits.

</div>
</article>
