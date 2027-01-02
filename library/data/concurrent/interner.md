# data/concurrent/interner

A thread-safe structural value <-> Nat ID interner.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/concurrent/interner</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/concurrent/interner/source/">View source</a><a href="/packages/search/?q=%2Bdata/concurrent/interner">Search module</a><a href="/reference-sources/data/concurrent/interner.cinch" download="interner.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/concurrent/hash-map](hash-map.md), [data/hash](../hash.md), [data/machine](../machine.md), [data/nat](../nat.md), [data/option](../option.md), [effect/concurrent/atomic](../../effect/concurrent/atomic.md), [relation/eq](../../relation/eq.md).

<details class="doc-notes"><summary>Module notes</summary>

Data.Concurrent.Interner: a thread-safe structural value <-> Nat ID interner.

Backed by two `ConcurrentHashMap` tables (`value -> Nat` and `Nat -> value`)
plus an `AtomicU64` sequence counter. Interning the same value concurrently
from multiple tasks always returns the unique canonical ID that resolves
back to an equal value.

</details>

<details class="doc-synopsis" open><summary>Synopsis (5 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Interner">Interner</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Interner</strong> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-intern">intern</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">intern</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">h</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/hash/#c-Hash" title="data/hash.Hash">Hash</a> <span class="tok-variable">a</span>, <span class="tok-variable">eq</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/interner/#t-Interner" title="data/concurrent/interner.Interner">Interner</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-interner-resolve">interner-resolve</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">interner-resolve</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/interner/#t-Interner" title="data/concurrent/interner.Interner">Interner</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-len">len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">len</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/interner/#t-Interner" title="data/concurrent/interner.Interner">Interner</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/interner/#t-Interner" title="data/concurrent/interner.Interner">Interner</a> <span class="tok-variable">a</span></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Interner">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Interner</strong> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#t-Interner" title="Permalink">#</a><a href="/packages/stdlib/data/concurrent/interner/source/#L22" title="View source at line 22">Source</a></span></div>
<div class="doc-body">

A concurrent bidirectional value interner.

</div>
</article>

# Values

<article class="doc-entry" id="v-intern">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">intern</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">h</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/hash/#c-Hash" title="data/hash.Hash">Hash</a> <span class="tok-variable">a</span>, <span class="tok-variable">eq</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/interner/#t-Interner" title="data/concurrent/interner.Interner">Interner</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-intern" title="Permalink">#</a><a href="/packages/stdlib/data/concurrent/interner/source/#L34" title="View source at line 34">Source</a></span></div>
<div class="doc-body">

Intern `value`, returning its canonical `Nat` ID.

</div>
</article>

<article class="doc-entry" id="v-interner-resolve">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">interner-resolve</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/interner/#t-Interner" title="data/concurrent/interner.Interner">Interner</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-interner-resolve" title="Permalink">#</a><a href="/packages/stdlib/data/concurrent/interner/source/#L44" title="View source at line 44">Source</a></span></div>
<div class="doc-body">

Resolve an interned `Nat` ID back to its stored value.

</div>
</article>

<article class="doc-entry" id="v-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">len</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/interner/#t-Interner" title="data/concurrent/interner.Interner">Interner</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-len" title="Permalink">#</a><a href="/packages/stdlib/data/concurrent/interner/source/#L49" title="View source at line 49">Source</a></span></div>
<div class="doc-body">

Approximate number of distinct interned values.

</div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/concurrent/interner/#t-Interner" title="data/concurrent/interner.Interner">Interner</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/data/concurrent/interner/source/#L26" title="View source at line 26">Source</a></span></div>
<div class="doc-body">

Create an empty `ConcurrentInterner`.

</div>
</article>
