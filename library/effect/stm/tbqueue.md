# effect/stm/tbqueue

A bounded first-in first-out queue for transactions: a write waits while the queue is at capacity, a read waits while it is empty.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/stm/tbqueue</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/stm/tbqueue/source/">View source</a><a href="/packages/search/?q=%2Beffect/stm/tbqueue">Search module</a><a href="/reference-sources/effect/stm/tbqueue.cinch" download="tbqueue.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/list](../../data/list.md), [data/machine](../../data/machine.md), [effect/stm](../stm.md).

<details class="doc-notes"><summary>Module notes</summary>

Effect.Stm.TBQueue: a bounded first-in, first-out queue of
transactions.

The bounded channel of the concurrency specification's section 5,
built from transactions: the capacity is explicit, a writer waits
while the queue is full, and a reader waits while it is empty, so a
producer cannot outrun its consumer by more than the capacity.

Ownership of an element passes at a commit, and only there: a write
that has not committed has put nothing in the queue, and a read that
has not committed has taken nothing out. A task cancelled while it
waits (`atomically-or-cancel`) therefore neither loses an element nor
leaves half of one behind.

The representation is `Effect.Stm.TQueue`'s two lists plus a count.
The count is one more variable every write and every read both
change, so unlike the unbounded queue a writer and a reader do
conflict; that is the price of the bound.

Module scheme (design/base-library.md): a concrete type over
`Effect.Stm`, shipped beside it.

</details>

<details class="doc-synopsis" open><summary>Synopsis (11 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-TBQueue">TBQueue</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TBQueue</strong> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-capacity">capacity</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">capacity</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tbqueue/#t-TBQueue" title="effect/stm/tbqueue.TBQueue">TBQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-is-empty">is-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-empty</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tbqueue/#t-TBQueue" title="effect/stm/tbqueue.TBQueue">TBQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-full">is-full</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-full</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tbqueue/#t-TBQueue" title="effect/stm/tbqueue.TBQueue">TBQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-length">length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">length</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tbqueue/#t-TBQueue" title="effect/stm/tbqueue.TBQueue">TBQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tbqueue/#t-TBQueue" title="effect/stm/tbqueue.TBQueue">TBQueue</a> <span class="tok-variable">a</span>)</code></li><li><a class="syn-name" href="#v-new-io">new-io</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new-io</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/" title="STM">STM</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tbqueue/#t-TBQueue" title="effect/stm/tbqueue.TBQueue">TBQueue</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-read">read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tbqueue/#t-TBQueue" title="effect/stm/tbqueue.TBQueue">TBQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-try-read">try-read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">try-read</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tbqueue/#t-TBQueue" title="effect/stm/tbqueue.TBQueue">TBQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span>)</code></li><li><a class="syn-name" href="#v-try-write">try-write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">try-write</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tbqueue/#t-TBQueue" title="effect/stm/tbqueue.TBQueue">TBQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-write">write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tbqueue/#t-TBQueue" title="effect/stm/tbqueue.TBQueue">TBQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-TBQueue">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TBQueue</strong> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#t-TBQueue" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tbqueue/source/#L37" title="View source at line 37">Source</a></span></div>
<div class="doc-body">

The capacity, the number of elements held, the front (next out
first) and the back (last in first).

</div>
</article>

# Values

<article class="doc-entry" id="v-capacity">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">capacity</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tbqueue/#t-TBQueue" title="effect/stm/tbqueue.TBQueue">TBQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-capacity" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tbqueue/source/#L51" title="View source at line 51">Source</a></span></div>
</article>

<article class="doc-entry" id="v-is-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-empty</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tbqueue/#t-TBQueue" title="effect/stm/tbqueue.TBQueue">TBQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-empty" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tbqueue/source/#L86" title="View source at line 86">Source</a></span></div>
</article>

<article class="doc-entry" id="v-is-full">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-full</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tbqueue/#t-TBQueue" title="effect/stm/tbqueue.TBQueue">TBQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-full" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tbqueue/source/#L89" title="View source at line 89">Source</a></span></div>
</article>

<article class="doc-entry" id="v-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">length</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tbqueue/#t-TBQueue" title="effect/stm/tbqueue.TBQueue">TBQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-length" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tbqueue/source/#L83" title="View source at line 83">Source</a></span></div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tbqueue/#t-TBQueue" title="effect/stm/tbqueue.TBQueue">TBQueue</a> <span class="tok-variable">a</span>)</code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tbqueue/source/#L42" title="View source at line 42">Source</a></span></div>
<div class="doc-body">

A queue that holds at most `capacity` elements. A capacity of zero
makes a queue no write can ever enter.

</div>
</article>

<article class="doc-entry" id="v-new-io">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new-io</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/" title="STM">STM</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tbqueue/#t-TBQueue" title="effect/stm/tbqueue.TBQueue">TBQueue</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-new-io" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tbqueue/source/#L48" title="View source at line 48">Source</a></span></div>
</article>

<article class="doc-entry" id="v-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tbqueue/#t-TBQueue" title="effect/stm/tbqueue.TBQueue">TBQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-read" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tbqueue/source/#L78" title="View source at line 78">Source</a></span></div>
<div class="doc-body">

The oldest element, removed. Waits while the queue is empty.

</div>
</article>

<article class="doc-entry" id="v-try-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">try-read</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tbqueue/#t-TBQueue" title="effect/stm/tbqueue.TBQueue">TBQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span>)</code><span class="doc-sig-links"><a href="#v-try-read" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tbqueue/source/#L66" title="View source at line 66">Source</a></span></div>
<div class="doc-body">

The oldest element, removed, or `None` when the queue is empty.

</div>
</article>

<article class="doc-entry" id="v-try-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">try-write</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tbqueue/#t-TBQueue" title="effect/stm/tbqueue.TBQueue">TBQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-try-write" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tbqueue/source/#L55" title="View source at line 55">Source</a></span></div>
<div class="doc-body">

Append `x`, or answer False when the queue is full.

</div>
</article>

<article class="doc-entry" id="v-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/tbqueue/#t-TBQueue" title="effect/stm/tbqueue.TBQueue">TBQueue</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stm/#t-STM" title="effect/stm.STM">STM</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-write" title="Permalink">#</a><a href="/packages/stdlib/effect/stm/tbqueue/source/#L62" title="View source at line 62">Source</a></span></div>
<div class="doc-body">

Append `x`. Waits while the queue is full.

</div>
</article>
