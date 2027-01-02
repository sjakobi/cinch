# effect/allocator

Zig-style explicit allocator capabilities (`Allocator r`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/allocator</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/allocator/source/">View source</a><a href="/packages/search/?q=%2Beffect/allocator">Search module</a><a href="/reference-sources/effect/allocator.cinch" download="allocator.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/core](../data/core.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [effect/arena](arena.md), [relation/ord](../relation/ord.md).

<details class="doc-notes"><summary>Module notes</summary>

Effect.Allocator: Zig-style explicit allocator capabilities (`Allocator r`).

An `Allocator r` is an unforgeable, region-indexed capability (`#[capability]`)
representing a concrete memory allocation strategy (global heap, bump arena,
fixed-buffer arena, counted fixed pool, byte-budgeted allocator, or custom
Cinch allocator closures). Because `r :: Region` is Rank-2 universally
quantified in every `with-*-allocator` combinator, an `Allocator r` handle
can never escape its defining scope.

Functions may take `Allocator r` either explicitly (`Allocator r -> ...`)
or as a lexical capability (`using (alloc :: Allocator r) => ...`).

Return values from `with-bump-allocator`, `with-fixed-buffer-allocator`,
`with-pool-allocator`, and `with-custom-allocator` are automatically
evacuated into the enclosing allocator before teardown; cross-allocator
transfer inside a scope is performed explicitly via `evacuate` and
`evacuate-global`.

</details>

<details class="doc-synopsis" open><summary>Synopsis (18 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Allocator">Allocator</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Allocator</strong> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>)</code></li><li><a class="syn-name" href="#t-BudgetError">BudgetError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BudgetError</strong></code></li><li><a class="syn-name" href="#v-alloc-bytes">alloc-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">alloc-bytes</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-alloc-count">alloc-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">alloc-count</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-alloc-peak-bytes">alloc-peak-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">alloc-peak-bytes</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-alloc-raw">alloc-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">alloc-raw</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-alloc-reset">alloc-reset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">alloc-reset</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-alloc-used-bytes">alloc-used-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">alloc-used-bytes</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-evacuate">evacuate</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">evacuate</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-evacuate-global">evacuate-global</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">evacuate-global</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-free-raw">free-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">free-raw</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-in-allocator">in-allocator</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">in-allocator</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-with-budget-allocator">with-budget-allocator</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-budget-allocator</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> (<span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/arena/#t-BudgetError" title="effect/arena.BudgetError">BudgetError</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-with-bump-allocator">with-bump-allocator</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-bump-allocator</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-with-custom-allocator">with-custom-allocator</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-custom-allocator</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>) <span class="tok-operator">-&gt;</span> (<span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-with-fixed-buffer-allocator">with-fixed-buffer-allocator</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-fixed-buffer-allocator</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> (<span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/arena/#t-BudgetError" title="effect/arena.BudgetError">BudgetError</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-with-global-allocator">with-global-allocator</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-global-allocator</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-with-pool-allocator">with-pool-allocator</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-pool-allocator</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> (<span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/arena/#t-BudgetError" title="effect/arena.BudgetError">BudgetError</a> <span class="tok-variable">a</span></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Allocator">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Allocator</strong> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>)</code><span class="doc-sig-links"><a href="#t-Allocator" title="Permalink">#</a><a href="/packages/stdlib/effect/allocator/source/#L34" title="View source at line 34">Source</a></span></div>
<div class="doc-body">

Unforgeable region-indexed allocator capability.

</div>
</article>

<article class="doc-entry" id="t-BudgetError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BudgetError</strong></code><span class="doc-sig-links"><a href="#t-BudgetError" title="Permalink">#</a><a href="/packages/stdlib/effect/arena/source/#L24" title="View source at line 24">Source</a></span></div>
<div class="doc-body">

Typed error returned when an arena exceeds its byte budget.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Exhausted"><code><strong class="tok-constructor">Exhausted</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/arena/#t-BudgetError" title="effect/arena.BudgetError">BudgetError</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-alloc-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">alloc-bytes</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-alloc-bytes" title="Permalink">#</a><a href="/packages/stdlib/effect/allocator/source/#L113" title="View source at line 113">Source</a></span></div>
<div class="doc-body">

Allocate a zeroed `Bytes` buffer of `n` bytes using `alloc`.

</div>
</article>

<article class="doc-entry" id="v-alloc-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">alloc-count</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-alloc-count" title="Permalink">#</a><a href="/packages/stdlib/effect/allocator/source/#L139" title="View source at line 139">Source</a></span></div>
<div class="doc-body">

Cumulative allocation count recorded by `alloc`.

</div>
</article>

<article class="doc-entry" id="v-alloc-peak-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">alloc-peak-bytes</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-alloc-peak-bytes" title="Permalink">#</a><a href="/packages/stdlib/effect/allocator/source/#L134" title="View source at line 134">Source</a></span></div>
<div class="doc-body">

Peak live bytes recorded by `alloc`.

</div>
</article>

<article class="doc-entry" id="v-alloc-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">alloc-raw</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-alloc-raw" title="Permalink">#</a><a href="/packages/stdlib/effect/allocator/source/#L119" title="View source at line 119">Source</a></span></div>
<div class="doc-body">

Allocate `size` zeroed raw bytes with alignment `align` using `alloc`.
Returns `0` on exhaustion or invalid layout.

</div>
</article>

<article class="doc-entry" id="v-alloc-reset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">alloc-reset</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-alloc-reset" title="Permalink">#</a><a href="/packages/stdlib/effect/allocator/source/#L144" title="View source at line 144">Source</a></span></div>
<div class="doc-body">

Reset a bump, fixed-buffer, or pool allocator in O(1).

</div>
</article>

<article class="doc-entry" id="v-alloc-used-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">alloc-used-bytes</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-alloc-used-bytes" title="Permalink">#</a><a href="/packages/stdlib/effect/allocator/source/#L129" title="View source at line 129">Source</a></span></div>
<div class="doc-body">

Current live/used bytes recorded by `alloc`.

</div>
</article>

<article class="doc-entry" id="v-evacuate">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">evacuate</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-evacuate" title="Permalink">#</a><a href="/packages/stdlib/effect/allocator/source/#L155" title="View source at line 155">Source</a></span></div>
<div class="doc-body">

Deep-copy `val` into destination allocator `dst`.

</div>
</article>

<article class="doc-entry" id="v-evacuate-global">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">evacuate-global</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-evacuate-global" title="Permalink">#</a><a href="/packages/stdlib/effect/allocator/source/#L160" title="View source at line 160">Source</a></span></div>
<div class="doc-body">

Deep-copy `val` directly onto the global heap.

</div>
</article>

<article class="doc-entry" id="v-free-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">free-raw</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-free-raw" title="Permalink">#</a><a href="/packages/stdlib/effect/allocator/source/#L124" title="View source at line 124">Source</a></span></div>
<div class="doc-body">

Free a raw allocation obtained from `alloc-raw`.

</div>
</article>

<article class="doc-entry" id="v-in-allocator">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">in-allocator</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-in-allocator" title="Permalink">#</a><a href="/packages/stdlib/effect/allocator/source/#L150" title="View source at line 150">Source</a></span></div>
<div class="doc-body">

Run `thunk` with `alloc` temporarily bound as the active ambient allocator
for all heap allocations inside `thunk`.

</div>
</article>

<article class="doc-entry" id="v-with-budget-allocator">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-budget-allocator</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> (<span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/arena/#t-BudgetError" title="effect/arena.BudgetError">BudgetError</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-with-budget-allocator" title="Permalink">#</a><a href="/packages/stdlib/effect/allocator/source/#L94" title="View source at line 94">Source</a></span></div>
<div class="doc-body">

Run `body` under a hard live-byte budget (`budget-bytes`) backed by the
global allocator. Exceeding the budget returns `Err Exhausted` in O(1).

</div>
</article>

<article class="doc-entry" id="v-with-bump-allocator">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-bump-allocator</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-with-bump-allocator" title="Permalink">#</a><a href="/packages/stdlib/effect/allocator/source/#L74" title="View source at line 74">Source</a></span></div>
<div class="doc-body">

Run `body` inside a fresh bump allocator. Any returned heap value owned by
the bump allocator is evacuated into the enclosing allocator before teardown.

</div>
</article>

<article class="doc-entry" id="v-with-custom-allocator">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-custom-allocator</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>) <span class="tok-operator">-&gt;</span> (<span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-with-custom-allocator" title="Permalink">#</a><a href="/packages/stdlib/effect/allocator/source/#L100" title="View source at line 100">Source</a></span></div>
<div class="doc-body">

Run `body` with a custom allocator defined by user `alloc :: U64 -> U64 -> U64`
and `free :: U64 -> U64 -> U64 -> Unit` functions.

</div>
</article>

<article class="doc-entry" id="v-with-fixed-buffer-allocator">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-fixed-buffer-allocator</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> (<span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/arena/#t-BudgetError" title="effect/arena.BudgetError">BudgetError</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-with-fixed-buffer-allocator" title="Permalink">#</a><a href="/packages/stdlib/effect/allocator/source/#L81" title="View source at line 81">Source</a></span></div>
<div class="doc-body">

Run `body` inside a fixed-capacity non-growing buffer allocator (`cap-bytes`).
Exhausting the buffer returns `Err Exhausted` in O(1); normal returns evacuate
surviving heap values into the enclosing allocator before teardown.

</div>
</article>

<article class="doc-entry" id="v-with-global-allocator">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-global-allocator</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-with-global-allocator" title="Permalink">#</a><a href="/packages/stdlib/effect/allocator/source/#L68" title="View source at line 68">Source</a></span></div>
<div class="doc-body">

Run `body` with an explicit capability backed by the ambient global heap.

</div>
</article>

<article class="doc-entry" id="v-with-pool-allocator">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-pool-allocator</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> (<span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/allocator/#t-Allocator" title="effect/allocator.Allocator">Allocator</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/arena/#t-BudgetError" title="effect/arena.BudgetError">BudgetError</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-with-pool-allocator" title="Permalink">#</a><a href="/packages/stdlib/effect/allocator/source/#L88" title="View source at line 88">Source</a></span></div>
<div class="doc-body">

Run `body` inside a counted fixed-capacity pool (`cap-bytes`) that recycles
freed blocks individually on RC drop. Exhausting the pool returns `Err Exhausted`
in O(1); normal returns evacuate surviving heap values before teardown.

</div>
</article>
