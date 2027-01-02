# net/http/proxy/spec

Compile-time TLA+-style explicit-state model of `net/http/proxy/pool`'s bounded keep-alive connection pool and 3-state circuit breaker (`CbClosed` / `CbOpen` / `CbHalfOpen`) (`net/http/proxy/spec`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/http/proxy/spec</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/http/proxy/spec/source/">View source</a><a href="/packages/search/?q=%2Bnet/http/proxy/spec">Search module</a><a href="/reference-sources/net/http/proxy/spec.cinch" download="spec.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../../data/bool.md), [data/nat](../../../data/nat.md), [data/option](../../../data/option.md).

<details class="doc-notes"><summary>Module notes</summary>

Formal Model M15 (`ProxyPoolMachine`): compile-time TLA+-style explicit-state
model of `Net.Http.Proxy.Pool`'s bounded keep-alive connection pool and
3-state circuit breaker (`CbClosed` / `CbOpen` / `CbHalfOpen`)
(`Net.Http.Proxy.Spec`).

Exhaustively verified at compile time (`max_states = 4096`, `capped: false`,
`0 violations` under `CINCH_MODEL_FAIL_ON_CAPPED=1`):
  * `poolConservationAndBreakerSafety` (`always`):
      - Hard pool capacity conservation (`active + idle <= 2`, zero slot leaks).
      - Zero traffic admission while circuit is `CbOpen`.
      - Single-probe gating in `CbHalfOpen` (`not double-probe`).
  * `poolDeadlockFree` (`deadlock_free`).
  * `breakerRecoveryLiveness` (`leads_to`): when upstream heals (`upstream-healthy`),
    an `CbOpen` circuit cools down, probes, and recovers to `CbClosed`. The
    `assume` is "once healed, the upstream stays healthy": `assume` constrains
    every state of a run, so assuming bare `upstream-healthy` would forbid the
    failures that trip the breaker and leave the antecedent unreachable. The
    `healed` latch confines the assumption to the run after the first heal.
  * `refines ProxyPoolMachine AbstractBreaker` (with `measure = proxy-measure`).

</details>

<details class="doc-synopsis"><summary>Synopsis (21 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-AbsBrState">AbsBrState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsBrState</strong></code></li><li><a class="syn-name" href="#t-BreakerPhase">BreakerPhase</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BreakerPhase</strong></code></li><li><a class="syn-name" href="#t-PoolState">PoolState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PoolState</strong></code></li><li><a class="syn-name" href="#v-abs-br-half">abs-br-half</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-br-half</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-AbsBrState" title="net/http/proxy/spec.AbsBrState">AbsBrState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-AbsBrState" title="net/http/proxy/spec.AbsBrState">AbsBrState</a></code></li><li><a class="syn-name" href="#v-abs-br-io">abs-br-io</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-br-io</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-AbsBrState" title="net/http/proxy/spec.AbsBrState">AbsBrState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-AbsBrState" title="net/http/proxy/spec.AbsBrState">AbsBrState</a></code></li><li><a class="syn-name" href="#v-abs-br-recover">abs-br-recover</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-br-recover</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-AbsBrState" title="net/http/proxy/spec.AbsBrState">AbsBrState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-AbsBrState" title="net/http/proxy/spec.AbsBrState">AbsBrState</a></code></li><li><a class="syn-name" href="#v-abs-br-reopen">abs-br-reopen</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-br-reopen</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-AbsBrState" title="net/http/proxy/spec.AbsBrState">AbsBrState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-AbsBrState" title="net/http/proxy/spec.AbsBrState">AbsBrState</a></code></li><li><a class="syn-name" href="#v-abs-br-trip">abs-br-trip</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-br-trip</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-AbsBrState" title="net/http/proxy/spec.AbsBrState">AbsBrState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-AbsBrState" title="net/http/proxy/spec.AbsBrState">AbsBrState</a></code></li><li><a class="syn-name" href="#v-acquire-idle">acquire-idle</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">acquire-idle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a></code></li><li><a class="syn-name" href="#v-acquire-new">acquire-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">acquire-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a></code></li><li><a class="syn-name" href="#v-cooldown">cooldown</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cooldown</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a></code></li><li><a class="syn-name" href="#v-evict-idle">evict-idle</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">evict-idle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a></code></li><li><a class="syn-name" href="#v-init">init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a></code></li><li><a class="syn-name" href="#v-measure">measure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-probe-fail">probe-fail</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">probe-fail</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a></code></li><li><a class="syn-name" href="#v-probe-ok">probe-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">probe-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a></code></li><li><a class="syn-name" href="#v-probe-start">probe-start</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">probe-start</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a></code></li><li><a class="syn-name" href="#v-release-fail">release-fail</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">release-fail</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a></code></li><li><a class="syn-name" href="#v-release-idle-ok">release-idle-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">release-idle-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a></code></li><li><a class="syn-name" href="#v-safety-ok">safety-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">safety-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-view">view</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-AbsBrState" title="net/http/proxy/spec.AbsBrState">AbsBrState</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-AbsBrState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsBrState</strong></code><span class="doc-sig-links"><a href="#t-AbsBrState" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/spec/source/#L223" title="View source at line 223">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AbsBrState"><code><strong class="tok-constructor">AbsBrState</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-BreakerPhase" title="net/http/proxy/spec.BreakerPhase">BreakerPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-AbsBrState" title="net/http/proxy/spec.AbsBrState">AbsBrState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">abs-cb</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-BreakerPhase" title="net/http/proxy/spec.BreakerPhase">BreakerPhase</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-BreakerPhase">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BreakerPhase</strong></code><span class="doc-sig-links"><a href="#t-BreakerPhase" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/spec/source/#L36" title="View source at line 36">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Closed"><code><strong class="tok-constructor">Closed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-BreakerPhase" title="net/http/proxy/spec.BreakerPhase">BreakerPhase</a></code></li><li id="k-Open"><code><strong class="tok-constructor">Open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-BreakerPhase" title="net/http/proxy/spec.BreakerPhase">BreakerPhase</a></code></li><li id="k-HalfOpen"><code><strong class="tok-constructor">HalfOpen</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-BreakerPhase" title="net/http/proxy/spec.BreakerPhase">BreakerPhase</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-PoolState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PoolState</strong></code><span class="doc-sig-links"><a href="#t-PoolState" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/spec/source/#L50" title="View source at line 50">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-PoolState"><code><strong class="tok-constructor">PoolState</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-BreakerPhase" title="net/http/proxy/spec.BreakerPhase">BreakerPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">cb</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-BreakerPhase" title="net/http/proxy/spec.BreakerPhase">BreakerPhase</a></code></li><li><code><span class="tok-variable">active</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">idle</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">err-streak</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">probe-in-flight</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">upstream-healthy</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">healed</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">double-probe</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">admitted-when-open</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-abs-br-half">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-br-half</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-AbsBrState" title="net/http/proxy/spec.AbsBrState">AbsBrState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-AbsBrState" title="net/http/proxy/spec.AbsBrState">AbsBrState</a></code><span class="doc-sig-links"><a href="#v-abs-br-half" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/spec/source/#L234" title="View source at line 234">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-br-io">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-br-io</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-AbsBrState" title="net/http/proxy/spec.AbsBrState">AbsBrState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-AbsBrState" title="net/http/proxy/spec.AbsBrState">AbsBrState</a></code><span class="doc-sig-links"><a href="#v-abs-br-io" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/spec/source/#L226" title="View source at line 226">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-br-recover">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-br-recover</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-AbsBrState" title="net/http/proxy/spec.AbsBrState">AbsBrState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-AbsBrState" title="net/http/proxy/spec.AbsBrState">AbsBrState</a></code><span class="doc-sig-links"><a href="#v-abs-br-recover" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/spec/source/#L239" title="View source at line 239">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-br-reopen">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-br-reopen</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-AbsBrState" title="net/http/proxy/spec.AbsBrState">AbsBrState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-AbsBrState" title="net/http/proxy/spec.AbsBrState">AbsBrState</a></code><span class="doc-sig-links"><a href="#v-abs-br-reopen" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/spec/source/#L244" title="View source at line 244">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-br-trip">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-br-trip</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-AbsBrState" title="net/http/proxy/spec.AbsBrState">AbsBrState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-AbsBrState" title="net/http/proxy/spec.AbsBrState">AbsBrState</a></code><span class="doc-sig-links"><a href="#v-abs-br-trip" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/spec/source/#L229" title="View source at line 229">Source</a></span></div>
</article>

<article class="doc-entry" id="v-acquire-idle">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">acquire-idle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a></code><span class="doc-sig-links"><a href="#v-acquire-idle" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/spec/source/#L92" title="View source at line 92">Source</a></span></div>
<div class="doc-body">

Reuse a pooled idle keep-alive connection (`idle > 0`) when circuit is Closed.

</div>
</article>

<article class="doc-entry" id="v-acquire-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">acquire-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a></code><span class="doc-sig-links"><a href="#v-acquire-new" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/spec/source/#L79" title="View source at line 79">Source</a></span></div>
<div class="doc-body">

Acquire a fresh upstream connection when circuit is Closed and `active + idle < 2`.

</div>
</article>

<article class="doc-entry" id="v-cooldown">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cooldown</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a></code><span class="doc-sig-links"><a href="#v-cooldown" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/spec/source/#L158" title="View source at line 158">Source</a></span></div>
<div class="doc-body">

Cooldown timer expires while `BrOpen` (and drained `active == 0`) -> enter `BrHalfOpen`.

</div>
</article>

<article class="doc-entry" id="v-evict-idle">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">evict-idle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a></code><span class="doc-sig-links"><a href="#v-evict-idle" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/spec/source/#L147" title="View source at line 147">Source</a></span></div>
<div class="doc-body">

Evict an idle connection on TTL expiry.

</div>
</article>

<article class="doc-entry" id="v-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a></code><span class="doc-sig-links"><a href="#v-init" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/spec/source/#L61" title="View source at line 61">Source</a></span></div>
</article>

<article class="doc-entry" id="v-measure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-measure" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/spec/source/#L260" title="View source at line 260">Source</a></span></div>
</article>

<article class="doc-entry" id="v-probe-fail">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">probe-fail</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a></code><span class="doc-sig-links"><a href="#v-probe-fail" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/spec/source/#L197" title="View source at line 197">Source</a></span></div>
<div class="doc-body">

Single HalfOpen probe fails -> immediately re-open circuit (`BrOpen`).

</div>
</article>

<article class="doc-entry" id="v-probe-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">probe-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a></code><span class="doc-sig-links"><a href="#v-probe-ok" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/spec/source/#L184" title="View source at line 184">Source</a></span></div>
<div class="doc-body">

Single HalfOpen probe succeeds -> recover to `BrClosed` with pooled connection.

</div>
</article>

<article class="doc-entry" id="v-probe-start">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">probe-start</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a></code><span class="doc-sig-links"><a href="#v-probe-start" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/spec/source/#L171" title="View source at line 171">Source</a></span></div>
<div class="doc-body">

Admit the single health probe in `BrHalfOpen` (strictly gated by `not s.probe-in-flight`).

</div>
</article>

<article class="doc-entry" id="v-release-fail">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">release-fail</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a></code><span class="doc-sig-links"><a href="#v-release-fail" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/spec/source/#L126" title="View source at line 126">Source</a></span></div>
<div class="doc-body">

Request failed in `BrClosed`: close connection, increment `err-streak`; trip to `BrOpen` at 2.

</div>
</article>

<article class="doc-entry" id="v-release-idle-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">release-idle-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a></code><span class="doc-sig-links"><a href="#v-release-idle-ok" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/spec/source/#L105" title="View source at line 105">Source</a></span></div>
<div class="doc-body">

Request succeeded: return active connection to idle pool and reset `err-streak = 0`.

</div>
</article>

<article class="doc-entry" id="v-safety-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">safety-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-safety-ok" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/spec/source/#L213" title="View source at line 213">Source</a></span></div>
</article>

<article class="doc-entry" id="v-view">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-PoolState" title="net/http/proxy/spec.PoolState">PoolState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/proxy/spec/#t-AbsBrState" title="net/http/proxy/spec.AbsBrState">AbsBrState</a></code><span class="doc-sig-links"><a href="#v-view" title="Permalink">#</a><a href="/packages/stdlib/net/http/proxy/spec/source/#L257" title="View source at line 257">Source</a></span></div>
</article>
