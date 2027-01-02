# engine/ring/spec

Compile-time TLA+-style explicit-state model of the bounded (`cap = 4`) SPSC + LMAX Disruptor ring protocol with:

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import engine/ring/spec</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/engine/ring/spec/source/">View source</a><a href="/packages/search/?q=%2Bengine/ring/spec">Search module</a><a href="/reference-sources/engine/ring/spec.cinch" download="spec.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../../algebra/arithmetic.md), [data/bool](../../data/bool.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md).

<details class="doc-notes"><summary>Module notes</summary>

Formal Model M2 (`RingSyncMachine`): compile-time TLA+-style explicit-state
model of the bounded (`cap = 4`) SPSC + LMAX Disruptor ring protocol with:

  * Power-of-two cyclic sequence numbers (mod `2 * cap = 8`, proving full
    wraparound across laps without state-space capping)
  * Explicit in-flight `%1` `ClaimToken` state (`prod-claim` vs `prod-pub`)
  * Per-slot sequence tags (`s0..s3`) proving no overwrite of unread slots,
    no read before publication, and exact FIFO sequence delivery
  * `SequenceBarrier` consumer cursor (`cons <= barrier <= prod-pub`)
  * `WaitAdaptivePark` SeqCst Dekker park/wake protocol (`cons-parked` and
    `wake-flag`) proving deadlock-freedom (zero lost wakeups)
  * Checked stuttering-aware simulation refinement
    `refines RingSyncMachine AbstractFifoQueue` with a strictly decreasing
    stuttering rank `measure`.

</details>

<details class="doc-synopsis" open><summary>Synopsis (14 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-AbsQueueState">AbsQueueState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsQueueState</strong></code></li><li><a class="syn-name" href="#t-State">State</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">State</strong></code></li><li><a class="syn-name" href="#v-abs-dequeue">abs-dequeue</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-dequeue</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-AbsQueueState" title="engine/ring/spec.AbsQueueState">AbsQueueState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-AbsQueueState" title="engine/ring/spec.AbsQueueState">AbsQueueState</a></code></li><li><a class="syn-name" href="#v-abs-enqueue">abs-enqueue</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-enqueue</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-AbsQueueState" title="engine/ring/spec.AbsQueueState">AbsQueueState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-AbsQueueState" title="engine/ring/spec.AbsQueueState">AbsQueueState</a></code></li><li><a class="syn-name" href="#v-bounds-ok">bounds-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bounds-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-dist">dist</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dist</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-init">init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a></code></li><li><a class="syn-name" href="#v-measure">measure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-step-claim">step-claim</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-claim</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a></code></li><li><a class="syn-name" href="#v-step-consume">step-consume</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-consume</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a></code></li><li><a class="syn-name" href="#v-step-park">step-park</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-park</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a></code></li><li><a class="syn-name" href="#v-step-publish">step-publish</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-publish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a></code></li><li><a class="syn-name" href="#v-step-wake">step-wake</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-wake</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a></code></li><li><a class="syn-name" href="#v-view">view</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-AbsQueueState" title="engine/ring/spec.AbsQueueState">AbsQueueState</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-AbsQueueState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsQueueState</strong></code><span class="doc-sig-links"><a href="#t-AbsQueueState" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/spec/source/#L57" title="View source at line 57">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AbsQueueState"><code><strong class="tok-constructor">AbsQueueState</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-AbsQueueState" title="engine/ring/spec.AbsQueueState">AbsQueueState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">abs-prod</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">abs-cons</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-State">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">State</strong></code><span class="doc-sig-links"><a href="#t-State" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/spec/source/#L83" title="View source at line 83">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-State"><code><strong class="tok-constructor">State</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">prod-claim</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">prod-pub</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">barrier</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">cons</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">inflight</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">cons-parked</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">wake-flag</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">s0</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">s1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">s2</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">s3</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-abs-dequeue">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-dequeue</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-AbsQueueState" title="engine/ring/spec.AbsQueueState">AbsQueueState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-AbsQueueState" title="engine/ring/spec.AbsQueueState">AbsQueueState</a></code><span class="doc-sig-links"><a href="#v-abs-dequeue" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/spec/source/#L67" title="View source at line 67">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-enqueue">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-enqueue</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-AbsQueueState" title="engine/ring/spec.AbsQueueState">AbsQueueState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-AbsQueueState" title="engine/ring/spec.AbsQueueState">AbsQueueState</a></code><span class="doc-sig-links"><a href="#v-abs-enqueue" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/spec/source/#L61" title="View source at line 61">Source</a></span></div>
</article>

<article class="doc-entry" id="v-bounds-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bounds-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-bounds-ok" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/spec/source/#L315" title="View source at line 315">Source</a></span></div>
<div class="doc-body">

Combined ring safety invariant:
  1. `0 <= prod-claim - cons <= cap` (bounded occupancy, no overwrite)
  2. `0 <= prod-pub - cons <= prod-claim - cons` (no read before publish)
  3. `inflight` matches `prod-claim - prod-pub` (`0` or `1`)
  4. `0 <= barrier - cons <= prod-pub - cons` (barrier <= upstream producer)
  5. Every physical slot `0..3` holds exact FIFO sequence tag or `slot-empty`
  6. SeqCst Dekker invariant: parked consumer with pending item ALWAYS has
     `wake-flag == True` (no lost wakeup possible)

</div>
</article>

<article class="doc-entry" id="v-dist">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dist</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-dist" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/spec/source/#L43" title="View source at line 43">Source</a></span></div>
<div class="doc-body">

Cyclic forward distance `(a - b) mod 8` (`0 <= result <= 7`).

</div>
</article>

<article class="doc-entry" id="v-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-init" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/spec/source/#L96" title="View source at line 96">Source</a></span></div>
</article>

<article class="doc-entry" id="v-measure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-measure" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/spec/source/#L362" title="View source at line 362">Source</a></span></div>
<div class="doc-body">

Strictly decreasing stuttering measure certifying every internal step
(`claim`, `park`, `wake`, `barrier-poll`) makes progress toward an abstract
`enqueue` or `dequeue` step with zero infinite stuttering.

</div>
</article>

<article class="doc-entry" id="v-step-claim">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-claim</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-step-claim" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/spec/source/#L136" title="View source at line 136">Source</a></span></div>
<div class="doc-body">

Producer acquires a `%1 ClaimToken` when no claim is in flight and the
ring has free capacity (`0 <= prod-claim - cons < cap`).

</div>
</article>

<article class="doc-entry" id="v-step-consume">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-consume</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-step-consume" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/spec/source/#L252" title="View source at line 252">Source</a></span></div>
<div class="doc-body">

Consumer `SequenceBarrier` poll + FIFO slot consumption:
  * If `barrier == cons` and `prod-pub /= cons`: refresh `barrier` from `prod-pub`
  * Else (`cons < barrier <= prod-pub`): read slot `cons % 4` (verifying exact
    published sequence tag `s.cons`), clear slot, and advance `cons` by 1.

</div>
</article>

<article class="doc-entry" id="v-step-park">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-park</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-step-park" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/spec/source/#L181" title="View source at line 181">Source</a></span></div>
<div class="doc-body">

Consumer `WaitAdaptivePark` SeqCst Dekker park protocol:
  * Phase 0 -> 1: store `cons-parked = 1` + SeqCst fence when ring looks empty
  * Phase 1 -> 2: re-check `prod-pub == cons` after fence; commit park iff still empty

</div>
</article>

<article class="doc-entry" id="v-step-publish">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-publish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-step-publish" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/spec/source/#L157" title="View source at line 157">Source</a></span></div>
<div class="doc-body">

Producer writes the slot payload (exact sequence tag `s.prod-pub`),
linearly consumes the `%1 ClaimToken`, advances `prod-pub` with release
semantics, and performs the SeqCst Dekker wake check on `cons-parked`.

</div>
</article>

<article class="doc-entry" id="v-step-wake">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-wake</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-step-wake" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/spec/source/#L216" title="View source at line 216">Source</a></span></div>
<div class="doc-body">

Consumer `WaitAdaptivePark` wakeup / Dekker park-abort:
  * Phase 1 with `prod-pub /= cons`: Dekker re-check observes concurrent publish -> abort park
  * Phase 2 with `wake-flag`: producer signaled wake -> resume active polling

</div>
</article>

<article class="doc-entry" id="v-view">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-State" title="engine/ring/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spec/#t-AbsQueueState" title="engine/ring/spec.AbsQueueState">AbsQueueState</a></code><span class="doc-sig-links"><a href="#v-view" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/spec/source/#L356" title="View source at line 356">Source</a></span></div>
<div class="doc-body">

Abstraction map from concrete `RingSyncMachine` to `AbstractFifoQueue`.

</div>
</article>
