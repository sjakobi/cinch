# data/concurrent/once-cell

A thread-safe, write-once cell with single-compute deduplication across concurrent tasks.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/concurrent/once-cell</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/concurrent/once-cell/source/">View source</a><a href="/packages/search/?q=%2Bdata/concurrent/once-cell">Search module</a><a href="/reference-sources/data/concurrent/once-cell.cinch" download="once-cell.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../bool.md), [data/concurrent/once-cell/kernel](once-cell/kernel.md), [data/option](../option.md), [effect/concurrent/atomic](../../effect/concurrent/atomic.md), [effect/concurrent/mvar](../../effect/concurrent/mvar.md).

<details class="doc-notes"><summary>Module notes</summary>

Data.Concurrent.OnceCell: a thread-safe, write-once cell with single-compute
deduplication across concurrent tasks.

State transitions (`Empty -> Computing -> Ready`) are governed by
`Data.Concurrent.OnceCell.Kernel` (proved via `by bv_decide`). When multiple
tasks race on `once-cell-get-or-init`, exactly one wins the atomic CAS from
`once-empty` to `once-computing`, evaluates the initializer, and publishes
the value into the backing `MVar` (waking every parked waiter via `park.rs`).

</details>

<details class="doc-synopsis" open><summary>Synopsis (7 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-OnceCell">OnceCell</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">OnceCell</strong> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-get">get</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">get</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/once-cell/#t-OnceCell" title="data/concurrent/once-cell.OnceCell">OnceCell</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-get-or-init">get-or-init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">get-or-init</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-constructor">Nonempty</span> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/once-cell/#t-OnceCell" title="data/concurrent/once-cell.OnceCell">OnceCell</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> ([<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-is-initialized">is-initialized</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-initialized</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/once-cell/#t-OnceCell" title="data/concurrent/once-cell.OnceCell">OnceCell</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/once-cell/#t-OnceCell" title="data/concurrent/once-cell.OnceCell">OnceCell</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-new-full">new-full</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new-full</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/once-cell/#t-OnceCell" title="data/concurrent/once-cell.OnceCell">OnceCell</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-set">set</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">set</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/once-cell/#t-OnceCell" title="data/concurrent/once-cell.OnceCell">OnceCell</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-OnceCell">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">OnceCell</strong> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#t-OnceCell" title="Permalink">#</a><a href="/packages/stdlib/data/concurrent/once-cell/source/#L25" title="View source at line 25">Source</a></span></div>
<div class="doc-body">

A shared write-once cell. Constructors are private; sharing across tasks
requires `a` to be `Share`.

</div>
</article>

# Values

<article class="doc-entry" id="v-get">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">get</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/once-cell/#t-OnceCell" title="data/concurrent/once-cell.OnceCell">OnceCell</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-get" title="Permalink">#</a><a href="/packages/stdlib/data/concurrent/once-cell/source/#L48" title="View source at line 48">Source</a></span></div>
<div class="doc-body">

Non-blocking read: returns `Some value` if initialized, else `None`.

</div>
</article>

<article class="doc-entry" id="v-get-or-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">get-or-init</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-constructor">Nonempty</span> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/once-cell/#t-OnceCell" title="data/concurrent/once-cell.OnceCell">OnceCell</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> ([<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-get-or-init" title="Permalink">#</a><a href="/packages/stdlib/data/concurrent/once-cell/source/#L67" title="View source at line 67">Source</a></span></div>
<div class="doc-body">

Return the initialized value, computing `init ()` at most once across all
concurrent callers. Racing callers park via `MVar` until initialization
completes and receive the same shared value.

</div>
</article>

<article class="doc-entry" id="v-is-initialized">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-initialized</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/once-cell/#t-OnceCell" title="data/concurrent/once-cell.OnceCell">OnceCell</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-initialized" title="Permalink">#</a><a href="/packages/stdlib/data/concurrent/once-cell/source/#L43" title="View source at line 43">Source</a></span></div>
<div class="doc-body">

Non-blocking check whether the cell has finished initializing.

</div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/once-cell/#t-OnceCell" title="data/concurrent/once-cell.OnceCell">OnceCell</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/data/concurrent/once-cell/source/#L29" title="View source at line 29">Source</a></span></div>
<div class="doc-body">

Allocate an empty `OnceCell`.

</div>
</article>

<article class="doc-entry" id="v-new-full">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new-full</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/once-cell/#t-OnceCell" title="data/concurrent/once-cell.OnceCell">OnceCell</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-new-full" title="Permalink">#</a><a href="/packages/stdlib/data/concurrent/once-cell/source/#L36" title="View source at line 36">Source</a></span></div>
<div class="doc-body">

Allocate an already-initialized `OnceCell` holding `value`.

</div>
</article>

<article class="doc-entry" id="v-set">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">set</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/once-cell/#t-OnceCell" title="data/concurrent/once-cell.OnceCell">OnceCell</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-set" title="Permalink">#</a><a href="/packages/stdlib/data/concurrent/once-cell/source/#L55" title="View source at line 55">Source</a></span></div>
<div class="doc-body">

Attempt to initialize the cell with `value`. Returns `True` if this call
won initialization, or `False` if another task already claimed or filled it.

</div>
</article>
