# engine/mem/slab/spec

Compile-time formal TLA+-style model M1 (`SlabMachine`) for the generational slab allocator (`engine/mem/slab`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import engine/mem/slab/spec</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/engine/mem/slab/spec/source/">View source</a><a href="/packages/search/?q=%2Bengine/mem/slab/spec">Search module</a><a href="/reference-sources/engine/mem/slab/spec.cinch" download="spec.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../../data/bool.md), [data/core](../../../data/core.md), [data/nat](../../../data/nat.md), [data/option](../../../data/option.md).

<details class="doc-notes"><summary>Module notes</summary>

Compile-time formal TLA+-style model M1 (`SlabMachine`) for the
generational slab allocator (`Engine.Mem.Slab`).

Models a 3-slot generational slab with an explicit intrusive freelist
(`free-head` + per-slot `next-free` links using `99` for live and `98` for
freelist tail), non-zero per-slot generations cycling `1 -> 2 -> 3 -> 1`,
and an explicit tracked stale handle exercising ABA reuse when a freed slot
is reallocated with an incremented generation.

Exhaustively model-checked at compile time (`max_states = 65536`,
`capped: false`, `0 violations`):
  * `slabInvariants` (`always`): conservation (`live + free == 3`), exact
    acyclic intrusive freelist matching all non-live slots (no double-alloc,
    no live slot on freelist), non-zero generations, and stale/null handle
    lookup ALWAYS returning `None`.
  * `slabDeadlockFree` (`deadlock_free`): every reachable state has at least
    one enabled transition.
  * `slabReusable` (`leads_to` under `fair = [slab-step-free]`): a full slab
    always becomes reusable (`live == 3 ~> live < 3`).
  * `refines SlabMachine AbstractSlabMap` (with `measure = slab-stutter-rank`):
    checked stuttering simulation proving the intrusive freelist + generation
    array refines a pure abstract live-slot map without infinite stuttering.

</details>

<details class="doc-synopsis" open><summary>Synopsis (17 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-AbstractSlabState">AbstractSlabState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbstractSlabState</strong></code></li><li><a class="syn-name" href="#t-ModelHandle">ModelHandle</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ModelHandle</strong></code></li><li><a class="syn-name" href="#t-ModelSlot">ModelSlot</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ModelSlot</strong></code></li><li><a class="syn-name" href="#t-ModelState">ModelState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ModelState</strong></code></li><li><a class="syn-name" href="#v-abs-slab-alloc">abs-slab-alloc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-slab-alloc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelSlot" title="engine/mem/slab/spec.ModelSlot">ModelSlot</a> <span class="tok-operator">-&gt;</span> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> 1) 3) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-AbstractSlabState" title="engine/mem/slab/spec.AbstractSlabState">AbstractSlabState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-AbstractSlabState" title="engine/mem/slab/spec.AbstractSlabState">AbstractSlabState</a></code></li><li><a class="syn-name" href="#v-abs-slab-free">abs-slab-free</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-slab-free</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelSlot" title="engine/mem/slab/spec.ModelSlot">ModelSlot</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-AbstractSlabState" title="engine/mem/slab/spec.AbstractSlabState">AbstractSlabState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-AbstractSlabState" title="engine/mem/slab/spec.AbstractSlabState">AbstractSlabState</a></code></li><li><a class="syn-name" href="#v-model-init">model-init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">model-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelState" title="engine/mem/slab/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-model-invariants">model-invariants</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">model-invariants</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelState" title="engine/mem/slab/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-model-live-tag">model-live-tag</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">model-live-tag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-model-lookup">model-lookup</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">model-lookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelState" title="engine/mem/slab/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelHandle" title="engine/mem/slab/spec.ModelHandle">ModelHandle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-model-next-gen">model-next-gen</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">model-next-gen</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-model-none-tag">model-none-tag</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">model-none-tag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-model-view">model-view</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">model-view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelState" title="engine/mem/slab/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-AbstractSlabState" title="engine/mem/slab/spec.AbstractSlabState">AbstractSlabState</a></code></li><li><a class="syn-name" href="#v-step-alloc">step-alloc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-alloc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelState" title="engine/mem/slab/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelState" title="engine/mem/slab/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-free">step-free</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-free</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelSlot" title="engine/mem/slab/spec.ModelSlot">ModelSlot</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelState" title="engine/mem/slab/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelState" title="engine/mem/slab/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-stale-lookup">step-stale-lookup</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-stale-lookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelState" title="engine/mem/slab/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelState" title="engine/mem/slab/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-stutter-rank">stutter-rank</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stutter-rank</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelState" title="engine/mem/slab/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-AbstractSlabState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbstractSlabState</strong></code><span class="doc-sig-links"><a href="#t-AbstractSlabState" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/spec/source/#L318" title="View source at line 318">Source</a></span></div>
<div class="doc-body">

Pure abstract 3-slot map (`slot -> Option gen`) with no freelist details.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AbstractSlabState"><code><strong class="tok-constructor">AbstractSlabState</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-AbstractSlabState" title="engine/mem/slab/spec.AbstractSlabState">AbstractSlabState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">s0</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">abs-s1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">abs-s2</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ModelHandle">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ModelHandle</strong></code><span class="doc-sig-links"><a href="#t-ModelHandle" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/spec/source/#L48" title="View source at line 48">Source</a></span></div>
<div class="doc-body">

Generational handle in the formal model (`slot` + non-zero `gen`).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ModelHandle"><code><strong class="tok-constructor">ModelHandle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelSlot" title="engine/mem/slab/spec.ModelSlot">ModelSlot</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelHandle" title="engine/mem/slab/spec.ModelHandle">ModelHandle</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">slot</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelSlot" title="engine/mem/slab/spec.ModelSlot">ModelSlot</a></code></li><li><code><span class="tok-variable">gen</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ModelSlot">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ModelSlot</strong></code><span class="doc-sig-links"><a href="#t-ModelSlot" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/spec/source/#L42" title="View source at line 42">Source</a></span></div>
<div class="doc-body">

Finite 3-slot identifier domain (`S0`, `S1`, `S2`).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-S0"><code><strong class="tok-constructor">S0</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelSlot" title="engine/mem/slab/spec.ModelSlot">ModelSlot</a></code></li><li id="k-S1"><code><strong class="tok-constructor">S1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelSlot" title="engine/mem/slab/spec.ModelSlot">ModelSlot</a></code></li><li id="k-S2"><code><strong class="tok-constructor">S2</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelSlot" title="engine/mem/slab/spec.ModelSlot">ModelSlot</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ModelState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ModelState</strong></code><span class="doc-sig-links"><a href="#t-ModelState" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/spec/source/#L58" title="View source at line 58">Source</a></span></div>
<div class="doc-body">

Explicit 3-slot generational slab state mirroring `RawSlab`:
  * `s*-next == 99` (`model-live-tag`) marks a currently live slot.
  * `s*-next == 98` (`model-none-tag`) marks the tail of the freelist.
  * `s*-next in {0, 1, 2}` links to the next free slot.
  * `stale` retains a previously freed handle across subsequent
    allocations/frees to exercise ABA reuse checks.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ModelState"><code><strong class="tok-constructor">ModelState</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelHandle" title="engine/mem/slab/spec.ModelHandle">ModelHandle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelState" title="engine/mem/slab/spec.ModelState">ModelState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">free-head</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">live-count</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">s0-gen</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">s0-next</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">s1-gen</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">s1-next</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">s2-gen</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">s2-next</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">stale</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelHandle" title="engine/mem/slab/spec.ModelHandle">ModelHandle</a></code></li><li><code><span class="tok-variable">stale-ok</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-abs-slab-alloc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-slab-alloc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelSlot" title="engine/mem/slab/spec.ModelSlot">ModelSlot</a> <span class="tok-operator">-&gt;</span> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> 1) 3) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-AbstractSlabState" title="engine/mem/slab/spec.AbstractSlabState">AbstractSlabState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-AbstractSlabState" title="engine/mem/slab/spec.AbstractSlabState">AbstractSlabState</a></code><span class="doc-sig-links"><a href="#v-abs-slab-alloc" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/spec/source/#L324" title="View source at line 324">Source</a></span></div>
<div class="doc-body">

Abstract allocation: occupy an empty slot with a non-zero generation.

</div>
</article>

<article class="doc-entry" id="v-abs-slab-free">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-slab-free</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelSlot" title="engine/mem/slab/spec.ModelSlot">ModelSlot</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-AbstractSlabState" title="engine/mem/slab/spec.AbstractSlabState">AbstractSlabState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-AbstractSlabState" title="engine/mem/slab/spec.AbstractSlabState">AbstractSlabState</a></code><span class="doc-sig-links"><a href="#v-abs-slab-free" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/spec/source/#L337" title="View source at line 337">Source</a></span></div>
<div class="doc-body">

Abstract deallocation: clear an occupied slot back to `None`.

</div>
</article>

<article class="doc-entry" id="v-model-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">model-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelState" title="engine/mem/slab/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-model-init" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/spec/source/#L90" title="View source at line 90">Source</a></span></div>
<div class="doc-body">

Initial empty 3-slot slab: freelist `0 -> 1 -> 2 -> NONE`, all gens `1`.

</div>
</article>

<article class="doc-entry" id="v-model-invariants">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">model-invariants</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelState" title="engine/mem/slab/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-model-invariants" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/spec/source/#L290" title="View source at line 290">Source</a></span></div>
</article>

<article class="doc-entry" id="v-model-live-tag">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">model-live-tag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-model-live-tag" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/spec/source/#L70" title="View source at line 70">Source</a></span></div>
</article>

<article class="doc-entry" id="v-model-lookup">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">model-lookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelState" title="engine/mem/slab/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelHandle" title="engine/mem/slab/spec.ModelHandle">ModelHandle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-model-lookup" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/spec/source/#L106" title="View source at line 106">Source</a></span></div>
<div class="doc-body">

Look up `h` in `s`: returns `Some slot-idx` iff the slot is currently
live AND its generation matches `h.mh-gen` (> 0), else `None`.

</div>
</article>

<article class="doc-entry" id="v-model-next-gen">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">model-next-gen</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-model-next-gen" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/spec/source/#L86" title="View source at line 86">Source</a></span></div>
<div class="doc-body">

Advance non-zero model generation across `{1, 2, 3}`, skipping `0`.

</div>
</article>

<article class="doc-entry" id="v-model-none-tag">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">model-none-tag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-model-none-tag" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/spec/source/#L73" title="View source at line 73">Source</a></span></div>
</article>

<article class="doc-entry" id="v-model-view">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">model-view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelState" title="engine/mem/slab/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-AbstractSlabState" title="engine/mem/slab/spec.AbstractSlabState">AbstractSlabState</a></code><span class="doc-sig-links"><a href="#v-model-view" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/spec/source/#L358" title="View source at line 358">Source</a></span></div>
<div class="doc-body">

Projection mapping concrete intrusive-freelist state to `AbstractSlabState`.

</div>
</article>

<article class="doc-entry" id="v-step-alloc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-alloc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelState" title="engine/mem/slab/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelState" title="engine/mem/slab/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-alloc" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/spec/source/#L125" title="View source at line 125">Source</a></span></div>
<div class="doc-body">

Pop the head of the intrusive freelist and mark the slot live.
Disabled (`None`) when the slab is full (`free-head == model-none-tag`).

</div>
</article>

<article class="doc-entry" id="v-step-free">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-free</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelSlot" title="engine/mem/slab/spec.ModelSlot">ModelSlot</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelState" title="engine/mem/slab/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelState" title="engine/mem/slab/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-free" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/spec/source/#L179" title="View source at line 179">Source</a></span></div>
<div class="doc-body">

Free live slot `sl`, incrementing its generation (skipping `0`), pushing
it onto the intrusive freelist, and recording the freed handle as `stale`
so subsequent ABA reallocations are tested by `slab-step-stale-lookup`.

</div>
</article>

<article class="doc-entry" id="v-step-stale-lookup">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-stale-lookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelState" title="engine/mem/slab/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelState" title="engine/mem/slab/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-stale-lookup" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/spec/source/#L232" title="View source at line 232">Source</a></span></div>
<div class="doc-body">

Exercise lookup of a tracked stale handle (including after ABA reuse of
the same slot index with an incremented generation) and assert it returns `None`.

</div>
</article>

<article class="doc-entry" id="v-stutter-rank">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stutter-rank</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/slab/spec/#t-ModelState" title="engine/mem/slab/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-stutter-rank" title="Permalink">#</a><a href="/packages/stdlib/engine/mem/slab/spec/source/#L366" title="View source at line 366">Source</a></span></div>
<div class="doc-body">

Strictly decreasing stuttering measure for `slab-step-stale-lookup`.

</div>
</article>
