# engine/timer/spec

Formal Model M4 (`TimerWheelMachine`) for `engine/timer`.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import engine/timer/spec</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/engine/timer/spec/source/">View source</a><a href="/packages/search/?q=%2Bengine/timer/spec">Search module</a><a href="/reference-sources/engine/timer/spec.cinch" download="spec.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md).

<details class="doc-notes"><summary>Module notes</summary>

Formal Model M4 (`TimerWheelMachine`) for `Engine.Timer`.

Verifies the exact XOR hierarchical level-placement and multi-level cascade
algorithm on a miniature 2-level hierarchical wheel (4 slots x 2 levels =
16 ticks, 2 bounded timer slots `Slot0`, `Slot1`):

  * `noEarlyFireAndExactCount` (safety):
      - No timer ever fires before (or after) its exact `deadline`.
      - No cancelled timer ever fires.
      - `activeCount == countArmed` and `wheelLinks == activeCount`.
      - Every armed timer satisfies the exact XOR level/slot placement invariant.
  * `timerDeadlockFree` (safety): `deadlock_free = (True)`.
  * `allTimersFire` & `allActiveDrain` (liveness, `fair = [tw-step-tick]`):
      - Every uncancelled armed timer eventually fires at its exact deadline.
  * `refines TimerWheelMachine AbstractTimerSet` (stuttering simulation with
    ranking `measure`):
      - Every cascade step is a pure stuttering step that strictly decreases
        `tw-cascade-measure` (pending L1 timers), proving cascades strictly
        terminate with zero stuttering livelock.

</details>

<details class="doc-synopsis" open><summary>Synopsis (16 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-AbsTimer">AbsTimer</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsTimer</strong></code></li><li><a class="syn-name" href="#t-AbsWheelState">AbsWheelState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsWheelState</strong></code></li><li><a class="syn-name" href="#t-DeltaChoice">DeltaChoice</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DeltaChoice</strong></code></li><li><a class="syn-name" href="#t-Slot">Slot</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Slot</strong></code></li><li><a class="syn-name" href="#t-WheelState">WheelState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">WheelState</strong></code></li><li><a class="syn-name" href="#t-WheelTimer">WheelTimer</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">WheelTimer</strong></code></li><li><a class="syn-name" href="#v-abs-cancel">abs-cancel</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-cancel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-Slot" title="engine/timer/spec.Slot">Slot</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-AbsWheelState" title="engine/timer/spec.AbsWheelState">AbsWheelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-AbsWheelState" title="engine/timer/spec.AbsWheelState">AbsWheelState</a></code></li><li><a class="syn-name" href="#v-abs-schedule">abs-schedule</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-schedule</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-Slot" title="engine/timer/spec.Slot">Slot</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-DeltaChoice" title="engine/timer/spec.DeltaChoice">DeltaChoice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-AbsWheelState" title="engine/timer/spec.AbsWheelState">AbsWheelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-AbsWheelState" title="engine/timer/spec.AbsWheelState">AbsWheelState</a></code></li><li><a class="syn-name" href="#v-abs-step-tick">abs-step-tick</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-step-tick</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-AbsWheelState" title="engine/timer/spec.AbsWheelState">AbsWheelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-AbsWheelState" title="engine/timer/spec.AbsWheelState">AbsWheelState</a></code></li><li><a class="syn-name" href="#v-tw-cancel">tw-cancel</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tw-cancel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-Slot" title="engine/timer/spec.Slot">Slot</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelState" title="engine/timer/spec.WheelState">WheelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelState" title="engine/timer/spec.WheelState">WheelState</a></code></li><li><a class="syn-name" href="#v-tw-cascade-measure">tw-cascade-measure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tw-cascade-measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelState" title="engine/timer/spec.WheelState">WheelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-tw-place-level">tw-place-level</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tw-place-level</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-tw-place-slot">tw-place-slot</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tw-place-slot</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-tw-schedule">tw-schedule</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tw-schedule</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-Slot" title="engine/timer/spec.Slot">Slot</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-DeltaChoice" title="engine/timer/spec.DeltaChoice">DeltaChoice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelState" title="engine/timer/spec.WheelState">WheelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelState" title="engine/timer/spec.WheelState">WheelState</a></code></li><li><a class="syn-name" href="#v-tw-step-tick">tw-step-tick</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tw-step-tick</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelState" title="engine/timer/spec.WheelState">WheelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelState" title="engine/timer/spec.WheelState">WheelState</a></code></li><li><a class="syn-name" href="#v-tw-view">tw-view</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tw-view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelState" title="engine/timer/spec.WheelState">WheelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-AbsWheelState" title="engine/timer/spec.AbsWheelState">AbsWheelState</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-AbsTimer">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsTimer</strong></code><span class="doc-sig-links"><a href="#t-AbsTimer" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/spec/source/#L330" title="View source at line 330">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AbsIdle"><code><strong class="tok-constructor">AbsIdle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-AbsTimer" title="engine/timer/spec.AbsTimer">AbsTimer</a></code></li><li id="k-AbsArmed"><code><strong class="tok-constructor">AbsArmed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-AbsTimer" title="engine/timer/spec.AbsTimer">AbsTimer</a></code></li><li id="k-AbsFired"><code><strong class="tok-constructor">AbsFired</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-AbsTimer" title="engine/timer/spec.AbsTimer">AbsTimer</a></code></li><li id="k-AbsCancelled"><code><strong class="tok-constructor">AbsCancelled</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-AbsTimer" title="engine/timer/spec.AbsTimer">AbsTimer</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-AbsWheelState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsWheelState</strong></code><span class="doc-sig-links"><a href="#t-AbsWheelState" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/spec/source/#L336" title="View source at line 336">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AbsWheelState"><code><strong class="tok-constructor">AbsWheelState</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-AbsTimer" title="engine/timer/spec.AbsTimer">AbsTimer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-AbsTimer" title="engine/timer/spec.AbsTimer">AbsTimer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-AbsWheelState" title="engine/timer/spec.AbsWheelState">AbsWheelState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">absNow</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">absT0</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-AbsTimer" title="engine/timer/spec.AbsTimer">AbsTimer</a></code></li><li><code><span class="tok-variable">absT1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-AbsTimer" title="engine/timer/spec.AbsTimer">AbsTimer</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-DeltaChoice">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DeltaChoice</strong></code><span class="doc-sig-links"><a href="#t-DeltaChoice" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/spec/source/#L41" title="View source at line 41">Source</a></span></div>
<div class="doc-body">

Representative delay choices exercising L0 immediate, L0 near, L0/L1 wrap
boundary, L1 +1 bucket cascade, and L1 +2 bucket cascade.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-D0"><code><strong class="tok-constructor">D0</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-DeltaChoice" title="engine/timer/spec.DeltaChoice">DeltaChoice</a></code></li><li id="k-D1"><code><strong class="tok-constructor">D1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-DeltaChoice" title="engine/timer/spec.DeltaChoice">DeltaChoice</a></code></li><li id="k-D3"><code><strong class="tok-constructor">D3</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-DeltaChoice" title="engine/timer/spec.DeltaChoice">DeltaChoice</a></code></li><li id="k-D4"><code><strong class="tok-constructor">D4</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-DeltaChoice" title="engine/timer/spec.DeltaChoice">DeltaChoice</a></code></li><li id="k-D8"><code><strong class="tok-constructor">D8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-DeltaChoice" title="engine/timer/spec.DeltaChoice">DeltaChoice</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Slot">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Slot</strong></code><span class="doc-sig-links"><a href="#t-Slot" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/spec/source/#L35" title="View source at line 35">Source</a></span></div>
<div class="doc-body">

Bounded 2-timer domain (`Fin 2`).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Slot0"><code><strong class="tok-constructor">Slot0</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-Slot" title="engine/timer/spec.Slot">Slot</a></code></li><li id="k-Slot1"><code><strong class="tok-constructor">Slot1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-Slot" title="engine/timer/spec.Slot">Slot</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-WheelState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">WheelState</strong></code><span class="doc-sig-links"><a href="#t-WheelState" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/spec/source/#L80" title="View source at line 80">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-WheelState"><code><strong class="tok-constructor">WheelState</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelTimer" title="engine/timer/spec.WheelTimer">WheelTimer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelTimer" title="engine/timer/spec.WheelTimer">WheelTimer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelState" title="engine/timer/spec.WheelState">WheelState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">now</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">t0</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelTimer" title="engine/timer/spec.WheelTimer">WheelTimer</a></code></li><li><code><span class="tok-variable">t1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelTimer" title="engine/timer/spec.WheelTimer">WheelTimer</a></code></li><li><code><span class="tok-variable">activeCount</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">wheelLinks</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">earlyFire</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">lateFire</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">cancelledFire</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-WheelTimer">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">WheelTimer</strong></code><span class="doc-sig-links"><a href="#t-WheelTimer" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/spec/source/#L59" title="View source at line 59">Source</a></span></div>
<div class="doc-body">

Concrete per-timer wheel state:
  WtArmed deadline level slot
where `level` is 0 (L0, 1 tick/slot) or 1 (L1, 4 ticks/slot) and `slot` in 0..3.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-WtIdle"><code><strong class="tok-constructor">WtIdle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelTimer" title="engine/timer/spec.WheelTimer">WheelTimer</a></code></li><li id="k-WtArmed"><code><strong class="tok-constructor">WtArmed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelTimer" title="engine/timer/spec.WheelTimer">WheelTimer</a></code></li><li id="k-WtFired"><code><strong class="tok-constructor">WtFired</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelTimer" title="engine/timer/spec.WheelTimer">WheelTimer</a></code></li><li id="k-WtCancelled"><code><strong class="tok-constructor">WtCancelled</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelTimer" title="engine/timer/spec.WheelTimer">WheelTimer</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-abs-cancel">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-cancel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-Slot" title="engine/timer/spec.Slot">Slot</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-AbsWheelState" title="engine/timer/spec.AbsWheelState">AbsWheelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-AbsWheelState" title="engine/timer/spec.AbsWheelState">AbsWheelState</a></code><span class="doc-sig-links"><a href="#v-abs-cancel" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/spec/source/#L370" title="View source at line 370">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-schedule">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-schedule</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-Slot" title="engine/timer/spec.Slot">Slot</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-DeltaChoice" title="engine/timer/spec.DeltaChoice">DeltaChoice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-AbsWheelState" title="engine/timer/spec.AbsWheelState">AbsWheelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-AbsWheelState" title="engine/timer/spec.AbsWheelState">AbsWheelState</a></code><span class="doc-sig-links"><a href="#v-abs-schedule" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/spec/source/#L356" title="View source at line 356">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-step-tick">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-step-tick</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-AbsWheelState" title="engine/timer/spec.AbsWheelState">AbsWheelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-AbsWheelState" title="engine/timer/spec.AbsWheelState">AbsWheelState</a></code><span class="doc-sig-links"><a href="#v-abs-step-tick" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/spec/source/#L381" title="View source at line 381">Source</a></span></div>
</article>

<article class="doc-entry" id="v-tw-cancel">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tw-cancel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-Slot" title="engine/timer/spec.Slot">Slot</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelState" title="engine/timer/spec.WheelState">WheelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelState" title="engine/timer/spec.WheelState">WheelState</a></code><span class="doc-sig-links"><a href="#v-tw-cancel" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/spec/source/#L163" title="View source at line 163">Source</a></span></div>
<div class="doc-body">

Action 2: Cancel an armed timer slot (unlinks immediately; cancelled timer never fires).

</div>
</article>

<article class="doc-entry" id="v-tw-cascade-measure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tw-cascade-measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelState" title="engine/timer/spec.WheelState">WheelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-tw-cascade-measure" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/spec/source/#L435" title="View source at line 435">Source</a></span></div>
</article>

<article class="doc-entry" id="v-tw-place-level">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tw-place-level</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-tw-place-level" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/spec/source/#L68" title="View source at line 68">Source</a></span></div>
<div class="doc-body">

Exact 2-level XOR hierarchical placement (identical to `Engine.Timer.compute-bucket`):
  * L0 iff `deadline / 4 == now / 4` (same 4-tick L1 bucket), slot = `deadline % 4`.
  * L1 iff `deadline / 4 > now / 4`, slot = `deadline / 4`.

</div>
</article>

<article class="doc-entry" id="v-tw-place-slot">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tw-place-slot</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-tw-place-slot" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/spec/source/#L74" title="View source at line 74">Source</a></span></div>
</article>

<article class="doc-entry" id="v-tw-schedule">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tw-schedule</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-Slot" title="engine/timer/spec.Slot">Slot</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-DeltaChoice" title="engine/timer/spec.DeltaChoice">DeltaChoice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelState" title="engine/timer/spec.WheelState">WheelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelState" title="engine/timer/spec.WheelState">WheelState</a></code><span class="doc-sig-links"><a href="#v-tw-schedule" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/spec/source/#L126" title="View source at line 126">Source</a></span></div>
<div class="doc-body">

Action 1: Schedule an idle timer slot with delay `d` (within the 16-tick epoch).

</div>
</article>

<article class="doc-entry" id="v-tw-step-tick">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tw-step-tick</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelState" title="engine/timer/spec.WheelState">WheelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelState" title="engine/timer/spec.WheelState">WheelState</a></code><span class="doc-sig-links"><a href="#v-tw-step-tick" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/spec/source/#L221" title="View source at line 221">Source</a></span></div>
<div class="doc-body">

Action 3: Step the timer wheel (continuously enabled -> deadlock-free):
  1. Cascade one L1 timer in current L1 bucket `(now / 4)` down to L0 (stuttering step).
  2. Fire all due L0 timers in current L0 bucket `(now % 4)`.
  3. Advance `now -> now + 1` while `now < 15`.
  4. Roll over epoch `now: 15 -> 0` (all timers drained) resetting `Fired`/`Cancelled` to `Idle`.

</div>
</article>

<article class="doc-entry" id="v-tw-view">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tw-view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-WheelState" title="engine/timer/spec.WheelState">WheelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/spec/#t-AbsWheelState" title="engine/timer/spec.AbsWheelState">AbsWheelState</a></code><span class="doc-sig-links"><a href="#v-tw-view" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/spec/source/#L420" title="View source at line 420">Source</a></span></div>
</article>
