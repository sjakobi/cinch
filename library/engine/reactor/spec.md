# engine/reactor/spec

Compile-time TLA+-style explicit-state verification of DMA buffer ownership across the Linux `io_uring` submission, async cancellation, completion, and reap lifecycle.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import engine/reactor/spec</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/engine/reactor/spec/source/">View source</a><a href="/packages/search/?q=%2Bengine/reactor/spec">Search module</a><a href="/reference-sources/engine/reactor/spec.cinch" download="spec.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md).

<details class="doc-notes"><summary>Module notes</summary>

Formal Model M3 (`ReactorBufMachine`): compile-time TLA+-style
explicit-state verification of DMA buffer ownership across the Linux
`io_uring` submission, async cancellation, completion, and reap lifecycle.

Models 3 registered DMA buffers (`Fin 3`), each transitioning through:
  * `BufFree`            — owned by the DMA pool free-list
  * `BufAppOwned`        — acquired by the application (safe to read/write)
  * `BufKernelInFlight`  — submitted in an SQE (exclusively owned by kernel)
  * `BufCancelPending`   — `IORING_OP_ASYNC_CANCEL` submitted; kernel STILL
                           owns the buffer until its CQE arrives
  * `BufReadyToReap`     — kernel posted CQE and relinquished DMA ownership

Along with exact bounded queue counters (`sq-pending :: InRange 0 3 Nat`,
`cq-ready :: InRange 0 3 Nat`) and safety tracker `app-access-violated :: Bool`.

Exhaustively model-checked at compile time (`max_states = 65536`,
`capped: false`, `0 violations`):
  * `zeroUseAfterFree` (`always`): application never accesses a buffer while
    `BufKernelInFlight` or `BufCancelPending`; `BufCancelPending` can never
    jump directly to `BufFree` without kernel CQE completion + reap; exact
    conservation of `sq-pending`, `cq-ready`, and total buffer count (`== 3`).
  * `reactorBufDeadlockFree` (`deadlock_free`): every reachable state has at
    least one enabled transition.
  * `zeroBufferLeaks` (`leads_to`): every `BufKernelInFlight` or
    `BufCancelPending` buffer eventually returns all the way to `BufFree`.
  * `zeroKernelStuck` (`leads_to` under weak per-instance fairness): every
    `BufKernelInFlight` / `BufCancelPending` buffer eventually completes and
    is reaped back to `BufAppOwned`.
  * `refines ReactorBufMachine AbstractLinearPool` (with strictly decreasing
    stuttering rank `rbuf-stutter-measure`): proves the 5-state io_uring
    cancel/reap protocol refines a 3-state linear ownership machine
    (`AbsFree <-> AbsApp <-> AbsKernel`) with zero infinite stuttering and
    proves `AbsKernel` can never jump directly to `AbsFree`.

</details>

<details class="doc-synopsis"><summary>Synopsis (23 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-AbsBufOwner">AbsBufOwner</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsBufOwner</strong></code></li><li><a class="syn-name" href="#t-AbsLinearPoolState">AbsLinearPoolState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsLinearPoolState</strong></code></li><li><a class="syn-name" href="#t-BufState">BufState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BufState</strong></code></li><li><a class="syn-name" href="#t-ReactorBufState">ReactorBufState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ReactorBufState</strong></code></li><li><a class="syn-name" href="#v-abs-pool-acquire">abs-pool-acquire</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-pool-acquire</strong>: <span class="tok-constructor">Fin</span> 3 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsLinearPoolState" title="engine/reactor/spec.AbsLinearPoolState">AbsLinearPoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsLinearPoolState" title="engine/reactor/spec.AbsLinearPoolState">AbsLinearPoolState</a></code></li><li><a class="syn-name" href="#v-abs-pool-init">abs-pool-init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-pool-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsLinearPoolState" title="engine/reactor/spec.AbsLinearPoolState">AbsLinearPoolState</a></code></li><li><a class="syn-name" href="#v-abs-pool-reap">abs-pool-reap</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-pool-reap</strong>: <span class="tok-constructor">Fin</span> 3 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsLinearPoolState" title="engine/reactor/spec.AbsLinearPoolState">AbsLinearPoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsLinearPoolState" title="engine/reactor/spec.AbsLinearPoolState">AbsLinearPoolState</a></code></li><li><a class="syn-name" href="#v-abs-pool-release">abs-pool-release</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-pool-release</strong>: <span class="tok-constructor">Fin</span> 3 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsLinearPoolState" title="engine/reactor/spec.AbsLinearPoolState">AbsLinearPoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsLinearPoolState" title="engine/reactor/spec.AbsLinearPoolState">AbsLinearPoolState</a></code></li><li><a class="syn-name" href="#v-abs-pool-submit">abs-pool-submit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-pool-submit</strong>: <span class="tok-constructor">Fin</span> 3 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsLinearPoolState" title="engine/reactor/spec.AbsLinearPoolState">AbsLinearPoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsLinearPoolState" title="engine/reactor/spec.AbsLinearPoolState">AbsLinearPoolState</a></code></li><li><a class="syn-name" href="#v-rbuf-acquire">rbuf-acquire</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rbuf-acquire</strong>: <span class="tok-constructor">Fin</span> 3 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a></code></li><li><a class="syn-name" href="#v-rbuf-app-reap">rbuf-app-reap</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rbuf-app-reap</strong>: <span class="tok-constructor">Fin</span> 3 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a></code></li><li><a class="syn-name" href="#v-rbuf-app-release">rbuf-app-release</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rbuf-app-release</strong>: <span class="tok-constructor">Fin</span> 3 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a></code></li><li><a class="syn-name" href="#v-rbuf-cancel">rbuf-cancel</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rbuf-cancel</strong>: <span class="tok-constructor">Fin</span> 3 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a></code></li><li><a class="syn-name" href="#v-rbuf-init">rbuf-init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rbuf-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a></code></li><li><a class="syn-name" href="#v-rbuf-invariants">rbuf-invariants</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rbuf-invariants</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-rbuf-is-app-owned">rbuf-is-app-owned</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rbuf-is-app-owned</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-BufState" title="engine/reactor/spec.BufState">BufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-rbuf-is-free">rbuf-is-free</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rbuf-is-free</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-BufState" title="engine/reactor/spec.BufState">BufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-rbuf-is-kernel-owned">rbuf-is-kernel-owned</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rbuf-is-kernel-owned</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-BufState" title="engine/reactor/spec.BufState">BufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-rbuf-is-ready-to-reap">rbuf-is-ready-to-reap</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rbuf-is-ready-to-reap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-BufState" title="engine/reactor/spec.BufState">BufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-rbuf-kernel-complete">rbuf-kernel-complete</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rbuf-kernel-complete</strong>: <span class="tok-constructor">Fin</span> 3 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a></code></li><li><a class="syn-name" href="#v-rbuf-stutter-measure">rbuf-stutter-measure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rbuf-stutter-measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-rbuf-submit">rbuf-submit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rbuf-submit</strong>: <span class="tok-constructor">Fin</span> 3 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a></code></li><li><a class="syn-name" href="#v-rbuf-view">rbuf-view</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rbuf-view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsLinearPoolState" title="engine/reactor/spec.AbsLinearPoolState">AbsLinearPoolState</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-AbsBufOwner">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsBufOwner</strong></code><span class="doc-sig-links"><a href="#t-AbsBufOwner" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/spec/source/#L253" title="View source at line 253">Source</a></span></div>
<div class="doc-body">

3-state linear buffer ownership without cancel or CQ staging details.
Crucially, there is NO direct transition `AbsKernel -> AbsFree`: a buffer
handed to the kernel MUST be reclaimed (`AbsKernel -> AbsApp`) before it
can ever be released (`AbsApp -> AbsFree`).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AbsFree"><code><strong class="tok-constructor">AbsFree</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsBufOwner" title="engine/reactor/spec.AbsBufOwner">AbsBufOwner</a></code></li><li id="k-AbsApp"><code><strong class="tok-constructor">AbsApp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsBufOwner" title="engine/reactor/spec.AbsBufOwner">AbsBufOwner</a></code></li><li id="k-AbsKernel"><code><strong class="tok-constructor">AbsKernel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsBufOwner" title="engine/reactor/spec.AbsBufOwner">AbsBufOwner</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-AbsLinearPoolState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsLinearPoolState</strong></code><span class="doc-sig-links"><a href="#t-AbsLinearPoolState" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/spec/source/#L258" title="View source at line 258">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AbsLinearPoolState"><code><strong class="tok-constructor">AbsLinearPoolState</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsBufOwner" title="engine/reactor/spec.AbsBufOwner">AbsBufOwner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsBufOwner" title="engine/reactor/spec.AbsBufOwner">AbsBufOwner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsBufOwner" title="engine/reactor/spec.AbsBufOwner">AbsBufOwner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsLinearPoolState" title="engine/reactor/spec.AbsLinearPoolState">AbsLinearPoolState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">ab0</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsBufOwner" title="engine/reactor/spec.AbsBufOwner">AbsBufOwner</a></code></li><li><code><span class="tok-variable">ab1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsBufOwner" title="engine/reactor/spec.AbsBufOwner">AbsBufOwner</a></code></li><li><code><span class="tok-variable">ab2</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsBufOwner" title="engine/reactor/spec.AbsBufOwner">AbsBufOwner</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-BufState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BufState</strong></code><span class="doc-sig-links"><a href="#t-BufState" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/spec/source/#L54" title="View source at line 54">Source</a></span></div>
<div class="doc-body">

Per-buffer ownership state across the io_uring DMA lifecycle.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-BufFree"><code><strong class="tok-constructor">BufFree</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-BufState" title="engine/reactor/spec.BufState">BufState</a></code></li><li id="k-BufAppOwned"><code><strong class="tok-constructor">BufAppOwned</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-BufState" title="engine/reactor/spec.BufState">BufState</a></code></li><li id="k-BufKernelInFlight"><code><strong class="tok-constructor">BufKernelInFlight</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-BufState" title="engine/reactor/spec.BufState">BufState</a></code></li><li id="k-BufCancelPending"><code><strong class="tok-constructor">BufCancelPending</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-BufState" title="engine/reactor/spec.BufState">BufState</a></code></li><li id="k-BufReadyToReap"><code><strong class="tok-constructor">BufReadyToReap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-BufState" title="engine/reactor/spec.BufState">BufState</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ReactorBufState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ReactorBufState</strong></code><span class="doc-sig-links"><a href="#t-ReactorBufState" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/spec/source/#L62" title="View source at line 62">Source</a></span></div>
<div class="doc-body">

Concrete M3 state over 3 registered DMA buffers (`Fin 3`).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ReactorBufState"><code><strong class="tok-constructor">ReactorBufState</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-BufState" title="engine/reactor/spec.BufState">BufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-BufState" title="engine/reactor/spec.BufState">BufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-BufState" title="engine/reactor/spec.BufState">BufState</a> <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 3 } <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 3 } <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">b0</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-BufState" title="engine/reactor/spec.BufState">BufState</a></code></li><li><code><span class="tok-variable">b1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-BufState" title="engine/reactor/spec.BufState">BufState</a></code></li><li><code><span class="tok-variable">b2</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-BufState" title="engine/reactor/spec.BufState">BufState</a></code></li><li><code><span class="tok-variable">sq-pending</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 3 }</code></li><li><code><span class="tok-variable">cq-ready</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 3 }</code></li><li><code><span class="tok-variable">app-access-violated</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-abs-pool-acquire">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-pool-acquire</strong>: <span class="tok-constructor">Fin</span> 3 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsLinearPoolState" title="engine/reactor/spec.AbsLinearPoolState">AbsLinearPoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsLinearPoolState" title="engine/reactor/spec.AbsLinearPoolState">AbsLinearPoolState</a></code><span class="doc-sig-links"><a href="#v-abs-pool-acquire" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/spec/source/#L301" title="View source at line 301">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-pool-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-pool-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsLinearPoolState" title="engine/reactor/spec.AbsLinearPoolState">AbsLinearPoolState</a></code><span class="doc-sig-links"><a href="#v-abs-pool-init" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/spec/source/#L263" title="View source at line 263">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-pool-reap">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-pool-reap</strong>: <span class="tok-constructor">Fin</span> 3 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsLinearPoolState" title="engine/reactor/spec.AbsLinearPoolState">AbsLinearPoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsLinearPoolState" title="engine/reactor/spec.AbsLinearPoolState">AbsLinearPoolState</a></code><span class="doc-sig-links"><a href="#v-abs-pool-reap" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/spec/source/#L309" title="View source at line 309">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-pool-release">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-pool-release</strong>: <span class="tok-constructor">Fin</span> 3 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsLinearPoolState" title="engine/reactor/spec.AbsLinearPoolState">AbsLinearPoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsLinearPoolState" title="engine/reactor/spec.AbsLinearPoolState">AbsLinearPoolState</a></code><span class="doc-sig-links"><a href="#v-abs-pool-release" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/spec/source/#L313" title="View source at line 313">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-pool-submit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-pool-submit</strong>: <span class="tok-constructor">Fin</span> 3 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsLinearPoolState" title="engine/reactor/spec.AbsLinearPoolState">AbsLinearPoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsLinearPoolState" title="engine/reactor/spec.AbsLinearPoolState">AbsLinearPoolState</a></code><span class="doc-sig-links"><a href="#v-abs-pool-submit" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/spec/source/#L305" title="View source at line 305">Source</a></span></div>
</article>

<article class="doc-entry" id="v-rbuf-acquire">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rbuf-acquire</strong>: <span class="tok-constructor">Fin</span> 3 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a></code><span class="doc-sig-links"><a href="#v-rbuf-acquire" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/spec/source/#L143" title="View source at line 143">Source</a></span></div>
<div class="doc-body">

Application acquires a free DMA buffer from the pool (`BufFree -> BufAppOwned`).

</div>
</article>

<article class="doc-entry" id="v-rbuf-app-reap">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rbuf-app-reap</strong>: <span class="tok-constructor">Fin</span> 3 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a></code><span class="doc-sig-links"><a href="#v-rbuf-app-reap" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/spec/source/#L188" title="View source at line 188">Source</a></span></div>
<div class="doc-body">

Application reaps a completed CQE from the CQ ring
(`BufReadyToReap -> BufAppOwned`, `cq-ready - 1`), safely regaining
exclusive ownership of the DMA buffer.

</div>
</article>

<article class="doc-entry" id="v-rbuf-app-release">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rbuf-app-release</strong>: <span class="tok-constructor">Fin</span> 3 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a></code><span class="doc-sig-links"><a href="#v-rbuf-app-release" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/spec/source/#L199" title="View source at line 199">Source</a></span></div>
<div class="doc-body">

Application releases an app-owned DMA buffer back to the free pool
(`BufAppOwned -> BufFree`). Strictly disabled for `BufKernelInFlight`,
`BufCancelPending`, and `BufReadyToReap` (zero use-after-free).

</div>
</article>

<article class="doc-entry" id="v-rbuf-cancel">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rbuf-cancel</strong>: <span class="tok-constructor">Fin</span> 3 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a></code><span class="doc-sig-links"><a href="#v-rbuf-cancel" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/spec/source/#L166" title="View source at line 166">Source</a></span></div>
<div class="doc-body">

Application requests async cancellation (`IORING_OP_ASYNC_CANCEL`) of an
in-flight SQE (`BufKernelInFlight -> BufCancelPending`).
The kernel STILL owns the DMA buffer (`sq-pending` unchanged) until a CQE
arrives; the buffer cannot be freed or accessed by the app yet.

</div>
</article>

<article class="doc-entry" id="v-rbuf-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rbuf-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a></code><span class="doc-sig-links"><a href="#v-rbuf-init" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/spec/source/#L70" title="View source at line 70">Source</a></span></div>
</article>

<article class="doc-entry" id="v-rbuf-invariants">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rbuf-invariants</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-rbuf-invariants" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/spec/source/#L231" title="View source at line 231">Source</a></span></div>
<div class="doc-body">

Combined M3 safety invariant:
  1. `not app-access-violated` (no app read/write/release while kernel owns DMA)
  2. `sq-pending` equals exact count of `{BufKernelInFlight, BufCancelPending}`
  3. `cq-ready` equals exact count of `{BufReadyToReap}`
  4. Exact 3-buffer conservation across disjoint ownership partitions
  5. Per-buffer mutual exclusion between app, kernel, and free-list ownership

</div>
</article>

<article class="doc-entry" id="v-rbuf-is-app-owned">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rbuf-is-app-owned</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-BufState" title="engine/reactor/spec.BufState">BufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-rbuf-is-app-owned" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/spec/source/#L93" title="View source at line 93">Source</a></span></div>
</article>

<article class="doc-entry" id="v-rbuf-is-free">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rbuf-is-free</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-BufState" title="engine/reactor/spec.BufState">BufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-rbuf-is-free" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/spec/source/#L88" title="View source at line 88">Source</a></span></div>
</article>

<article class="doc-entry" id="v-rbuf-is-kernel-owned">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rbuf-is-kernel-owned</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-BufState" title="engine/reactor/spec.BufState">BufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-rbuf-is-kernel-owned" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/spec/source/#L108" title="View source at line 108">Source</a></span></div>
</article>

<article class="doc-entry" id="v-rbuf-is-ready-to-reap">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rbuf-is-ready-to-reap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-BufState" title="engine/reactor/spec.BufState">BufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-rbuf-is-ready-to-reap" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/spec/source/#L114" title="View source at line 114">Source</a></span></div>
</article>

<article class="doc-entry" id="v-rbuf-kernel-complete">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rbuf-kernel-complete</strong>: <span class="tok-constructor">Fin</span> 3 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a></code><span class="doc-sig-links"><a href="#v-rbuf-kernel-complete" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/spec/source/#L176" title="View source at line 176">Source</a></span></div>
<div class="doc-body">

Kernel finishes DMA transfer (normally or with `-ECANCELED`) and posts a
CQE (`BufKernelInFlight | BufCancelPending -> BufReadyToReap`,
`sq-pending - 1`, `cq-ready + 1`).

</div>
</article>

<article class="doc-entry" id="v-rbuf-stutter-measure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rbuf-stutter-measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-rbuf-stutter-measure" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/spec/source/#L356" title="View source at line 356">Source</a></span></div>
</article>

<article class="doc-entry" id="v-rbuf-submit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rbuf-submit</strong>: <span class="tok-constructor">Fin</span> 3 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a></code><span class="doc-sig-links"><a href="#v-rbuf-submit" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/spec/source/#L153" title="View source at line 153">Source</a></span></div>
<div class="doc-body">

Application submits an owned DMA buffer into an io_uring SQE
(`BufAppOwned -> BufKernelInFlight`, `sq-pending + 1`).
Exclusively transfers DMA ownership to the kernel; app can no longer touch it.

</div>
</article>

<article class="doc-entry" id="v-rbuf-view">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rbuf-view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-ReactorBufState" title="engine/reactor/spec.ReactorBufState">ReactorBufState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/spec/#t-AbsLinearPoolState" title="engine/reactor/spec.AbsLinearPoolState">AbsLinearPoolState</a></code><span class="doc-sig-links"><a href="#v-rbuf-view" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/spec/source/#L336" title="View source at line 336">Source</a></span></div>
</article>
